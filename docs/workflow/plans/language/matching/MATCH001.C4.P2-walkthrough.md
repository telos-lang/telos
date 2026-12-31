# MATCH001.C4.P2 Walkthrough — Ground Existential (`any Trait`) Runtime Membership Audit (`VERIFY-FIRST`)

## Audit Findings (`R12`)
Inspected:
- `telos-core/src/typing/conformance_environment.rs`: `RuntimeExistentialEvidenceRegistry` (lines 245–335) interns witness slots for *already-wrapped* `Object::Existential` carriers (`ExistentialCarrierObject { value, evidence }`). There is no global `(RuntimeClass, TraitRef)` runtime conformance lookup table.
- `telos-core/src/typing/membership.rs`: unwraps `Object::Existential` when testing concrete target types; it does not implement runtime trait-conformance queries for `TypeData::Existential`.
- `telos-semantic/src/checker/type_test.rs`:
  - Static `ProvenTrue` / `ProvenFalse` on `any Trait` already flow through `prove_membership` / `prove_disjoint` before `runtime_evidence`.
  - `type_is_ground` (line 781) returns `false` for `TypeData::Existential { .. }`, and `runtime_evidence` returns `Err(RuntimeUnavailable::Other(member))` — failing closed with an `Unsupported` diagnostic (never degrading to `false`).

## Outcome
Per Ruling `R12`, no speculative runtime conformance table was added. Fail-closed `RuntimeUnavailable` behavior is preserved and verified by `checker::type_test::tests` (3/3) and `semantic::capabilities::type_tests` (5/5).
