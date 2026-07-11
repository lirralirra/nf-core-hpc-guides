use crate::error::{AppError, AppResult};
use serde_json::Value;
use std::fs;
use std::path::Path;

const MANIFEST_NAME: &str = "ginger-island.json";

#[tauri::command]
pub fn save_project_manifest(project_dir: String, manifest: Value) -> AppResult<()> {
    let dir = Path::new(&project_dir);
    if !dir.is_dir() {
        return Err(AppError::msg(format!(
            "Project folder not found: {project_dir}"
        )));
    }
    let contents = serde_json::to_string_pretty(&manifest)
        .map_err(|error| AppError::msg(format!("Could not encode project manifest: {error}")))?;
    fs::write(dir.join(MANIFEST_NAME), format!("{contents}\n"))?;
    Ok(())
}

#[tauri::command]
pub fn load_project_manifest(project_dir: String) -> AppResult<Value> {
    let path = Path::new(&project_dir).join(MANIFEST_NAME);
    if !path.is_file() {
        return Err(AppError::msg("This is not a Ginger Island project. Choose a folder containing ginger-island.json, or use New Project for an inputs folder."));
    }
    let contents = fs::read_to_string(path)?;
    serde_json::from_str(&contents)
        .map_err(|error| AppError::msg(format!("Invalid ginger-island.json: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_round_trip() {
        let dir =
            std::env::temp_dir().join(format!("ginger-island-manifest-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let value = serde_json::json!({"version": 1, "project": {"id": "project_test"}});
        save_project_manifest(dir.to_string_lossy().to_string(), value.clone()).unwrap();
        assert_eq!(
            load_project_manifest(dir.to_string_lossy().to_string()).unwrap(),
            value
        );
        let _ = fs::remove_dir_all(dir);
    }
}
