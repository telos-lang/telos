#!/usr/bin/env sh
# Focused verification for packages/weave-composable-api.
#
# This is orchestration only: Archon owns package checking/execution and
# probe.sh owns exact declaration-attribute negative diagnostics.
set -eu

PACKAGE="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
REPO="$(CDPATH= cd -- "$PACKAGE/../.." && pwd)"
ARCHON_BIN="${ARCHON_BIN:-$REPO/target/debug/archon}"
MANIFEST="$PACKAGE/Archon.toml"

"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST"
"$ARCHON_BIN" test --toolchain "$REPO" --manifest-path "$MANIFEST" --test runtime
"$ARCHON_BIN" test --toolchain "$REPO" --manifest-path "$MANIFEST" --test transformations

"$ARCHON_BIN" run --toolchain "$REPO" --manifest-path "$MANIFEST" --example cache_attributes
"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST" --example service_stack

"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST" --bench cache_attributes
ARCHON="$ARCHON_BIN" ARCHON_TOOLCHAIN="$REPO" "$PACKAGE/scripts/probe.sh" attribute-negative

echo "weave-composable-api focused verification complete"
