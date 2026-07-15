use crate::error::{AppError, AppResult};
use crate::models::{EnvironmentComponent, LogTail, PipelineEnvironment, SharedEnvironmentStatus};
use crate::pipelines;
use crate::ssh;
use regex::Regex;

/// Bump when required-image discovery semantics change. Existing bundles then
/// return to Prepare pipeline rather than being trusted with a stale manifest.
const REQUIRED_IMAGE_MANIFEST_SCHEMA: u8 = 2;

#[tauri::command]
pub async fn check_shared_environment(
    alias: String,
    user_id: String,
) -> AppResult<SharedEnvironmentStatus> {
    tauri::async_runtime::spawn_blocking(move || check_shared_environment_sync(&alias, &user_id))
        .await
        .map_err(|error| AppError::Command(format!("environment check stopped: {error}")))?
}

fn check_shared_environment_sync(alias: &str, user_id: &str) -> AppResult<SharedEnvironmentStatus> {
    if !valid_token(user_id) {
        return Err(AppError::Command("invalid Phoenix account".into()));
    }
    let required_modules = pipelines::required_nextflow_modules().join(" ");
    let output = ssh::run_ssh_read(
        alias,
        &format!(
            r#"
nextflow_state=ready
nextflow_message=''
for nextflow_module in {required_modules}; do
  module purge >/dev/null 2>&1 || true
  if module load "$nextflow_module" >/dev/null 2>&1 && command -v nextflow >/dev/null 2>&1; then
    nextflow_version=$(nextflow -version 2>&1 | awk '$1 == "version" {{print $2; exit}}')
    test -n "$nextflow_version" || nextflow_version='Available'
    nextflow_message="${{nextflow_message:+$nextflow_message; }}$nextflow_version"
  else
    nextflow_state=failed
    nextflow_message="${{nextflow_message:+$nextflow_message; }}${{nextflow_module}} unavailable"
  fi
done
module purge >/dev/null 2>&1 || true
module load Python/3.11.3-GCCcore-12.3.0 >/dev/null 2>&1 || true
module load Nextflow/25.10.2 >/dev/null 2>&1 || true
module load Apptainer/1.2.5-GCCcore-12.3.0 >/dev/null 2>&1 || true
apptainer_state=failed
apptainer_message='Command unavailable'
if command -v apptainer >/dev/null 2>&1; then
  apptainer_state=ready
  apptainer_message=$(apptainer --version 2>&1 | awk '{{print $NF; exit}}')
  test -n "$apptainer_message" || apptainer_message='Available'
fi
nfcore_state=failed
nfcore_message='Command unavailable'
if command -v nf-core >/dev/null 2>&1; then
  nfcore_state=ready
  nfcore_message=$(nf-core --version 2>&1 | awk '/^nf-core, version / {{print $3; exit}}')
  test -n "$nfcore_message" || nfcore_message='Available'
fi
printf 'GI_SHARED\tnextflow\tNextflow\t%s\t%s\n' "$nextflow_state" "$nextflow_message"
printf 'GI_SHARED\tapptainer\tApptainer\t%s\t%s\n' "$apptainer_state" "$apptainer_message"
printf 'GI_SHARED\tnfcore\tnf-core tools\t%s\t%s\n' "$nfcore_state" "$nfcore_message"
"#,
            required_modules = required_modules
        ),
    )?;
    Ok(parse_shared_environment_status(user_id, &output))
}

fn parse_shared_environment_status(user_id: &str, output: &str) -> SharedEnvironmentStatus {
    let components: Vec<EnvironmentComponent> = output
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (fields.first() == Some(&"GI_SHARED") && fields.len() >= 5).then(|| {
                EnvironmentComponent {
                    id: fields[1].trim().to_string(),
                    label: fields[2].trim().to_string(),
                    state: fields[3].trim().to_string(),
                    message: fields[4..].join("\t").trim().to_string(),
                }
            })
        })
        .collect();
    let state = if components.len() == 3 && components.iter().all(|item| item.state == "ready") {
        "ready"
    } else if components.iter().any(|item| item.state == "failed") {
        "failed"
    } else {
        "unknown"
    };
    SharedEnvironmentStatus {
        key: user_id.to_string(),
        user_id: user_id.to_string(),
        state: state.into(),
        message: match state {
            "ready" => "HPC environment ready",
            "failed" => "Environment setup required",
            _ => "Environment setup required",
        }
        .into(),
        components,
        checked_at: Some(now()),
    }
}

#[tauri::command]
pub fn inspect_environment(
    alias: String,
    user_id: String,
    pipeline: String,
    version: String,
) -> AppResult<PipelineEnvironment> {
    let (key, root, dir, repo, nextflow_module) = environment_parts(&user_id, &pipeline, &version)?;
    let output = ssh::run_ssh_read(&alias, &inspection_script(&root, &dir))?;
    let (state, job_id, components) =
        parse_environment_status(&output, &repo, &version, &nextflow_module);
    let message = environment_message(&state, &components);
    Ok(PipelineEnvironment {
        key,
        user_id,
        pipeline,
        version,
        state,
        environment_dir: dir,
        message,
        job_id,
        components,
        checked_at: Some(now()),
    })
}

fn inspection_script(root: &str, dir: &str) -> String {
    let root_quoted = shell_quote(root);
    let dir_quoted = shell_quote(dir);
    format!(
        r#"
root={root_quoted}
dir={dir_quoted}
state=unknown
job_id=""
workflow_dir=$(cat "$dir/workflow.path" 2>/dev/null || true)
case "$workflow_dir" in "$dir"/offline_bundle/*) ;; *) workflow_dir="";; esac
image_manifest="$dir/required-images.tsv"
image_manifest_schema="$dir/required-images.schema"
images_ready=false
if test "$(cat "$image_manifest_schema" 2>/dev/null || true)" = "{manifest_schema}" && test -s "$image_manifest"; then
  images_ready=true
  while IFS="$(printf '\t')" read -r image_ref image_name; do
    if test -z "$image_ref" || test -z "$image_name" || ! test -s "$root/cache/apptainer/$image_name"; then
      images_ready=false
      break
    fi
  done < "$image_manifest"
fi
if test -f "$dir/.ready"; then
  if test -n "$workflow_dir" && test -f "$workflow_dir/nextflow.config" && test "$images_ready" = true; then
    state=ready
  else
    state=needs_preparation
  fi
elif test -f "$dir/.failed"; then
  state=failed
elif test -f "$dir/.pid"; then
  job_id=$(tr -d '[:space:]' < "$dir/.pid")
  case "$job_id" in *[!0-9]*|'') job_id="";; esac
  process_args=$(ps -p "$job_id" -o args= 2>/dev/null || true)
  if test -n "$job_id" && kill -0 "$job_id" 2>/dev/null && printf '%s' "$process_args" | grep -q 'prepare.sh'; then
    state=preparing
  else
    state=failed
  fi
elif test -f "$dir/.job"; then
  job_id=$(tr -d '[:space:]' < "$dir/.job")
  case "$job_id" in *[!0-9]*|'') job_id="";; esac
  if test -n "$job_id" && squeue -h -j "$job_id" 2>/dev/null | grep -q .; then
    state=preparing
  elif test -n "$job_id" && sacct -j "$job_id" -n -X -o State 2>/dev/null | grep -q 'PENDING\|RUNNING\|CONFIGURING'; then
    state=preparing
  else
    state=failed
  fi
fi
printf 'GI_STATE\t%s\t%s\n' "$state" "$job_id"
if test -f "$dir/status.tsv"; then
  if test "$state" = preparing || test "$state" = ready; then
    sed -n '1,12p' "$dir/status.tsv"
  elif test "$state" = failed && grep -q "$(printf '\t')failed$(printf '\t')" "$dir/status.tsv"; then
    sed -n '1,12p' "$dir/status.tsv"
  fi
fi
if test -f "$dir/logs/prepare.log"; then tail -n 4 "$dir/logs/prepare.log" | sed 's/^/GI_LOG\t/'; fi
"#,
        manifest_schema = REQUIRED_IMAGE_MANIFEST_SCHEMA
    )
}

#[tauri::command]
pub fn prepare_environment(
    alias: String,
    user_id: String,
    pipeline: String,
    version: String,
) -> AppResult<PipelineEnvironment> {
    let existing = inspect_environment(
        alias.clone(),
        user_id.clone(),
        pipeline.clone(),
        version.clone(),
    )?;
    if existing.state == "preparing" {
        return Ok(existing);
    }
    if existing.state == "ready" {
        return Ok(existing);
    }
    let (key, root, dir, repo, nextflow_module) = environment_parts(&user_id, &pipeline, &version)?;
    let quoted = shell_quote(&dir);
    ssh::run_ssh(&alias, &format!("mkdir -p {quoted}"))?;
    ssh::run_ssh_with_stdin(
        &alias,
        &format!("cat > {quoted}/prepare.sh && chmod 700 {quoted}/prepare.sh"),
        &preparation_script(&root, &dir, &repo, &version, &nextflow_module),
    )?;
    let started = ssh::run_ssh(
        &alias,
        &format!(
            "cd {quoted} && rm -f .ready .failed .pid .job && date -Iseconds > .started && if command -v setsid >/dev/null 2>&1; then nohup setsid bash -lc 'source ./prepare.sh' </dev/null > logs/prepare_coordinator.log 2>&1 & else nohup bash -lc 'source ./prepare.sh' </dev/null > logs/prepare_coordinator.log 2>&1 & fi; echo $! > .pid; cat .pid"
        ),
    )?;
    let job_id = Regex::new(r"^(\d+)$")
        .unwrap()
        .captures(started.trim())
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str())
        .ok_or_else(|| {
            AppError::Command(format!(
                "could not parse environment process id from: {started}"
            ))
        })?;
    Ok(PipelineEnvironment {
        key,
        user_id,
        pipeline,
        version: version.clone(),
        state: "preparing".into(),
        environment_dir: dir,
        message: format!("Preparing pipeline on the Phoenix login node ({job_id})"),
        job_id: Some(job_id.to_string()),
        components: default_components("preparing", &repo, &version, &nextflow_module),
        checked_at: Some(now()),
    })
}

#[tauri::command]
pub fn tail_preparation_log(
    alias: String,
    user_id: String,
    pipeline: String,
    version: String,
    lines: u32,
) -> AppResult<LogTail> {
    let path = preparation_log_path(&user_id, &pipeline, &version)?;
    let quoted = shell_quote(&path);
    let limit = lines.clamp(20, 1_000);
    let output = ssh::run_ssh_read(
        &alias,
        &format!("if test -f {quoted}; then tail -n {limit} {quoted}; fi"),
    )?;
    let collected: Vec<String> = output.lines().map(str::to_string).collect();
    Ok(LogTail {
        source: "preparation".into(),
        path,
        truncated: collected.len() as u32 >= limit,
        lines: collected,
    })
}

fn preparation_log_path(user: &str, pipeline: &str, version: &str) -> AppResult<String> {
    let (_, _, dir, _, _) = environment_parts(user, pipeline, version)?;
    Ok(format!("{dir}/logs/prepare.log"))
}

fn environment_parts(
    user: &str,
    pipeline: &str,
    version: &str,
) -> AppResult<(String, String, String, String, String)> {
    if !valid_token(user) || !valid_token(version) {
        return Err(AppError::Command(
            "invalid environment identity or version".into(),
        ));
    }
    let spec = pipelines::pinned_pipeline(pipeline, version)?;
    Ok((
        format!("{user}:{pipeline}:{version}"),
        format!("/hpcfs/users/{user}/GingerIsland/environment"),
        format!("/hpcfs/users/{user}/GingerIsland/environment/bundles/{pipeline}/{version}"),
        spec.repo.to_string(),
        spec.nextflow_module.to_string(),
    ))
}

fn preparation_script(
    root: &str,
    dir: &str,
    repo: &str,
    version: &str,
    nextflow_module: &str,
) -> String {
    format!(
        r#"#!/usr/bin/env bash
set -euo pipefail
ENV_ROOT='{root}'
ENV_DIR='{dir}'
cd "$ENV_DIR"
mkdir -p "$ENV_ROOT/cache/nextflow" "$ENV_ROOT/cache/apptainer" work logs reports tmp preview offline_bundle
runtime_state=queued
runtime_message='Waiting for Python, {nextflow_module}, and Apptainer'
pipeline_state=queued
pipeline_message='Waiting for offline workflow bundle'
containers_state=queued
containers_message='Waiting for offline image cache'
current_component=runtime
write_status() {{
  printf 'GI_COMPONENT\truntime\tRuntime modules\t%s\t%s\nGI_COMPONENT\tpipeline\tPinned pipeline\t%s\t%s\nGI_COMPONENT\tcontainers\tContainer images\t%s\t%s\n' \
    "$runtime_state" "$runtime_message" "$pipeline_state" "$pipeline_message" "$containers_state" "$containers_message" > "$ENV_DIR/status.tsv"
  date -Iseconds > "$ENV_DIR/.heartbeat"
}}
fail_preparation() {{
  status="${{1:-1}}"
  trap - ERR HUP INT TERM
  case "$current_component" in
    runtime) runtime_state=failed; runtime_message='Runtime preparation stopped';;
    pipeline) pipeline_state=failed; pipeline_message='Offline bundle preparation stopped';;
    containers) containers_state=failed; containers_message='Container cache preparation stopped';;
  esac
  write_status
  date -Iseconds > .failed
  rm -f .pid
  exit "$status"
}}
trap 'fail_preparation $?' ERR
trap 'fail_preparation 129' HUP
trap 'fail_preparation 130' INT
trap 'fail_preparation 143' TERM
rm -f .ready .failed
write_status
exec > "$ENV_DIR/logs/prepare.log" 2>&1
module purge 2>/dev/null || true
runtime_state=checking
runtime_message='Loading Python, {nextflow_module}, and Apptainer'
write_status
module load Python/3.11.3-GCCcore-12.3.0
module load {nextflow_module}
module load Apptainer/1.2.5-GCCcore-12.3.0
command -v nf-core >/dev/null
command -v nextflow >/dev/null
command -v apptainer >/dev/null
runtime_state=ready
runtime_message='Python, {nextflow_module}, and Apptainer available'
write_status
export NXF_HOME="$ENV_ROOT/cache/nextflow"
export NXF_APPTAINER_CACHEDIR="$ENV_ROOT/cache/apptainer"
export NXF_SINGULARITY_CACHEDIR="$ENV_ROOT/cache/apptainer"
export APPTAINER_CACHEDIR="$ENV_ROOT/cache/apptainer"
export NXF_OPTS='-Xms512m -Xmx2g'
export TMPDIR="$ENV_DIR/tmp"
current_component=pipeline
pipeline_state=downloading
pipeline_message='Downloading {repo} {version} workflow and configs'
containers_state=downloading
containers_message='Downloading required Apptainer images'
write_status
nf-core pipelines download {repo} --revision {version} --outdir "$ENV_DIR/offline_bundle" --compress none --force --download-configuration yes --container-system singularity --container-cache-utilisation amend --parallel-downloads 2
workflow_main=$(find "$ENV_DIR/offline_bundle" -mindepth 2 -maxdepth 3 -type f -name main.nf -print -quit 2>/dev/null || true)
if test -z "$workflow_main"; then
  pipeline_state=failed
  pipeline_message='Downloaded bundle does not contain a Nextflow workflow'
  write_status
  false
fi
workflow_dir=$(dirname "$workflow_main")
case "$workflow_dir" in "$ENV_DIR"/offline_bundle/*) ;; *) false;; esac
test -f "$workflow_dir/nextflow.config"
printf '%s\n' "$workflow_dir" > "$ENV_DIR/workflow.path"
nextflow run "$workflow_dir" -offline -profile test,apptainer -preview --outdir "$ENV_DIR/preview/outdir" -work-dir "$ENV_DIR/preview/work"
pipeline_state=ready
pipeline_message='{repo} {version} offline workflow and configs ready'
current_component=containers
image_sources="$ENV_DIR/required-image-sources.txt"
image_manifest="$ENV_DIR/required-images.tsv"
{{
  grep -RhoE '(quay\.io|ghcr\.io|docker\.io|biocontainers)/[A-Za-z0-9._/@:+-]+' "$workflow_dir" --include='*.nf' --include='*.config' 2>/dev/null || true
  grep -RhoE "['\"][A-Za-z0-9._-]+/[A-Za-z0-9._/@+-]*:[A-Za-z0-9._@+-]+['\"]" "$workflow_dir" --include='*.nf' --include='*.config' 2>/dev/null || true
}} | sed -E "s#^['\"]##; s#['\"]\$##; s#^biocontainers/#quay.io/biocontainers/#" \
  | sort -u > "$image_sources"
: > "$image_manifest"
while IFS= read -r source_image; do
  test -n "$source_image" || continue
  case "$source_image" in
    docker://*) image_ref="$source_image";;
    quay.io/*|ghcr.io/*|docker.io/*) image_ref="docker://$source_image";;
    */*) image_ref="docker://quay.io/$source_image";;
    *) continue;;
  esac
  cache_source="$(printf '%s' "$image_ref" | sed 's#^docker://##')"
  image_name="$(printf '%s' "$cache_source" | sed -E 's#[/:]#-#g').img"
  printf '%s\t%s\n' "$image_ref" "$image_name" >> "$image_manifest"
done < "$image_sources"
sort -u "$image_manifest" -o "$image_manifest"
required_count="$(wc -l < "$image_manifest" | tr -d ' ')"
if test "$required_count" -eq 0; then
  containers_state=failed
  containers_message='No required container images were discovered in the fixed workflow'
  write_status
  false
fi
completed_count=0
while IFS="$(printf '\t')" read -r image_ref image_name; do
  image_path="$ENV_ROOT/cache/apptainer/$image_name"
  if test -s "$image_path" && apptainer inspect "$image_path" >/dev/null 2>&1; then
    completed_count=$((completed_count + 1))
  else
    containers_message="Caching required image $((completed_count + 1))/$required_count: $image_name"
    write_status
    apptainer pull "$image_path" "$image_ref"
    apptainer inspect "$image_path" >/dev/null
    completed_count=$((completed_count + 1))
  fi
done < "$image_manifest"
printf '%s\n' '{manifest_schema}' > "$ENV_DIR/required-images.schema"
containers_state=ready
containers_message="$required_count required images verified ($(du -sh "$ENV_ROOT/cache/apptainer" | awk '{{print $1}}') shared cache)"
write_status
date -Iseconds > .ready
rm -f .failed .pid .heartbeat
"#,
        nextflow_module = nextflow_module,
        manifest_schema = REQUIRED_IMAGE_MANIFEST_SCHEMA
    )
}

fn parse_environment_status(
    output: &str,
    repo: &str,
    version: &str,
    nextflow_module: &str,
) -> (String, Option<String>, Vec<EnvironmentComponent>) {
    let mut state = "unknown".to_string();
    let mut job_id = None;
    let mut components = Vec::new();
    for line in output.lines() {
        // Older preparation scripts wrote the two characters `\t`; accept
        // those live status files while new scripts emit real TSV.
        let normalized = line.replace("\\t", "\t");
        let fields: Vec<&str> = normalized.split('\t').collect();
        match fields.first().copied() {
            Some("GI_STATE") => {
                state = fields.get(1).unwrap_or(&"unknown").trim().to_string();
                job_id = fields
                    .get(2)
                    .map(|value| value.trim())
                    .filter(|value| !value.is_empty())
                    .map(str::to_string);
            }
            Some("GI_COMPONENT") if fields.len() >= 5 => components.push(EnvironmentComponent {
                id: fields[1].trim().to_string(),
                label: fields[2].trim().to_string(),
                state: fields[3].trim().to_string(),
                message: fields[4..].join("\t").trim().to_string(),
            }),
            _ => {}
        }
    }
    if components.is_empty() {
        components = default_components(&state, repo, version, nextflow_module);
    }
    (state, job_id, components)
}

fn default_components(
    state: &str,
    repo: &str,
    version: &str,
    nextflow_module: &str,
) -> Vec<EnvironmentComponent> {
    let (runtime_state, runtime_message, pipeline_state, pipeline_message) = match state {
        "ready" => (
            "ready",
            format!("{nextflow_module} and Apptainer available"),
            "ready",
            format!("{repo} {version} downloaded"),
        ),
        "preparing" => (
            "checking",
            format!("Checking {nextflow_module} and Apptainer"),
            "queued",
            "Waiting for pipeline download".to_string(),
        ),
        "failed" => (
            "failed",
            "Preparation stopped; open technical details".to_string(),
            "failed",
            "Preparation stopped; open technical details".to_string(),
        ),
        "needs_preparation" => (
            "unknown",
            "Offline runtime has not been prepared".to_string(),
            "unknown",
            "Offline workflow bundle is missing".to_string(),
        ),
        _ => (
            "unknown",
            "Not checked".to_string(),
            "unknown",
            "Not downloaded".to_string(),
        ),
    };
    vec![
        EnvironmentComponent {
            id: "runtime".into(),
            label: "Runtime modules".into(),
            state: runtime_state.into(),
            message: runtime_message,
        },
        EnvironmentComponent {
            id: "pipeline".into(),
            label: "Pinned pipeline".into(),
            state: pipeline_state.into(),
            message: pipeline_message,
        },
        EnvironmentComponent {
            id: "containers".into(),
            label: "Container images".into(),
            state: match state {
                "ready" => "ready",
                "preparing" => "queued",
                "failed" => "failed",
                _ => "unknown",
            }
            .into(),
            message: if state == "ready" {
                "Offline Apptainer image cache ready".into()
            } else if state == "failed" {
                "Preparation stopped; open technical details".into()
            } else {
                "Offline container cache is not prepared".into()
            },
        },
    ]
}

fn environment_message(state: &str, components: &[EnvironmentComponent]) -> String {
    match state {
        "ready" => "Pipeline ready".into(),
        "needs_preparation" => "Prepare pipeline before running on Phoenix".into(),
        "preparing" => components
            .iter()
            .find(|item| matches!(item.state.as_str(), "checking" | "downloading"))
            .map(|item| format!("{}: {}", item.label, item.message))
            .unwrap_or_else(|| "Preparing pipeline".into()),
        "failed" => components
            .iter()
            .find(|item| item.state == "failed")
            .map(|item| item.message.clone())
            .unwrap_or_else(|| "Pipeline preparation stopped".into()),
        _ => "Pipeline not prepared".into(),
    }
}

fn valid_token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}
fn now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| (value.as_secs() * 1000).to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    fn preparation_creates_an_offline_bundle_without_starting_tasks() {
        let script = preparation_script(
            "/hpcfs/users/a1/GingerIsland/environment",
            "/hpcfs/users/a1/GingerIsland/environment/bundles/rnaseq/3.26.0",
            "nf-core/rnaseq",
            "3.26.0",
            "Nextflow/25.10.2",
        );
        assert!(script.contains("nf-core pipelines download nf-core/rnaseq --revision 3.26.0"));
        assert!(script.contains("--container-system singularity"));
        assert!(script.contains("--container-cache-utilisation amend"));
        assert!(script.contains(
            "find \"$ENV_DIR/offline_bundle\" -mindepth 2 -maxdepth 3 -type f -name main.nf"
        ));
        assert!(script.contains("printf '%s\\n' \"$workflow_dir\" > \"$ENV_DIR/workflow.path\""));
        assert!(script.contains("NXF_APPTAINER_CACHEDIR=\"$ENV_ROOT/cache/apptainer\""));
        assert!(script
            .contains("nextflow run \"$workflow_dir\" -offline -profile test,apptainer -preview"));
        assert!(script.contains("required-images.tsv"));
        assert!(script.contains("required-images.schema"));
        assert!(script.contains("docker://quay.io/$source_image"));
        assert!(
            script.contains("['\\\"][A-Za-z0-9._-]+/[A-Za-z0-9._/@+-]*:[A-Za-z0-9._@+-]+['\\\"]")
        );
        assert!(script.contains("s#['\\\"]\\$##"));
        assert!(script.contains("apptainer pull \"$image_path\" \"$image_ref\""));
        assert!(script.contains("apptainer inspect \"$image_path\""));
        assert!(!script.contains("nextflow pull"));
        assert!(!script.contains("#SBATCH"));
    }

    #[test]
    fn ready_bundle_requires_its_required_image_manifest() {
        let script = inspection_script(
            "/hpcfs/users/a1/GingerIsland/environment",
            "/hpcfs/users/a1/GingerIsland/environment/bundles/rnaseq/3.26.0",
        );
        assert!(script.contains("image_manifest=\"$dir/required-images.tsv\""));
        assert!(script.contains("image_manifest_schema=\"$dir/required-images.schema\""));
        assert!(script.contains(&format!(
            "= \"{}\" && test -s \"$image_manifest\"",
            REQUIRED_IMAGE_MANIFEST_SCHEMA
        )));
        assert!(script.contains("while IFS=\"$(printf '\\t')\" read -r image_ref image_name"));
        assert!(script.contains("test -s \"$root/cache/apptainer/$image_name\""));
        assert!(!script.contains("find \"$root/cache/apptainer\" -type f -size +0c"));
    }

    #[test]
    fn inspection_preserves_component_progress() {
        let (_, job_id, components) = parse_environment_status(
            "GI_STATE\tpreparing\t12345\nGI_COMPONENT\truntime\tRuntime modules\tready\tNextflow and Apptainer available\nGI_COMPONENT\tpipeline\tPinned pipeline\tdownloading\tDownloading nf-core/rnaseq 3.26.0",
            "nf-core/rnaseq", "3.26.0", "Nextflow/25.10.2"
        );
        assert_eq!(job_id.as_deref(), Some("12345"));
        assert_eq!(components[1].state, "downloading");
    }

    #[test]
    fn inspection_reads_legacy_literal_tab_status_files() {
        let (_, _, components) = parse_environment_status(
            r"GI_STATE\tpreparing\t12345
GI_COMPONENT\truntime\tRuntime modules\tready\tNextflow and Apptainer available
GI_COMPONENT\tpipeline\tPinned pipeline\tdownloading\tDownloading 49 images",
            "nf-core/rnaseq",
            "3.26.0",
            "Nextflow/25.10.2",
        );
        assert_eq!(components[0].state, "ready");
        assert_eq!(components[1].state, "downloading");
        assert_eq!(components[1].message, "Downloading 49 images");
    }

    #[test]
    fn each_pipeline_uses_its_compatible_nextflow_module_everywhere() {
        let root = "/hpcfs/users/a1/GingerIsland/environment";
        let rna_dir = "/hpcfs/users/a1/GingerIsland/environment/bundles/rnaseq/3.26.0";
        let cut_dir = "/hpcfs/users/a1/GingerIsland/environment/bundles/cutandrun/3.2.2";

        let rna = preparation_script(
            root,
            rna_dir,
            "nf-core/rnaseq",
            "3.26.0",
            "Nextflow/25.10.2",
        );
        let cut_prepare = preparation_script(
            root,
            cut_dir,
            "nf-core/cutandrun",
            "3.2.2",
            "Nextflow/25.04.3",
        );
        assert!(rna.contains("module load Nextflow/25.10.2"));
        assert!(cut_prepare.contains("module load Nextflow/25.04.3"));
        assert!(!cut_prepare.contains("Nextflow/25.10.2"));
    }

    #[test]
    fn generated_environment_scripts_have_valid_bash_syntax() {
        let scripts = [preparation_script(
            "/hpcfs/users/a1/GingerIsland/environment",
            "/hpcfs/users/a1/GingerIsland/environment/bundles/rnaseq/3.26.0",
            "nf-core/rnaseq",
            "3.26.0",
            "Nextflow/25.10.2",
        )];
        for script in scripts {
            let mut child = Command::new("bash")
                .arg("-n")
                .stdin(Stdio::piped())
                .spawn()
                .expect("bash should start");
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(script.as_bytes())
                .unwrap();
            assert!(child.wait().unwrap().success());
        }
    }

    #[test]
    fn pipeline_versions_share_one_environment_root_but_keep_distinct_bundles() {
        let (_, root_a, bundle_a, _, _) = environment_parts("a1", "rnaseq", "3.26.0").unwrap();
        let (_, root_b, bundle_b, _, _) = environment_parts("a1", "rnaseq", "3.27.0").unwrap();
        assert_eq!(root_a, root_b);
        assert_ne!(bundle_a, bundle_b);
        assert!(bundle_a.ends_with("/bundles/rnaseq/3.26.0"));
        assert!(bundle_b.ends_with("/bundles/rnaseq/3.27.0"));
    }

    #[test]
    fn preparation_log_is_scoped_to_the_pinned_pipeline_bundle() {
        let path = preparation_log_path("a1", "rnaseq", "3.26.0").unwrap();
        assert_eq!(
            path,
            "/hpcfs/users/a1/GingerIsland/environment/bundles/rnaseq/3.26.0/logs/prepare.log"
        );
        assert!(preparation_log_path("../other", "rnaseq", "3.26.0").is_err());
    }

    #[test]
    fn shared_environment_requires_the_complete_runtime_check() {
        let ready = parse_shared_environment_status(
            "a1",
            "GI_SHARED\tnextflow\tNextflow\tready\t25.10.2\nGI_SHARED\tapptainer\tApptainer\tready\t1.2.5\nGI_SHARED\tnfcore\tnf-core tools\tready\t4.0.2",
        );
        assert_eq!(ready.state, "ready");
        assert_eq!(ready.components.len(), 3);

        let failed = parse_shared_environment_status(
            "a1",
            "GI_SHARED\tnextflow\tNextflow\tfailed\tUnavailable\nGI_SHARED\tapptainer\tApptainer\tready\t1.2.5\nGI_SHARED\tnfcore\tnf-core tools\tready\t4.0.2",
        );
        assert_eq!(failed.state, "failed");
    }
}
