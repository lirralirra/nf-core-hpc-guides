#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
mkdir -p configs input logs reports checks work

[[ -f "templates/smrnaseq_params.yaml" && ! -f "configs/smrnaseq_params.yaml" ]] && cp "templates/smrnaseq_params.yaml" "configs/smrnaseq_params.yaml"
[[ -f "templates/smrnaseq_samplesheet.csv" && ! -f "input/smrnaseq_samplesheet.csv" ]] && cp "templates/smrnaseq_samplesheet.csv" "input/smrnaseq_samplesheet.csv"

HPC_USER="${HPC_USER:-your_username}"
HPC_HOST="${HPC_HOST:-p2-log-2.hpc.adelaide.edu.au}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-/hpcfs/users/${HPC_USER}/easy_smrnaseq_projects/$(basename "$PWD")}"
PROJECT_NAME="${PROJECT_NAME:-$(basename "$PWD")}"
PROJECT_OWNER="${PROJECT_OWNER:-}"
PROJECT_DESCRIPTION="${PROJECT_DESCRIPTION:-smRNA-seq nf-core Phoenix HPC project}"
CREATED_DATE="${CREATED_DATE:-$(date +%Y-%m-%d)}"

cat > "$CONFIG" <<YAML
project_name: "$PROJECT_NAME"
project_description: "$PROJECT_DESCRIPTION"
project_owner: "$PROJECT_OWNER"
created_date: "$CREATED_DATE"
guide_version: "v1.0.0"
template_version: "v1.0.0"
pipeline_name: "nf-core/smrnaseq"
pipeline_version: "2.4.1"
hpc_user: "$HPC_USER"
hpc_host: "$HPC_HOST"
hpc_project_dir: "$HPC_PROJECT_DIR"
params_file: "configs/smrnaseq_params.yaml"
samplesheet: "input/smrnaseq_samplesheet.csv"
nextflow_config: "nextflow.config"
profile: "singularity"
workdir: "work/smrnaseq"
outdir: "results/smrnaseq"
cache_dir: "singularity_cache"
nextflow_module: "Nextflow/25.10.2"
apptainer_module: "Apptainer/1.2.5-GCCcore-12.3.0"
memory: "8GB"
walltime: "72:00:00"
YAML
cat >> "$CONFIG" <<'YAML'
container_profile: "singularity"
protocol_profile: "illumina"
YAML

echo "Wrote $CONFIG"
echo "Project skeleton ready for nf-core/smrnaseq 2.4.1."
echo "Next: review configs/smrnaseq_params.yaml and input/smrnaseq_samplesheet.csv, then run bash scripts/input_validate.sh."
