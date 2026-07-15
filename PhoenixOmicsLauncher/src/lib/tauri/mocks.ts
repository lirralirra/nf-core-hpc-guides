// Browser-preview mocks. When the app runs in `vite dev` (no Tauri runtime),
// these let every screen render with realistic data. In the packaged desktop
// app the real Rust commands are used instead.

import type {
  FastqScanResult, SshAlias, SshConnectionStatus, ProjectGenerationResult,
  JobStatus, SubmitResult, LogTail, ResultsInfo, Project, RunStageId, StageScript,
  EnvironmentState, PipelineEnvironment, PipelineId, ProjectCheckResult, RunFileId
} from '$lib/types';

export const mockScan: FastqScanResult = {
  folder: '/data/fastq',
  fastqFiles: ['ctrl_rep1_R1.fastq.gz', 'ctrl_rep1_R2.fastq.gz', 'ctrl_rep2_R1.fastq.gz', 'ctrl_rep2_R2.fastq.gz', 'treat_rep1_R1.fastq.gz', 'treat_rep1_R2.fastq.gz', 'treat_rep2_R1.fastq.gz', 'treat_rep2_R2.fastq.gz'],
  detectedReference: '/data/fastq/reference/genome.fa',
  detectedAnnotation: '/data/fastq/annotation/genes.gtf',
  existingSamplesheet: null,
  detectedReports: ['/data/fastq/reports/README.md'],
  detectedLogs: ['/data/fastq/logs/README.md'],
  detectedConvention: 'sample_R1.fastq.gz',
  warnings: [],
  missingMates: [],
  duplicates: [],
  inputFileValidation: {
    reference: { state: 'valid', message: '2 FASTA contig headers checked.', records: 2 },
    annotation: { state: 'valid', message: '2 annotation contig names checked.', records: 2 },
    compatible: { state: 'valid', message: '2 shared contig names found.', records: 2 }
  },
  samples: [
    { sample: 'ctrl_rep1', fastq1: 'ctrl_rep1_R1.fastq.gz', fastq2: 'ctrl_rep1_R2.fastq.gz', paired: true, strandedness: 'auto' },
    { sample: 'ctrl_rep2', fastq1: 'ctrl_rep2_R1.fastq.gz', fastq2: 'ctrl_rep2_R2.fastq.gz', paired: true, strandedness: 'auto' },
    { sample: 'treat_rep1', fastq1: 'treat_rep1_R1.fastq.gz', fastq2: 'treat_rep1_R2.fastq.gz', paired: true, strandedness: 'auto' },
    { sample: 'treat_rep2', fastq1: 'treat_rep2_R1.fastq.gz', fastq2: 'treat_rep2_R2.fastq.gz', paired: true, strandedness: 'auto' }
  ]
};

export const mockAliases: SshAlias[] = [
  { alias: 'p1home', hostname: 'p2-log-1.hpc.adelaide.edu.au', user: 'a1234567', port: 22 },
  { alias: 'p2', hostname: 'p2-log-2.hpc.adelaide.edu.au', user: 'a1234567', port: 22 },
  { alias: 'p2pr', hostname: 'p2-log-2.hpc.adelaide.edu.au', user: 'a1234567', port: 22 },
  { alias: 'p2sh', hostname: 'p2-sub.hpc.adelaide.edu.au', user: 'a1234567', port: 22 }
];

export function mockSharedEnvironment(userId: string): import('$lib/types').SharedEnvironmentStatus {
  return {
    key: userId,
    userId,
    state: 'ready',
    message: 'HPC environment ready',
    components: [
      { id: 'nextflow', label: 'Nextflow', state: 'ready', message: '25.04.3; 25.10.2' },
      { id: 'apptainer', label: 'Apptainer', state: 'ready', message: '1.2.5' },
      { id: 'nfcore', label: 'nf-core tools', state: 'ready', message: '4.0.2' }
    ],
    checkedAt: new Date().toISOString()
  };
}

export function mockEnvironment(userId: string, pipeline: PipelineId, version: string, state: EnvironmentState): PipelineEnvironment {
  const preparing = state === 'preparing';
  const ready = state === 'ready';
  return {
    key: `${userId}:${pipeline}:${version}`,
    userId,
    pipeline,
    version,
    state,
    environmentDir: `/hpcfs/users/${userId}/GingerIsland/environment/bundles/${pipeline}/${version}`,
    message: state === 'ready' ? 'Pipeline ready' : state === 'preparing' ? 'Preparing offline pipeline on Phoenix' : 'Pipeline not prepared',
    jobId: preparing ? '4812550' : null,
    components: [
      { id: 'runtime', label: 'Runtime modules', state: ready ? 'ready' : preparing ? 'checking' : 'unknown', message: ready ? `Python, ${pipeline === 'cutandrun' ? 'Nextflow/25.04.3' : 'Nextflow/25.10.2'} and Apptainer available` : preparing ? 'Checking Python, Nextflow and Apptainer' : 'Not checked' },
      { id: 'pipeline', label: 'Pinned pipeline', state: ready ? 'ready' : preparing ? 'downloading' : 'unknown', message: ready ? `nf-core/${pipeline} ${version} offline workflow and configs ready` : preparing ? `Downloading nf-core/${pipeline} ${version} workflow and configs` : 'Offline workflow bundle not prepared' },
      { id: 'containers', label: 'Container images', state: ready ? 'ready' : preparing ? 'downloading' : 'unknown', message: ready ? 'Required Apptainer images cached for offline runs' : preparing ? 'Downloading required Apptainer images' : 'Offline image cache not prepared' }
    ],
    checkedAt: new Date().toISOString()
  };
}

export const mockProjectCheck: ProjectCheckResult = {
  state: 'needs_fix',
  message: 'Known run folders can be prepared',
  checks: [
    { name: 'configs/params.yaml', state: 'passed', message: 'Found' },
    { name: 'work', state: 'warning', message: 'Will be created before running' }
  ],
  fixes: [{ id: 'runtime_dirs', label: 'Create missing run folders' }]
};

export function mockStatus(alias: string): SshConnectionStatus {
  return {
    ok: true, alias, userId: 'a1234567', hpcWorkspaceDir: '/hpcfs/users/a1234567/GingerIsland/projects',
    message: 'Connection OK (mock)', latencyMs: 142
  };
}

export function mockGenerate(project: Project): ProjectGenerationResult {
  const projectName = (project.name || 'project_name').trim().toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '');
  return {
    projectDir: `~/GingerIsland/projects/${projectName}`,
    files: [
      { name: 'samplesheet.csv', relativePath: 'input/samplesheet.csv', bytes: 412 },
      { name: 'params.yaml', relativePath: 'configs/params.yaml', bytes: 690 },
      { name: 'nextflow.config', relativePath: 'nextflow.config', bytes: 2140 },
      { name: 'submit.sbatch', relativePath: 'submit.sbatch', bytes: 780 },
      { name: 'run.sh', relativePath: 'run.sh', bytes: 5200 },
      { name: 'README.md', relativePath: 'README.md', bytes: 1024 }
    ]
  };
}

export const mockJobs: JobStatus[] = [
  { jobId: '4812551', name: 'rnaseq_full', state: 'RUNNING', elapsed: '01:24:07', submittedAt: '2026-07-09 09:12', pipeline: 'rnaseq', reason: null }
];

export function mockSubmit(pipeline: 'rnaseq' | 'cutandrun', stage: RunStageId = 'full'): SubmitResult {
  return { jobId: '4812551', submittedAt: new Date().toISOString(), pipeline, stage };
}

export function stageScriptPath(stage: RunStageId): string {
  return ({ check: 'configs/params.yaml', pilot: 'scripts/pilot_run.sh', full: 'submit.sbatch', report: 'scripts/make_report.R' })[stage];
}

export function mockStageScript(stage: RunStageId): StageScript {
  const content: Record<RunStageId, string> = {
    check: `#!/usr/bin/env bash
# Read-only project check preview. This does not run a test workflow.
set -euo pipefail
if [[ -n "\${SLURM_SUBMIT_DIR:-}" ]]; then
  PROJECT_DIR="$SLURM_SUBMIT_DIR"
else
  PROJECT_DIR="$(cd "$(dirname "\${BASH_SOURCE[0]}")/.." && pwd)"
fi
cd "$PROJECT_DIR"
test -f configs/params.yaml
test -f nextflow.config
test -f input/samplesheet.csv
test -d work || printf '%s\n' 'work directory is missing; Apply fixes & recheck can create it'
`,
    pilot: `#!/usr/bin/env bash
#SBATCH --job-name=rnaseq_pilot
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=24:00:00
#SBATCH -p batch

set -euo pipefail
if [[ -n "\${SLURM_SUBMIT_DIR:-}" ]]; then
  PROJECT_DIR="$SLURM_SUBMIT_DIR"
else
  PROJECT_DIR="$(cd "$(dirname "\${BASH_SOURCE[0]}")/.." && pwd)"
fi
cd "$PROJECT_DIR"

# Change these only when the run is stopped.
SAMPLE_MODE="\${SAMPLE_MODE:-largest}"
SAMPLE_ID="\${SAMPLE_ID:-}"

ENV_ROOT="/hpcfs/users/$USER/GingerIsland/environment"
ENV_DIR="$ENV_ROOT/bundles/rnaseq/3.26.0"
PIPELINE_WORKFLOW=$(cat "$ENV_DIR/workflow.path")
export NXF_OFFLINE=true
nextflow run "$PIPELINE_WORKFLOW" \\
  -offline \\
  -params-file configs/params.yaml \\
  --input input/pilot.samplesheet.csv \\
  --outdir results/pilot \\
  -work-dir work/pilot \\
  -resume
`,
    full: `#!/usr/bin/env bash
#SBATCH --job-name=rnaseq_full
#SBATCH --cpus-per-task=8
#SBATCH --mem=48GB
#SBATCH --time=72:00:00
#SBATCH -p batch

set -euo pipefail
if [[ -n "\${SLURM_SUBMIT_DIR:-}" ]]; then
  PROJECT_DIR="$SLURM_SUBMIT_DIR"
else
  PROJECT_DIR="$(cd "$(dirname "\${BASH_SOURCE[0]}")" && pwd)"
fi
cd "$PROJECT_DIR"

# SLURM resources can be adjusted before resuming.
bash run.sh "$@"
`,
    report: `#!/usr/bin/env Rscript
# Runs locally after results have been exported from Phoenix.

args <- commandArgs(trailingOnly = TRUE)
results <- if (length(args) >= 1) args[[1]] else "results"
out <- if (length(args) >= 2) args[[2]] else "project_summary.md"

multiqc <- list.files(results, pattern = "multiqc_report\\.html$", recursive = TRUE, full.names = TRUE)
writeLines(c("# Project summary", "", paste0("Results: ", results), paste0("MultiQC: ", ifelse(length(multiqc), multiqc[[1]], "not found")), out)
`
  };
  return {
    path: stageScriptPath(stage),
    content: content[stage]
  };
}

export function runFilePath(file: RunFileId): string {
  return ({
    params: 'configs/params.yaml', config: 'nextflow.config', run: 'run.sh', submit: 'submit.sbatch',
    pilot: 'scripts/pilot_run.sh', overrides: 'configs/attempt_overrides.config', report: 'scripts/make_report.R'
  })[file];
}

export function mockRunFile(file: RunFileId): StageScript {
  const path = runFilePath(file);
  const content = file === 'params'
    ? 'input: input/samplesheet.csv\noutdir: results\naligner: star_salmon\n'
    : file === 'config'
      ? "executor { name = 'slurm' }\nprocess { maxRetries = 10 }\n"
      : file === 'overrides'
        ? '// Attempt-specific runtime overrides appear here.\n'
        : `#!/usr/bin/env bash\n# ${path}\n`;
  return { path, content };
}

export function mockLog(source: 'nextflow' | 'slurm_out' | 'slurm_err'): LogTail {
  const lines = source === 'slurm_err'
    ? ['(no errors reported)']
    : [
        'N E X T F L O W  ~  version 25.10.2',
        'Launching `nf-core/rnaseq` [mock_run] DSL2',
        'executor >  slurm (18)',
        '[a1/2f3b4c] process > NFCORE_RNASEQ:...:FASTQC (ctrl_rep1)      [100%] 4 of 4',
        '[c9/8e1d7a] process > NFCORE_RNASEQ:...:STAR_ALIGN (treat_rep1) [ 75%] 3 of 4'
      ];
  return { source, path: `.nextflow.log`, lines, truncated: false };
}

export const mockResults: ResultsInfo = {
  remoteOutputDir: '/hpcfs/users/a1234567/projects/demo/results',
  multiqcReportPath: 'results/multiqc/star_salmon/multiqc_report.html',
  hasResults: true,
  downloadOptions: [
    { id: 'reports', label: 'Reports and run metadata', description: 'MultiQC, pipeline information, and HTML reports.', defaultSelected: true, available: true, fileCount: 12, bytes: 4_600_000 },
    { id: 'tables', label: 'Result tables', description: 'Counts, quantification tables, and text summaries.', defaultSelected: true, available: true, fileCount: 38, bytes: 18_200_000 },
    { id: 'peaks', label: 'Peak calls', description: 'BED, narrowPeak, and broadPeak result files.', defaultSelected: true, available: false, fileCount: 0, bytes: 0 },
    { id: 'tracks', label: 'Coverage tracks', description: 'BigWig, bedGraph, and related visualisation tracks.', defaultSelected: false, available: false, fileCount: 0, bytes: 0 },
    { id: 'alignments', label: 'Alignment files', description: 'BAM, CRAM, and their index files. These can be large.', defaultSelected: false, available: false, fileCount: 0, bytes: 0 }
  ]
};
