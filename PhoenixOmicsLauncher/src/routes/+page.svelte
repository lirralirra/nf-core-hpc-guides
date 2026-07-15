<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import {
    Card, CardHeader, CardTitle, CardContent,
    Button, Input, Select
  } from '$lib/components/ui';
  import Field from '$lib/components/Field.svelte';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import PathPicker from '$lib/components/PathPicker.svelte';
  import SampleSheetEditor from '$lib/components/SampleSheetEditor.svelte';
  import ProjectFlowRail from '$lib/components/ProjectFlowRail.svelte';
  import WorkflowSection from '$lib/components/WorkflowSection.svelte';
  import OperationAction from '$lib/components/OperationAction.svelte';
  import RnaseqSettingsPanel from '$lib/components/RnaseqSettingsPanel.svelte';
  import CutAndRunSettingsPanel from '$lib/components/CutAndRunSettingsPanel.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { getPipeline, pipelineOptions } from '$lib/pipelines';
  import type { NotificationMode, PipelineId, ReferenceAnnotationValidation } from '$lib/types';
  import { scanFastq, validateReferenceAnnotation, fastaAssemblySize, generateProject, pickFolder, startUpload, saveProjectManifest } from '$lib/tauri/api';
  import { slugify } from '$lib/utils';
  import { revealNextStep } from '$lib/utils/flowNavigation';
  import {
    cleanFolderName,
    destinationDraft,
    destinationIsComplete,
    destinationIsConfirmed,
    inputReviewKey,
    localProjectDir,
    pipelineReviewKey,
    workflowCapabilities
  } from '$lib/domain/projectWorkflow.js';
  import {
    ScanLine, Sparkles, Loader2, ChevronDown, FileCheck2,
    AlertTriangle,
    ClipboardCheck, ArrowLeft, ArrowRight, RefreshCcw
  } from 'lucide-svelte';

  type CreateTab = 'details' | 'validate' | 'create';

  let scanning = $state(false);
  let validatingInputFiles = $state(false);
  let generating = $state(false);
  let editingSampleSheet = $state(false);
  let samplesExpanded = $state(false);
  let scanError = $state<string | null>(null);
  const requestedStep = page.url.searchParams.get('step');
  let activeTab = $state<CreateTab>(requestedStep === 'create' ? 'create' : requestedStep === 'inputs' ? 'validate' : 'details');
  let genResult = $state<{ dir: string; count: number } | null>(null);
  let prepareStatus = $state<'idle' | 'creating' | 'local_ready' | 'uploading' | 'ready' | 'failed'>('idle');
  let uploadProgress = $state<number | null>(null);
  let inputFileValidation = $state<ReferenceAnnotationValidation | null>(null);
  let validatedFileSignature = $state('');
  let macsGenomeSizeSignature = $state('');

  const analysisOptions = pipelineOptions();
  const notificationOptions = [
    { value: 'action_and_complete', label: 'Action required + run complete' },
    { value: 'action_only', label: 'Action required only' },
    { value: 'complete_only', label: 'Run complete only' },
    { value: 'none', label: 'No email notifications' }
  ];

  const pipeline = $derived(getPipeline(app.project.pipeline));
  const hpcProjectFolder = $derived(app.connection?.ok ? app.activeProject.hpcWorkspaceParent.trim() : '');
  const currentDestination = $derived(destinationDraft({
    alias: app.connection?.ok ? app.selectedAlias : '',
    userId: app.connection?.ok ? app.connection.userId : '',
    parent: hpcProjectFolder,
    runName: app.project.hpcProjectName,
    projectName: app.project.name
  }));
  const hpcRunFolder = $derived(currentDestination.remoteDir);
  const hpcDestinationConfirmed = $derived(
    destinationIsConfirmed(app.activeProject.hpcDestinationConfirmed, currentDestination)
  );
  const localProjectFolder = $derived(localProjectDir(app.activeProject.localWorkspaceParent, app.project.name));
  const projectNameSlug = $derived(app.project.name ? slugify(app.project.name) : '');
  const pipelineSettingsSignature = $derived(pipelineReviewKey(app.project));
  const projectFileSignature = $derived(JSON.stringify({
    pipeline: pipelineSettingsSignature,
    name: app.project.name,
    hpcProjectName: app.project.hpcProjectName
  }));
  const pipelineConfirmed = $derived(app.activeProject.pipelineSettingsConfirmed === pipelineSettingsSignature);
  const sampleSheetRows = $derived(app.project.sampleSheet);
  const scannedSampleIds = $derived(app.scan?.samples.map((sample) => sample.sample) ?? []);
  const visibleSampleIds = $derived(samplesExpanded ? scannedSampleIds : scannedSampleIds.slice(0, 3));
  const pairedSampleCount = $derived(app.scan?.samples.filter((sample) => sample.paired).length ?? 0);
  const selectedFileSignature = $derived(`${app.project.reference}\u0000${app.project.annotation}`);
  const selectedFilesChecked = $derived(Boolean(inputFileValidation && validatedFileSignature === selectedFileSignature));
  const referenceCheck = $derived(selectedFilesChecked ? inputFileValidation?.reference ?? null : null);
  const annotationCheck = $derived(selectedFilesChecked ? inputFileValidation?.annotation ?? null : null);
  const compatibilityCheck = $derived(selectedFilesChecked ? inputFileValidation?.compatible ?? null : null);
  const filesValidated = $derived(
    Boolean(
      selectedFilesChecked
      && referenceCheck?.state === 'valid'
      && annotationCheck?.state === 'valid'
      && compatibilityCheck?.state === 'valid'
      && app.project.sampleSheet.length
    )
  );
  const macsGenomeSize = $derived.by(() => {
    if (app.project.settings.pipeline !== 'cutandrun') return null;
    if (macsGenomeSizeSignature !== app.project.reference) return null;
    return app.project.settings.cutandrun.effectiveGenomeSize;
  });
  const notificationEmailValid = $derived(
    app.project.notificationMode === 'none'
    || /^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$/.test(app.project.email ?? '')
  );
  const sampleSheetMatchesScan = $derived.by(() => {
    if (!app.scan || sampleSheetRows.length !== app.scan.samples.length) return false;
    const scannedFiles = new Set(app.scan.samples.flatMap((sample) => [sample.fastq1, sample.fastq2].filter(Boolean)));
    return sampleSheetRows.every((row) => scannedFiles.has(row.fastq1) && (!row.fastq2 || scannedFiles.has(row.fastq2)));
  });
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
  const inputValidationIssues = $derived.by(() => {
    const issues: string[] = [];
    if (!app.project.localFastqFolder) issues.push('Choose an inputs folder.');
    if (!app.scan) issues.push('Scan the inputs folder.');
    if (app.scan && app.scan.samples.length === 0) issues.push('No FASTQ samples were found.');
    if (app.scan?.duplicates.length) issues.push('Resolve duplicate FASTQ sample IDs.');
    if (app.scan?.missingMates.length) issues.push('Resolve FASTQ files without a matching R1/R2 mate.');
    if (app.scan && app.project.sampleSheet.length === 0) issues.push('Validate files and generate the samplesheet.');
    if (app.project.sampleSheet.length && sampleSheetIssues.length) issues.push(sampleSheetIssues[0]);
    if (!app.project.reference) issues.push('Choose a reference FASTA.');
    if (!app.project.annotation) issues.push('Choose an annotation GTF/GFF3.');
    if (app.project.pipeline === 'cutandrun' && app.project.annotationType !== 'gtf') issues.push('CUT&RUN requires a GTF annotation.');
    if (app.project.reference && app.project.annotation && !selectedFilesChecked) issues.push('Validate reference and annotation.');
    if (referenceCheck && referenceCheck.state !== 'valid') issues.push(referenceCheck.message);
    if (annotationCheck && annotationCheck.state !== 'valid') issues.push(annotationCheck.message);
    if (compatibilityCheck && compatibilityCheck.state !== 'valid') issues.push(compatibilityCheck.message);
    return issues;
  });
  const inputValidationSignature = $derived(inputReviewKey(app.project, app.scan));
  const inputsConfirmed = $derived(
    inputValidationIssues.length === 0 && app.activeProject.inputValidationConfirmed === inputValidationSignature
  );
  const generatedFilesCurrent = $derived(Boolean(
    app.generatedDir
    && app.activeProject.generatedInputSignature === inputValidationSignature
    && app.activeProject.generatedPipelineSignature === projectFileSignature
  ));
  const workflow = $derived(workflowCapabilities({
    projectName: app.project.name,
    pipelineConfirmed,
    localProjectReady: generatedFilesCurrent,
    sshReady: Boolean(app.connection?.ok && app.selectedAlias),
    destinationConfirmed: hpcDestinationConfirmed,
    hpcUploaded: app.hpcPrepared,
    environmentState: app.environment()?.state
  }));
  const generationIssues = $derived.by(() => {
    const issues: string[] = [];
    if (!app.project.name) issues.push('Project setup: enter a project name.');
    for (const issue of inputValidationIssues) issues.push(`Inputs validation: ${issue}`);
    if (inputValidationIssues.length === 0 && !inputsConfirmed) issues.push('Inputs validation: confirm the complete input set.');
    if (app.project.settings.pipeline === 'cutandrun') {
      const settings = app.project.settings.cutandrun;
      if (settings.normalisationMode === 'Spikein' && !settings.spikeinFasta) {
        issues.push('Pipeline settings: choose a local spike-in FASTA, or change Normalisation away from Spike-in.');
      }
      if (settings.useControl && !sampleSheetRows.some((row) => row.control?.trim())) issues.push('Inputs validation: assign an IgG control or turn off Use IgG control.');
    }
    if (!pipelineConfirmed) issues.push('Pipeline settings: confirm the selected settings.');
    return issues;
  });
  const uploadIssues = $derived.by(() => {
    const issues: string[] = [];
    if (!app.generatedDir || !generatedFilesCurrent) issues.push('Create or update the Local project first.');
    if (!app.connection?.ok || !app.selectedAlias) issues.push('Test SSH in Prerequisites.');
    if (app.connection?.ok && !hpcDestinationConfirmed) issues.push('Confirm the HPC destination.');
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
      app.project.sampleSheet = [];
      app.activeProject.inputValidationConfirmed = null;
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

  function updateAnnotationType() {
    if (!app.project.annotation) return;
    const inferred = app.project.annotation.toLowerCase().includes('.gff') ? 'gff' : 'gtf';
    if (app.project.annotationType !== inferred) app.project.annotationType = inferred;
  }

  async function validateSelectedInputFiles() {
    if (!app.project.reference || !app.project.annotation) {
      inputFileValidation = null;
      validatedFileSignature = '';
      return;
    }
    validatingInputFiles = true;
    scanError = null;
    try {
      const signature = selectedFileSignature;
      const result = await validateReferenceAnnotation(app.project.reference, app.project.annotation);
      inputFileValidation = result;
      validatedFileSignature = signature;
      await refreshMacsGenomeSize(result.reference.state === 'valid');
      if (
        app.scan
        && app.scan.duplicates.length === 0
        && app.scan.missingMates.length === 0
        && result.reference.state === 'valid'
        && result.annotation.state === 'valid'
        && result.compatible.state === 'valid'
      ) {
        app.project.sampleSheet = app.scan.samples.map((sample) => ({ ...sample }));
        revealNextStep('samplesheet-review');
      }
    } catch (e) {
      inputFileValidation = null;
      validatedFileSignature = '';
      scanError = String(e);
    } finally {
      validatingInputFiles = false;
    }
  }

  async function createProject() {
    generating = true; prepareStatus = 'creating'; scanError = null;
    try {
      const outputDir = app.activeProject.localWorkspaceParent;
      if (!outputDir) throw new Error('Choose a local workspace parent before creating this project.');
      const res = await generateProject(app.project, outputDir);
      app.generatedDir = res.projectDir;
      genResult = { dir: res.projectDir, count: res.files.length };
      app.activeProject.generatedInputSignature = inputValidationSignature;
      app.activeProject.generatedPipelineSignature = projectFileSignature;
      app.hpcPrepared = false;
      app.activeProject.preparedWorkspace = null;
      await saveProjectManifest(app.generatedDir, JSON.parse(JSON.stringify(app.activeProject)));
      app.save();
      prepareStatus = 'local_ready';
      revealNextStep('project-created');
    } catch (e) {
      prepareStatus = app.generatedDir ? 'local_ready' : 'idle';
      scanError = String(e);
    }
    finally { generating = false; }
  }

  async function uploadProject() {
    const alias = app.selectedAlias;
    if (!alias || !app.generatedDir || !hpcRunFolder || !workflow.canUpload) return;
    generating = true;
    prepareStatus = 'uploading';
    scanError = null;
    try {
      const target = hpcRunFolder;
      const continuingSameDestination = target === app.remoteProjectDir;
      app.remoteProjectDir = target;
      await startUpload(app.generatedDir, alias, target, (progress) => {
        uploadProgress = progress.percent;
      }, continuingSameDestination);
      app.hpcPrepared = true;
      app.activeProject.preparedWorkspace = {
        localProjectDir: app.generatedDir,
        remoteProjectDir: app.remoteProjectDir,
        destination: { ...currentDestination, confirmedAt: new Date().toISOString() },
        preparedAt: new Date().toISOString(),
        fileCount: genResult?.count ?? 0
      };
      app.lifecycle = 'prepared';
      app.save();
      prepareStatus = 'ready';
      revealNextStep('project-next-step');
    } catch (cause) {
      prepareStatus = 'failed';
      scanError = String(cause).replace(/^Error:\s*/, '');
    } finally {
      generating = false;
    }
  }

  function updateProjectName(value: string) {
    const previousSlug = app.project.name ? slugify(app.project.name) : '';
    const runFolderWasAutomatic = !app.project.hpcProjectName || app.project.hpcProjectName === previousSlug;
    app.project.name = value;
    if (runFolderWasAutomatic) app.project.hpcProjectName = value ? slugify(value) : '';
  }

  function useProjectNameForRunFolder() {
    app.project.hpcProjectName = cleanFolderName(app.project.name);
    app.save();
  }

  function confirmProjectInfo() {
    app.activeProject.hpcDestinationConfirmed = { ...currentDestination, confirmedAt: new Date().toISOString() };
    app.save();
    revealNextStep('email-notification');
  }

  function confirmSamplesheet() {
    app.activeProject.inputValidationConfirmed = inputValidationSignature;
    app.save();
    revealNextStep('inputs-next-step');
  }

  function confirmPipeline() {
    app.activeProject.pipelineSettingsConfirmed = pipelineSettingsSignature;
    app.save();
    revealNextStep('create-project');
  }

  async function refreshMacsGenomeSize(referenceIsValid = selectedFilesChecked && referenceCheck?.state === 'valid') {
    macsGenomeSizeSignature = '';
    if (
      app.project.settings.pipeline !== 'cutandrun'
      || !app.project.settings.cutandrun.peakCaller.includes('macs2')
      || !referenceIsValid
    ) return;
    try {
      const bases = await fastaAssemblySize(app.project.reference);
      app.project.settings.cutandrun.effectiveGenomeSize = String(bases);
      macsGenomeSizeSignature = app.project.reference;
      app.save();
    } catch (error) {
      scanError = String(error).replace(/^Error:\s*/, '');
    }
  }

  // Keep the in-progress scientific setup when moving between steps or projects.
  $effect(() => {
    JSON.stringify(app.projects);
    app.save();
  });

  $effect(() => {
    if (!app.generatedDir || !app.hpcPrepared) return;
    if (!generatedFilesCurrent || (app.connection?.ok && !hpcDestinationConfirmed)) {
      app.hpcPrepared = false;
      app.activeProject.preparedWorkspace = null;
      prepareStatus = 'local_ready';
      app.save();
    }
  });

  $effect(() => {
    app.project.annotation;
    updateAnnotationType();
  });

  onMount(() => {
    const record = app.activeProject;
    if (record.generatedDir && !record.hpcPrepared) {
      genResult = { dir: record.generatedDir, count: record.preparedWorkspace?.fileCount ?? 0 };
      prepareStatus = 'local_ready';
    } else if (record.hpcPrepared) {
      prepareStatus = 'ready';
    }
    if (!page.url.searchParams.has('new') && !page.url.searchParams.has('open')) void goto('/projects');
  });
</script>

<div class="space-y-5">
  {#if scanError}
    <div class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">{scanError}</div>
  {/if}

  <div class="create-workspace">
    <ProjectFlowRail
      active={activeTab === 'details' ? 'setup' : activeTab === 'validate' ? 'inputs' : 'create'}
      onSelect={(step) => {
        if (step === 'setup') activeTab = 'details';
        else if (step === 'inputs') activeTab = 'validate';
        else if (step === 'create') activeTab = 'create';
        else if (step === 'run') goto('/monitor');
        else goto('/results');
      }}
    />

    <section class="create-content min-w-0 space-y-4">
    {#if activeTab === 'details'}
    <div class="setup-stack">
        <section class="setup-group analysis-group">
          <header><span>1</span><h2>Choose analysis</h2></header>
          <Select id="analysis" value={app.project.pipeline} options={analysisOptions} onchange={(id) => app.setPipeline(id as PipelineId)} />
          <div id="pipeline-settings" class="pipeline-settings">
            <div class="pipeline-settings-heading"><span>Pipeline settings</span><code>{pipeline.repo} · {app.project.pipelineVersion}</code></div>
            {#if app.project.settings.pipeline === 'rnaseq'}
              <RnaseqSettingsPanel bind:settings={app.project.settings.rnaseq} />
            {:else}
              <CutAndRunSettingsPanel bind:settings={app.project.settings.cutandrun} {macsGenomeSize} onPeakCallerChange={refreshMacsGenomeSize} />
            {/if}
            <div class="pipeline-confirm-action">
              <Button class="task-action" variant={pipelineConfirmed ? 'success' : 'action'} onclick={confirmPipeline}>
                <ClipboardCheck class="h-4 w-4" />
                {pipelineConfirmed ? 'Pipeline confirmed' : 'Confirm pipeline'}
              </Button>
            </div>
          </div>
        </section>

        <section class="setup-group project-group">
          <header><span>2</span><h2>Project info</h2></header>
          <div class="project-fields">
            <Field label="Project name" htmlFor="pname">
              <div class="project-field-control">
                <Input id="pname" value={app.project.name} oninput={(e) => updateProjectName((e.currentTarget as HTMLInputElement).value)} placeholder="oat_leaf_timecourse" spellcheck={false} />
                <span class="field-control-slot" aria-hidden="true"></span>
              </div>
            </Field>
            <Field label="HPC run folder name" htmlFor="hname" hint="Specific run folder under the selected HPC parent. If empty, the project name is used.">
              <div class="project-field-control">
                <Input id="hname" bind:value={app.project.hpcProjectName} placeholder={projectNameSlug || 'my_project'} spellcheck={false} />
                <Button type="button" variant="outline" size="icon" class="shrink-0" title="Use the project name for the run folder" aria-label="Use project name for HPC run folder" disabled={!projectNameSlug || app.project.hpcProjectName === projectNameSlug} onclick={useProjectNameForRunFolder}><RefreshCcw class="h-4 w-4" /></Button>
              </div>
            </Field>
            <Field label="Local parent folder" htmlFor="local-parent" hint="Created during Create project. Original FASTQ files stay in the input folder.">
              <PathPicker id="local-parent" bind:value={app.activeProject.localWorkspaceParent} kind="folder" placeholder="~/GingerIsland/projects" />
            </Field>
            <Field label="HPC parent folder" htmlFor="hpc-parent" hint="Initialized from the SSH account. You can choose another parent folder.">
              <div class="project-field-control">
                <Input id="hpc-parent" value={app.activeProject.hpcWorkspaceParent} disabled={!app.connection?.ok} placeholder="Test SSH to detect the default folder" oninput={(event) => { app.activeProject.hpcWorkspaceParent = event.currentTarget.value; app.save(); }} />
                <span class="field-control-slot" aria-hidden="true"></span>
              </div>
            </Field>
          </div>
          <div class="workspace-path-grid">
            <div><span>Local project folder</span><code>{localProjectFolder}</code></div>
            <div><span>HPC run folder</span><code>{hpcRunFolder || 'Awaiting SSH account detection'}</code></div>
          </div>
          <div class="destination-confirmation">
            <Button class="task-action" variant={hpcDestinationConfirmed ? 'success' : 'action'} disabled={!app.connection?.ok || !destinationIsComplete(currentDestination)} onclick={confirmProjectInfo}>
              <ClipboardCheck class="h-4 w-4" />{hpcDestinationConfirmed ? 'Project info confirmed' : 'Confirm project info'}
            </Button>
          </div>
        </section>

        <section id="email-notification" class="setup-group notification-group">
          <header><span>3</span><h2>Email notification</h2><InfoTip text="Editable at any time. Changes apply to future Pilot, Full, and Resume submissions; a job already submitted to SLURM keeps its current notification settings." /></header>
          <div class="notification-fields">
            <Field label="Notify me" htmlFor="notification-mode">
              <Select id="notification-mode" value={app.project.notificationMode} options={notificationOptions} onchange={(value) => { app.project.notificationMode = value as NotificationMode; if (value !== 'none' && !app.project.email && app.connection?.userId) { app.project.email = `${app.connection.userId}@adelaide.edu.au`; app.project.notificationEmailAuto = true; } app.save(); }} />
            </Field>
            <Field label="Email" htmlFor="email">
              <Input id="email" type="email" autocomplete="email" value={app.project.email ?? ''} disabled={app.project.notificationMode === 'none'} oninput={(e) => { app.project.email = (e.currentTarget as HTMLInputElement).value || null; app.project.notificationEmailAuto = false; app.save(); }} placeholder={app.connection?.userId ? `${app.connection.userId}@adelaide.edu.au` : 'you@adelaide.edu.au'} />
            </Field>
          </div>
          {#if !notificationEmailValid}<span class="notification-error">Enter a valid email or choose No email notifications.</span>{/if}
        </section>

        <div class="step-actions">
          <Button onclick={() => (activeTab = 'validate')} disabled={!workflow.canContinueToInputs || !notificationEmailValid}>
            Continue to inputs <ArrowRight class="h-4 w-4" />
          </Button>
        </div>
    </div>
  {:else if activeTab === 'validate'}
    <div class="space-y-4">
      <Card class="section-panel overflow-hidden">
        <CardHeader>
          <div class="title-with-tip"><CardTitle>Input folder</CardTitle><InfoTip text="Choose the folder containing FASTQ files. Reference and annotation files may be in this folder or selected after scanning." /></div>
        </CardHeader>
        <CardContent>
          <PathPicker id="fq" bind:value={app.project.localFastqFolder} kind="folder" placeholder="/path/to/project_inputs" />
          <div class="scan-action">
            <OperationAction class="task-action" operation="folderScan" phase={scanning ? 'working' : app.scan ? 'done' : 'action'} onclick={scan} doneDisabled={false}>
              {#snippet icon()}<ScanLine class="h-4 w-4" />{/snippet}
            </OperationAction>
          </div>
        </CardContent>
      </Card>

      {#if app.scan}
        <section class="validation-stage">
          <header class="validation-stage-heading">
            <div class="title-with-tip"><h2>Inputs validation</h2><InfoTip text="Review reads, reference, annotation, and the generated samplesheet together. Confirmation records this exact input set." /></div>
          </header>
            <div class="input-validation-grid">
              <WorkflowSection number={1} title="Sequencing reads" status={app.scan.duplicates.length || app.scan.missingMates.length ? 'Attention' : 'Ready'} tone={app.scan.duplicates.length || app.scan.missingMates.length ? 'attention' : 'ready'}>
                <div class="reads-review-line">
                  <div class="scan-summary">
                    <div class="scan-summary-count"><span class="metric-value">{app.scan.samples.length}</span><span>Sample IDs</span></div>
                    <div class="scan-summary-count"><span class="metric-value">{pairedSampleCount}/{app.scan.samples.length}</span><span>Complete R1/R2 pairs</span></div>
                    <div class="scan-summary-count"><span class="metric-value">{app.scan.fastqFiles.length}</span><span>FASTQ files</span></div>
                  </div>
                  <div class="scan-sample-list" aria-label="Detected sample IDs">
                    {#each visibleSampleIds as sample}<code>{sample}</code>{/each}
                    {#if scannedSampleIds.length > 3}
                      <button class="sample-disclosure" type="button" onclick={() => (samplesExpanded = !samplesExpanded)}>
                        <ChevronDown class={`h-4 w-4 ${samplesExpanded ? 'sample-list-expanded' : ''}`} />
                        {samplesExpanded ? 'Show fewer samples' : `Show all ${scannedSampleIds.length} samples`}
                      </button>
                    {/if}
                  </div>
                </div>
                {#if app.scan.duplicates.length || app.scan.missingMates.length}
                  <div class="scan-problem-list">
                    {#if app.scan.duplicates.length}<p><AlertTriangle class="h-4 w-4" /> Duplicate sample IDs: {app.scan.duplicates.join(', ')}</p>{/if}
                    {#if app.scan.missingMates.length}<p><AlertTriangle class="h-4 w-4" /> Missing R1/R2 mate: {app.scan.missingMates.join(', ')}</p>{/if}
                  </div>
                {:else}
                  <p class="scan-passed"><FileCheck2 class="h-4 w-4" /> Each detected sample has one complete R1/R2 pair.</p>
                {/if}
              </WorkflowSection>

              <WorkflowSection number={2} title="Reference genome" status={referenceCheck?.state === 'valid' ? 'Valid' : referenceCheck?.state === 'invalid' ? 'Check file' : undefined} tone={referenceCheck?.state === 'valid' ? 'ready' : referenceCheck?.state === 'invalid' ? 'attention' : 'neutral'}>
                <PathPicker bind:value={app.project.reference} kind="file" placeholder="Choose genome FASTA" />
              </WorkflowSection>

              <WorkflowSection number={3} title="Annotation" status={annotationCheck?.state === 'valid' && compatibilityCheck?.state === 'valid' ? 'Valid' : annotationCheck?.state === 'invalid' || compatibilityCheck?.state === 'invalid' ? 'Check file' : undefined} tone={annotationCheck?.state === 'valid' && compatibilityCheck?.state === 'valid' ? 'ready' : annotationCheck?.state === 'invalid' || compatibilityCheck?.state === 'invalid' ? 'attention' : 'neutral'}>
                <PathPicker bind:value={app.project.annotation} kind="file" placeholder="Choose annotation GTF or GFF3" />
              </WorkflowSection>
            </div>
            <div class="file-validation-action">
              <OperationAction class="task-action" operation="inputValidate" phase={validatingInputFiles ? 'working' : filesValidated ? 'done' : 'action'} onclick={validateSelectedInputFiles} disabled={!app.project.reference || !app.project.annotation}>
                {#snippet icon()}<FileCheck2 class="h-4 w-4" />{/snippet}
              </OperationAction>
            </div>
        </section>

        {#if app.project.sampleSheet.length}
        <div id="samplesheet-review">
        <Card class="section-panel overflow-hidden">
          <CardHeader class="flex-row items-center justify-between">
            <div class="title-with-tip"><CardTitle>Generated samplesheet</CardTitle><InfoTip text="Each row must point to FASTQ files found in the current scan." /></div>
            <div class="flex items-center gap-2">
              <Button variant="outline" size="sm" onclick={() => (editingSampleSheet = !editingSampleSheet)}>{editingSampleSheet ? 'Done editing' : 'Edit sample sheet'}</Button>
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
                app.save();
              }}
            />
            {#if sampleSheetIssues.length}<div class="mt-3 text-sm text-destructive">{sampleSheetIssues[0]}</div>{/if}
          </CardContent>
        </Card>
        </div>

        <div class="input-confirm-action">
          {#if inputValidationIssues.length}
            <ul class="input-review-issues">{#each inputValidationIssues as issue}<li><AlertTriangle class="h-4 w-4" /> {issue}</li>{/each}</ul>
          {/if}
          <Button
            class="task-action input-confirm-button"
            size="lg"
            variant={inputsConfirmed ? 'success' : 'action'}
            disabled={inputValidationIssues.length > 0}
            title="Records the current FASTQ scan, samplesheet, reference, and annotation."
            onclick={confirmSamplesheet}
          >
            <ClipboardCheck class="h-4 w-4" />
            {inputsConfirmed ? 'Samplesheet verified' : 'Verify samplesheet'}
          </Button>
        </div>
        {/if}
      {/if}
      <div id="inputs-next-step" class="step-actions step-actions-split">
        <Button variant="outline" onclick={() => (activeTab = 'details')}><ArrowLeft class="h-4 w-4" /> Project setup</Button>
        <Button onclick={() => (activeTab = 'create')} disabled={!inputsConfirmed}>
          Continue to create project <ArrowRight class="h-4 w-4" />
        </Button>
      </div>
    </div>
  {:else if activeTab === 'create'}
    <div class="create-stage space-y-4">
      <section id="create-project" class="create-project-action">
        <div class="create-project-issues">
          {#if generationIssues.length}
            <div class="create-warning flex items-start gap-3 rounded-lg border border-warning/30 bg-warning/10 p-4 text-warning">
              <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
              <div>
                <div class="mb-1 font-medium">Action required</div>
                <ul class="space-y-1">{#each generationIssues as issue}<li>{issue}</li>{/each}</ul>
              </div>
            </div>
          {/if}
        </div>
        {#if generatedFilesCurrent}
          <div class="local-ready-status"><FileCheck2 class="h-4 w-4" /> Local project ready</div>
        {:else}
          <OperationAction operation={app.generatedDir ? 'projectUpdate' : 'projectCreate'} phase={generating ? 'working' : 'action'} class="task-action create-project-button" onclick={createProject} disabled={generationIssues.length > 0}>
            {#snippet icon()}<Sparkles class="h-4 w-4" />{/snippet}
          </OperationAction>
        {/if}
      </section>

      {#if genResult || generatedFilesCurrent}
        <div id="project-created">
          <Card class="project-created border-success/40">
            <CardContent class="project-created-content">
              <div class="project-created-summary">
                <div class="flex items-center gap-2 text-success">
                  <FileCheck2 class="h-4 w-4" /> Local project ready
                </div>
                <div class="project-paths">
                  <div>
                    <span>Local project</span><code>{localProjectFolder}</code>
                  </div>
                  <div>
                    <span>HPC project</span><code>{app.remoteProjectDir || hpcRunFolder || 'Not connected'}</code>
                  </div>
                </div>
              </div>
              <div class="project-created-actions">
                <OperationAction class="task-action" operation="projectUpload" phase={prepareStatus === 'uploading' ? 'working' : prepareStatus === 'ready' ? 'done' : 'action'} onclick={uploadProject} disabled={uploadIssues.length > 0 || generating}>
                  {#snippet icon()}<ArrowRight class="h-4 w-4" />{/snippet}
                </OperationAction>
                {#if prepareStatus === 'uploading' && uploadProgress != null}<span class="upload-status">{uploadProgress.toFixed(0)}%</span>{/if}
                {#if uploadIssues.length && prepareStatus !== 'ready'}<span class="upload-status">{uploadIssues[0]}</span>{/if}
              </div>
            </CardContent>
            {#if prepareStatus === 'ready'}
              <div id="project-next-step" class="project-next-step">
                {#if !workflow.canExecuteRun}
                  <button class="project-environment-link" type="button" onclick={() => goto('/settings')}><AlertTriangle class="h-4 w-4" /><span>Environment not ready</span><strong>Go to Prerequisites</strong></button>
                {/if}
                <Button onclick={() => goto('/monitor')}>Continue to Run <ArrowRight class="h-4 w-4" /></Button>
              </div>
            {/if}
          </Card>
        </div>
      {/if}
      <div class="step-actions step-actions-split">
        <Button variant="outline" onclick={() => (activeTab = 'validate')}><ArrowLeft class="h-4 w-4" /> Inputs validation</Button>
      </div>
    </div>
  {/if}
    </section>
  </div>
</div>

<style>
  .create-workspace { display: grid; grid-template-columns: var(--rail-width) minmax(0, 1fr); align-items: start; gap: 1.5rem; max-width: 1440px; }

  :global(.section-panel) {
    border-color: #c9dae2;
    border-radius: 6px;
    box-shadow: none;
  }

  .setup-stack { display: grid; gap: 1rem; }
  .setup-group { overflow: hidden; border: 1px solid hsl(var(--border)); border-radius: 6px; background: hsl(var(--card)); padding: 0 1.1rem 1.15rem; }
  .setup-group > header { display: flex; min-height: 4.1rem; align-items: center; gap: .55rem; border-bottom: 1px solid hsl(var(--border)); margin: 0 -1.1rem 1rem; background: hsl(var(--accent) / .48); padding: .75rem 1.1rem; }
  .setup-group > header > span { display: grid; width: 1.7rem; height: 1.7rem; place-items: center; border-radius: 50%; background: hsl(var(--accent)); color: hsl(var(--accent-foreground)); font-size: .78rem; font-weight: 500; }
  .setup-group h2 { color: hsl(var(--foreground)); font-size: 1rem; font-weight: 500; }
  .analysis-group { border-color: hsl(var(--primary) / .35); }
  .analysis-group > header { background: hsl(184 28% 93%); }
  .project-group > header { background: hsl(203 25% 95%); }
  .notification-group > header { background: hsl(264 18% 96%); }
  .project-fields, .notification-fields { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .9rem; }
  .workspace-path-grid { margin-top: .9rem; }
  .notification-fields { align-items: end; }
  .notification-error { display: block; margin-top: .6rem; color: #9a4c2d; font-size: .82rem; }
  .title-with-tip { display: inline-flex; align-items: center; gap: .45rem; }
  .step-actions { display: flex; justify-content: flex-end; gap: .75rem; padding-top: .5rem; }
  .step-actions-split { align-items: center; justify-content: space-between; }
  .workspace-path-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .75rem; }
  .project-field-control { display: grid; grid-template-columns: minmax(0, 1fr) 2.5rem; gap: .5rem; }
  .field-control-slot { display: block; }
  .pipeline-settings { display: grid; gap: 1rem; border-top: 1px solid hsl(var(--border)); margin-top: 1rem; padding-top: 1rem; }
  .pipeline-settings-heading { display: flex; align-items: baseline; justify-content: space-between; gap: 1rem; color: hsl(var(--foreground)); font-size: var(--ui-text-sm); }
  .pipeline-settings-heading > span { font-weight: 500; }
  .pipeline-settings-heading code { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .pipeline-confirm-action { display: flex; justify-content: center; border-top: 1px solid hsl(var(--border)); margin-top: 1rem; padding-top: 1.15rem; }
  .workspace-path-grid > div { border: 1px solid hsl(var(--border)); border-radius: 5px; background: hsl(var(--surface-subtle)); padding: .65rem .75rem; }
  .workspace-path-grid span, .workspace-path-grid code { display: block; }
  .workspace-path-grid span { color: hsl(var(--muted-foreground)); font-size: .8rem; font-weight: 500; text-transform: uppercase; }
  .workspace-path-grid code { overflow-wrap: anywhere; margin-top: .32rem; color: hsl(var(--foreground)); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .8rem; line-height: 1.5; }
  .destination-confirmation { display: flex; justify-content: center; border-top: 1px solid hsl(var(--border)); margin-top: .9rem; padding-top: 1.05rem; }
  .scan-action { display: flex; justify-content: center; margin-top: 1rem; padding-top: 1.05rem; border-top: 1px solid hsl(var(--border)); }
  .validation-stage { display: grid; gap: 1rem; }
  .validation-stage-heading { display: flex; align-items: center; min-height: 3.2rem; border-bottom: 1px solid hsl(var(--border)); padding: 0 .15rem .7rem; }
  .validation-stage-heading h2 { color: hsl(var(--foreground)); font-size: 1.05rem; font-weight: 500; }
  .input-validation-grid { display: grid; grid-template-columns: minmax(0, 1fr); gap: .85rem; }
  .reads-review-line { display: grid; grid-template-columns: minmax(26rem, auto) minmax(0, 1fr); align-items: center; gap: .9rem 1.15rem; }
  .scan-summary { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: .75rem; }
  .scan-summary-count { display: grid; gap: .1rem; border-right: 1px solid hsl(var(--border)); padding: .15rem .85rem .15rem 0; }
  .scan-summary-count:last-child { border-right: 0; }
  .scan-summary-count .metric-value { color: hsl(var(--foreground)); font-size: 1.3rem; font-weight: 600; line-height: 1.15; }
  .scan-summary-count > span:last-child { color: hsl(var(--muted-foreground)); font-size: .84rem; font-weight: 400; }
  .scan-sample-list { display: flex; min-width: 0; flex-wrap: wrap; align-items: center; gap: .35rem; }
  .scan-sample-list code { border: 1px solid hsl(var(--border)); border-radius: 3px; background: hsl(var(--surface-subtle)); padding: .32rem .5rem; color: hsl(var(--foreground)); font-size: .82rem; }
  .sample-disclosure { display: inline-flex; align-items: center; gap: .32rem; padding: .3rem .2rem; color: hsl(var(--primary)); font-size: var(--ui-text-sm); white-space: nowrap; }
  .sample-disclosure:hover { color: hsl(var(--primary-strong)); }
  :global(.sample-list-expanded) { transform: rotate(180deg); }
  .scan-passed, .scan-problem-list p { display: flex; align-items: flex-start; gap: .5rem; margin-top: .85rem; font-size: .9rem; line-height: 1.5; }
  .scan-passed { color: #28703b; }
  .scan-problem-list { color: #9a6618; }
  .scan-problem-list p + p { margin-top: .35rem; }
  .input-review-issues { display: grid; gap: .45rem; color: #9a6618; font-size: .9rem; line-height: 1.5; }
  .input-review-issues li { display: flex; align-items: flex-start; gap: .45rem; }
  .file-validation-action { display: flex; justify-content: center; border-top: 1px solid hsl(var(--border)); margin-top: .9rem; padding-top: 1.05rem; }
  .input-confirm-action { display: grid; justify-items: center; gap: .9rem; }
  .input-review-issues { justify-self: stretch; }
  :global(.input-confirm-button) { min-height: 3.5rem; font-size: 1.05rem; }

  .create-stage { min-width: 0; }
  .create-project-action { display: grid; justify-items: center; gap: 1rem; padding-top: .5rem; }
  .create-project-issues { width: 100%; min-height: 0; }
  .create-warning { font-size: .86rem; line-height: 1.55; }
  .create-warning ul { padding-left: 1rem; list-style: disc; }
  :global(.create-project-button) { min-width: 19rem; }
  .local-ready-status { display: inline-flex; min-width: 19rem; align-items: center; justify-content: center; gap: .45rem; color: hsl(var(--success)); font-size: var(--ui-text-sm); font-weight: 500; }
  :global(.project-created) { border-color: hsl(var(--success) / .42); }
  :global(.project-created-content) { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 1.5rem; padding-block: 1.25rem; }
  .project-created-summary { min-width: 0; }
  .project-paths { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .7rem; margin-top: .8rem; }
  .project-paths > div { min-width: 0; background: #f7fafb; padding: .6rem .7rem; }
  .project-paths span, .project-paths code { display: block; }
  .project-paths span { color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); }
  .project-paths code { overflow-wrap: anywhere; margin-top: .2rem; color: #36515a; font-size: .84rem; }
  .project-created-actions { display: grid; justify-items: center; gap: .45rem; }
  .upload-status { max-width: 20rem; color: #8a621d; font-size: var(--ui-text-xs); text-align: center; }
  .project-next-step { display: flex; align-items: center; justify-content: space-between; gap: 1rem; border-top: 1px solid hsl(var(--border)); padding: .8rem 1rem; }
  .project-environment-link { display: inline-flex; align-items: center; gap: .45rem; color: hsl(var(--warning-ink)); font-size: var(--ui-text-sm); }
  .project-environment-link:hover strong { text-decoration: underline; }
  .project-environment-link strong { color: hsl(var(--warning-ink)); font-weight: 500; }

  @media (max-width: 860px) {
    .create-workspace { grid-template-columns: 1fr; }
    :global(.project-created-content) { grid-template-columns: 1fr; }
  }

  @media (max-width: 640px) {
    .workspace-path-grid, .project-fields, .notification-fields, .project-paths { grid-template-columns: 1fr; }
    .reads-review-line { grid-template-columns: 1fr; }
    .scan-summary { grid-template-columns: 1fr; }
  }
</style>
