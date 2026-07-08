#!/usr/bin/env bash
set -euo pipefail

SAMPLESHEET="${1:-input/rnasplice_samplesheet.csv}"
CONTRASTS="${2:-input/rnasplice_contrasts.csv}"
CONDITIONS_FILE="$(mktemp)"
trap 'rm -f "$CONDITIONS_FILE"' EXIT

fail() {
  echo "ERROR: $*" >&2
  exit 1
}

[[ -f "$SAMPLESHEET" ]] || fail "samplesheet not found: $SAMPLESHEET"
[[ -f "$CONTRASTS" ]] || fail "contrastsheet not found: $CONTRASTS"

sample_header="$(head -n 1 "$SAMPLESHEET" | tr -d '\r')"
contrast_header="$(head -n 1 "$CONTRASTS" | tr -d '\r')"

[[ "$sample_header" == "sample,fastq_1,fastq_2,strandedness,condition" ]] \
  || fail "rnasplice FASTQ samplesheet header must be: sample,fastq_1,fastq_2,strandedness,condition"

[[ "$contrast_header" == "contrast,treatment,control" ]] \
  || fail "contrastsheet header must be: contrast,treatment,control"

awk -F',' '
  NR == 1 { next }
  NF != 5 { printf "Line %d has %d columns, expected 5\n", NR, NF; bad = 1; next }
  $1 == "" { printf "Line %d has empty sample\n", NR; bad = 1 }
  $2 == "" { printf "Line %d has empty fastq_1\n", NR; bad = 1 }
  $4 !~ /^(forward|reverse|unstranded)$/ {
    printf "Line %d has invalid strandedness %s\n", NR, $4; bad = 1
  }
  $5 == "" { printf "Line %d has empty condition\n", NR; bad = 1 }
  $1 ~ /[ ,]/ { printf "Line %d sample contains space/comma: %s\n", NR, $1; bad = 1 }
  $5 ~ /[ ,]/ { printf "Line %d condition contains space/comma: %s\n", NR, $5; bad = 1 }
  { conditions[$5] = 1 }
  END {
    if (NR < 2) {
      print "Samplesheet has no samples"; bad = 1
    }
    for (condition in conditions) {
      print condition > conditions_file
    }
    exit bad
  }
' conditions_file="$CONDITIONS_FILE" "$SAMPLESHEET" || fail "samplesheet validation failed"

while IFS=, read -r _sample fastq_1 fastq_2 _strandedness _condition; do
  [[ "$_sample" == "sample" ]] && continue
  [[ -f "$fastq_1" ]] || fail "FASTQ file not found: $fastq_1"
  if [[ -n "$fastq_2" ]]; then
    [[ -f "$fastq_2" ]] || fail "FASTQ file not found: $fastq_2"
  fi
done < "$SAMPLESHEET"

awk -F',' '
  NR == FNR { conditions[$1] = 1; next }
  FNR == 1 { next }
  { contrast_rows++ }
  NF != 3 { printf "Line %d has %d columns, expected 3\n", FNR, NF; bad = 1; next }
  $1 == "" { printf "Line %d has empty contrast\n", FNR; bad = 1 }
  !($2 in conditions) { printf "Line %d treatment condition not in samplesheet: %s\n", FNR, $2; bad = 1 }
  !($3 in conditions) { printf "Line %d control condition not in samplesheet: %s\n", FNR, $3; bad = 1 }
  END {
    if (contrast_rows < 1) {
      print "Contrastsheet has no contrasts"; bad = 1
    }
    exit bad
  }
' "$CONDITIONS_FILE" "$CONTRASTS" || fail "contrastsheet validation failed"

echo "rnasplice inputs look structurally valid."
