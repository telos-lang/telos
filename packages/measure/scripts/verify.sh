#!/usr/bin/env sh
# Archon-first verification for packages/measure.
#
# Orchestration only. Every package claim goes through Archon against the
# declared manifests and targets; exact compiler proof (diagnostic codes,
# spans, static authority) lives in the Rust `measure` probe tests, which this
# script runs through cargo rather than re-implementing here.
set -eu

ARCHON_BIN="${ARCHON_BIN:-archon}"
CARGO_BIN="${CARGO_BIN:-cargo}"
PACKAGE="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
REPO="$(CDPATH= cd -- "$PACKAGE/../.." && pwd)"
MANIFEST="$PACKAGE/Archon.toml"

"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST"
"$ARCHON_BIN" build --toolchain "$REPO" --manifest-path "$MANIFEST"
"$ARCHON_BIN" test --toolchain "$REPO" --manifest-path "$MANIFEST" --test runtime

for project in custom-units custom-units-consumer static-algebra; do
  "$ARCHON_BIN" build --toolchain "$REPO" --manifest-path "$PACKAGE/tests/projects/$project/Archon.toml"
done

"$CARGO_BIN" +nightly-2026-07-10 --config 'build.rustc-wrapper=""' \
  test -p telos-core --test core modules_measure_probes

echo "measure verification complete"
