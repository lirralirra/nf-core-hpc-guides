#!/usr/bin/env bash
#SBATCH --job-name=cutandrun_one_sample
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1         # Nextflow driver only; pipeline steps run as their own SLURM jobs
#SBATCH --mem=8GB                 # driver memory
#SBATCH --time=24:00:00           # driver must outlast the one-sample run
#SBATCH -p batch                  # default Phoenix partition for the driver job
#SBATCH --mail-type=NONE          # validation may retry/resume; keep inbox quiet
# #SBATCH --account=<account>          # uncomment/set if Phoenix requires an account
set -euo pipefail

ALLOW_FIXES="${ALLOW_FIXES:-false}"
SAMPLE_MODE="${SAMPLE_MODE:-largest}"
SAMPLE_ID="${SAMPLE_ID:-}"
CONFIG="${CONFIG:-configs/configure.yaml}"
REPORT="reports/one_sample_validation_report.md"
RUN_ID="${SLURM_JOB_ID:-manual_$(date +%Y%m%d_%H%M%S)}"
TRACE="logs/one_sample_trace_${RUN_ID}.txt"
mkdir -p checks reports logs work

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

{
  echo "# One Sample Validation Report"
  echo
  echo "Generated: $(date)"
  echo
  echo "Sample mode: ${SAMPLE_MODE}"
  echo "Automatic fixes allowed: ${ALLOW_FIXES}"
} > "$REPORT"

SAMPLESHEET="$(get_config samplesheet)"
REFERENCE="$(get_config reference)"
ANNOTATION="$(get_config annotation)"
SPIKEIN_FASTA="$(get_config spikein_fasta)"
BLACKLIST="$(get_config blacklist)"
PEAKCALLER="$(get_config peakcaller)"
PEAKCALLER="${PEAKCALLER:-seacr}"
NORMALISATION_MODE="$(get_config normalisation_mode)"
NORMALISATION_MODE="${NORMALISATION_MODE:-Spikein}"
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
PIPELINE_VERSION="$(get_config pipeline_version)"
PIPELINE_VERSION="${PIPELINE_VERSION:-3.2.2}"
PROFILE="$(get_config profile)"
PROFILE="${PROFILE:-apptainer}"
OUTDIR="$(get_config outdir)"
WORKDIR="$(get_config workdir)"
MEMORY="$(get_config memory)"
CPU="$(get_config cpu)"
WALLTIME="$(get_config walltime)"
NF_CONFIG="${NF_CONFIG:-nextflow.config}"

# Build a one-row samplesheet from a single target sample. The one-sample run
# validates infrastructure and resources, so it runs with --use_control false
# (no IgG pairing required); the full run uses your configured control setting.
ONE_SAMPLE_SHEET="input/one_sample.samplesheet.csv"
head -n 1 "$SAMPLESHEET" > "$ONE_SAMPLE_SHEET"

file_size() {
  local file="$1"
  if stat -c '%s' "$file" > /dev/null 2>&1; then
    stat -c '%s' "$file"
  elif stat -f '%z' "$file" > /dev/null 2>&1; then
    stat -f '%z' "$file"
  else
    echo 0
  fi
}

select_sample_line() {
  case "$SAMPLE_MODE" in
    user)
      if [[ -z "$SAMPLE_ID" ]]; then
        echo "SAMPLE_MODE=user requires SAMPLE_ID (matched against the group column)." >&2
        return 1
      fi
      awk -F, -v sample="$SAMPLE_ID" 'NR>1 && $1 == sample {print; found=1; exit} END {if (!found) exit 1}' "$SAMPLESHEET"
      ;;
    first)
      tail -n +2 "$SAMPLESHEET" | head -n 1
      ;;
    smallest | largest)
      local sort_flag="-nr"
      [[ "$SAMPLE_MODE" == "smallest" ]] && sort_flag="-n"
      tail -n +2 "$SAMPLESHEET" | while IFS=, read -r group replicate fastq_1 fastq_2 control rest; do
        [[ -z "$group" ]] && continue
        size=$(($(file_size "$fastq_1") + $(file_size "$fastq_2")))
        printf "%020d,%s,%s,%s,%s,%s\n" "$size" "$group" "$replicate" "$fastq_1" "$fastq_2" "$control"
      done | sort "$sort_flag" | head -n 1 | cut -d, -f2-
      ;;
    *)
      echo "Unknown SAMPLE_MODE: $SAMPLE_MODE. Use largest, smallest, first, or user." >&2
      return 1
      ;;
  esac
}

selected_line="$(select_sample_line)"
if [[ -z "$selected_line" ]]; then
  echo "No sample selected. Check $SAMPLESHEET and SAMPLE_MODE." | tee -a "$REPORT"
  exit 1
fi
# Drop any control reference so the single row validates without its IgG pair.
selected_line="$(awk -F, 'BEGIN{OFS=","} {$5=""; print}' <<< "$selected_line")"
echo "$selected_line" >> "$ONE_SAMPLE_SHEET"
echo "Selected sample (group): $(printf '%s\n' "$selected_line" | cut -d, -f1)" >> "$REPORT"

# nf-core/cutandrun keeps --max_* params, but process.resourceLimits is the
# robust per-step cap (Nextflow 24.04+).
add_resource_limits() {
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
    cmd+=(-c "$conf")
  fi
}

set_config_value() {
  local key="$1"
  local value="$2"
  awk -v key="$key" -v value="$value" '
    BEGIN {done=0}
    $1 == key ":" {$0 = key ": " value; done=1}
    {print}
    END {if (!done) print key ": " value}
  ' "$CONFIG" > "${CONFIG}.tmp"
  mv "${CONFIG}.tmp" "$CONFIG"
}

bump_memory() {
  local number="${MEMORY%G}"
  if [[ "$number" =~ ^[0-9]+$ ]]; then
    number=$((number * 2))
  else
    number=128
  fi
  MEMORY="${number}G"
  set_config_value memory "\"$MEMORY\""
  echo "Safe fix: increased max memory to $MEMORY." >> "$REPORT"
}

bump_walltime() {
  WALLTIME="48.h"
  set_config_value walltime "\"$WALLTIME\""
  echo "Safe fix: increased max walltime to $WALLTIME." >> "$REPORT"
}

move_workdir_to_retry_area() {
  WORKDIR="${WORKDIR%/}_retry"
  mkdir -p "$WORKDIR"
  set_config_value workdir "\"$WORKDIR\""
  echo "Safe fix: moved validation work directory to $WORKDIR." >> "$REPORT"
}

round_up_to_multiple() {
  local value="$1"
  local multiple="$2"
  echo $((((value + multiple - 1) / multiple) * multiple))
}

recommend_resources_from_trace() {
  [[ -f "$TRACE" ]] || return 0

  local recommendation
  recommendation="$(awk -F'\t' '
    function mem_gb(value, n, unit) {
      n = value
      sub(/ .*/, "", n)
      unit = value
      sub(/^[0-9.]+ /, "", unit)
      if (unit == "TB") return n * 1024
      if (unit == "GB") return n
      if (unit == "MB") return n / 1024
      if (unit == "KB") return n / 1024 / 1024
      return n
    }
    function hours(value, total, i, part, n, unit) {
      total = 0
      gsub(/,/, "", value)
      split(value, part, " ")
      for (i in part) {
        n = part[i]
        unit = n
        sub(/^[0-9.]+/, "", unit)
        sub(/[a-zA-Z]+$/, "", n)
        if (unit == "d") total += n * 24
        else if (unit == "h") total += n
        else if (unit == "m") total += n / 60
        else if (unit == "s") total += n / 3600
      }
      return total
    }
    NR == 1 {
      for (i = 1; i <= NF; i++) col[$i] = i
      next
    }
    ($(col["status"]) == "COMPLETED" || $(col["status"]) == "CACHED") && $(col["name"]) ~ /BOWTIE2_BUILD|BOWTIE2_ALIGN/ {
      rss = mem_gb($(col["peak_rss"]))
      if (rss > max_rss) {
        max_rss = rss
        max_rss_task = $(col["name"])
      }
      cpu = $(col["%cpu"])
      gsub(/%/, "", cpu)
      if (cpu > max_cpu) max_cpu = cpu
      t = hours($(col["realtime"]))
      if (t == 0) t = hours($(col["duration"]))
      if (t > max_hours) {
        max_hours = t
        max_time_task = $(col["name"])
      }
    }
    END {
      if (max_rss > 0 || max_cpu > 0 || max_hours > 0) {
        printf "%.2f\t%.0f\t%.2f\t%s\t%s\n", max_rss, max_cpu, max_hours, max_rss_task, max_time_task
      }
    }
  ' "$TRACE")"

  [[ -n "$recommendation" ]] || return 0

  local peak_rss_gb peak_cpu_pct max_hours peak_rss_task max_time_task
  IFS=$'\t' read -r peak_rss_gb peak_cpu_pct max_hours peak_rss_task max_time_task <<< "$recommendation"

  local min_mem=32 min_cpu=4 min_walltime=12
  local rec_memory rec_memory_gb rec_cpu rec_walltime bowtie2_max_forks
  rec_memory="$(awk -v peak="$peak_rss_gb" -v min="$min_mem" 'BEGIN {
    rec = int((peak * 1.35) + 4 + 0.999)
    if (rec < min) rec = min
    printf "%d", rec
  }')"
  rec_memory_gb="$(round_up_to_multiple "$rec_memory" 8)"
  rec_memory="${rec_memory_gb}G"

  rec_cpu="$(awk -v peak="$peak_cpu_pct" -v min="$min_cpu" 'BEGIN {
    rec = int((peak / 100 * 1.25) + 0.999)
    if (rec < min) rec = min
    printf "%d", rec
  }')"

  rec_walltime="$(awk -v peak="$max_hours" -v min="$min_walltime" 'BEGIN {
    rec = int((peak * 2) + 0.999)
    if (rec < min) rec = min
    printf "%d.h", rec
  }')"
  bowtie2_max_forks=$((200 / rec_memory_gb))
  [[ "$bowtie2_max_forks" -lt 1 ]] && bowtie2_max_forks=1
  [[ "$bowtie2_max_forks" -gt 4 ]] && bowtie2_max_forks=4

  {
    echo
    echo "## Bowtie2 resource recommendation from one-sample trace"
    echo
    echo "Trace file: \`$TRACE\`"
    echo
    echo "- Bowtie2 peak RSS: ${peak_rss_gb} GB"
    echo "- Bowtie2 peak CPU: ${peak_cpu_pct}%"
    echo "- Bowtie2 longest task realtime: ${max_hours} h"
    echo "- Bowtie2 memory-driving task: ${peak_rss_task:-unknown}"
    echo "- Bowtie2 time-driving task: ${max_time_task:-unknown}"
    echo
    echo "Recommended Bowtie2 override for Step 6:"
    echo
    echo "- Bowtie2 memory: \`$rec_memory\`"
    echo "- Bowtie2 cpu: \`$rec_cpu\`"
    echo "- Bowtie2 walltime: \`$rec_walltime\`"
    echo "- Bowtie2 maxForks: \`$bowtie2_max_forks\`"
    echo
    echo "Only Bowtie2-specific settings are recommended. Other nf-core/cutandrun process resources are left unchanged unless they fail or are manually tuned. Bowtie2 alignment maxForks is calculated from a 200 GB total Bowtie2 memory budget and capped at 4."
  } >> "$REPORT"

  if [[ "$ALLOW_FIXES" == "true" ]]; then
    local bt2_conf="configs/bowtie2_resource_recommendation.config"
    cat > "$bt2_conf" << CONF
process {
  withName: '.*:BOWTIE2_BUILD' {
    cpus = ${rec_cpu}
    memory = '${rec_memory_gb} GB'
    time = '${rec_walltime}'
    errorStrategy = 'retry'
    maxRetries = 2
  }

  withName: '.*:BOWTIE2_ALIGN' {
    cpus = ${rec_cpu}
    memory = '${rec_memory_gb} GB'
    time = '${rec_walltime}'
    maxForks = ${bowtie2_max_forks}
    errorStrategy = 'retry'
    maxRetries = 2
  }
}
CONF
    set_config_value bowtie2_resource_config "\"$bt2_conf\""
    echo "Applied Bowtie2-specific resource recommendation to $bt2_conf and recorded it in $CONFIG because ALLOW_FIXES=true." >> "$REPORT"
  else
    echo "Recommendation not applied. Re-run with ALLOW_FIXES=true to write configs/bowtie2_resource_recommendation.config and use it in Step 6 automatically." >> "$REPORT"
  fi
}

prepare_runtime_dirs() {
  export NXF_SINGULARITY_CACHEDIR="${NXF_SINGULARITY_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
  export APPTAINER_CACHEDIR="${APPTAINER_CACHEDIR:-$NXF_APPTAINER_CACHEDIR}"
  export TMPDIR="${TMPDIR:-$PWD/work/tmp}"
  mkdir -p "$NXF_APPTAINER_CACHEDIR" "$NXF_SINGULARITY_CACHEDIR" "$APPTAINER_CACHEDIR" "$TMPDIR" "$WORKDIR" checks logs reports
  echo "Safe fix: prepared cache, temporary, and work directories." >> "$REPORT"
}

run_one_sample() {
  local run_workdir="${WORKDIR%/}/one_sample_validation"
  cmd=(nextflow run nf-core/cutandrun
    -r "$PIPELINE_VERSION"
    -offline
    --igenomes_ignore
    -profile "$PROFILE"
    --input "$ONE_SAMPLE_SHEET"
    --outdir "checks/one_sample_validation"
    --fasta "$REFERENCE"
    --gtf "$ANNOTATION"
    --peakcaller "$PEAKCALLER"
    --normalisation_mode "$NORMALISATION_MODE"
    --use_control false
    -work-dir "$run_workdir")

  if [[ -f "$NF_CONFIG" ]]; then
    cmd+=(-c "$NF_CONFIG")
  fi
  if [[ -n "$SPIKEIN_FASTA" && -f "$SPIKEIN_FASTA" ]]; then
    cmd+=(--spikein_fasta "$SPIKEIN_FASTA")
  fi
  if [[ -n "$BLACKLIST" && -f "$BLACKLIST" ]]; then
    cmd+=(--blacklist "$BLACKLIST")
  fi
  if [[ "$DEDUP_TARGET_READS" == "true" ]]; then
    cmd+=(--dedup_target_reads)
  fi
  cmd+=(--igg_scale_factor "$IGG_SCALE_FACTOR")
  cmd+=(--seacr_norm "$SEACR_NORM")
  cmd+=(--seacr_stringent "$SEACR_STRINGENT")
  if [[ "$PEAKCALLER" == *macs2* && -n "$MACS_GSIZE" ]]; then
    cmd+=(--macs_gsize "$MACS_GSIZE")
  fi
  if [[ "$PEAKCALLER" == *macs2* ]]; then
    cmd+=(--macs2_narrow_peak "$MACS2_NARROW_PEAK")
    cmd+=(--macs2_qvalue "$MACS2_QVALUE")
  fi
  cmd+=(--skip_heatmaps "$SKIP_HEATMAPS")
  cmd+=(--dt_calc_all_matrix "$DT_CALC_ALL_MATRIX")
  add_resource_limits
  rm -f "$TRACE"
  "${cmd[@]}" -resume -with-trace "$TRACE" 2>&1 | tee logs/one_sample_run.log
}

if ! command -v nextflow > /dev/null 2>&1; then
  echo "ERROR: nextflow not found in PATH. Load/install Nextflow first (e.g. 'module load Nextflow')." | tee -a "$REPORT" >&2
  exit 1
fi
echo "Using nf-core/cutandrun version: $PIPELINE_VERSION"

if ! run_one_sample; then
  if [[ "$ALLOW_FIXES" == "true" ]]; then
    echo "Initial one sample run failed. Applying safe infrastructure/resource fixes and resuming." >> "$REPORT"
    prepare_runtime_dirs
    if grep -Eiq 'out.of.memory|oom|oom-kill|slurmstepd|killed|cannot allocate|memory|exit status 137|exit status 143' logs/one_sample_run.log; then
      bump_memory
    fi
    if grep -Eiq 'time limit|walltime|wall time|exceeded.*time|DUE TO TIME LIMIT|exit status 140' logs/one_sample_run.log; then
      bump_walltime
    fi
    if grep -Eiq 'no space left|quota|disk quota exceeded|disk|scratch|tmpdir|permission denied|read-only' logs/one_sample_run.log; then
      move_workdir_to_retry_area
    fi
    run_one_sample || {
      echo "One sample validation failed after safe fixes. Review logs/one_sample_run.log" | tee -a "$REPORT"
      exit 1
    }
  else
    echo "One sample validation failed. Review logs/one_sample_run.log" | tee -a "$REPORT"
    exit 1
  fi
fi

echo "One sample validation passed." >> "$REPORT"
recommend_resources_from_trace
