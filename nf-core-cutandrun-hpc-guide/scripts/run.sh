#!/usr/bin/env bash
#SBATCH --job-name=cutandrun_full
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1         # Nextflow driver only; pipeline steps run as their own SLURM jobs
#SBATCH --mem=8GB                 # driver memory (per-step CPU/memory come from nextflow.config)
#SBATCH --time=72:00:00           # driver must outlast the whole pipeline
#SBATCH -p batch                  # default Phoenix partition for the driver job
# #SBATCH --account=<account>          # uncomment/set if Phoenix requires an account
# #SBATCH --mail-type=ALL
# #SBATCH --mail-user=you@adelaide.edu.au
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
mkdir -p logs

get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^[\042\047]+|[\042\047]+$/, "", v); print v; exit }' "$CONFIG"
}

CACHE_DIR="$(get_config cache_dir)"

# --- Phoenix HPC environment (adjust module versions if Phoenix changes them) ---
# Compute nodes have no internet. Pre-pull the pipeline ONCE on a login node:
#   nextflow pull nf-core/cutandrun -r <version>
module purge 2> /dev/null || true
module load Nextflow/25.10.2 2> /dev/null || true
module load Apptainer/1.2.5-GCCcore-12.3.0 2> /dev/null || true
export NXF_OPTS='-Xms1g -Xmx4g'
export NXF_OFFLINE='true'
export NXF_APPTAINER_CACHEDIR="${NXF_APPTAINER_CACHEDIR:-${CACHE_DIR:-$PWD/apptainer_cache}}"
export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
mkdir -p "$NXF_APPTAINER_CACHEDIR" "$NXF_SINGULARITY_CACHEDIR" "$APPTAINER_CACHEDIR"

PROFILE="$(get_config profile)"
PROFILE="${PROFILE:-apptainer}"
PIPELINE_VERSION="$(get_config pipeline_version)"
PIPELINE_VERSION="${PIPELINE_VERSION:-3.2.2}"
SAMPLESHEET="$(get_config samplesheet)"
OUTDIR="$(get_config outdir)"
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
MEMORY="$(get_config memory)"
CPU="$(get_config cpu)"
WALLTIME="$(get_config walltime)"
BOWTIE2_RESOURCE_CONFIG="$(get_config bowtie2_resource_config)"
NF_CONFIG="${NF_CONFIG:-nextflow.config}"

# Write resource limits as a Nextflow config. nf-core/cutandrun keeps the
# --max_cpus/--max_memory/--max_time params, but process.resourceLimits is the
# robust way to cap every step (Nextflow 24.04+; ignored on older versions).
write_resource_config() {
  local res=() mem_gb conf="configs/resource_limits.config"
  mem_gb="$(printf '%s' "$MEMORY" | grep -oE '^[0-9]+(\.[0-9]+)?' || true)"
  [[ -n "$CPU" && "$CPU" != "auto" && "$CPU" != "unknown" ]] && res+=("cpus: ${CPU}")
  [[ -n "$mem_gb" ]] && res+=("memory: ${mem_gb}.GB")
  [[ -n "$WALLTIME" && "$WALLTIME" != "auto" && "$WALLTIME" != "unknown" ]] && res+=("time: ${WALLTIME}")
  if [[ ${#res[@]} -gt 0 ]]; then
    mkdir -p configs
    printf 'process {\n  resourceLimits = [ %s ]\n}\n' "$(
      IFS=,
      echo "${res[*]}"
    )" > "$conf"
    printf '%s' "$conf"
  fi
}

if ! command -v nextflow > /dev/null 2>&1; then
  echo "ERROR: nextflow not found in PATH. Load/install Nextflow first (e.g. 'module load Nextflow')." >&2
  exit 1
fi
echo "Using nf-core/cutandrun version: $PIPELINE_VERSION"

# nf-core/cutandrun takes a GTF annotation (it derives a gene BED internally).
# If you only have a GFF3, convert it once, e.g.:
#   gffread genes.gff3 -T -o genes.gtf
cmd=(nextflow run nf-core/cutandrun
  -r "$PIPELINE_VERSION"
  -offline
  --igenomes_ignore
  -profile "$PROFILE"
  --input "$SAMPLESHEET"
  --outdir "$OUTDIR"
  --fasta "$REFERENCE"
  --gtf "$ANNOTATION"
  --peakcaller "$PEAKCALLER"
  --normalisation_mode "$NORMALISATION_MODE"
  -work-dir "$WORKDIR")

if [[ -f "$NF_CONFIG" ]]; then
  cmd+=(-c "$NF_CONFIG")
fi

# Spike-in genome is aligned in every run; provide a local FASTA so it works
# offline on Phoenix compute nodes (E. coli K12 MG1655 by default).
if [[ -n "$SPIKEIN_FASTA" && -f "$SPIKEIN_FASTA" ]]; then
  cmd+=(--spikein_fasta "$SPIKEIN_FASTA")
fi

# Optional ENCODE-style blacklist of problematic regions.
if [[ -n "$BLACKLIST" && -f "$BLACKLIST" ]]; then
  cmd+=(--blacklist "$BLACKLIST")
fi

# IgG control normalisation of peaks (default on). Disable for designs with no control.
if [[ "$USE_CONTROL" != "true" ]]; then
  cmd+=(--use_control false)
fi

# nf-core/cutandrun defaults to deduplicating control reads only. This guide
# defaults to a conservative target/control-consistent policy; set
# dedup_target_reads: false if you intentionally want the official default.
if [[ "$DEDUP_TARGET_READS" == "true" ]]; then
  cmd+=(--dedup_target_reads)
fi

if [[ -n "$IGG_SCALE_FACTOR" ]]; then
  cmd+=(--igg_scale_factor "$IGG_SCALE_FACTOR")
fi

if [[ -n "$SEACR_NORM" ]]; then
  cmd+=(--seacr_norm "$SEACR_NORM")
fi

if [[ -n "$SEACR_STRINGENT" ]]; then
  cmd+=(--seacr_stringent "$SEACR_STRINGENT")
fi

# MACS2 needs an effective genome size when no iGenomes reference is used.
if [[ "$PEAKCALLER" == *macs2* && -n "$MACS_GSIZE" ]]; then
  cmd+=(--macs_gsize "$MACS_GSIZE")
fi
if [[ "$PEAKCALLER" == *macs2* ]]; then
  cmd+=(--macs2_narrow_peak "$MACS2_NARROW_PEAK")
  if [[ -n "$MACS2_QVALUE" ]]; then
    cmd+=(--macs2_qvalue "$MACS2_QVALUE")
  fi
fi

cmd+=(--skip_heatmaps "$SKIP_HEATMAPS")
cmd+=(--dt_calc_all_matrix "$DT_CALC_ALL_MATRIX")

RES_CONF="$(write_resource_config)"
if [[ -n "$RES_CONF" ]]; then
  cmd+=(-c "$RES_CONF")
fi
if [[ -n "$BOWTIE2_RESOURCE_CONFIG" && -f "$BOWTIE2_RESOURCE_CONFIG" ]]; then
  cmd+=(-c "$BOWTIE2_RESOURCE_CONFIG")
fi

extra_args=("$@")
has_resume=false
for arg in "${extra_args[@]}"; do
  [[ "$arg" == "-resume" ]] && has_resume=true
done
if [[ "$has_resume" == "false" ]]; then
  extra_args=(-resume "${extra_args[@]}")
fi

"${cmd[@]}" "${extra_args[@]}" 2>&1 | tee logs/full_run.log
