---
id: LANG010.C1.PR4
kind: prerequisite-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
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
