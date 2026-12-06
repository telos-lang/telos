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

run_probe_expect() {
  name="$1"; shift
  if ! output=$(ARCHON="$ARCHON_BIN" ARCHON_TOOLCHAIN="$REPO" "$PACKAGE/scripts/probe.sh" probe "$name" --run --strict 2>&1); then
    printf '%s\n' "$output" >&2
    echo "runtime probe $name failed to execute" >&2
    return 1
  fi
  printf '%s\n' "$output"
  for expected in "$@"; do
    if ! printf '%s\n' "$output" | grep -F "$expected" >/dev/null 2>&1; then
      echo "runtime probe $name missing success marker: $expected" >&2
      return 1
    fi
  done
}

ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/composition_core.py"
ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/public_instruments.py" testing
ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/public_instruments.py" contracts
ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/public_instruments.py" inspector
ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/public_instruments.py" multimethod
ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/public_instruments.py" instruments
ARCHON_BIN="$ARCHON_BIN" python3 "$PACKAGE/scripts/check/public_instruments.py" buses
"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST"
"$ARCHON_BIN" test --toolchain "$REPO" --manifest-path "$MANIFEST" --test runtime
"$ARCHON_BIN" test --toolchain "$REPO" --manifest-path "$MANIFEST" --test transformations

# These probes exercise the two generic-surface paths that ordinary package
# tests can otherwise miss: explicit-S Proxy creation through executable
# lowering, and direct transforming-proxy composition with inferred target T.
run_probe_expect proxy_creation \
  "##probe proxy-creation pass"
run_probe_expect direct_transforms \
  "##probe direct-catching pass" \
  "##probe direct-quieting pass" \
  "##probe direct-measuring pass" \
  "##probe direct-deferring pass" \
  "##probe direct-compose pass"

run_probe_expect composition \
  "##probe composition pass"

"$ARCHON_BIN" run --toolchain "$REPO" --manifest-path "$MANIFEST" --example cache_attributes
"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST" --example service_stack

"$ARCHON_BIN" check --toolchain "$REPO" --manifest-path "$MANIFEST" --bench cache_attributes
ARCHON="$ARCHON_BIN" ARCHON_TOOLCHAIN="$REPO" "$PACKAGE/scripts/probe.sh" attribute-negative

echo "weave-composable-api focused verification complete"
