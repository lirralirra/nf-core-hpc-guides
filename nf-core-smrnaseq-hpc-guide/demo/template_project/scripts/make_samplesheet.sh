#!/usr/bin/env bash
set -euo pipefail

FASTQ_DIR="${FASTQ_DIR:-input/fastq}"
SAMPLESHEET="${SAMPLESHEET:-input/smrnaseq_samplesheet.csv}"
FORCE="${FORCE:-false}"
REPORT="reports/input_validation_report.md"
mkdir -p "$(dirname "$SAMPLESHEET")" reports

if [[ -f "$SAMPLESHEET" && "$FORCE" != "true" ]]; then
  rows="$(awk 'NR > 1 && $0 !~ /^[[:space:]]*$/ {count++} END {print count + 0}' "$SAMPLESHEET")"
  if [[ "$rows" -gt 0 ]]; then
    echo "Samplesheet already exists with $rows data row(s): $SAMPLESHEET"
    echo "Set FORCE=true to overwrite, or edit the file directly."
    exit 0
  fi
fi

if [[ ! -d "$FASTQ_DIR" ]]; then
  if [[ -f "templates/smrnaseq_samplesheet.csv" ]]; then
    cp "templates/smrnaseq_samplesheet.csv" "$SAMPLESHEET"
    echo "FASTQ directory not found; copied template samplesheet to $SAMPLESHEET."
    exit 0
  fi
  echo "FASTQ directory not found: $FASTQ_DIR" >&2
  exit 1
fi

tmp="$(mktemp)"
echo "sample,fastq_1" > "$tmp"
find "$FASTQ_DIR" -type f \( -name '*.fastq.gz' -o -name '*.fq.gz' -o -name '*.fastq' -o -name '*.fq' \) | sort | while IFS= read -r r1; do
  base="$(basename "$r1")"
  sample="$(printf '%s' "$base" | sed -E 's/_(R?1)([_.].*)?$//; s/\.(fastq|fq)(\.gz)?$//')"
  case "$base" in *_R2_*|*_R2.*|*_2.fastq.gz|*_2.fq.gz|*_2.fastq|*_2.fq) continue ;; esac
  echo "$sample,$r1" >> "$tmp"
done

rows=$(($(wc -l < "$tmp") - 1))
if [[ "$rows" -lt 1 ]]; then
  rm -f "$tmp"
  echo "ERROR: no FASTQ samples found in $FASTQ_DIR." >&2
  exit 1
fi
mv "$tmp" "$SAMPLESHEET"
echo "Wrote $SAMPLESHEET ($rows row(s))."
echo "ACTION: review the samplesheet before running nf-core/smrnaseq."
