import re

import streamlit as st


WORKFLOW = [
    {
        "step": "Step 1 - Initial Project",
        "purpose": "Create the project structure, project notes, metadata, and sample information before validation.",
        "commands": ["bash 01_init_project.sh", "bash scripts/make_samplesheet.sh"],
        "next": "Step 2 - Validate Inputs",
        "keywords": ["project folder", "init", "initial", "metadata", "samples", "make_samplesheet", "01_init"],
    },
    {
        "step": "Step 2 - Validate Inputs",
        "purpose": "Check FASTQ files, reference files, and the samplesheet before configuring the pipeline.",
        "commands": ["bash 02_validate_inputs.sh", "bash scripts/input_validate.sh"],
        "next": "Step 3 - Pipeline Configure",
        "keywords": ["validate", "fastq", "samplesheet", "reference", "gtf", "fasta", "02_validate", "input_validate"],
    },
    {
        "step": "Step 3 - Pipeline Configure",
        "purpose": "Set pipeline options, HPC settings, Apptainer profile, and aligner choice.",
        "commands": ["bash 03_configure.sh", "bash scripts/configure.sh"],
        "next": "Step 4 - Upload to HPC",
        "keywords": ["configure", "config", "params.yaml", "nextflow.config", "aligner", "star_salmon", "03_configure"],
    },
    {
        "step": "Step 4 - Upload to HPC",
        "purpose": "Copy the prepared project to Phoenix HPC and confirm the files arrived.",
        "commands": ["bash 04_upload_to_hpc.sh", "bash scripts/upload_to_hpc.sh"],
        "next": "Step 5 - Preflight Validation",
        "keywords": ["upload", "rsync", "hpc", "phoenix", "ssh", "04_upload", "upload_to_hpc"],
    },
    {
        "step": "Step 5 - Preflight Validation",
        "purpose": "Run small tests on HPC before the full RNA-seq run. This catches environment and container problems early.",
        "commands": ["bash 05_smoke_test.sh", "bash 05_one_sample_run.sh", "bash scripts/smoke_run.sh", "bash scripts/one_sample_run.sh"],
        "next": "Step 6 - Run & Monitor, only after smoke test and one-sample run pass",
        "keywords": ["smoke", "one sample", "one_sample", "preflight", "apptainer", "container", "05_smoke", "05_one_sample"],
    },
    {
        "step": "Step 6 - Run & Monitor",
        "purpose": "Run the full nf-core/rnaseq analysis, monitor jobs, check logs, and resume if needed.",
        "commands": ["bash 06_run_full.sh", "bash scripts/run.sh", "bash scripts/monitor_run.sh"],
        "next": "Step 7 - Download Results",
        "keywords": ["run full", "full run", "monitor", "resume", "nextflow", "slurm", "sbatch", "06_run", "run.sh"],
    },
    {
        "step": "Step 7 - Download Results",
        "purpose": "Download outputs, review MultiQC and count matrices, then archive the project.",
        "commands": ["bash 07_download_results.sh", "bash scripts/download_results.sh"],
        "next": "Review results and archive the project",
        "keywords": ["download", "results", "multiqc", "counts", "archive", "07_download", "download_results"],
    },
]


ERROR_HINTS = [
    (
        ["permission denied", "publickey"],
        "What happened: SSH or rsync could not log in to Phoenix.\nWhy it happened: Your username, host, key, or Phoenix login access may not be set correctly.\nHow to fix it: Check the Step 4 HPC settings, then retry the upload command from the guide.",
    ),
    (
        ["no such file", "cannot stat"],
        "What happened: A file or folder named in the command was not found.\nWhy it happened: You may be in the wrong folder, or an earlier workflow step did not create the expected file.\nHow to fix it: Check the current folder and confirm the previous step completed successfully.",
    ),
    (
        ["command not found"],
        "What happened: The shell could not find the command.\nWhy it happened: A tool may not be loaded, or you may be using the command in the wrong place.\nHow to fix it: On HPC, load the required environment from the guide before running pipeline scripts.",
    ),
    (
        ["apptainer", "singularity", "container"],
        "What happened: The container setup or container pull likely failed.\nWhy it happened: Apptainer cache, network access, or permissions may be incorrect on HPC.\nHow to fix it: Stay in Step 5 and rerun the smoke test after checking the cache path and HPC environment.",
    ),
    (
        ["samplesheet", "csv"],
        "What happened: The samplesheet was missing or formatted incorrectly.\nWhy it happened: Sample names, FASTQ paths, or CSV columns may not match the guide.\nHow to fix it: Return to Step 2 and regenerate or validate `samplesheet.csv`.",
    ),
]


def detect_step(text: str):
    lowered = text.lower()
    for item in WORKFLOW:
        if any(keyword in lowered for keyword in item["keywords"]):
            return item
    step_match = re.search(r"\bstep\s*([1-7])\b|\b0?([1-7])_", lowered)
    if step_match:
        number = int(next(group for group in step_match.groups() if group))
        return WORKFLOW[number - 1]
    return None


def explain_error(text: str):
    lowered = text.lower()
    for needles, explanation in ERROR_HINTS:
        if any(needle in lowered for needle in needles):
            return explanation
    if "error" in lowered or "failed" in lowered or "exception" in lowered:
        return (
            "What happened: The command failed before completing.\n"
            "Why it happened: I need the exact error line to identify the cause confidently.\n"
            "How to fix it: Paste the full terminal output, including the command you ran and the first error message."
        )
    return "No clear terminal error was detected."


def make_answer(user_text: str):
    step = detect_step(user_text)
    if step is None:
        return (
            "Current Step:\n"
            "Uncertain\n\n"
            "Purpose:\n"
            "I need to know where you are in the workflow before recommending a command.\n\n"
            "Recommended Action:\n"
            "Tell me the last script you ran, or paste your terminal output.\n\n"
            "Command:\n"
            "No command yet.\n\n"
            "Common Checks:\n"
            "- Are you working locally or on Phoenix HPC?\n"
            "- Do you already have a project folder?\n"
            "- Did Step 5 smoke test and one-sample run pass?\n\n"
            "Next Step:\n"
            "Reply with the last command you ran."
        )

    command_lines = "\n".join(f"- `{command}`" for command in step["commands"])
    error_note = explain_error(user_text)

    warning = ""
    if step["step"].startswith("Step 6"):
        warning = "\n- Do not run the full pipeline unless Step 5 smoke test and one-sample run have passed."

    return (
        f"Current Step:\n{step['step']}\n\n"
        f"Purpose:\n{step['purpose']}\n\n"
        "Recommended Action:\n"
        "Use the matching guide script for this step. If you pasted an error, fix that before moving forward.\n\n"
        f"Command:\n{command_lines}\n\n"
        f"Common Checks:\n- {error_note.replace(chr(10), chr(10) + '- ')}{warning}\n\n"
        f"Next Step:\n{step['next']}"
    )


st.set_page_config(page_title="RNA-seq Guide Agent", page_icon="RNA", layout="wide")

st.title("RNA-seq Guide Agent")
st.caption("Beginner-focused helper for nf-core/rnaseq 3.26.0 on University of Adelaide Phoenix HPC.")

with st.sidebar:
    st.header("Workflow")
    for item in WORKFLOW:
        st.markdown(f"**{item['step']}**")
        st.caption(item["purpose"])
    st.divider()
    st.markdown("**Guardrail**")
    st.write("The full run is only recommended after Step 5 smoke test and one-sample run pass.")

if "messages" not in st.session_state:
    st.session_state.messages = [
        {
            "role": "assistant",
            "content": (
                "Current Step:\n"
                "Uncertain\n\n"
                "Purpose:\n"
                "Tell me where you are in the workflow, or paste the terminal output you want help with.\n\n"
                "Recommended Action:\n"
                "Start by describing the last guide script you ran.\n\n"
                "Command:\n"
                "No command yet.\n\n"
                "Common Checks:\n"
                "- Are you local or on Phoenix HPC?\n"
                "- Which script did you run last?\n"
                "- Did you see an error?\n\n"
                "Next Step:\n"
                "Paste your current status or error."
            ),
        }
    ]

for message in st.session_state.messages:
    with st.chat_message(message["role"]):
        st.markdown(message["content"])

prompt = st.chat_input("Paste your current step, command, or terminal error")
if prompt:
    st.session_state.messages.append({"role": "user", "content": prompt})
    with st.chat_message("user"):
        st.markdown(prompt)

    answer = make_answer(prompt)
    st.session_state.messages.append({"role": "assistant", "content": answer})
    with st.chat_message("assistant"):
        st.markdown(answer)
