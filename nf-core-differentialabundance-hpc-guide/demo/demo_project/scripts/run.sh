#!/usr/bin/env bash
#SBATCH --job-name=differentialabundance
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=72:00:00
#SBATCH -p batch
# #SBATCH --account=<account>
# #SBATCH --mail-type=ALL
# #SBATCH --mail-user=you@adelaide.edu.au
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^["'"'"']+|["'"'"']+$/, "", v); print v; exit }' "$CONFIG"
}

PIPELINE_VERSION="${PIPELINE_VERSION:-$(get_config pipeline_version)}"
PIPELINE_VERSION="${PIPELINE_VERSION:-2.0.0}"
CONTAINER_PROFILE="${CONTAINER_PROFILE:-$(get_config container_profile)}"
CONTAINER_PROFILE="${CONTAINER_PROFILE:-singularity}"
ANALYSIS_PROFILE="${ANALYSIS_PROFILE:-$(get_config analysis_profile)}"
ANALYSIS_PROFILE="${ANALYSIS_PROFILE:-rnaseq}"
PARAMS_FILE="${PARAMS_FILE:-$(get_config params_file)}"
PARAMS_FILE="${PARAMS_FILE:-configs/differentialabundance_params.yaml}"
NF_CONFIG="${NF_CONFIG:-$(get_config nextflow_config)}"
NF_CONFIG="${NF_CONFIG:-nextflow.config}"
WORKDIR="${WORKDIR:-$(get_config workdir)}"
WORKDIR="${WORKDIR:-work/differentialabundance}"
CACHE_DIR="${CACHE_DIR:-$(get_config cache_dir)}"
CACHE_DIR="${CACHE_DIR:-$PWD/singularity_cache}"
NEXTFLOW_MODULE="${NEXTFLOW_MODULE:-$(get_config nextflow_module)}"
NEXTFLOW_MODULE="${NEXTFLOW_MODULE:-Nextflow/25.10.4}"
APPTAINER_MODULE="${APPTAINER_MODULE:-$(get_config apptainer_module)}"
APPTAINER_MODULE="${APPTAINER_MODULE:-Apptainer/1.2.5-GCCcore-12.3.0}"

mkdir -p logs "$CACHE_DIR"
module purge 2> /dev/null || true
module load "$NEXTFLOW_MODULE" 2> /dev/null || true
module load "$APPTAINER_MODULE" 2> /dev/null || true

export NXF_OPTS="${NXF_OPTS:--Xms1g -Xmx4g}"
export NXF_OFFLINE='true'
export NXF_APPTAINER_CACHEDIR="${NXF_APPTAINER_CACHEDIR:-$CACHE_DIR}"
export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"

if ! command -v nextflow > /dev/null 2>&1; then
  echo "ERROR: nextflow not found in PATH. Load Nextflow before running." >&2
  exit 1
fi

if [[ ! -f "$PARAMS_FILE" ]]; then
  echo "ERROR: params file not found: $PARAMS_FILE" >&2
  echo "Run: bash scripts/configure.sh" >&2
  exit 1
fi

cmd=(nextflow run nf-core/differentialabundance
  -r "$PIPELINE_VERSION"
  -offline
  -profile "${ANALYSIS_PROFILE},${CONTAINER_PROFILE}"
  -params-file "$PARAMS_FILE"
  -work-dir "$WORKDIR")

if [[ -f "$NF_CONFIG" ]]; then
  cmd+=(-c "$NF_CONFIG")
fi

extra_args=("$@")
has_resume=false
for arg in "${extra_args[@]}"; do
  [[ "$arg" == "-resume" ]] && has_resume=true
done
if [[ "$has_resume" == false ]]; then
  cmd+=(-resume)
fi
cmd+=("${extra_args[@]}")

printf 'Running command:
'
printf ' %q' "${cmd[@]}"
printf '
'
"${cmd[@]}" 2>&1 | tee "logs/differentialabundance_$(date +%Y%m%d_%H%M%S).log"
