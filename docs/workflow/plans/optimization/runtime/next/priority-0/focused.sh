#!/bin/sh
set -eu
: "${CARGO_TARGET_DIR:?use a dedicated scratch target}"
export RUSTFLAGS='' RUSTC_WRAPPER='' CARGO_INCREMENTAL=0
# Test fingerprints can differ from the tracked artifact. Refresh only a
# test-private copy, never the release guest or the checkout.
export TELOS_UNIVERSE_ARTIFACT="$CARGO_TARGET_DIR/test-universe.telosc"
export TELOS_UNIVERSE_STATE="$CARGO_TARGET_DIR/test-universe-state"
export TELOS_UNIVERSE_ARTIFACT_STRICT=0
cargo test --locked -p telos-core --lib --features runtime-counters -- --test-threads=1 \
    runtime_counters::tests:: \
    collection_counters_count_survivors_and_reclaimed_objects_after_reset \
    matching_probe_consumes_decline_and_resumes_at_its_decline_ip \
    any_raise_clears_an_armed_probe \
    bound_method_family_matches_labeled_setter_without_counting_rhs_as_index \
    input_quickening_input_quickening_records_physical_execution_and_policy_denial \
    route_miss_reports_the_first_empty_viable_frontier
cargo test --locked -p telos-core --lib --features opcode-histogram \
    histogram_names_pairs_and_warmup_reset_follow_the_numeric_opcode
