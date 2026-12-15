#!/usr/bin/env bash
# Run only on the isolated consolidation candidate after a fresh successful Universe build.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"
[[ "$(git branch --show-current)" == candidate/boundary-a-p123-20261215 ]]
artifact="${1:?explicit fresh Universe artifact path required}"
[[ -f "$artifact" ]]
artifact="$(cd "$(dirname "$artifact")" && pwd)/$(basename "$artifact")"
[[ "$artifact" != "$root/artifacts/universe.telosc" ]]
out="${2:?fresh evidence directory required}"
mkdir "$out"
out="$(cd "$out" && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?use stopped interception or dedicated isolated target directory}"
export TELOS_TEST_FULL_TELOSC_PATH="$artifact" TELOS_UNIVERSE_ARTIFACT="$artifact" TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1
shasum -a 256 "$artifact" > "$out/universe-sha256-before.txt"
git rev-parse HEAD > "$out/head.txt"
cargo test -p telos-core --test core -j 2 -- \
  stable_tuple_static_range_constants_survive_source_denied_roundtrip \
  stable_tuple_whole_range_constant_source_denied_and_producer_substitution \
  stable_tuple_export_fn_source_denied_roundtrip \
  stable_tuple_spec41_g1_to_g7_source_denied_matrix \
  stable_tuple_v46_scalar_arguments_survive_source_free_package \
  stable_tuple_v47_checked_pack_forwarding_survives_source_free_package \
  invocation_membership_survives_source_free_package_loading \
  --nocapture --test-threads=1 2>&1 | tee "$out/source-denied.log"
grep -F '7 passed; 0 failed' "$out/source-denied.log"
shasum -a 256 "$artifact" > "$out/universe-sha256-after.txt"
cmp "$out/universe-sha256-before.txt" "$out/universe-sha256-after.txt"
