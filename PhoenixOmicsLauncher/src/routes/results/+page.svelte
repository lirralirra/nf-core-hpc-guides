<script lang="ts">
  import { onMount } from 'svelte';
  import { Button, Badge } from '$lib/components/ui';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import TransferPanel from '$lib/components/TransferPanel.svelte';
  import ProjectFlowRail from '$lib/components/ProjectFlowRail.svelte';
  import WorkflowSection from '$lib/components/WorkflowSection.svelte';
  import OperationAction from '$lib/components/OperationAction.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { resultsInfo, downloadResults, openPath, pickFolder, runLocalR } from '$lib/tauri/api';
  import { revealNextStep } from '$lib/utils/flowNavigation';
  import type { ResultsInfo, UploadProgress } from '$lib/types';
  import { FolderOpen, FileBarChart, Download, Loader2, CheckCircle2, Play } from 'lucide-svelte';

  let info = $state<ResultsInfo | null>(null);
  let loading = $state(true);
  let downloading = $state(false);
  let progress = $state<UploadProgress | null>(null);
  let done = $state(false);
  let localResultsDir = $state<string | null>(app.activeProject.preparedWorkspace?.localResultsDir ?? null);
  let runningR = $state(false);
  let rDone = $state(false);
  let error = $state<string | null>(null);
  let selectedDownloadIds = $state<string[]>([]);
  let selectionInitialised = $state(false);

  onMount(load);
  async function load() {
    if (!app.selectedAlias || !app.remoteProjectDir) { loading = false; return; }
    loading = true;
    try { info = await resultsInfo(app.selectedAlias, app.remoteProjectDir); }
    catch (e) { error = String(e); }
    finally { loading = false; }
  }

  $effect(() => {
    if (!info || selectionInitialised) return;
    selectedDownloadIds = info.downloadOptions
      .filter((option) => option.available && option.defaultSelected)
      .map((option) => option.id);
    selectionInitialised = true;
  });

  function toggleDownload(id: string, checked: boolean) {
    selectedDownloadIds = checked
      ? [...new Set([...selectedDownloadIds, id])]
      : selectedDownloadIds.filter((value) => value !== id);
  }

  function formatBytes(bytes: number) {
    if (bytes < 1024) return `${bytes} B`;
    const units = ['KB', 'MB', 'GB', 'TB'];
    let value = bytes / 1024;
    let index = 0;
    while (value >= 1024 && index < units.length - 1) { value /= 1024; index += 1; }
    return `${value >= 10 ? value.toFixed(0) : value.toFixed(1)} ${units[index]}`;
  }

  async function download() {
    if (!app.selectedAlias || !info?.hasResults || selectedDownloadIds.length === 0) return;
    const local = await pickFolder('Choose download destination');
    if (!local) return;
    downloading = true; done = false; error = null;
    try {
      await downloadResults(app.selectedAlias, app.remoteProjectDir, local, selectedDownloadIds, (p) => (progress = p));
      localResultsDir = local;
      if (app.activeProject.preparedWorkspace) app.activeProject.preparedWorkspace.localResultsDir = local;
      app.save();
      done = true;
      revealNextStep('project-report');
    } catch (e) { error = String(e); }
    finally { downloading = false; }
  }

  async function runR() {
    if (!localResultsDir || !app.generatedDir) return;
    runningR = true; rDone = false; error = null;
    try {
      await runLocalR(`${app.generatedDir}/scripts/make_report.R`, localResultsDir, `${localResultsDir}/project_summary.md`);
      const report = app.runStages.find((stage) => stage.id === 'report');
      if (report) { report.state = 'passed'; report.finishedAt = new Date().toISOString(); }
      app.save();
      rDone = true;
    } catch (e) { error = String(e); }
    finally { runningR = false; }
  }

  const localMultiqcPath = $derived(
    localResultsDir && info?.multiqcReportPath
      ? `${localResultsDir.replace(/\/$/, '')}/${info.multiqcReportPath.replace(/^results\//, '')}`
      : null
  );
  const selectedBytes = $derived((info?.downloadOptions ?? [])
    .filter((option) => selectedDownloadIds.includes(option.id))
    .reduce((total, option) => total + option.bytes, 0));
</script>

<div class="results-shell">
  <ProjectFlowRail active="results" />
  <div class="results-body">
    {#if loading}
      <div class="results-loading"><Loader2 class="h-4 w-4 animate-spin" /> Checking for results</div>
    {:else}
      <WorkflowSection
        number={1}
        title="Download results"
        description={info?.remoteOutputDir ?? (app.remoteProjectDir ? `${app.remoteProjectDir}/results` : 'Available after the HPC project is created')}
        status={info?.hasResults ? 'Results ready' : 'Not available'}
        tone={info?.hasResults ? 'ready' : 'neutral'}
      >
        {#snippet actions()}
          {#if localResultsDir}
            <Button variant="outline" size="sm" onclick={() => openPath(localResultsDir!)}><FolderOpen class="h-4 w-4" /> Open local</Button>
            <Button variant="outline" size="sm" disabled={!localMultiqcPath} onclick={() => localMultiqcPath && openPath(localMultiqcPath)}><FileBarChart class="h-4 w-4" /> Open MultiQC</Button>
          {/if}
        {/snippet}
        <div class="download-options" aria-label="Result groups to download">
          {#each info?.downloadOptions ?? [] as option}
            <label class:unavailable={!option.available} class="download-option">
              <input
                type="checkbox"
                checked={selectedDownloadIds.includes(option.id)}
                disabled={!option.available || downloading}
                onchange={(event) => toggleDownload(option.id, event.currentTarget.checked)}
              />
              <span class="download-option-copy">
                <span>{option.label}<InfoTip text={option.description} /></span>
                <code>{option.available ? `${option.fileCount} files · ${formatBytes(option.bytes)}` : 'Not produced for this project'}</code>
              </span>
              {#if option.defaultSelected && option.available}<Badge variant="secondary">Default</Badge>{/if}
            </label>
          {/each}
        </div>
        <div class="download-action">
          <span>{selectedDownloadIds.length ? `${selectedDownloadIds.length} groups · ${formatBytes(selectedBytes)}` : 'Select at least one result group'}</span>
          <OperationAction class="task-action" operation="resultsDownload" phase={downloading ? 'working' : done ? 'done' : 'action'} doneDisabled={false} disabled={!info?.hasResults || selectedDownloadIds.length === 0} onclick={download}>
            {#snippet icon()}<Download class="h-4 w-4" />{/snippet}
          </OperationAction>
        </div>
      </WorkflowSection>

      <WorkflowSection id="project-report" number={2} title="Project report" status={rDone ? 'Generated' : 'Local step'} tone={rDone ? 'ready' : 'neutral'}>
        <div class="local-r-row">
          <div><span>Local results</span><strong>{localResultsDir ? 'Downloaded results ready' : 'Download results first'}</strong>{#if localResultsDir}<code>{localResultsDir}</code>{/if}</div>
          <OperationAction operation="reportGenerate" phase={runningR ? 'working' : rDone ? 'done' : 'action'} onclick={runR} disabled={!localResultsDir}>
            {#snippet icon()}<Play class="h-4 w-4" />{/snippet}
          </OperationAction>
        </div>
      </WorkflowSection>

      {#if progress}
        <WorkflowSection number={3} title="Transfer" status={progress.done ? 'Complete' : 'Downloading'} tone={progress.done ? 'ready' : 'attention'}>
          <TransferPanel {progress} />
        </WorkflowSection>
      {/if}
      {#if done}<div class="result-notice"><CheckCircle2 class="h-4 w-4" /> Selected results downloaded locally.</div>{/if}
      {#if rDone}<div class="result-notice"><CheckCircle2 class="h-4 w-4" /> Project report generated.</div>{/if}
      {#if error}<div class="result-error">{error}</div>{/if}
    {/if}
  </div>
</div>

<style>
  .results-shell { display: grid; grid-template-columns: 13.5rem minmax(0, 1fr); align-items: start; gap: 1.5rem; max-width: 1440px; }
  .results-body { display: grid; min-width: 0; max-width: 1180px; gap: 1rem; }
  .results-loading { display: flex; align-items: center; gap: .5rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .download-options { display: grid; border-top: 1px solid hsl(var(--border)); }
  .download-option { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: .75rem; min-height: 4.1rem; border-bottom: 1px solid hsl(var(--border)); padding: .7rem .15rem; cursor: pointer; }
  .download-option:hover { background: hsl(var(--surface-subtle)); }
  .download-option.unavailable { cursor: default; opacity: .58; }
  .download-option input { width: 1rem; height: 1rem; accent-color: hsl(var(--primary)); }
  .download-option-copy { display: grid; min-width: 0; gap: .15rem; }
  .download-option-copy > span { display: inline-flex; align-items: center; gap: .4rem; color: hsl(var(--foreground)); font-size: var(--ui-text-sm); }
  .download-option-copy code { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .download-action { display: grid; justify-items: center; gap: .7rem; padding-top: 1rem; }
  .download-action > span { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .local-r-row { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
  .local-r-row span, .local-r-row strong, .local-r-row code { display: block; }
  .local-r-row span { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .local-r-row strong { margin-top: .15rem; color: hsl(var(--foreground)); font-size: var(--ui-text-sm); font-weight: 500; }
  .local-r-row code { max-width: 40rem; margin-top: .25rem; overflow-wrap: anywhere; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .result-notice, .result-error { display: flex; align-items: center; gap: .45rem; border: 1px solid hsl(var(--success) / .3); border-radius: var(--radius); background: hsl(142 30% 96%); padding: .75rem .9rem; color: hsl(var(--success)); font-size: var(--ui-text-sm); }
  .result-error { border-color: hsl(var(--destructive) / .3); background: hsl(8 45% 97%); color: hsl(var(--destructive)); }
  @media (max-width: 720px) { .results-shell { grid-template-columns: 1fr; } .local-r-row { align-items: flex-start; flex-direction: column; } }
</style>
