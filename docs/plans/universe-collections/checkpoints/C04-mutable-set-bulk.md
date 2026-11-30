# C04 — Mutable peer, set reuse, and bulk construction

## Acceptance objective

Complete the practical family around the validated persistent tree without forking balancing logic.

## Implementation source

Use `../source/universe/collection/mutable_btree_map.telos` and `../source/universe/collection/btree_set.telos` as the correctness-first source skeletons. The mutable draft deliberately wraps a persistent BTreeMap plus mutation-version state; this is an accepted baseline representation, not the final performance claim.

See `../architecture/implementation/mutation.md` for the staged move from this representation to optional fully mutable nodes and `../architecture/implementation/bulk-build.md` for Collect/sorted construction.

## C04.T1 — MutBTreeMap

Implement mutable insert/remove/clear using C03 search/balance policy.

Define mutation-version events precisely.

Recommended semantics:

- new key class: version increments;
- key removal: increments;
- non-empty clear: increments;
- mapped-value replacement not `===` old value: increments if observable iterator item changes;
- semantic no-op replacement: no increment;
- absent removal: no increment.

Ratify before freezing tests.

## C04.T2 — mutable iterator

Use path-stack traversal with expected mutation version.

Match existing MutMap behavior where sensible, including exhausted iterator handling.

## C04.T3 — freeze/thaw

Correctness first:

- `freeze` yields independent persistent semantics;
- `thaw`/from yields independent mutable semantics.

Then measure copying and evaluate ownership-transfer optimization separately.

## C04.T4 — BTreeSet peers

Reuse tree kernel.

Verify no duplicated balancing implementation.

## C04.T5 — bulk construction

Implement mutable-build-then-freeze for arbitrary `Collect`.

Add sorted-input builder only with explicit validation/proof and focused benchmarks.

## Exit criteria

All four types satisfy their API/property tests and shared-kernel architecture. Persistent/mutable conversion has no aliasing leak.
