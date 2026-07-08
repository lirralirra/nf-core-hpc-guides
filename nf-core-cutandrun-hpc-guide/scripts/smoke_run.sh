#!/usr/bin/env bash
#SBATCH --job-name=cutandrun_smoke
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1         # Nextflow driver only; pipeline steps run as their own SLURM jobs
#SBATCH --mem=8GB                 # driver memory
#SBATCH --time=08:00:00           # driver must outlast the smoke test
#SBATCH -p batch                  # default Phoenix partition for the driver job
#SBATCH --mail-type=NONE          # validation may retry/resume; keep inbox quiet
# #SBATCH --account=<account>          # uncomment/set if Phoenix requires an account
set -euo pipefail

ALLOW_FIXES="${ALLOW_FIXES:-false}"
CONFIG="${CONFIG:-configs/configure.yaml}"
REPORT="reports/smoke_test_report.md"
mkdir -p checks reports logs work

get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^[\042\047]+|[\042\047]+$/, "", v); print v; exit }' "$CONFIG"
}

CACHE_DIR="$(get_config cache_dir)"

# --- Phoenix HPC environment (adjust module versions if Phoenix changes them) ---
# The smoke test downloads tiny test data, so it needs internet access.
module purge 2> /dev/null || true
module load Nextflow/25.10.2 2> /dev/null || true
module load Apptainer/1.2.5-GCCcore-12.3.0 2> /dev/null || true
export NXF_OPTS='-Xms1g -Xmx4g'
export NXF_APPTAINER_CACHEDIR="${NXF_APPTAINER_CACHEDIR:-${CACHE_DIR:-$PWD/apptainer_cache}}"
export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
mkdir -p "$NXF_APPTAINER_CACHEDIR" "$NXF_SINGULARITY_CACHEDIR" "$APPTAINER_CACHEDIR"

# Use the configured profile (e.g. apptainer) with the built-in test data.
PROFILE="${PROFILE:-$(get_config profile)}"
PROFILE="${PROFILE:-apptainer}"
PIPELINE_VERSION="${PIPELINE_VERSION:-$(get_config pipeline_version)}"
PIPELINE_VERSION="${PIPELINE_VERSION:-3.2.2}"
SAMPLESHEET="$(get_config samplesheet)"
SAMPLESHEET="${SAMPLESHEET:-input/samplesheet.csv}"
REFERENCE="$(get_config reference)"
ANNOTATION="$(get_config annotation)"
SPIKEIN_FASTA="$(get_config spikein_fasta)"
BLACKLIST="$(get_config blacklist)"
PEAKCALLER="$(get_config peakcaller)"
PEAKCALLER="${PEAKCALLER:-seacr}"
NORMALISATION_MODE="$(get_config normalisation_mode)"
NORMALISATION_MODE="${NORMALISATION_MODE:-Spikein}"
USE_CONTROL="$(get_config use_control)"
USE_CONTROL="${USE_CONTROL:-true}"
DEDUP_TARGET_READS="$(get_config dedup_target_reads)"
DEDUP_TARGET_READS="${DEDUP_TARGET_READS:-true}"
IGG_SCALE_FACTOR="$(get_config igg_scale_factor)"
IGG_SCALE_FACTOR="${IGG_SCALE_FACTOR:-0.5}"
SEACR_NORM="$(get_config seacr_norm)"
SEACR_NORM="${SEACR_NORM:-non}"
SEACR_STRINGENT="$(get_config seacr_stringent)"
SEACR_STRINGENT="${SEACR_STRINGENT:-stringent}"
MACS2_NARROW_PEAK="$(get_config macs2_narrow_peak)"
MACS2_NARROW_PEAK="${MACS2_NARROW_PEAK:-true}"
MACS2_QVALUE="$(get_config macs2_qvalue)"
MACS2_QVALUE="${MACS2_QVALUE:-0.01}"
MACS_GSIZE="$(get_config macs_gsize)"
SKIP_HEATMAPS="$(get_config skip_heatmaps)"
SKIP_HEATMAPS="${SKIP_HEATMAPS:-false}"
DT_CALC_ALL_MATRIX="$(get_config dt_calc_all_matrix)"
DT_CALC_ALL_MATRIX="${DT_CALC_ALL_MATRIX:-false}"
WORKDIR="$(get_config workdir)"
WORKDIR="${WORKDIR:-work}"
OUTDIR="$(get_config outdir)"
OUTDIR="${OUTDIR:-results}"
NF_CONFIG="${NF_CONFIG:-nextflow.config}"

if ! command -v nextflow > /dev/null 2>&1; then
  echo "ERROR: nextflow not found in PATH. Load/install Nextflow first (e.g. 'module load Nextflow')." >&2
  exit 1
fi
echo "Using nf-core/cutandrun version: $PIPELINE_VERSION"

{
  echo "# Smoke Test Report"
  echo
  echo "Generated: $(date)"
  echo
  echo "## Purpose"
  echo "Preflight checks + a tiny built-in test run that validates the nf-core / Nextflow / HPC"
  echo "environment, warms the Apptainer container cache, and can auto-fix known issues."
  echo
  echo "## Profile"
  echo "test,${PROFILE}"
  echo
  echo "## Automatic fixes allowed"
  echo "${ALLOW_FIXES}"
} > "$REPORT"

# ---------------------------------------------------------------------------
# Preflight (runs first): environment, cache, disk, inputs, and a Nextflow
# -preview dry run on YOUR real inputs. Quick, submits no heavy jobs, and
# fails fast before the tiny test run below warms the container cache.
# ---------------------------------------------------------------------------
{
  echo
  echo "## Preflight"
  echo '```'
  echo "# modules"
  module list 2>&1 || true
  echo "NXF_APPTAINER_CACHEDIR=$NXF_APPTAINER_CACHEDIR"
  du -sh "$NXF_APPTAINER_CACHEDIR" 2> /dev/null || true
  echo "# disk"
  df -h . 2> /dev/null || true
  du -sh "$WORKDIR" "$OUTDIR" input/reference input/annotation input/spikein input/fastq 2> /dev/null || true
  du -sh references/prebuilt_indexes/* 2> /dev/null || true
  echo '```'
} >> "$REPORT"

if [[ -f "$SAMPLESHEET" && -n "$REFERENCE" && -n "$ANNOTATION" ]]; then
  echo "Preflight: running a Nextflow -preview dry run on your inputs..."
  preview_cmd=(nextflow run nf-core/cutandrun
    -r "$PIPELINE_VERSION"
    -profile "$PROFILE"
    -preview
    --input "$SAMPLESHEET"
    --outdir "checks/preflight_preview"
    --fasta "$REFERENCE"
    --gtf "$ANNOTATION"
    --peakcaller "$PEAKCALLER"
    --normalisation_mode "$NORMALISATION_MODE"
    --igenomes_ignore)
  if [[ -f "$NF_CONFIG" ]]; then
    preview_cmd+=(-c "$NF_CONFIG")
  fi
  if [[ -n "$SPIKEIN_FASTA" && -f "$SPIKEIN_FASTA" ]]; then
    preview_cmd+=(--spikein_fasta "$SPIKEIN_FASTA")
  fi
  if [[ -n "$BLACKLIST" && -f "$BLACKLIST" ]]; then
    preview_cmd+=(--blacklist "$BLACKLIST")
  fi
  if [[ "$USE_CONTROL" != "true" ]]; then
    preview_cmd+=(--use_control false)
  fi
  if [[ "$DEDUP_TARGET_READS" == "true" ]]; then
    preview_cmd+=(--dedup_target_reads)
  fi
  preview_cmd+=(--igg_scale_factor "$IGG_SCALE_FACTOR")
  preview_cmd+=(--seacr_norm "$SEACR_NORM")
  preview_cmd+=(--seacr_stringent "$SEACR_STRINGENT")
  if [[ "$PEAKCALLER" == *macs2* && -n "$MACS_GSIZE" ]]; then
    preview_cmd+=(--macs_gsize "$MACS_GSIZE")
  fi
  if [[ "$PEAKCALLER" == *macs2* ]]; then
    preview_cmd+=(--macs2_narrow_peak "$MACS2_NARROW_PEAK")
    preview_cmd+=(--macs2_qvalue "$MACS2_QVALUE")
  fi
  preview_cmd+=(--skip_heatmaps "$SKIP_HEATMAPS")
  preview_cmd+=(--dt_calc_all_matrix "$DT_CALC_ALL_MATRIX")
  if "${preview_cmd[@]}" 2>&1 | tee logs/preflight_preview.log; then
    echo "Preflight -preview: OK (workflow builds, inputs validate)" >> "$REPORT"
  else
    echo "Preflight -preview: FAILED — review logs/preflight_preview.log" | tee -a "$REPORT"
    exit 1
  fi
else
  echo "Preflight -preview: skipped (samplesheet/reference not set in $CONFIG)" >> "$REPORT"
fi

if [[ "$ALLOW_FIXES" == "true" ]]; then
  export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
  export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
  export TMPDIR="${TMPDIR:-$PWD/work/tmp}"
  mkdir -p "$NXF_APPTAINER_CACHEDIR" "$NXF_SINGULARITY_CACHEDIR" "$APPTAINER_CACHEDIR" "$TMPDIR"
fi

run_smoke_test() {
  local smoke_cmd=(nextflow run nf-core/cutandrun
    -r "${PIPELINE_VERSION}"
    -profile "test,${PROFILE}"
    --outdir "checks/smoke_test"
    -work-dir "work/smoke_test")
  if [[ -f "$NF_CONFIG" ]]; then
    smoke_cmd+=(-c "$NF_CONFIG")
  fi
  "${smoke_cmd[@]}" -resume 2>&1 | tee logs/smoke_run.log
}

if ! run_smoke_test; then
  if [[ "$ALLOW_FIXES" == "true" ]]; then
    {
      echo
      echo "Initial smoke test failed."
      echo "Applied safe infrastructure fixes: cache directories, Apptainer cache, TMPDIR, and resume retry."
    } >> "$REPORT"
    export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
    export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
    export TMPDIR="${TMPDIR:-$PWD/work/tmp}"
    mkdir -p "$NXF_APPTAINER_CACHEDIR" "$NXF_SINGULARITY_CACHEDIR" "$APPTAINER_CACHEDIR" "$TMPDIR" checks work logs reports
    run_smoke_test || {
      echo "Smoke test failed after safe fixes. Review logs/smoke_run.log" | tee -a "$REPORT"
      exit 1
    }
  else
    echo "Smoke test failed. Review logs/smoke_run.log" | tee -a "$REPORT"
    exit 1
  fi
fi

echo "Smoke test passed." >> "$REPORT"
