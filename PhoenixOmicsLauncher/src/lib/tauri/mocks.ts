// Browser-preview mocks. When the app runs in `vite dev` (no Tauri runtime),
// these let every screen render with realistic data. In the packaged desktop
// app the real Rust commands are used instead.

import type {
  FastqScanResult, SshAlias, SshConnectionStatus, ProjectGenerationResult,
  JobStatus, SubmitResult, LogTail, ResultsInfo, Project, RunStageId, StageScript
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
  missingMates: ['orphan_R1.fastq.gz'],
  duplicates: [],
  samples: [
    { sample: 'ctrl_rep1', fastq1: 'ctrl_rep1_R1.fastq.gz', fastq2: 'ctrl_rep1_R2.fastq.gz', paired: true, strandedness: 'auto' },
    { sample: 'ctrl_rep2', fastq1: 'ctrl_rep2_R1.fastq.gz', fastq2: 'ctrl_rep2_R2.fastq.gz', paired: true, strandedness: 'auto' },
    { sample: 'treat_rep1', fastq1: 'treat_rep1_R1.fastq.gz', fastq2: 'treat_rep1_R2.fastq.gz', paired: true, strandedness: 'auto' },
    { sample: 'treat_rep2', fastq1: 'treat_rep2_R1.fastq.gz', fastq2: 'treat_rep2_R2.fastq.gz', paired: true, strandedness: 'auto' }
  ]
};

export const mockAliases: SshAlias[] = [
  { alias: 'p1home', hostname: 'p2-log-1.hpc.adelaide.edu.au', user: 'a1659073', port: 22 },
  { alias: 'p2', hostname: 'p2-log-2.hpc.adelaide.edu.au', user: 'a1659073', port: 22 },
  { alias: 'p2pr', hostname: 'p2-log-2.hpc.adelaide.edu.au', user: 'a1659073', port: 22 },
  { alias: 'p2sh', hostname: 'p2-sub.hpc.adelaide.edu.au', user: 'a1659073', port: 22 }
];

export function mockStatus(alias: string): SshConnectionStatus {
  return {
    ok: true, alias, remoteWorkingDir: '/hpcfs/users/a1659073/projects',
    message: 'Connection OK (mock)', latencyMs: 142
  };
}

export function mockGenerate(project: Project): ProjectGenerationResult {
  const runName = project.hpcProjectName || project.name || 'project_name';
  return {
    projectDir: `~/GingerIsland/projects/${runName}`,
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
  return ({ smoke: 'scripts/smoke_run.sh', one_sample: 'scripts/one_sample_run.sh', full: 'submit.sbatch', report: 'scripts/make_report.R' })[stage];
}

export function mockStageScript(stage: RunStageId): StageScript {
  const content: Record<RunStageId, string> = {
    smoke: `#!/usr/bin/env bash
# Smoke test: verifies Phoenix, Nextflow and Apptainer for this pipeline version.
#SBATCH --job-name=rnaseq_smoke
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=08:00:00

set -euo pipefail
cd "$(dirname "$0")/.."
module load Nextflow/25.10.2
module load Apptainer/1.2.5-GCCcore-12.3.0
nextflow run nf-core/rnaseq -r 3.22.2 -profile test,apptainer
`,
    one_sample: `#!/usr/bin/env bash
#SBATCH --job-name=rnaseq_one_sample
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=24:00:00
#SBATCH -p batch

set -euo pipefail
cd "$(dirname "$0")/.."

# Change these only when the run is stopped.
SAMPLE_MODE="\${SAMPLE_MODE:-largest}"
SAMPLE_ID="\${SAMPLE_ID:-}"

nextflow run nf-core/rnaseq \\
  -r 3.22.2 \\
  -params-file configs/params.yaml \\
  --input input/one_sample.samplesheet.csv \\
  --outdir results/one_sample_validation \\
  -work-dir work/one_sample_validation \\
  -resume
`,
    full: `#!/usr/bin/env bash
#SBATCH --job-name=rnaseq_full
#SBATCH --cpus-per-task=8
#SBATCH --mem=48GB
#SBATCH --time=72:00:00
#SBATCH -p batch

set -euo pipefail
cd "$(dirname "$0")"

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
  remoteOutputDir: '/hpcfs/users/a1659073/projects/demo/results',
  multiqcReportPath: 'results/multiqc/star_salmon/multiqc_report.html',
  hasResults: true
};
