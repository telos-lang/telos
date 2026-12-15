# Native Range static value leaf, SV6 and semantic World V71

Branch feat/stable-tuples-closure, baseline 50f88bba8. Shared dirty worktree preserved. Debug builds, configured rustflags and sccache, CARGO_INCREMENTAL=0. No staging, commits, release builds, or pinned Universe replacement.

## Implementation

- StaticValueData::Range(Box<StaticRange>) is a distinct leaf with canonical interning, store-local and metered transactional relocation, ordinary Range type classification/domain, separate semantic equality and representation fingerprints, leaf traversal and logical-size accounting. Boxed payload avoids embedding endpoints inline in every value node.
- StaticRangeBound numeric equality uses exact integral conversion for cross Int/Float comparisons (not lossy floating conversion); signed zero hashes coherently with integer zero, NaN unequal even to itself. Representation identity retains Float bits and Int vs Float. Shared fingerprint uses presence and numeric tags.
- StaticValueV1::Range has independently optional tagged Int decimal/Float bit bounds and inclusive flag. SV6 accepts valid standalone Range payloads, including fractional endpoints; slice validity is separate. Graph validator rejects malformed canonical decimal, inclusive without upper and oversized endpoints. Relocation reuses bounded Int importer and charges boxed Range allocation. StaticExportContext and ordinary/frozen/shared semantic graph import paths updated. World V71 introduction gate checks legacy readers and fixture writers. Paired TypeGraphV1 rejects any Range row; direct exact/generic arguments and runtime-test carriers remain unsupported. TM28 metadata, attribute static value, surface value and runtime materialization projections explicitly reject rather than erase Range. No standalone Expr::Range evaluator admission yet.
- Existing V70 actual scalar candidate regression uses current world header and additionally genuine V70 legacy bytes. No change to executable V46/ABI21.

## Qualification

- Type-meta focused Range 5/5, full unit suite 14/14.
- Semantic store/relocation 2/2; static-value regression group 32/32 (before final extra export/frozen reconstruction assertions).
- Static-value graph codec suite 4/4, including SV6 legacy relabel rejection, genuine compatible SV5 bytes, malformed inclusivity/decimal/size controls.
- Stable Tuple hostile matrix 10/10, including V71 roundtrip, V70 legacy read/write, downgrade rejection and type-graph Range rejection.
- Existing V70 scalar argument semantic roundtrip 1/1.
- Combined debug core/corpus integration build passed.
- Strict pinned Universe corpus and dependent static key package both blocked before fixture execution by NativeCatalogFingerprintMismatch; current catalog differs from pinned artifact due concurrent native changes. Prior scratch Universe failure Transformation::lowered(using) documented in previous continuation. Last completed corpus 58/62, not a new result.
- Migration 38 fixtures / 527 canonical directives / zero drift; git diff --check passed.
- Final production graph export/frozen reconstruction regression passed (2/2 focused tests). See final-export.log.

## Next steps

1. Add dedicated TM metadata Range node with versioned schema, validated invariant, bounded endpoint decode, stable fingerprinting, import and runtime descriptor paths. Ordinary static constant metadata must not be rejected or represented as Tuple. Maintain separate exact-type/generic-value admission policy, including nested Range values.
2. Add standalone Expr::Range Work evaluation, evaluate lower then upper exactly once, charge payload bytes before interning. Extend checked Tuple RangeSlice static evaluation to accept any admitted static Range value, including module constants; no syntax-only authority. Integrate MaterializationDescriptor::Range and materialize_descriptor into native RangeObject (including GC roots, exact float bits, BigInt, omitted endpoints). Compile reads through ordinary static constant slot rather than capturing unportable native object constants. Test semantic aliases/invalid coordinates and source-free package materialization.
3. Add whole-module-constant Range key authority in checker/static_key_read.rs, tuple_calls.rs, semantic graph evidence and independent executable operand verification. Both endpoints and omission/inclusion belong to the complete constant read. No fabricated endpoint provenance. Validate dependency edits and hostile producer substitutions.
4. Reconcile concurrent native catalog/source contract and build matching scratch Universe before strict runtime qualification; do not bypass fingerprint checks.
5. Remaining erased bound reader and module variadic dispatch/inference, then G8. See prior range-value-kernel and explicit-static-generic-calls reports.
