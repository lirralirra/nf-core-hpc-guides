use crate::error::{AppError, AppResult};
use crate::models::UploadProgress;
use crate::ssh;
use regex::Regex;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use tauri::{AppHandle, Emitter};

/// rsync the local project to `<alias>:<remote_dir>`, emitting `upload://progress`.
/// Mirrors the guide's flags: resumable, excludes work/results and VCS cruft.
#[tauri::command]
pub fn start_upload(
    app: AppHandle,
    local_dir: String,
    alias: String,
    remote_dir: String,
    allow_existing: bool,
) -> AppResult<()> {
    if !allow_existing {
        let quoted = shell_quote(&remote_dir);
        let state = ssh::run_ssh(
            &alias,
            &format!(
                "if test -d {quoted} && test -n \"$(find {quoted} -mindepth 1 -maxdepth 1 -print -quit)\"; then echo occupied; else echo ready; fi"
            ),
        )?;
        if state.trim() == "occupied" {
            return Err(AppError::Command(format!(
                "HPC destination already contains files: {remote_dir}. Choose another run folder name."
            )));
        }
    }
    // Ensure the remote directory exists first.
    ssh::run_ssh(&alias, &format!("mkdir -p -- {}", shell_quote(&remote_dir)))?;

    let src = ensure_trailing_slash(&local_dir);
    let dst = format!("{alias}:{}", ensure_trailing_slash(&remote_dir));
    rsync_with_progress(
        &app,
        "upload://progress",
        &src,
        &dst,
        vec![
            "-avhL".into(),
            "--partial".into(),
            "--progress".into(),
            "--exclude".into(),
            ".git/".into(),
            "--exclude".into(),
            ".DS_Store".into(),
            "--exclude".into(),
            "._*".into(),
            "--exclude".into(),
            ".nextflow*".into(),
            "--exclude".into(),
            "work/".into(),
            "--exclude".into(),
            "results/".into(),
            "--exclude".into(),
            "tmp/".into(),
        ],
    )
}

/// Pull `results/` back from the cluster, emitting `download://progress`.
#[tauri::command]
pub fn download_results(
    app: AppHandle,
    alias: String,
    remote_project_dir: String,
    local_dir: String,
    categories: Vec<String>,
) -> AppResult<()> {
    if !remote_project_dir.starts_with("/hpcfs/users/") || remote_project_dir.contains("/../") {
        return Err(AppError::Command("invalid remote project directory".into()));
    }
    let src = format!(
        "{alias}:{}/results/",
        remote_project_dir.trim_end_matches('/')
    );
    let dst = ensure_trailing_slash(&local_dir);
    rsync_with_progress(
        &app,
        "download://progress",
        &src,
        &dst,
        download_rsync_args(&categories)?,
    )
}

fn download_rsync_args(categories: &[String]) -> AppResult<Vec<String>> {
    let selected = crate::result_downloads::selected_categories(categories)
        .ok_or_else(|| AppError::Command("choose at least one valid results group".into()))?;
    let mut args = vec![
        "-avhL".into(),
        "--partial".into(),
        "--progress".into(),
        "--prune-empty-dirs".into(),
        "--include".into(),
        "*/".into(),
    ];
    for category in selected {
        for pattern in category.rsync_patterns {
            args.push("--include".into());
            args.push((*pattern).into());
        }
    }
    args.push("--exclude".into());
    args.push("*".into());
    Ok(args)
}

/// Sync the reproducibility bundle and lightweight scientific outputs only.
#[tauri::command]
pub fn sync_lightweight_results(
    alias: String,
    remote_project_dir: String,
    local_project_dir: String,
) -> AppResult<String> {
    if !remote_project_dir.starts_with("/hpcfs/users/") || remote_project_dir.contains("/../") {
        return Err(AppError::Command("invalid remote project directory".into()));
    }
    let destination = std::path::Path::new(&local_project_dir).join("synced-results");
    std::fs::create_dir_all(&destination)?;
    let source = format!("{alias}:{}/", remote_project_dir.trim_end_matches('/'));
    let status = Command::new("rsync")
        .args([
            "-avh",
            "--partial",
            "--prune-empty-dirs",
            "--include",
            "*/",
            "--include",
            "ginger-island.json",
            "--include",
            "configs/***",
            "--include",
            "scripts/***",
            "--include",
            "*.config",
            "--include",
            "*.yaml",
            "--include",
            "*.yml",
            "--include",
            "*.csv",
            "--include",
            "*.tsv",
            "--include",
            "*.txt",
            "--include",
            "*.json",
            "--include",
            "*.html",
            "--include",
            "*.bed",
            "--exclude",
            "*.bam",
            "--exclude",
            "*.cram",
            "--exclude",
            "*.fastq*",
            "--exclude",
            "*.fq*",
            "--exclude",
            "*.bw",
            "--exclude",
            "*.bigWig",
            "--exclude",
            "*.sif",
            "--exclude",
            "work/***",
            "--exclude",
            "apptainer_cache/***",
            "--exclude",
            "*",
            &source,
            &ensure_trailing_slash(&destination.to_string_lossy()),
        ])
        .status()
        .map_err(|error| {
            AppError::Command(format!("failed to start lightweight result sync: {error}"))
        })?;
    if !status.success() {
        return Err(AppError::Command(format!(
            "lightweight result sync exited with {status}"
        )));
    }
    Ok(destination.to_string_lossy().to_string())
}

#[tauri::command]
pub fn sync_run_file_to_local(
    alias: String,
    remote_project_dir: String,
    local_project_dir: String,
    relative_path: String,
) -> AppResult<()> {
    let allowed = [
        "configs/params.yaml",
        "nextflow.config",
        "run.sh",
        "submit.sbatch",
        "scripts/pilot_run.sh",
        "configs/attempt_overrides.config",
        "scripts/make_report.R",
    ];
    if !remote_project_dir.starts_with("/hpcfs/users/")
        || remote_project_dir.contains("/../")
        || !allowed.contains(&relative_path.as_str())
    {
        return Err(AppError::Command("invalid run file sync path".into()));
    }
    let destination = std::path::Path::new(&local_project_dir).join(&relative_path);
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let source = format!(
        "{alias}:{}/{}",
        remote_project_dir.trim_end_matches('/'),
        relative_path
    );
    let status = Command::new("rsync")
        .args(["-avh", "--partial", &source, &destination.to_string_lossy()])
        .status()
        .map_err(|error| AppError::Command(format!("failed to sync run file: {error}")))?;
    if !status.success() {
        return Err(AppError::Command(format!(
            "run file sync exited with {status}"
        )));
    }
    Ok(())
}

fn rsync_with_progress(
    app: &AppHandle,
    event: &str,
    src: &str,
    dst: &str,
    mut args: Vec<String>,
) -> AppResult<()> {
    args.push(src.into());
    args.push(dst.into());
    let mut child = Command::new("rsync")
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| AppError::Command(format!("failed to start rsync: {e}")))?;

    let progress_re =
        Regex::new(r"(?P<bytes>[\d,]+)\s+(?P<pct>\d+)%\s+(?P<speed>[\d.]+[kKmMgG]?B/s)").unwrap();

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::msg("no rsync stdout"))?;
    let reader = BufReader::new(stdout);
    let mut current_file = String::from("preparing…");

    // rsync uses \r to redraw the progress line; split on both \n and \r.
    for chunk in reader.split(b'\n') {
        let line = String::from_utf8_lossy(&chunk.unwrap_or_default()).to_string();
        for part in line.split('\r') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(c) = progress_re.captures(part) {
                let pct: f64 = c["pct"].parse().unwrap_or(0.0);
                let bytes: u64 = c["bytes"].replace(',', "").parse().unwrap_or(0);
                let speed = parse_speed(&c["speed"]);
                let _ = app.emit(
                    event,
                    UploadProgress {
                        current_file: current_file.clone(),
                        percent: pct,
                        transferred_bytes: bytes,
                        total_bytes: if pct > 0.0 {
                            (bytes as f64 / (pct / 100.0)) as u64
                        } else {
                            0
                        },
                        speed_bytes_per_sec: speed,
                        eta_seconds: if speed > 0 && pct > 0.0 {
                            Some(((bytes as f64 / (pct / 100.0)) - bytes as f64) / speed as f64)
                        } else {
                            None
                        },
                        done: false,
                    },
                );
            } else if !part.contains("B/s")
                && !part.starts_with("sending")
                && !part.starts_with("total")
            {
                // A filename line from -v output.
                current_file = part.to_string();
            }
        }
    }

    let status = child.wait().map_err(|e| AppError::Command(e.to_string()))?;
    if !status.success() {
        let mut err = String::new();
        if let Some(mut se) = child.stderr.take() {
            use std::io::Read;
            let _ = se.read_to_string(&mut err);
        }
        return Err(AppError::Command(if err.is_empty() {
            format!("rsync exited with {status}")
        } else {
            err.trim().to_string()
        }));
    }

    let _ = app.emit(
        event,
        UploadProgress {
            current_file: "done".into(),
            percent: 100.0,
            transferred_bytes: 0,
            total_bytes: 0,
            speed_bytes_per_sec: 0,
            eta_seconds: Some(0.0),
            done: true,
        },
    );
    Ok(())
}

fn parse_speed(s: &str) -> u64 {
    let num: f64 = s
        .trim_end_matches("B/s")
        .trim_end_matches(['k', 'K', 'm', 'M', 'g', 'G'])
        .parse()
        .unwrap_or(0.0);
    let mult = if s.contains('k') || s.contains('K') {
        1_024.0
    } else if s.contains('m') || s.contains('M') {
        1_048_576.0
    } else if s.contains('g') || s.contains('G') {
        1_073_741_824.0
    } else {
        1.0
    };
    (num * mult) as u64
}

fn ensure_trailing_slash(p: &str) -> String {
    if p.ends_with('/') {
        p.to_string()
    } else {
        format!("{p}/")
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_result_download_uses_only_whitelisted_include_patterns() {
        let args = download_rsync_args(&["reports".into(), "tables".into()]).unwrap();
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--include", "multiqc/***"]));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--include", "**/*.tsv"]));
        assert!(args.windows(2).any(|pair| pair == ["--exclude", "*"]));
        assert!(download_rsync_args(&["work/***".into()]).is_err());
    }
}
