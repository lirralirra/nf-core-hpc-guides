//! Fixed, user-visible result groups used for both remote inspection and rsync.
//! Keeping the patterns here prevents the Results UI and transfer command from
//! drifting into two different definitions of a selected download.

use std::collections::HashSet;

pub struct ResultDownloadCategory {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default_selected: bool,
    pub find_expression: &'static str,
    pub rsync_patterns: &'static [&'static str],
}

const CATEGORIES: &[ResultDownloadCategory] = &[
    ResultDownloadCategory {
        id: "reports",
        label: "Reports and run metadata",
        description: "MultiQC, pipeline information, and HTML reports.",
        default_selected: true,
        find_expression: r#"\( -path '*/multiqc/*' -o -path '*/pipeline_info/*' -o -name '*.html' \)"#,
        rsync_patterns: &["multiqc/***", "pipeline_info/***", "**/*.html"],
    },
    ResultDownloadCategory {
        id: "tables",
        label: "Result tables",
        description:
            "Counts, quantification tables, text summaries, and lightweight QC statistics.",
        default_selected: true,
        find_expression: r#"\( -name '*.tsv' -o -name '*.csv' -o -name '*.txt' -o -name '*.json' -o -name '*.yaml' -o -name '*.yml' -o -name '*.sf' -o -name '*.flagstat' \)"#,
        rsync_patterns: &[
            "**/*.tsv",
            "**/*.csv",
            "**/*.txt",
            "**/*.json",
            "**/*.yaml",
            "**/*.yml",
            "**/*.sf",
            "**/*.flagstat",
        ],
    },
    ResultDownloadCategory {
        id: "peaks",
        label: "Peak calls",
        description: "BED, narrowPeak, and broadPeak result files.",
        default_selected: true,
        find_expression: r#"\( -name '*.bed' -o -name '*.narrowPeak' -o -name '*.broadPeak' \)"#,
        rsync_patterns: &["**/*.bed", "**/*.narrowPeak", "**/*.broadPeak"],
    },
    ResultDownloadCategory {
        id: "tracks",
        label: "Coverage tracks",
        description: "BigWig, bedGraph, and related visualisation tracks.",
        default_selected: false,
        find_expression: r#"\( -name '*.bw' -o -name '*.bigWig' -o -name '*.bedGraph' \)"#,
        rsync_patterns: &["**/*.bw", "**/*.bigWig", "**/*.bedGraph"],
    },
    ResultDownloadCategory {
        id: "alignments",
        label: "Alignment files",
        description: "BAM, CRAM, and their index files. These can be large.",
        default_selected: false,
        find_expression: r#"\( -name '*.bam' -o -name '*.bai' -o -name '*.csi' -o -name '*.cram' -o -name '*.crai' \)"#,
        rsync_patterns: &["**/*.bam", "**/*.bai", "**/*.csi", "**/*.cram", "**/*.crai"],
    },
];

pub fn categories() -> &'static [ResultDownloadCategory] {
    CATEGORIES
}

pub fn selected_categories(ids: &[String]) -> Option<Vec<&'static ResultDownloadCategory>> {
    if ids.is_empty() {
        return None;
    }
    let mut seen = HashSet::new();
    let mut selected = Vec::new();
    for id in ids {
        if !seen.insert(id.as_str()) {
            continue;
        }
        selected.push(CATEGORIES.iter().find(|category| category.id == id)?);
    }
    Some(selected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_download_groups_are_whitelisted_and_deduplicated() {
        let selected =
            selected_categories(&["reports".into(), "reports".into(), "tables".into()]).unwrap();
        assert_eq!(selected.len(), 2);
        assert!(selected_categories(&["../../results".into()]).is_none());
        assert!(selected_categories(&[]).is_none());
    }
}
