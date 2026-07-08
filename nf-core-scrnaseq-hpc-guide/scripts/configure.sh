#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
mkdir -p configs input logs reports checks work

[[ -f "templates/scrnaseq_params.yaml" && ! -f "configs/scrnaseq_params.yaml" ]] && cp "templates/scrnaseq_params.yaml" "configs/scrnaseq_params.yaml"
[[ -f "templates/scrnaseq_samplesheet.csv" && ! -f "input/scrnaseq_samplesheet.csv" ]] && cp "templates/scrnaseq_samplesheet.csv" "input/scrnaseq_samplesheet.csv"

HPC_USER="${HPC_USER:-your_username}"
HPC_HOST="${HPC_HOST:-p2-log-2.hpc.adelaide.edu.au}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-/hpcfs/users/${HPC_USER}/easy_scrnaseq_projects/$(basename "$PWD")}"
PROJECT_NAME="${PROJECT_NAME:-$(basename "$PWD")}"
PROJECT_OWNER="${PROJECT_OWNER:-}"
PROJECT_DESCRIPTION="${PROJECT_DESCRIPTION:-scRNA-seq nf-core Phoenix HPC project}"
CREATED_DATE="${CREATED_DATE:-$(date +%Y-%m-%d)}"

cat > "$CONFIG" <<YAML
project_name: "$PROJECT_NAME"
project_description: "$PROJECT_DESCRIPTION"
project_owner: "$PROJECT_OWNER"
created_date: "$CREATED_DATE"
guide_version: "v1.0.0"
template_version: "v1.0.0"
pipeline_name: "nf-core/scrnaseq"
pipeline_version: "4.2.0"
hpc_user: "$HPC_USER"
hpc_host: "$HPC_HOST"
hpc_project_dir: "$HPC_PROJECT_DIR"
params_file: "configs/scrnaseq_params.yaml"
samplesheet: "input/scrnaseq_samplesheet.csv"
nextflow_config: "nextflow.config"
profile: "singularity"
workdir: "work/scrnaseq"
outdir: "results/scrnaseq"
cache_dir: "singularity_cache"
nextflow_module: "Nextflow/25.10.2"
apptainer_module: "Apptainer/1.2.5-GCCcore-12.3.0"
memory: "8GB"
walltime: "72:00:00"
YAML
cat >> "$CONFIG" <<'YAML'
protocol: "10XV3"
aligner: "simpleaf"
YAML

echo "Wrote $CONFIG"
echo "Project skeleton ready for nf-core/scrnaseq 4.2.0."
echo "Next: review configs/scrnaseq_params.yaml and input/scrnaseq_samplesheet.csv, then run bash scripts/input_validate.sh."
