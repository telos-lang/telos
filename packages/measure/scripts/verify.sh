#!/usr/bin/env sh
set -eu

TELOS_BIN="${TELOS_BIN:-telos}"
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"

"$TELOS_BIN" "$ROOT"
"$TELOS_BIN" "$ROOT/tests/runtime"
"$TELOS_BIN" "$ROOT/tests/projects/custom-units"
"$TELOS_BIN" "$ROOT/tests/projects/custom-units-consumer"

for file in "$ROOT"/tests/compile/pass/*.telos; do
  "$TELOS_BIN" "$file"
done

for file in "$ROOT"/tests/compile/fail/*.telos; do
  if "$TELOS_BIN" "$file" >/dev/null 2>&1; then
    echo "expected compile failure but program succeeded: $file" >&2
    exit 1
  fi
done

echo "measure verification complete"
