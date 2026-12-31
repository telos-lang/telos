#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
PLAN="$ROOT/docs/workflow/logs/planning/universe/iteration"
TELOS="$ROOT/target/debug/telos"

if [[ ! -x "$TELOS" ]]; then
  echo "BLOCKED: missing $TELOS"
  exit 1
fi

count=0
failed=0
while IFS= read -r file; do
  if "$TELOS" dev parse "$file" --plain >/dev/null; then
    echo "parsed: ${file#$ROOT/}"
    count=$((count + 1))
  else
    echo "FAILED: ${file#$ROOT/}"
    failed=$((failed + 1))
  fi
done < <(find "$PLAN/source" -type f -name '*.telos' | sort)

echo "source drafts parsed: $count; failed: $failed"
python3 "$ROOT/docs/workflow/plans/universe/collections/scripts/check-source-docs.py" "$PLAN/source"
[[ "$failed" -eq 0 ]]
