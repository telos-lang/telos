---
id: LANG010.C1.PR4
kind: prerequisite-plan
status: COMPLETED
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# Publish stored-property accessor signatures

P2.T9 reaches a separate Universe publication failure after PR3: the
`OpenMode.name` stored-property getter appears in dispatch without a canonical
callable signature. Source inspection points to generated stored-property
signatures being retained only in the declaration-surface projection.

## Fixed boundaries

- Callable signature authority belongs to the semantic declaration/query
  layer, not artifact export or dispatch reconstruction. Use the existing
  stored-property semantics and canonical query ownership; do not create a
  parallel source of truth.
- Preserve getter and writable-setter identities, types, backing-field
  validation, diagnostics, incremental invalidation, and cold-analysis parity.
  Do not change the trait or property language rules.
- This is an independent prerequisite. P2 remains blocked and the committed
  Universe artifact must remain untouched.

## Work and gates

2026-11-05 amendment: include `db/fingerprint.rs`, canonical-image freeze, and
portable query projection in the publication change. Fingerprint stored-property
relationships and the sorted full generated signatures as part of the owning
product. Freeze must check the same product against final snapshot signatures.
Add incremental/cold coverage for backing changes and signature changes hidden
by dispatch projection. Portable callable-signature rows remain authoritative
for source-free queries.

1. Reproduce the missing canonical getter and setter signatures with a focused
   semantic fixture whose existing dispatch surface exposes them. Confirm the
   canonical query and dependency path before editing.
2. Publish accessors through the owning semantic signature query and update
   callable inventory and invalidation as needed. Cover missing or invalid
   backing fields and source changes without inventing signatures.
3. Run focused getter/setter and incremental-versus-cold checks. Record actual
   results and any independent failure. A separate package acceptance retry is
   warranted only after this prerequisite's focused gates pass.

Escalate any need to change property semantics, canonical identity, query
ownership, or artifact validation beyond this plan.

## Resolution (2026-11-05)

- `DeclarationSurfaceProduct.generated_callable_signatures` (sorted by
  `CallableId`) is the single publication point for stored-property and
  delegation accessors; `query_declaration_surface` captures them from
  `register_class_surface`, and `publish_generated_declaration_callable_signatures`
  mirrors them into `QueryKey::CallableSignature` rows that depend on the surface.
- Portable identity: the generated stored-property accessor ids are exactly the
  getter/setter ids recorded in `surface.stored_properties`, which the surface
  fingerprint now hashes (backing field, accessor ids, backing origin). The
  surface product fingerprint
  (`declaration_surface_with_generated_product_fingerprint`) also folds in the
  full signature fingerprints resolved through those ids, so live, aggregate
  (freeze) and portable derivations agree without recovering ids from reverse
  dependency edges. Portable callable-signature rows remain the source-free
  authority; the portable surface product carries no signature copies.
  Delegation accessors keep their projection in the surface fingerprint only.
- Session retires stale generated rows on surface rework/removal and rebuilds
  owning surfaces after inferred-property refinement.
- Stored-property path now emits `DelegationFieldTypeRequired` for an untyped,
  uninitialized `via` backing field and `ImplMemberConflict` for accessor/explicit
  collisions.
- Gate: `capabilities::traits` PR4 tests and
  `incremental::associated_types` pass (12 tests).
