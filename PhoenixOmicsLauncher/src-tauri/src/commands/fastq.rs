use crate::error::{AppError, AppResult};
use crate::models::{FastqSample, FastqScanResult, InputFileCheck, ReferenceAnnotationValidation};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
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
    let mut r2_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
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
            r2_map.entry(sample).or_default().push(name.clone());
        } else {
            warnings.push(format!("Unrecognised FASTQ naming (skipped): {name}"));
        }
    }

    let mut samples: Vec<FastqSample> = Vec::new();
    let mut missing_mates: Vec<String> = Vec::new();
    let mut duplicates: Vec<String> = Vec::new();

    for (sample, r1s) in &r1_map {
        let r2s = r2_map.get(sample).cloned().unwrap_or_default();
        if r1s.len() > 1 || r2s.len() > 1 {
            duplicates.push(sample.clone());
            if r1s.len() > 1 {
                warnings.push(format!(
                    "Sample '{sample}' has {} R1 files (multi-lane or duplicate): {}",
                    r1s.len(),
                    r1s.join(", ")
                ));
            }
            if r2s.len() > 1 {
                warnings.push(format!(
                    "Sample '{sample}' has {} R2 files (multi-lane or duplicate): {}",
                    r2s.len(),
                    r2s.join(", ")
                ));
            }
        }
        let r1 = r1s[0].clone();
        match r2s.first() {
            Some(r2) => samples.push(FastqSample {
                sample: sample.clone(),
                fastq1: r1,
                fastq2: Some(r2.to_string()),
                fastq1_bytes: file_size(dir, &r1s[0]),
                fastq2_bytes: file_size(dir, r2),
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
                    fastq1_bytes: file_size(dir, &r1s[0]),
                    fastq2_bytes: None,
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
    for (sample, r2s) in &r2_map {
        if !r1_map.contains_key(sample) {
            for r2 in r2s {
                missing_mates.push(r2.clone());
                warnings.push(format!("R2 without R1 mate: {r2}"));
            }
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

    let detected_reference = detect_file(&file_paths, &[".fa", ".fasta", ".fa.gz", ".fasta.gz"]);
    let detected_annotation = detect_file(
        &file_paths,
        &[".gtf", ".gff", ".gff3", ".gtf.gz", ".gff.gz", ".gff3.gz"],
    );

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
        detected_reference: detected_reference.clone(),
        detected_annotation: detected_annotation.clone(),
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
        input_file_validation: validate_reference_annotation_paths(
            detected_reference.as_deref(),
            detected_annotation.as_deref(),
        ),
    })
}

fn file_size(root: &Path, relative: &str) -> Option<u64> {
    std::fs::metadata(root.join(relative)).ok().map(|metadata| metadata.len())
}

/// Validate the selected FASTA and GTF/GFF3 without loading the full genome.
/// The first 10,000 non-empty records are enough to check structure and contig overlap.
#[tauri::command]
pub fn validate_reference_annotation(
    reference: String,
    annotation: String,
) -> ReferenceAnnotationValidation {
    validate_reference_annotation_paths(Some(&reference), Some(&annotation))
}

fn validate_reference_annotation_paths(
    reference: Option<&str>,
    annotation: Option<&str>,
) -> ReferenceAnnotationValidation {
    let (reference_check, fasta_contigs) = inspect_fasta(reference);
    let (annotation_check, annotation_contigs) = inspect_annotation(annotation);
    let compatible = if reference_check.state == "valid" && annotation_check.state == "valid" {
        let shared = fasta_contigs.intersection(&annotation_contigs).count();
        if shared > 0 {
            InputFileCheck {
                state: "valid".into(),
                message: format!("{shared} shared contig names found."),
                records: Some(shared),
            }
        } else {
            InputFileCheck {
                state: "invalid".into(),
                message: "No annotation contig names match the reference FASTA.".into(),
                records: Some(0),
            }
        }
    } else {
        InputFileCheck {
            state: "unchecked".into(),
            message: "Checked after both reference and annotation are valid.".into(),
            records: None,
        }
    };

    ReferenceAnnotationValidation {
        reference: reference_check,
        annotation: annotation_check,
        compatible,
    }
}

fn inspect_fasta(path: Option<&str>) -> (InputFileCheck, BTreeSet<String>) {
    let Some(path) = path.filter(|value| !value.trim().is_empty()) else {
        return (missing_check("Choose a reference FASTA."), BTreeSet::new());
    };
    if compressed(path) {
        return (
            InputFileCheck {
                state: "unchecked".into(),
                message: "Compressed FASTA selected; inspect after decompression.".into(),
                records: None,
            },
            BTreeSet::new(),
        );
    }
    let lines = match read_lines(path) {
        Ok(lines) => lines,
        Err(message) => return (invalid_check(message), BTreeSet::new()),
    };
    let mut contigs = BTreeSet::new();
    let mut saw_header = false;
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !line.starts_with('>') && !saw_header {
            return (
                invalid_check("FASTA must begin each sequence with a > header."),
                BTreeSet::new(),
            );
        }
        if let Some(header) = line.strip_prefix('>') {
            saw_header = true;
            if let Some(name) = header
                .split_whitespace()
                .next()
                .filter(|name| !name.is_empty())
            {
                contigs.insert(name.to_string());
            }
        }
    }
    if !saw_header || contigs.is_empty() {
        return (
            invalid_check("No FASTA sequence headers found."),
            BTreeSet::new(),
        );
    }
    (
        InputFileCheck {
            state: "valid".into(),
            message: format!("{} FASTA contig headers checked.", contigs.len()),
            records: Some(contigs.len()),
        },
        contigs,
    )
}

fn inspect_annotation(path: Option<&str>) -> (InputFileCheck, BTreeSet<String>) {
    let Some(path) = path.filter(|value| !value.trim().is_empty()) else {
        return (
            missing_check("Choose an annotation GTF or GFF3."),
            BTreeSet::new(),
        );
    };
    if compressed(path) {
        return (
            InputFileCheck {
                state: "unchecked".into(),
                message: "Compressed annotation selected; inspect after decompression.".into(),
                records: None,
            },
            BTreeSet::new(),
        );
    }
    let lines = match read_lines(path) {
        Ok(lines) => lines,
        Err(message) => return (invalid_check(message), BTreeSet::new()),
    };
    let mut contigs = BTreeSet::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 9 || fields[0].is_empty() {
            return (
                invalid_check("Annotation data lines must contain 9 tab-separated columns."),
                BTreeSet::new(),
            );
        }
        contigs.insert(fields[0].to_string());
    }
    if contigs.is_empty() {
        return (
            invalid_check("No GTF/GFF3 data lines found."),
            BTreeSet::new(),
        );
    }
    (
        InputFileCheck {
            state: "valid".into(),
            message: format!("{} annotation contig names checked.", contigs.len()),
            records: Some(contigs.len()),
        },
        contigs,
    )
}

fn read_lines(path: &str) -> Result<Vec<String>, String> {
    let file =
        File::open(path).map_err(|error| format!("Could not read selected file: {error}"))?;
    BufReader::new(file)
        .lines()
        .take(10_000)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read selected file: {error}"))
}

fn compressed(path: &str) -> bool {
    path.to_lowercase().ends_with(".gz")
}

fn missing_check(message: &str) -> InputFileCheck {
    InputFileCheck {
        state: "missing".into(),
        message: message.into(),
        records: None,
    }
}

fn invalid_check(message: impl Into<String>) -> InputFileCheck {
    InputFileCheck {
        state: "invalid".into(),
        message: message.into(),
        records: None,
    }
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

#[cfg(test)]
mod tests {
    use super::{scan_fastq, validate_reference_annotation};
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_dir(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ginger-island-fastq-{label}-{nonce}"));
        fs::create_dir_all(&dir).expect("create fixture folder");
        dir
    }

    fn add(dir: &PathBuf, name: &str) {
        fs::write(dir.join(name), b"@read\nACGT\n+\n!!!!\n").expect("write fixture FASTQ");
    }

    #[test]
    fn detects_each_complete_pair_as_one_sample() {
        let dir = fixture_dir("complete-pairs");
        for sample in [
            "OatToy_Bilby_rep1",
            "OatToy_Bilby_rep2",
            "OatToy_Bannister_rep1",
            "OatToy_Bannister_rep2",
        ] {
            add(&dir, &format!("{sample}_R1.fastq.gz"));
            add(&dir, &format!("{sample}_R2.fastq.gz"));
        }

        let scan = scan_fastq(dir.to_string_lossy().to_string()).expect("scan fixture");
        assert_eq!(scan.samples.len(), 4);
        assert_eq!(scan.fastq_files.len(), 8);
        assert!(scan.samples.iter().all(|sample| sample.paired));
        assert!(scan.duplicates.is_empty());
        assert!(scan.missing_mates.is_empty());
        fs::remove_dir_all(dir).expect("remove fixture folder");
    }

    #[test]
    fn flags_duplicate_r2_files_instead_of_silently_overwriting_one() {
        let dir = fixture_dir("duplicate-r2");
        add(&dir, "OatToy_R1.fastq.gz");
        add(&dir, "OatToy_R2.fastq.gz");
        add(&dir, "OatToy_R2.extra.fastq.gz");

        let scan = scan_fastq(dir.to_string_lossy().to_string()).expect("scan fixture");
        assert_eq!(scan.samples.len(), 1);
        assert_eq!(scan.duplicates, vec!["OatToy"]);
        assert!(scan
            .warnings
            .iter()
            .any(|warning| warning.contains("2 R2 files")));
        fs::remove_dir_all(dir).expect("remove fixture folder");
    }

    #[test]
    fn flags_an_unpaired_fastq_file() {
        let dir = fixture_dir("missing-mate");
        add(&dir, "OatToy_R1.fastq.gz");

        let scan = scan_fastq(dir.to_string_lossy().to_string()).expect("scan fixture");
        assert_eq!(scan.samples.len(), 1);
        assert!(!scan.samples[0].paired);
        assert_eq!(scan.missing_mates, vec!["OatToy_R1.fastq.gz"]);
        fs::remove_dir_all(dir).expect("remove fixture folder");
    }

    #[test]
    fn validates_fasta_gtf_structure_and_shared_contigs() {
        let dir = fixture_dir("reference-annotation");
        let fasta = dir.join("oat.fa");
        let gtf = dir.join("oat.gtf");
        fs::write(&fasta, ">chr1\nACGT\n>chr2\nACGT\n").expect("write FASTA");
        fs::write(&gtf, "chr1\ttest\tgene\t1\t4\t.\t+\t.\tgene_id \"g1\";\n").expect("write GTF");

        let validation = validate_reference_annotation(
            fasta.to_string_lossy().to_string(),
            gtf.to_string_lossy().to_string(),
        );
        assert_eq!(validation.reference.state, "valid");
        assert_eq!(validation.annotation.state, "valid");
        assert_eq!(validation.compatible.state, "valid");
        assert_eq!(validation.compatible.records, Some(1));
        fs::remove_dir_all(dir).expect("remove fixture folder");
    }
}
