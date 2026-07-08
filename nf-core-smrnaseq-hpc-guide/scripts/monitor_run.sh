#!/usr/bin/env bash
set -euo pipefail

echo "## Job status"
squeue -u "$USER" 2> /dev/null || true

echo
echo "## Disk usage"
du -sh results work logs reports checks 2> /dev/null || true

echo
echo "## Recent Nextflow log"
tail -80 .nextflow.log 2> /dev/null || echo "No .nextflow.log found"

echo
echo "## Nextflow run history"
nextflow log 2> /dev/null | tail -8 || true

echo
echo "## Recent errors"
grep -iE "failed|error|killed|oom|time limit|disk quota" .nextflow.log logs/*.log 2> /dev/null | tail -50 || true

echo
echo "Tip: after a safe fix, resume with: sbatch scripts/run.sh -resume"
