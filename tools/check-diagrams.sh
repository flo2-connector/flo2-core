#!/usr/bin/env bash
# Render every Mermaid block in the design documents, and fail when one does not parse.
#
# Why this exists: on 2026-12-02 the diagram in docs/modules.md was committed without ever having been
# drawn, and it did not parse (a box was named `graph`, a word Mermaid keeps for itself). Nothing caught
# it, because nothing drew the diagrams. This draws them all.
#
# Needs: mmdc (the Mermaid command-line tool) and a Chrome or Chromium it can start.
#   CHROME=/path/to/chrome tools/check-diagrams.sh [folder ...]      (default folder: docs)
set -u

root="$(cd "$(dirname "$0")/.." && pwd)"
[ "$#" -gt 0 ] || set -- "$root/docs"

command -v mmdc >/dev/null || { echo "check-diagrams: mmdc is not installed" >&2; exit 2; }
chrome="${CHROME:-$(command -v google-chrome || command -v chromium || command -v chromium-browser || true)}"
[ -n "$chrome" ] || { echo "check-diagrams: no Chrome found; set CHROME" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
printf '{"executablePath":"%s","args":["--no-sandbox"]}' "$chrome" > "$work/browser.json"

blocks=0
failed=0
while IFS= read -r -d '' file; do
  # One file per block: block N of the document goes to $work/N.mmd.
  rm -f "$work"/*.mmd
  awk -v dir="$work" '
    /^```mermaid[[:space:]]*$/ { n++; inside = 1; next }
    /^```/                     { inside = 0 }
    inside                     { print > (dir "/" n ".mmd") }
  ' "$file"
  for block in "$work"/*.mmd; do
    [ -e "$block" ] || continue
    blocks=$((blocks + 1))
    number="$(basename "$block" .mmd)"
    if out="$(mmdc -q -p "$work/browser.json" -i "$block" -o "$work/out.svg" 2>&1)" && [ -s "$work/out.svg" ]; then
      echo "ok    ${file#"$root"/} (diagram $number)"
    else
      failed=$((failed + 1))
      echo "FAIL  ${file#"$root"/} (diagram $number)"
      echo "$out" | grep -m 3 -v '^$' | sed 's/^/      /'
    fi
    rm -f "$work/out.svg"
  done
done < <(find "$@" -name '*.md' -print0 | sort -z)

echo "$blocks diagram(s), $failed failed"
[ "$blocks" -gt 0 ] || { echo "check-diagrams: no diagram found, which is not a pass" >&2; exit 2; }
[ "$failed" -eq 0 ]
