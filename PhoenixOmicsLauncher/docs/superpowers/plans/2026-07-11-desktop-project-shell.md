# Desktop Project Shell Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make Ginger Island behave like a desktop project runner with a stable command bar, recoverable drafts, folder-based projects, and restart-safe HPC monitoring.

**Architecture:** Keep draft discovery in the local Svelte store, but persist created projects to a versioned `ginger-island.json` inside each local workspace. Tauri owns safe manifest file I/O; the UI owns navigation and state transitions. The shell uses one top command bar and a recent-project sidebar, while project setup and run surfaces remain focused work areas.

**Tech Stack:** SvelteKit 5, Tauri 2, TypeScript, Rust/serde, SLURM.

---

### Task 1: Project manifest boundary

**Files:**
- Create: `src-tauri/src/commands/project_manifest.rs`
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src/lib/tauri/api.ts`
- Modify: `src/lib/stores/project.svelte.ts`

- [ ] Add Tauri commands that write and read only `<selected-folder>/ginger-island.json`.
- [ ] Save the active `ProjectRecord` after workspace creation and subsequent run-state changes.
- [ ] Load a manifest into the store, deduplicate by project id, and select it.
- [ ] Return a clear error when a selected folder is an inputs folder rather than a Ginger Island project.

### Task 2: Desktop command bar

**Files:**
- Create: `src/lib/components/AppToolbar.svelte`
- Modify: `src/routes/+layout.svelte`
- Modify: `src/lib/components/Sidebar.svelte`

- [ ] Build `Ginger Island | Prerequisites | New Project | Open Project` as the only global command bar.
- [ ] Make New Project create a draft and open the three-step setup.
- [ ] Make Open Project select a folder, load its manifest, and route to setup or run based on lifecycle.
- [ ] Reduce the sidebar to recent projects and the read-only demo; remove duplicate global commands.

### Task 3: Welcome and recent projects

**Files:**
- Modify: `src/routes/projects/+page.svelte`
- Modify: `src/routes/+page.svelte`

- [ ] Turn Projects into a quiet Welcome surface with New Project, Open Project, and Recent Projects.
- [ ] Route a pristine first launch to Welcome while preserving existing drafts and last active projects.
- [ ] Open Draft/Scanned projects in setup and Ready/Active projects in Run.

### Task 4: Restart-safe run recovery

**Files:**
- Modify: `src/routes/monitor/+page.svelte`
- Modify: `src/lib/stores/project.svelte.ts`

- [ ] Persist Job ID, attempt lifecycle, stages, resources, and remote path after every run transition.
- [ ] On mount, query `squeue/sacct` for a persisted Job ID and reconcile the current stage.
- [ ] Keep the complete stage sequence visible: Smoke, One sample, Full, Report.
- [ ] Verify closing the app after a Job ID is returned does not affect the HPC job.

### Task 5: Verification

**Files:**
- Test: `src-tauri/src/commands/project_manifest.rs`

- [ ] Test manifest round-trip and missing-manifest errors.
- [ ] Run `npm run check` and `npm run build`.
- [ ] Run `cargo test` from `src-tauri`.
- [ ] Review Welcome, Open Project, setup, and Run at desktop and compact widths.
