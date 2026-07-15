use crate::error::{AppError, AppResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PipelineSpec {
    pub id: &'static str,
    pub repo: &'static str,
    pub default_version: &'static str,
    pub nextflow_module: &'static str,
}

const PIPELINES: [PipelineSpec; 2] = [
    PipelineSpec {
        id: "rnaseq",
        repo: "nf-core/rnaseq",
        default_version: "3.26.0",
        nextflow_module: "Nextflow/25.10.2",
    },
    PipelineSpec {
        id: "cutandrun",
        repo: "nf-core/cutandrun",
        default_version: "3.2.2",
        nextflow_module: "Nextflow/25.04.3",
    },
];

pub fn pinned_pipeline(id: &str, version: &str) -> AppResult<PipelineSpec> {
    let pipeline = PIPELINES
        .iter()
        .copied()
        .find(|pipeline| pipeline.id == id)
        .ok_or_else(|| AppError::msg("Unsupported pipeline."))?;
    let numeric_version = version.split('.').count() >= 2
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    if !numeric_version {
        return Err(AppError::msg(format!(
            "Invalid {id} pipeline version {version}. Choose an explicit numeric version, not latest.",
        )));
    }
    Ok(pipeline)
}

pub fn required_nextflow_modules() -> Vec<&'static str> {
    let mut modules: Vec<_> = PIPELINES
        .iter()
        .map(|pipeline| pipeline.nextflow_module)
        .collect();
    modules.sort_unstable();
    modules.dedup();
    modules
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_supported_pipelines_and_explicit_versions_are_accepted() {
        assert_eq!(
            pinned_pipeline("rnaseq", "3.26.0").unwrap().repo,
            "nf-core/rnaseq"
        );
        assert_eq!(
            pinned_pipeline("cutandrun", "3.2.2")
                .unwrap()
                .nextflow_module,
            "Nextflow/25.04.3"
        );
        assert!(pinned_pipeline("rnaseq", "3.27.0").is_ok());
        assert!(pinned_pipeline("rnaseq", "latest").is_err());
        assert!(pinned_pipeline("unknown", "1.0.0").is_err());
    }

    #[test]
    fn exposes_each_pinned_nextflow_runtime_once() {
        assert_eq!(
            required_nextflow_modules(),
            vec!["Nextflow/25.04.3", "Nextflow/25.10.2"]
        );
    }
}
