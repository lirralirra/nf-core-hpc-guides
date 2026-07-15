use crate::error::{AppError, AppResult};
use crate::models::{
    CancelResult, JobStatus, LogTail, ResultsDownloadOption, ResultsInfo, ResumeReadiness,
    RuntimeResources, StageScript, SubmitJobRequest, SubmitResult,
};
use crate::ssh;
use regex::Regex;

/// Submit the pipeline: `cd <dir> && sbatch submit.sbatch`, returning the Job ID.
#[tauri::command]
pub fn submit_job(request: SubmitJobRequest) -> AppResult<SubmitResult> {
    let SubmitJobRequest {
        alias,
        remote_project_dir,
        pipeline,
        stage,
        resume,
        resources,
        pilot_sample,
        notification_mode,
        notification_email,
    } = request;
    let script = match stage.as_str() {
        "check" => {
            return Err(AppError::Command(
                "Use Check project before submitting a run.".into(),
            ))
        }
        "pilot" => "scripts/pilot_run.sh",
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
    let pilot_arg = if stage == "pilot" {
        let sample = pilot_sample
            .as_deref()
            .ok_or_else(|| AppError::Command("select a pilot sample".into()))?;
        if !safe_sample_id(sample) {
            return Err(AppError::Command(
                "pilot sample ID contains unsupported characters".into(),
            ));
        }
        format!(" --export=ALL,SAMPLE_MODE=user,SAMPLE_ID={sample}")
    } else {
        String::new()
    };
    let notification_arg = notification_args(&notification_mode, notification_email.as_deref())?;
    let cmd = format!(
        "cd {} && sbatch{}{}{} {}{}",
        shell_quote(&remote_project_dir),
        resources_arg,
        pilot_arg,
        notification_arg,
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

fn notification_args(mode: &str, email: Option<&str>) -> AppResult<String> {
    let mail_type = match mode {
        "action_and_complete" => "END,FAIL",
        "action_only" => "FAIL",
        "complete_only" => "END",
        "none" => return Ok(String::new()),
        _ => return Err(AppError::Command("invalid notification preference".into())),
    };
    let email = email
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| AppError::Command("notification email is required".into()))?;
    if email.contains(['\n', '\r']) || !email.contains('@') {
        return Err(AppError::Command("invalid notification email".into()));
    }
    Ok(format!(
        " --mail-type={} --mail-user={}",
        mail_type,
        shell_quote(email)
    ))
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
    let out = ssh::run_ssh_read(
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
    let content = ssh::run_ssh_read(&alias, &format!("cd {dir} && cat -- {}", shell_quote(path)))?;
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
    let out = ssh::run_ssh_read(&alias, &squeue)?;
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

    // If nothing is queued and we have a job id, check accounting.
    if jobs.is_empty() {
        if let Some(jid) = &job_id {
            let sacct = format!(
                "sacct -j {jid} -n -X -P -o JobID,JobName,State,Elapsed,Submit,Reason 2>/dev/null"
            );
            let out = ssh::run_ssh_read(&alias, &sacct)?;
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
            format!("cd {dir} && file=$(ls -t slurm-*.out 2>/dev/null | head -1); if test -n \"$file\"; then tail -n {lines} \"$file\"; fi"),
        ),
        "slurm_err" => (
            "slurm-*.err".to_string(),
            format!("cd {dir} && file=$(ls -t slurm-*.err 2>/dev/null | head -1); if test -n \"$file\"; then tail -n {lines} \"$file\"; fi"),
        ),
        _ => (
            ".nextflow.log".to_string(),
            format!("cd {dir} && if test -f .nextflow.log; then tail -n {lines} .nextflow.log; fi"),
        ),
    };
    let out = ssh::run_ssh_read(&alias, &remote_cmd)?;
    let collected: Vec<String> = out.lines().map(|l| l.to_string()).collect();
    Ok(LogTail {
        source,
        path,
        truncated: collected.len() as u32 >= lines,
        lines: collected,
    })
}

/// Check whether results exist and locate the MultiQC report.
#[tauri::command]
pub fn results_info(alias: String, remote_project_dir: String) -> AppResult<ResultsInfo> {
    let dir = shell_quote(&remote_project_dir);
    let results_dir = format!("{}/results", remote_project_dir.trim_end_matches('/'));
    let has = ssh::run_ssh_read(
        &alias,
        &format!("test -d {dir}/results && echo yes || echo no"),
    )?
    .trim()
        == "yes";
    let multiqc = ssh::run_ssh_read(
        &alias,
        &format!("cd {dir} && find results -name multiqc_report.html 2>/dev/null | head -1"),
    )?
    .trim()
    .to_string();
    let multiqc = (!multiqc.is_empty())
        .then_some(multiqc)
        .map(|value| value.trim().to_string());
    let inventory = crate::result_downloads::categories().iter().map(|category| {
        format!(
            "stats=$(find results -type f {} -exec du -k {{}} + 2>/dev/null | awk '{{count += 1; bytes += $1 * 1024}} END {{printf \"%d\\t%d\", count, bytes}}'); printf 'GI_RESULTS\\t{}\\t%s\\n' \"$stats\"",
            category.find_expression,
            category.id
        )
    }).collect::<Vec<_>>().join("; ");
    let inventory_output = ssh::run_ssh_read(
        &alias,
        &format!("cd {dir} && if test -d results; then {inventory}; fi"),
    )?;
    let mut inventory_by_id = std::collections::HashMap::new();
    for line in inventory_output.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() == 4 && fields[0] == "GI_RESULTS" {
            inventory_by_id.insert(
                fields[1],
                (
                    fields[2].parse::<u64>().unwrap_or(0),
                    fields[3].parse::<u64>().unwrap_or(0),
                ),
            );
        }
    }
    let download_options = crate::result_downloads::categories()
        .iter()
        .map(|category| {
            let (file_count, bytes) = inventory_by_id.get(category.id).copied().unwrap_or((0, 0));
            ResultsDownloadOption {
                id: category.id.into(),
                label: category.label.into(),
                description: category.description.into(),
                default_selected: category.default_selected,
                available: file_count > 0,
                file_count,
                bytes,
            }
        })
        .collect();

    Ok(ResultsInfo {
        remote_output_dir: results_dir,
        multiqc_report_path: multiqc,
        has_results: has,
        download_options,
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

fn safe_sample_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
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
        "params" => Ok("configs/params.yaml"),
        "config" => Ok("nextflow.config"),
        "run" => Ok("run.sh"),
        "submit" => Ok("submit.sbatch"),
        "pilot" => Ok("scripts/pilot_run.sh"),
        "overrides" => Ok("configs/attempt_overrides.config"),
        "check" => Ok("configs/params.yaml"),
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
            max_retries: 10,
            concurrent_memory_budget_gb: 350,
            process_fork_cap: 10,
        })
        .unwrap();
        assert_eq!(
            args,
            " --cpus-per-task=8 --mem=48G --time=72:00:00 -p batch"
        );
    }

    #[test]
    fn renders_notification_overrides_for_each_future_submission() {
        assert_eq!(
            super::notification_args("action_and_complete", Some("a1234567@adelaide.edu.au"))
                .unwrap(),
            " --mail-type=END,FAIL --mail-user='a1234567@adelaide.edu.au'"
        );
        assert_eq!(super::notification_args("none", None).unwrap(), "");
        assert!(super::notification_args("action_only", None).is_err());
        assert!(super::notification_args("unexpected", Some("a1234567@adelaide.edu.au")).is_err());
    }
}
