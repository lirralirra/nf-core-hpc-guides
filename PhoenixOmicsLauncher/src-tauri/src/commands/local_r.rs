use crate::error::{AppError, AppResult};
use std::path::Path;
use std::process::Command;

/// Run the generated reporting R script locally after results are downloaded.
#[tauri::command]
pub fn run_local_r(
    script_path: String,
    results_dir: String,
    output_path: String,
) -> AppResult<String> {
    if !Path::new(&script_path).is_file() {
        return Err(AppError::Command("local R script was not found".into()));
    }
    if !Path::new(&results_dir).is_dir() {
        return Err(AppError::Command(
            "download results before running R".into(),
        ));
    }
    let output = Command::new("Rscript")
        .args([script_path, results_dir, output_path])
        .output()
        .map_err(|e| AppError::Command(format!("could not start Rscript: {e}")))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(AppError::Command(if error.is_empty() {
            "local R script failed".into()
        } else {
            error
        }))
    }
}
