#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^["'"'"']+|["'"'"']+$/, "", v); print v; exit }' "$CONFIG"
}

LOCAL_DEST="${LOCAL_DEST:-./downloaded_results}"
INCLUDE_LARGE_ALIGNMENTS="${INCLUDE_LARGE_ALIGNMENTS:-false}"
LOG="logs/download_results.log"
mkdir -p logs "$LOCAL_DEST" "$LOCAL_DEST/analysis_data" "$LOCAL_DEST/qc_report" "$LOCAL_DEST/run_metadata" "$LOCAL_DEST/reproducibility_docs"
HPC_USER="${HPC_USER:-$(get_config hpc_user)}"
HPC_HOST="${HPC_HOST:-$(get_config hpc_host)}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-$(get_config hpc_project_dir)}"
HPC_SOURCE="${HPC_USER}@${HPC_HOST}:${HPC_PROJECT_DIR%/}"

if [[ -z "$HPC_USER" || "$HPC_USER" == "your_username" || -z "$HPC_HOST" || -z "$HPC_PROJECT_DIR" ]]; then
  echo "ERROR: Phoenix download source is not configured." >&2
  exit 2
fi
EXCLUDES=(--exclude 'work/' --exclude '.nextflow/')
if [[ "$INCLUDE_LARGE_ALIGNMENTS" != "true" ]]; then
  EXCLUDES+=(--exclude '*.bam' --exclude '*.bai' --exclude '*.cram')
fi
: > "$LOG"
rsync -avh --partial --progress --ignore-missing-args "${EXCLUDES[@]}"   "${HPC_SOURCE}/results/" "$LOCAL_DEST/analysis_data/" 2>&1 | tee -a "$LOG"
rsync -avh --partial --progress --ignore-missing-args   "${HPC_SOURCE}/reports/" "${HPC_SOURCE}/logs/" "${HPC_SOURCE}/.nextflow.log" "$LOCAL_DEST/run_metadata/" 2>&1 | tee -a "$LOG"
rsync -avh --partial --progress --ignore-missing-args   "${HPC_SOURCE}/configs/" "${HPC_SOURCE}/input/" "${HPC_SOURCE}/scripts/" "${HPC_SOURCE}/nextflow.config" "$LOCAL_DEST/reproducibility_docs/" 2>&1 | tee -a "$LOG"
find "$LOCAL_DEST" -type f | wc -l | sed 's/^/Downloaded files: /'
echo "Download log: $LOG"
