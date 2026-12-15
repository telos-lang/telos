# TM29 Range metadata admission and constant evaluation

Branch: feat/stable-tuples-closure; baseline: 50f88bba8. Work on the existing dirty const-data tree. Debug only, configured Rust flags and sccache, CARGO_INCREMENTAL=0. No staging, commits, fixture changes, pinned Universe replacement, or shared build-directory cleanup.

## Live baseline

The live tree already contained TM29 Range metadata nodes, SV6 conversions, standalone Expr::Range evaluation, native Range materialization, and static-slot read lowering when this tranche began. These are inherited changes, not newly implemented in this tranche.

## Changes

- `telos-semantic/src/types/store.rs`: reject direct and transitively nested Range values before pairing a static argument or exact type into TypeStore. Composite traversal uses existing value_edges with DAG deduplication; scalar roots avoid traversal. Also fail closed on Range during paired-store reconstruction validation.
- `telos-type-meta/src/validate.rs`: propagate Range non-admission marker across ordinary value graph for exact and applied/static-data type arguments; preserve ordinary metadata admission. Include labeled Tuple lanes in value-type bound and topological checks. Charge scratch vector to existing allocation ledger.
- `telos-type-meta/tests/schema_compat.rs`: extend TM29 witness with nested Range metadata admission, direct/nested exact-type rejection, and malformed labeled Tuple cycle rejection.
- `telos-semantic/tests/semantic/foundations/static_constants.rs`: source-level standalone Range, inclusive fractional bounds, open bound, aliases, same-width dependency edit, old snapshot isolation, unrelated constant reuse.
- `telos-core/src/artifact/capture.rs`: correct missing Range match in attribute-only portable descriptor projection. Projection is now fallible, recursively rejecting direct or nested unsupported Range in attributes without inventing a representation or extending the attribute schema.
- `telos-core/tests/core/modules/stable_tuple_qualification.rs`: add source-denied runtime witness for class identity, alias, fractional endpoints, arbitrary-precision endpoints and open bounds.

## Confirmed qualification

- TM29 focused witness: 1/1; metadata schema compatibility: 32/32.
- Semantic focused unit tests: 3/3, including new nested-paired-value guard.
- Standalone Range constant/alias integration: 1/1 on same-width edit. Initial source-length-changing edit passed payload and snapshot checks but failed unrelated Arc identity; preserved original log. Recheck isolates dependency invalidation from changed later source coordinates.
- Expectation migration: 38 fixtures, 527 directives, zero drift. git diff --check passed.
- Initial core build found incomplete attribute descriptor projection; preserved compiler error log. Corrected projection is intentionally fail-closed.

## Next

- Broad static-constant suite completed: 47/47 passed (183.57s). Corrected core debug test build succeeded. Strict source-denied Range witness blocked before execution by NativeCatalogFingerprintMismatch against the existing Universe artifact. Independent scratch Universe construction also failed before package execution: SemanticAnalysisFailed(Blocked(UnknownType(InferenceBlocked))). See core-range.log and scratch-universe.log. No shared Universe replacement or admission bypass. Restore compatible Universe production before rerunning both source-denied witnesses; native Range runtime behavior remains unqualified.
- Audit associated static-domain owner environments for the same Range exclusion, and qualify attribute descriptor rejection directly.
- Whole-constant Range key evidence: use a distinct source key origin carrying StaticConstantId and canonical StaticRange (not two fabricated endpoint origins). Authenticate binding and exact current reduced payload through prefix replay; append versioned semantic-world evidence; preserve exact Float bits and omission/inclusion in provenance independently of integral coordinate normalization. Independently validate executable producer against the resolved static constant read and portable value, not only result shape. Existing RangeExact endpoint path remains unchanged.
- Then erased bound callable compatibility, module rest-domain resolution/inference and G8 qualification. Last completed canonical corpus remains 58/62; not requalified here. Release builds deferred.
