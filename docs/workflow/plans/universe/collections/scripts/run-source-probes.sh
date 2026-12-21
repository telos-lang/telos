#!/usr/bin/env bash
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../.." && pwd)"
PLAN="$ROOT/docs/workflow/plans/universe/collections"
TELOS="$ROOT/target/debug/telos"
OUT="$ROOT/docs/workflow/logs/planning/universe/collections/evidence/source-probes-latest.txt"
mkdir -p "$(dirname "$OUT")"
: > "$OUT"
echo "timestamp_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)" | tee -a "$OUT"
echo "head=$(git -C "$ROOT" rev-parse HEAD)" | tee -a "$OUT"
if [[ ! -x "$TELOS" ]]; then
  echo "BLOCKED: missing executable $TELOS" | tee -a "$OUT"
  exit 2
fi
status=0
for probe in "$PLAN"/probes/*.telos; do
  echo | tee -a "$OUT"
  echo "=== $(basename "$probe") ===" | tee -a "$OUT"
  "$TELOS" dev run "$probe" --plain >>"$OUT" 2>&1
  rc=$?
  echo "exit=$rc" | tee -a "$OUT"
  if [[ $rc -ne 0 ]]; then status=$rc; fi
done
cat "$OUT"
exit "$status"
