use crate::error::{AppError, AppResult};
use crate::models::{ProjectCheckItem, ProjectCheckResult, ProjectFix};
use crate::ssh;

#[tauri::command]
pub fn check_project(alias: String, remote_project_dir: String) -> AppResult<ProjectCheckResult> {
    validate_project_dir(&remote_project_dir)?;
    let dir = shell_quote(&remote_project_dir);
    let required = [
        "configs/params.yaml",
        "nextflow.config",
        "run.sh",
        "submit.sbatch",
        "scripts/pilot_run.sh",
        "input/samplesheet.csv",
    ];
    let mut checks = Vec::new();
    let mut blocked = false;
    for path in required {
        let found = ssh::run_ssh(
            &alias,
            &format!(
                "cd {dir} && test -s {} && echo yes || echo no",
                shell_quote(path)
            ),
        )?
        .trim()
            == "yes";
        checks.push(ProjectCheckItem {
            name: path.into(),
            state: if found { "passed" } else { "failed" }.into(),
            message: if found { "Found" } else { "Missing or empty" }.into(),
        });
        blocked |= !found;
    }
    let mut missing_dirs = Vec::new();
    for path in ["logs", "reports", "work", "results"] {
        let found = ssh::run_ssh(
            &alias,
            &format!(
                "cd {dir} && test -d {} && echo yes || echo no",
                shell_quote(path)
            ),
        )?
        .trim()
            == "yes";
        checks.push(ProjectCheckItem {
            name: path.into(),
            state: if found { "passed" } else { "warning" }.into(),
            message: if found {
                "Ready"
            } else {
                "Will be created before running"
            }
            .into(),
        });
        if !found {
            missing_dirs.push(path);
        }
    }
    let fixes = if missing_dirs.is_empty() {
        vec![]
    } else {
        vec![ProjectFix {
            id: "runtime_dirs".into(),
            label: "Create missing run folders".into(),
        }]
    };
    let state = if blocked {
        "blocked"
    } else if fixes.is_empty() {
        "passed"
    } else {
        "needs_fix"
    };
    Ok(ProjectCheckResult {
        state: state.into(),
        message: match state {
            "passed" => "Project check passed",
            "needs_fix" => "Known run folders can be prepared",
            _ => "Required project files are missing",
        }
        .into(),
        checks,
        fixes,
    })
}

#[tauri::command]
pub fn apply_project_fixes(
    alias: String,
    remote_project_dir: String,
    fix_ids: Vec<String>,
) -> AppResult<ProjectCheckResult> {
    validate_project_dir(&remote_project_dir)?;
    if fix_ids.iter().any(|id| id != "runtime_dirs") {
        return Err(AppError::Command("unsupported project fix".into()));
    }
    if fix_ids.iter().any(|id| id == "runtime_dirs") {
        ssh::run_ssh(
            &alias,
            &format!(
                "cd {} && mkdir -p logs reports work results",
                shell_quote(&remote_project_dir)
            ),
        )?;
    }
    check_project(alias, remote_project_dir)
}

fn validate_project_dir(path: &str) -> AppResult<()> {
    if !path.starts_with("/hpcfs/users/")
        || path.contains("/../")
        || path.ends_with("/..")
        || path.contains('\0')
    {
        return Err(AppError::Command(
            "project operation is outside the confirmed /hpcfs run folder".into(),
        ));
    }
    Ok(())
}
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}
