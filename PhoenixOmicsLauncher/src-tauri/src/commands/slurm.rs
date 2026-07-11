use crate::error::{AppError, AppResult};
use crate::models::{
    CancelResult, JobStatus, LogTail, ResultsInfo, ResumeReadiness, RuntimeResources, StageScript,
    SubmitResult,
};
use crate::ssh;
use regex::Regex;

/// Submit the pipeline: `cd <dir> && sbatch submit.sbatch`, returning the Job ID.
#[tauri::command]
pub fn submit_job(
    alias: String,
    remote_project_dir: String,
    pipeline: String,
    stage: String,
    resume: bool,
    resources: Option<RuntimeResources>,
) -> AppResult<SubmitResult> {
    let script = match stage.as_str() {
        "smoke" => "scripts/smoke_run.sh",
        "one_sample" => "scripts/one_sample_run.sh",
        "report" => {
            return Err(AppError::Command(
                "export results and run R locally from Results".into(),
            ))
        }
        _ => "submit.sbatch",
    };
    let resume_arg = if resume { " --resume" } else { "" };
    let resources_arg = resources
        .as_ref()
        .map(resource_args)
        .transpose()?
        .unwrap_or_default();
    let cmd = format!(
        "cd {} && sbatch{} {}{}",
        shell_quote(&remote_project_dir),
        resources_arg,
        script,
        resume_arg
    );
    let out = ssh::run_ssh(&alias, &cmd)?;
    // sbatch prints: "Submitted batch job 4812551"
    let job_id = Regex::new(r"(\d+)")
        .unwrap()
        .captures(&out)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .ok_or_else(|| AppError::Command(format!("could not parse job id from: {out}")))?;

    Ok(SubmitResult {
        job_id,
        submitted_at: chrono_now(),
        pipeline,
        stage: Some(stage),
    })
}

#[tauri::command]
pub fn cancel_job(alias: String, job_id: String) -> AppResult<CancelResult> {
    if !valid_job_id(&job_id) {
        return Err(AppError::Command("invalid SLURM job id".into()));
    }
    ssh::run_ssh(&alias, &format!("scancel {job_id}"))?;
    Ok(CancelResult {
        job_id,
        cancelled_at: chrono_now(),
        message: "SLURM cancellation requested".into(),
    })
}

#[tauri::command]
pub fn resume_readiness(alias: String, remote_project_dir: String) -> AppResult<ResumeReadiness> {
    let dir = shell_quote(&remote_project_dir);
    let out = ssh::run_ssh(
        &alias,
        &format!(
            "test -d {dir}/.nextflow/cache && test -d {dir}/work && echo ready || echo missing"
        ),
    )?;
    let available = out.trim() == "ready";
    Ok(ResumeReadiness {
        available,
        message: if available {
            "Nextflow cache and work directory are available".into()
        } else {
            "Resume needs both .nextflow/cache and work/ in this HPC run folder".into()
        },
    })
}

#[tauri::command]
pub fn read_stage_script(
    alias: String,
    remote_project_dir: String,
    stage: String,
) -> AppResult<StageScript> {
    let path = stage_script_path(&stage)?;
    let dir = shell_quote(&remote_project_dir);
    let content = ssh::run_ssh(&alias, &format!("cd {dir} && cat -- {}", shell_quote(path)))?;
    Ok(StageScript {
        path: path.into(),
        content,
    })
}

#[tauri::command]
pub fn write_stage_script(
    alias: String,
    remote_project_dir: String,
    stage: String,
    content: String,
) -> AppResult<StageScript> {
    if content.len() > 2_000_000 || content.contains('\0') {
        return Err(AppError::Command("script content is not valid".into()));
    }
    let path = stage_script_path(&stage)?;
    let dir = shell_quote(&remote_project_dir);
    ssh::run_ssh_with_stdin(
        &alias,
        &format!("cd {dir} && cat > {}", shell_quote(path)),
        &content,
    )?;
    Ok(StageScript {
        path: path.into(),
        content,
    })
}

/// Poll SLURM. Uses `squeue` for live jobs and falls back to `sacct` for
/// finished ones so completed/failed runs still report a state.
#[tauri::command]
pub fn job_status(alias: String, job_id: Option<String>) -> AppResult<Vec<JobStatus>> {
    if job_id.as_deref().is_some_and(|id| !valid_job_id(id)) {
        return Err(AppError::Command("invalid SLURM job id".into()));
    }
    let squeue = format!(
        "squeue -u \"$USER\" -h -o '%i|%j|%T|%M|%V|%r' {}",
        job_id
            .as_ref()
            .map(|j| format!("-j {j}"))
            .unwrap_or_default()
    );
    let mut jobs: Vec<JobStatus> = Vec::new();
    if let Ok(out) = ssh::run_ssh(&alias, &squeue) {
        for line in out.lines().filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = line.split('|').collect();
            if f.len() >= 3 {
                jobs.push(JobStatus {
                    job_id: f[0].trim().to_string(),
                    name: f.get(1).unwrap_or(&"").trim().to_string(),
                    state: normalise_state(f.get(2).unwrap_or(&"UNKNOWN").trim()),
                    elapsed: f.get(3).map(|s| s.trim().to_string()),
                    submitted_at: f.get(4).map(|s| s.trim().to_string()),
                    pipeline: None,
                    reason: f.get(5).map(|s| s.trim().to_string()),
                });
            }
        }
    }

    // If nothing is queued and we have a job id, check accounting.
    if jobs.is_empty() {
        if let Some(jid) = &job_id {
            let sacct = format!(
                "sacct -j {jid} -n -X -P -o JobID,JobName,State,Elapsed,Submit,Reason 2>/dev/null"
            );
            if let Ok(out) = ssh::run_ssh(&alias, &sacct) {
                for line in out.lines().filter(|l| !l.trim().is_empty()) {
                    let f: Vec<&str> = line.split('|').collect();
                    if f.len() >= 3 {
                        jobs.push(JobStatus {
                            job_id: f[0].trim().to_string(),
                            name: f.get(1).unwrap_or(&"").trim().to_string(),
                            state: normalise_state(f.get(2).unwrap_or(&"UNKNOWN").trim()),
                            elapsed: f.get(3).map(|s| s.trim().to_string()),
                            submitted_at: f.get(4).map(|s| s.trim().to_string()),
                            pipeline: None,
                            reason: f.get(5).map(|s| s.trim().to_string()),
                        });
                    }
                }
            }
        }
    }
    Ok(jobs)
}

/// Tail one of the run logs over SSH.
#[tauri::command]
pub fn tail_log(
    alias: String,
    remote_project_dir: String,
    source: String,
    lines: u32,
) -> AppResult<LogTail> {
    let dir = shell_quote(&remote_project_dir);
    let (path, remote_cmd) = match source.as_str() {
        "slurm_out" => (
            "slurm-*.out".to_string(),
            format!("cd {dir} && tail -n {lines} $(ls -t slurm-*.out 2>/dev/null | head -1) 2>/dev/null"),
        ),
        "slurm_err" => (
            "slurm-*.err".to_string(),
            format!("cd {dir} && tail -n {lines} $(ls -t slurm-*.err 2>/dev/null | head -1) 2>/dev/null"),
        ),
        _ => (
            ".nextflow.log".to_string(),
            format!("cd {dir} && tail -n {lines} .nextflow.log 2>/dev/null"),
        ),
    };
    let out = ssh::run_ssh(&alias, &remote_cmd).unwrap_or_default();
    let collected: Vec<String> = out.lines().map(|l| l.to_string()).collect();
    Ok(LogTail {
        source,
        path,
        truncated: collected.len() as u32 >= lines,
        lines: if collected.is_empty() {
            vec!["(no output yet)".into()]
        } else {
            collected
        },
    })
}

/// Check whether results exist and locate the MultiQC report.
#[tauri::command]
pub fn results_info(alias: String, remote_project_dir: String) -> AppResult<ResultsInfo> {
    let dir = shell_quote(&remote_project_dir);
    let results_dir = format!("{}/results", remote_project_dir.trim_end_matches('/'));
    let has = ssh::run_ssh(
        &alias,
        &format!("test -d {dir}/results && echo yes || echo no"),
    )
    .map(|o| o.trim() == "yes")
    .unwrap_or(false);
    let multiqc = ssh::run_ssh(
        &alias,
        &format!("cd {dir} && find results -name multiqc_report.html 2>/dev/null | head -1"),
    )
    .ok()
    .filter(|s| !s.trim().is_empty())
    .map(|s| s.trim().to_string());

    Ok(ResultsInfo {
        remote_output_dir: results_dir,
        multiqc_report_path: multiqc,
        has_results: has,
    })
}

fn normalise_state(s: &str) -> String {
    let up = s.to_uppercase();
    match up.as_str() {
        _ if up.starts_with("PD") || up.starts_with("PEND") => "PENDING",
        _ if up.starts_with("R") && up.starts_with("RUN") => "RUNNING",
        _ if up.starts_with("CD") || up.starts_with("COMPLETED") => "COMPLETED",
        _ if up.starts_with("F") || up.contains("FAIL") || up.contains("NODE_FAIL") => "FAILED",
        _ if up.starts_with("CA") || up.contains("CANCEL") => "CANCELLED",
        _ if up.starts_with("TO") || up.contains("TIMEOUT") => "FAILED",
        "R" => "RUNNING",
        _ => "UNKNOWN",
    }
    .to_string()
}

fn valid_job_id(job_id: &str) -> bool {
    !job_id.is_empty() && job_id.bytes().all(|byte| byte.is_ascii_digit())
}

fn resource_args(resources: &RuntimeResources) -> AppResult<String> {
    if !(1..=256).contains(&resources.cpus)
        || !(1..=2048).contains(&resources.memory_gb)
        || !(1..=720).contains(&resources.time_hours)
    {
        return Err(AppError::Command("invalid resource request".into()));
    }
    if resources.partition.is_empty()
        || !resources
            .partition
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(AppError::Command("invalid SLURM partition".into()));
    }
    Ok(format!(
        " --cpus-per-task={} --mem={}G --time={}:00:00 -p {}",
        resources.cpus, resources.memory_gb, resources.time_hours, resources.partition
    ))
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

fn stage_script_path(stage: &str) -> AppResult<&'static str> {
    match stage {
        "smoke" => Ok("scripts/smoke_run.sh"),
        "one_sample" => Ok("scripts/one_sample_run.sh"),
        "full" => Ok("submit.sbatch"),
        "report" => Ok("scripts/make_report.R"),
        _ => Err(AppError::Command("unknown run stage".into())),
    }
}

/// Minimal ISO-8601-ish timestamp without pulling in the `chrono` crate.
fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Represent as epoch seconds; the UI formats via Date().
    format!("{}", secs * 1000)
}

#[cfg(test)]
mod tests {
    use super::valid_job_id;

    #[test]
    fn permits_numeric_slurm_job_ids() {
        assert!(valid_job_id("4812551"));
    }

    #[test]
    fn rejects_shell_content_in_job_ids() {
        assert!(!valid_job_id("4812551; rm -rf /"));
        assert!(!valid_job_id("$(whoami)"));
    }

    #[test]
    fn renders_safe_resource_overrides() {
        let args = super::resource_args(&crate::models::RuntimeResources {
            cpus: 8,
            memory_gb: 48,
            time_hours: 72,
            partition: "batch".into(),
        })
        .unwrap();
        assert_eq!(
            args,
            " --cpus-per-task=8 --mem=48G --time=72:00:00 -p batch"
        );
    }
}
