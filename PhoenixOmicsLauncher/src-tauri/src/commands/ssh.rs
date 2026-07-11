use crate::error::AppResult;
use crate::models::{SshAlias, SshConnectionStatus};
use crate::ssh;
use std::time::Instant;

fn valid_user_id(user_id: &str) -> bool {
    !user_id.is_empty()
        && user_id.len() <= 32
        && user_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[tauri::command]
pub fn list_ssh_aliases() -> AppResult<Vec<SshAlias>> {
    ssh::parse_ssh_config()
}

/// Determine the remote working directory by running `ssh <alias> "pwd"`.
#[tauri::command]
pub fn remote_working_dir(alias: String) -> AppResult<Option<String>> {
    match ssh::run_ssh(&alias, "pwd") {
        Ok(dir) if !dir.is_empty() => Ok(Some(dir)),
        Ok(_) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Test connectivity and capture the remote pwd + latency in one shot.
#[tauri::command]
pub fn test_ssh_connection(alias: String, user_id: String) -> AppResult<SshConnectionStatus> {
    if !valid_user_id(&user_id) {
        return Err(crate::error::AppError::Command(
            "Phoenix user ID contains unsupported characters".into(),
        ));
    }
    let start = Instant::now();
    match ssh::run_ssh_as(&alias, &user_id, "pwd") {
        Ok(dir) => Ok(SshConnectionStatus {
            ok: true,
            alias,
            remote_working_dir: if dir.is_empty() { None } else { Some(dir) },
            message: "Connection successful.".into(),
            latency_ms: Some(start.elapsed().as_millis() as u64),
        }),
        Err(e) => Ok(SshConnectionStatus {
            ok: false,
            alias,
            remote_working_dir: None,
            message: e.to_string(),
            latency_ms: None,
        }),
    }
}

/// Create the Ginger Island HPC workspace if needed.
#[tauri::command]
pub fn ensure_hpc_workspace(alias: String, user_id: String) -> AppResult<String> {
    if !valid_user_id(&user_id) {
        return Err(crate::error::AppError::Command(
            "Phoenix user ID contains unsupported characters".into(),
        ));
    }
    let workspace = format!("/hpcfs/users/{user_id}/GingerIsland");
    let cmd = format!(
        "mkdir -p {0}/projects {0}/references {0}/logs && test -w {0}/projects && printf '%s' {0}/projects",
        workspace
    );
    ssh::run_ssh_as(&alias, &user_id, &cmd)
}
