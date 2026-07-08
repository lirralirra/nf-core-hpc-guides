# rnasplice templates

Templates for the RNA-seq advanced `nf-core/rnasplice` chapter.

Use these files only after the main RNA-seq project design is clear:

- `rnasplice_params.yaml` - biological pipeline parameters for `-params-file`
- `rnasplice_samplesheet.csv` - FASTQ-source samplesheet example
- `rnasplice_contrasts.csv` - treatment/control contrast example

Keep infrastructure settings such as SLURM executor, queues, and resource caps in
Nextflow config files. Keep biological parameters in `rnasplice_params.yaml`.

Typical project setup:

```bash
mkdir -p configs input
cp templates/rnasplice/rnasplice_params.yaml configs/
cp templates/rnasplice/rnasplice_samplesheet.csv input/
cp templates/rnasplice/rnasplice_contrasts.csv input/
bash scripts/rnasplice/input_validate.sh input/rnasplice_samplesheet.csv input/rnasplice_contrasts.csv
sbatch scripts/rnasplice/run.sh
```
