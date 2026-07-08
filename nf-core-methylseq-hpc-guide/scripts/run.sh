#!/usr/bin/env bash
#SBATCH --job-name=methylseq
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=72:00:00
#SBATCH -p batch
# #SBATCH --account=<account>
# #SBATCH --mail-type=ALL
# #SBATCH --mail-user=you@adelaide.edu.au
set -euo pipefail

PIPELINE_VERSION="${PIPELINE_VERSION:-4.2.0}"
PROFILE="${PROFILE:-singularity}"
PARAMS_FILE="${PARAMS_FILE:-configs/methylseq_params.yaml}"
NF_CONFIG="${NF_CONFIG:-nextflow.config}"
WORKDIR="${WORKDIR:-work/methylseq}"
CACHE_DIR="${CACHE_DIR:-$PWD/singularity_cache}"

mkdir -p logs "$CACHE_DIR"

module purge 2> /dev/null || true
module load Nextflow/25.10.2 2> /dev/null || true
module load Apptainer/1.2.5-GCCcore-12.3.0 2> /dev/null || true

export NXF_OPTS="${NXF_OPTS:--Xms1g -Xmx4g}"
export NXF_APPTAINER_CACHEDIR="${NXF_APPTAINER_CACHEDIR:-$CACHE_DIR}"
export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"

if ! command -v nextflow > /dev/null 2>&1; then
  echo "ERROR: nextflow not found in PATH. Load Nextflow before running." >&2
  exit 1
fi

[[ -f "$PARAMS_FILE" ]] || {
  echo "ERROR: params file not found: $PARAMS_FILE" >&2
  echo "Copy templates/methylseq_params.yaml to configs/ and edit paths first." >&2
  exit 1
}

cmd=(nextflow run nf-core/methylseq
  -r "$PIPELINE_VERSION"
  -profile "$PROFILE"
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

printf 'Running command:\n'
printf ' %q' "${cmd[@]}"
printf '\n'

"${cmd[@]}" 2>&1 | tee "logs/methylseq_$(date +%Y%m%d_%H%M%S).log"
