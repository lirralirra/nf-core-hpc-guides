// Pure workflow rules shared by Setup, Run, and regression tests.

/**
 * @typedef {object} Destination
 * @property {string} alias
 * @property {string} userId
 * @property {string} parent
 * @property {string} runName
 * @property {string} remoteDir
 * @property {string} [confirmedAt]
 */

export const DEFAULT_PROJECT_NAME = 'oat_rnaseq_07092026';

/**
 * Brings legacy blank placeholder drafts onto one explicit project identity.
 * @param {{ name?: unknown, hpcProjectName?: unknown }} project
 */
export function migrateLegacyProjectNames(project) {
  const name = String(project?.name ?? '').trim();
  const hpcProjectName = String(project?.hpcProjectName ?? '').trim();
  const isBlankLegacyDraft = !name && !hpcProjectName;
  const isPlaceholderLegacyDraft = name === 'project' && hpcProjectName === 'project';
  return isBlankLegacyDraft || isPlaceholderLegacyDraft
    ? { name: DEFAULT_PROJECT_NAME, hpcProjectName: DEFAULT_PROJECT_NAME }
    : { name, hpcProjectName };
}

/** @param {unknown} value */
export function cleanFolderName(value) {
  return String(value ?? '')
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '')
    .slice(0, 64) || 'project';
}

/** @param {unknown} parent @param {unknown} projectName */
export function localProjectDir(parent, projectName) {
  const base = String(parent ?? '').replace(/\/$/, '');
  return base ? `${base}/${cleanFolderName(projectName)}` : '';
}

/**
 * @param {{ alias?: string | null, userId?: string | null, parent?: string | null, runName?: string | null, projectName?: string | null }} fields
 * @returns {Destination}
 */
export function destinationDraft({ alias, userId, parent, runName, projectName }) {
  const remoteParent = String(parent ?? '').trim().replace(/\/$/, '');
  const remoteRunName = cleanFolderName(runName || projectName);
  return {
    alias: String(alias ?? ''),
    userId: String(userId ?? ''),
    parent: remoteParent,
    runName: remoteRunName,
    remoteDir: remoteParent ? `${remoteParent}/${remoteRunName}` : ''
  };
}

/** @param {Destination} destination */
export function destinationIsComplete(destination) {
  return Boolean(destination.alias && destination.userId && destination.parent && destination.runName && destination.remoteDir);
}

/** @param {Destination | null | undefined} confirmed @param {Destination} current */
export function destinationIsConfirmed(confirmed, current) {
  if (!confirmed || typeof confirmed !== 'object' || !destinationIsComplete(current)) return false;
  return confirmed.alias === current.alias
    && confirmed.userId === current.userId
    && confirmed.parent === current.parent
    && confirmed.runName === current.runName
    && confirmed.remoteDir === current.remoteDir;
}

/** @param {{ pipeline: string, pipelineVersion: string, settings: unknown }} project */
export function pipelineReviewKey(project) {
  return JSON.stringify({
    pipeline: project.pipeline,
    version: project.pipelineVersion,
    settings: project.settings
  });
}

/**
 * @param {{ localFastqFolder: string, sampleSheet: unknown, reference: string, annotation: string, annotationType: string }} project
 * @param {{ samples: unknown, fastqFiles: unknown, duplicates: unknown, missingMates: unknown } | null | undefined} scan
 */
export function inputReviewKey(project, scan) {
  return JSON.stringify({
    folder: project.localFastqFolder,
    scan: scan && {
      samples: scan.samples,
      fastqFiles: scan.fastqFiles,
      duplicates: scan.duplicates,
      missingMates: scan.missingMates
    },
    sampleSheet: project.sampleSheet,
    reference: project.reference,
    annotation: project.annotation,
    annotationType: project.annotationType
  });
}

/** @param {unknown} userId @param {unknown} pipeline @param {unknown} version */
export function environmentKey(userId, pipeline, version) {
  return [userId, pipeline, version]
    .map((value) => String(value ?? '').trim())
    .join(':');
}

/**
 * A newly prepared pipeline can run only after its automatic offline
 * verification completes. Older ready bundles predate that field and remain
 * valid instead of being silently broken by an app update.
 * @param {{ state?: unknown, verificationState?: unknown } | null | undefined} environment
 */
export function pipelineEnvironmentReady(environment) {
  if (environment?.state !== 'ready') return false;
  return !['repairing', 'queued', 'running', 'failed'].includes(String(environment.verificationState ?? 'not_run'));
}

/**
 * Keep local project progress independent from a reusable HPC environment.
 * The environment only decides whether a submitted job can execute; it never
 * blocks reviewing inputs, creating files locally, or uploading them.
 * @param {{ projectName?: unknown, localProjectReady?: unknown, sshReady?: unknown, destinationConfirmed?: unknown, hpcUploaded?: unknown, environmentState?: unknown, environmentVerificationState?: unknown }} state
 */
export function workflowCapabilities(state = {}) {
  const sshReady = Boolean(state.sshReady);
  const destinationConfirmed = Boolean(state.destinationConfirmed);
  const hpcUploaded = Boolean(state.hpcUploaded);
  return {
    canContinueToInputs: Boolean(String(state.projectName ?? '').trim()),
    canUpload: Boolean(state.localProjectReady) && sshReady && destinationConfirmed,
    canOpenRun: hpcUploaded,
    canExecuteRun: hpcUploaded && sshReady && pipelineEnvironmentReady({
      state: state.environmentState,
      verificationState: state.environmentVerificationState
    })
  };
}

/** @typedef {{ key: string, label: string, route: string, tone: 'success' | 'warning' | 'destructive' | 'secondary' }} ProjectProgress */

/**
 * Derive one researcher-facing project state from persisted project progress.
 * This is also the source of truth for where a project opens.
 * @param {{ generatedDir?: unknown, hpcPrepared?: unknown, scan?: unknown, inputValidationConfirmed?: unknown, pipelineSettingsConfirmed?: unknown, attempts?: Array<{ lifecycle?: string }> }} record
 * @returns {ProjectProgress}
 */
export function projectProgress(record = {}) {
  const lifecycle = String(record.attempts?.at(-1)?.lifecycle ?? '');
  if (lifecycle === 'completed') return { key: 'completed', label: 'Completed', route: '/results', tone: 'success' };
  if (['queued', 'running', 'stopping'].includes(lifecycle)) return { key: 'running', label: 'Running', route: '/monitor', tone: 'warning' };
  if (lifecycle === 'failed') return { key: 'failed', label: 'Action required', route: '/monitor', tone: 'destructive' };
  if (lifecycle === 'cancelled') return { key: 'stopped', label: 'Stopped', route: '/monitor', tone: 'secondary' };
  if (record.hpcPrepared) return { key: 'ready_to_run', label: 'Ready to run', route: '/monitor', tone: 'success' };
  if (record.generatedDir) return { key: 'ready_to_upload', label: 'Ready to upload', route: '/?open=1', tone: 'secondary' };
  if (record.pipelineSettingsConfirmed) return { key: 'configured', label: 'Ready to create', route: '/?open=1', tone: 'secondary' };
  if (record.inputValidationConfirmed) return { key: 'inputs_ready', label: 'Inputs ready', route: '/?open=1', tone: 'secondary' };
  if (record.scan) return { key: 'inputs_review', label: 'Review inputs', route: '/?open=1', tone: 'secondary' };
  return { key: 'draft', label: 'Draft', route: '/?open=1', tone: 'secondary' };
}

/**
 * Pick the complete pair with the largest combined FASTQ size. Older scans
 * without byte counts remain valid and fall back to the first complete pair.
 * @param {Array<{ sample: string, paired: boolean, fastq1Bytes?: number, fastq2Bytes?: number | null }>} samples
 */
export function largestCompleteSample(samples) {
  return samples
    .filter((sample) => sample.paired)
    .map((sample, index) => ({
      sample,
      index,
      bytes: Number(sample.fastq1Bytes ?? 0) + Number(sample.fastq2Bytes ?? 0)
    }))
    .sort((left, right) => right.bytes - left.bytes || left.index - right.index)[0]?.sample ?? null;
}

/**
 * Per-process concurrency only. Nextflow and SLURM retain their normal global
 * scheduling behaviour.
 * @param {{ memoryGb: number, cpus: number }} task
 * @param {{ memoryBudgetGb?: number, cpuBudget?: number, cap?: number }} [policy]
 */
export function processMaxForks(task, policy = {}) {
  const memoryBudgetGb = policy.memoryBudgetGb ?? 350;
  const cpuBudget = policy.cpuBudget ?? Number.POSITIVE_INFINITY;
  const cap = policy.cap ?? 10;
  const byMemory = Math.floor(memoryBudgetGb / Math.max(1, Number(task.memoryGb) || 1));
  const byCpu = Number.isFinite(cpuBudget)
    ? Math.floor(cpuBudget / Math.max(1, Number(task.cpus) || 1))
    : cap;
  return Math.max(1, Math.min(cap, byMemory, byCpu));
}

/** @param {string} changeKind */
export function continuationForChange(changeKind) {
  return ['inputs', 'reference', 'annotation', 'pipeline', 'pipeline_version', 'science_settings'].includes(changeKind)
    ? 'restart'
    : 'resume';
}
