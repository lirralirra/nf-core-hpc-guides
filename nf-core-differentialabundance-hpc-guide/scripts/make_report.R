#!/usr/bin/env Rscript
args <- commandArgs(trailingOnly = TRUE)
results_dir <- if (length(args) >= 1 && nzchar(args[1])) args[1] else "downloaded_results"
out_file <- if (length(args) >= 2 && nzchar(args[2])) args[2] else file.path(results_dir, "qc_report", "project_report.md")
config_file <- Sys.getenv("CONFIG", "configs/configure.yaml")
dir.create(dirname(out_file), recursive = TRUE, showWarnings = FALSE)
read_cfg <- function(path) {
  vals <- list()
  if (!file.exists(path)) return(vals)
  for (ln in readLines(path, warn = FALSE)) {
    if (!grepl(":", ln, fixed = TRUE)) next
    key <- trimws(sub(":.*$", "", ln))
    val <- trimws(sub("^[^:]*:", "", ln))
    val <- sub('^"(.*)"$', "\1", val)
    val <- sub("^'(.*)'$", "\1", val)
    vals[[key]] <- val
  }
  vals
}
cfg <- read_cfg(config_file)
get <- function(k, default = "(not set)") { v <- cfg[[k]]; if (is.null(v) || !nzchar(v)) default else v }
con <- file(out_file, open = "wt")
w <- function(...) cat(..., "
", sep = "", file = con)
w("# Project Report")
w("")
w("## Project")
w("- Project Name: ", get("project_name"))
w("- Project Description: ", get("project_description"))
w("- Project Owner: ", get("project_owner"))
w("")
w("## Versions")
w("- Guide Version: ", get("guide_version"))
w("- Template Version: ", get("template_version"))
w("- Pipeline: nf-core/differentialabundance ", get("pipeline_version", "1.5.0"))
w("")
w("## Files to review")
files <- list.files(results_dir, recursive = TRUE, full.names = FALSE)
if (length(files) == 0) {
  w("No downloaded files found yet. Run scripts/download_results.sh after the workflow completes.")
} else {
  for (f in head(files, 80)) w("- ", f)
  if (length(files) > 80) w("- ... plus ", length(files) - 80, " more files")
}
close(con)
cat("Wrote", out_file, "
")
