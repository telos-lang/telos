#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../../../../.." && pwd)"
PLAN="$ROOT/docs/workflow/plans/universe/collections"
TELOS="$ROOT/target/debug/telos"

if [[ ! -x "$TELOS" ]]; then
  echo "source-draft parse skipped: missing $TELOS"
  exit 0
fi

count=0
while IFS= read -r file; do
  "$TELOS" dev parse "$file" --plain >/dev/null
  echo "parsed: ${file#$ROOT/}"
  count=$((count + 1))
done < <(find "$PLAN/source" -type f -name '*.telos' | sort)

echo "source drafts parsed: $count"

python3 "$PLAN/scripts/check-source-docs.py" "$PLAN/source"

rust_count=0
while IFS= read -r file; do
  rustfmt --check "$file"
  echo "rustfmt: ${file#$ROOT/}"
  rust_count=$((rust_count + 1))
done < <(find "$PLAN/source" -type f -name '*.rs' | sort)

echo "Rust architecture drafts formatted: $rust_count"
