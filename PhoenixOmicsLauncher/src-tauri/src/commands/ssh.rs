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

fn workspace_for(user_id: &str) -> Option<String> {
    valid_user_id(user_id).then(|| format!("/hpcfs/users/{user_id}/GingerIsland/projects"))
}

#[tauri::command]
pub fn list_ssh_aliases() -> AppResult<Vec<SshAlias>> {
    ssh::parse_ssh_config()
}

/// Test the configured alias as-is. The remote account is detected from Phoenix
/// instead of accepting a second, potentially conflicting user ID in the UI.
#[tauri::command]
pub fn test_ssh_connection(alias: String) -> AppResult<SshConnectionStatus> {
    let start = Instant::now();
    match ssh::run_ssh(&alias, "id -un") {
        Ok(user_id) => match workspace_for(&user_id) {
            Some(hpc_workspace_dir) => Ok(SshConnectionStatus {
                ok: true,
                alias,
                user_id: Some(user_id),
                hpc_workspace_dir: Some(hpc_workspace_dir),
                message: "Connection successful. Phoenix account detected from the SSH alias."
                    .into(),
                latency_ms: Some(start.elapsed().as_millis() as u64),
            }),
            None => Ok(SshConnectionStatus {
                ok: false,
                alias,
                user_id: None,
                hpc_workspace_dir: None,
                message: "Phoenix returned an unsupported account name.".into(),
                latency_ms: None,
            }),
        },
        Err(e) => Ok(SshConnectionStatus {
            ok: false,
            alias,
            user_id: None,
            hpc_workspace_dir: None,
            message: e.to_string(),
            latency_ms: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::workspace_for;

    #[test]
    fn builds_the_hpc_workspace_from_the_detected_account() {
        assert_eq!(
            workspace_for("a1659073").as_deref(),
            Some("/hpcfs/users/a1659073/GingerIsland/projects")
        );
    }

    #[test]
    fn rejects_an_invalid_remote_account_name() {
        assert_eq!(workspace_for("account with spaces"), None);
    }
}
