# CUT&Run HPC Guide

A beginner-friendly 7-step guide and project template for running `nf-core/cutandrun` on the University of Adelaide Phoenix HPC, from local input preparation to results download.

## Files

- `index.html` - interactive seven-step workflow page
- `hands-on.html` - redirect kept for older links
- `documents.html` - detailed documentation, FAQ, and troubleshooting page
- `style.css` - page styling
- `scripts/` - editable local and Phoenix HPC step scripts
- `nextflow.config` - SLURM executor settings and job limits used on Phoenix (shipped inside the project template)
- `templates/` - reproducibility/config templates
- `demo/template_project_v1.0.0.zip` - empty reusable project template
- `demo/demo_project_v1.0.0.zip` - small demo project skeleton

## Visual Assets

The opening illustration is a generic AI-generated project image. It should stay generic: do not replace it with third-party characters, logos, or copyrighted artwork unless you have permission to use them.

## Workflow Principle

Keep the user journey simple with seven steps:

1. Initial Project - local
2. Prepare & Validate Inputs - local
3. Pipeline Configure - local
4. Upload to HPC - local
5. Preflight Validation - HPC
6. Run & Monitor - HPC
7. Download Results - local

The initialized project folder is uploaded to HPC with all scripts included from the start.

The project keeps validation and final analysis separate: `checks/` is for preflight, smoke-test, and one-sample validation outputs; `results/` is reserved for the final full nf-core/cutandrun run; `work/` contains Nextflow intermediates used for resume.

## Final Script List

- `make_samplesheet.sh` - local
- `input_validate.sh` - local
- `configure.sh` - local
- `upload_to_hpc.sh` - local
- `smoke_run.sh` - HPC (preflight checks + `-preview` dry run, then a tiny test run that warms the container cache and can auto-fix known issues)
- `one_sample_run.sh` - HPC
- `run.sh` - HPC
- `monitor_run.sh` - HPC
- `download_results.sh` - local
- `make_report.R` - local (optional project report from MultiQC + project info)

## Pipeline Notes

- Targets `nf-core/cutandrun` v3.2.2 (pinned with `-r 3.2.2`).
- Aligner is always Bowtie2; the main choices are peak caller (SEACR / MACS2), normalisation mode (Spikein / CPM / RPKM / BPM / None), IgG control on/off, and duplicate handling.
- The template makes key nf-core/cutandrun 3.2.2 settings explicit, including `dedup_target_reads`, `igg_scale_factor`, `seacr_norm`, `seacr_stringent`, `macs2_qvalue`, `macs2_narrow_peak`, `skip_heatmaps`, and `dt_calc_all_matrix`.
- Spike-in alignment runs every time; ship a local spike-in FASTA (E. coli K12 MG1655 by default) so it works offline on Phoenix compute nodes.
- cutandrun expects a GTF annotation; convert a GFF3 once with `gffread genes.gff3 -T -o genes.gtf`.

## Use With GitHub Pages

Publish this folder as a GitHub Pages site, or copy these files to the root of a Pages branch.

All download links are relative, so no build step is required.

### Simple publish workflow

1. Create a GitHub repository.
2. Upload the contents of this folder so `index.html` is at the repository root.
3. In GitHub, open `Settings` -> `Pages`.
4. Set source to `Deploy from a branch`.
5. Choose the branch, usually `main`, and folder `/root`.
6. Save. GitHub will provide the Pages URL after the site is built.
