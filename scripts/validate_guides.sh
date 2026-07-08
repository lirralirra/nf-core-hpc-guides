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
declare -A EXPECTED_VERSIONS=(
  [nf-core-atacseq-hpc-guide]=2.1.2
  [nf-core-methylseq-hpc-guide]=4.2.0
  [nf-core-smrnaseq-hpc-guide]=2.4.1
  [nf-core-scrnaseq-hpc-guide]=4.1.0
  [nf-core-rnasplice-hpc-guide]=1.0.4
  [nf-core-differentialabundance-hpc-guide]=1.5.0
)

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

    while IFS= read -r href; do
      case "$href" in
        ""|\#*|http://*|https://*|mailto:*|javascript:*) continue ;;
      esac
      target="${href%%\#*}"
      target="${target%%\?*}"
      [[ -z "$target" ]] && continue
      if [[ ! -e "$(dirname "$page")/$target" ]]; then
        printf 'BROKEN link %s -> %s\n' "${page#"$ROOT/"}" "$href" >&2
        fail=1
      fi
    done < <(rg -o 'href="[^"]+"' "$page" | sed -E 's/^href="(.*)"$/\1/')
  done

  version="${EXPECTED_VERSIONS[$guide]}"
  if ! rg -q "nf-core/[a-z]+[^<\\n]*${version}|Compatible nf-core/[a-z]+</dt><dd>${version}|targets .*version .?${version}" \
      "$ROOT/$guide" --glob '*.{html,md,sh}'; then
    printf 'MISSING expected version %s in %s\n' "$version" "$guide" >&2
    fail=1
  fi
done

if find "$ROOT" \
    -path "$ROOT/.git" -prune -o \
    -path "$ROOT/.worktrees" -prune -o \
    -name '._*' -print -quit | grep -q .; then
  printf 'FOUND AppleDouble files\n' >&2
  fail=1
fi

if rg -ni 'fetchngs' "$ROOT/combined-guide" "$ROOT/index.html" >/dev/null; then
  printf 'FOUND active fetchngs reference\n' >&2
  fail=1
fi

exit "$fail"
