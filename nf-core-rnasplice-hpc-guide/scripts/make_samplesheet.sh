#!/usr/bin/env bash
set -euo pipefail

FASTQ_DIR="${FASTQ_DIR:-input/fastq}"
SAMPLESHEET="${SAMPLESHEET:-input/rnasplice_samplesheet.csv}"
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
  if [[ -f "templates/rnasplice_samplesheet.csv" ]]; then
    cp "templates/rnasplice_samplesheet.csv" "$SAMPLESHEET"
    echo "FASTQ directory not found; copied template samplesheet to $SAMPLESHEET."
    exit 0
  fi
  echo "FASTQ directory not found: $FASTQ_DIR" >&2
  exit 1
fi

tmp="$(mktemp)"
echo "sample,fastq_1,fastq_2,strandedness,condition" > "$tmp"
find "$FASTQ_DIR" -type f \( -name '*.fastq.gz' -o -name '*.fq.gz' -o -name '*.fastq' -o -name '*.fq' \) | sort | while IFS= read -r r1; do
  base="$(basename "$r1")"
  sample="$(printf '%s' "$base" | sed -E 's/_(R?1)([_.].*)?$//; s/\.(fastq|fq)(\.gz)?$//')"
  if [[ "$base" == *_R1_* || "$base" == *_R1.* ]]; then
    r2="${r1/_R1/_R2}"
  elif [[ "$base" == *_1.fastq.gz || "$base" == *_1.fq.gz || "$base" == *_1.fastq || "$base" == *_1.fq ]]; then
    r2="${r1%_1.*}_2.${r1##*_1.}"
  else
    continue
  fi
  if [[ -f "$r2" ]]; then
    echo "$sample,$r1,$r2,forward,condition" >> "$tmp"
  else
    echo "- Unmatched R1 FASTQ: $r1" >> "$REPORT"
  fi
done

rows=$(($(wc -l < "$tmp") - 1))
if [[ "$rows" -lt 1 ]]; then
  rm -f "$tmp"
  echo "ERROR: no FASTQ samples found in $FASTQ_DIR." >&2
  exit 1
fi
mv "$tmp" "$SAMPLESHEET"
echo "Wrote $SAMPLESHEET ($rows row(s))."
echo "ACTION: review the samplesheet before running nf-core/rnasplice."
