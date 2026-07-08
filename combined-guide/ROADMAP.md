# Guides hub roadmap

Hub landing: `combined-guide/index.html`. The hub uses Mondrian-style tiles for
guide entry points. Tiles represent guide sites, not every underlying nf-core
pipeline.

## Information architecture

### Hub guide sites

| Build order | Guide site | nf-core pipeline | Category | Hub tile | Status | Notes |
|---:|---|---|---|---|---|---|
| - | `nf-core-rnaseq-hpc-guide/` | `nf-core/rnaseq` | Expression assay | RNA-seq | Live | Main expression guide; differentialabundance remains available as a downstream entry. |
| - | `nf-core-cutandrun-hpc-guide/` | `nf-core/cutandrun` | Chromatin binding assay | CUT&Run | Live | Protein-DNA binding, peaks, and coverage tracks. |
| 1 | `nf-core-rnasplice-hpc-guide/` | `nf-core/rnasplice` | RNA-seq downstream/splicing | rnasplice | Live | Independent purple-blue hub tile and complete six-page guide. |
| 2 | `nf-core-differentialabundance-hpc-guide/` | `nf-core/differentialabundance` | RNA-seq downstream/statistics | RNA-seq group | Live | Standalone guide site for reproducible differential abundance/DE/GSEA analysis, with Workbench boundaries documented. |
| 3 | `nf-core-atacseq-hpc-guide/` | `nf-core/atacseq` | Chromatin accessibility assay | ATAC-seq | Live | Seven-step workflow, control-aware samplesheet template, ATAC QC notes, and plant reference cautions. |
| 4 | `nf-core-methylseq-hpc-guide/` | `nf-core/methylseq` | DNA methylation assay | methylseq | Live | Seven-step workflow with WGBS/RRBS/EM-seq/PBAT/TAPS boundaries and plant CG/CHG/CHH cautions. |
| 5 | `nf-core-smrnaseq-hpc-guide/` | `nf-core/smrnaseq` | Small RNA assay | smRNA-seq | Live | Seven-step workflow with protocol-profile guardrails and plant small-RNA downstream boundaries. |
| 6 | `nf-core-scrnaseq-hpc-guide/` | `nf-core/scrnaseq` | Single-cell expression assay | scRNA-seq | Live | Seven-step workflow with protocol/aligner choices, Cell Ranger caution, and plant single-cell QC notes. |

### RNA-seq grouped pipelines

`rnasplice` and `differentialabundance` are standalone nf-core pipelines with
their own guide sites. rnasplice has an independent hub tile.
differentialabundance remains a secondary entry within RNA-seq because it is a
standard downstream statistical workflow rather than a separate assay.

| Build order | Pipeline | Location | Status | Notes |
|---:|---|---|---|---|
| 1 | `nf-core/rnasplice` | `nf-core-rnasplice-hpc-guide/` | Complete | Alternative splicing workflow with an independent hub tile. A short overview remains in RNA-seq Advanced. |
| 2 | `nf-core/differentialabundance` | `nf-core-differentialabundance-hpc-guide/` | Complete, v2.0.0 | Standardized downstream DE/GSEA path with a clear split from the RNA-seq Downstream Workbench. |

## Build sequence

All six secondary guide sites are built. Future work is factual review against
new pipeline releases and refinement with real lab datasets.

## Guide structure convention

Each standalone guide site should stay small, consistent, and easy to maintain:

```text
nf-core-<pipeline>-hpc-guide/
  index.html
  guide.html
  hands-on.html
  inside-nfcore.html
  documents.html
  faq.html
  README.md
  style.css
  assets/
  scripts/
  templates/
```

Rules:

- Reuse the existing guide design language and override only the pipeline theme
  color.
- Keep heavy demo data out of the repository.
- Add `← All guides` in the guide navigation, linking back to
  `../combined-guide/index.html` so local `file://` previews return to the
  designed hub rather than a directory URL.
- Use `#before-you-start` for main hub links into guide sites so the intro can be
  skipped.
- Pre-create only user-filled folders such as `configs/`, `input/fastq/`,
  references/annotations, and `logs/`. Let Nextflow create `results/`, `work/`,
  and pipeline-specific output subfolders during the run.
- Use one recognizable HPC project root per pipeline, not a shared umbrella
  folder:
  `easy_rna_seq_projects`, `easy_cutandrun_projects`, `easy_atacseq_projects`,
  `easy_rnasplice_projects`, `easy_differentialabundance_projects`,
  `easy_methylseq_projects`, `easy_smrnaseq_projects`, and `easy_scrnaseq_projects`.
- Once a standalone guide is built, flip its hub tile from placeholder to live
  status.

## RNA-seq advanced overview

Keep a light overview page in the main RNA-seq guide, with links to the
independent rnasplice and differentialabundance guide sites:

```text
nf-core-rnaseq-hpc-guide/
  advanced.html
```

## Open decisions

- `nf-core/differentialabundance` is the reproducible standard pipeline;
  the Workbench remains the bespoke interactive exploration/reporting layer.
- `nf-core/atacseq`, `nf-core/methylseq`, `nf-core/smrnaseq`, and
  `nf-core/scrnaseq`: standalone guide sites now use the same seven-step
  six-page Workflow / Guide / Hands-on / Inside nf-core / Documents / FAQ
  structure aligned with the RNA-seq and CUT&Run guides.
  Run scripts default to the nf-core `singularity` profile. The RNA-seq
  Advanced rnasplice and differentialabundance scripts were aligned to the same
  profile convention. Deepen project-specific advice when the lab has active
  data.

## Not recommended

- `nf-core/nanoseq`: superseded in practice by Oxford Nanopore EPI2ME `wf-*`
  workflows and Dorado.
- `nf-core/chipseq`: overlaps with the existing CUT&Run guide for this hub.
- Human or clinical-focused workflows such as eager, raredisease, rnafusion,
  viralrecon, hlatyping, and oncoanalyser.
