# Oat lightweight test inputs

Tiny synthetic paired-end RNA-seq-style inputs for testing Ginger Island project setup.

In the app, choose this folder as the inputs folder:

`/Volumes/DevSSD/projects/rna-seq_guide_agent/PhoenixOmicsLauncher/demo/oat_lightweight_test`

The scanner should detect:

- 4 paired-end FASTQ samples under `fastq/`
- reference FASTA: `reference/oat_toy.fa`
- annotation GTF: `annotation/oat_toy.gtf`
- CUT&RUN spike-in FASTA, if needed: `reference/ecoli_spikein_toy.fa`

These reads are deliberately tiny and are only for UI/workflow testing, not biological analysis.
