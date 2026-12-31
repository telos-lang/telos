#!/bin/sh
set -eu
: "${CARGO_TARGET_DIR:?use the private target}"
cd "$(dirname "$CARGO_TARGET_DIR")/source"
export RUSTFLAGS='' RUSTC_WRAPPER='' CARGO_INCREMENTAL=0
export TELOS_UNIVERSE_ARTIFACT="$CARGO_TARGET_DIR/test-universe.telosc"
export TELOS_UNIVERSE_STATE="$CARGO_TARGET_DIR/test-universe-state"
export TELOS_UNIVERSE_ARTIFACT_STRICT=0
date -u
shasum -a 256 telos-core/src/typing/runtime_conformance.rs
case "$1" in
    lib)
        cargo test --offline --locked -p telos-core --lib -- --test-threads=1 \
            runtime_conformance::tests:: \
            call_entry_closed_recipes_reuse_environments_and_validate_parents \
            callee_return_integrity_checks_instantiated_generic_result_at_frame_finalization \
            dispatch_world_capture_retains_replaced_exact_binding
        ;;
    core)
        cargo test --offline --locked -p telos-core --test core -- --test-threads=1 \
            inherited_generic_method_runs_across_source_denied_packages \
            exact_variant_descriptor_survives_source_denied_artifact \
            value_classified_type_arguments_survive_source_denied_artifact
        ;;
    *) exit 1 ;;
esac
shasum -a 256 "$TELOS_UNIVERSE_ARTIFACT"
date -u
