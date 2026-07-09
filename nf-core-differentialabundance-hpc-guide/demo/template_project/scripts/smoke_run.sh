#!/usr/bin/env bash
#SBATCH --job-name=differentialabundance_smoke
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=08:00:00
#SBATCH -p batch
# #SBATCH --account=<account>
set -euo pipefail

# NOTE (air-gapped clusters): this smoke test uses nf-core's built-in `test`
# profile, which downloads test data from GitHub and containers from quay.io.
# It REQUIRES internet and will NOT run on an offline compute node. It is
# OPTIONAL: run it only where internet is available (e.g. an interactive
# login-node session with `bash scripts/smoke_run.sh`), or skip it entirely and
# use one_sample_run.sh (your real data, fully offline) as pre-run validation.

CONFIG="${CONFIG:-configs/configure.yaml}"
get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^["'"'"']+|["'"'"']+$/, "", v); print v; exit }' "$CONFIG"
}

REPORT="reports/smoke_test_report.md"
mkdir -p checks reports logs work
PIPELINE_VERSION="${PIPELINE_VERSION:-$(get_config pipeline_version)}"
PIPELINE_VERSION="${PIPELINE_VERSION:-2.0.0}"
CONTAINER_PROFILE="${CONTAINER_PROFILE:-$(get_config container_profile)}"
CONTAINER_PROFILE="${CONTAINER_PROFILE:-singularity}"
ANALYSIS_PROFILE="${ANALYSIS_PROFILE:-$(get_config analysis_profile)}"
ANALYSIS_PROFILE="${ANALYSIS_PROFILE:-rnaseq}"
NEXTFLOW_MODULE="${NEXTFLOW_MODULE:-$(get_config nextflow_module)}"
NEXTFLOW_MODULE="${NEXTFLOW_MODULE:-Nextflow/25.10.4}"
APPTAINER_MODULE="${APPTAINER_MODULE:-$(get_config apptainer_module)}"
APPTAINER_MODULE="${APPTAINER_MODULE:-Apptainer/1.2.5-GCCcore-12.3.0}"
CACHE_DIR="${CACHE_DIR:-$(get_config cache_dir)}"
CACHE_DIR="${CACHE_DIR:-$PWD/singularity_cache}"
module purge 2> /dev/null || true
module load "$NEXTFLOW_MODULE" 2> /dev/null || true
module load "$APPTAINER_MODULE" 2> /dev/null || true
export NXF_OPTS="${NXF_OPTS:--Xms1g -Xmx4g}"
export NXF_APPTAINER_CACHEDIR="${NXF_APPTAINER_CACHEDIR:-$CACHE_DIR}"
export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
mkdir -p "$NXF_APPTAINER_CACHEDIR"

{
  echo "# Smoke Test Report"
  echo
  echo "Generated: $(date)"
  echo "Pipeline: nf-core/differentialabundance $PIPELINE_VERSION"
  echo "Profile: "test,${ANALYSIS_PROFILE},${CONTAINER_PROFILE}""
} > "$REPORT"

bash scripts/input_validate.sh 2>&1 | tee logs/smoke_input_validate.log
nextflow pull nf-core/differentialabundance -r "$PIPELINE_VERSION" 2>&1 | tee logs/smoke_pull.log
nextflow run nf-core/differentialabundance -r "$PIPELINE_VERSION" -profile "test,${ANALYSIS_PROFILE},${CONTAINER_PROFILE}"   --outdir checks/smoke_test -work-dir work/smoke_test -resume 2>&1 | tee logs/smoke_run.log

echo "Smoke test passed." >> "$REPORT"
