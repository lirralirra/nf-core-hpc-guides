# differentialabundance HPC Template Project

This project package mirrors the guide workflow structure used by the RNA-seq and CUT&RUN guides, adapted for `nf-core/differentialabundance`.

Start locally with:

```bash
bash scripts/make_samplesheet.sh
bash scripts/input_validate.sh
bash scripts/configure.sh
bash scripts/upload_to_hpc.sh
```

On Phoenix, run smoke / one-sample checks before the full run:

```bash
sbatch scripts/smoke_run.sh
sbatch scripts/one_sample_run.sh
sbatch scripts/run.sh
```
