//! SSH helpers shared by every remote command. Uses the system `ssh`/`rsync`
//! binaries so the user's existing config, keys and jump hosts "just work".

use crate::error::{AppError, AppResult};
use crate::models::SshAlias;
use std::io::Write;
use std::process::{Command, Stdio};

/// Read ~/.ssh/config and return the defined `Host` aliases (wildcards skipped).
pub fn parse_ssh_config() -> AppResult<Vec<SshAlias>> {
    let home = dirs::home_dir().ok_or_else(|| AppError::msg("could not resolve home directory"))?;
    let path = home.join(".ssh").join("config");
    if !path.exists() {
        return Ok(vec![]);
    }
    let text = std::fs::read_to_string(&path)?;

    let mut aliases: Vec<SshAlias> = Vec::new();
    let mut current: Option<SshAlias> = None;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = match line.split_once(char::is_whitespace) {
            Some((k, v)) => (k.to_lowercase(), v.trim().to_string()),
            None => continue,
        };
        match key.as_str() {
            "host" => {
                if let Some(a) = current.take() {
                    aliases.push(a);
                }
                // A Host line can list several patterns; take the first concrete one.
                let name = value.split_whitespace().next().unwrap_or("").to_string();
                if name.is_empty() || name.contains('*') || name.contains('?') {
                    current = None;
                } else {
                    current = Some(SshAlias {
                        alias: name,
                        hostname: None,
                        user: None,
                        port: None,
                    });
                }
            }
            "hostname" => {
                if let Some(a) = current.as_mut() {
                    a.hostname = Some(value);
                }
            }
            "user" => {
                if let Some(a) = current.as_mut() {
                    a.user = Some(value);
                }
            }
            "port" => {
                if let Some(a) = current.as_mut() {
                    a.port = value.parse().ok();
                }
            }
            _ => {}
        }
    }
    if let Some(a) = current.take() {
        aliases.push(a);
    }
    Ok(aliases)
}

/// Run `ssh <alias> <remote_cmd>` and capture stdout. Non-zero exit -> Err.
pub fn run_ssh(alias: &str, remote_cmd: &str) -> AppResult<String> {
    run_ssh_with_user(alias, None, remote_cmd)
}

/// Run an SSH command while explicitly selecting the Phoenix user ID.
pub fn run_ssh_as(alias: &str, user: &str, remote_cmd: &str) -> AppResult<String> {
    run_ssh_with_user(alias, Some(user), remote_cmd)
}

/// Run a remote command with content supplied safely through SSH stdin.
pub fn run_ssh_with_stdin(alias: &str, remote_cmd: &str, input: &str) -> AppResult<String> {
    let mut command = ssh_command(alias, None, remote_cmd);
    command.stdin(Stdio::piped());
    let mut child = command.spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes())?;
    }
    finish_ssh(alias, child.wait_with_output()?)
}

fn run_ssh_with_user(alias: &str, user: Option<&str>, remote_cmd: &str) -> AppResult<String> {
    finish_ssh(alias, ssh_command(alias, user, remote_cmd).output()?)
}

fn ssh_command(alias: &str, user: Option<&str>, remote_cmd: &str) -> Command {
    let mut command = Command::new("ssh");
    command.args([
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=15",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "RequestTTY=no",
        "-o",
        "RemoteCommand=none",
    ]);
    if let Some(user) = user {
        command.args(["-l", user]);
    }
    command.args([alias, remote_cmd]);
    command
}

fn finish_ssh(alias: &str, out: std::process::Output) -> AppResult<String> {
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(AppError::Command(if err.is_empty() {
            format!("ssh {alias} exited with {}", out.status)
        } else {
            err
        }))
    }
}
