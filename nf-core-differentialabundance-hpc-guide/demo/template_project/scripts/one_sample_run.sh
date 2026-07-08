#!/usr/bin/env bash
#SBATCH --job-name=differentialabundance_one_sample
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1
#SBATCH --mem=8GB
#SBATCH --time=24:00:00
#SBATCH -p batch
# #SBATCH --account=<account>
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"
get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^["'"'"']+|["'"'"']+$/, "", v); print v; exit }' "$CONFIG"
}

REPORT="reports/one_sample_validation_report.md"
mkdir -p input configs reports logs checks work
SAMPLESHEET="${SAMPLESHEET:-$(get_config samplesheet)}"
SAMPLESHEET="${SAMPLESHEET:-input/differentialabundance_samplesheet.csv}"
PARAMS_FILE="${PARAMS_FILE:-$(get_config params_file)}"
PARAMS_FILE="${PARAMS_FILE:-configs/differentialabundance_params.yaml}"
ONE_SAMPLE_SHEET="input/one_sample_differentialabundance_samplesheet.csv"
ONE_SAMPLE_PARAMS="configs/one_sample_differentialabundance_params.yaml"

bash scripts/input_validate.sh
head -n 1 "$SAMPLESHEET" > "$ONE_SAMPLE_SHEET"
awk 'NR > 1 && $0 !~ /^[[:space:]]*$/ {print; exit}' "$SAMPLESHEET" >> "$ONE_SAMPLE_SHEET"
cp "$PARAMS_FILE" "$ONE_SAMPLE_PARAMS"
awk -v input="$ONE_SAMPLE_SHEET" -v outdir="checks/one_sample" '
  BEGIN { input_done=0; outdir_done=0 }
  /^input:/ { print "input: "" input """; input_done=1; next }
  /^outdir:/ { print "outdir: "" outdir """; outdir_done=1; next }
  { print }
  END { if (!input_done) print "input: "" input """; if (!outdir_done) print "outdir: "" outdir """ }
' "$ONE_SAMPLE_PARAMS" > "${ONE_SAMPLE_PARAMS}.tmp"
mv "${ONE_SAMPLE_PARAMS}.tmp" "$ONE_SAMPLE_PARAMS"

{
  echo "# One Sample Validation Report"
  echo
  echo "Generated: $(date)"
  echo "For differentialabundance, this keeps the full matrix but subsets sample metadata to the first sample for a lightweight configuration check."
  echo "Samplesheet: $ONE_SAMPLE_SHEET"
  echo "Params: $ONE_SAMPLE_PARAMS"
} > "$REPORT"

PARAMS_FILE="$ONE_SAMPLE_PARAMS" WORKDIR="work/one_sample" bash scripts/run.sh "$@"
echo "One-sample run command completed." >> "$REPORT"
