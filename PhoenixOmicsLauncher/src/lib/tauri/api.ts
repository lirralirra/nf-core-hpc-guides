// Single entry point to the Rust backend. Every UI module calls these functions
// rather than invoking Tauri commands directly, so the command surface stays
// documented and mockable for browser preview.

import type {
  FastqScanResult, SshAlias, SshConnectionStatus, ProjectGenerationResult,
  JobStatus, SubmitResult, CancelResult, ResumeReadiness, LogTail, ResultsInfo, Project, LogSource, PipelineId,
  UploadProgress, RunStageId, RuntimeResources, ProjectRecord, StageScript, ReferenceAnnotationValidation,
  PipelineEnvironment, SharedEnvironmentStatus, ProjectCheckResult, NotificationMode
  ,RunFileId
} from '$lib/types';
import * as mock from './mocks';

const previewEnvironmentStates = new Map<string, import('$lib/types').EnvironmentState>();
const previewEnvironmentKey = (userId: string, pipeline: PipelineId, version: string) => `${userId}:${pipeline}:${version}`;

/** True when running inside the Tauri desktop shell (vs. a plain browser tab). */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

const delay = (ms: number) => new Promise((r) => setTimeout(r, ms));

// ---- Filesystem / dialog ----
export async function pickFolder(title = 'Select folder'): Promise<string | null> {
  if (!isTauri()) return '/data/fastq';
  const { open } = await import('@tauri-apps/plugin-dialog');
  const res = await open({ directory: true, multiple: false, title });
  return typeof res === 'string' ? res : null;
}

export async function pickFile(title = 'Select file'): Promise<string | null> {
  if (!isTauri()) return '/data/reference/genome.fa';
  const { open } = await import('@tauri-apps/plugin-dialog');
  const res = await open({ directory: false, multiple: false, title });
  return typeof res === 'string' ? res : null;
}

// ---- FASTQ scanner ----
export async function scanFastq(folder: string): Promise<FastqScanResult> {
  if (!isTauri()) { await delay(400); return { ...mock.mockScan, folder }; }
  return invoke<FastqScanResult>('scan_fastq', { folder });
}

export async function validateReferenceAnnotation(reference: string, annotation: string): Promise<ReferenceAnnotationValidation> {
  if (!isTauri()) {
    await delay(250);
    return mock.mockScan.inputFileValidation;
  }
  return invoke<ReferenceAnnotationValidation>('validate_reference_annotation', { reference, annotation });
}

// ---- SSH manager ----
export async function listSshAliases(): Promise<SshAlias[]> {
  if (!isTauri()) { await delay(200); return mock.mockAliases; }
  return invoke<SshAlias[]>('list_ssh_aliases');
}

export async function testConnection(alias: string): Promise<SshConnectionStatus> {
  if (!isTauri()) { await delay(600); return mock.mockStatus(alias); }
  return invoke<SshConnectionStatus>('test_ssh_connection', { alias });
}

export async function inspectEnvironment(alias: string, userId: string, pipeline: PipelineId, version: string): Promise<PipelineEnvironment> {
  if (!isTauri()) {
    await delay(200);
    return mock.mockEnvironment(userId, pipeline, version, previewEnvironmentStates.get(previewEnvironmentKey(userId, pipeline, version)) ?? 'unknown');
  }
  return invoke<PipelineEnvironment>('inspect_environment', { alias, userId, pipeline, version });
}

export async function checkSharedEnvironment(alias: string, userId: string): Promise<SharedEnvironmentStatus> {
  if (!isTauri()) {
    await delay(600);
    return mock.mockSharedEnvironment(userId);
  }
  return invoke<SharedEnvironmentStatus>('check_shared_environment', { alias, userId });
}

export async function prepareEnvironment(alias: string, userId: string, pipeline: PipelineId, version: string): Promise<PipelineEnvironment> {
  if (!isTauri()) {
    await delay(800);
    previewEnvironmentStates.set(previewEnvironmentKey(userId, pipeline, version), 'preparing');
    return mock.mockEnvironment(userId, pipeline, version, 'preparing');
  }
  return invoke<PipelineEnvironment>('prepare_environment', { alias, userId, pipeline, version });
}

export async function tailPreparationLog(alias: string, userId: string, pipeline: PipelineId, version: string, lines = 300): Promise<LogTail> {
  if (!isTauri()) {
    await delay(200);
    return {
      source: 'preparation',
      path: `/hpcfs/users/${userId}/GingerIsland/environment/bundles/${pipeline}/${version}/logs/prepare.log`,
      truncated: false,
      lines: ['Checking Nextflow and Apptainer', `Preparing ${pipeline} ${version}`, 'Waiting for offline bundle download']
    };
  }
  return invoke<LogTail>('tail_preparation_log', { alias, userId, pipeline, version, lines });
}

export async function tailVerificationLog(alias: string, userId: string, pipeline: PipelineId, version: string, lines = 300): Promise<LogTail> {
  if (!isTauri()) {
    await delay(200);
    return {
      source: 'verification',
      path: `/hpcfs/users/${userId}/GingerIsland/environment/bundles/${pipeline}/${version}/logs/verify_coordinator.log`,
      truncated: false,
      lines: ['Submitting the offline verification job', 'Testing the fixed pipeline bundle and cached container images']
    };
  }
  return invoke<LogTail>('tail_verification_log', { alias, userId, pipeline, version, lines });
}

// ---- Project generator ----
export async function generateProject(
  project: Project,
  outputDir: string
): Promise<ProjectGenerationResult> {
  if (!isTauri()) { await delay(500); return mock.mockGenerate(project); }
  return invoke<ProjectGenerationResult>('generate_project', { project, outputDir });
}

export async function saveProjectManifest(projectDir: string, project: ProjectRecord): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>('save_project_manifest', { projectDir, manifest: { version: 1, project } });
}

export async function loadProjectManifest(projectDir: string): Promise<ProjectRecord> {
  if (!isTauri()) throw new Error('Open Project is available in the desktop app.');
  const manifest = await invoke<{ version: number; project: ProjectRecord }>('load_project_manifest', { projectDir });
  const project = manifest.project;
  const valid = manifest.version === 1
    && typeof project?.id === 'string'
    && typeof project?.definition?.name === 'string'
    && ['rnaseq', 'cutandrun'].includes(project?.definition?.pipeline)
    && typeof project?.generatedDir === 'string'
    && Array.isArray(project?.attempts);
  if (!valid) throw new Error('This folder does not contain a supported Ginger Island project manifest.');
  return manifest.project;
}

// ---- Upload manager (rsync) ----
export async function startUpload(
  localDir: string,
  alias: string,
  remoteDir: string,
  onProgress: (p: UploadProgress) => void,
  allowExisting = false
): Promise<void> {
  if (!isTauri()) {
    for (let pct = 0; pct <= 100; pct += 5) {
      await delay(120);
      onProgress({
        currentFile: pct < 100 ? `input/fastq/sample_${Math.ceil(pct / 20)}_R1.fastq.gz` : 'done',
        percent: pct, transferredBytes: pct * 4_000_000, totalBytes: 400_000_000,
        speedBytesPerSec: 38_000_000, etaSeconds: Math.round((100 - pct) / 5) * 0.12, done: pct === 100
      });
    }
    return;
  }
  const { listen } = await import('@tauri-apps/api/event');
  const un = await listen<UploadProgress>('upload://progress', (e) => onProgress(e.payload));
  try {
    await invoke<void>('start_upload', { localDir, alias, remoteDir, allowExisting });
  } finally {
    un();
  }
}

// ---- Slurm manager ----
export async function submitJob(
  alias: string,
  remoteProjectDir: string,
  pipeline: PipelineId,
  stage: RunStageId = 'full',
  resume = false,
  resources?: RuntimeResources,
  pilotSample?: string | null,
  notificationMode: NotificationMode = 'none',
  notificationEmail?: string | null
): Promise<SubmitResult> {
  if (!isTauri()) { await delay(500); return mock.mockSubmit(pipeline, stage); }
  return invoke<SubmitResult>('submit_job', { alias, remoteProjectDir, pipeline, stage, resume, resources, pilotSample, notificationMode, notificationEmail });
}

export async function cancelJob(alias: string, jobId: string): Promise<CancelResult> {
  if (!isTauri()) {
    await delay(250);
    return { jobId, cancelledAt: new Date().toISOString(), message: 'SLURM cancellation requested (mock)' };
  }
  return invoke<CancelResult>('cancel_job', { alias, jobId });
}

export async function resumeReadiness(alias: string, remoteProjectDir: string): Promise<ResumeReadiness> {
  if (!isTauri()) {
    await delay(150);
    return { available: true, message: 'Nextflow cache and work directory are available (mock)' };
  }
  return invoke<ResumeReadiness>('resume_readiness', { alias, remoteProjectDir });
}

export async function checkProject(alias: string, remoteProjectDir: string): Promise<ProjectCheckResult> {
  if (!isTauri()) { await delay(350); return mock.mockProjectCheck; }
  return invoke<ProjectCheckResult>('check_project', { alias, remoteProjectDir });
}

export async function applyProjectFixes(alias: string, remoteProjectDir: string, fixIds: string[]): Promise<ProjectCheckResult> {
  if (!isTauri()) { await delay(450); return { ...mock.mockProjectCheck, state: 'passed', message: 'Project check passed', fixes: [] }; }
  return invoke<ProjectCheckResult>('apply_project_fixes', { alias, remoteProjectDir, fixIds });
}

export async function readStageScript(alias: string, remoteProjectDir: string, stage: RunStageId): Promise<StageScript> {
  if (!isTauri()) { await delay(150); return mock.mockStageScript(stage); }
  return invoke<StageScript>('read_stage_script', { alias, remoteProjectDir, stage });
}

export async function writeStageScript(alias: string, remoteProjectDir: string, stage: RunStageId, content: string): Promise<StageScript> {
  if (!isTauri()) { await delay(150); return { path: mock.stageScriptPath(stage), content }; }
  return invoke<StageScript>('write_stage_script', { alias, remoteProjectDir, stage, content });
}

export async function readRunFile(alias: string, remoteProjectDir: string, file: RunFileId): Promise<StageScript> {
  if (!isTauri()) { await delay(150); return mock.mockRunFile(file); }
  return invoke<StageScript>('read_stage_script', { alias, remoteProjectDir, stage: file });
}

export async function writeRunFile(alias: string, remoteProjectDir: string, file: RunFileId, content: string): Promise<StageScript> {
  if (!isTauri()) { await delay(150); return { path: mock.runFilePath(file), content }; }
  return invoke<StageScript>('write_stage_script', { alias, remoteProjectDir, stage: file, content });
}

export async function jobStatus(alias: string, jobId?: string): Promise<JobStatus[]> {
  if (!isTauri()) { await delay(300); return mock.mockJobs; }
  return invoke<JobStatus[]>('job_status', { alias, jobId: jobId ?? null });
}

export async function tailLog(
  alias: string,
  remoteProjectDir: string,
  source: LogSource,
  lines = 200
): Promise<LogTail> {
  if (!isTauri()) { await delay(250); return mock.mockLog(source); }
  return invoke<LogTail>('tail_log', { alias, remoteProjectDir, source, lines });
}

// ---- Results viewer ----
export async function resultsInfo(alias: string, remoteProjectDir: string): Promise<ResultsInfo> {
  if (!isTauri()) { await delay(250); return mock.mockResults; }
  return invoke<ResultsInfo>('results_info', { alias, remoteProjectDir });
}

export async function downloadResults(
  alias: string,
  remoteProjectDir: string,
  localDir: string,
  categories: string[],
  onProgress: (p: UploadProgress) => void
): Promise<void> {
  if (!isTauri()) {
    for (let pct = 0; pct <= 100; pct += 10) {
      await delay(150);
      onProgress({ currentFile: `results/multiqc/multiqc_report.html`, percent: pct,
        transferredBytes: pct * 2_000_000, totalBytes: 200_000_000, speedBytesPerSec: 24_000_000,
        etaSeconds: null, done: pct === 100 });
    }
    return;
  }
  const { listen } = await import('@tauri-apps/api/event');
  const un = await listen<UploadProgress>('download://progress', (e) => onProgress(e.payload));
  try {
    await invoke<void>('download_results', { alias, remoteProjectDir, localDir, categories });
  } finally { un(); }
}

export async function syncLightweightResults(alias: string, remoteProjectDir: string, localProjectDir: string): Promise<string> {
  if (!isTauri()) { await delay(500); return `${localProjectDir}/synced-results`; }
  return invoke<string>('sync_lightweight_results', { alias, remoteProjectDir, localProjectDir });
}

export async function syncRunFileToLocal(alias: string, remoteProjectDir: string, localProjectDir: string, relativePath: string): Promise<void> {
  if (!isTauri()) { await delay(120); return; }
  return invoke<void>('sync_run_file_to_local', { alias, remoteProjectDir, localProjectDir, relativePath });
}

export async function runLocalR(scriptPath: string, resultsDir: string, outputPath: string): Promise<string> {
  if (!isTauri()) { await delay(450); return `Wrote ${outputPath}`; }
  return invoke<string>('run_local_r', { scriptPath, resultsDir, outputPath });
}

export async function openPath(path: string): Promise<void> {
  if (!isTauri()) { window.open(path, '_blank'); return; }
  const { open } = await import('@tauri-apps/plugin-shell');
  await open(path);
}
