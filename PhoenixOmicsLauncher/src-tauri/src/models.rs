//! Serde models mirroring the TypeScript interfaces in `src/lib/types`.
//! `rename_all = "camelCase"` keeps the JSON contract identical on both sides.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastqSample {
    pub sample: String,
    pub fastq1: String,
    pub fastq2: Option<String>,
    pub paired: bool,
    pub strandedness: String,
    pub group: Option<String>,
    pub replicate: Option<String>,
    pub control: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastqScanResult {
    pub folder: String,
    pub samples: Vec<FastqSample>,
    pub fastq_files: Vec<String>,
    pub detected_reference: Option<String>,
    pub detected_annotation: Option<String>,
    pub existing_samplesheet: Option<String>,
    pub detected_reports: Vec<String>,
    pub detected_logs: Vec<String>,
    pub warnings: Vec<String>,
    pub missing_mates: Vec<String>,
    pub duplicates: Vec<String>,
    pub detected_convention: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshAlias {
    pub alias: String,
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub port: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshConnectionStatus {
    pub ok: bool,
    pub alias: String,
    pub remote_working_dir: Option<String>,
    pub message: String,
    pub latency_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RnaseqSettings {
    pub run_mode: String,
    pub strandedness: String,
    pub gc_bias: bool,
    pub save_bam: bool,
    pub save_reference: bool,
    pub trimmer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CutAndRunSettings {
    pub peak_caller: String,
    pub normalisation_mode: String,
    pub use_control: bool,
    pub blacklist: Option<String>,
    pub effective_genome_size: Option<String>,
    pub spikein_fasta: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "pipeline", rename_all = "camelCase")]
pub enum PipelineSettings {
    #[serde(rename = "rnaseq")]
    Rnaseq { rnaseq: RnaseqSettings },
    #[serde(rename = "cutandrun")]
    Cutandrun { cutandrun: CutAndRunSettings },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub name: String,
    pub pipeline: String,
    pub local_fastq_folder: String,
    pub hpc_project_name: String,
    pub reference: String,
    pub annotation: String,
    pub annotation_type: String,
    pub email: Option<String>,
    pub pipeline_version: String,
    pub settings: PipelineSettings,
    #[serde(default)]
    pub sample_sheet: Vec<FastqSample>,
    pub sample_metadata: Vec<SampleMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleMetadata {
    pub sample: String,
    pub genotype: String,
    pub treatment: String,
    pub timepoint: String,
    pub replicate: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedFile {
    pub name: String,
    pub relative_path: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectGenerationResult {
    pub project_dir: String,
    pub files: Vec<GeneratedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadProgress {
    pub current_file: String,
    pub percent: f64,
    pub transferred_bytes: u64,
    pub total_bytes: u64,
    pub speed_bytes_per_sec: u64,
    pub eta_seconds: Option<f64>,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobStatus {
    pub job_id: String,
    pub name: String,
    pub state: String,
    pub elapsed: Option<String>,
    pub submitted_at: Option<String>,
    pub pipeline: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitResult {
    pub job_id: String,
    pub submitted_at: String,
    pub pipeline: String,
    pub stage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeResources {
    pub cpus: u16,
    pub memory_gb: u16,
    pub time_hours: u16,
    pub partition: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelResult {
    pub job_id: String,
    pub cancelled_at: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeReadiness {
    pub available: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageScript {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogTail {
    pub source: String,
    pub path: String,
    pub lines: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultsInfo {
    pub remote_output_dir: String,
    pub multiqc_report_path: Option<String>,
    pub has_results: bool,
}
