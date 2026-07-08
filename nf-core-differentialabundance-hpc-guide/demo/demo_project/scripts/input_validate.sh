#!/usr/bin/env bash
set -euo pipefail

SAMPLESHEET="${1:-input/differentialabundance_samplesheet.csv}"
CONTRASTS="${2:-input/differentialabundance_contrasts.yaml}"
MATRIX="${3:-input/gene_counts_matrix.tsv}"

fail() {
  echo "ERROR: $*" >&2
  exit 1
}

[[ -f "$SAMPLESHEET" ]] || fail "samplesheet not found: $SAMPLESHEET"
[[ -f "$CONTRASTS" ]] || fail "contrasts file not found: $CONTRASTS"
[[ -f "$MATRIX" ]] || fail "matrix file not found: $MATRIX"

sample_header="$(head -n 1 "$SAMPLESHEET" | tr -d '\r')"
[[ "$sample_header" == sample,* || "$sample_header" == "sample" ]] \
  || fail "samplesheet must start with a sample column"

matrix_header="$(head -n 1 "$MATRIX" | tr -d '\r')"
first_matrix_col="${matrix_header%%$'\t'*}"
[[ "$first_matrix_col" == "gene_id" || "$first_matrix_col" == "feature_id" ]] \
  || fail "matrix first column should be gene_id or feature_id"

samples_tmp="$(mktemp)"
matrix_tmp="$(mktemp)"
trap 'rm -f "$samples_tmp" "$matrix_tmp"' EXIT

awk -F',' '
  NR == 1 { next }
  NF < 2 { printf "Line %d has too few columns\n", NR; bad = 1; next }
  $1 == "" { printf "Line %d has empty sample\n", NR; bad = 1; next }
  $1 ~ /[ ,]/ { printf "Line %d sample contains space/comma: %s\n", NR, $1; bad = 1 }
  { print $1 }
  END {
    if (NR < 2) {
      print "Samplesheet has no samples"; bad = 1
    }
    exit bad
  }
' "$SAMPLESHEET" > "$samples_tmp" || fail "samplesheet validation failed"

awk -F'\t' '
  NR == 1 {
    if (NF < 2) {
      print "Matrix has no sample columns"; exit 1
    }
    for (i = 2; i <= NF; i++) print $i
  }
' "$MATRIX" > "$matrix_tmp" || fail "matrix header validation failed"

while IFS= read -r sample; do
  grep -Fxq "$sample" "$matrix_tmp" || fail "sample not found as matrix column: $sample"
done < "$samples_tmp"

if ! grep -Eq 'target:|treatment:' "$CONTRASTS"; then
  fail "contrasts YAML should include target: or treatment:"
fi
if ! grep -Eq 'reference:|control:' "$CONTRASTS"; then
  fail "contrasts YAML should include reference: or control:"
fi

echo "differentialabundance inputs look structurally valid."
