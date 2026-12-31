# COLL007.C1.P11 handoff

[Retained ordering](../../../workflow/plans/universe/collections/architecture/implementation/frozen-bilateral.md)
is available to [C2](../COLL007.C2-ordered-collections/CHECKPOINT.md).
Keep one order per lineage. Keep the compiler identity and the artifact
installation check together if the builtin factory moves. A new operator
body must retain both checked candidates, decline handling and validation.

Use a live-source CLI and the checkout's incremental state. From the root
run the following commands with a writable temporary output path.

```sh
export CARGO_INCREMENTAL=1 RUSTFLAGS='' RUSTC_WRAPPER='' RUST_MIN_STACK=33554432
export TELOS_UNIVERSE_SOURCE=live TELOS_UNIVERSE_LIVE_ROOT="$PWD/packages/universe/src"
export TELOS_UNIVERSE_STATE="$PWD/target/collections/.live-state"
cargo test --offline -p telos-semantic --test semantic -- class_method_forwards_its_declaration_bound_alongside_local_bounds projected_bound_header_uses_only_the_proven_item_type exact_header_witness_materializes_marker_source_and_correlated_prerequisite --test-threads=1
cargo test --offline -p telos-cli --test universe_edits --no-run
image="$(mktemp -d)/universe.telosc"
target/debug/telos universe build --state "$TELOS_UNIVERSE_STATE" --output "$image" --plain --explain
TELOS_UNIVERSE_ARTIFACT="$image" TELOS_UNIVERSE_ARTIFACT_STRICT=1 cargo test --offline -p telos-core --test core core_retained_order -- --nocapture
```

The CLI build target prepares the executable. It does not run the
`universe_edits` suite. Keep Cargo invocations serial. Disk pressure
interrupted linking during development. Retrying with the latest
incremental state succeeded.

The [walkthrough](COLL007.C1.P11-walkthrough.md) records the tested cases.
Remaining qualification includes replaced typed route arms, trait defaults
with nested requirements, world reclamation measurements and optimized
execution equivalence. R006 covers hash and equality lifetime separately.
