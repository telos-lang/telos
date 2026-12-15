# Stable Tuples continuation: native Range and whole-constant authority

Date: 2026-12-15. Worktree: const-data; branch feat/stable-tuples-closure. Existing concurrent changes retained. Debug builds, configured Rust flags and sccache, CARGO_INCREMENTAL=0; no shared artifact replacement or admission bypass.

## P1: Native Range

The isolated kernel witness `modules::static_constant::tests::static_range_native_kernel_materialization_and_gc` passes. It verifies genuine Range heap identity, two arbitrary-precision endpoints, GC tracing, omitted lower bound, signed-zero Float bits, inclusive flag, and one returned temporary root (no leaked endpoint roots). The initial witness incorrectly expected zero returned roots; its original failure is preserved in `kernel-range-initial.log` and the corrected result in `kernel-range.log`.

Full source-denied P1 and P2 witnesses compile but fail before package execution because the pinned Universe artifact reports NativeCatalogFingerprintMismatch. An independent scratch Universe construction reports SemanticAnalysisFailed(Blocked(UnknownType(InferenceBlocked))). Neither failure is evidence of a Range execution failure. No source-denied package behavior is claimed as qualified.

## P2: Whole-constant Range

- `telos-semantic/src/checker/static_key_read.rs`, `core_surface/tuple_calls.rs`: acquire the selected static constant through the existing dependency mechanism, preserve its canonical payload and identity, derive integral coordinate terms separately, replay the slice calculus, retain unavailable-static status for non-integral endpoints, and recheck the authoritative reduced leaf against the current prefix.
- `telos-compiler-artifact/src/semantic/world.rs`: semantic world V72 adds RangeModuleConstant with canonical symbol, payload and optional coordinate terms. Validate selected storage/dependency, payload equality, exact terms, omitted endpoints and inclusion. Reject V71 downgrade/relabel; retain legacy V71 Range graph support. TM29/SV6/V46/ABI21 remain unchanged.
- `telos-semantic/src/artifact/{export,import,roots}.rs`, `db/fingerprint.rs`: register roots, project and relocate the evidence with allocation accounting, fingerprint and replay the result.
- `telos-core/src/chunk/tuple_key.rs`, `compiler/lib/scope.rs`, `artifact/{validate.rs,validate/tuple_flow.rs}`, `modules/semantic_lowering.rs`: bind executable producer to the exact local LoadStaticConstant or linked GetLinked canonical owner/name; reuse the derived Range slice result recipe, not independent endpoint producer identities.

Focused semantic source witness, V72 export/import witness, and separately compiled cross-module semantic witness passed. The cross-module witness selects a renamed import through the provider canonical constant identity and observes callable invalidation and precise result changes after a provider edit. The static-constant regression suite passed 48/48 before that additional cross-module witness was added; the new witness passed 1/1 separately. Source witness covers alias, edit, open, descending, fractional and shadowed runtime cases. V72 witness covers two downgrade paths and five evidence mutations (identity, representation, term, inclusion and omitted endpoint). The stable tuple hostile matrix passes 10/10, including genuine V71 compatibility. Core debug check and integration-test compilation pass; package witness census confirms both source-denied tests are compiled.

A separate package witness `stable_tuple_whole_range_constant_source_denied_and_producer_substitution` attempts to substitute a different module constant with equal integral coordinates but different endpoint representation. Rejection and original execution cannot yet be observed because Universe admission fails first. Linked executable behavior likewise remains unqualified. General evidence-stripping and remaining authority boundaries are not claimed closed by this tranche.

## Next

Restore a compatible Universe artifact using canonical production, then run both compiled source-denied witnesses (including actual producer substitution rejection), qualify the cross-package linked producer path, and rerun the canonical corpus. No fixture expectations changed (38 fixtures, 527 directives, zero drift). No new full corpus count; last completed census remains 58/62. Release builds and staging/committing deferred.
