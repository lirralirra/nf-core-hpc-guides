<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Badge, Button } from '$lib/components/ui';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import LogViewer from '$lib/components/LogViewer.svelte';
  import ProjectFlowRail from '$lib/components/ProjectFlowRail.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { cancelJob, jobStatus, readStageScript, resumeReadiness, submitJob, tailLog, writeStageScript } from '$lib/tauri/api';
  import type { JobState, LogSource, ResumeReadiness, RunStageId, StageScript } from '$lib/types';
  import { AlertTriangle, CheckCircle2, CircleStop, Code2, FileText, FolderCog, Loader2, Play, RefreshCw, RotateCcw, Save, X } from 'lucide-svelte';

  const stages: { id: RunStageId; label: string; hint: string; optional?: boolean }[] = [
    { id: 'smoke', label: 'Smoke test', hint: 'HPC environment check. Run once per pipeline version.', optional: true },
    { id: 'one_sample', label: 'One sample', hint: 'Optional validation using one real sample.', optional: true },
    { id: 'full', label: 'Full run', hint: 'Run all confirmed samples with this pipeline.' },
    { id: 'report', label: 'Export & Run R', hint: 'Export results to local storage, then run the local R summary.' }
  ];

  let selectedStage = $state<RunStageId>('full');
  let submitting = $state(false);
  let stopping = $state(false);
  let error = $state<string | null>(null);
  let resumeInfo = $state<ResumeReadiness | null>(null);
  let activeLog = $state<LogSource>('nextflow');
  let logLines = $state<string[]>([]);
  let loadingLogs = $state(false);
  let scriptOpen = $state(false);
  let editingScript = $state(false);
  let scriptLoading = $state(false);
  let scriptSaving = $state(false);
  let script = $state<StageScript | null>(null);
  let scriptText = $state('');
  let smokeChecked = $state(false);
  let timer: ReturnType<typeof setInterval> | null = null;

  const attempt = $derived(app.latestAttempt);
  const runningStage = $derived(app.runStages.find((stage) => stage.state === 'running') ?? null);
  const selectedRecord = $derived(app.runStages.find((stage) => stage.id === selectedStage) ?? null);
  const selectedState = $derived(selectedRecord?.state ?? 'pending');
  const isActive = $derived(Boolean(attempt && ['queued', 'running', 'stopping'].includes(attempt.lifecycle)));
  const fullComplete = $derived(app.runStages.find((stage) => stage.id === 'full')?.state === 'passed');
  const selectedCanResume = $derived(Boolean(
    app.canResume && selectedState === 'failed' && selectedStage !== 'report' && resumeInfo?.available
  ));
  const selectedMeta = $derived(stages.find((stage) => stage.id === selectedStage)!);
  const canEditScript = $derived(!isActive && selectedState !== 'passed' && !scriptLoading && !scriptSaving);
  const scriptDirty = $derived(Boolean(script && scriptText !== script.content));
  const lifecycleLabel = $derived(!attempt ? 'Ready' : ({ ready: 'Ready', queued: 'Queued', running: 'Running', stopping: 'Stopping', failed: 'Needs attention', cancelled: 'Cancelled', completed: 'Completed' }[attempt.lifecycle]));

  function smokeStorageKey() {
    return `ginger-island.smoke.${app.project.pipeline}.${app.project.pipelineVersion}`;
  }

  function markSmokeChecked() {
    smokeChecked = true;
    localStorage.setItem(smokeStorageKey(), new Date().toISOString());
  }

  function stageState(stage: RunStageId) {
    return app.runStages.find((item) => item.id === stage)?.state ?? 'pending';
  }

  function stageStatus(stage: RunStageId) {
    if (stage === 'smoke' && smokeChecked) return 'Checked';
    const state = stageState(stage);
    if (state === 'passed') return 'Complete';
    if (state === 'running') return 'Running';
    if (state === 'failed') return selectedStage === stage && selectedCanResume ? 'Resume' : 'Retry';
    if (stage === 'report') return fullComplete ? 'In Results' : 'After full run';
    return stage === 'full' ? 'Ready' : 'Optional';
  }

  function canLaunchSelected() {
    if (isActive || submitting || stopping || selectedState === 'passed') return false;
    if (selectedStage === 'smoke' && smokeChecked) return false;
    if (selectedStage === 'report') return false;
    return selectedState === 'pending' || selectedState === 'failed';
  }

  const canRunSelected = $derived(canLaunchSelected() && !selectedCanResume);

  async function inspectResume() {
    if (!app.canResume) { resumeInfo = null; return; }
    try {
      resumeInfo = await resumeReadiness(app.selectedAlias ?? 'p2', app.remoteProjectDir);
    } catch (cause) {
      resumeInfo = { available: false, message: String(cause) };
    }
  }

  async function selectStage(stage: RunStageId) {
    selectedStage = stage;
    editingScript = false;
    if (scriptOpen) await loadScript();
    await loadLogs();
  }

  async function submit(stage: RunStageId, resume = false) {
    const alias = app.selectedAlias ?? 'p2';
    submitting = true;
    error = null;
    try {
      const workingAttempt = resume ? app.startResumeAttempt() : app.startRunAttempt();
      if (!workingAttempt) throw new Error('This run cannot be resumed. Create a revised project instead.');
      const result = await submitJob(alias, app.remoteProjectDir, app.project.pipeline, stage, resume, workingAttempt.resources);
      const record = app.runStages.find((item) => item.id === stage);
      if (record) {
        record.state = 'running';
        record.startedAt = new Date().toISOString();
        record.message = null;
      }
      app.activeJob = result;
      if (app.latestAttempt) app.latestAttempt.lifecycle = 'queued';
      app.save();
      startPolling();
      await loadLogs();
    } catch (cause) {
      error = String(cause);
      if (app.latestAttempt) {
        app.latestAttempt.lifecycle = 'failed';
        app.latestAttempt.failureMessage = error;
      }
      app.save();
    } finally {
      submitting = false;
    }
  }

  async function runSelected() {
    if (!canRunSelected) return;
    await submit(selectedStage, false);
  }

  async function resumeSelected() {
    if (!selectedCanResume) return;
    await submit(selectedStage, true);
  }

  async function stop() {
    if (!app.activeJob) return;
    stopping = true;
    error = null;
    try {
      await cancelJob(app.selectedAlias ?? 'p2', app.activeJob.jobId);
      if (app.latestAttempt) app.latestAttempt.lifecycle = 'stopping';
      app.save();
      await refresh();
    } catch (cause) {
      error = String(cause);
    } finally {
      stopping = false;
    }
  }

  function applyState(state: JobState, reason: string | null) {
    const current = runningStage;
    if (!attempt || !current) return;
    if (state === 'PENDING' && attempt.lifecycle !== 'stopping') attempt.lifecycle = 'queued';
    if (state === 'RUNNING' && attempt.lifecycle !== 'stopping') attempt.lifecycle = 'running';
    if (state === 'COMPLETED') {
      current.state = 'passed';
      current.finishedAt = new Date().toISOString();
      if (current.id === 'smoke') markSmokeChecked();
      if (current.id === 'full') {
        selectedStage = 'report';
        attempt.lifecycle = 'completed';
        attempt.finishedAt = new Date().toISOString();
      } else {
        attempt.lifecycle = 'ready';
      }
    }
    if (state === 'FAILED' || state === 'CANCELLED') {
      current.state = 'failed';
      current.message = reason ?? (state === 'CANCELLED' ? 'SLURM job cancelled' : 'SLURM job failed');
      attempt.lifecycle = state === 'CANCELLED' ? 'cancelled' : 'failed';
      attempt.failureMessage = current.message;
      attempt.finishedAt = new Date().toISOString();
      selectedStage = current.id;
    }
    app.save();
  }

  async function refresh() {
    if (!app.activeJob || !app.selectedAlias) return;
    try {
      const job = (await jobStatus(app.selectedAlias, app.activeJob.jobId))[0];
      if (job) applyState(job.state, job.reason);
      if (app.canResume) void inspectResume();
      void loadLogs();
    } catch (cause) {
      error = String(cause);
    }
  }

  async function loadLogs() {
    if (!app.selectedAlias || !app.remoteProjectDir) return;
    loadingLogs = true;
    try {
      logLines = (await tailLog(app.selectedAlias, app.remoteProjectDir, activeLog, 300)).lines;
    } catch (cause) {
      logLines = [String(cause)];
    } finally {
      loadingLogs = false;
    }
  }

  async function toggleScript() {
    scriptOpen = !scriptOpen;
    if (scriptOpen) await loadScript();
  }

  async function loadScript() {
    if (!app.selectedAlias || !app.remoteProjectDir) return;
    scriptLoading = true;
    try {
      script = await readStageScript(app.selectedAlias, app.remoteProjectDir, selectedStage);
      scriptText = script.content;
    } catch (cause) {
      error = String(cause);
    } finally {
      scriptLoading = false;
    }
  }

  async function saveScript(resumeAfter = false) {
    if (!app.selectedAlias || !script) return;
    scriptSaving = true;
    error = null;
    try {
      script = await writeStageScript(app.selectedAlias, app.remoteProjectDir, selectedStage, scriptText);
      editingScript = false;
      if (resumeAfter) await submit(selectedStage, true);
    } catch (cause) {
      error = String(cause);
    } finally {
      scriptSaving = false;
    }
  }

  function startPolling() {
    stopPolling();
    if (isActive) timer = setInterval(refresh, 15_000);
  }

  function stopPolling() {
    if (timer) clearInterval(timer);
    timer = null;
  }

  onMount(() => {
    smokeChecked = Boolean(localStorage.getItem(smokeStorageKey()));
    void refresh();
    void inspectResume();
    void loadLogs();
    startPolling();
  });
  onDestroy(stopPolling);
</script>

<div class="run-shell">
  <ProjectFlowRail active="run" />
  <main class="run-body">
    {#if !app.hpcPrepared}
      <section class="run-empty">
        <FolderCog class="h-6 w-6" />
        <div><h2>Create the workspace first.</h2><p>Confirm the setup, then create the local and HPC run folders before submitting an analysis.</p></div>
        <Button onclick={() => goto('/')}><Play class="h-4 w-4" /> Open setup</Button>
      </section>
    {:else}
      <section class:script-open={scriptOpen} class="run-surface">
        <header class="run-toolbar">
          <strong>Run</strong>
          <div class="stage-buttons" aria-label="Run stages">
            {#each stages as stage, index}
              <button
                type="button"
                class:selected={selectedStage === stage.id}
                class:complete={stageState(stage.id) === 'passed' || (stage.id === 'smoke' && smokeChecked)}
                class:full={stage.id === 'full'}
                onclick={() => selectStage(stage.id)}
              >
                <span>{index + 1}</span><strong>{stage.label}</strong><small>{selectedStage === stage.id ? `Active · ${stageStatus(stage.id)}` : stageStatus(stage.id)}</small>
              </button>
            {/each}
          </div>
          <Badge variant={attempt?.lifecycle === 'running' ? 'success' : attempt?.lifecycle === 'failed' ? 'destructive' : 'secondary'}>{lifecycleLabel}</Badge>
        </header>

        <div class="workbench">
          <div class="run-main">
            <section class="run-controls">
              <div class="active-stage"><span>Active</span><strong>{selectedMeta.label}</strong><InfoTip text={`${selectedMeta.optional ? 'Optional. ' : ''}${selectedMeta.hint}`} /></div>
              <div class="control-buttons">
                <Button onclick={runSelected} disabled={!canRunSelected} variant="default"><Play class="h-4 w-4 fill-current" /> Run</Button>
                <Button onclick={stop} disabled={!isActive || stopping} variant="destructive">{#if stopping}<Loader2 class="h-4 w-4 animate-spin" />{:else}<CircleStop class="h-4 w-4" />{/if}Stop</Button>
                <Button onclick={resumeSelected} disabled={!selectedCanResume} variant="outline"><RotateCcw class="h-4 w-4" /> Resume</Button>
              </div>
            </section>

            <section class="run-log">
              <div class="log-header">
                <strong>{selectedMeta.label} log</strong>
                <div class="log-tabs">
                  {#each [{ id: 'nextflow', label: 'Nextflow' }, { id: 'slurm_out', label: 'Output' }, { id: 'slurm_err', label: 'Error' }] as tab}
                    <button class:active={activeLog === tab.id} type="button" onclick={() => { activeLog = tab.id as LogSource; void loadLogs(); }}>{tab.label}</button>
                  {/each}
                  <button class="refresh" type="button" onclick={loadLogs} title="Refresh log">{#if loadingLogs}<Loader2 class="h-3.5 w-3.5 animate-spin" />{:else}<RefreshCw class="h-3.5 w-3.5" />{/if}</button>
                </div>
              </div>
              <div class="log-view"><LogViewer lines={logLines} class="h-full" /></div>
            </section>
          </div>

          <aside class="script-panel">
            {#if scriptOpen}
              <div class="script-header">
                <button class="script-title" type="button" onclick={toggleScript} title="Close script"><Code2 class="h-5 w-5" /><span>Script</span></button>
                <div class="script-header-actions">
                  {#if canEditScript && !editingScript}<Button size="sm" variant="outline" onclick={() => (editingScript = true)}>Edit</Button>{/if}
                  <button class="script-close" type="button" onclick={toggleScript} title="Close script"><X class="h-4 w-4" /></button>
                </div>
              </div>
            {:else}
              <button class="script-fold" type="button" onclick={toggleScript} title="Current script"><Code2 class="h-5 w-5" /><span>Script</span><small>View &amp; edit</small></button>
            {/if}
            {#if scriptOpen}
              <div class="script-content">
                <div class="script-path">{script?.path ?? 'Loading script'}</div>
                {#if scriptLoading}<div class="script-loading"><Loader2 class="h-4 w-4 animate-spin" /> Loading</div>
                {:else if editingScript}<textarea bind:value={scriptText} spellcheck={false} aria-label="Edit stage script"></textarea>
                {:else}<pre>{scriptText}</pre>{/if}
                <div class="script-actions">
                  {#if editingScript}
                    <Button size="sm" variant="outline" onclick={() => { editingScript = false; scriptText = script?.content ?? ''; }}>Cancel</Button>
                    <Button size="sm" onclick={() => saveScript(false)} disabled={!scriptDirty || scriptSaving}>{#if scriptSaving}<Loader2 class="h-4 w-4 animate-spin" />{:else}<Save class="h-4 w-4" />{/if}Save</Button>
                    {#if selectedCanResume}<Button size="sm" onclick={() => saveScript(true)} disabled={!scriptDirty || scriptSaving}><RotateCcw class="h-4 w-4" />Save &amp; Resume</Button>{/if}
                  {:else if canEditScript}
                    {#if selectedCanResume}<Button size="sm" onclick={() => submit(selectedStage, true)}><RotateCcw class="h-4 w-4" />Resume</Button>{/if}
                  {:else if isActive}<small>Stop the run before editing.</small>{/if}
                </div>
              </div>
            {/if}
          </aside>
        </div>
      </section>
    {/if}
    {#if error}<div class="run-error"><AlertTriangle class="h-4 w-4" /> {error}</div>{/if}
  </main>
</div>

<style>
  .run-shell { display: grid; grid-template-columns: 11.5rem minmax(0, 1fr); align-items: start; gap: 1.25rem; max-width: 1500px; } .run-body { min-width: 0; }
  .run-surface { width: 100%; max-width: 1280px; border: 1px solid #c7d9d8; background: #fff; box-shadow: 0 12px 28px rgb(21 58 67 / .04); } .run-surface.script-open { max-width: 1500px; }
  .run-toolbar { display: flex; min-height: 4.15rem; align-items: center; gap: 1rem; border-bottom: 1px solid #dce7e9; background: #fbfdfc; padding: .65rem .9rem; } .run-toolbar > strong { color: #173a43; font-size: 1rem; font-weight: 650; }
  .stage-buttons { display: grid; flex: 1; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: .45rem; } .stage-buttons button { display: grid; grid-template-columns: 1.45rem minmax(0, 1fr); column-gap: .48rem; align-items: center; min-height: 2.75rem; border: 1px solid #d1dfdf; background: white; padding: .45rem .55rem; color: #607980; text-align: left; } .stage-buttons button:hover { border-color: #6aaba8; background: #f1f9f7; } .stage-buttons button > span { grid-row: span 2; display: grid; height: 1.45rem; width: 1.45rem; place-items: center; border: 1px solid #b9cfce; border-radius: 50%; font-size: .65rem; font-weight: 700; } .stage-buttons strong, .stage-buttons small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .stage-buttons strong { font-size: .78rem; font-weight: 650; } .stage-buttons small { color: #899ca1; font-size: .65rem; } .stage-buttons button.selected { border-color: #257d7a; background: #e6f5f2; color: #17615e; box-shadow: inset 0 0 0 1px #257d7a; } .stage-buttons button.selected strong { font-weight: 760; } .stage-buttons button.selected > span { border-color: #257d7a; background: #257d7a; color: white; } .stage-buttons button.complete { border-color: #9dcc9e; background: #f4fbf4; color: #397b39; } .stage-buttons button.complete > span { border-color: #3d9f3c; color: #3d9f3c; } .stage-buttons button.full { border-width: 2px; }
  .workbench { display: grid; grid-template-columns: minmax(0, 1fr) 7rem; min-height: 34rem; } .script-open .workbench { grid-template-columns: minmax(0, 1fr) 24rem; } .run-main { min-width: 0; }
  .run-controls { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border-bottom: 1px solid #dce7e9; padding: .82rem 1.35rem; } .active-stage { display: inline-flex; align-items: center; gap: .48rem; color: #153449; } .active-stage span { color: #257d7a; font-size: .68rem; font-weight: 700; letter-spacing: .09em; text-transform: uppercase; } .active-stage strong { font-size: .88rem; font-weight: 680; } .control-buttons { display: flex; align-items: center; gap: .5rem; }
  .run-log { padding: 1.1rem 1.35rem 1.3rem; } .log-header { display: flex; align-items: center; justify-content: space-between; gap: .8rem; } .log-header > strong { color: #36535f; font-size: .86rem; } .log-tabs { display: flex; align-items: center; gap: .32rem; } .log-tabs button { border: 1px solid #d0dfe2; background: white; padding: .38rem .56rem; color: #607880; font-size: .68rem; font-weight: 700; } .log-tabs button.active { border-color: #257d7a; background: #e6f5f2; color: #17615e; } .log-tabs .refresh { display: grid; height: 2rem; width: 2rem; place-items: center; padding: 0; } .log-view { height: 24rem; margin-top: .75rem; }
  .script-panel { border-left: 1px solid #d6e3e2; background: #f2f8f7; } .script-fold { display: flex; width: 100%; min-height: 100%; align-items: center; flex-direction: column; justify-content: flex-start; gap: .48rem; padding-top: 1.2rem; color: #276560; font-size: .82rem; font-weight: 800; } .script-fold small { color: #6a8588; font-size: .62rem; font-weight: 650; } .script-header { display: flex; min-height: 3.75rem; align-items: center; justify-content: space-between; border-bottom: 1px solid #d6e3e2; padding: 0 .7rem .0rem .9rem; } .script-title { display: inline-flex; align-items: center; gap: .45rem; color: #276560; font-size: .86rem; font-weight: 800; } .script-header-actions { display: flex; align-items: center; gap: .4rem; } .script-close { display: grid; height: 2rem; width: 2rem; place-items: center; color: #58767b; } .script-close:hover { background: #e3f0ed; } .script-content { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; height: calc(34rem - 3.75rem); } .script-path { overflow: hidden; border-bottom: 1px solid #e1eaeb; padding: .7rem .85rem; color: #66808a; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .7rem; text-overflow: ellipsis; white-space: nowrap; } .script-content pre, .script-content textarea { min-height: 0; width: 100%; resize: none; border: 0; background: #10191b; padding: .9rem; color: #dbe6e9; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .68rem; line-height: 1.55; white-space: pre-wrap; overflow: auto; } .script-content textarea:focus { outline: 2px solid #58a8a4; outline-offset: -2px; } .script-loading { display: flex; align-items: center; justify-content: center; gap: .45rem; color: #718991; font-size: .78rem; } .script-actions { display: flex; flex-wrap: wrap; gap: .45rem; border-top: 1px solid #dce7e9; padding: .7rem; } .script-actions small { color: #8a6a30; font-size: .68rem; line-height: 1.35; }
  .run-empty { display: grid; grid-template-columns: 2.5rem minmax(0, 1fr) auto; align-items: center; gap: 1rem; max-width: 980px; border: 1px solid #c9dae2; background: #fbfdfc; padding: 1.25rem; color: #367db0; } .run-empty h2 { color: #153449; font-size: 1rem; font-weight: 750; } .run-empty p { margin-top: .25rem; color: #687d84; font-size: .78rem; line-height: 1.5; }
  .run-error { display: flex; max-width: 1280px; align-items: center; gap: .45rem; margin-top: 1rem; border: 1px solid #e6b79f; background: #fff6f1; padding: .75rem .9rem; color: #9b3e19; font-size: .78rem; }
  @media (max-width: 900px) { .run-shell { grid-template-columns: 1fr; } .workbench, .script-open .workbench { grid-template-columns: 1fr; } .script-panel { border-top: 1px solid #dce7e9; border-left: 0; } .script-content { height: 26rem; } }
  @media (max-width: 640px) { .run-toolbar { flex-wrap: wrap; } .run-toolbar > strong { width: 100%; } .stage-buttons { grid-template-columns: repeat(2, minmax(0, 1fr)); } .run-controls { align-items: stretch; flex-direction: column; } .control-buttons { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); } .control-buttons :global(button) { width: 100%; padding-inline: .35rem; } .log-header { align-items: flex-start; flex-direction: column; } .run-empty { grid-template-columns: 1fr; } }
</style>
