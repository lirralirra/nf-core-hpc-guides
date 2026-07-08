#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
mkdir -p configs input logs reports checks work

[[ -f "templates/atacseq_params.yaml" && ! -f "configs/atacseq_params.yaml" ]] && cp "templates/atacseq_params.yaml" "configs/atacseq_params.yaml"
[[ -f "templates/atacseq_samplesheet.csv" && ! -f "input/atacseq_samplesheet.csv" ]] && cp "templates/atacseq_samplesheet.csv" "input/atacseq_samplesheet.csv"

HPC_USER="${HPC_USER:-your_username}"
HPC_HOST="${HPC_HOST:-p2-log-2.hpc.adelaide.edu.au}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-/hpcfs/users/${HPC_USER}/easy_atacseq_projects/$(basename "$PWD")}"
PROJECT_NAME="${PROJECT_NAME:-$(basename "$PWD")}"
PROJECT_OWNER="${PROJECT_OWNER:-}"
PROJECT_DESCRIPTION="${PROJECT_DESCRIPTION:-ATAC-seq nf-core Phoenix HPC project}"
CREATED_DATE="${CREATED_DATE:-$(date +%Y-%m-%d)}"

cat > "$CONFIG" <<YAML
project_name: "$PROJECT_NAME"
project_description: "$PROJECT_DESCRIPTION"
project_owner: "$PROJECT_OWNER"
created_date: "$CREATED_DATE"
guide_version: "v1.0.0"
template_version: "v1.0.0"
pipeline_name: "nf-core/atacseq"
pipeline_version: "2.1.2"
hpc_user: "$HPC_USER"
hpc_host: "$HPC_HOST"
hpc_project_dir: "$HPC_PROJECT_DIR"
params_file: "configs/atacseq_params.yaml"
samplesheet: "input/atacseq_samplesheet.csv"
nextflow_config: "nextflow.config"
profile: "singularity"
workdir: "work/atacseq"
outdir: "results/atacseq"
cache_dir: "singularity_cache"
nextflow_module: "Nextflow/25.10.2"
apptainer_module: "Apptainer/1.2.5-GCCcore-12.3.0"
memory: "8GB"
walltime: "72:00:00"
YAML

echo "Wrote $CONFIG"
echo "Project skeleton ready for nf-core/atacseq 2.1.2."
echo "Next: review configs/atacseq_params.yaml and input/atacseq_samplesheet.csv, then run bash scripts/input_validate.sh."
