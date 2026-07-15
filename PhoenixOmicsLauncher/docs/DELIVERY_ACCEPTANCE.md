# Delivery Acceptance

Ginger Island is deliverable only when a new lab member can use the desktop App
without needing to understand Nextflow, SLURM, container paths, or the original
guide's shell implementation.

## Required Product Flow

- The App opens to Recent projects; **All projects** is the management view.
- A user can create a complete local project before SSH is ready, then upload to
  the detected and editable `/hpcfs/users/<account>/...` destination.
- Setup keeps Choose analysis and its pipeline settings confirmation, Project
  info, and email notification as separate review blocks. Complete Inputs
  validation then unlocks the separate Create project stage, which contains
  Local create followed by Upload to HPC. A changed reviewed value invalidates
  only the relevant confirmation.
- Inputs validation reviews FASTQ pairs, samplesheet, reference FASTA and GTF/GFF
  together before generating the project.
- Prerequisites has one shared HPC runtime check and one reusable fixed-version
  pipeline preparation action. Preparing a bundle never starts a generic remote
  test with network inputs.
- Run makes Full run visually primary, retains optional Check project and Pilot
  run, and provides a clear Monitor destination rather than unexpectedly moving
  the user to raw logs.
- Results lists what exists remotely, defaults to lightweight reproducible
  outputs, and makes large tracks/alignment downloads explicit opt-ins.

## Required Reliability Boundaries

- Compute-node Nextflow executions are offline and can only use the prepared,
  version-pinned workflow and required-image manifest.
- Every supported runtime module, pipeline version and container image is
  checked against the correct Phoenix user scope.
- Known bounded resource errors may retry only the failed task. Scientific
  settings, input files, project paths and unknown errors are never guessed or
  silently changed.
- A stopped run can be reviewed and resumed/restarted from its recorded files.
- App-facing paths are stable `/hpcfs/users/<account>/...`; `scratchdata1` is
  never presented as a destination or storage choice.

## Required Evidence Before Release

- `cargo test`, `cargo clippy -- -D warnings`, `npm run check`, domain tests,
  `npm run build`, and `git diff --check` pass.
- The regression checklist is reviewed for every changed state, template and UI
  path.
- An independent App-managed project completes a Pilot and Full run for each
  supported pipeline/version or is explicitly recorded as not yet validated.
- Generated project files, SLURM records, result groups and project report are
  inspected after the run; expected outputs are compared read-only with the
  completed evidence project when one exists.
- `RUNTIME_TROUBLESHOOTING.md`, decisions, workflow states and parity are
  updated with any new failure class or changed automatic-repair boundary.
- Only App repository changes are staged, committed and pushed after the above
  evidence is complete.

## Current CUT&RUN End-to-End Record

| Item | Status | Evidence |
| --- | --- | --- |
| Input source | Complete | Read-only inputs copied from the completed barley project into a separate App-managed project. The source project was never edited or deleted. |
| Offline bundle preparation | Complete | CUT&RUN 3.2.2 bundle now uses required-image schema `2`, including `nf-core/ubuntu:20.04`. |
| Pilot run | Complete | Pilot `11825808` completed after validating long-task status collection, all required images, CSI indexes and custom-genome heatmap compatibility. |
| Full run | Complete | Full run `11825809` completed with exit code `0:0` in 2:37:24; its four Bowtie2 target-alignment jobs also completed successfully. |
| Results comparison | Complete with expected scientific difference | Both runs produced one MultiQC report and six MACS2 peak files. The App run retained eight alignment BAM/flagstat outputs. Its markdup mapped-read counts match the reference: GFPB_R1 29,299,734; GFPB_R2 39,592,794; PCB_R1 30,330,790; and NCB_R1 13,052,334. This App project explicitly selected target-read deduplication (`dedup_target_reads: true`), so GFPB_R2 retained 5,399,694 deduplicated fragments and produced 5 MACS2 peaks, whereas the controls-only reference retained 198 GFPB_R2 MACS2 peaks. GFPB_R1 and PCB_R1 peak files are empty in both runs; NCB_R1 has no MACS2 peak file in either run. This is an expected scientific-configuration difference rather than a runtime discrepancy. |
| Release checks | Complete | Rust formatting/tests/Clippy, Svelte type checks, production build, domain tests, generated-script syntax and diff checks passed. The release commit stages only this App directory. |

The active end-to-end test project and its results are retained. This record
must be updated rather than replaced when the Full run finishes.
