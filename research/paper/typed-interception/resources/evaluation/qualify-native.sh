#!/usr/bin/env bash
# Explicit local gate; no automatic refresh of another worktree's artifact.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(git -C "$here" rev-parse --show-toplevel)"
branch="$(git -C "$root" branch --show-current)"
[[ "$branch" == feat/interception-isolated ]] || {
    echo "Refusing native qualification outside the isolated branch" >&2
    exit 2
}
cd "$root"
export CARGO_TARGET_DIR="$root/target"
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
a="$here/../telos/aegis"
out="${1:?Provide a fresh qualification evidence directory}"
mkdir "$out"
out="$(cd "$out" && pwd)"
compiler="$CARGO_TARGET_DIR/debug/telos"
artifact="$out/universe.telosc"
cargo build -p telos-cli --bin telos -j 2 2>&1 | tee "$out/compiler.log"
"$compiler" universe build --state "$out/state" --output "$artifact" --explain 2>&1 | tee "$out/universe.log"
"$here/../python/aegis/.venv/bin/python" "$a/qualify.py" \
    --compiler "$compiler" --universe "$artifact" \
    --evidence-dir "$out/cases" \
    --case native-typed-lowering --case native-lowering-overloads \
    --case native-lowering-gc --case native-lowering-nested \
    --case native-lowering-wrong-mapper --case native-lowering-nominal \
    --case nonidentity-map --case nonidentity-unsupported-generic \
    --case nonidentity-fixed --case nonidentity-nested \
    --case app-native-arguments --case app-native --case app-fourth-native \
    --case upstream-transform-wrong-result --case main 2>&1 | tee "$out/qualification.log"
