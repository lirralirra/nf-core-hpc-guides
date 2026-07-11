// Strongly-typed domain model shared across the UI and the Tauri command layer.
// These interfaces mirror the structs returned by the Rust backend (serde camelCase).

export type PipelineId = 'rnaseq' | 'cutandrun';

export type Strandedness = 'auto' | 'unstranded' | 'forward' | 'reverse';

export type RnaseqRunMode = 'star_salmon' | 'salmon';

export type AnnotationType = 'gtf' | 'gff';

export type PeakCaller = 'seacr' | 'macs2' | 'seacr,macs2';

/** A detected FASTQ sample (one row of the samplesheet). */
export interface FastqSample {
  sample: string;
  fastq1: string;
  fastq2: string | null;
  paired: boolean;
  strandedness: Strandedness;
  /** CUT&RUN only: experimental group / antibody target. */
  group?: string;
  /** CUT&RUN only: biological replicate number within the group. */
  replicate?: string;
  /** CUT&RUN only: group name of the matching IgG control. */
  control?: string;
}

/** Result of scanning a local FASTQ folder. */
export interface FastqScanResult {
  folder: string;
  samples: FastqSample[];
  fastqFiles: string[];
  detectedReference: string | null;
  detectedAnnotation: string | null;
  existingSamplesheet: string | null;
  detectedReports: string[];
  detectedLogs: string[];
  warnings: string[];
  /** R1 files with no matching R2 mate. */
  missingMates: string[];
  /** Sample names that resolved to more than one R1 (possible duplicates). */
  duplicates: string[];
  detectedConvention: string | null;
}

/** RNA-seq specific pipeline settings. */
export interface RnaseqSettings {
  runMode: RnaseqRunMode;      // STAR+Salmon or Salmon-only
  strandedness: Strandedness;
  gcBias: boolean;             // Salmon --gcBias (DESeq2 recommended)
  saveBam: boolean;
  saveReference: boolean;
  trimmer: 'trimgalore' | 'fastp';
}

/** CUT&RUN specific pipeline settings. */
export interface CutAndRunSettings {
  peakCaller: PeakCaller;
  normalisationMode: 'Spikein' | 'RPKM' | 'CPM' | 'BPM' | 'None';
  useControl: boolean;
  blacklist: string | null;
  effectiveGenomeSize: string | null; // macs_gsize
  spikeinFasta: string | null;
}

export type PipelineSettings =
  | { pipeline: 'rnaseq'; rnaseq: RnaseqSettings }
  | { pipeline: 'cutandrun'; cutandrun: CutAndRunSettings };

/** The full project definition captured on the Home page. */
export interface Project {
  name: string;
  pipeline: PipelineId;
  localFastqFolder: string;
  hpcProjectName: string;
  reference: string;         // genome FASTA path
  annotation: string;        // GTF/GFF3 path
  annotationType: AnnotationType;
  email: string | null;
  pipelineVersion: string;
  settings: PipelineSettings;
  /** Confirmed rows used to generate the nf-core samplesheet. */
  sampleSheet: FastqSample[];
  sampleMetadata: SampleMetadata[];
}

export interface SampleMetadata {
  sample: string;
  genotype: string;
  treatment: string;
  timepoint: string;
  replicate: string;
  status: 'included' | 'review' | 'excluded';
}

/** Files produced by the project generator. */
export interface GeneratedFile {
  name: string;
  relativePath: string;
  bytes: number;
}

export interface ProjectGenerationResult {
  projectDir: string;
  files: GeneratedFile[];
}

/** An SSH alias parsed from ~/.ssh/config. */
export interface SshAlias {
  alias: string;
  hostname: string | null;
  user: string | null;
  port: number | null;
}

export interface SshConnectionStatus {
  ok: boolean;
  alias: string;
  remoteWorkingDir: string | null;
  message: string;
  latencyMs: number | null;
}

/** rsync upload progress event streamed from the backend. */
export interface UploadProgress {
  currentFile: string;
  percent: number;         // 0-100 overall
  transferredBytes: number;
  totalBytes: number;
  speedBytesPerSec: number;
  etaSeconds: number | null;
  done: boolean;
}

export type JobState = 'PENDING' | 'RUNNING' | 'COMPLETED' | 'FAILED' | 'CANCELLED' | 'UNKNOWN';

export interface JobStatus {
  jobId: string;
  name: string;
  state: JobState;
  elapsed: string | null;
  submittedAt: string | null;
  pipeline: PipelineId | null;
  reason: string | null;
}

export interface SubmitResult {
  jobId: string;
  submittedAt: string;
  pipeline: PipelineId;
  stage?: RunStageId;
}

export interface CancelResult {
  jobId: string;
  cancelledAt: string;
  message: string;
}

export interface ResumeReadiness {
  available: boolean;
  message: string;
}

export interface StageScript {
  path: string;
  content: string;
}

/** An execution attempt belongs to one scientific Project. A resume creates a
 * new attempt with the same frozen scientific configuration. */
export type RunAttemptLifecycle =
  | 'ready'
  | 'queued'
  | 'running'
  | 'stopping'
  | 'failed'
  | 'cancelled'
  | 'completed';

export interface RuntimeResources {
  cpus: number;
  memoryGb: number;
  timeHours: number;
  partition: string;
}

export interface RunAttempt {
  id: string;
  number: number;
  mode: 'run' | 'resume';
  lifecycle: RunAttemptLifecycle;
  job: SubmitResult | null;
  stages: RunStage[];
  resources: RuntimeResources;
  startedAt: string | null;
  finishedAt: string | null;
  failureMessage: string | null;
}

/** A Project owns the scientific configuration and can have multiple attempts. */
export interface ProjectRecord {
  id: string;
  createdAt: string;
  updatedAt: string;
  definition: Project;
  scan: FastqScanResult | null;
  sampleSheetConfirmed: boolean;
  referenceConfirmed: boolean;
  annotationConfirmed: boolean;
  pipelineSettingsConfirmed: string | null;
  metadataConfirmed: boolean;
  /** Parent selected during Configure; the app creates the named child workspace. */
  localWorkspaceParent: string;
  generatedDir: string;
  remoteProjectDir: string;
  hpcPrepared: boolean;
  attempts: RunAttempt[];
}

export type ProjectLifecycle = 'draft' | 'scanned' | 'prepared' | 'running' | 'completed' | 'failed';
export type RunStageId = 'smoke' | 'one_sample' | 'full' | 'report';
export type RunStageState = 'pending' | 'running' | 'passed' | 'failed' | 'blocked' | 'skipped';

export interface RunStage {
  id: RunStageId;
  state: RunStageState;
  startedAt?: string | null;
  finishedAt?: string | null;
  message?: string | null;
  reportPath?: string | null;
}

export type LogSource = 'nextflow' | 'slurm_out' | 'slurm_err';

export interface LogTail {
  source: LogSource;
  path: string;
  lines: string[];
  truncated: boolean;
}

export interface ResultsInfo {
  remoteOutputDir: string;
  multiqcReportPath: string | null;
  hasResults: boolean;
}
