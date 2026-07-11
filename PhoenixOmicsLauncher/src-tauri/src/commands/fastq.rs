use crate::error::{AppError, AppResult};
use crate::models::{FastqSample, FastqScanResult};
use regex::Regex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Scan a folder for FASTQ files, pair R1/R2, and flag problems.
/// Supports: sample_R1.fastq.gz, sample_R2.fastq.gz, sample_1.fq.gz,
/// sample_2.fq.gz, sample.L001.R1.fastq.gz, and .fastq/.fq variants.
#[tauri::command]
pub fn scan_fastq(folder: String) -> AppResult<FastqScanResult> {
    let dir = Path::new(&folder);
    if !dir.is_dir() {
        return Err(AppError::msg(format!("FASTQ folder not found: {folder}")));
    }

    let ext_re = Regex::new(r"(?i)\.(fastq|fq)(\.gz)?$").unwrap();
    // Capture: sample base, read number (1/2), from common conventions.
    let r1_re = Regex::new(r"(?i)^(?P<s>.+?)([._]R1|_1)([._].*)?\.(fastq|fq)(\.gz)?$").unwrap();
    let r2_re = Regex::new(r"(?i)^(?P<s>.+?)([._]R2|_2)([._].*)?\.(fastq|fq)(\.gz)?$").unwrap();
    let lane_re = Regex::new(r"(?i)[._](L\d{3})$").unwrap();

    let mut r1_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut r2_map: BTreeMap<String, String> = BTreeMap::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut convention: Option<String> = None;

    let mut file_paths = Vec::new();
    collect_files(dir, &mut file_paths)?;
    let mut entries: Vec<String> = file_paths
        .iter()
        .filter(|p| {
            p.file_name()
                .map(|n| ext_re.is_match(&n.to_string_lossy()))
                .unwrap_or(false)
        })
        .filter_map(|p| {
            p.strip_prefix(dir)
                .ok()
                .map(|r| r.to_string_lossy().to_string())
        })
        .collect();
    entries.sort();

    let clean = |s: &str| {
        lane_re
            .replace(s, "")
            .trim_end_matches(['.', '_'])
            .to_string()
    };

    for name in &entries {
        let base = Path::new(name)
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        if let Some(c) = r1_re.captures(&base) {
            let sample = clean(&c["s"]);
            r1_map.entry(sample).or_default().push(name.clone());
            if convention.is_none() {
                convention = Some(detect_convention(&base));
            }
        } else if let Some(c) = r2_re.captures(&base) {
            let sample = clean(&c["s"]);
            r2_map.insert(sample, name.clone());
        } else {
            warnings.push(format!("Unrecognised FASTQ naming (skipped): {name}"));
        }
    }

    let mut samples: Vec<FastqSample> = Vec::new();
    let mut missing_mates: Vec<String> = Vec::new();
    let mut duplicates: Vec<String> = Vec::new();

    for (sample, r1s) in &r1_map {
        if r1s.len() > 1 {
            duplicates.push(sample.clone());
            warnings.push(format!(
                "Sample '{sample}' has {} R1 files (multi-lane or duplicate): {}",
                r1s.len(),
                r1s.join(", ")
            ));
        }
        let r1 = r1s[0].clone();
        match r2_map.get(sample) {
            Some(r2) => samples.push(FastqSample {
                sample: sample.clone(),
                fastq1: r1,
                fastq2: Some(r2.clone()),
                paired: true,
                strandedness: "auto".into(),
                group: None,
                replicate: None,
                control: None,
            }),
            None => {
                missing_mates.push(r1.clone());
                samples.push(FastqSample {
                    sample: sample.clone(),
                    fastq1: r1,
                    fastq2: None,
                    paired: false,
                    strandedness: "auto".into(),
                    group: None,
                    replicate: None,
                    control: None,
                });
            }
        }
    }

    // R2 files that never matched an R1.
    for (sample, r2) in &r2_map {
        if !r1_map.contains_key(sample) {
            missing_mates.push(r2.clone());
            warnings.push(format!("R2 without R1 mate: {r2}"));
        }
    }

    if !entries.iter().any(|n| n.to_lowercase().ends_with(".gz")) && !entries.is_empty() {
        warnings
            .push("Uncompressed FASTQ detected — nf-core expects gzipped .fastq.gz/.fq.gz.".into());
    }
    if samples.is_empty() {
        return Err(AppError::msg(
            "No FASTQ samples found. Checked R1/R2 and _1/_2 naming.",
        ));
    }

    Ok(FastqScanResult {
        folder,
        samples,
        fastq_files: file_paths
            .iter()
            .filter(|p| {
                p.file_name()
                    .map(|n| ext_re.is_match(&n.to_string_lossy()))
                    .unwrap_or(false)
            })
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        detected_reference: detect_file(&file_paths, &[".fa", ".fasta", ".fa.gz", ".fasta.gz"]),
        detected_annotation: detect_file(
            &file_paths,
            &[".gtf", ".gff", ".gff3", ".gtf.gz", ".gff.gz", ".gff3.gz"],
        ),
        existing_samplesheet: detect_named_file(
            &file_paths,
            &["samplesheet.csv", "sample_sheet.csv"],
        ),
        detected_reports: file_paths
            .iter()
            .filter(|p| p.to_string_lossy().to_lowercase().contains("report"))
            .map(|p| p.to_string_lossy().to_string())
            .take(20)
            .collect(),
        detected_logs: file_paths
            .iter()
            .filter(|p| {
                p.extension()
                    .map(|e| e == "log" || e == "out" || e == "err")
                    .unwrap_or(false)
            })
            .map(|p| p.to_string_lossy().to_string())
            .take(20)
            .collect(),
        warnings,
        missing_mates,
        duplicates,
        detected_convention: convention,
    })
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> AppResult<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn detect_named_file(paths: &[PathBuf], names: &[&str]) -> Option<String> {
    paths
        .iter()
        .find(|p| {
            p.file_name()
                .map(|n| {
                    names
                        .iter()
                        .any(|wanted| n.to_string_lossy().eq_ignore_ascii_case(wanted))
                })
                .unwrap_or(false)
        })
        .map(|p| p.to_string_lossy().to_string())
}

fn detect_file(paths: &[PathBuf], extensions: &[&str]) -> Option<String> {
    let mut candidates: Vec<&PathBuf> = paths
        .iter()
        .filter(|p| {
            let lower = p.to_string_lossy().to_lowercase();
            extensions.iter().any(|ext| lower.ends_with(ext))
        })
        .collect();
    candidates.sort_by_key(|p| {
        let lower = p.to_string_lossy().to_lowercase();
        let preferred =
            lower.contains("reference") || lower.contains("genome") || lower.contains("annotation");
        (!preferred, lower.len())
    });
    candidates.first().map(|p| p.to_string_lossy().to_string())
}

fn detect_convention(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.contains(".l0") && lower.contains("_r1") {
        "sample.L001.R1.fastq.gz".into()
    } else if lower.contains("_r1") {
        "sample_R1.fastq.gz".into()
    } else if lower.contains("_1.fq") {
        "sample_1.fq.gz".into()
    } else {
        "sample_1.fastq.gz".into()
    }
}
