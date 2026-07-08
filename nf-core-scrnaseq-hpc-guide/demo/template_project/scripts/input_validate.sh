#!/usr/bin/env bash
set -euo pipefail

SAMPLESHEET="${1:-input/scrnaseq_samplesheet.csv}"

fail() {
  echo "ERROR: $*" >&2
  exit 1
}

[[ -f "$SAMPLESHEET" ]] || fail "samplesheet not found: $SAMPLESHEET"
header="$(head -n 1 "$SAMPLESHEET" | tr -d '\r')"
case "$header" in
  sample,fastq_1,fastq_2|sample,fastq_1,fastq_2,expected_cells) ;;
  *) fail "header must start with sample,fastq_1,fastq_2; optional fourth column is expected_cells" ;;
esac

awk -F',' '
  NR == 1 { next }
  NF != 3 && NF != 4 { printf "Line %d has %d columns, expected 3 or 4\n", NR, NF; bad = 1; next }
  $1 == "" { printf "Line %d has empty sample\n", NR; bad = 1 }
  $2 == "" { printf "Line %d has empty fastq_1\n", NR; bad = 1 }
  $3 == "" { printf "Line %d has empty fastq_2\n", NR; bad = 1 }
  NF == 4 && ($4 !~ /^[0-9]+$/ || $4 < 1) { printf "Line %d expected_cells must be a positive integer when provided\n", NR; bad = 1 }
  $1 ~ /[ ,]/ { printf "Line %d sample contains space/comma: %s\n", NR, $1; bad = 1 }
  END {
    if (NR < 2) { print "Samplesheet has no samples"; bad = 1 }
    exit bad
  }
' "$SAMPLESHEET" || fail "samplesheet validation failed"

while IFS=, read -r sample fastq_1 fastq_2 _expected_cells; do
  [[ "$sample" == "sample" ]] && continue
  [[ -f "$fastq_1" ]] || fail "FASTQ file not found: $fastq_1"
  [[ -f "$fastq_2" ]] || fail "FASTQ file not found: $fastq_2"
done < "$SAMPLESHEET"

echo "scRNA-seq samplesheet looks structurally valid."
