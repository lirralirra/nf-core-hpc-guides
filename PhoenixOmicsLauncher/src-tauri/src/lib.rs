//! Ginger Island — Tauri backend.
//!
//! Modules are organised to mirror the frontend architecture:
//!   ssh        – parse ~/.ssh/config, run remote commands, detect working dir
//!   fastq      – scan a local FASTQ folder and pair reads
//!   generator  – render project templates (samplesheet, params, config, sbatch)
//!   upload     – rsync the project to the cluster with progress events
//!   slurm      – submit jobs, poll squeue/sacct, tail logs, inspect results

mod commands;
mod error;
mod models;
mod ssh;
mod templates;

use commands::{fastq, generator, local_r, project_manifest, slurm, ssh as ssh_cmd, upload};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            fastq::scan_fastq,
            ssh_cmd::list_ssh_aliases,
            ssh_cmd::test_ssh_connection,
            ssh_cmd::remote_working_dir,
            ssh_cmd::ensure_hpc_workspace,
            generator::generate_project,
            project_manifest::save_project_manifest,
            project_manifest::load_project_manifest,
            upload::start_upload,
            upload::download_results,
            local_r::run_local_r,
            slurm::submit_job,
            slurm::cancel_job,
            slurm::resume_readiness,
            slurm::read_stage_script,
            slurm::write_stage_script,
            slurm::job_status,
            slurm::tail_log,
            slurm::results_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ginger Island");
}
