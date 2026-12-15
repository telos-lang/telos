# Boundary A r3 — bootstrap query localization

Base: qualification candidate 83af83e16, frozen foundation recovery
7a1087731. The moving foundation remains independent; last observed
HEAD 358139474. No active foundational source or index was changed.

## Findings and executed witnesses

1. Pre-rollback instrumentation identifies exactly one current-revision
   non-ready query: `GenericConformance(Any, EmbedReal)`. TypeId(3) is
   the reserved canonical top type. All 48 retained dependency fingerprints
   match current authority; this is not stale publication. Initial failure
   propagates from trait callable-body analysis (instrumented session.rs).
2. `checker/algebraic_realization.rs::classify_realization_candidate`
   speculatively requests real embedding even for a scalar checked against
   Any. Ordinary top-type admission needs no conversion. Retain the narrow
   Any guard in ab6ddbd93. Focused existing scalar classifier unit extended
   with Any rejection and distinct Float target positive control: 1/1 passed.
   This tests candidate classification, not a successful Float embedding.
3. The cold canonical compiler-product test advances past the first blocked
   owner but fails with `K |= EmbedReal`, in `Map.removingAll(_)`,
   `packages/universe/src/collection/map.telos`, byte range 5703..5706 (`key`).
   In the failed revision the key is `Parameter(TypeParameterId(215))`,
   displayed T, while expected K is `Parameter(TypeParameterId(105))`.
   The lexical constraints are K |= Hash, I |= Iterate, and the canonical
   associated-item equality to K. Exact trace: bootstrap-scalar-source.log.
   The parameter coordinates are process-local; identify the stable owner
   before attributing T to Option or another generic declaration.
4. Reusing the existing lexical equality helper alone did NOT clear the
   second block; the experimental change was removed. Its additional unit
   test also failed to compile (wrong TypeStore method). An earlier diagnostic
   build failed because body_range was not in scope; retry succeeded. All
   attempts are preserved as receipts, not counted as passing tests.

No proof result, negative authority, budget, schema, or artifact validation
was weakened. Temporary tracing has been removed from production sources;
exact diagnostic patches are archived here. The last test driver in the
stopped interception target is diagnostic-instrumented; do not treat it
as a clean candidate binary. Rebuild before further qualification.

## Required next investigation (coordinate with Tuple/proof owners)

Trace `Option::Some(key)` pattern analysis for `it.next`, starting in
`checker/pattern.rs` / case pattern and associated-type normalization paths
(locations to verify in current tree). Authenticate the exact selected
Option case specialization and its field's substituted type, the iterator
cursor/item projection, and lexical equality chain from Iterate's header:
`<Self::Cursor as Iter>::Item == Self::Item`, then `I::Item == K`.
Record stable parameter owners, checked enum application and binding type
before/after refinement. Do not coerce T to K or drop the unresolved proof
just to bootstrap. If the binding is already semantically valid but its
representation is not normalized, reuse existing checked normalization
and proof-dependency machinery. If a genuine embedding is needed, preserve
its exact proof outcome. Add a focused witness independent of full Universe,
then retry canonical source construction. Minimal source budget limit and
pinned artifact compatibility remain separate open blockers.

## Newer foundation reconciliation

Compared source blobs for commits c963a98bb, d1847940e, 358139474 against
recovery 7a1087731 and latest committed HEAD. Of the 48 Rust/source paths
changed by the checked-pack commit, 27 are already identical to latest and
21 overlap the recovery snapshot. The two newer controlled-substitution
files also overlap (23 distinct overlapping source paths); five other
controlled-substitution paths already match. These are comparisons, not
merge approvals. Refresh the checkpoint and selectively requalify after
owner coordination; no wholesale replacement of the recovery source.

Source-denied cross-feature gate remains closed. P4 remains deferred.
