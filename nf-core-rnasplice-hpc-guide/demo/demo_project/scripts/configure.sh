#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
mkdir -p configs input logs reports checks work

[[ -f "templates/rnasplice_params.yaml" && ! -f "configs/rnasplice_params.yaml" ]] && cp "templates/rnasplice_params.yaml" "configs/rnasplice_params.yaml"
[[ -f "templates/rnasplice_samplesheet.csv" && ! -f "input/rnasplice_samplesheet.csv" ]] && cp "templates/rnasplice_samplesheet.csv" "input/rnasplice_samplesheet.csv"
[[ -f "templates/rnasplice_contrasts.csv" && ! -f "input/rnasplice_contrasts.csv" ]] && cp "templates/rnasplice_contrasts.csv" "input/rnasplice_contrasts.csv"

HPC_USER="${HPC_USER:-your_username}"
HPC_HOST="${HPC_HOST:-p2-log-2.hpc.adelaide.edu.au}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-/hpcfs/users/${HPC_USER}/easy_rnasplice_projects/$(basename "$PWD")}"
PROJECT_NAME="${PROJECT_NAME:-$(basename "$PWD")}"
PROJECT_OWNER="${PROJECT_OWNER:-}"
PROJECT_DESCRIPTION="${PROJECT_DESCRIPTION:-rnasplice nf-core Phoenix HPC project}"
CREATED_DATE="${CREATED_DATE:-$(date +%Y-%m-%d)}"

cat > "$CONFIG" <<YAML
project_name: "$PROJECT_NAME"
project_description: "$PROJECT_DESCRIPTION"
project_owner: "$PROJECT_OWNER"
created_date: "$CREATED_DATE"
guide_version: "v1.0.0"
template_version: "v1.0.0"
pipeline_name: "nf-core/rnasplice"
pipeline_version: "1.0.4"
hpc_user: "$HPC_USER"
hpc_host: "$HPC_HOST"
hpc_project_dir: "$HPC_PROJECT_DIR"
params_file: "configs/rnasplice_params.yaml"
samplesheet: "input/rnasplice_samplesheet.csv"
nextflow_config: "nextflow.config"
profile: "singularity"
workdir: "work/rnasplice"
outdir: "results/rnasplice"
cache_dir: "singularity_cache"
nextflow_module: "Nextflow/25.10.2"
apptainer_module: "Apptainer/1.2.5-GCCcore-12.3.0"
memory: "8GB"
walltime: "72:00:00"
YAML
cat >> "$CONFIG" <<'YAML'
contrasts: "input/rnasplice_contrasts.csv"
YAML

echo "Wrote $CONFIG"
echo "Project skeleton ready for nf-core/rnasplice 1.0.4."
echo "Next: review configs/rnasplice_params.yaml and input/rnasplice_samplesheet.csv, then run bash scripts/input_validate.sh."
