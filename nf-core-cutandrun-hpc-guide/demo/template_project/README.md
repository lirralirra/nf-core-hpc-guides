# CUT&Run HPC Template Project

Add your FASTQ files to `input/fastq/`, the genome FASTA to `input/reference/`, the GTF annotation to `input/annotation/`, and the spike-in FASTA to `input/spikein/`, then run the scripts in order.

Start locally with:

```bash
bash scripts/make_samplesheet.sh
bash scripts/input_validate.sh
bash scripts/configure.sh
bash scripts/upload_to_hpc.sh
```
