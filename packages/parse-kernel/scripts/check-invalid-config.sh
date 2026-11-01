#!/bin/sh
# Check that invalid scanner arguments fail during static evaluation.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/../../.." && pwd)
log=$(mktemp)
trap 'rm -f "$log"' EXIT HUP INT TERM
if "$repo/target/debug/archon" build --toolchain "$repo" \
  --manifest-path "$repo/packages/parse-kernel/tests/projects/invalid-config/Archon.toml" >"$log" 2>&1; then
  cat "$log"
  echo "expected static evaluation to reject the invalid scanner offset" >&2
  exit 1
fi
if ! grep -Fq 'error[static.raise]' "$log"; then
  cat "$log"
  echo "expected a static.raise diagnostic" >&2
  exit 1
fi
echo "invalid scanner configuration: static.raise"
