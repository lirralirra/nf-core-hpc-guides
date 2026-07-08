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

  for page in "$ROOT/$guide"/*.html; do
    if ! rg -q '← All guides' "$page"; then
      printf 'MISSING hub navigation in %s\n' "${page#"$ROOT/"}" >&2
      fail=1
    fi
  done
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
