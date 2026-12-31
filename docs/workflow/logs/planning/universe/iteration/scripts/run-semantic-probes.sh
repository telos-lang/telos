#!/usr/bin/env bash
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
PLAN="$ROOT/docs/workflow/logs/planning/universe/iteration"
TELOS="${TELOS_BIN:-$ROOT/target/debug/telos}"
UNIVERSE="${TELOS_UNIVERSE_ARTIFACT:-$ROOT/artifacts/universe.telosc}"
OUT="$ROOT/docs/workflow/logs/planning/universe/iteration/evidence/semantic-probes-latest.txt"
mkdir -p "$(dirname "$OUT")"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/telos-rit.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
: > "$OUT"
log() { printf '%s\n' "$*" | tee -a "$OUT"; }
run() {
  log "=== $1 ==="
  shift
  "$@" >> "$OUT" 2>&1
  local rc=$?
  log "exit=$rc"
  return "$rc"
}
log "head=$(git -C "$ROOT" rev-parse HEAD)"
"$TELOS" --version --verbose >> "$OUT" 2>&1
if [[ ! -f "$UNIVERSE" ]]; then log "BLOCKED: missing artifact"; exit 2; fi
shasum -a 256 "$UNIVERSE" >> "$OUT"
mkdir -p "$TMP/src"
printf '// isolated iterator probe\n' > "$TMP/src/.telos"
cp "$PLAN/probes/baseline.telos" "$TMP/src/main.telos"
check() {
  "$TELOS" check --package-root "$TMP/src" --name rit_probe --namespace rit_probe --version 0.1.0 --entry main --universe "$UNIVERSE" --plain
}
if ! run baseline-artifact check; then
  log "BLOCKED: artifact baseline failed; candidate conclusions unavailable"
  exit 2
fi
for probe in associated_refinement overlap inherited_evidence; do
  cp "$PLAN/probes/$probe.telos" "$TMP/src/main.telos"
  run "$probe" check || true
done
mkdir -p "$TMP/src/iteration"
cp -R "$PWD/packages/universe/src/iteration/base" "$PWD/packages/universe/src/iteration/cursors" "$PWD/packages/universe/src/iteration/sources" "$TMP/src/iteration/"
cp "$PLAN/source/integration/iteration-exports.telos" "$TMP/src/iteration/.telos"
# Staged external package uses public canonical protocol imports; all new
# type and function modules retain the same relative provider relationships.
python3 - "$TMP/src/iteration" <<'PY'
from pathlib import Path
import sys
for p in Path(sys.argv[1]).rglob("*.telos"):
    s=p.read_text().replace("from universe.iteration.iter import Iter","from universe.iteration import Iter").replace("from universe.iteration.iterate import Iterate","from universe.iteration import Iterate")
    p.write_text(s)
PY
cp "$PLAN/probes/module_import.telos" "$TMP/src/main.telos"
run module-import check || exit 1
cp "$PLAN/probes/smoke.telos" "$TMP/src/main.telos"
if run constructors-check check; then
  if run constructors-compile "$TELOS" compile --package-root "$TMP/src" --name rit_probe --namespace rit_probe --version 0.1.0 --entry main --universe "$UNIVERSE" --output "$TMP/probe.telosc" --state "$TMP/state" --plain; then
    log "=== constructors-run ==="
    "$TELOS" run --universe "$UNIVERSE" "$TMP/probe.telosc" --plain > "$TMP/smoke.out" 2>&1
    rc=$?
    cat "$TMP/smoke.out" >> "$OUT"
    log "exit=$rc"
    [[ "$rc" -eq 0 ]] || exit 1
    run constructors-expected diff -u "$PLAN/probes/smoke.expected" "$TMP/smoke.out" || exit 1
  else exit 1
  fi
else exit 1
fi

negative_status=0
for probe in negative_missing_capability negative_wrong_transition negative_wrong_result negative_wrong_factory negative_final_override negative_protected_hook negative_abstract_instantiation; do
  cp "$PLAN/probes/$probe.telos" "$TMP/src/main.telos"
  if run "$probe" check; then
    log "UNEXPECTED ACCEPTANCE: $probe"
    negative_status=1
  else
    log "REJECTED: $probe (inspect diagnostic for intended cause)"
  fi
done
exit "$negative_status"
