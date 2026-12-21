# G2 Tuple construction authority and V60 (in progress)

Checkout: `feat/const-data`, shared dirty worktree. G2 remains open.

## Implemented boundary

The inherited work registers Tuple construction result and contribution types
as portable type roots. Fixed Tuple construction retains execution authority
when exact scalar or result types are unavailable. Expression publication no
longer discards that authority solely because the result is Dynamic. When an
inference owner is rejected, fixed contributions may retain degraded authority:
scalar and result type claims are erased, exact computed labels become runtime
keys, and literal labels remain exact. Expansion-bearing products fail closed.
The Universe `mutable_bag` Dynamic payload and `range_map` inference-sensitive
Tuple were the implementation examples that exposed these boundaries.

Semantic World V60 records optional exact type claims. V58 and V59 retain their
mandatory-type wire layout; the decoder upgrades those types to `Some`. V59's
open-kinded-lane gate remains unchanged. Current-format validation accepts an
omitted claim and authenticates each positive claim. Static residuals still
require a result type; anonymous-product optimization still requires exact
result evidence.

## Evidence

- `RUST_MIN_STACK=16777216 cargo check -p telos-core -j 2`: PASS.
- `RUST_MIN_STACK=16777216 cargo test -p telos-compiler-artifact --lib v58_v59_legacy_tuple_rows_upgrade_mandatory_types -j 2 -- --nocapture`: PASS, 1 test. This exercises the actual legacy row encoding and checks both versions, positional and labeled types, labels, and expansion admission. Full legacy-world import remains untested.
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib tuple_products_preserve_inference_independent_runtime_authority -j 2 -- --nocapture`: PASS, 1 test, including literal/computed label and scalar claim handling.
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib rejected_inference_never_fabricates_expansion_authority -j 2 -- --nocapture`: PASS, 1 test.
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib v60_callable_tuple_construction_rows_round_trip_and_reject_mutations -j 2 -- --nocapture`: PASS, 1 test, including Dynamic payload export/import, omitted claims, hostile positive claims and an invalid expansion-admission pair.
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --test core stable_tuple_exact_symbol_and_computed_key_lowering_agree_at_runtime -j 2 -- --nocapture`: PASS, 1 test. The pre-migration Universe artifact failed legacy decoding and was rebuilt through the normal incremental path.
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --test core stable_tuple_static_key_demand_executes_source_denied_definition_chain -j 2 -- --nocapture`: PASS, 1 test.
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --test core stable_tuple_dynamic_payload_constructs_a_tuple_at_runtime -j 2 -- --nocapture`: PASS, 1 test, including direct Tuple and Pack view assertions.
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --lib labeled_tuple_static_value_membership_checks_order_and_both_lanes -j 2 -- --nocapture`: PASS, 1 test. It covers both lanes, order, renamed labels, Pack rejection and total-value traversal.
- `RUST_MIN_STACK=33554432 target/debug/deps/telos_core-cb0f88d51d06abf5 labeled_tuple_singleton_plan_preserves_both_ordered_lanes --nocapture`: PASS, 1 test, using the freshly built core lib-test binary. The equivalent Cargo invocation was canceled while waiting on another process's target lock.

- `RUST_MIN_STACK=33554432 cargo test -p telos-core --lib static_labeled_tuple_materializes_both_ordered_lanes -j 2 -- --nocapture`: PASS, 1 test; materialized Tuple retains both lanes and is not a Pack.
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --lib labeled_tuple_static_value_reconstruction_preserves_lanes -j 2 -- --nocapture`: PASS, 1 test; relation reconstruction retains lane order and values.
- `RUST_MIN_STACK=16777216 cargo test -p telos-compiler-artifact --test static_value_test metadata_labeled_tuple_round_trips_through_static_value_graph -j 2 -- --nocapture`: PASS, 1 test; metadata lanes survive artifact encoding and decoding.
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --test core stable_tuple_ -j 2 -- --nocapture --test-threads=1 -Z unstable-options --fail-fast`: PASS, 7 tests, including three source-denied package cases. The first attempt stopped on the duplicate-key fixture because `interpret_source` does not supply checked Tuple lowering. Moving the fixture to resolved-world compilation preserved its runtime duplicate and side-effect assertions; its focused rerun and the seven-test suite passed.
- The new `tuple_without_result_type_reduces_but_cannot_create_residual` integration test passed in an isolated temporary Cargo harness at `/tmp/telos-g2-static-AHWi9k`, using the live source and a separately resolved offline lockfile. It verifies concrete reduction and `UnsupportedExpression` for a residual without result type evidence. The regular `telos-semantic --test semantic` target did not compile: `tests/semantic/impls/bodies.rs:75` lacks arms for the concurrent `OpenTypePack` and `OpenLabeledTypePack` variants. The first attempt also found a local assertion typo, which was corrected before the isolated pass. On follow-up, the open-pack parameter graph match was updated to traverse fixed entries and typed remainders. `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --test semantic impl_parameter_graph_visits_open_pack_elements_and_remainders -j 2 -- --nocapture` and `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --test semantic tuple_without_result_type_reduces_but_cannot_create_residual -j 2 -- --nocapture` both passed, one test each, through the normal integration target.

## Remaining / Open gates

- **G2a7 (Tuple construction authority and V60):** `IMPLEMENTED` + `FOCUSED_TESTED`. All G2a7 qualification gaps from this tranche are now covered:
  - Compiled rejected-inference regression (`stable_tuple_rejected_inference_keeps_construction_without_type_claims`): verifies `result_type == None` and erased `value_type == None` on `(dyn_id(1), count: 2)` while runtime Tuple execution succeeds (with a non-generic control retaining `Some` types).
  - Computed-key downgrade end-to-end regression (`stable_tuple_rejected_inference_downgrades_computed_key_reservation_and_validation`): verifies `Exact { key_expression: Some(_) }` downgrades to `Runtime { key_expression }`, key execution precedes payload effects, runtime Symbol validation rejects non-Symbol keys before payload effects, duplicate label reservation fails before payload effects, and expansion-bearing Tuples fail closed without publishing authority.
  - Full V58/V59 Semantic World decode and import (`v58_v59_world_import_upgrades_mandatory_tuple_types`): splices real V58/V59 mandatory-type Tuple rows into an encoded world via `#[doc(hidden)] encode_legacy_tuple_construction_rows`, verifies decode and `validate_and_import_semantic_world` parity against V60, rejects V57 headers and forged type IDs, and preserves the V59 open-kinded-lane boundary.
- **Open outside G2a7 (G2 not yet fully complete):** G2b (kinded open lanes, complete binder/rest adapters, correlated complete lanes), external callable execution / full cross-package source-denied acquisition, general static-owner scheduling, full `StaticValueNode::LabeledTuple` portability matrix, and full G1/G2 workspace/release qualification.

## Continuation Evidence

- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib v58_v59_world_import -j 2 -- --nocapture`: PASS, 1 test (`v58_v59_world_import_upgrades_mandatory_tuple_types`, 830 filtered out).
- `RUST_MIN_STACK=33554432 cargo test -p telos-core --test core stable_tuple_ -j 2 -- --nocapture --test-threads=1 -Z unstable-options --fail-fast`: PASS, 9 tests (1476 filtered out), including `stable_tuple_rejected_inference_keeps_construction_without_type_claims`, `stable_tuple_rejected_inference_downgrades_computed_key_reservation_and_validation`, and the 3 source-denied package cases.
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib v60_callable_tuple_construction_rows_round_trip_and_reject_mutations -j 2 -- --nocapture`: PASS, 1 test (830 filtered out).
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib rejected_inference_never_fabricates_expansion_authority -j 2 -- --nocapture`: PASS, 1 test (830 filtered out).
- `RUST_MIN_STACK=16777216 cargo test -p telos-compiler-artifact --lib v58_v59_legacy_tuple_rows_upgrade_mandatory_types -j 2 -- --nocapture`: PASS, 1 test (72 filtered out).
- `git diff --check -- telos-compiler-artifact/src/semantic/world.rs telos-semantic/src/artifact/export.rs telos-core/tests/core/language/data_e2e.rs telos-core/tests/core/collections/outgoing_packs_completion.rs`: PASS.

The shared worktree and its pre-existing staged files were preserved; no staging, commit or push was performed. The Universe artifact (`artifacts/universe.telosc`) was refreshed by the runtime tests and remains a modified generated file, not a delivery claim.
