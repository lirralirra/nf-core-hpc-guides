#!/usr/bin/env bash
set -euo pipefail

SAMPLESHEET="${1:-input/atacseq_samplesheet.csv}"

fail() {
  echo "ERROR: $*" >&2
  exit 1
}

[[ -f "$SAMPLESHEET" ]] || fail "samplesheet not found: $SAMPLESHEET"

header="$(head -n 1 "$SAMPLESHEET" | tr -d '\r')"
case "$header" in
  sample,fastq_1,fastq_2,replicate|sample,fastq_1,fastq_2,replicate,control,control_replicate) ;;
  *) fail "header must be sample,fastq_1,fastq_2,replicate optionally followed by control,control_replicate" ;;
esac

awk -F',' '
  NR == 1 { next }
  NF != 4 && NF != 6 { printf "Line %d has %d columns, expected 4 or 6\n", NR, NF; bad = 1; next }
  $1 == "" { printf "Line %d has empty sample\n", NR; bad = 1 }
  $2 == "" { printf "Line %d has empty fastq_1\n", NR; bad = 1 }
  $4 !~ /^[0-9]+$/ || $4 < 1 { printf "Line %d replicate must be an integer starting at 1\n", NR; bad = 1 }
  NF == 6 && (($5 == "" && $6 != "") || ($5 != "" && $6 == "")) { printf "Line %d control and control_replicate must be provided together\n", NR; bad = 1 }
  NF == 6 && $6 != "" && ($6 !~ /^[0-9]+$/ || $6 < 1) { printf "Line %d control_replicate must be an integer starting at 1\n", NR; bad = 1 }
  $1 ~ /[ ,]/ { printf "Line %d sample contains space/comma: %s\n", NR, $1; bad = 1 }
  END {
    if (NR < 2) { print "Samplesheet has no samples"; bad = 1 }
    exit bad
  }
' "$SAMPLESHEET" || fail "samplesheet validation failed"

while IFS=, read -r sample fastq_1 fastq_2 _rest; do
  [[ "$sample" == "sample" ]] && continue
  [[ -f "$fastq_1" ]] || fail "FASTQ file not found: $fastq_1"
  if [[ -n "$fastq_2" ]]; then
    [[ -f "$fastq_2" ]] || fail "FASTQ file not found: $fastq_2"
  fi
done < "$SAMPLESHEET"

echo "ATAC-seq samplesheet looks structurally valid."
