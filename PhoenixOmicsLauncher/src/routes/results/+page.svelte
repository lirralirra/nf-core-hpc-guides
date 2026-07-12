<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Card, CardHeader, CardTitle, CardDescription, CardContent, Button, Badge } from '$lib/components/ui';
  import TransferPanel from '$lib/components/TransferPanel.svelte';
  import ResultsChecklist from '$lib/components/ResultsChecklist.svelte';
  import ProjectFlowRail from '$lib/components/ProjectFlowRail.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { resultsInfo, downloadResults, openPath, pickFolder, runLocalR } from '$lib/tauri/api';
  import type { ResultsInfo, UploadProgress } from '$lib/types';
  import { FolderOpen, FileBarChart, Download, ExternalLink, Loader2, CheckCircle2, Sparkles, Play } from 'lucide-svelte';

  let info = $state<ResultsInfo | null>(null);
  let loading = $state(true);
  let downloading = $state(false);
  let progress = $state<UploadProgress | null>(null);
  let done = $state(false);
  let localResultsDir = $state<string | null>(null);
  let runningR = $state(false);
  let rDone = $state(false);
  let error = $state<string | null>(null);

  onMount(load);
  async function load() {
    if (!app.selectedAlias) { loading = false; return; }
    loading = true;
    try { info = await resultsInfo(app.selectedAlias, app.remoteProjectDir); }
    catch (e) { error = String(e); }
    finally { loading = false; }
  }

  async function download() {
    if (!app.selectedAlias) return;
    const local = await pickFolder('Choose download destination');
    if (!local) return;
    downloading = true; done = false; error = null;
    try {
      await downloadResults(app.selectedAlias, app.remoteProjectDir, local, (p) => (progress = p));
      localResultsDir = local;
      done = true;
    } catch (e) { error = String(e); }
    finally { downloading = false; }
  }

  async function runR() {
    if (!localResultsDir || !app.generatedDir) return;
    runningR = true; rDone = false; error = null;
    try {
      await runLocalR(
        `${app.generatedDir}/scripts/make_report.R`,
        localResultsDir,
        `${localResultsDir}/project_summary.md`
      );
      const report = app.runStages.find((stage) => stage.id === 'report');
      if (report) {
        report.state = 'passed';
        report.finishedAt = new Date().toISOString();
      }
      app.save();
      rDone = true;
    } catch (e) { error = String(e); }
    finally { runningR = false; }
  }

  const multiqcUrl = $derived(
    info?.multiqcReportPath ? `${app.remoteProjectDir}/${info.multiqcReportPath}` : null
  );
</script>

<div class="results-shell">
  <ProjectFlowRail active="results" />
  <div class="results-body space-y-5">
  {#if loading}
    <div class="flex items-center gap-2 text-sm text-muted-foreground"><Loader2 class="h-4 w-4 animate-spin" /> Checking for results…</div>
  {:else if !app.remoteProjectDir}
    <section class="report-empty">
      <div class="report-mark"><Sparkles class="h-7 w-7" /></div>
      <div>
        <div class="report-kicker">Report</div>
        <h2>Your project report will appear here.</h2>
        <p>After the run finishes, Ginger Island gathers the MultiQC summary, project outputs and a small local report bundle in one place.</p>
        <Button onclick={() => goto('/')}><FolderOpen class="h-4 w-4" /> Create a project</Button>
      </div>
    </section>
  {:else}
    <Card>
      <CardHeader class="flex-row items-center justify-between">
        <div><CardTitle>Results</CardTitle>
          <CardDescription class="font-mono text-xs">{info?.remoteOutputDir ?? app.remoteProjectDir + '/results'}</CardDescription></div>
        {#if info?.hasResults}<Badge variant="success"><CheckCircle2 class="h-3 w-3" /> available</Badge>
        {:else}<Badge variant="warning">not ready</Badge>{/if}
      </CardHeader>
      <CardContent class="grid grid-cols-2 gap-3">
        <Button variant="outline" class="justify-start" onclick={() => openPath(app.remoteProjectDir + '/results')}>
          <FolderOpen class="h-4 w-4" /> Open Results Folder
        </Button>
        <Button variant="outline" class="justify-start" disabled={!multiqcUrl} onclick={() => multiqcUrl && openPath(multiqcUrl)}>
          <FileBarChart class="h-4 w-4" /> Open MultiQC Report
        </Button>
        <Button variant="outline" class="justify-start" onclick={() => openPath(app.remoteProjectDir)}>
          <ExternalLink class="h-4 w-4" /> Open Remote Output Directory
        </Button>
        <Button class="justify-start" disabled={downloading} onclick={download}>
          {#if downloading}<Loader2 class="h-4 w-4 animate-spin" />{:else}<Download class="h-4 w-4" />{/if}
          Export results to local
        </Button>
      </CardContent>
    </Card>

    <Card>
      <CardContent>
        <div class="local-r-row">
          <div><span>Local analysis</span><strong>Run R after export</strong>{#if localResultsDir}<code>{localResultsDir}</code>{/if}</div>
          <Button onclick={runR} disabled={!localResultsDir || runningR}>{#if runningR}<Loader2 class="h-4 w-4 animate-spin" />{:else}<Play class="h-4 w-4" />{/if}Run R</Button>
        </div>
      </CardContent>
    </Card>

    <ResultsChecklist {info} pipeline={app.project.pipeline} />

    {#if progress}
      <Card><CardContent class="py-4"><TransferPanel {progress} /></CardContent></Card>
    {/if}
    {#if done}
      <div class="flex items-center gap-2 rounded-lg border border-success/30 bg-success/10 p-3 text-sm text-success">
      <CheckCircle2 class="h-4 w-4" /> Results exported locally.
      </div>
    {/if}
    {#if rDone}
      <div class="flex items-center gap-2 rounded-lg border border-success/30 bg-success/10 p-3 text-sm text-success">
      <CheckCircle2 class="h-4 w-4" /> Local R summary completed.
      </div>
    {/if}
    {#if error}
      <div class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">{error}</div>
    {/if}
  {/if}
  </div>
</div>

<style>
  .report-empty { display: grid; grid-template-columns: 130px minmax(0, 1fr); align-items: center; gap: 2rem; min-height: 360px; border: 1px solid #c9dae2; background: #fbfdfc; padding: 3rem 3.25rem; }
  .results-shell { display: grid; grid-template-columns: 11.5rem minmax(0, 1fr); align-items: start; gap: 1.25rem; max-width: 1400px; } .results-body { min-width: 0; max-width: 1180px; }
  .report-mark { display: grid; height: 98px; width: 98px; place-items: center; border-radius: 6px; background: linear-gradient(135deg, #eef8ef, #e9f4f8); color: #3d9f3c; }
  .report-kicker { color: #367db0; font-size: .7rem; font-weight: 800; letter-spacing: .12em; text-transform: uppercase; }
  h2 { margin-top: .45rem; color: #153449; font-size: 1.65rem; line-height: 1.2; }
  p { margin: .7rem 0 1.2rem; max-width: 610px; color: hsl(var(--muted-foreground)); line-height: 1.65; }
  .local-r-row { display: flex; align-items: center; justify-content: space-between; gap: 1rem; padding-block: 1rem; } .local-r-row span, .local-r-row strong, .local-r-row code { display: block; } .local-r-row span { color: #257d7a; font-size: .67rem; font-weight: 750; letter-spacing: .08em; text-transform: uppercase; } .local-r-row strong { margin-top: .2rem; color: #173a43; font-size: .92rem; font-weight: 650; } .local-r-row code { max-width: 500px; margin-top: .32rem; overflow: hidden; color: #698087; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .69rem; text-overflow: ellipsis; white-space: nowrap; }
  @media (max-width: 720px) { .results-shell { grid-template-columns: 1fr; } .report-empty { grid-template-columns: 1fr; padding: 2rem; } }
</style>
