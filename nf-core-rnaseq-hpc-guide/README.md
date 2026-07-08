# RNA-seq HPC Guide

A beginner-friendly 7-step guide and project template for running `nf-core/rnaseq` on the University of Adelaide Phoenix HPC, from local input preparation to results download.

## Files

- `index.html` - interactive seven-step workflow page
- `hands-on.html` - redirect kept for older links
- `documents.html` - detailed documentation, FAQ, and troubleshooting page
- `advanced.html` - advanced RNA-seq chapters for standalone pipelines such as `nf-core/rnasplice`
- `style.css` - page styling
- `scripts/` - editable local and Phoenix HPC step scripts
- `nextflow.config` - SLURM executor settings and job limits used on Phoenix (shipped inside the project template)
- `templates/` - reproducibility/config templates
- `demo/template_project_v1.1.0.zip` - empty reusable project template
- `demo/demo_project_v1.1.0.zip` - small demo project skeleton

## Visual Assets

The opening illustration is an AI-generated project image made for this guide. It should stay generic: do not replace it with third-party characters, logos, or copyrighted artwork unless you have permission to use them.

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

## Advanced RNA-seq Chapters

Advanced analyses live inside this RNA-seq guide rather than as separate hub
tiles:

- `nf-core/rnasplice` - alternative splicing analysis after or alongside the
  main RNA-seq workflow
- `nf-core/differentialabundance` - downstream differential abundance,
  DESeq2/limma/GSEA reporting, and a clear split from the custom Workbench

Templates and scripts for these chapters are kept in namespaced folders under
`templates/` and `scripts/`.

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

## Use As A Streamlit Agent

This repository also includes a lightweight Streamlit version of the RNA-seq Guide Agent.

Run locally:

```bash
pip install -r requirements.txt
streamlit run streamlit_app.py
```

Deploy on Streamlit Community Cloud:

1. Push this folder to a GitHub repository.
2. Open Streamlit Community Cloud.
3. Create a new app from the repository.
4. Set the main file path to `streamlit_app.py`.
5. Deploy.

The Streamlit agent is intentionally rule-based and does not require an API key.
