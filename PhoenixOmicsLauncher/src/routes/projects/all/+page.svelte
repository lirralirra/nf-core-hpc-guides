<script lang="ts">
  import { goto } from '$app/navigation';
  import { Badge, Button, Input } from '$lib/components/ui';
  import { app } from '$lib/stores/project.svelte';
  import { getPipeline, pipelineList } from '$lib/pipelines';
  import { loadProjectManifest, pickFolder } from '$lib/tauri/api';
  import type { ProjectRecord } from '$lib/types';
  import { projectProgress } from '$lib/domain/projectWorkflow.js';
  import { ArrowLeft, ArrowRight, FileBarChart, FolderInput, Loader2, Plus, Search } from 'lucide-svelte';

  let query = $state('');
  let pipelineFilter = $state('all');
  let statusFilter = $state('all');
  let selectedId = $state('');
  let opening = $state(false);
  let error = $state<string | null>(null);

  const projects = $derived(
    [...app.projects]
      .filter((record) => Boolean(record.definition.name || record.scan || record.hpcPrepared))
      .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
  );
  const filtered = $derived(projects.filter((record) => {
    const text = `${record.definition.name} ${record.definition.hpcProjectName} ${record.definition.reference}`.toLowerCase();
    return (!query || text.includes(query.toLowerCase()))
      && (pipelineFilter === 'all' || record.definition.pipeline === pipelineFilter)
      && (statusFilter === 'all' || projectState(record).key === statusFilter);
  }));
  const selected = $derived(projects.find((record) => record.id === selectedId) ?? filtered[0] ?? null);

  function newProject() {
    app.createProject();
    goto('/?new=1');
  }

  function openRecord(record: ProjectRecord) {
    app.selectProject(record.id);
    goto(projectProgress(record).route);
  }

  function openResults(record: ProjectRecord) {
    app.selectProject(record.id);
    goto('/results');
  }

  async function importProject() {
    const folder = await pickFolder('Import Ginger Island project folder');
    if (!folder) return;
    opening = true;
    error = null;
    try {
      const record = app.openProject(await loadProjectManifest(folder));
      selectedId = record.id;
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
    } finally {
      opening = false;
    }
  }

  function projectState(record: ProjectRecord) {
    return projectProgress(record);
  }

  function sampleCount(record: ProjectRecord) {
    return record.definition.sampleSheet.length || record.scan?.samples.length || 0;
  }

  function pairedCount(record: ProjectRecord) {
    const samples = record.definition.sampleSheet.length ? record.definition.sampleSheet : record.scan?.samples ?? [];
    return samples.filter((sample) => sample.paired).length;
  }

  function environmentState(record: ProjectRecord) {
    const userId = app.connection?.userId;
    if (!userId) return 'Not checked';
    return app.environments.find((item) => item.key === `${userId}:${record.definition.pipeline}:${record.definition.pipelineVersion}`)?.state ?? 'Not checked';
  }

  function hpcState(record: ProjectRecord) {
    const state = projectState(record).key;
    if (state === 'completed') return 'Results ready';
    if (state === 'running') return 'Running';
    return record.hpcPrepared ? 'Uploaded' : 'Local only';
  }

  function fileName(path: string) {
    return path ? path.split(/[\\/]/).filter(Boolean).at(-1) ?? path : 'Not selected';
  }

  function settingsSummary(record: ProjectRecord) {
    const settings = record.definition.settings;
    if (settings.pipeline === 'rnaseq') {
      const runMode = settings.rnaseq.runMode === 'star_salmon' ? 'STAR + Salmon' : 'Salmon only';
      return `${runMode} · ${settings.rnaseq.strandedness} · ${settings.rnaseq.trimmer}`;
    }
    return `${settings.cutandrun.peakCaller.toUpperCase()} · ${settings.cutandrun.normalisationMode} · ${settings.cutandrun.useControl ? 'Control enabled' : 'No control'}`;
  }

</script>

<main class="management-shell">
  <header class="management-heading">
    <div>
      <button class="back-link" type="button" onclick={() => goto('/projects')}><ArrowLeft class="h-4 w-4" />Recent projects</button>
      <h1>All projects</h1>
      <span>{projects.length} projects</span>
    </div>
    <div class="heading-actions">
      <Button variant="outline" onclick={importProject} disabled={opening}>{#if opening}<Loader2 class="h-4 w-4 animate-spin" />{:else}<FolderInput class="h-4 w-4" />{/if}Import project folder</Button>
      <Button variant="action" onclick={newProject}><Plus class="h-4 w-4" />New project</Button>
    </div>
  </header>

  {#if error}<div class="management-error" role="alert">{error}</div>{/if}

  <section class="filters" aria-label="Project filters">
    <label class="search-field"><Search class="h-4 w-4" /><Input name="project-search" bind:value={query} placeholder="Search projects or references" /></label>
    <select name="pipeline-filter" bind:value={pipelineFilter} aria-label="Filter by pipeline">
      <option value="all">All pipelines</option>
      {#each pipelineList as pipeline}<option value={pipeline.id}>{pipeline.shortLabel}</option>{/each}
    </select>
    <select name="status-filter" bind:value={statusFilter} aria-label="Filter by status">
      <option value="all">All statuses</option>
      <option value="draft">Draft</option>
      <option value="inputs_ready">Inputs ready</option>
      <option value="ready_to_upload">Ready to upload</option>
      <option value="ready_to_run">Ready to run</option>
      <option value="running">Running</option>
      <option value="failed">Action required</option>
      <option value="completed">Completed</option>
    </select>
  </section>

  <section class="project-table" aria-label="All projects">
    <div class="table-row table-head"><span>Project</span><span>Pipeline</span><span>Samples</span><span>Status</span><span>HPC</span><span>Updated</span><span></span></div>
    {#each filtered as record}
      {@const state = projectState(record)}
      <button class:active={selected?.id === record.id} class="table-row" type="button" onclick={() => (selectedId = record.id)}>
        <span class="project-name"><strong>{record.definition.name || 'Untitled project'}</strong><small>{record.definition.hpcProjectName || 'No run folder'}</small></span>
        <span>{getPipeline(record.definition.pipeline).shortLabel}<small>{record.definition.pipelineVersion}</small></span>
        <span>{sampleCount(record)}</span>
        <span><Badge variant={state.tone}>{state.label}</Badge></span>
        <span>{hpcState(record)}</span>
        <span>{new Date(record.updatedAt).toLocaleDateString()}</span>
        <ArrowRight class="h-4 w-4" />
      </button>
    {:else}
      <div class="table-empty">No projects match these filters.</div>
    {/each}
  </section>

  {#if selected}
    {@const attempt = selected.attempts.at(-1)}
    {@const reportStage = attempt?.stages.find((stage) => stage.id === 'report')}
    <section class="project-detail">
      <header class="detail-heading">
        <div><span>Selected project</span><h2>{selected.definition.name || 'Untitled project'}</h2></div>
        <div><Button variant="outline" onclick={() => openResults(selected)} disabled={!selected.hpcPrepared}><FileBarChart class="h-4 w-4" />Reports & results</Button><Button onclick={() => openRecord(selected)}>Open project<ArrowRight class="h-4 w-4" /></Button></div>
      </header>

      <div class="detail-grid">
        <section>
          <h3>Inputs</h3>
          <dl>
            <div><dt>Samples</dt><dd>{sampleCount(selected)} · {selected.scan?.fastqFiles.length ?? 0} FASTQ files</dd></div>
            <div><dt>Read pairs</dt><dd>{pairedCount(selected)}/{sampleCount(selected)} paired samples</dd></div>
            <div><dt>Validation</dt><dd>{selected.inputValidationConfirmed ? 'Inputs confirmed' : selected.scan ? 'Awaiting confirmation' : 'Not scanned'}</dd></div>
            <div><dt>Reference</dt><dd><strong>{fileName(selected.definition.reference)}</strong><code>{selected.definition.reference || 'Not selected'}</code></dd></div>
            <div><dt>Annotation</dt><dd><strong>{fileName(selected.definition.annotation)}</strong><code>{selected.definition.annotation || 'Not selected'}</code></dd></div>
          </dl>
        </section>
        <section>
          <h3>Pipeline</h3>
          <dl>
            <div><dt>Bundle</dt><dd>{getPipeline(selected.definition.pipeline).shortLabel} {selected.definition.pipelineVersion}</dd></div>
            <div><dt>Environment</dt><dd>{environmentState(selected)}</dd></div>
            <div><dt>Settings</dt><dd>{settingsSummary(selected)}</dd></div>
            <div><dt>HPC folder</dt><dd><code>{selected.remoteProjectDir || selected.hpcDestinationConfirmed?.remoteDir || 'Local project only'}</code></dd></div>
          </dl>
        </section>
        <section>
          <h3>Resources</h3>
          {#if attempt}
            <dl>
              <div><dt>Current request</dt><dd>{attempt.resources.cpus} CPU · {attempt.resources.memoryGb} GB · {attempt.resources.timeHours} h</dd></div>
              <div><dt>Concurrency</dt><dd>{attempt.resources.concurrentMemoryBudgetGb} GB budget · max {attempt.resources.processForkCap} processes</dd></div>
              <div><dt>Retries</dt><dd>{attempt.resources.maxRetries} maximum · {attempt.executions.length} submissions</dd></div>
              <div><dt>Latest adjustment</dt><dd>{attempt.changes.filter((change) => change.kind === 'resource').at(-1)?.summary ?? 'No resource adjustment'}</dd></div>
            </dl>
          {:else}<p>No run resources recorded.</p>{/if}
        </section>
        <section>
          <h3>Attempts & reports</h3>
          {#if attempt}
            <dl>
              <div><dt>Latest attempt</dt><dd>#{attempt.number} · {attempt.lifecycle}</dd></div>
              <div><dt>SLURM job</dt><dd>{attempt.job?.jobId ?? 'Not submitted'}</dd></div>
              <div><dt>Pilot / Full</dt><dd>{attempt.stages.find((stage) => stage.id === 'pilot')?.state ?? 'pending'} · {attempt.stages.find((stage) => stage.id === 'full')?.state ?? 'pending'}</dd></div>
              <div><dt>Project report</dt><dd>{reportStage?.state === 'passed' ? 'Ready' : selected.hpcPrepared ? 'Pending' : 'Not available'}</dd></div>
            </dl>
          {:else}<p>No attempts recorded.</p>{/if}
        </section>
      </div>
    </section>
  {/if}
</main>

<style>
  .management-shell { width: min(1480px, 100%); margin: 0 auto; }
  .management-heading { display: flex; align-items: end; justify-content: space-between; gap: 2rem; border-bottom: 1px solid #d1dfdf; padding: .15rem 0 1.25rem; }
  .management-heading h1 { display: inline-block; margin: .35rem .7rem 0 0; color: hsl(var(--foreground)); font-size: 1.85rem; font-weight: 600; letter-spacing: 0; }
  .management-heading > div > span { color: #7a8d92; font-size: .8rem; }
  .back-link { display: flex; align-items: center; gap: .35rem; color: #4d757c; font-size: .8rem; }
  .heading-actions { display: flex; gap: .65rem; }
  .management-error { margin-top: 1rem; border: 1px solid hsl(var(--destructive) / .4); border-radius: 5px; background: hsl(8 45% 97%); padding: .8rem 1rem; color: hsl(var(--destructive)); }
  .filters { display: grid; grid-template-columns: minmax(260px, 1fr) 180px 180px; gap: .65rem; margin: 1.1rem 0 .75rem; }
  .search-field { position: relative; } .search-field :global(svg) { position: absolute; z-index: 1; left: .8rem; top: .85rem; color: #71888e; } .search-field :global(input) { padding-left: 2.4rem; }
  .filters select { height: 2.75rem; border: 1px solid #c5d6d6; border-radius: 5px; background: #fff; padding: 0 .75rem; color: #395761; font-size: .88rem; }
  .project-table { overflow: hidden; border: 1px solid #c8d8d8; border-radius: 6px; background: #fff; }
  .table-row { display: grid; width: 100%; grid-template-columns: minmax(220px, 1.5fr) minmax(120px, .8fr) 80px minmax(120px, .8fr) minmax(110px, .8fr) 100px 20px; align-items: center; gap: .85rem; border-top: 1px solid #e0e9e8; padding: .82rem 1rem; color: #38545d; font-size: .84rem; text-align: left; }
  button.table-row:hover, button.table-row.active { background: hsl(var(--accent) / .55); } button.table-row.active { box-shadow: inset 0 0 0 1px hsl(var(--primary) / .35); }
  .table-head { border-top: 0; background: hsl(var(--muted) / .65); color: hsl(var(--muted-foreground)); font-size: .72rem; font-weight: 500; text-transform: uppercase; }
  .table-row strong, .table-row small { display: block; } .table-row strong { overflow-wrap: anywhere; color: hsl(var(--foreground)); font-weight: 500; } .table-row small { margin-top: .12rem; color: hsl(var(--muted-foreground)); font-size: .73rem; }
  .table-empty { padding: 1.4rem; color: #73878c; font-size: .86rem; }
  .project-detail { margin-top: 1rem; border: 1px solid #c7d9d8; border-radius: 6px; background: #fff; }
  .detail-heading { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border-bottom: 1px solid #dbe5e4; padding: 1rem 1.15rem; }
  .detail-heading span { color: hsl(var(--primary)); font-size: .72rem; text-transform: uppercase; } .detail-heading h2 { margin-top: .18rem; color: hsl(var(--foreground)); font-size: 1.25rem; font-weight: 550; }
  .detail-heading > div:last-child { display: flex; gap: .6rem; }
  .detail-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .detail-grid > section { min-width: 0; border-top: 1px solid #e1e9e8; padding: 1rem 1.15rem 1.15rem; } .detail-grid > section:nth-child(-n+2) { border-top: 0; } .detail-grid > section:nth-child(even) { border-left: 1px solid #e1e9e8; }
  .detail-grid h3 { margin-bottom: .65rem; color: hsl(var(--foreground)); font-size: .86rem; font-weight: 500; }
  dl { display: grid; gap: .55rem; } dl > div { display: grid; grid-template-columns: 8rem minmax(0, 1fr); gap: .75rem; } dt { color: hsl(var(--muted-foreground)); font-size: .77rem; } dd, .detail-grid p { min-width: 0; color: hsl(var(--foreground)); font-size: .82rem; } dd strong, dd code { display: block; } dd strong { font-weight: 500; } dd code { margin-top: .15rem; overflow-wrap: anywhere; color: hsl(var(--muted-foreground)); font-size: .75rem; }
  @media (max-width: 1050px) { .table-head { display: none; } .table-row { grid-template-columns: minmax(190px, 1fr) 120px 70px 120px 20px; } .table-row > :nth-child(5), .table-row > :nth-child(6) { display: none; } }
  @media (max-width: 760px) { .management-heading { align-items: flex-start; flex-direction: column; } .filters { grid-template-columns: 1fr; } .table-row { grid-template-columns: minmax(0, 1fr) auto 20px; } .table-row > :nth-child(2), .table-row > :nth-child(3), .table-row > :nth-child(5), .table-row > :nth-child(6) { display: none; } .detail-grid { grid-template-columns: 1fr; } .detail-grid > section { border-top: 1px solid #e1e9e8 !important; border-left: 0 !important; } .detail-heading { align-items: flex-start; flex-direction: column; } }
</style>
