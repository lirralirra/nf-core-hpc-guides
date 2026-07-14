<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Badge, Button } from '$lib/components/ui';
  import ProjectFlowRail from '$lib/components/ProjectFlowRail.svelte';
  import LogViewer from '$lib/components/LogViewer.svelte';
  import WorkflowSection from '$lib/components/WorkflowSection.svelte';
  import OperationAction from '$lib/components/OperationAction.svelte';
  import { app } from '$lib/stores/project.svelte';
  import {
    applyProjectFixes, cancelJob, checkProject, inspectEnvironment, jobStatus,
    readRunFile, resumeReadiness, submitJob, syncLightweightResults, syncRunFileToLocal, tailLog, writeRunFile
  } from '$lib/tauri/api';
  import { largestCompleteSample, pipelineEnvironmentReady } from '$lib/domain/projectWorkflow.js';
  import { revealNextStep } from '$lib/utils/flowNavigation';
  import { isTransientSshFailure, reconnectingNotice } from '$lib/domain/remoteStatus.js';
  import type {
    JobState, LogSource, PipelineEnvironment, ProjectCheckResult, ResumeReadiness,
    RunFileId, RunStageId, StageScript
  } from '$lib/types';
  import {
    Activity, AlertTriangle, CheckCircle2, ChevronDown, CircleStop, Code2, FileBarChart,
    FolderCog, ListChecks, Loader2, Play, RefreshCw, RotateCcw, Save, Search
  } from 'lucide-svelte';

  type RunView = 'overview' | 'logs' | 'files';
  type ExecutableStage = 'pilot' | 'full';

  const stageLabels: Record<ExecutableStage, string> = { pilot: 'Pilot run', full: 'Full run' };
  const runFiles: Array<{ id: RunFileId; label: string; change: 'resume' | 'restart' }> = [
    { id: 'params', label: 'Parameters', change: 'restart' },
    { id: 'config', label: 'Nextflow config', change: 'resume' },
    { id: 'run', label: 'Run script', change: 'resume' },
    { id: 'submit', label: 'Submit script', change: 'resume' },
    { id: 'pilot', label: 'Pilot script', change: 'resume' },
    { id: 'overrides', label: 'Attempt overrides', change: 'resume' },
    { id: 'report', label: 'Report script', change: 'resume' }
  ];

  let activeView = $state<RunView>('overview');
  let selectedStage = $state<ExecutableStage>('full');
  let activeLog = $state<LogSource>('nextflow');
  let logLines = $state<string[]>([]);
  let loadingLogs = $state(false);
  let submitting = $state(false);
  let stopping = $state(false);
  let checking = $state(false);
  let applyingFixes = $state(false);
  let checkResult = $state<ProjectCheckResult | null>(null);
  let resumeInfo = $state<ResumeReadiness | null>(null);
  let environment = $state<PipelineEnvironment | null>(null);
  let selectedFile = $state<RunFileId>('params');
  let runFile = $state<StageScript | null>(null);
  let fileText = $state('');
  let fileLoading = $state(false);
  let fileSaving = $state(false);
  let editingFile = $state(false);
  let error = $state<string | null>(null);
  let activity = $state<string | null>(null);
  let connectionNotice = $state<string | null>(null);
  let refreshInFlight = false;
  let timer: ReturnType<typeof setInterval> | null = null;

  const attempt = $derived(app.latestAttempt);
  const runningStage = $derived(app.runStages.find((stage) => stage.state === 'running') ?? null);
  const isActive = $derived(Boolean(attempt && ['queued', 'running', 'stopping'].includes(attempt.lifecycle)));
  const fullComplete = $derived(app.runStages.find((stage) => stage.id === 'full')?.state === 'passed');
  const fileDirty = $derived(Boolean(runFile && fileText !== runFile.content));
  const canEditFile = $derived(!isActive && attempt?.lifecycle !== 'completed');
  const environmentReady = $derived(pipelineEnvironmentReady(environment));
  const lifecycleLabel = $derived(!attempt ? 'Ready to run' : ({
    ready: 'Ready to run', queued: 'Queued', running: 'Running', stopping: 'Stopping',
    failed: 'Action required', cancelled: 'Stopped', completed: 'Completed'
  }[attempt.lifecycle]));
  const completeSamples = $derived(app.project.sampleSheet.filter((sample) => sample.paired));

  function stageRecord(stage: RunStageId) {
    return app.runStages.find((item) => item.id === stage);
  }

  function stageStatus(stage: RunStageId) {
    const state = stageRecord(stage)?.state ?? 'pending';
    return state === 'passed' ? 'Complete' : state === 'running' ? 'Running' : state === 'failed' ? 'Action required' : 'Optional';
  }

  function errorSummary(value: string) {
    if (/environment not ready/i.test(value) || /test ssh/i.test(value)) return value.split('\n')[0];
    if (/result sync/i.test(value)) return 'Run completed, but Local result sync stopped.';
    if (/command failed|usage:/i.test(value)) return 'Operation stopped. Open technical details.';
    return value.split('\n')[0].slice(0, 180);
  }

  function ensurePilotSample() {
    if (app.activeProject.pilotSample && completeSamples.some((sample) => sample.sample === app.activeProject.pilotSample)) return;
    app.activeProject.pilotSample = largestCompleteSample(completeSamples)?.sample ?? completeSamples[0]?.sample ?? null;
    app.save();
  }

  async function refreshEnvironment() {
    if (!app.selectedAlias || !app.connection?.userId) { environment = null; return; }
    try {
      environment = await inspectEnvironment(app.selectedAlias, app.connection.userId, app.project.pipeline, app.project.pipelineVersion);
      app.setEnvironment(environment);
      connectionNotice = null;
    } catch (cause) {
      if (isTransientSshFailure(cause)) connectionNotice = reconnectingNotice(cause).summary;
      else error = String(cause).replace(/^Error:\s*/, '');
    }
  }

  function ensureEnvironmentReady() {
    if (!app.selectedAlias || !app.connection?.userId) {
      error = 'Test SSH before running on Phoenix.';
      return false;
    }
    if (environmentReady) return true;
    error = 'Environment not ready. Prepare it in Prerequisites before running.';
    return false;
  }

  async function launchStage(stage: ExecutableStage, resume = false) {
    if (!ensureEnvironmentReady()) return;
    const alias = app.selectedAlias;
    if (!alias) return;
    submitting = true;
    error = null;
    selectedStage = stage;
    activity = resume ? `Applying recovery and resuming ${stageLabels[stage]}` : `Preparing ${stageLabels[stage]}`;
    try {
      const workingAttempt = resume ? app.startResumeAttempt() : app.startRunAttempt();
      if (!workingAttempt) throw new Error('This run cannot be resumed. Start a new run attempt instead.');
      const result = await submitJob(
        alias,
        app.remoteProjectDir,
        app.project.pipeline,
        stage,
        resume,
        workingAttempt.resources,
        stage === 'pilot' ? app.activeProject.pilotSample : null,
        app.project.notificationMode,
        app.project.email
      );
      const record = workingAttempt.stages.find((item) => item.id === stage);
      if (record) {
        record.state = 'running';
        record.startedAt = new Date().toISOString();
        record.finishedAt = null;
        record.message = null;
      }
      workingAttempt.job = result;
      workingAttempt.startedAt ??= result.submittedAt;
      workingAttempt.executions.push({ stage, job: result, mode: resume ? 'resume' : 'run', submittedAt: result.submittedAt, finishedAt: null, state: 'running', selectedSample: stage === 'pilot' ? app.activeProject.pilotSample : null });
      workingAttempt.lifecycle = 'queued';
      selectedStage = stage;
      activeView = 'overview';
      app.save();
      activity = resume ? `${stageLabels[stage]} resumed and queued` : `${stageLabels[stage]} queued`;
      startPolling();
      revealNextStep('run-monitor-callout');
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
      if (app.latestAttempt) {
        app.latestAttempt.lifecycle = 'failed';
        app.latestAttempt.failureMessage = error;
        app.save();
      }
      activity = null;
    } finally {
      submitting = false;
    }
  }

  async function stop() {
    if (!app.activeJob || !app.selectedAlias) return;
    stopping = true;
    error = null;
    activity = 'Stopping the active SLURM job';
    try {
      await cancelJob(app.selectedAlias, app.activeJob.jobId);
      if (app.latestAttempt) app.latestAttempt.lifecycle = 'stopping';
      app.save();
      await refreshRun();
      activity = 'Stop requested';
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
      activity = null;
    } finally {
      stopping = false;
    }
  }

  function applyJobState(state: JobState, reason: string | null) {
    const stage = runningStage;
    if (!attempt || !stage) return;
    const execution = [...attempt.executions].reverse().find((item) => item.stage === stage.id && item.job.jobId === attempt.job?.jobId);
    if (state === 'PENDING' && attempt.lifecycle !== 'stopping') { attempt.lifecycle = 'queued'; activity = `${stageLabels[selectedStage]} queued`; }
    if (state === 'RUNNING' && attempt.lifecycle !== 'stopping') { attempt.lifecycle = 'running'; activity = `${stageLabels[selectedStage]} running`; }
    if (state === 'COMPLETED') {
      stage.state = 'passed';
      stage.finishedAt = new Date().toISOString();
      if (execution) { execution.state = 'passed'; execution.finishedAt = stage.finishedAt; }
      attempt.lifecycle = stage.id === 'full' ? 'completed' : 'ready';
      attempt.finishedAt = stage.id === 'full' ? stage.finishedAt : null;
      if (stage.id === 'full') void syncCompletedResults();
      activity = null;
    }
    if (state === 'FAILED' || state === 'CANCELLED') {
      stage.state = 'failed';
      stage.message = reason ?? (state === 'CANCELLED' ? 'SLURM job cancelled' : 'SLURM job failed');
      if (execution) { execution.state = 'failed'; execution.finishedAt = new Date().toISOString(); }
      attempt.lifecycle = state === 'CANCELLED' ? 'cancelled' : 'failed';
      attempt.failureMessage = stage.message;
      attempt.finishedAt = new Date().toISOString();
      selectedStage = stage.id === 'pilot' ? 'pilot' : 'full';
      activity = null;
    }
    app.save();
  }

  async function syncCompletedResults() {
    if (!app.selectedAlias || !app.generatedDir) return;
    try {
      const localDir = await syncLightweightResults(app.selectedAlias, app.remoteProjectDir, app.generatedDir);
      if (app.activeProject.preparedWorkspace) app.activeProject.preparedWorkspace.localResultsDir = localDir;
      app.save();
    } catch (cause) {
      error = `Run completed. Lightweight result sync failed: ${String(cause).replace(/^Error:\s*/, '')}`;
    }
  }

  async function refreshRun() {
    if (!app.activeJob || !app.selectedAlias) return;
    try {
      const job = (await jobStatus(app.selectedAlias, app.activeJob.jobId))[0];
      if (job) applyJobState(job.state, job.reason);
      if (app.canResume) resumeInfo = await resumeReadiness(app.selectedAlias, app.remoteProjectDir);
      if (activeView === 'logs') await loadLogs();
      connectionNotice = null;
    } catch (cause) {
      if (isTransientSshFailure(cause)) connectionNotice = reconnectingNotice(cause).summary;
      else error = String(cause).replace(/^Error:\s*/, '');
    }
  }

  async function runCheck() {
    if (!app.selectedAlias) return;
    checking = true;
    error = null;
    activity = 'Checking project files and run folders';
    try {
      checkResult = await checkProject(app.selectedAlias, app.remoteProjectDir);
      const workingAttempt = app.startRunAttempt();
      const record = workingAttempt.stages.find((stage) => stage.id === 'check');
      if (record) {
        record.state = checkResult.state === 'passed' ? 'passed' : checkResult.state === 'blocked' ? 'failed' : 'pending';
        record.message = checkResult.message;
        record.finishedAt = new Date().toISOString();
      }
      app.save();
      activity = null;
      revealNextStep('full-run');
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
      activity = null;
    } finally {
      checking = false;
    }
  }

  async function applyFixes() {
    if (!app.selectedAlias || !checkResult?.fixes.length) return;
    applyingFixes = true;
    error = null;
    activity = 'Applying known fixes and checking again';
    try {
      checkResult = await applyProjectFixes(app.selectedAlias, app.remoteProjectDir, checkResult.fixes.map((fix) => fix.id));
      await runCheck();
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
      activity = null;
    } finally {
      applyingFixes = false;
    }
  }

  async function loadLogs() {
    if (!app.selectedAlias || !app.remoteProjectDir) return;
    loadingLogs = true;
    try {
      logLines = (await tailLog(app.selectedAlias, app.remoteProjectDir, activeLog, 400)).lines;
    } catch (cause) {
      if (isTransientSshFailure(cause)) connectionNotice = reconnectingNotice(cause).summary;
      else logLines = [String(cause).replace(/^Error:\s*/, '')];
    } finally {
      loadingLogs = false;
    }
  }

  async function loadFile(file = selectedFile) {
    if (!app.selectedAlias || !app.remoteProjectDir) return;
    selectedFile = file;
    editingFile = false;
    fileLoading = true;
    try {
      runFile = await readRunFile(app.selectedAlias, app.remoteProjectDir, file);
      fileText = runFile.content;
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
    } finally {
      fileLoading = false;
    }
  }

  async function saveFile(continueRun = false) {
    if (!app.selectedAlias || !runFile) return;
    fileSaving = true;
    error = null;
    activity = continueRun ? 'Saving the change before continuing the run' : 'Saving run file';
    try {
      runFile = await writeRunFile(app.selectedAlias, app.remoteProjectDir, selectedFile, fileText);
      if (app.generatedDir) await syncRunFileToLocal(app.selectedAlias, app.remoteProjectDir, app.generatedDir, runFile.path);
      const mode = runFiles.find((file) => file.id === selectedFile)?.change ?? 'resume';
      const historyAttempt = app.latestAttempt ?? app.startRunAttempt();
      historyAttempt.changes.push({
        at: new Date().toISOString(), kind: 'file', target: runFile.path,
        summary: `Updated ${runFile.path}`, continuation: mode, automatic: false
      });
      app.save();
      editingFile = false;
      if (continueRun) {
        await launchStage('full', mode === 'resume');
      } else activity = null;
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
      activity = null;
    } finally {
      fileSaving = false;
    }
  }

  function startPolling() {
    if (timer) clearInterval(timer);
    timer = setInterval(() => { void refreshWorkspace(); }, 15_000);
  }

  async function refreshWorkspace() {
    if (refreshInFlight) return;
    refreshInFlight = true;
    try {
      await refreshRun();
      if (!pipelineEnvironmentReady(environment)) await refreshEnvironment();
    } finally {
      refreshInFlight = false;
    }
  }

  onMount(() => {
    ensurePilotSample();
    environment = app.environment();
    void refreshWorkspace();
    startPolling();
  });
  onDestroy(() => { if (timer) clearInterval(timer); });
</script>

<div class="run-shell">
  <ProjectFlowRail active="run" />
  <main class="run-body">
    {#if !app.hpcPrepared}
      <section class="empty-state">
        <FolderCog class="h-6 w-6" />
        <div><h1>Upload project to Phoenix</h1><span>Run becomes available after HPC upload.</span></div>
        <Button variant="action" onclick={() => goto('/?open=1')}>Open project setup</Button>
      </section>
    {:else}
      <section class="run-surface">
        <header class="run-header">
          <div><h1>{app.project.name}</h1><p>{app.project.pipeline === 'rnaseq' ? 'RNA-seq' : 'CUT&RUN'} · {app.project.pipelineVersion}</p></div>
          <div class="run-status">
            {#if runningStage}
              <Button variant="destructive" onclick={stop} disabled={stopping}>{#if stopping}<Loader2 class="h-4 w-4 animate-spin" />{:else}<CircleStop class="h-4 w-4" />{/if}Stop</Button>
            {/if}
            <Badge variant={attempt?.lifecycle === 'completed' ? 'success' : attempt?.lifecycle === 'failed' ? 'destructive' : ['queued', 'running', 'stopping'].includes(attempt?.lifecycle ?? '') ? 'warning' : 'secondary'}>{lifecycleLabel}</Badge>
          </div>
        </header>

        <nav class="run-tabs" aria-label="Run workspace">
          <button class:active={activeView === 'overview'} type="button" onclick={() => (activeView = 'overview')}><ListChecks class="h-4 w-4" /><span>Run plan</span></button>
          <button class:active={activeView === 'logs'} type="button" onclick={() => { activeView = 'logs'; void loadLogs(); }}><Activity class="h-4 w-4" /><span>Monitor</span>{#if isActive}<i aria-label="Run active"></i>{/if}</button>
          <button class:active={activeView === 'files'} type="button" onclick={() => { activeView = 'files'; void loadFile(); }}><Code2 class="h-4 w-4" /><span>Files</span></button>
        </nav>

        {#if activeView === 'overview'}
          <div class="run-overview">
            {#if connectionNotice}<div class="connection-notice"><RefreshCw class="h-3.5 w-3.5 animate-spin" />{connectionNotice}</div>{/if}
            {#if activity}<div class="run-activity"><Loader2 class="h-3.5 w-3.5 animate-spin" /><span>{activity}</span></div>{/if}
            {#if isActive}
              <div id="run-monitor-callout" class="monitor-callout">
                <span>Run submitted. Monitor shows progress and logs.</span>
                <Button size="sm" variant="outline" onclick={() => { activeView = 'logs'; void loadLogs(); }}>Open monitor</Button>
              </div>
            {/if}
            <div class="optional-run-grid">
            <WorkflowSection number={1} title="Check project" status={checking || applyingFixes ? 'Checking project' : checkResult?.state === 'passed' ? 'Project ready' : 'Optional'} tone={checkResult?.state === 'passed' ? 'ready' : checking || applyingFixes ? 'attention' : 'neutral'}>
              {#snippet actions()}
                {#if checkResult?.fixes.length}
                  <OperationAction operation="projectFix" phase={applyingFixes ? 'working' : 'action'} onclick={applyFixes}>
                    {#snippet icon()}<RefreshCw class="h-4 w-4" />{/snippet}
                  </OperationAction>
                {:else}
                  <OperationAction operation="projectCheck" phase={checking ? 'working' : checkResult?.state === 'passed' ? 'done' : 'action'} onclick={runCheck}>
                    {#snippet icon()}<Search class="h-4 w-4" />{/snippet}
                  </OperationAction>
                {/if}
              {/snippet}
              {#if checking || applyingFixes}
                <div class="check-progress" aria-live="polite"><Loader2 class="h-3.5 w-3.5 animate-spin" /><span>Checking run files, workspace, and configuration</span></div>
              {/if}
              {#if checkResult}<p class="section-message">{checkResult.message}</p>{/if}
              {#if checkResult}
                <div class="check-results">
                  {#each checkResult.checks as item}
                    <span class:failed={item.state === 'failed'} class:warning={item.state === 'warning'}><CheckCircle2 class="h-3.5 w-3.5" />{item.name}</span>
                  {/each}
                </div>
              {/if}
            </WorkflowSection>

            <WorkflowSection number={2} title="Pilot run" status={stageRecord('pilot')?.state === 'pending' ? 'Optional' : stageStatus('pilot')} tone={stageRecord('pilot')?.state === 'passed' ? 'ready' : stageRecord('pilot')?.state === 'failed' ? 'attention' : 'neutral'}>
              {#snippet actions()}
                {#if runningStage?.id === 'pilot'}
                  <Button variant="destructive" onclick={stop} disabled={stopping}><CircleStop class="h-4 w-4" />Stop</Button>
                {:else if stageRecord('pilot')?.state === 'failed' && resumeInfo?.available}
                  <OperationAction operation="pilotResume" phase={submitting && selectedStage === 'pilot' ? 'working' : 'action'} onclick={() => launchStage('pilot', true)} disabled={submitting || !environmentReady}>
                    {#snippet icon()}<RotateCcw class="h-4 w-4" />{/snippet}
                  </OperationAction>
                {:else}
                  <OperationAction operation="pilotRun" phase={submitting && selectedStage === 'pilot' ? 'working' : 'action'} onclick={() => launchStage('pilot')} disabled={isActive || submitting || !app.activeProject.pilotSample || !environmentReady}>
                    {#snippet icon()}<Play class="h-4 w-4" />{/snippet}
                  </OperationAction>
                {/if}
              {/snippet}
              <label class="pilot-select">
                <span>Sample</span>
                <select id="pilot-sample" name="pilot-sample" bind:value={app.activeProject.pilotSample} onchange={() => app.save()}>
                  {#each completeSamples as sample}<option value={sample.sample}>{sample.sample}</option>{/each}
                </select>
                <ChevronDown class="h-4 w-4" />
              </label>
            </WorkflowSection>
            </div>

            <WorkflowSection number={3} title="Full run" status={fullComplete ? 'Completed' : submitting && selectedStage === 'full' ? 'Preparing' : runningStage?.id === 'full' ? 'Running' : 'Primary'} tone="primary" id="full-run">
              <div class="full-run-content">
                <div class="run-facts"><span>{app.project.sampleSheet.length} samples</span><span>350 GB concurrency budget</span><span>Automatic resource retry · max 10</span></div>
                <div class="full-run-action">
                {#if runningStage?.id === 'full'}
                  <Button class="task-action" variant="destructive" onclick={stop} disabled={stopping}><CircleStop class="h-4 w-4" />Stop full run</Button>
                {:else if fullComplete}
                  <Button class="task-action" variant="success" onclick={() => goto('/results')}><FileBarChart class="h-4 w-4" />View results</Button>
                {:else if stageRecord('full')?.state === 'failed' && resumeInfo?.available}
                  <OperationAction class="task-action" operation="fullResume" phase={submitting && selectedStage === 'full' ? 'working' : 'action'} onclick={() => launchStage('full', true)} disabled={submitting || !environmentReady}>
                    {#snippet icon()}<RotateCcw class="h-4 w-4" />{/snippet}
                  </OperationAction>
                {:else}
                  <OperationAction class="task-action" operation="fullRun" phase={submitting && selectedStage === 'full' ? 'working' : 'action'} onclick={() => launchStage('full')} disabled={isActive || submitting || !environmentReady}>
                    {#snippet icon()}<Play class="h-4 w-4" />{/snippet}
                  </OperationAction>
                {/if}
                </div>
              </div>
            </WorkflowSection>
          </div>
        {:else if activeView === 'logs'}
          <div class="tool-content">
            <div class="tool-heading">
              <div><span>Monitor</span><h2>{stageLabels[selectedStage]}</h2></div>
              <div class="segmented">
                {#each ['pilot', 'full'] as stage}
                  <button class:active={selectedStage === stage} type="button" onclick={() => { selectedStage = stage as ExecutableStage; void loadLogs(); }}>{stageLabels[stage as ExecutableStage]}</button>
                {/each}
              </div>
            </div>
            <div class="log-toolbar">
              <div class="segmented compact">
                {#each [{ id: 'nextflow', label: 'Nextflow' }, { id: 'slurm_out', label: 'Output' }, { id: 'slurm_err', label: 'Error' }] as source}
                  <button class:active={activeLog === source.id} type="button" onclick={() => { activeLog = source.id as LogSource; void loadLogs(); }}>{source.label}</button>
                {/each}
              </div>
              <button class="icon-button" type="button" onclick={loadLogs} aria-label="Refresh log" title="Refresh log">{#if loadingLogs}<Loader2 class="h-4 w-4 animate-spin" />{:else}<RefreshCw class="h-4 w-4" />{/if}</button>
            </div>
            <div class="log-view">{#if logLines.length}<LogViewer lines={logLines} class="h-full" />{:else}<span>No log output yet.</span>{/if}</div>
          </div>
        {:else}
          <div class="tool-content">
            <div class="tool-heading">
              <div><span>Run files</span><h2>{runFiles.find((file) => file.id === selectedFile)?.label}</h2></div>
              <div class="file-actions">
                {#if editingFile}
                  <Button variant="outline" onclick={() => { editingFile = false; fileText = runFile?.content ?? ''; }}>Cancel</Button>
                  <Button variant="action" onclick={() => saveFile(false)} disabled={!fileDirty || fileSaving}><Save class="h-4 w-4" />Save</Button>
                {:else}
                  <Button variant="outline" onclick={() => (editingFile = true)} disabled={!canEditFile || fileLoading}>Edit</Button>
                {/if}
              </div>
            </div>
            <div class="file-layout">
              <nav class="file-list" aria-label="Run files">
                {#each runFiles as file}<button class:active={selectedFile === file.id} type="button" onclick={() => loadFile(file.id)}><Code2 class="h-4 w-4" />{file.label}</button>{/each}
              </nav>
              <div class="file-workspace">
                <code class="file-path">{runFile?.path ?? 'Loading'}</code>
                {#if fileLoading}
                  <div class="file-loading"><Loader2 class="h-4 w-4 animate-spin" />Loading</div>
                {:else if editingFile}
                  <textarea id="run-file-editor" name="run-file-editor" class="file-editor" bind:value={fileText} spellcheck={false} aria-label="Edit run file"></textarea>
                {:else}
                  <div class="code-view">{#each fileText.split('\n') as line, index}<div><span>{index + 1}</span><code>{line || ' '}</code></div>{/each}</div>
                {/if}
              </div>
            </div>
            {#if editingFile && attempt && ['failed', 'cancelled'].includes(attempt.lifecycle)}
              <div class="continue-after-edit">
                <Button class="task-action" variant="action" onclick={() => saveFile(true)} disabled={!fileDirty || fileSaving}>
                  <Save class="h-4 w-4" />{runFiles.find((file) => file.id === selectedFile)?.change === 'restart' ? 'Save & restart' : 'Save & resume'}
                </Button>
              </div>
            {/if}
          </div>
        {/if}
      </section>
    {/if}
    {#if error}<div class="run-error"><AlertTriangle class="h-4 w-4" /><div><span>{errorSummary(error)}</span>{#if errorSummary(error) !== error}<details><summary>Technical details</summary><code>{error}</code></details>{/if}</div></div>{/if}
  </main>
</div>

<style>
  .run-shell { display: grid; grid-template-columns: 14.5rem minmax(0, 1fr); align-items: start; gap: 1.5rem; max-width: 1480px; }
  .run-body { min-width: 0; }
  .run-surface, .empty-state { border: 1px solid hsl(var(--border)); border-radius: var(--radius); background: white; box-shadow: var(--shadow-surface); }
  .run-header { display: flex; min-height: 5.8rem; align-items: center; justify-content: space-between; gap: 1rem; padding: 1.15rem 1.5rem; }
  .tool-heading span { color: hsl(var(--primary)); font-size: var(--ui-text-xs); font-weight: 500; text-transform: uppercase; }
  .run-header h1 { margin-top: .12rem; font-size: 1.3rem; font-weight: 550; }
  .run-header p { margin-top: .12rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .run-status { display: flex; align-items: center; gap: .65rem; }
  .run-tabs { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: .55rem; border-block: 1px solid hsl(var(--border)); background: hsl(var(--muted) / .48); padding: .65rem 1.5rem; }
  .run-tabs button { position: relative; display: flex; min-height: 3.1rem; align-items: center; justify-content: center; gap: .55rem; border: 1px solid transparent; border-radius: 5px; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .run-tabs button:hover { border-color: hsl(var(--border)); background: hsl(var(--card)); color: hsl(var(--foreground)); }
  .run-tabs button.active { border-color: hsl(var(--primary) / .45); background: hsl(var(--card)); color: hsl(var(--primary-strong)); box-shadow: 0 2px 8px rgb(31 80 87 / .07); font-weight: 500; }
  .run-tabs button i { width: .5rem; height: .5rem; border-radius: 50%; background: hsl(var(--success)); }
  .run-overview { display: grid; gap: 1rem; padding: 1.5rem; }
  .optional-run-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 1rem; }
  .run-activity { display: flex; align-items: center; gap: .45rem; border: 1px solid hsl(var(--warning) / .35); border-radius: var(--radius); background: hsl(38 58% 96%); padding: .65rem .8rem; color: hsl(var(--warning-ink)); font-size: var(--ui-text-sm); }
  .connection-notice { display: flex; align-items: center; gap: .45rem; color: hsl(var(--warning-ink)); font-size: var(--ui-text-sm); }
  .section-message { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .check-progress { display: flex; align-items: center; gap: .45rem; color: hsl(var(--warning-ink)); font-size: var(--ui-text-sm); }
  .check-results { display: flex; flex-wrap: wrap; gap: .45rem .9rem; color: #387447; font-size: var(--ui-text-xs); }
  .section-message + .check-results { border-top: 1px solid hsl(var(--border)); margin-top: .75rem; padding-top: .75rem; }
  .check-results span { display: inline-flex; align-items: center; gap: .3rem; }
  .check-results .warning { color: #936722; } .check-results .failed { color: #a34535; }
  .pilot-select { position: relative; display: grid; width: min(28rem, 100%); grid-template-columns: auto minmax(10rem, 1fr) 1.5rem; align-items: center; gap: .7rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .pilot-select select { grid-column: 2 / 4; grid-row: 1; height: 2.7rem; appearance: none; border: 1px solid hsl(var(--input)); border-radius: var(--radius); background: white; padding: 0 2.2rem 0 .75rem; color: hsl(var(--foreground)); font-size: var(--ui-text-sm); }
  .pilot-select :global(svg) { z-index: 1; grid-column: 3; grid-row: 1; pointer-events: none; }
  .full-run-content { display: grid; justify-items: center; gap: 1.1rem; padding: .3rem 0 .4rem; }
  .run-facts { display: flex; flex-wrap: wrap; justify-content: center; gap: .45rem 1.35rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .full-run-action { display: flex; justify-content: center; width: 100%; }
  :global(.workflow-section-primary .workflow-section-header) { min-height: 4.8rem; background: hsl(var(--accent) / .72); }
  :global(.workflow-section-primary .workflow-section-title h2) { color: hsl(var(--primary-strong)); font-size: 1.12rem; }
  :global(.workflow-section-primary .workflow-section-title > span) { background: hsl(var(--primary)); color: hsl(var(--primary-foreground)); }
  :global(.workflow-section-primary .workflow-section-body) { background: hsl(184 25% 98%); padding-block: 1.35rem; }
  :global(.workflow-section-primary .task-action) { min-width: 24rem; min-height: 3.65rem; font-size: 1.05rem; }
  .monitor-callout { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border: 1px solid #b9d5d8; border-radius: var(--radius); background: #eff8f8; padding: .75rem .9rem .75rem 1rem; color: #285b64; font-size: var(--ui-text-sm); }
  .tool-content { padding: 1.4rem 1.5rem 1.5rem; }
  .tool-heading { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border-bottom: 1px solid hsl(var(--border)); padding-bottom: 1rem; }
  .tool-heading h2 { margin-top: .14rem; font-size: 1.08rem; font-weight: 500; }
  .segmented { display: inline-flex; border: 1px solid hsl(var(--border)); border-radius: var(--radius); background: #f3f7f7; padding: .2rem; }
  .segmented button { min-height: 2.25rem; border-radius: calc(var(--radius) - 2px); padding: .35rem .75rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .segmented button.active { background: white; color: hsl(var(--foreground)); box-shadow: 0 1px 4px rgb(24 55 65 / .12); }
  .segmented.compact button { min-height: 2rem; font-size: var(--ui-text-xs); }
  .log-toolbar { display: flex; align-items: center; justify-content: space-between; margin-top: 1rem; }
  .icon-button { display: grid; height: 2.4rem; width: 2.4rem; place-items: center; border: 1px solid hsl(var(--border)); border-radius: var(--radius); color: hsl(var(--muted-foreground)); }
  .icon-button:hover { background: hsl(var(--accent)); color: hsl(var(--foreground)); }
  .log-view { display: grid; height: 30rem; margin-top: .75rem; overflow: hidden; place-items: center; border-radius: var(--radius); background: #10181c; color: #81939a; font-size: var(--ui-text-sm); }
  .file-actions { display: flex; gap: .55rem; }
  .file-layout { display: grid; grid-template-columns: 12.5rem minmax(0, 1fr); min-height: 31rem; margin-top: 1rem; border: 1px solid hsl(var(--border)); border-radius: var(--radius); overflow: hidden; }
  .file-list { display: grid; align-content: start; border-right: 1px solid hsl(var(--border)); background: #f7fafa; padding: .5rem; }
  .file-list button { display: flex; min-height: 2.7rem; align-items: center; gap: .55rem; border-radius: 4px; padding: .45rem .65rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); text-align: left; }
  .file-list button:hover, .file-list button.active { background: white; color: hsl(var(--foreground)); }
  .file-list button.active { box-shadow: 0 1px 4px rgb(24 55 65 / .1); }
  .file-workspace { min-width: 0; background: white; }
  .file-path { display: block; overflow: hidden; border-bottom: 1px solid hsl(var(--border)); padding: .65rem .85rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); text-overflow: ellipsis; white-space: nowrap; }
  .code-view, .file-editor { height: 28rem; width: 100%; overflow: auto; border: 0; background: #fcfdfd; color: #263d45; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .875rem; line-height: 1.65; }
  .code-view { padding: .65rem 0; }
  .code-view > div { display: grid; grid-template-columns: 3.2rem minmax(max-content, 1fr); }
  .code-view span { border-right: 1px solid #e3eaec; padding-right: .75rem; color: #91a0a5; text-align: right; user-select: none; }
  .code-view code { padding: 0 .9rem; white-space: pre; }
  .file-editor { resize: none; padding: .8rem .9rem; outline: none; }
  .file-editor:focus { box-shadow: inset 0 0 0 2px hsl(var(--ring) / .45); }
  .file-loading { display: flex; height: 28rem; align-items: center; justify-content: center; gap: .5rem; color: hsl(var(--muted-foreground)); }
  .continue-after-edit { display: flex; justify-content: center; border-top: 1px solid hsl(var(--border)); margin-top: 1rem; padding-top: 1rem; }
  .empty-state { display: grid; grid-template-columns: 2.5rem minmax(0, 1fr) auto; align-items: center; gap: 1rem; padding: 1.25rem; color: hsl(var(--primary)); }
  .empty-state h1 { color: hsl(var(--foreground)); font-size: 1rem; font-weight: 500; }
  .empty-state span { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .run-error { display: flex; align-items: flex-start; gap: .5rem; margin-top: 1rem; border: 1px solid hsl(var(--destructive) / .35); border-radius: var(--radius); background: hsl(8 45% 97%); padding: .8rem .95rem; color: hsl(var(--destructive)); font-size: var(--ui-text-sm); }
  .run-error span { font-weight: 500; }
  .run-error details { margin-top: .35rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .run-error summary { cursor: pointer; }
  .run-error code { display: block; max-height: 6rem; margin-top: .35rem; overflow: auto; white-space: pre-wrap; }
  @media (max-width: 980px) { .run-shell { grid-template-columns: 1fr; } }
  @media (max-width: 760px) {
    .run-header, .tool-heading { align-items: flex-start; flex-direction: column; }
    :global(.workflow-section-primary .task-action) { min-width: 0; width: 100%; }
    .monitor-callout { align-items: flex-start; flex-direction: column; }
    .optional-run-grid { grid-template-columns: 1fr; }
    .check-results { grid-column: 1 / -1; }
    .file-layout { grid-template-columns: 1fr; }
    .file-list { grid-template-columns: repeat(2, minmax(0, 1fr)); border-right: 0; border-bottom: 1px solid hsl(var(--border)); }
    .empty-state { grid-template-columns: 1fr; }
  }
</style>
