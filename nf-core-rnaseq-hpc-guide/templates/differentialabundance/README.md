# differentialabundance templates

Templates for the RNA-seq advanced `nf-core/differentialabundance` chapter.

Use this chapter after you have selected a clean gene-level matrix and matching
sample metadata.

- `differentialabundance_params.yaml` - biological pipeline parameters
- `differentialabundance_samplesheet.csv` - sample metadata example
- `differentialabundance_contrasts.yaml` - contrast example
- `gene_counts_matrix.tsv` - tiny matrix example showing required shape

Typical project setup:

```bash
mkdir -p configs input
cp templates/differentialabundance/differentialabundance_params.yaml configs/
cp templates/differentialabundance/differentialabundance_samplesheet.csv input/
cp templates/differentialabundance/differentialabundance_contrasts.yaml input/
cp templates/differentialabundance/gene_counts_matrix.tsv input/
bash scripts/differentialabundance/input_validate.sh \
  input/differentialabundance_samplesheet.csv \
  input/differentialabundance_contrasts.yaml \
  input/gene_counts_matrix.tsv
sbatch scripts/differentialabundance/run.sh
```
