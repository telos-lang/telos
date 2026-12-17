#!/usr/bin/env bash
# Run only after canonical production succeeds on this candidate.
# Usage: qualify-source-denied.sh FRESH_UNIVERSE_PATH NEW_RECEIPT_DIRECTORY
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"
[[ "$(git branch --show-current)" == candidate/foundational-consolidation-20261216 ]]
[[ -z "$(git status --porcelain)" ]] || { echo "candidate must be committed and clean" >&2; exit 1; }
artifact="${1:?explicit freshly produced Universe artifact required}"
[[ -f "$artifact" ]]
artifact="$(cd "$(dirname "$artifact")" && pwd -P)/$(basename "$artifact")"
[[ "$artifact" != "$root/artifacts/universe.telosc" && ! "$artifact" -ef "$root/artifacts/universe.telosc" ]] || { echo "refusing pinned Universe" >&2; exit 1; }
out="${2:?new receipt directory required}"
mkdir "$out"
out="$(cd "$out" && pwd -P)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?reuse the stopped interception target cache}"
export CARGO_INCREMENTAL=0 TELOS_TEST_FULL_TELOSC_PATH="$artifact" TELOS_UNIVERSE_ARTIFACT="$artifact"
export TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1
git rev-parse HEAD > "$out/head.txt"
shasum -a 256 "$artifact" > "$out/universe-before.sha256"
tests=(
 stable_tuple_static_range_constants_survive_source_denied_roundtrip
 stable_tuple_whole_range_constant_source_denied_and_producer_substitution
 stable_tuple_export_fn_source_denied_roundtrip
 stable_tuple_spec41_g1_to_g7_source_denied_matrix
 stable_tuple_v46_scalar_arguments_survive_source_free_package
 stable_tuple_v47_checked_pack_forwarding_survives_source_free_package
 stable_tuple_v48_foreign_provider_source_denied_and_receiver_substitution
 stable_tuple_ordered_membership_executes_from_source_denied_package_chain
 stable_tuple_static_key_demand_reuses_source_denied_constant_owner
 stable_tuple_static_key_demand_executes_source_denied_definition_chain
 invocation_membership_survives_source_free_package_loading
)
failed=0
for test in "${tests[@]}"; do
 rc=0
 cargo test -p telos-core --test core "$test" -- --test-threads=1 > "$out/$test.log" 2>&1 || rc=$?
 printf '%s\n' "$rc" > "$out/$test.exit"
 if [[ "$rc" != 0 ]] || ! grep -q 'test result: ok. 1 passed; 0 failed' "$out/$test.log"; then
   failed=1
   echo "FAIL $test (exit $rc or test census mismatch)"
 else
   echo "PASS $test"
 fi
done
shasum -a 256 "$artifact" > "$out/universe-after.sha256"
cmp "$out/universe-before.sha256" "$out/universe-after.sha256"
[[ "$(git rev-parse HEAD)" == "$(cat "$out/head.txt")" ]]
[[ -z "$(git status --porcelain)" ]]
exit "$failed"
