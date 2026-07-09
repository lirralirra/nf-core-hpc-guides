#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
mkdir -p configs input logs reports checks work

[[ -f "templates/differentialabundance_params.yaml" && ! -f "configs/differentialabundance_params.yaml" ]] && cp "templates/differentialabundance_params.yaml" "configs/differentialabundance_params.yaml"
[[ -f "templates/differentialabundance_samplesheet.csv" && ! -f "input/differentialabundance_samplesheet.csv" ]] && cp "templates/differentialabundance_samplesheet.csv" "input/differentialabundance_samplesheet.csv"
[[ -f "templates/differentialabundance_contrasts.yaml" && ! -f "input/differentialabundance_contrasts.yaml" ]] && cp "templates/differentialabundance_contrasts.yaml" "input/differentialabundance_contrasts.yaml"
[[ -f "templates/gene_counts_matrix.tsv" && ! -f "input/gene_counts_matrix.tsv" ]] && cp "templates/gene_counts_matrix.tsv" "input/gene_counts_matrix.tsv"

HPC_USER="${HPC_USER:-your_username}"
HPC_HOST="${HPC_HOST:-p2-log-2.hpc.adelaide.edu.au}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-/hpcfs/users/${HPC_USER}/easy_differentialabundance_projects/$(basename "$PWD")}"
PROJECT_NAME="${PROJECT_NAME:-$(basename "$PWD")}"
PROJECT_OWNER="${PROJECT_OWNER:-}"
PROJECT_DESCRIPTION="${PROJECT_DESCRIPTION:-differentialabundance nf-core Phoenix HPC project}"
CREATED_DATE="${CREATED_DATE:-$(date +%Y-%m-%d)}"

cat > "$CONFIG" <<YAML
project_name: "$PROJECT_NAME"
project_description: "$PROJECT_DESCRIPTION"
project_owner: "$PROJECT_OWNER"
created_date: "$CREATED_DATE"
guide_version: "v1.0.0"
template_version: "v1.0.0"
pipeline_name: "nf-core/differentialabundance"
pipeline_version: "2.0.0"
hpc_user: "$HPC_USER"
hpc_host: "$HPC_HOST"
hpc_project_dir: "$HPC_PROJECT_DIR"
params_file: "configs/differentialabundance_params.yaml"
samplesheet: "input/differentialabundance_samplesheet.csv"
nextflow_config: "nextflow.config"
profile: "singularity"
workdir: "work/differentialabundance"
outdir: "results/differentialabundance"
cache_dir: "singularity_cache"
nextflow_module: "Nextflow/25.10.4"
apptainer_module: "Apptainer/1.2.5-GCCcore-12.3.0"
memory: "8GB"
walltime: "72:00:00"
YAML
cat >> "$CONFIG" <<'YAML'
container_profile: "singularity"
analysis_profile: "rnaseq"
contrasts: "input/differentialabundance_contrasts.yaml"
matrix: "input/gene_counts_matrix.tsv"
YAML

echo "Wrote $CONFIG"
echo "Project skeleton ready for nf-core/differentialabundance 2.0.0."
echo "Next: review configs/differentialabundance_params.yaml and input/differentialabundance_samplesheet.csv, then run bash scripts/input_validate.sh."
