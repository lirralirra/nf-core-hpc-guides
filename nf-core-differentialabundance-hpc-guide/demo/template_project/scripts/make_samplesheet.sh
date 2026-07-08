#!/usr/bin/env bash
set -euo pipefail
mkdir -p input reports
for file in differentialabundance_samplesheet.csv differentialabundance_contrasts.yaml gene_counts_matrix.tsv; do
  if [[ -f "templates/$file" && ! -f "input/$file" ]]; then
    cp "templates/$file" "input/$file"
    echo "Created input/$file from template."
  fi
done
echo "differentialabundance uses a matrix + metadata, not FASTQ discovery. Edit input/differentialabundance_samplesheet.csv and input/gene_counts_matrix.tsv for your project."
