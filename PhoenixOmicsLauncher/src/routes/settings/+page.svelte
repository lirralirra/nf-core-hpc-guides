<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { Badge, Button } from '$lib/components/ui';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import SshConfig from '$lib/components/SshConfig.svelte';
  import WorkflowSection from '$lib/components/WorkflowSection.svelte';
  import OperationAction from '$lib/components/OperationAction.svelte';
  import LogViewer from '$lib/components/LogViewer.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { diagnoseEnvironment, environmentSupportReport } from '$lib/domain/environmentDiagnostics.js';
  import { isTransientSshFailure, reconnectingNotice, remoteErrorDetail } from '$lib/domain/remoteStatus.js';
  import { pipelineList } from '$lib/pipelines';
  import { revealNextStep } from '$lib/utils/flowNavigation';
  import { checkSharedEnvironment, inspectEnvironment, prepareEnvironment, tailPreparationLog, tailVerificationLog } from '$lib/tauri/api';
  import type { EnvironmentLogSource, LogTail, PipelineEnvironment, PipelineId } from '$lib/types';
  import { AlertTriangle, CheckCircle2, ChevronDown, Copy, FileText, Loader2, RefreshCw, ServerCog } from 'lucide-svelte';

  const pipelines: Array<{ id: PipelineId; label: string; version: string }> = pipelineList.map((pipeline) => ({
    id: pipeline.id,
    label: pipeline.label,
    version: pipeline.defaultVersion
  }));
  let busy = $state<string | null>(null);
  let issue = $state<{ summary: string; detail: string } | null>(null);
  let statusNotice = $state<{ summary: string; detail: string } | null>(null);
  let statusRefreshInFlight = $state(false);
  let activePipeline = $state<PipelineId>('rnaseq');
  let preparationLog = $state<LogTail | null>(null);
  let logPipeline = $state<PipelineId | null>(null);
  let logSource = $state<EnvironmentLogSource | null>(null);
  let logLoading = $state(false);
  let diagnosticCopied = $state(false);
  const preparationDiagnosis = $derived(diagnoseEnvironment(preparationLog?.lines ?? [], preparationLog?.source === 'verification' ? 'verification' : 'preparation'));
  const sharedEnvironment = $derived(app.sharedEnvironment());

  function record(id: PipelineId, version: string) {
    return app.environment(app.connection?.userId, id, version);
  }
  async function refresh(id: PipelineId, version: string) {
    if (!app.selectedAlias || !app.connection?.userId) return;
    busy = `${id}:refresh`; issue = null;
    try {
      app.setEnvironment(await inspectEnvironment(app.selectedAlias, app.connection.userId, id, version));
      statusNotice = null;
    } catch (cause) {
      if (isTransientSshFailure(cause)) statusNotice = reconnectingNotice(cause);
      else issue = operationIssue('Pipeline status could not be checked.', cause);
    }
    finally { busy = null; }
  }
  async function prepare(id: PipelineId, version: string) {
    if (!app.selectedAlias || !app.connection?.userId) return;
    busy = `${id}:prepare`; issue = null;
    try { app.setEnvironment(await prepareEnvironment(app.selectedAlias, app.connection.userId, id, version)); }
    catch (cause) { issue = operationIssue('Pipeline preparation could not start.', cause); }
    finally { busy = null; }
  }
  async function loadEnvironmentLog(id: PipelineId, version: string, source: EnvironmentLogSource) {
    if (!app.selectedAlias || !app.connection?.userId || logLoading) return;
    logLoading = true;
    try {
      preparationLog = source === 'verification'
        ? await tailVerificationLog(app.selectedAlias, app.connection.userId, id, version, 300)
        : await tailPreparationLog(app.selectedAlias, app.connection.userId, id, version, 300);
      logPipeline = id;
      logSource = source;
    } catch (cause) {
      issue = operationIssue('Pipeline log could not be loaded.', cause);
    } finally {
      logLoading = false;
    }
  }
  function toggleEnvironmentLog(id: PipelineId, version: string, source: EnvironmentLogSource) {
    if (logPipeline === id && logSource === source && preparationLog) {
      logPipeline = null;
      logSource = null;
      preparationLog = null;
      return;
    }
    void loadEnvironmentLog(id, version, source);
  }
  async function copyDiagnostic(environment: PipelineEnvironment) {
    if (!app.connection?.userId || !preparationLog) return;
    const report = environmentSupportReport({
      userId: app.connection.userId,
      pipeline: environment.pipeline,
      version: environment.version,
      state: environment.state,
      components: environment.components,
      path: preparationLog.path,
      lines: preparationLog.lines
    });
    try {
      if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(report);
      else {
        const field = document.createElement('textarea');
        field.value = report;
        field.style.position = 'fixed';
        field.style.opacity = '0';
        document.body.appendChild(field);
        field.select();
        document.execCommand('copy');
        field.remove();
      }
      diagnosticCopied = true;
      window.setTimeout(() => (diagnosticCopied = false), 2_000);
    } catch (cause) {
      issue = operationIssue('Diagnostic report could not be copied.', cause);
    }
  }
  function statusLabel(environment: PipelineEnvironment | null) {
    if (!environment || environment.state === 'unknown' || environment.state === 'needs_preparation') return 'Pipeline not prepared';
    if (environment.state === 'preparing') return 'Preparing pipeline';
    if (verificationActive(environment)) return 'Verifying pipeline';
    if (environment.state === 'ready' && environment.verificationState === 'failed') return 'Action required';
    if (environment.state === 'ready') return 'Pipeline ready';
    if (environment.state === 'failed') return 'Action required';
    return 'Checking pipeline';
  }
  function componentLabel(state: string) {
    return ({
      queued: 'Waiting', checking: 'Checking', downloading: 'Preparing',
      ready: 'Ready', on_demand: 'On demand', failed: 'Action required', unknown: 'Not checked'
    } as Record<string, string>)[state] ?? state;
  }
  function componentTone(state: string) {
    return state === 'ready' ? 'success'
      : state === 'failed' ? 'destructive'
      : ['queued', 'checking', 'downloading'].includes(state) ? 'warning'
      : 'secondary';
  }
  function componentVersion(component: { id: string; message: string } | null) {
    if (!component) return 'Not checked';
    return component.message || 'Version unavailable';
  }
  function sharedComponent(id: 'nextflow' | 'apptainer' | 'nfcore') {
    return sharedEnvironment?.components.find((item) => item.id === id) ?? null;
  }
  function sharedEnvironmentState() {
    if (sharedEnvironment?.state === 'checking') return 'working';
    if (sharedEnvironment?.state === 'ready') return 'ready';
    if (sharedEnvironment?.state === 'failed') return 'action';
    return 'idle';
  }
  function sharedEnvironmentLabel() {
    return ({ ready: 'Environment ready', working: 'Checking environment', action: 'Action required', idle: 'Environment not checked' } as const)[sharedEnvironmentState()];
  }
  function sharedEnvironmentTone(): 'neutral' | 'ready' | 'attention' {
    return sharedEnvironmentState() === 'ready' ? 'ready' : sharedEnvironmentState() === 'idle' ? 'neutral' : 'attention';
  }
  function sharedEnvironmentPhase(): 'action' | 'working' | 'done' {
    return sharedEnvironmentState() === 'ready' ? 'done'
      : busy === 'shared:check' || sharedEnvironmentState() === 'working' ? 'working'
      : 'action';
  }
  function verificationActive(environment: PipelineEnvironment | null) {
    return Boolean(environment && ['repairing', 'queued', 'running'].includes(environment.verificationState));
  }
  function pipelinePhase(environment: PipelineEnvironment | null): 'action' | 'working' | 'done' {
    if (environment?.state === 'preparing' || verificationActive(environment)) return 'working';
    if (environment?.state === 'ready' && environment.verificationState !== 'failed') return 'done';
    return 'action';
  }
  function operationIssue(summary: string, cause: unknown) {
    return { summary, detail: remoteErrorDetail(cause) };
  }
  function environmentRoot() {
    return app.connection?.userId ? `/hpcfs/users/${app.connection.userId}/GingerIsland/environment` : '';
  }
  function pipelineTone(environment: PipelineEnvironment | null) {
    const phase = pipelinePhase(environment);
    if (phase === 'done') return 'success';
    if (phase === 'working') return 'warning';
    return environment?.state === 'failed' || environment?.verificationState === 'failed' ? 'destructive' : 'secondary';
  }
  function activeLogSource(environment: PipelineEnvironment | null): EnvironmentLogSource {
    return verificationActive(environment) || environment?.verificationState === 'failed' ? 'verification' : 'preparation';
  }
  function verifiedAt(environment: PipelineEnvironment | null) {
    if (!environment?.verifiedAt) return null;
    const date = new Date(environment.verifiedAt);
    if (Number.isNaN(date.valueOf())) return null;
    return new Intl.DateTimeFormat('en-AU', { dateStyle: 'medium', timeStyle: 'short' }).format(date);
  }
  async function checkEnvironment() {
    const alias = app.selectedAlias;
    const userId = app.connection?.userId;
    if (!alias || !app.connection?.ok || !userId || busy) return;
    const previous = app.sharedEnvironment(userId);
    busy = 'shared:check'; issue = null;
    app.setSharedEnvironment({
      key: userId,
      userId,
      state: 'checking',
      message: 'Checking HPC environment',
      components: [
        { id: 'nextflow', label: 'Nextflow', state: 'checking', message: 'Checking version' },
        { id: 'apptainer', label: 'Apptainer', state: 'checking', message: 'Checking version' },
        { id: 'nfcore', label: 'nf-core tools', state: 'checking', message: 'Checking version' }
      ],
      checkedAt: null
    });
    await tick();
    try {
      app.setSharedEnvironment(await checkSharedEnvironment(alias, userId));
      statusNotice = null;
      revealNextStep('pipeline-environment');
    } catch (cause) {
      if (isTransientSshFailure(cause)) {
        if (previous) app.setSharedEnvironment(previous);
        else app.setSharedEnvironment({
          key: userId, userId, state: 'unknown', message: 'Environment not checked', checkedAt: null,
          components: [
            { id: 'nextflow', label: 'Nextflow', state: 'unknown', message: 'Not checked' },
            { id: 'apptainer', label: 'Apptainer', state: 'unknown', message: 'Not checked' },
            { id: 'nfcore', label: 'nf-core tools', state: 'unknown', message: 'Not checked' }
          ]
        });
        statusNotice = reconnectingNotice(cause);
      } else {
        app.setSharedEnvironment({
          key: userId, userId, state: 'failed', message: 'Environment check stopped', checkedAt: new Date().toISOString(),
          components: [
            { id: 'nextflow', label: 'Nextflow', state: 'failed', message: 'Not checked' },
            { id: 'apptainer', label: 'Apptainer', state: 'failed', message: 'Not checked' },
            { id: 'nfcore', label: 'nf-core tools', state: 'failed', message: 'Not checked' }
          ]
        });
        issue = operationIssue('Environment check could not start.', cause);
      }
    }
    finally { busy = null; }
  }
  async function refreshPipelineStatuses() {
    const alias = app.selectedAlias;
    const userId = app.connection?.userId;
    if (!alias || !app.connection?.ok || !userId || statusRefreshInFlight) return;
    statusRefreshInFlight = true;
    let completed = true;
    try {
      for (const pipeline of pipelines) {
        try {
          app.setEnvironment(await inspectEnvironment(alias, userId, pipeline.id, pipeline.version));
        } catch (cause) {
          completed = false;
          if (isTransientSshFailure(cause)) {
            issue = null;
            statusNotice = reconnectingNotice(cause);
          }
          else issue = operationIssue('Pipeline status could not be checked.', cause);
          break;
        }
      }
      if (completed) statusNotice = null;
    } finally {
      statusRefreshInFlight = false;
    }
  }
  onMount(() => {
    const timer = window.setInterval(() => {
      if (busy || statusRefreshInFlight) return;
      const needsRefresh = pipelines.some((pipeline) => {
        const environment = record(pipeline.id, pipeline.version);
        return !environment || environment.state === 'preparing' || ['repairing', 'queued', 'running'].includes(environment.verificationState);
      });
      if (needsRefresh) void refreshPipelineStatuses();
      if (logPipeline) {
        const pipeline = pipelines.find((item) => item.id === logPipeline);
        const environment = pipeline && record(pipeline.id, pipeline.version);
        if (pipeline && environment && (environment.state === 'preparing' || verificationActive(environment)) && logSource) {
          void loadEnvironmentLog(pipeline.id, pipeline.version, activeLogSource(environment));
        }
      }
    }, 8_000);
    return () => window.clearInterval(timer);
  });
</script>
<PageHeader title="Prerequisites" />
<div class="prerequisites">
  <WorkflowSection number={1} title="SSH connection" tone={app.connection?.ok ? 'ready' : 'attention'}>
    <SshConfig />
  </WorkflowSection>

  <WorkflowSection id="hpc-environment" number={2} title="HPC environment" description={environmentRoot()} status={sharedEnvironmentState() === 'action' ? sharedEnvironmentLabel() : undefined} tone={sharedEnvironmentTone()}>
    {#snippet actions()}
      <OperationAction operation="environmentCheck" phase={sharedEnvironmentPhase()} doneDisabled={false} onclick={checkEnvironment} disabled={!app.connection?.ok || (busy !== null && busy !== 'shared:check')}>
        {#snippet icon()}<RefreshCw class="h-4 w-4" />{/snippet}
      </OperationAction>
    {/snippet}
    <div class="shared-environment" aria-label="HPC software versions">
      <div class="shared-status">
        {#each ['nextflow', 'apptainer', 'nfcore'] as componentId}
          {@const component = sharedComponent(componentId as 'nextflow' | 'apptainer' | 'nfcore')}
          <div class="shared-tool">
            <span class="runtime-label">{component?.label ?? componentId}<InfoTip text={componentId === 'nextflow' ? 'Checks the version pinned for each supported pipeline.' : componentId === 'apptainer' ? 'Checks the container runtime used on Phoenix.' : 'Checks the nf-core command-line tools used to manage offline pipeline bundles.'} /></span>
            <code>{componentVersion(component)}</code>
            <Badge variant={componentTone(component?.state ?? 'unknown')}>{#if component?.state === 'checking'}<Loader2 class="h-3 w-3 animate-spin" />{:else if component?.state === 'ready'}<CheckCircle2 class="h-3 w-3" />{/if}{componentLabel(component?.state ?? 'unknown')}</Badge>
          </div>
        {/each}
      </div>
    </div>
  </WorkflowSection>

  <WorkflowSection id="pipeline-environment" number={3} title="Pipeline environment">
    <nav class="pipeline-tabs" aria-label="Pipeline environment">
      {#each pipelines as pipeline}
        {@const tabEnvironment = record(pipeline.id, pipeline.version)}
        <button class:active={activePipeline === pipeline.id} type="button" onclick={() => (activePipeline = pipeline.id)}>
          <span>{pipeline.label}</span><code>{pipeline.version}</code>
          <Badge variant={pipelineTone(tabEnvironment)}>{statusLabel(tabEnvironment)}</Badge>
        </button>
      {/each}
    </nav>
    <div class="environment-list">
      {#each pipelines.filter((pipeline) => pipeline.id === activePipeline) as pipeline}
        {@const environment = record(pipeline.id, pipeline.version)}
        <article class="environment-row" class:needs-action={pipelinePhase(environment) === 'action'}>
          <div class="pipeline-name"><h3>{pipeline.label}</h3><code>{pipeline.version}</code></div>
          <div class="environment-status">
            <Badge variant={pipelineTone(environment)}>
              {#if pipelinePhase(environment) === 'done'}<CheckCircle2 class="h-3.5 w-3.5" />{:else if pipelinePhase(environment) === 'working'}<Loader2 class="h-3.5 w-3.5 animate-spin" />{/if}
              {statusLabel(environment)}
            </Badge>
            {#if verifiedAt(environment)}<span class="verification-time">Verified {verifiedAt(environment)}</span>{/if}
          </div>
          <div class="environment-actions">
            <button class="icon-button" type="button" onclick={() => refresh(pipeline.id, pipeline.version)} disabled={!app.connection?.ok || busy !== null} title="Refresh status" aria-label="Refresh environment status">
              <RefreshCw class={`h-4 w-4 ${busy === `${pipeline.id}:refresh` ? 'animate-spin' : ''}`} />
            </button>
            {#if pipelinePhase(environment) !== 'done'}
              <OperationAction class="environment-primary-action" operation="pipelinePrepare" phase={busy === `${pipeline.id}:prepare` ? 'working' : pipelinePhase(environment)} workingLabel={verificationActive(environment) ? 'Verifying pipeline' : undefined} onclick={() => prepare(pipeline.id, pipeline.version)} disabled={!app.connection?.ok || (busy !== null && busy !== `${pipeline.id}:prepare`) || verificationActive(environment)}>
                {#snippet icon()}<ServerCog class="h-4 w-4" />{/snippet}
              </OperationAction>
            {/if}
          </div>
          {#if pipelinePhase(environment) === 'working'}
            <div class="environment-progress"><Loader2 class="h-3.5 w-3.5 animate-spin" /><span>{environment?.state === 'preparing' ? environment?.message : environment?.verificationMessage}</span></div>
          {/if}
          {#if environment?.environmentDir || environment?.components?.length}
            <details class="environment-details">
              <summary><ChevronDown class="details-chevron h-4 w-4" /> <span>Details</span></summary>
              <div class="bundle-details" aria-label={`${pipeline.label} ${pipeline.version} bundle details`}>
                {#if environment?.environmentDir}<code class="environment-path">{environment.environmentDir}</code>{/if}
                {#each environment?.components ?? [] as component}
                  <span>
                    <Badge variant={componentTone(component.state)}>{#if component.state === 'checking' || component.state === 'downloading'}<Loader2 class="h-3 w-3 animate-spin" />{:else if component.state === 'ready'}<CheckCircle2 class="h-3 w-3" />{/if}{componentLabel(component.state)}</Badge>
                    <span class="component-copy"><span>{component.label}</span>{component.message}</span>
                  </span>
                {/each}
              </div>
              <div class="preparation-log-actions">
                <Button size="sm" variant="outline" onclick={() => toggleEnvironmentLog(pipeline.id, pipeline.version, activeLogSource(environment))} disabled={logLoading}>
                  {#if logLoading && logPipeline === pipeline.id}<Loader2 class="h-4 w-4 animate-spin" />{:else}<FileText class="h-4 w-4" />{/if}
                  {logPipeline === pipeline.id && logSource === activeLogSource(environment) && preparationLog ? `Hide ${activeLogSource(environment)} log` : `View ${activeLogSource(environment)} log`}
                </Button>
                {#if logPipeline === pipeline.id && logSource === activeLogSource(environment) && preparationLog}
                  <button class="icon-button log-refresh" type="button" onclick={() => loadEnvironmentLog(pipeline.id, pipeline.version, activeLogSource(environment))} disabled={logLoading} title="Refresh pipeline log" aria-label="Refresh pipeline log"><RefreshCw class={`h-4 w-4 ${logLoading ? 'animate-spin' : ''}`} /></button>
                {/if}
              </div>
              {#if logPipeline === pipeline.id && logSource === activeLogSource(environment) && preparationLog}
                <div class="preparation-log">
                  <code>{preparationLog.path}</code>
                  <div class="diagnostic-summary">
                    <div><h4>{preparationDiagnosis.title}</h4><p>{preparationDiagnosis.action}</p></div>
                    <Button size="sm" variant={diagnosticCopied ? 'success' : 'outline'} onclick={() => environment && copyDiagnostic(environment)}>
                      {#if diagnosticCopied}<CheckCircle2 class="h-4 w-4" />Copied{:else}<Copy class="h-4 w-4" />Copy diagnostic report{/if}
                    </Button>
                  </div>
                  <LogViewer lines={preparationLog.lines} class="preparation-log-view" />
                </div>
              {/if}
            </details>
          {/if}
        </article>
      {/each}
    </div>
    {#if statusNotice}
      <div class="status-notice" aria-live="polite">
        <RefreshCw class={`h-4 w-4 ${statusRefreshInFlight ? 'animate-spin' : ''}`} />
        <span>{statusNotice.summary}</span>
        <details><summary>Technical details</summary><code>{statusNotice.detail}</code></details>
      </div>
    {/if}
  </WorkflowSection>
  {#if issue}<div class="prerequisite-error"><AlertTriangle class="h-4 w-4" /><div><span>{issue.summary}</span><details><summary>Technical details</summary><code>{issue.detail}</code></details></div></div>{/if}
  <footer class="page-actions"><Button variant="outline" onclick={() => goto('/projects')}>Back to projects</Button><Button onclick={() => goto('/?open=1')}>Open project setup</Button></footer>
</div>

<style>
  .prerequisites { display: grid; width: 100%; gap: 1.25rem; }
  .shared-environment { min-height: 4.6rem; }
  .shared-status { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); align-items: stretch; }
  .shared-tool { display: grid; grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: 'label state' 'version state'; align-content: center; gap: .24rem .65rem; min-width: 0; padding: .15rem 1rem; }
  .shared-tool + .shared-tool { border-left: 1px solid hsl(var(--border)); }
  .runtime-label { grid-area: label; display: inline-flex; min-width: 0; align-items: center; gap: .35rem; color: hsl(var(--foreground)); font-size: var(--ui-text-sm); }
  .shared-tool > code { grid-area: version; min-width: 0; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); line-height: 1.4; overflow-wrap: anywhere; }
  .shared-tool > :global(.badge) { grid-area: state; align-self: center; }
  .pipeline-tabs { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .65rem; margin-bottom: 1rem; }
  .pipeline-tabs button { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; align-items: center; gap: .65rem; min-height: 3.4rem; border: 1px solid hsl(var(--border)); border-radius: 5px; background: hsl(var(--surface-subtle)); padding: .65rem .8rem; color: hsl(var(--foreground)); text-align: left; }
  .pipeline-tabs button:hover { background: hsl(var(--accent) / .65); }
  .pipeline-tabs button.active { border-color: hsl(var(--primary) / .55); background: hsl(var(--accent)); box-shadow: 0 2px 8px rgb(31 80 87 / .06); }
  .pipeline-tabs span { font-size: .96rem; font-weight: 500; }
  .pipeline-tabs code { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .environment-list { border: 1px solid hsl(var(--border)); border-radius: 5px; }
  .status-notice { display: flex; align-items: center; gap: .5rem; margin-top: .75rem; color: hsl(var(--warning-ink)); font-size: var(--ui-text-sm); }
  .status-notice details { margin-left: auto; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .status-notice summary { cursor: pointer; }
  .status-notice code { display: block; max-width: 34rem; margin-top: .25rem; overflow-wrap: anywhere; white-space: pre-wrap; }
  .environment-row { display: grid; grid-template-columns: max-content minmax(0, 1fr) auto; align-items: center; gap: .7rem 1rem; min-height: 5.25rem; padding: .95rem 1rem; }
  .environment-row.needs-action { background: hsl(38 55% 98%); }
  .pipeline-name { display: flex; align-items: baseline; gap: .55rem; min-width: max-content; }
  .pipeline-name h3 { font-size: .98rem; font-weight: 500; }
  .pipeline-name code, .environment-path { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .pipeline-name code { display: block; }
  .environment-status { display: flex; min-width: 0; align-items: center; gap: .75rem; }
  .verification-time { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); white-space: nowrap; }
  .environment-path { min-width: 0; overflow-wrap: anywhere; line-height: 1.45; }
  .environment-details { grid-column: 1 / -1; border-top: 1px solid hsl(var(--border)); padding-top: .65rem; }
  .environment-details summary { display: inline-flex; cursor: pointer; align-items: center; gap: .25rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); list-style: none; user-select: none; }
  .environment-details summary::-webkit-details-marker { display: none; }
  :global(.details-chevron) { transition: transform 160ms ease; }
  .environment-details[open] :global(.details-chevron) { transform: rotate(180deg); }
  .bundle-details { display: grid; grid-template-columns: minmax(16rem, 1fr) minmax(16rem, 1fr); gap: .65rem 1rem; align-items: start; padding-top: .65rem; }
  .bundle-details > span { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: start; gap: .45rem; min-width: 0; }
  .component-copy { display: grid; gap: .08rem; min-width: 0; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); line-height: 1.4; }
  .component-copy > span { color: hsl(var(--foreground)); font-weight: 500; }
  .environment-actions { display: flex; align-items: center; gap: .55rem; }
  .preparation-log-actions { display: flex; align-items: center; gap: .5rem; margin-top: .75rem; }
  .log-refresh { height: 2.25rem; width: 2.25rem; }
  .preparation-log { display: grid; gap: .55rem; margin-top: .65rem; }
  .preparation-log > code { overflow-wrap: anywhere; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .diagnostic-summary { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border: 1px solid hsl(var(--warning) / .35); border-radius: var(--radius); background: hsl(38 52% 97%); padding: .75rem .85rem; }
  .diagnostic-summary h4 { color: hsl(var(--foreground)); font-size: var(--ui-text-sm); font-weight: 500; }
  .diagnostic-summary p { margin-top: .18rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); line-height: 1.45; }
  :global(.preparation-log-view) { height: 12rem; }
  .environment-progress { grid-column: 1 / -1; display: flex; align-items: center; gap: .45rem; border-top: 1px solid hsl(var(--border)); padding-top: .65rem; color: hsl(var(--warning-ink)); font-size: var(--ui-text-xs); }
  :global(.environment-primary-action) { min-width: 13.5rem; min-height: 3.05rem; }
  .icon-button { display: grid; height: 2.7rem; width: 2.7rem; place-items: center; border: 1px solid hsl(var(--border)); border-radius: var(--radius); color: hsl(var(--muted-foreground)); }
  .icon-button:hover { background: hsl(var(--accent)); color: hsl(var(--foreground)); }
  .icon-button:disabled { opacity: .45; }
  .page-actions { display: flex; justify-content: space-between; border-top: 1px solid hsl(var(--border)); padding-top: 1rem; }
  .prerequisite-error { display: flex; align-items: flex-start; gap: .5rem; border: 1px solid hsl(var(--destructive) / .35); border-radius: var(--radius); background: hsl(8 45% 97%); padding: .8rem .95rem; color: hsl(var(--destructive)); font-size: var(--ui-text-sm); }
  .prerequisite-error span { font-weight: 500; }
  .prerequisite-error details { margin-top: .35rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .prerequisite-error summary { cursor: pointer; }
  .prerequisite-error code { display: block; max-height: 5rem; margin-top: .35rem; overflow: auto; white-space: pre-wrap; }
  @media (max-width: 900px) { .shared-status { grid-template-columns: 1fr; gap: .7rem; } .shared-tool { padding: .15rem 0; } .shared-tool + .shared-tool { border-top: 1px solid hsl(var(--border)); border-left: 0; padding-top: .85rem; } .environment-row { grid-template-columns: minmax(0, 1fr) auto; } .environment-status { grid-column: 1 / -1; } }
  @media (max-width: 620px) { .pipeline-tabs { grid-template-columns: 1fr; } .environment-row { grid-template-columns: 1fr; } .environment-actions { flex-wrap: wrap; } .bundle-details { grid-template-columns: 1fr; } .diagnostic-summary { align-items: flex-start; flex-direction: column; } }
</style>
