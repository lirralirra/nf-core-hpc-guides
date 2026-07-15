# Runtime Troubleshooting

This is the operational record for Ginger Island on Phoenix. It separates
normal progress from failures that need a person. Technical command output
belongs in expandable details and the preparation, pilot and full-run logs, not
in the main workflow screens.

## Normal States

| What the user sees | Meaning | User action |
| --- | --- | --- |
| `Checking environment` | Phoenix runtime commands are being checked. | Wait. |
| `Environment ready` | Required Nextflow modules, Apptainer and nf-core tools are available. | None. |
| `Preparing pipeline` | The pinned nf-core bundle and all required images are being prepared on the Phoenix login node. | Wait; open preparation log if it stops. |
| `Pipeline ready` | The fixed offline bundle and every required image have passed validation. | Create or run a project. |
| `Pilot run` | One representative sample is testing project-specific inputs, resources and containers. | Optional, but recommended for a new project. |
| `Full run` | All confirmed samples are running through Nextflow and SLURM. | Monitor; do not edit run files while it is active. |

## Resolved App Issues

| Symptom | Root cause | App behaviour now |
| --- | --- | --- |
| A long valid alignment was reported as an external termination after one hour. | Nextflow's SLURM `exitReadTimeout` was shorter than valid Phoenix tasks. | Generated configs use a 168-hour status-read window, matching the enforced task walltime. |
| A compute job attempted to contact `quay.io` despite a ready bundle. | The old image manifest missed bare nf-core image names such as `nf-core/ubuntu:20.04`. | Prepare discovers explicit registry images and version-tagged bare images, verifies each cached image, and versions its manifest. Legacy manifests return to `Prepare pipeline`. |
| Image preparation tried to pull a workflow source path. | Bare-image discovery also matched workflow include paths. | The shared matcher requires a container version tag, excluding relative source paths. |
| Barley genome preparation failed at 512 Mb tabix limits. | TBI indexes cannot represent very large chromosome coordinates. | CUT&RUN generated config uses CSI for annotation and BAM indexes. |
| Custom-genome CUT&RUN stopped in the optional deepTools gene matrix. | nf-core/cutandrun 3.2.2 can pass an empty BigWig channel to that reporting branch. | Generated custom-FASTA parameters skip only heatmap matrices; alignment, duplicate handling, peaks, QC and MultiQC remain enabled. |
| A submitted SLURM script could not locate project files. | SLURM runs batch scripts from a spool directory. | Generated driver, pilot and full scripts resolve `SLURM_SUBMIT_DIR` first. |
| FASTQ scans split sample IDs containing replicate or lane identifiers. | The parser did not reliably treat the final R1/R2 suffix as the read marker. | Pairing is based on the final recognised read suffix; duplicate and missing mates are explicit. |

## Expected User-Action Cases

| Symptom | What it means | Next action |
| --- | --- | --- |
| `Environment setup required` | One or more runtime modules are unavailable. | Check the three displayed runtime commands and contact Phoenix support if a module is missing. |
| `Pipeline not prepared` | The user/pipeline/version bundle has not been prepared, or its image-manifest schema is old. | Select **Prepare pipeline**. |
| `Preparation stopped` | Login-node download, image cache, quota or permission work stopped. | Open **Preparation log**. Re-run Prepare after resolving the cause; use the support report for unknown errors. |
| `Project check needs fixes` | Generated project files or expected run directories are missing. | Review the listed check; apply only the offered file-system fix, then check again. |
| An OOM or walltime failure retries. | A recognised SLURM resource limit was reached. | The App increases only that failed task's resources, up to 350 GB / 168 h and 10 attempts. Review attempt history if the limit is reached. |
| An unknown command, path, permission, quota or input error stops the run. | This is not safe to guess or repair automatically. | Open technical details and run files; correct the cause, then choose restart or resume. |
| SSH shows reconnecting. | Phoenix transport can briefly reset or DNS can be transiently unavailable. | Wait for the bounded reconnect. A real remote command failure remains visible as an error. |

## Logs And Evidence

| Need | Location |
| --- | --- |
| Pipeline preparation | `GingerIsland/environment/bundles/<pipeline>/<version>/logs/prepare.log` on Phoenix; view through **Preparation log**. |
| Pilot or full run | `<project>/logs/`, `.nextflow.log`, and the stage trace report in the confirmed project run folder. |
| Per-task command output | The relevant Nextflow `work/` task directory in the same run folder. |
| Reproducible configuration | `<project>/configs/params.yaml`, `nextflow.config`, `run.sh`, `submit.sbatch`, and `scripts/pilot_run.sh`. |
| User-facing delivery | Results downloads reports/metadata and tables by default; peak calls are available when produced. Large BAMs and coverage tracks remain opt-in. |

Never use `scratchdata1` as an App-facing path. Phoenix may expose `/hpcfs`
through that physical mount internally; Ginger Island always records and
presents the stable `/hpcfs/users/<account>/...` project path.
