# Ginger Island

A desktop app for reviewing, launching, and monitoring **nf-core** pipelines on the University of Adelaide **Phoenix** HPC — no command line required. Built for wet-lab researchers running `nf-core/rnaseq` and `nf-core/cutandrun` with an HPC-only workspace model.

> Not an AI application. No LLMs, no cloud services — a pure automation and workflow launcher.

## What it does

Create a project → scan a FASTQ folder → generate project files → upload to HPC → submit the pipeline → monitor progress → download results. Each step is one screen; advanced pipeline settings stay hidden until you ask for them.

- **Smart SSH:** reads `~/.ssh/config` on launch and lists your aliases (e.g. `p2`, `p2pr`, `p2sh`). Pick one — hostname, user and port come from your config. The remote working directory is detected automatically via `ssh <alias> "pwd"`.
- **FASTQ scanner:** auto-pairs R1/R2, flags missing mates and duplicates, and previews sample names. Handles `sample_R1.fastq.gz`, `sample_2.fq.gz`, `sample.L001.R1.fastq.gz`, and more.
- **Project generator:** writes `samplesheet.csv`, `configs/params.yaml`, `nextflow.config`, `submit.sbatch`, `run.sh`, and `README.md` from internal templates modelled on a real, working Phoenix run (offline-ready compute nodes).
- **Upload / monitor / logs / results:** rsync with live progress; `squeue`/`sacct` polling every 30s; live log tail of `.nextflow.log` and SLURM output; one-click MultiQC report and results download.

## Tech stack

Tauri v2 · SvelteKit · TypeScript · Tailwind CSS · shadcn-svelte design language · Rust backend (SSH / rsync / SLURM / FASTQ scanning).

## Prerequisites

- [Node.js](https://nodejs.org) 18+ and npm
- [Rust](https://rustup.rs) (stable) + the Tauri v2 [system dependencies](https://v2.tauri.app/start/prerequisites/)
- `ssh` and `rsync` on your PATH (standard on macOS/Linux; on Windows use OpenSSH)

## Develop & run

```bash
npm install          # install frontend deps
npm run app          # tauri dev — launches the desktop window with hot reload
```

You can also preview the UI in a plain browser (`npm run dev`, http://localhost:1420). Outside the Tauri shell the backend calls fall back to realistic **mock data** so every screen renders — real SSH/rsync/SLURM only run in the packaged app.

## Build a release binary

```bash
npm run app:build    # produces a native installer under src-tauri/target/release/bundle
```

To regenerate app icons from a source image: `npx @tauri-apps/cli icon path/to/icon.png`.

## Architecture

```
src/                         SvelteKit frontend
  lib/
    types/       Strongly-typed domain model (mirrors the Rust structs)
    pipelines/   Pipeline registry — add an nf-core pipeline here + a settings panel
    tauri/       Single API layer over Tauri commands (with browser mocks)
    stores/      App state (Svelte 5 runes)
    components/  Reusable UI (sidebar, FASTQ table, SSH config, log viewer, …)
      ui/        shadcn-style primitives (Button, Card, Select, …)
  routes/        One page per workflow step (/, /settings, /upload, /monitor, /logs, /results)

src-tauri/                   Rust backend
  src/
    ssh.rs            Parse ~/.ssh/config; run remote commands
    models.rs         serde structs (camelCase) matching the TS types
    templates.rs      Project file templates (Phoenix SLURM + Apptainer)
    commands/
      ssh.rs          list aliases, test connection, detect working dir
      fastq.rs        scan + pair FASTQ reads
      generator.rs    render the project tree
      upload.rs       rsync with progress events (upload + download)
      slurm.rs        submit_job, job_status, tail_log, results_info
```

### Adding a new pipeline

1. Add a `PipelineDefinition` + defaults in `src/lib/pipelines/<name>.ts` and register it in `src/lib/pipelines/index.ts`.
2. Add its settings type to `src/lib/types` and a `<Name>SettingsPanel.svelte`.
3. Extend `PipelineSettings` and `templates.rs` (params + samplesheet header) in the Rust backend.

Everything else — scanner, SSH, upload, monitor, logs, results — is pipeline-agnostic.

## Notes on the Phoenix run

The generated `run.sh` loads `Nextflow/25.10.2` and `Apptainer/1.2.5-GCCcore-12.3.0`, sets `NXF_OFFLINE=true`, and runs with `-profile apptainer -params-file configs/params.yaml`. Because Phoenix compute nodes have no internet, pull the pipeline once on a login node before submitting:

```bash
nextflow pull nf-core/rnaseq -r 3.26.0     # or nf-core/cutandrun -r 3.2.2
```
