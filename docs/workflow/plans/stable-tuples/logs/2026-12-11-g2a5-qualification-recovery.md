# G2a5 follow-up — semantic unit qualification recovery

HEAD `c444b3e76`, branch `feat/const-data`. Existing dirty and staged changes preserved. This is a qualification repair, not new construction authority or full G2/G1 completion.

## Changes

Reproduced five compilation errors in `cargo test -p telos-semantic --lib static_constant`: four outdated `export_callable_analysis_record` test invocations and one missing shadow-receiver helper. In `artifact/export/checked_body_roundtrip.rs` and `artifact/export/proof.rs`, supply `Some(&snapshot.data_semantics)` to the four invocations, matching production authority rather than disabling it. In `db/query.rs`, compile the reconstructed candidate helper and its shared shadow receiver implementation under `any(test, feature = "perf-observability")` rather than only the feature. The detached-candidate public diagnostic wrapper remains feature-gated.

## Verification (serial)

- `RUSTFLAGS='' cargo test -p telos-semantic --lib static_constant -j 2`: 9 passed, 0 failed, 808 filtered out. Includes the G2a4 manifest, stable-owner, required closure, exact key relocation, immutable dependency, and loaded-image regressions; also fingerprint and reconstruction coverage.
- Same freshly built unit-test binary, `body_dispatch_block_attribution_preserves_other_terminal_reasons --test-threads=1`: 1 passed (G2a5 direct assertions).
- Same binary, `reconstructed_candidate_from_independent_type_store_installs_in_shadow_receiver --test-threads=1`: 1 passed.
- Same binary, `callable_proof --test-threads=1`: 8 passed, including both corrected proof tests.
- Same binary, `source_send_facts_roundtrip_through_fresh_type_store --test-threads=1`: 1 passed.
- `git diff --check`: passed. 20 distinct unit tests passed. Existing warnings remain. No full unit-suite, workspace, release or perf-feature gate ran; prior integration results are not claimed as newly rerun.

## Next acceptance slice

The remaining G2a work is checked construction publication (spec 27, impl-spec 02) and static-callable/cycle authority (spec 20). `checker/expression.rs::synthesize_tuple_literal` currently computes conservative lane bounds and returns knowledge, without a per-entry durable construction plan. Publish owner-local source order, key/value sites, label classification and exact owner evidence, expansion mode/admission, coordinate proof and final type as one completed product. Model provisional publication after the existing sequence evidence lifecycle where inference is pending; integrate child roots, fingerprinting, relocation and both evaluator/lowerer consumers before declaring portable completion. Do not re-infer admission from AST shape.

Static initializer checking already returns `Awaiting` with query keys, but the ordinary body demand service in `session.rs` currently dispatches returned prerequisites only through the type-member service. Audit mixed StaticConstant/StaticDefinition prerequisites and cycle identity before extending this path; require exact owners, finite progress, selective replay, cancellation and cycle diagnostics. Avoid promoting reduced leaves to local ready imported roots. Static value/residual portability and G2b solver remain open.
