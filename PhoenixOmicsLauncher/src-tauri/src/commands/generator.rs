use crate::error::{AppError, AppResult};
use crate::models::{
    FastqScanResult, GeneratedFile, PipelineSettings, Project, ProjectGenerationResult,
};
use crate::pipelines;
use crate::templates;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Generate the local project tree under `<output_dir>/<project_name>`.
#[tauri::command]
pub fn generate_project(
    mut project: Project,
    output_dir: String,
) -> AppResult<ProjectGenerationResult> {
    if project.pipeline == "cutandrun" && project.annotation_type != "gtf" {
        return Err(AppError::msg("nf-core/cutandrun requires a GTF annotation; convert GFF3 before creating the project."));
    }
    validate_project_fields(&project)?;
    let slug = slugify(&project.name);
    let root = expand_home_dir(&output_dir)?.join(&slug);
    if root.exists()
        && fs::read_dir(&root)?.next().is_some()
        && !root.join("ginger-island.json").is_file()
    {
        return Err(AppError::msg(format!(
            "Local project folder already contains files: {}. Open that project or choose a different project name.",
            root.display()
        )));
    }
    fs::create_dir_all(root.join("input"))?;
    fs::create_dir_all(root.join("configs"))?;
    fs::create_dir_all(root.join("logs"))?;
    fs::create_dir_all(root.join("scripts"))?;

    let mut files: Vec<GeneratedFile> = Vec::new();

    let scan = crate::commands::fastq::scan_fastq(project.local_fastq_folder.clone())
        .map_err(|e| AppError::msg(format!("could not scan FASTQ folder: {e}")))?;
    let file_validation = crate::commands::fastq::validate_reference_annotation(
        project.reference.clone(),
        project.annotation.clone(),
    );
    if file_validation.reference.state != "valid"
        || file_validation.annotation.state != "valid"
        || file_validation.compatible.state != "valid"
    {
        return Err(AppError::msg(format!(
            "Reference and annotation validation failed: {}; {}; {}",
            file_validation.reference.message,
            file_validation.annotation.message,
            file_validation.compatible.message
        )));
    }
    if let PipelineSettings::Cutandrun { cutandrun } = &mut project.settings {
        if cutandrun.peak_caller.contains("macs2") {
            let bases = crate::commands::fastq::fasta_assembly_size_path(&project.reference)?;
            cutandrun.effective_genome_size = Some(bases.to_string());
        }
    }
    link_project_inputs(&root, &project, &scan)?;
    let samplesheet = build_samplesheet(&project, &scan)?;
    write_file(&root, "input/samplesheet.csv", &samplesheet, &mut files)?;
    write_file(
        &root,
        "configs/params.yaml",
        &templates::params_yaml(&project),
        &mut files,
    )?;
    write_file(
        &root,
        "nextflow.config",
        &templates::nextflow_config(&project.pipeline),
        &mut files,
    )?;
    write_file(
        &root,
        "configs/attempt_overrides.config",
        "// Attempt-specific runtime overrides are recorded here.\n",
        &mut files,
    )?;
    write_file(
        &root,
        "submit.sbatch",
        &templates::submit_sbatch(&project),
        &mut files,
    )?;
    write_file(&root, "run.sh", &templates::run_sh(&project), &mut files)?;
    write_file(
        &root,
        "scripts/pilot_run.sh",
        &templates::pilot_run_sh(&project),
        &mut files,
    )?;
    write_file(
        &root,
        "scripts/make_report.R",
        &templates::make_report_r(),
        &mut files,
    )?;
    write_file(&root, "README.md", &templates::readme(&project), &mut files)?;

    // Make shell scripts executable on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for f in [
            "run.sh",
            "submit.sbatch",
            "scripts/pilot_run.sh",
            "scripts/make_report.R",
        ] {
            let p = root.join(f);
            if let Ok(meta) = fs::metadata(&p) {
                let mut perm = meta.permissions();
                perm.set_mode(0o755);
                let _ = fs::set_permissions(&p, perm);
            }
        }
    }

    Ok(ProjectGenerationResult {
        project_dir: root.to_string_lossy().to_string(),
        files,
    })
}

fn expand_home_dir(path: &str) -> AppResult<PathBuf> {
    if path == "~" || path.starts_with("~/") {
        let home =
            dirs::home_dir().ok_or_else(|| AppError::msg("could not resolve home directory"))?;
        return Ok(home.join(path.trim_start_matches('~').trim_start_matches('/')));
    }
    Ok(PathBuf::from(path))
}

fn build_samplesheet(project: &Project, scan: &FastqScanResult) -> AppResult<String> {
    if !scan.duplicates.is_empty() {
        return Err(AppError::msg(
            "Input validation found duplicate FASTQ sample IDs. Rename duplicate files or merge lanes before creating the project.",
        ));
    }
    if !scan.missing_mates.is_empty() {
        return Err(AppError::msg(
            "Input validation found FASTQ files without an R1/R2 mate. Add the missing mate or remove the incomplete file before creating the project.",
        ));
    }
    let samples = if project.sample_sheet.is_empty() {
        &scan.samples
    } else {
        &project.sample_sheet
    };
    validate_samplesheet(&project.settings, samples, scan)?;
    let mut out = String::new();
    match &project.settings {
        PipelineSettings::Rnaseq { rnaseq } => {
            out.push_str("sample,fastq_1,fastq_2,strandedness\n");
            for s in samples {
                let f1 = input_fastq_path(&s.fastq1);
                let f2 = s
                    .fastq2
                    .as_ref()
                    .map(|f| input_fastq_path(f))
                    .unwrap_or_default();
                let strandedness = if rnaseq.strandedness == "auto" {
                    &s.strandedness
                } else {
                    &rnaseq.strandedness
                };
                out.push_str(&format!(
                    "{},{},{},{}\n",
                    csv_field(&s.sample),
                    csv_field(&f1),
                    csv_field(&f2),
                    csv_field(strandedness)
                ));
            }
        }
        PipelineSettings::Cutandrun { cutandrun } => {
            // CUT&RUN uses experimental group/replicate and names an IgG group
            // in the `control` column. Defaults keep a freshly scanned sheet valid
            // while the editor makes the experimental design explicit.
            out.push_str("group,replicate,fastq_1,fastq_2,control\n");
            for s in samples {
                let f1 = input_fastq_path(&s.fastq1);
                let f2 = s
                    .fastq2
                    .as_ref()
                    .map(|f| input_fastq_path(f))
                    .unwrap_or_default();
                let group = s.group.as_deref().unwrap_or(&s.sample).trim();
                let replicate = s.replicate.as_deref().unwrap_or("1").trim();
                let control = s.control.as_deref().unwrap_or("").trim();
                out.push_str(&format!(
                    "{},{},{},{},{}\n",
                    csv_field(group),
                    csv_field(replicate),
                    csv_field(&f1),
                    csv_field(&f2),
                    csv_field(control)
                ));
            }
            if cutandrun.use_control
                && !samples.iter().any(|sample| {
                    sample
                        .control
                        .as_deref()
                        .is_some_and(|value| !value.trim().is_empty())
                })
            {
                return Err(AppError::msg("CUT&RUN is configured to use IgG controls, but no samplesheet row names a control group."));
            }
        }
    }
    Ok(out)
}

fn validate_samplesheet(
    settings: &PipelineSettings,
    samples: &[crate::models::FastqSample],
    scan: &FastqScanResult,
) -> AppResult<()> {
    if samples.is_empty() {
        return Err(AppError::msg("Samplesheet has no rows."));
    }
    let r1_files: HashSet<&str> = scan
        .samples
        .iter()
        .map(|sample| sample.fastq1.as_str())
        .collect();
    let r2_files: HashSet<&str> = scan
        .samples
        .iter()
        .filter_map(|sample| sample.fastq2.as_deref())
        .collect();
    let mut names = HashSet::new();
    let mut groups = HashSet::new();
    let mut group_replicates = HashSet::new();
    for sample in samples {
        if sample.sample.trim().is_empty() {
            return Err(AppError::msg("Samplesheet contains an empty sample name."));
        }
        if matches!(settings, PipelineSettings::Rnaseq { .. })
            && !names.insert(sample.sample.trim())
        {
            return Err(AppError::msg(format!(
                "Samplesheet has duplicate sample name: {}",
                sample.sample
            )));
        }
        if matches!(settings, PipelineSettings::Cutandrun { .. }) {
            let group = sample.group.as_deref().unwrap_or(&sample.sample).trim();
            let replicate = sample.replicate.as_deref().unwrap_or("1").trim();
            if group.is_empty() || group.contains(',') {
                return Err(AppError::msg(
                    "CUT&RUN group names must be non-empty and cannot contain commas.",
                ));
            }
            if replicate
                .parse::<u32>()
                .ok()
                .filter(|value| *value > 0)
                .is_none()
            {
                return Err(AppError::msg(format!(
                    "CUT&RUN replicate must be a positive integer for group {group}."
                )));
            }
            if !group_replicates.insert(format!("{group}\u{0}{replicate}")) {
                return Err(AppError::msg(format!(
                    "CUT&RUN samplesheet has duplicate group/replicate: {group}, {replicate}."
                )));
            }
            groups.insert(group.to_string());
        }
        if !r1_files.contains(sample.fastq1.as_str()) {
            return Err(AppError::msg(format!(
                "Samplesheet R1 is not in the scanned inputs: {}",
                sample.fastq1
            )));
        }
        if let Some(fastq2) = &sample.fastq2 {
            if fastq2 == &sample.fastq1 {
                return Err(AppError::msg(format!(
                    "Samplesheet R1 and R2 are the same file for {}",
                    sample.sample
                )));
            }
            if !r2_files.contains(fastq2.as_str()) {
                return Err(AppError::msg(format!(
                    "Samplesheet R2 is not in the scanned inputs: {fastq2}"
                )));
            }
        }
    }
    if matches!(settings, PipelineSettings::Cutandrun { .. }) {
        for sample in samples {
            let group = sample.group.as_deref().unwrap_or(&sample.sample).trim();
            if let Some(control) = sample
                .control
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                if !groups.contains(control) {
                    return Err(AppError::msg(format!(
                        "CUT&RUN control group {control} is not present in the samplesheet."
                    )));
                }
                if control == group {
                    return Err(AppError::msg(format!(
                        "CUT&RUN group {group} cannot use itself as its IgG control."
                    )));
                }
            }
        }
    }
    Ok(())
}

/// Keep the local workspace light: raw data stays in the selected Input folder.
/// rsync dereferences these links when publishing the workspace to Phoenix.
fn link_project_inputs(root: &Path, project: &Project, scan: &FastqScanResult) -> AppResult<()> {
    let source = Path::new(&project.local_fastq_folder);
    for sample in &scan.samples {
        link_fastq(source, &sample.fastq1, root)?;
        if let Some(f2) = &sample.fastq2 {
            link_fastq(source, f2, root)?;
        }
    }
    if let Some(reference) = (!project.reference.is_empty())
        .then_some(&project.reference)
        .or(scan.detected_reference.as_ref())
    {
        link_reference_or_annotation(reference, root.join("input/reference"))?;
    }
    if let Some(annotation) = (!project.annotation.is_empty())
        .then_some(&project.annotation)
        .or(scan.detected_annotation.as_ref())
    {
        link_reference_or_annotation(annotation, root.join("input/annotation"))?;
    }
    if let PipelineSettings::Cutandrun { cutandrun } = &project.settings {
        if cutandrun.normalisation_mode == "Spikein" {
            let spikein = cutandrun
                .spikein_fasta
                .as_deref()
                .filter(|path| !path.trim().is_empty())
                .ok_or_else(|| {
                    AppError::msg("CUT&RUN spike-in normalisation requires a local spike-in FASTA.")
                })?;
            link_reference_or_annotation(spikein, root.join("input/spikein"))?;
        }
        if let Some(blacklist) = cutandrun
            .blacklist
            .as_deref()
            .filter(|path| !path.trim().is_empty())
        {
            link_reference_or_annotation(blacklist, root.join("input/blacklist"))?;
        }
    }
    Ok(())
}

fn link_fastq(source: &Path, relative: &str, root: &Path) -> AppResult<()> {
    let from = source.join(relative);
    let to = root.join("input/fastq").join(relative);
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    link_or_copy(&from, &to)
}

fn link_reference_or_annotation(path: &str, dir: PathBuf) -> AppResult<()> {
    fs::create_dir_all(&dir)?;
    let source = Path::new(path);
    let target = dir.join(
        source
            .file_name()
            .ok_or_else(|| AppError::msg("invalid reference or annotation path"))?,
    );
    link_or_copy(source, &target)
}

fn link_or_copy(source: &Path, target: &Path) -> AppResult<()> {
    if target.exists() || target.is_symlink() {
        fs::remove_file(target)?;
    }
    let absolute_source = source.canonicalize()?;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(absolute_source, target)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        fs::copy(absolute_source, target)?;
        Ok(())
    }
}

fn input_fastq_path(relative: &str) -> String {
    format!("input/fastq/{}", relative.replace('\\', "/"))
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn validate_project_fields(project: &Project) -> AppResult<()> {
    if project.name.trim().is_empty() {
        return Err(AppError::msg("Project name is required."));
    }
    pipelines::pinned_pipeline(&project.pipeline, &project.pipeline_version)?;
    if !matches!(
        project.notification_mode.as_str(),
        "action_and_complete" | "action_only" | "complete_only" | "none"
    ) {
        return Err(AppError::msg("Notification preference is not valid."));
    }
    if let Some(email) = project
        .email
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let valid = !email.contains(['\n', '\r'])
            && email.len() <= 254
            && email.split_once('@').is_some_and(|(name, domain)| {
                !name.is_empty()
                    && domain.contains('.')
                    && email.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric()
                            || matches!(byte, b'@' | b'.' | b'_' | b'-' | b'+')
                    })
            });
        if !valid {
            return Err(AppError::msg("Notification email is not valid."));
        }
    }
    if project.notification_mode != "none"
        && project
            .email
            .as_deref()
            .map_or(true, |value| value.trim().is_empty())
    {
        return Err(AppError::msg(
            "Notification email is required unless notifications are disabled.",
        ));
    }
    Ok(())
}

fn write_file(
    root: &Path,
    rel: &str,
    contents: &str,
    files: &mut Vec<GeneratedFile>,
) -> AppResult<()> {
    let path: PathBuf = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, contents)?;
    files.push(GeneratedFile {
        name: Path::new(rel)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string(),
        relative_path: rel.to_string(),
        bytes: contents.len() as u64,
    });
    Ok(())
}

fn slugify(name: &str) -> String {
    let s: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    let s = s.trim_matches('_').to_string();
    let collapsed = s
        .split('_')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    if collapsed.is_empty() {
        "project".into()
    } else {
        collapsed.chars().take(64).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FastqSample;

    fn scan() -> FastqScanResult {
        FastqScanResult {
            folder: "/tmp/inputs".into(),
            samples: vec![FastqSample {
                sample: "original".into(),
                fastq1: "original_R1.fastq.gz".into(),
                fastq2: Some("original_R2.fastq.gz".into()),
                fastq1_bytes: Some(10),
                fastq2_bytes: Some(10),
                paired: true,
                strandedness: "auto".into(),
                group: None,
                replicate: None,
                control: None,
            }],
            fastq_files: vec![],
            detected_reference: None,
            detected_annotation: None,
            existing_samplesheet: None,
            detected_reports: vec![],
            detected_logs: vec![],
            warnings: vec![],
            missing_mates: vec![],
            duplicates: vec![],
            detected_convention: None,
            input_file_validation: crate::models::ReferenceAnnotationValidation {
                reference: crate::models::InputFileCheck {
                    state: "valid".into(),
                    message: "test".into(),
                    records: Some(1),
                },
                annotation: crate::models::InputFileCheck {
                    state: "valid".into(),
                    message: "test".into(),
                    records: Some(1),
                },
                compatible: crate::models::InputFileCheck {
                    state: "valid".into(),
                    message: "test".into(),
                    records: Some(1),
                },
            },
        }
    }

    #[test]
    fn accepts_a_renamed_confirmed_samplesheet_row() {
        let manual = vec![FastqSample {
            sample: "treated_rep1".into(),
            fastq1: "original_R1.fastq.gz".into(),
            fastq2: Some("original_R2.fastq.gz".into()),
            fastq1_bytes: Some(10),
            fastq2_bytes: Some(10),
            paired: true,
            strandedness: "forward".into(),
            group: None,
            replicate: None,
            control: None,
        }];
        assert!(validate_samplesheet(
            &PipelineSettings::Rnaseq {
                rnaseq: crate::models::RnaseqSettings {
                    run_mode: "salmon".into(),
                    strandedness: "auto".into(),
                    gc_bias: false,
                    save_bam: false,
                    save_reference: false,
                    trimmer: "fastp".into()
                }
            },
            &manual,
            &scan()
        )
        .is_ok());
    }

    #[test]
    fn rejects_files_outside_the_scanned_inputs() {
        let manual = vec![FastqSample {
            sample: "sample_1".into(),
            fastq1: "other_R1.fastq.gz".into(),
            fastq2: None,
            fastq1_bytes: Some(10),
            fastq2_bytes: None,
            paired: false,
            strandedness: "auto".into(),
            group: None,
            replicate: None,
            control: None,
        }];
        assert!(validate_samplesheet(
            &PipelineSettings::Rnaseq {
                rnaseq: crate::models::RnaseqSettings {
                    run_mode: "salmon".into(),
                    strandedness: "auto".into(),
                    gc_bias: false,
                    save_bam: false,
                    save_reference: false,
                    trimmer: "fastp".into()
                }
            },
            &manual,
            &scan()
        )
        .is_err());
    }
}
