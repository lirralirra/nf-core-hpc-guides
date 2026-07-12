<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import {
    Card, CardHeader, CardTitle, CardDescription, CardContent,
    Button, Input, Select
  } from '$lib/components/ui';
  import Field from '$lib/components/Field.svelte';
  import PathPicker from '$lib/components/PathPicker.svelte';
  import SampleSheetEditor from '$lib/components/SampleSheetEditor.svelte';
  import ProjectFlowRail from '$lib/components/ProjectFlowRail.svelte';
  import RnaseqSettingsPanel from '$lib/components/RnaseqSettingsPanel.svelte';
  import CutAndRunSettingsPanel from '$lib/components/CutAndRunSettingsPanel.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { getPipeline, pipelineOptions } from '$lib/pipelines';
  import type { PipelineId } from '$lib/types';
  import { scanFastq, generateProject, pickFolder, startUpload, isTauri, saveProjectManifest } from '$lib/tauri/api';
  import { slugify } from '$lib/utils';
  import {
    ScanLine, Sparkles, Loader2, ChevronDown, ChevronUp, FileCheck2,
    AlertTriangle,
    ClipboardCheck, ArrowLeft, ArrowRight
  } from 'lucide-svelte';

  type CreateTab = 'details' | 'validate' | 'configure';

  let scanning = $state(false);
  let generating = $state(false);
  let editingSampleSheet = $state(false);
  let scanError = $state<string | null>(null);
  let showAdvanced = $state(true);
  let activeTab = $state<CreateTab>('details');
  let genResult = $state<{ dir: string; count: number } | null>(null);
  let prepareStatus = $state<'idle' | 'creating' | 'uploading' | 'ready'>('idle');
  let uploadProgress = $state<number | null>(null);

  const analysisOptions = pipelineOptions();

  const pipeline = $derived(getPipeline(app.project.pipeline));
  const scienceLocked = $derived(Boolean(app.latestAttempt && ['queued', 'running', 'stopping', 'failed', 'cancelled', 'completed'].includes(app.latestAttempt.lifecycle)));
  const projectSlug = $derived(app.project.hpcProjectName || slugify(app.project.name || 'project_name'));
  const defaultHpcProjectFolder = $derived(`/hpcfs/users/${app.phoenixUserId}/GingerIsland/projects`);
  const hpcProjectFolder = $derived(app.hpcWorkspaceDir || defaultHpcProjectFolder);
  const hpcRunFolder = $derived(`${hpcProjectFolder.replace(/\/$/, '')}/${projectSlug}`);
  const localProjectFolder = $derived(
    `${app.activeProject.localWorkspaceParent.replace(/\/$/, '')}/${projectSlug}`
  );
  const pipelineSettingsSignature = $derived(JSON.stringify(app.project.settings));
  const pipelineConfirmed = $derived(app.activeProject.pipelineSettingsConfirmed === pipelineSettingsSignature);
  const sampleSheetRows = $derived(app.project.sampleSheet.length ? app.project.sampleSheet : (app.scan?.samples ?? []));
  const sampleSheetIssues = $derived.by(() => {
    const rows = sampleSheetRows;
    const issues: string[] = [];
    const names = new Set<string>();
    const cutAndRunGroups = new Set<string>();
    const available = new Set((app.scan?.samples ?? []).flatMap((sample) => [sample.fastq1, sample.fastq2].filter(Boolean)));
    for (const row of rows) {
      const name = row.sample.trim();
      if (!name) issues.push('A sample name is empty.');
      else if (app.project.pipeline === 'rnaseq' && names.has(name)) issues.push(`Duplicate sample name: ${name}.`);
      else names.add(name);
      if (app.project.pipeline === 'cutandrun') {
        const group = (row.group || name).trim();
        const replicate = (row.replicate || '1').trim();
        if (!group) issues.push('A CUT&RUN group is empty.');
        if (!/^[1-9]\d*$/.test(replicate)) issues.push(`Replicate for ${group || name} must be a positive integer.`);
        const key = `${group}\u0000${replicate}`;
        if (group && /^[1-9]\d*$/.test(replicate)) {
          if (cutAndRunGroups.has(key)) issues.push(`Duplicate CUT&RUN group and replicate: ${group}, ${replicate}.`);
          else cutAndRunGroups.add(key);
        }
      }
      if (!available.has(row.fastq1)) issues.push(`R1 is not in the scanned inputs: ${row.fastq1}.`);
      if (row.fastq2 && !available.has(row.fastq2)) issues.push(`R2 is not in the scanned inputs: ${row.fastq2}.`);
      if (row.fastq2 && row.fastq2 === row.fastq1) issues.push(`R1 and R2 are the same for ${name || 'a sample'}.`);
    }
    if (app.project.pipeline === 'cutandrun') {
      const groups = new Set(rows.map((row) => (row.group || row.sample).trim()).filter(Boolean));
      for (const row of rows) {
        const control = row.control?.trim();
        const group = (row.group || row.sample).trim();
        if (control && !groups.has(control)) issues.push(`IgG control ${control} is not a CUT&RUN group.`);
        if (control && control === group) issues.push(`IgG control cannot be the same as group ${group}.`);
      }
    }
    return [...new Set(issues)];
  });
  const generationIssues = $derived.by(() => {
    const issues: string[] = [];
    if (!app.project.name) issues.push('Project setup: enter a project name.');
    if (!app.project.localFastqFolder) issues.push('Inputs validation: choose an inputs folder.');
    if (!app.scan) issues.push('Inputs validation: scan the inputs folder.');
    if (app.scan && app.scan.samples.length === 0) issues.push('Inputs validation: no FASTQ samples were found.');
    if (app.scan?.duplicates.length) issues.push('Inputs validation: resolve duplicate sample IDs.');
    if (sampleSheetIssues.length) issues.push(`Inputs validation: ${sampleSheetIssues[0]}`);
    if (app.scan && !app.activeProject.sampleSheetConfirmed) issues.push('Inputs validation: confirm the generated samplesheet.');
    if (!app.project.reference) issues.push('Inputs validation: reference FASTA was not found.');
    if (app.project.reference && !app.activeProject.referenceConfirmed) issues.push('Inputs validation: confirm the reference genome.');
    if (!app.project.annotation) issues.push('Inputs validation: annotation GTF/GFF3 was not found.');
    if (app.project.pipeline === 'cutandrun' && app.project.annotationType !== 'gtf') issues.push('Inputs validation: CUT&RUN requires a GTF annotation.');
    if (app.project.annotation && !app.activeProject.annotationConfirmed) issues.push('Inputs validation: confirm the annotation.');
    if (app.project.settings.pipeline === 'cutandrun') {
      const settings = app.project.settings.cutandrun;
      if (!settings.spikeinFasta) issues.push('Configure pipeline: choose a local spike-in FASTA for Phoenix.');
      if (settings.useControl && !sampleSheetRows.some((row) => row.control?.trim())) issues.push('Inputs validation: assign an IgG control or turn off Use IgG control.');
    }
    if (!pipelineConfirmed) issues.push('Configure pipeline: confirm pipeline settings.');
    if (!app.connection?.ok) issues.push('Prerequisites: test the Phoenix connection.');
    return issues;
  });

  async function scan() {
    if (!app.project.localFastqFolder) {
      const folder = await pickFolder('Select FASTQ folder');
      if (!folder) return;
      app.project.localFastqFolder = folder;
    }
    scanning = true; scanError = null;
    try {
      app.scan = await scanFastq(app.project.localFastqFolder);
      app.project.sampleSheet = app.scan.samples.map((sample) => ({ ...sample }));
      app.activeProject.sampleSheetConfirmed = false;
      app.activeProject.referenceConfirmed = false;
      app.activeProject.annotationConfirmed = false;
      if (app.scan.detectedReference) app.project.reference = app.scan.detectedReference;
      if (app.scan.detectedAnnotation) {
        app.project.annotation = app.scan.detectedAnnotation;
        app.project.annotationType = app.scan.detectedAnnotation.toLowerCase().includes('.gff') ? 'gff' : 'gtf';
      }
      app.lifecycle = 'scanned';
      app.save();
      if (!app.project.hpcProjectName && app.project.name) {
        app.project.hpcProjectName = slugify(app.project.name);
      }
      activeTab = 'validate';
    } catch (e) { scanError = String(e); app.scan = null; }
    finally { scanning = false; }
  }

  async function createProject() {
    generating = true; prepareStatus = 'creating'; scanError = null;
    try {
      const outputDir = app.activeProject.localWorkspaceParent;
      if (!outputDir) throw new Error('Choose a local workspace parent before creating this project.');
      const res = await generateProject(app.project, outputDir);
      app.generatedDir = res.projectDir;
      app.hpcWorkspaceDir = hpcProjectFolder;
      app.remoteProjectDir = hpcRunFolder;
      genResult = { dir: res.projectDir, count: res.files.length };
      await saveProjectManifest(app.generatedDir, JSON.parse(JSON.stringify(app.activeProject)));
      prepareStatus = 'uploading';
      const alias = app.selectedAlias ?? 'p2';
      if (isTauri() && !app.connection?.ok) {
        throw new Error('请先在 Prerequisites 中测试 p2 连接，再创建 HPC 项目。');
      }
      await startUpload(app.generatedDir, alias, app.remoteProjectDir, (progress) => {
        uploadProgress = progress.percent;
      });
      app.hpcPrepared = true;
      app.lifecycle = 'prepared';
      app.save();
      prepareStatus = 'ready';
    } catch (e) { scanError = String(e); }
    finally { generating = false; }
  }

  // Keep the in-progress scientific setup when moving between steps or projects.
  $effect(() => {
    JSON.stringify(app.projects);
    app.save();
  });

  function createRevisedProject() {
    app.duplicateProject();
    activeTab = 'details';
    genResult = null;
    prepareStatus = 'idle';
  }

  onMount(() => {
    if (!app.hpcWorkspaceDir) app.hpcWorkspaceDir = defaultHpcProjectFolder;
    const record = app.activeProject;
    const pristine = !record.definition.name && !record.scan && !record.hpcPrepared;
    if (pristine && !page.url.searchParams.has('new')) void goto('/projects');
  });
</script>

<div class="space-y-5">
  {#if scienceLocked}
    <div class="locked-project">
      <div><strong>This project is frozen</strong><span>Its scientific settings and samples belong to an existing run attempt. Create a revised project to make changes.</span></div>
      <Button variant="outline" onclick={createRevisedProject}>Create revised project</Button>
    </div>
  {/if}
  {#if scanError}
    <div class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">{scanError}</div>
  {/if}

  <div class:setup-locked={scienceLocked} class="create-workspace">
    <ProjectFlowRail
      active={activeTab === 'details' ? 'setup' : activeTab === 'validate' ? 'inputs' : 'configure'}
      onSelect={(step) => {
        if (step === 'setup') activeTab = 'details';
        else if (step === 'inputs') activeTab = 'validate';
        else if (step === 'configure') activeTab = 'configure';
        else if (step === 'run') goto('/monitor');
        else goto('/results');
      }}
    />

    <section class="create-content min-w-0 space-y-4">
    {#if activeTab === 'details'}
    <Card class="section-panel overflow-hidden">
      <CardContent class="grid grid-cols-2 gap-4">
        <div class="col-span-2 analysis-panel">
          <div class="analysis-heading">
            <div>
              <div class="field-label">Analysis</div>
            </div>
          </div>
          <Select
            id="analysis"
            value={app.project.pipeline}
            options={analysisOptions}
            onchange={(id) => app.setPipeline(id as PipelineId)}
          />
        </div>
        <Field label="Project name" htmlFor="pname">
          <Input id="pname" bind:value={app.project.name} placeholder="oat_leaf_timecourse" spellcheck={false} />
        </Field>
        <Field label="HPC run folder name" htmlFor="hname" hint="Specific run folder under the HPC project folder. If empty, Ginger Island uses a clean version of the project name.">
          <Input id="hname" bind:value={app.project.hpcProjectName}
            placeholder={app.project.name ? slugify(app.project.name) : 'my_project'} spellcheck={false} />
        </Field>
        <Field label="Notification email (optional)" htmlFor="email">
          <Input id="email" type="email" value={app.project.email ?? ''}
            oninput={(e) => (app.project.email = (e.currentTarget as HTMLInputElement).value || null)}
            placeholder="you@adelaide.edu.au" />
        </Field>
        <div class="col-span-2 workspace-editor-grid">
          <Field
            label="Local parent folder"
            htmlFor="local-parent"
            hint="Created during Create project. Original FASTQ files stay in the input folder."
          >
            <PathPicker id="local-parent" bind:value={app.activeProject.localWorkspaceParent} kind="folder" placeholder="~/GingerIsland/projects" />
          </Field>
          <Field
            label="HPC parent folder"
            htmlFor="hpc-parent"
            hint="Created during Create project, together with this project's run folder."
          >
            <Input id="hpc-parent" bind:value={app.hpcWorkspaceDir} placeholder={defaultHpcProjectFolder} spellcheck={false} />
          </Field>
        </div>
        <div class="col-span-2 workspace-path-grid">
          <div><span>Local project folder</span><code>{localProjectFolder}</code></div>
          <div><span>HPC run folder</span><code>{hpcRunFolder}</code></div>
        </div>
        <div class="col-span-2 step-actions">
          <Button onclick={() => (activeTab = 'validate')} disabled={!app.project.name}>
            Continue to inputs <ArrowRight class="h-4 w-4" />
          </Button>
        </div>
      </CardContent>
    </Card>
  {:else if activeTab === 'validate'}
    <div class="space-y-4">
      <Card class="section-panel">
        <CardHeader>
          <CardTitle>Input folder</CardTitle>
          <CardDescription>Scans FASTQ, reference FASTA, and annotation GTF/GFF3. This folder stays unchanged.</CardDescription>
        </CardHeader>
        <CardContent>
          <Field label="Inputs folder" htmlFor="fq">
            <PathPicker id="fq" bind:value={app.project.localFastqFolder} kind="folder" placeholder="/path/to/project_inputs" />
          </Field>
          <div class="scan-action">
            <Button variant="outline" onclick={scan} disabled={scanning}>
              {#if scanning}<Loader2 class="h-4 w-4 animate-spin" />{:else}<ScanLine class="h-4 w-4" />{/if}
              Scan folder
            </Button>
          </div>
        </CardContent>
      </Card>

      {#if app.scan}
        <Card class="section-panel">
          <CardHeader class="flex-row items-center justify-between">
            <div>
              <CardTitle>1. Generated samplesheet</CardTitle>
            </div>
            <div class="flex items-center gap-2">
              <Button variant="outline" size="sm" onclick={() => (editingSampleSheet = !editingSampleSheet)}>{editingSampleSheet ? 'Done editing' : 'Edit sample sheet'}</Button>
              <Button
                variant={app.activeProject.sampleSheetConfirmed ? 'success' : 'default'}
                disabled={sampleSheetIssues.length > 0}
                onclick={() => {
                  app.activeProject.sampleSheetConfirmed = true;
                  app.save();
                }}
              >
                <ClipboardCheck class="h-4 w-4" />
                {app.activeProject.sampleSheetConfirmed ? 'Confirmed' : 'Confirm sample sheet'}
              </Button>
            </div>
          </CardHeader>
          <CardContent>
            <SampleSheetEditor
              scan={app.scan}
              rows={sampleSheetRows}
              pipeline={app.project.pipeline}
              editable={editingSampleSheet}
              onChange={(rows) => {
                app.project.sampleSheet = rows;
                app.activeProject.sampleSheetConfirmed = false;
                app.save();
              }}
            />
            {#if sampleSheetIssues.length}<div class="mt-3 text-xs text-destructive">{sampleSheetIssues[0]}</div>{/if}
          </CardContent>
        </Card>

        <Card class="section-panel">
          <CardHeader class="flex-row items-center justify-between">
            <div>
              <CardTitle>2. Reference genome</CardTitle>
            </div>
            <Button
              variant={app.activeProject.referenceConfirmed ? 'success' : 'default'}
              disabled={!app.project.reference}
              onclick={() => {
                app.activeProject.referenceConfirmed = true;
                app.save();
              }}
            >
              <ClipboardCheck class="h-4 w-4" />
              {app.activeProject.referenceConfirmed ? 'Confirmed' : 'Confirm reference'}
            </Button>
          </CardHeader>
          <CardContent>
            <code class="detected-input-path">{app.project.reference || 'No FASTA detected'}</code>
          </CardContent>
        </Card>

        <Card class="section-panel">
          <CardHeader class="flex-row items-center justify-between">
            <div>
              <CardTitle>3. Annotation</CardTitle>
            </div>
            <Button
              variant={app.activeProject.annotationConfirmed ? 'success' : 'default'}
              disabled={!app.project.annotation}
              onclick={() => {
                app.activeProject.annotationConfirmed = true;
                app.save();
              }}
            >
              <ClipboardCheck class="h-4 w-4" />
              {app.activeProject.annotationConfirmed ? 'Confirmed' : 'Confirm annotation'}
            </Button>
          </CardHeader>
          <CardContent>
            <code class="detected-input-path">{app.project.annotation || 'No GTF/GFF3 detected'}</code>
          </CardContent>
        </Card>
      {/if}
      <div class="step-actions step-actions-split">
        <Button variant="outline" onclick={() => (activeTab = 'details')}><ArrowLeft class="h-4 w-4" /> Project setup</Button>
        <Button onclick={() => (activeTab = 'configure')}>
          Continue to configure <ArrowRight class="h-4 w-4" />
        </Button>
      </div>
    </div>
  {:else}
    <div class="space-y-4">
      <Card class="section-panel">
        <CardHeader class="flex-row items-center justify-between">
          <div>
            <CardTitle>Pipeline settings</CardTitle>
            <CardDescription>{pipeline.repo} · version {app.project.pipelineVersion}</CardDescription>
          </div>
          <Button variant="ghost" size="sm" onclick={() => (showAdvanced = !showAdvanced)}>
            {showAdvanced ? 'Hide' : 'Show'} settings
            {#if showAdvanced}<ChevronUp class="h-4 w-4" />{:else}<ChevronDown class="h-4 w-4" />{/if}
          </Button>
        </CardHeader>
        {#if showAdvanced}
          <CardContent>
            {#if app.project.settings.pipeline === 'rnaseq'}
              <RnaseqSettingsPanel bind:settings={app.project.settings.rnaseq} />
            {:else}
              <CutAndRunSettingsPanel bind:settings={app.project.settings.cutandrun} />
            {/if}
          </CardContent>
        {/if}
        <CardContent class="pt-0">
          <div class="pipeline-confirm-action">
            <Button
              variant={pipelineConfirmed ? 'success' : 'outline'}
              onclick={() => {
                app.activeProject.pipelineSettingsConfirmed = pipelineSettingsSignature;
                app.save();
              }}
            >
              <ClipboardCheck class="h-4 w-4" />
              {pipelineConfirmed ? 'Pipeline confirmed' : 'Confirm pipeline'}
            </Button>
          </div>
        </CardContent>
      </Card>

    </div>
  {/if}
    </section>
  </div>

  {#if activeTab === 'configure'}
  <div class={`create-project-action ${scienceLocked ? 'setup-locked' : ''}`}>
      <div class="create-project-issues">
        {#if generationIssues.length}
          <div class="flex items-start gap-2 rounded-lg border border-warning/30 bg-warning/10 p-3 text-xs text-warning">
            <AlertTriangle class="mt-0.5 h-3 w-3 shrink-0" />
            <div>
              <div class="mb-1 font-semibold">Complete before creating</div>
              <ul class="space-y-1">{#each generationIssues as issue}<li>{issue}</li>{/each}</ul>
            </div>
          </div>
        {/if}
      </div>
        <Button class="create-project-button" onclick={createProject} disabled={generationIssues.length > 0 || generating}>
          {#if generating}<Loader2 class="h-4 w-4 animate-spin" />{:else}<Sparkles class="h-4 w-4" />{/if}
          {prepareStatus === 'uploading' ? `Creating project ${uploadProgress == null ? '' : `${uploadProgress.toFixed(0)}%`}` : 'Create project'}
        </Button>
  </div>

  {#if genResult}
    <Card class="project-created border-success/40">
      <CardContent class="flex items-center justify-between gap-4 py-5">
        <div>
          <div class="flex items-center gap-2 font-medium text-success">
            <FileCheck2 class="h-4 w-4" /> {genResult.count} files generated
          </div>
          <div class="mt-1 text-xs text-muted-foreground">
            {prepareStatus === 'ready' ? 'Local package created. HPC folder created.' : 'Local package created. Uploading to HPC.'}
          </div>
          <div class="mt-3 grid gap-2 text-xs">
            <div>
              <div class="mb-1 font-semibold text-muted-foreground">Local workspace</div>
              <code class="block break-all rounded-lg bg-[#F8FCF9] px-3 py-2 font-mono text-muted-foreground">{localProjectFolder}</code>
            </div>
            <div>
              <div class="mb-1 font-semibold text-muted-foreground">HPC workspace</div>
              <code class="block break-all rounded-lg bg-[#F8FBFD] px-3 py-2 font-mono text-muted-foreground">{app.remoteProjectDir || hpcRunFolder}</code>
            </div>
          </div>
        </div>
        <Button onclick={() => goto('/monitor')}>Continue to Run →</Button>
      </CardContent>
    </Card>
  {/if}
  {/if}
</div>

<style>
  .create-workspace { display: grid; grid-template-columns: 11.5rem minmax(0, 1fr); align-items: start; gap: 1.25rem; max-width: 1400px; }

  .locked-project { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border-left: 4px solid #c68a32; background: #fffaf0; padding: .85rem 1rem; }
  .locked-project strong, .locked-project span { display: block; } .locked-project strong { color: #6f4b11; font-size: .82rem; } .locked-project span { margin-top: .18rem; color: #88662d; font-size: .74rem; }
  .setup-locked { pointer-events: none; opacity: .52; filter: grayscale(.18); }
  .setup-locked :global(button), .setup-locked :global(input), .setup-locked :global(select), .setup-locked :global(textarea) { cursor: not-allowed; }


  :global(.section-panel) {
    border-color: #c9dae2;
    border-radius: 6px;
    box-shadow: none;
  }

  .create-content :global(.section-panel > div:first-child) {
    padding: 1.35rem 1.5rem 0.9rem;
  }

  .create-content :global(.section-panel > div:last-child) {
    padding: 0 1.5rem 1.5rem;
  }

  .analysis-panel {
    border-block: 1px solid #d6e3e7;
    padding: 0.8rem 0 1rem;
  }

  .analysis-heading {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 0.75rem;
    margin-bottom: 0.65rem;
  }

  .field-label { font-size: 0.86rem; font-weight: 700; }
  .step-actions { display: flex; justify-content: flex-end; gap: .75rem; padding-top: .5rem; }
  .step-actions-split { align-items: center; justify-content: space-between; }
  .detected-input-path { display: block; overflow-wrap: anywhere; border-left: 3px solid #9dc7dd; background: #f7fbfc; padding: .7rem .8rem; color: #365161; font-size: .74rem; line-height: 1.5; }

  .workspace-path-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .75rem; }
  .workspace-editor-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .9rem; border-top: 1px solid #d6e3e7; padding-top: 1rem; }
  .pipeline-confirm-action { display: flex; justify-content: flex-end; border-top: 1px solid #d6e3e7; margin-top: 1rem; padding-top: 1rem; }
  .workspace-path-grid > div { border-left: 3px solid #9dc7dd; background: #f7fbfc; padding: .65rem .75rem; }
  .workspace-path-grid span, .workspace-path-grid code { display: block; }
  .workspace-path-grid span { color: #5c7785; font-size: .65rem; font-weight: 850; letter-spacing: .07em; text-transform: uppercase; }
  .workspace-path-grid code { overflow-wrap: anywhere; margin-top: .32rem; color: #365161; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .69rem; line-height: 1.45; }

  .scan-action { display: flex; justify-content: flex-end; margin-top: 1rem; padding-top: .9rem; border-top: 1px solid #d6e3e7; }

  .create-project-action { display: grid; gap: .85rem; padding-top: .35rem; }
  .create-project-action, :global(.project-created) { max-width: calc(1400px - 11.5rem - 1.25rem); margin-left: calc(11.5rem + 1.25rem); }
  .create-project-issues { min-height: 0; }
  :global(.create-project-button) { width: 100%; min-height: 3.4rem; font-size: 1rem; font-weight: 800; }
  :global(.project-created) { border-left: 4px solid #3d9f3c; }

  @media (max-width: 860px) {
    .create-workspace { grid-template-columns: 1fr; }
    .create-project-action, :global(.project-created) { margin-left: 0; }
  }

  @media (max-width: 640px) {
    .workspace-path-grid, .workspace-editor-grid { grid-template-columns: 1fr; }

  }
</style>
