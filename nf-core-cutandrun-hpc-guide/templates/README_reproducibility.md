# Reproducibility Notes

Project: `<project_name>`

Run date: `<YYYY-MM-DD>`

Pipeline: `nf-core/cutandrun`

Pipeline version: `<version>`

Nextflow version: `<version>`

Container engine: `Apptainer/Singularity`

HPC system: `<cluster_name>`

## Inputs

- Samplesheet: `input/samplesheet.csv`
- FASTQ directory: `input/fastq/`
- Genome FASTA: `input/reference/genome.fa`
- Annotation (GTF): `input/annotation/genes.gtf`
- Spike-in FASTA: `input/spikein/ecoli_K12_MG1655.fa`

## Run settings

- Peak caller: `<seacr|macs2|seacr,macs2>`
- Normalisation mode: `<Spikein|CPM|RPKM|BPM|None>`
- IgG control: `<on|off>`

## Main Command

```bash
sbatch scripts/run.sh
```

## Resume Command

```bash
sbatch scripts/run.sh -resume
```

## Outputs To Archive

- `results/`
- `logs/`
- `configs/`
- `input/samplesheet.csv`
- `docs/`
