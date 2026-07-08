# Pipeline Guide Rebuild Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bring the six secondary nf-core guides to the same complete product framework as the RNA-seq and CUT&Run guides while preserving valid existing work, correcting pipeline facts, cleaning repository debris, and relieving the crowded smRNA-seq hub tile.

**Architecture:** Each guide remains a self-contained static GitHub Pages site with a six-page information architecture and pipeline-specific scripts/templates. RNA-seq and CUT&Run provide the interaction and information-architecture reference, while official versioned nf-core documentation provides the content contract. Work is additive and corrective: retain valid content, add missing framework pieces, and delete only verified debris or explicitly retired fetchngs references.

**Tech Stack:** Static HTML5, shared CSS conventions, Bash/SLURM, YAML, CSV/TSV, nf-core/Nextflow, GitHub Pages.

---

## File Map

Reference sites, read-only except for factual or navigation fixes discovered by validation:

- `nf-core-rnaseq-hpc-guide/`: primary workflow and teaching-framework reference.
- `nf-core-cutandrun-hpc-guide/`: assay-specific framework and Phoenix runner reference.

Target sites, each ending with the same page contract:

- `nf-core-atacseq-hpc-guide/{index,guide,hands-on,inside-nfcore,documents,faq}.html`
- `nf-core-methylseq-hpc-guide/{index,guide,hands-on,inside-nfcore,documents,faq}.html`
- `nf-core-smrnaseq-hpc-guide/{index,guide,hands-on,inside-nfcore,documents,faq}.html`
- `nf-core-scrnaseq-hpc-guide/{index,guide,hands-on,inside-nfcore,documents,faq}.html`
- `nf-core-rnasplice-hpc-guide/{index,guide,hands-on,inside-nfcore,documents,faq}.html`
- `nf-core-differentialabundance-hpc-guide/{index,guide,hands-on,inside-nfcore,documents,faq}.html`

Repository-level files:

- Modify `combined-guide/index.html`: smRNA-seq density and final navigation.
- Modify `combined-guide/ROADMAP.md`: current architecture and versions.
- Modify `combined-guide/HANDOFF_PROMPT.md`: current architecture and versions.
- Create `scripts/validate_guides.sh`: repeatable repository verification.
- Create `docs/pipeline-version-audit.md`: dated official release audit.

## Common Acceptance Contract

Every target site must:

- expose Workflow, Guide, Hands-on, Inside nf-core, Documents, FAQ, and `← All guides` in the same order;
- use `index.html#before-you-start` as its main hub destination;
- contain pipeline-native rather than keyword-substituted content;
- pin one verified stable nf-core release consistently;
- distinguish `-params-file` biological parameters from `-c` infrastructure configuration;
- document Phoenix login/compute-node boundaries, container profile, offline behavior, provenance, resume, and cleanup;
- include only scripts/templates that are referenced by a page or README;
- contain no result directories, work directories, container images, FASTQ demo data, or copied RNA/CUT&Run imagery.

### Task 1: Add the repository validation harness

**Files:**

- Create: `scripts/validate_guides.sh`

- [ ] **Step 1: Add guide and version assertions**

Create an executable Bash script that:

```bash
#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GUIDES=(
  nf-core-atacseq-hpc-guide
  nf-core-methylseq-hpc-guide
  nf-core-smrnaseq-hpc-guide
  nf-core-scrnaseq-hpc-guide
  nf-core-rnasplice-hpc-guide
  nf-core-differentialabundance-hpc-guide
)
PAGES=(index.html guide.html hands-on.html inside-nfcore.html documents.html faq.html)

fail=0
for guide in "${GUIDES[@]}"; do
  for page in "${PAGES[@]}"; do
    if [[ ! -s "$ROOT/$guide/$page" ]]; then
      printf 'MISSING %s/%s\n' "$guide" "$page" >&2
      fail=1
    fi
  done
  if ! rg -l '← All guides' "$ROOT/$guide"/*.html >/dev/null; then
    printf 'MISSING hub navigation in %s\n' "$guide" >&2
    fail=1
  fi
done

if find "$ROOT" -name '._*' -print -quit | grep -q .; then
  printf 'FOUND AppleDouble files\n' >&2
  fail=1
fi

if rg -ni 'fetchngs' "$ROOT/combined-guide" "$ROOT/index.html" >/dev/null; then
  printf 'FOUND active fetchngs reference\n' >&2
  fail=1
fi

exit "$fail"
```

- [ ] **Step 2: Verify the harness fails on the currently missing pages**

Run:

```bash
bash scripts/validate_guides.sh
```

Expected: non-zero exit with missing `guide.html`, `hands-on.html`, or `inside-nfcore.html` messages for target sites.

- [ ] **Step 3: Verify current shell scripts parse before modifying them**

Run:

```bash
find nf-core-{atacseq,methylseq,smrnaseq,scrnaseq,rnasplice,differentialabundance}-hpc-guide/scripts \
  -type f -name '*.sh' -exec bash -n {} +
```

Expected: exit 0. Record and repair any pre-existing syntax error before continuing.

- [ ] **Step 4: Commit the validation harness**

```bash
git add scripts/validate_guides.sh
git commit -m "Add guide structure validation"
```

### Task 2: Verify and record current stable nf-core releases

**Files:**

- Create: `docs/pipeline-version-audit.md`
- Modify: version strings under each target guide only when the official release differs.

- [ ] **Step 1: Query authoritative sources**

Open the official release table and each versioned documentation set:

```text
https://nf-co.re/pipeline_versions
https://nf-co.re/atacseq/latest/
https://nf-co.re/methylseq/latest/
https://nf-co.re/smrnaseq/latest/
https://nf-co.re/scrnaseq/latest/
https://nf-co.re/rnasplice/latest/
https://nf-co.re/differentialabundance/latest/
```

Expected snapshot to verify, not assume:

```text
atacseq 2.1.2
methylseq 4.2.0
smrnaseq 2.4.1
scrnaseq 4.2.0
rnasplice 1.0.4
differentialabundance 2.0.0
```

- [ ] **Step 2: Write the dated audit**

For every pipeline, record:

```markdown
## nf-core/<pipeline>

- Checked: 2026-07-09
- Latest stable: <verified release>
- Release page: https://nf-co.re/<pipeline>/<release>/
- Usage: https://nf-co.re/<pipeline>/<release>/docs/usage/
- Parameters: https://nf-co.re/<pipeline>/<release>/parameters/
- Output: https://nf-co.re/<pipeline>/<release>/docs/output/
- Local status: matched | update required
```

- [ ] **Step 3: Audit local consistency**

Run:

```bash
for pair in \
  atacseq:2.1.2 methylseq:4.2.0 smrnaseq:2.4.1 \
  scrnaseq:4.2.0 rnasplice:1.0.4 differentialabundance:2.0.0
do
  pipeline="${pair%%:*}"
  version="${pair##*:}"
  printf '\n%s expected %s\n' "$pipeline" "$version"
  rg -n --glob '*.{html,md,sh,yaml,yml}' \
    '([0-9]+\.)+[0-9]+' "nf-core-${pipeline}-hpc-guide" || true
done
```

Expected: differentialabundance reports local `1.5.0` references requiring migration; all other expected pipeline pins match unless the official audit found a newer stable release.

- [ ] **Step 4: Commit the release audit**

```bash
git add docs/pipeline-version-audit.md
git commit -m "Record nf-core pipeline version audit"
```

### Task 3: Establish the shared six-page navigation contract

**Files:**

- Modify: all target `*.html`
- Modify: all target `style.css`

- [ ] **Step 1: Add the complete navigation to each target page**

Use this order and set `class="active"` only on the current page:

```html
<div class="nav-links">
  <a href="index.html#before-you-start">Workflow</a>
  <a href="guide.html">Guide</a>
  <a href="hands-on.html">Hands-on</a>
  <a href="inside-nfcore.html">Inside nf-core</a>
  <a href="documents.html">Documents</a>
  <a href="faq.html">FAQ</a>
  <a href="../combined-guide/index.html">← All guides</a>
</div>
```

- [ ] **Step 2: Preserve pipeline themes**

Ensure each `style.css` retains its assigned accent:

```text
atacseq #2f7d4a
methylseq #c6861f
smrnaseq #158f8a
scrnaseq #2474c6
rnasplice #7c3aed
differentialabundance #d85c45
```

Add only shared navigation/page-layout selectors missing from the compact styles; do not replace a complete stylesheet with another pipeline's stylesheet.

- [ ] **Step 3: Check all navigation destinations**

Run:

```bash
for guide in nf-core-{atacseq,methylseq,smrnaseq,scrnaseq,rnasplice,differentialabundance}-hpc-guide
do
  for page in index.html guide.html hands-on.html inside-nfcore.html documents.html faq.html
  do
    test -s "$guide/$page" || printf 'missing %s/%s\n' "$guide" "$page"
  done
done
```

Expected after Tasks 4–9: no output.

### Task 4: Rebuild the ATAC-seq guide as the reference implementation

**Files:**

- Create: `nf-core-atacseq-hpc-guide/guide.html`
- Create: `nf-core-atacseq-hpc-guide/hands-on.html`
- Create: `nf-core-atacseq-hpc-guide/inside-nfcore.html`
- Modify: existing pages, scripts, templates, README, and style only where required.

- [ ] **Step 1: Preserve verified ATAC-seq facts**

The six pages must consistently state:

```text
release 2.1.2
sample,fastq_1,fastq_2,replicate
optional control,control_replicate plus with_control
BWA → filtering → MACS2 → consensus/HOMER → ATAC QC/MultiQC
plant projects use explicit FASTA/GTF and recorded organellar/blacklist choices
```

- [ ] **Step 2: Add Guide, Hands-on, and Inside pages**

Guide covers prepare → validate → configure → pre-pull → submit → monitor/resume → inspect/archive.
Hands-on uses the shipped samplesheet and params templates without demo FASTQs.
Inside nf-core explains FastQC, Trim Galore, BWA, duplicate/mitochondrial filtering, MACS2, consensus peaks, HOMER, TSS enrichment, fragment-size distribution, and MultiQC.

- [ ] **Step 3: Verify ATAC scripts and templates**

Run:

```bash
bash -n nf-core-atacseq-hpc-guide/scripts/*.sh
head -1 nf-core-atacseq-hpc-guide/templates/atacseq_samplesheet.csv
head -1 nf-core-atacseq-hpc-guide/templates/atacseq_samplesheet_with_controls.csv
```

Expected headers:

```text
sample,fastq_1,fastq_2,replicate
sample,fastq_1,fastq_2,replicate,control,control_replicate
```

- [ ] **Step 4: Commit ATAC-seq**

```bash
git add nf-core-atacseq-hpc-guide
git commit -m "Complete ATAC-seq HPC guide framework"
```

### Task 5: Rebuild methylseq

**Files:**

- Create: `nf-core-methylseq-hpc-guide/guide.html`
- Create: `nf-core-methylseq-hpc-guide/hands-on.html`
- Create: `nf-core-methylseq-hpc-guide/inside-nfcore.html`
- Modify: existing methylseq pages, scripts, templates, README, and style only where required.

- [ ] **Step 1: Revalidate release-specific methylseq contracts**

Use official 4.2.0 Usage/Parameters/Output pages to verify samplesheet columns, aligner choice, library-type flags, FASTA requirements, and output paths before editing.

- [ ] **Step 2: Add pipeline-native pages**

Explain Bismark/bwa-meth/rastair routes, converted-read library types, methylation extraction, MultiQC, and plant CG/CHG/CHH interpretation. Explicitly exclude ONT direct methylation from this guide.

- [ ] **Step 3: Verify scripts and version consistency**

```bash
bash -n nf-core-methylseq-hpc-guide/scripts/*.sh
rg -n '4\.2\.0|nf-core/methylseq' nf-core-methylseq-hpc-guide
```

Expected: all run commands pin the audited stable release; no conflicting release string.

- [ ] **Step 4: Commit methylseq**

```bash
git add nf-core-methylseq-hpc-guide
git commit -m "Complete methylseq HPC guide framework"
```

### Task 6: Rebuild smRNA-seq and relieve its hub tile

**Files:**

- Create: `nf-core-smrnaseq-hpc-guide/guide.html`
- Create: `nf-core-smrnaseq-hpc-guide/hands-on.html`
- Create: `nf-core-smrnaseq-hpc-guide/inside-nfcore.html`
- Modify: existing smRNA-seq files.
- Modify: `combined-guide/index.html`

- [ ] **Step 1: Revalidate smRNA-seq 2.4.1**

Verify official samplesheet format, single-end expectations, protocol profiles, adapter/UMI parameters, reference inputs, and supported output routes.

- [ ] **Step 2: Add pipeline-native pages**

Explain adapter-aware preprocessing, miRNA/isomiR quantification, contamination filtering, genome quantification, optional novel-miRNA routes, MultiQC, and the boundary between nf-core/smrnaseq and specialist plant siRNA/phasiRNA/RdDM analyses.

- [ ] **Step 3: Fix the crowded hub tile**

Remove the nowrap exception:

```css
.t-smrna .detail p {
  max-width: 43ch;
  white-space: normal;
  font-size: clamp(.72rem, .78vw, .9rem);
}
```

Keep `.kind` and `.detail` hidden at rest and visible on hover/focus. Adjust only the smRNA-seq hover grid ratios if the title or detail still clips; do not enlarge the whole layout.

- [ ] **Step 4: Verify smRNA-seq**

```bash
bash -n nf-core-smrnaseq-hpc-guide/scripts/*.sh
rg -n '2\.4\.1|nf-core/smrnaseq' nf-core-smrnaseq-hpc-guide
```

Expected: all commands use the audited stable release and protocol behavior is stated consistently.

- [ ] **Step 5: Commit smRNA-seq and hub adjustment**

```bash
git add nf-core-smrnaseq-hpc-guide combined-guide/index.html
git commit -m "Complete smRNA-seq guide and refine hub tile"
```

### Task 7: Rebuild scRNA-seq

**Files:**

- Create: `nf-core-scrnaseq-hpc-guide/guide.html`
- Create: `nf-core-scrnaseq-hpc-guide/hands-on.html`
- Create: `nf-core-scrnaseq-hpc-guide/inside-nfcore.html`
- Modify: existing scRNA-seq files.

- [ ] **Step 1: Revalidate scRNA-seq 4.2.0**

Verify 4.2.0 protocol names, samplesheet schema, aligner choices, reference/index inputs, Cell Ranger licensing/runtime boundaries, and output matrices.

- [ ] **Step 2: Add pipeline-native pages**

Explain barcode/UMI processing, supported quantifiers, empty-droplet handling, raw versus filtered matrices, MultiQC, chemistry confirmation, and plant single-cell/single-nucleus caveats.

- [ ] **Step 3: Verify scRNA-seq**

```bash
bash -n nf-core-scrnaseq-hpc-guide/scripts/*.sh
rg -n '4\.2\.0|nf-core/scrnaseq' nf-core-scrnaseq-hpc-guide
```

Expected: no obsolete protocol names and no conflicting version pins.

- [ ] **Step 4: Commit scRNA-seq**

```bash
git add nf-core-scrnaseq-hpc-guide
git commit -m "Complete scRNA-seq HPC guide framework"
```

### Task 8: Rebuild rnasplice as an independent guide

**Files:**

- Create: `nf-core-rnasplice-hpc-guide/guide.html`
- Create: `nf-core-rnasplice-hpc-guide/hands-on.html`
- Create: `nf-core-rnasplice-hpc-guide/inside-nfcore.html`
- Modify: existing rnasplice files.
- Modify: `nf-core-rnaseq-hpc-guide/advanced.html` only to keep links and ownership boundaries consistent.

- [ ] **Step 1: Revalidate rnasplice 1.0.4**

Verify input modes, samplesheet/condition fields, contrasts, required FASTA/GTF, supported splicing methods, and versioned outputs.

- [ ] **Step 2: Add pipeline-native pages**

Explain differential exon usage, differential transcript usage, event-based analysis, replicate/contrast design, required annotation quality, and how rnasplice differs from the main expression workflow.

- [ ] **Step 3: Verify integrated and independent entry points**

```bash
test -s nf-core-rnasplice-hpc-guide/index.html
rg -n 'nf-core-rnasplice-hpc-guide|#rnasplice' \
  combined-guide/index.html nf-core-rnaseq-hpc-guide/advanced.html
bash -n nf-core-rnasplice-hpc-guide/scripts/*.sh
```

Expected: hub opens the independent guide; RNA-seq Advanced remains a concise bridge; scripts pin the audited stable release.

- [ ] **Step 4: Commit rnasplice**

```bash
git add nf-core-rnasplice-hpc-guide nf-core-rnaseq-hpc-guide/advanced.html
git commit -m "Complete rnasplice HPC guide framework"
```

### Task 9: Migrate and rebuild differentialabundance

**Files:**

- Create: `nf-core-differentialabundance-hpc-guide/guide.html`
- Create: `nf-core-differentialabundance-hpc-guide/hands-on.html`
- Create: `nf-core-differentialabundance-hpc-guide/inside-nfcore.html`
- Modify: all existing differentialabundance pages, scripts, templates, README, and style as required.
- Modify: `nf-core-rnaseq-hpc-guide/advanced.html` only for version/link consistency.

- [ ] **Step 1: Audit the 1.5.0 to 2.0.0 migration**

Compare official 1.5.0 and 2.0.0 Usage/Parameters/Output documentation. Record renamed/removed parameters, samplesheet or contrast schema changes, Nextflow minimum version, report changes, and output path changes before changing the pin.

- [ ] **Step 2: Update all local artifacts to 2.0.0**

Update version strings only after templates and scripts conform to the 2.0.0 contracts:

```bash
rg -l '1\.5\.0' nf-core-differentialabundance-hpc-guide \
  nf-core-rnaseq-hpc-guide/advanced.html
```

Expected after migration: no output.

- [ ] **Step 3: Add pipeline-native pages**

Explain matrix/metadata/contrast contracts, filtering, DESeq2 or limma routes supported by the release, exploratory plots, differential tables, enrichment/reporting, provenance, and the boundary with the lab's interactive downstream Workbench.

- [ ] **Step 4: Verify differentialabundance**

```bash
bash -n nf-core-differentialabundance-hpc-guide/scripts/*.sh
rg -n '2\.0\.0|nf-core/differentialabundance' \
  nf-core-differentialabundance-hpc-guide nf-core-rnaseq-hpc-guide/advanced.html
```

Expected: one consistent 2.0.0 contract with no 1.5.0 reference.

- [ ] **Step 5: Commit differentialabundance**

```bash
git add nf-core-differentialabundance-hpc-guide nf-core-rnaseq-hpc-guide/advanced.html
git commit -m "Migrate differentialabundance guide to 2.0.0"
```

### Task 10: Clean active documentation and repository debris

**Files:**

- Modify: `combined-guide/ROADMAP.md`
- Modify: `combined-guide/HANDOFF_PROMPT.md`
- Delete: only tracked or untracked `._*` files, verified duplicate generated archives, stale copied previews, and assay-irrelevant copied images.

- [ ] **Step 1: Remove active fetchngs references**

```bash
rg -ni 'fetchngs' combined-guide index.html
```

Expected after editing: no output.

- [ ] **Step 2: Remove AppleDouble files**

List first:

```bash
find . -name '._*' -print
```

Delete exactly the returned AppleDouble paths, then rerun the command.
Expected: no output.

- [ ] **Step 3: Audit large and copied artifacts**

```bash
find nf-core-*-hpc-guide -type f -size +5M -print
find nf-core-{atacseq,methylseq,smrnaseq,scrnaseq,rnasplice,differentialabundance}-hpc-guide \
  -type f \( -path '*/demo/*' -o -path '*/previews/*' -o -path '*/assets/*' \) -print
```

Expected: keep only files explicitly referenced by a page or README; remove unreferenced generated archives, demo data, previews, and copied RNA-seq/CUT&Run artwork from the six rebuilt sites.

- [ ] **Step 4: Update roadmap and handoff**

Document the six complete guide sites, independent rnasplice hub tile, differentialabundance 2.0.0, the current audited releases, and the absence of fetchngs.

- [ ] **Step 5: Commit cleanup**

```bash
git add -A combined-guide nf-core-*-hpc-guide
git commit -m "Clean guide repository and refresh project handoff"
```

### Task 11: Final verification

**Files:**

- Modify only files implicated by failed checks.

- [ ] **Step 1: Run the structural harness**

```bash
bash scripts/validate_guides.sh
```

Expected: exit 0 with no missing-page, AppleDouble, or fetchngs error.

- [ ] **Step 2: Parse every shell script**

```bash
find nf-core-*-hpc-guide -type f -name '*.sh' -exec bash -n {} +
```

Expected: exit 0.

- [ ] **Step 3: Check local HTML links**

Extract local `href` targets from all HTML files and assert that each target
file exists after removing query strings and fragments. Expected: no broken
local file link; external HTTP links are excluded from this filesystem check.

- [ ] **Step 4: Check version consistency**

```bash
rg -n 'nf-core/(atacseq|methylseq|smrnaseq|scrnaseq|rnasplice|differentialabundance).*-[rR] ' \
  nf-core-*-hpc-guide
rg -n '1\.5\.0|fetchngs' \
  combined-guide nf-core-*-hpc-guide index.html || true
```

Expected: run commands pin the audited releases; second command prints no active 1.5.0 or fetchngs reference.

- [ ] **Step 5: Perform browser checks**

At desktop and mobile widths, verify:

```text
hub: every tile visible, smRNA-seq unclipped, rnasplice independent
each guide: all six nav destinations, active state, All guides return
interaction: hover/focus details, keyboard navigation, reduced motion
downloads: every linked script/template exists
```

- [ ] **Step 6: Confirm the working tree contains only intentional changes**

```bash
git status --short
git diff --check
```

Expected: no whitespace error; all remaining changes are reviewed and intentional.

- [ ] **Step 7: Commit final corrections**

```bash
git add -A
git commit -m "Verify complete nf-core HPC guide collection"
```

