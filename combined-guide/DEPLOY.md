# Deploy: unified guides hub + redirect old rnaseq link

Goal: one GitHub Pages site with the combined landing at the root, both
guides as subfolders. The old standalone rnaseq link auto-redirects into it.

## Target structure of the NEW repo (e.g. `nf-core-hpc-guides`)

```
nf-core-hpc-guides/            <- new repo root
├── index.html                 <- redirects to combined-guide/   (already made)
├── .nojekyll                  <- (already made)
├── combined-guide/
│   └── index.html             <- the Mondrian landing (hub)
├── nf-core-rnaseq-hpc-guide/  <- the RNA-seq guide (static site)
└── nf-core-cutandrun-hpc-guide/ <- the CUT&Run guide (static site)
```

Your local `rna-seq_guide_agent/` folder already matches this layout — the
landing's `../nf-core-...` links resolve to the sibling guide folders.

## Steps

1. **Clean nested git + junk** (so the guides aren't nested repos):
   ```bash
   cd rna-seq_guide_agent
   rm -rf nf-core-rnaseq-hpc-guide/.git          # ~2.9 GB, points to old repo
   rm -rf nf-core-rnaseq-hpc-guide/__pycache__
   # optional: drop the Streamlit-only files if you don't need them on Pages
   # rm -f nf-core-rnaseq-hpc-guide/streamlit_app.py nf-core-rnaseq-hpc-guide/requirements.txt
   rm -f combined-guide/OLD_RNASEQ_REPO_index.html   # this is only for the OLD repo (see step 4)
   rm -f combined-guide/DEPLOY.md                     # optional: keep out of the public site
   ```

2. **Create the repo and push** (from `rna-seq_guide_agent/`):
   ```bash
   git init
   git add .
   git commit -m "Unified guides hub"
   git branch -M main
   git remote add origin https://github.com/lirralirra/nf-core-hpc-guides.git
   git push -u origin main
   ```

3. **Enable GitHub Pages**: repo Settings → Pages → Source = `Deploy from a branch`,
   Branch = `main`, folder = `/root`. Your hub URL will be:
   ```
   https://lirralirra.github.io/nf-core-hpc-guides/
   ```
   (root `index.html` bounces to `combined-guide/`).

   > If you pick a different repo name, update the 3 URLs inside
   > `OLD_RNASEQ_REPO_index.html` before step 4.

4. **Redirect the OLD rnaseq link**: in the existing
   `nf-core-rnaseq-hpc-guide` repo, replace its root `index.html` with
   `OLD_RNASEQ_REPO_index.html` (rename it to `index.html`), commit, push.
   Keep that repo's Pages enabled. Now the old link auto-jumps to the hub.

## Notes
- The old repo keeps serving only as a redirect; the live rnaseq guide now
  lives inside the unified repo.
- All internal guide links are relative, so nothing else needs editing.
