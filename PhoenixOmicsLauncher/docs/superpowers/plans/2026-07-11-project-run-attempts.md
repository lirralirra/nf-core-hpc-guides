# Project and Run Attempts Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use subagent-driven-development or inline execution task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Projects 作为入口；每个 Project 内保存不可变的 Run Attempt，并支持 Run、Resume、Stop 与结果审计。

**Architecture:** Project 保存实验与分析设置、样本、metadata 和 HPC workspace。每一次提交是一个 Run Attempt：资源调整后的 resume 是同 Project 的新 attempt；更改样本、reference、pipeline version 或科学参数则复制为 revised Project。可以有多个 active Project，Phoenix quota 决定是否并行。

**Tech Stack:** Svelte 5 / SvelteKit、TypeScript、Tauri、Rust、SLURM、Nextflow。

---

### Task 1: Project records and attempts

**Files:** `src/lib/types/index.ts`, `src/lib/stores/project.svelte.ts`

- [ ] Persist multiple Project records with an active selection.
- [ ] Add `RunAttempt` records with lifecycle: draft, ready, queued, running, stopping, failed, cancelled, completed.
- [ ] Lock scientific settings after the first submission; only runtime resource overrides may create a resume attempt.
- [ ] Migrate the current single-project localStorage record into the first Project.

### Task 2: Project-first navigation

**Files:** `src/lib/components/Sidebar.svelte`, `src/routes/projects/+page.svelte`, `src/routes/projects/[projectId]/+page.svelte`

- [ ] Make Projects the application entry, with Active, Ready and Recent groups and a New project command.
- [ ] Move Setup, Run and Results beneath an individual Project rather than keeping global workflow steps.
- [ ] Add a read-only Demo project link at the bottom of the sidebar; it never connects to HPC.

### Task 3: Focused setup and run surfaces

**Files:** `src/routes/+page.svelte`, `src/routes/monitor/+page.svelte`, `src/lib/components/*`

- [ ] Use the analysis registry as a droplist at the beginning of Project setup.
- [ ] Keep scan, sample-sheet confirmation and metadata confirmation inside Project Setup.
- [ ] Keep Run clean: current stage, Job ID, elapsed time, HPC path and only the currently valid action.
- [ ] Route logs and results to their own project-local views instead of placing them in Run.

### Task 4: Run, Resume and Stop

**Files:** `src/lib/tauri/api.ts`, `src-tauri/src/commands/slurm.rs`, `src-tauri/src/templates.rs`

- [ ] Ready attempt: show Start run.
- [ ] Queued/running attempt: show Stop; wait for SLURM confirmation before marking cancelled.
- [ ] Failed/cancelled attempt: show Resume and Adjust resources & resume only when `.nextflow/cache` and `work/` are present and settings are unchanged.
- [ ] Generate `-resume` only for Resume commands; ordinary Run starts a clean first attempt.

### Task 5: Verification

- [ ] Check Project creation, attempt lifecycle, revision guard and multiple active projects in browser preview.
- [ ] Run `npm run check`, `npm run build` and `cargo test`.
