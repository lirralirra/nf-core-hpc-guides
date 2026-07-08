# Guides hub roadmap

Hub landing: `combined-guide/index.html`. The hub uses Mondrian-style tiles for
guide entry points. Tiles represent guide sites, not every underlying nf-core
pipeline.

## Information architecture

### Hub guide sites

| Build order | Guide site | nf-core pipeline | Category | Hub tile | Status | Notes |
|---:|---|---|---|---|---|---|
| - | `nf-core-rnaseq-hpc-guide/` | `nf-core/rnaseq` | Expression assay | RNA-seq | Live | Main expression guide. The hub also groups rnasplice and differentialabundance buttons inside this tile. |
| - | `nf-core-cutandrun-hpc-guide/` | `nf-core/cutandrun` | Chromatin binding assay | CUT&Run | Live | Protein-DNA binding, peaks, and coverage tracks. |
| 1 | `nf-core-rnasplice-hpc-guide/` | `nf-core/rnasplice` | RNA-seq downstream/splicing | RNA-seq group | Live | Standalone guide site for alternative splicing analysis. It is grouped inside the RNA-seq tile rather than given a separate top-level tile. |
| 2 | `nf-core-differentialabundance-hpc-guide/` | `nf-core/differentialabundance` | RNA-seq downstream/statistics | RNA-seq group | Live | Standalone guide site for reproducible differential abundance/DE/GSEA analysis, with Workbench boundaries documented. |
| 3 | `nf-core-atacseq-hpc-guide/` | `nf-core/atacseq` | Chromatin accessibility assay | ATAC-seq | Live | Seven-step workflow, control-aware samplesheet template, ATAC QC notes, and plant reference cautions. |
| 4 | `nf-core-methylseq-hpc-guide/` | `nf-core/methylseq` | DNA methylation assay | methylseq | Live | Seven-step workflow with WGBS/RRBS/EM-seq/PBAT/TAPS boundaries and plant CG/CHG/CHH cautions. |
| 5 | `nf-core-smrnaseq-hpc-guide/` | `nf-core/smrnaseq` | Small RNA assay | smRNA-seq | Live | Seven-step workflow with protocol-profile guardrails and plant small-RNA downstream boundaries. |
| 6 | `nf-core-scrnaseq-hpc-guide/` | `nf-core/scrnaseq` | Single-cell expression assay | scRNA-seq | Live | Seven-step workflow with protocol/aligner choices, Cell Ranger caution, and plant single-cell QC notes. |

### RNA-seq grouped pipelines

`rnasplice` and `differentialabundance` are standalone nf-core pipelines and now
have their own guide sites. On the Mondrian hub, they are intentionally grouped
inside the larger RNA-seq tile because they extend RNA-seq analysis rather than
starting a separate wet-lab assay category. The buttons inside that tile should
stay slightly smaller than the main RNA-seq entry, but still behave like full
guide links.

| Build order | Pipeline | Location | Status | Notes |
|---:|---|---|---|---|
| 1 | `nf-core/rnasplice` | `nf-core-rnasplice-hpc-guide/` | Standalone guide drafted | Alternative splicing workflow after or alongside the main RNA-seq run. A short overview remains in the RNA-seq Advanced page. |
| 2 | `nf-core/differentialabundance` | `nf-core-differentialabundance-hpc-guide/` | Standalone guide drafted | Standardized downstream DE/GSEA path with scripts/templates and a clear split from the existing RNA-seq Downstream Workbench. |

## Build sequence

1. Build `nf-core-rnasplice-hpc-guide/` and group its hub button inside RNA-seq.
2. Build `nf-core-differentialabundance-hpc-guide/` and group its hub button inside RNA-seq.
3. Build `nf-core-atacseq-hpc-guide/`.
4. Build `nf-core-methylseq-hpc-guide/`.
5. Build `nf-core-smrnaseq-hpc-guide/`.
6. Build `nf-core-scrnaseq-hpc-guide/`.

## Guide structure convention

Each standalone guide site should stay small, consistent, and easy to maintain:

```text
nf-core-<pipeline>-hpc-guide/
  index.html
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

Keep a light overview page in the main RNA-seq guide, with links out to the
standalone rnasplice and differentialabundance guide sites:

```text
nf-core-rnaseq-hpc-guide/
  advanced.html
```

## Open decisions

- `nf-core/differentialabundance` versus the existing RNA-seq Downstream
  Workbench: define the split before implementation. Suggested split:
  `nf-core/differentialabundance` is the reproducible standard pipeline;
  the workbench remains the bespoke interactive exploration/reporting layer.
- `nf-core/atacseq`, `nf-core/methylseq`, `nf-core/smrnaseq`, and
  `nf-core/scrnaseq`: standalone guide sites now use the same seven-step
  Workflow / Documents / FAQ structure as the RNA-seq and CUT&Run guides.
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
