# Pipeline Guide Rebuild Design

Date: 2026-07-09

## Goal

Rebuild the six secondary nf-core HPC guides to the same product quality and
information architecture as the existing RNA-seq and CUT&Run guides without
copying their assay-specific content.

Target guides:

- `nf-core-atacseq-hpc-guide`
- `nf-core-methylseq-hpc-guide`
- `nf-core-smrnaseq-hpc-guide`
- `nf-core-scrnaseq-hpc-guide`
- `nf-core-rnasplice-hpc-guide`
- `nf-core-differentialabundance-hpc-guide`

`fetchngs` is out of scope and must be removed from the repository's current
roadmap, handoff material, navigation, and other active documentation.

## Design Direction

Use a shared product language with pipeline-native content:

- Match the RNA-seq and CUT&Run sites in completeness, page hierarchy,
  navigation behavior, seven-step teaching flow, downloadable-project
  experience, responsive behavior, and visual polish.
- Do not duplicate pages and replace names mechanically.
- Write every input contract, parameter recommendation, workflow explanation,
  QC checkpoint, output description, script, and template for the specific
  pipeline.
- Preserve the existing theme color assigned to each pipeline.
- Keep the sites static and directly deployable through GitHub Pages.

## Site Contract

Each target guide will contain:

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
  scripts/
  templates/
```

The pages have distinct responsibilities:

- `index.html`: guided seven-step workflow and primary entry point.
- `guide.html`: concise end-to-end operating guide.
- `hands-on.html`: commands and checkpoints for a realistic Phoenix project.
- `inside-nfcore.html`: explanation of pipeline stages, data flow, provenance,
  and important biological choices.
- `documents.html`: official references, input/output contracts, parameter
  notes, QC interpretation, and troubleshooting.
- `faq.html`: short answers to likely beginner and plant-analysis questions.

All site navigation ends with `← All guides`, linking to
`../combined-guide/index.html`. Hub entry links include
`#before-you-start`.

## Pipeline Version Gate

Version accuracy is a release gate, not a one-time assumption.

Immediately before rebuilding each guide:

1. Query the official nf-core pipeline page, release history, and versioned
   Usage / Parameters / Output documentation.
2. Select the latest stable release, never `dev`.
3. Record the verification date and official documentation URL.
4. Pin the same release consistently in pages, README files, shell scripts,
   params templates, and example commands.
5. Review release-specific input schema and renamed or removed parameters.

Official version snapshot observed on 2026-07-09:

| Pipeline | Latest stable snapshot |
|---|---:|
| nf-core/atacseq | 2.1.2 |
| nf-core/methylseq | 4.2.0 |
| nf-core/smrnaseq | 2.4.1 |
| nf-core/scrnaseq | 4.2.0 |
| nf-core/rnasplice | 1.0.4 |
| nf-core/differentialabundance | 2.0.0 |

This table must be rechecked during implementation because new releases may
appear after the design is approved. The authoritative sources are the
[nf-core pipeline version table](https://nf-co.re/pipeline_versions) and each
pipeline's versioned official documentation.

## HPC and Reproducibility Contract

Every guide must:

- Separate biological parameters (`-params-file`) from infrastructure
  configuration (`-c`).
- Pin the nf-core release with `-r`.
- Record input checksums or source metadata, pipeline version, Nextflow
  version, container runtime, reference build, annotation release, params,
  trace, report, timeline, and software versions.
- Explain Phoenix login-node versus compute-node work.
- Use the Phoenix-supported container profile consistently and document the
  exact runtime assumption instead of silently mixing `singularity` and
  `apptainer`.
- Keep preflight validation separate from the final run.
- Make reruns resume-safe and preserve evidence needed to diagnose failures.
- Describe assay-specific QC gates and their interpretation without presenting
  generic thresholds as universal biological truth.

## Scripts and Templates

Scripts and templates are functional artifacts, not decorative downloads.

Each guide will provide only the files required by its workflow, selected from:

- project configuration helper;
- samplesheet generator or example;
- structural input validator;
- smoke or preflight run;
- one-sample validation run where biologically meaningful;
- full SLURM run script;
- monitor helper;
- result download helper;
- pipeline-specific params file;
- Phoenix Nextflow config;
- reference metadata and reproducibility record.

No large demo FASTQs, generated results, caches, container images, work
directories, or irrelevant assets will be included.

## Homepage Adjustment

The smRNA-seq tile is visually overloaded at its default size.

It will be adjusted so that:

- the resting state shows only the main `smRNA-seq` title;
- the subtitle, description, chips, and Enter action appear only on hover or
  keyboard focus;
- its hover expansion remains modest and does not destabilize the Mondrian
  layout;
- text wraps naturally without `white-space: nowrap`;
- mobile keeps all information visible without clipping.

The independent rnasplice tile remains on the hub.

## Repository Cleanup

Cleanup is conservative and evidence-based:

- remove macOS AppleDouble files such as `._*`;
- remove fetchngs references from active project documentation;
- remove broken links, obsolete version text, duplicate generated archives,
  stale previews, and copied assay-irrelevant assets;
- do not remove a script or template until its replacement is present and its
  references are updated;
- do not touch the two established RNA-seq and CUT&Run guides except for shared
  navigation or factual consistency fixes required by this rebuild.

## Implementation Order

1. Establish and validate the reusable page/navigation convention.
2. Rebuild ATAC-seq as the first reference implementation.
3. Rebuild methylseq and smRNA-seq.
4. Rebuild scRNA-seq.
5. Rebuild rnasplice.
6. Rebuild differentialabundance against 2.0.0, including its boundary with
   the lab's custom downstream Workbench.
7. Apply hub and repository cleanup.
8. Run the complete verification suite.

## Verification

Completion requires:

- all internal links and downloadable paths resolve;
- every site has the six required pages and consistent navigation;
- HTML parses without structural errors;
- shell scripts pass `bash -n`;
- CSV/YAML examples match the selected release's official input contracts;
- every pipeline version is consistent across its entire guide;
- no active fetchngs references remain;
- no `._*`, results, work, cache, or large demo-data artifacts remain;
- desktop and mobile layouts are visually checked, including all hover/focus
  states;
- reduced-motion and keyboard-focus behavior remain usable.

