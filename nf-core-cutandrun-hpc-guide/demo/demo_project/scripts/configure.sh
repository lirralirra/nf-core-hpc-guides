#!/usr/bin/env bash
set -euo pipefail

CONFIG="${CONFIG:-configs/configure.yaml}"

# Read a value from an existing configure.yaml (used as a fallback so details
# entered once are remembered without re-typing them on the command line).
get_config() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F': *' -v key="$1" '$1 == key { v=$2; gsub(/^[\042\047]+|[\042\047]+$/, "", v); print v; exit }' "$CONFIG"
}

# CUT&Tag / CUT&RUN run choices (nf-core/cutandrun always aligns with Bowtie2).
# Precedence: environment variable > value saved in configure.yaml > guide default.
PEAKCALLER="${PEAKCALLER:-$(get_config peakcaller)}"
PEAKCALLER="${PEAKCALLER:-seacr}"
NORMALISATION_MODE="${NORMALISATION_MODE:-$(get_config normalisation_mode)}"
NORMALISATION_MODE="${NORMALISATION_MODE:-Spikein}"
USE_CONTROL="${USE_CONTROL:-$(get_config use_control)}"
USE_CONTROL="${USE_CONTROL:-true}"
SPIKEIN_GENOME="${SPIKEIN_GENOME:-K12-MG1655}"
DEDUP_TARGET_READS="${DEDUP_TARGET_READS:-$(get_config dedup_target_reads)}"
DEDUP_TARGET_READS="${DEDUP_TARGET_READS:-true}"
IGG_SCALE_FACTOR="${IGG_SCALE_FACTOR:-$(get_config igg_scale_factor)}"
IGG_SCALE_FACTOR="${IGG_SCALE_FACTOR:-0.5}"
SEACR_NORM="${SEACR_NORM:-$(get_config seacr_norm)}"
SEACR_NORM="${SEACR_NORM:-non}"
SEACR_STRINGENT="${SEACR_STRINGENT:-$(get_config seacr_stringent)}"
SEACR_STRINGENT="${SEACR_STRINGENT:-stringent}"
MACS2_NARROW_PEAK="${MACS2_NARROW_PEAK:-$(get_config macs2_narrow_peak)}"
MACS2_NARROW_PEAK="${MACS2_NARROW_PEAK:-true}"
MACS2_QVALUE="${MACS2_QVALUE:-$(get_config macs2_qvalue)}"
MACS2_QVALUE="${MACS2_QVALUE:-0.01}"
MACS_GSIZE="${MACS_GSIZE:-$(get_config macs_gsize)}"
MACS_GSIZE="${MACS_GSIZE:-}"
SKIP_HEATMAPS="${SKIP_HEATMAPS:-$(get_config skip_heatmaps)}"
SKIP_HEATMAPS="${SKIP_HEATMAPS:-false}"
DT_CALC_ALL_MATRIX="${DT_CALC_ALL_MATRIX:-$(get_config dt_calc_all_matrix)}"
DT_CALC_ALL_MATRIX="${DT_CALC_ALL_MATRIX:-false}"

# Shared constants (keep in sync with the guide UI and templates).
PIPELINE_VERSION="${PIPELINE_VERSION:-3.2.2}"
GUIDE_VERSION="${GUIDE_VERSION:-v1.0.0}"
TEMPLATE_VERSION="${TEMPLATE_VERSION:-v1.0.0}"
CREATED_DATE="${CREATED_DATE:-$(date +%Y-%m-%d)}"

# Project metadata (identification only; does not affect nf-core/cutandrun execution).
# Precedence: environment variable > value saved in configure.yaml > empty.
PROJECT_NAME="${PROJECT_NAME:-$(get_config project_name)}"
PROJECT_DESCRIPTION="${PROJECT_DESCRIPTION:-$(get_config project_description)}"
PROJECT_OWNER="${PROJECT_OWNER:-$(get_config project_owner)}"

SPECIES="${SPECIES:-unknown}"
GENOME_SIZE_GB="${GENOME_SIZE_GB:-}"
SAMPLE_COUNT="${SAMPLE_COUNT:-}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --peakcaller)
      case "${2:-}" in
        seacr | macs2 | seacr,macs2 | macs2,seacr) PEAKCALLER="$2" ;;
        *)
          echo "Unknown --peakcaller '${2:-}'. Choose: seacr, macs2, or seacr,macs2." >&2
          exit 2
          ;;
      esac
      shift 2
      ;;
    --normalisation)
      case "${2:-}" in
        Spikein | CPM | RPKM | BPM | None) NORMALISATION_MODE="$2" ;;
        *)
          echo "Unknown --normalisation '${2:-}'. Choose: Spikein, CPM, RPKM, BPM, None." >&2
          exit 2
          ;;
      esac
      shift 2
      ;;
    --no-control)
      USE_CONTROL="false"
      shift
      ;;
    --use-control)
      USE_CONTROL="true"
      shift
      ;;
    --dedup-target-reads)
      DEDUP_TARGET_READS="true"
      shift
      ;;
    --keep-target-duplicates)
      DEDUP_TARGET_READS="false"
      shift
      ;;
    --macs-gsize)
      MACS_GSIZE="${2:-}"
      shift 2
      ;;
    --skip-heatmaps)
      SKIP_HEATMAPS="true"
      shift
      ;;
    --with-heatmaps)
      SKIP_HEATMAPS="false"
      shift
      ;;
    *)
      echo "Usage: bash scripts/configure.sh [--peakcaller seacr|macs2|seacr,macs2] [--normalisation Spikein|CPM|RPKM|BPM|None] [--no-control|--use-control] [--dedup-target-reads|--keep-target-duplicates] [--macs-gsize N] [--skip-heatmaps|--with-heatmaps]" >&2
      exit 2
      ;;
  esac
done

LOCAL_PROJECT_DIR="${LOCAL_PROJECT_DIR:-$(pwd)}"
# Precedence: environment variable > value saved in configure.yaml > placeholder.
HPC_USER="${HPC_USER:-$(get_config hpc_user)}"
HPC_USER="${HPC_USER:-your_username}"
HPC_HOST="${HPC_HOST:-$(get_config hpc_host)}"
HPC_HOST="${HPC_HOST:-p2-log-2.hpc.adelaide.edu.au}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-$(get_config hpc_project_dir)}"
HPC_PROJECT_DIR="${HPC_PROJECT_DIR:-/hpcfs/users/${HPC_USER}/easy_cutandrun_projects/$(basename "$LOCAL_PROJECT_DIR")}"
FASTQ_DIR="${FASTQ_DIR:-input/fastq}"
SAMPLESHEET="${SAMPLESHEET:-input/samplesheet.csv}"
REFERENCE="${REFERENCE:-input/reference/genome.fa}"
ANNOTATION="${ANNOTATION:-input/annotation/genes.gtf}"
SPIKEIN_FASTA="${SPIKEIN_FASTA:-$(get_config spikein_fasta)}"
SPIKEIN_FASTA="${SPIKEIN_FASTA:-input/spikein/ecoli_K12_MG1655.fa}"
BLACKLIST="${BLACKLIST:-$(get_config blacklist)}"
PROFILE="${PROFILE:-apptainer}"
WORKDIR="${WORKDIR:-work}"
OUTDIR="${OUTDIR:-results}"
CACHE_DIR="${CACHE_DIR:-/scratchdata1/${HPC_USER}/apptainer_cache}"

metadata_value() {
  local key="$1"
  local file="${PROJECT_METADATA:-configs/project_metadata.tsv}"
  [[ -f "$file" ]] || return 0
  awk -F'\t' -v key="$key" '$1 == key {print $2; exit}' "$file"
}

infer_species() {
  local value
  value="$(metadata_value species)"
  if [[ -n "$value" ]]; then
    echo "$value"
    return
  fi
  basename "$(pwd)" | sed 's/[_-]/ /g'
}

infer_sample_count() {
  local value
  value="$(metadata_value sample_count)"
  if [[ -n "$value" ]]; then
    echo "$value"
    return
  fi
  if [[ -f "$SAMPLESHEET" ]]; then
    awk 'END {print (NR > 0 ? NR - 1 : 0)}' "$SAMPLESHEET"
    return
  fi
  if [[ -d "$FASTQ_DIR" ]]; then
    find "$FASTQ_DIR" -type f \( -name '*.fastq.gz' -o -name '*.fq.gz' -o -name '*.fastq' -o -name '*.fq' \) 2> /dev/null | sed -E 's/(_R?[12]|_1|_2)\.(fastq|fq)(\.gz)?$//' | sort -u | wc -l | tr -d ' '
  else
    echo 0
  fi
}

infer_genome_size_gb() {
  local value
  value="$(metadata_value genome_size_gb)"
  if [[ -n "$value" ]]; then
    echo "$value"
    return
  fi
  if [[ -f "$REFERENCE" ]]; then
    case "$REFERENCE" in
      *.gz) zcat "$REFERENCE" 2> /dev/null || gzip -dc "$REFERENCE" ;;
      *) cat "$REFERENCE" ;;
    esac | awk 'BEGIN {n=0} /^>/ {next} {gsub(/[[:space:]]/, ""); n += length($0)} END {printf "%.2f", n/1000000000}'
    return
  fi
  echo 0
}

if [[ "$SPECIES" == "unknown" ]]; then
  SPECIES="$(infer_species)"
fi
if [[ -z "$GENOME_SIZE_GB" ]]; then
  GENOME_SIZE_GB="$(infer_genome_size_gb)"
fi
if [[ -z "$SAMPLE_COUNT" ]]; then
  SAMPLE_COUNT="$(infer_sample_count)"
fi

# The memory driver in nf-core/cutandrun is the Bowtie2 genome index build and
# the Bowtie2 alignment. Bowtie2 is lighter than STAR, but large plant genomes
# (e.g. barley ~4.5 GB) still need a generous starting estimate.
estimate_memory() {
  local genome_size="${1:-0}"
  awk -v genome="$genome_size" 'BEGIN {
    if (genome <= 2) {
      mem = 32
    } else if (genome <= 8) {
      mem = 64
    } else if (genome <= 16) {
      mem = 96
    } else {
      mem = 128
    }
    printf "%dG", mem
  }'
}

estimate_cpu() {
  local samples="${1:-0}"
  if [[ "$samples" =~ ^[0-9]+$ && "$samples" -ge 48 ]]; then
    echo 24
  else
    echo 16
  fi
}

estimate_walltime() {
  local samples="${1:-0}"
  if [[ "$samples" =~ ^[0-9]+$ && "$samples" -ge 48 ]]; then
    echo "48.h"
  else
    echo "24.h"
  fi
}

MEMORY="${MEMORY:-$(estimate_memory "${GENOME_SIZE_GB:-0}")}"
CPU="${CPU:-$(estimate_cpu "${SAMPLE_COUNT:-0}")}"
WALLTIME="${WALLTIME:-$(estimate_walltime "${SAMPLE_COUNT:-0}")}"

mkdir -p configs logs

yaml_quote() {
  local value="${1:-}"
  value="${value//\\/\\\\}"
  value="${value//\"/\\\"}"
  printf '"%s"' "$value"
}

cat > "$CONFIG" << YAML
---
project_name: $(yaml_quote "$PROJECT_NAME")
project_description: $(yaml_quote "$PROJECT_DESCRIPTION")
project_owner: $(yaml_quote "$PROJECT_OWNER")
guide_version: $(yaml_quote "$GUIDE_VERSION")
template_version: $(yaml_quote "$TEMPLATE_VERSION")
created_date: $(yaml_quote "$CREATED_DATE")
local_project_dir: $(yaml_quote "$LOCAL_PROJECT_DIR")
hpc_user: $(yaml_quote "$HPC_USER")
hpc_host: $(yaml_quote "$HPC_HOST")
hpc_project_dir: $(yaml_quote "$HPC_PROJECT_DIR")
fastq_dir: $(yaml_quote "$FASTQ_DIR")
samplesheet: $(yaml_quote "$SAMPLESHEET")
reference: $(yaml_quote "$REFERENCE")
annotation: $(yaml_quote "$ANNOTATION")
spikein_fasta: $(yaml_quote "$SPIKEIN_FASTA")
spikein_genome: $(yaml_quote "$SPIKEIN_GENOME")
blacklist: $(yaml_quote "$BLACKLIST")
pipeline_version: $(yaml_quote "$PIPELINE_VERSION")
species: $(yaml_quote "$SPECIES")
genome_size_gb: ${GENOME_SIZE_GB:-unknown}
sample_count: ${SAMPLE_COUNT:-unknown}
peakcaller: $(yaml_quote "$PEAKCALLER")
normalisation_mode: $(yaml_quote "$NORMALISATION_MODE")
use_control: ${USE_CONTROL}
dedup_target_reads: ${DEDUP_TARGET_READS}
igg_scale_factor: $(yaml_quote "$IGG_SCALE_FACTOR")
seacr_norm: $(yaml_quote "$SEACR_NORM")
seacr_stringent: $(yaml_quote "$SEACR_STRINGENT")
macs2_narrow_peak: ${MACS2_NARROW_PEAK}
macs2_qvalue: $(yaml_quote "$MACS2_QVALUE")
macs_gsize: $(yaml_quote "$MACS_GSIZE")
skip_heatmaps: ${SKIP_HEATMAPS}
dt_calc_all_matrix: ${DT_CALC_ALL_MATRIX}
profile: $(yaml_quote "$PROFILE")
memory: $(yaml_quote "$MEMORY")
cpu: ${CPU}
walltime: $(yaml_quote "$WALLTIME")
workdir: $(yaml_quote "$WORKDIR")
outdir: $(yaml_quote "$OUTDIR")
cache_dir: $(yaml_quote "$CACHE_DIR")
YAML

echo "Wrote $CONFIG"

# Human-readable project summary at the project root.
nv() { if [[ -n "${1:-}" ]]; then printf '%s' "$1"; else printf '(not set)'; fi; }
if [[ "$USE_CONTROL" == "true" ]]; then CTRL_LABEL="enabled (IgG control)"; else CTRL_LABEL="disabled"; fi

cat > PROJECT_INFO.md << INFO
# Project Information

## Project

Project Name:
$(nv "$PROJECT_NAME")

Project Description:
$(nv "$PROJECT_DESCRIPTION")

Project Owner:
$(nv "$PROJECT_OWNER")

Created Date:
$CREATED_DATE

## Version Information

Guide Version:
$GUIDE_VERSION

Template Version:
$TEMPLATE_VERSION

Pipeline Version:
nf-core/cutandrun $PIPELINE_VERSION

## Workflow

Aligner:
Bowtie2 (fixed in nf-core/cutandrun)

Peak caller:
$PEAKCALLER

Normalisation mode:
$NORMALISATION_MODE

IgG control:
$CTRL_LABEL

Target duplicate reads:
$DEDUP_TARGET_READS

SEACR settings:
norm=$SEACR_NORM stringency=$SEACR_STRINGENT igg_scale_factor=$IGG_SCALE_FACTOR

MACS2 settings:
narrow_peak=$MACS2_NARROW_PEAK qvalue=$MACS2_QVALUE macs_gsize=$(nv "$MACS_GSIZE")

deepTools heatmaps:
skip_heatmaps=$SKIP_HEATMAPS dt_calc_all_matrix=$DT_CALC_ALL_MATRIX

Profile:
$PROFILE

## Inputs

Samples:
${SAMPLE_COUNT:-unknown}

Reference:
$REFERENCE

Annotation (GTF):
$ANNOTATION

Spike-in FASTA:
$SPIKEIN_FASTA

## Workflow Summary

This project was configured using the CUT&Run HPC Guide.

The workflow is designed to reduce CUT&Tag / CUT&RUN setup anxiety by using a
staged validation process:

Smoke Test
->
One Sample Validation
->
Full Run

nf-core/cutandrun steps:
- QC and adapter trimming (FastQC + Trim Galore).
- Bowtie2 alignment to the target genome and to the spike-in genome.
- Duplicate marking, q-score filtering, and (optional) mitochondrial read removal.
- Spike-in / CPM / RPKM / BPM normalisation and bigWig coverage track generation.
- Peak calling with $PEAKCALLER (IgG control: $CTRL_LABEL) and consensus peaks.
- Reporting: deepTools QC/heatmaps when generated, peak QC, IGV session, and MultiQC.
INFO

echo "Wrote PROJECT_INFO.md"
echo "Peak caller: $PEAKCALLER  Normalisation: $NORMALISATION_MODE  Use control: $USE_CONTROL"
echo "Estimated resources: memory=$MEMORY cpu=$CPU walltime=$WALLTIME"
echo "HPC target: ${HPC_USER}@${HPC_HOST}:${HPC_PROJECT_DIR}"
