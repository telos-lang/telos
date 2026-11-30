---
id: LANG010.C1.PR1
kind: prerequisite-planning-brief
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
blocks: LANG010.C1.P1 G1
---

# LANG010.C1.PR1 — CanonicalIterable selector resolution

## Objective

Resolve the three `CanonicalIterable` conformance failures without widening
P1. The result must identify the required source/API or specification change
before implementation receives a patch-grade plan.

## Live evidence

The strict P1 gate reports incomplete `CanonicalIterable` conformances for
`Map`, `IndexedDict`, and `StringByteSequence`:

- [`Map`](../../../../packages/universe/src/collections/map.telos) exposes key
  membership through `contains(K)`; its conformance uses
  `contains((key: K, value: V))` for entry membership.
- [`IndexedDict`](../../../../packages/universe/src/collections/indexed_dict.telos)
  also exposes `contains(K)` and declares an entry-valued `contains` witness.
- [`StringByteSequence`](../../../../packages/universe/src/scalar/string.telos)
  accepts an `Option<Int>` callback, while the conformance requires an `Int`
  callback.

The [trait specification](../../../spec/lang/objects/traits.md) says that an
incompatible inherent callable with the same selector makes the conformance
invalid. The regression in
[`queries.rs`](../../../../telos-semantic/tests/semantic/impls/queries.rs)
preserves that rule. Explicit witnesses do not override the conflict under
current semantics.

## Decision work

Before implementation, decide how to resolve each collision:

1. Determine whether the collection APIs should change while preserving the
   current trait rule. Review the key-membership API, entry-membership API, and
   byte-sequence callback contract, along with affected callers and migration
   needs.
2. If changing trait witness semantics remains under consideration, specify
   the behavior for ordinary lookup, generic trait dispatch, callable
   references, ambiguity, reflection, and witness identity. Such a change
   requires an accepted specification amendment before implementation.
3. Record the approved compatibility and migration scope. Do not infer it from
   the conformance failures alone.

This brief does not choose an API migration or a trait-model change.

## Boundaries and exit criteria

Keep `LANG010.C1.P1` bounded and its strict G1 gate unchanged. Do not reorder
conformance witness selection to make these cases pass. Keep `Testable<B>`,
relational static execution, artifact refresh, and unrelated collection work
outside PR1.

After the decision, write a patch-grade implementation plan. Its focused
coverage must exercise each affected conformance and approved compatibility
behavior. PR1 is complete for P1 only when the exact strict G1 gate reports no
remaining `CanonicalIterable` errors; P1's artifact-currentness gate still
waits for zero errors overall.

## Decision and result (2026-11-05, user-approved)

- `Map` and `IndexedDict` key membership is now `hasKey(_)`; the inherent
  `contains(K)` (both) and `includes(K)` (`Map`) are removed so the
  `CanonicalIterable` entry-membership witnesses no longer collide. Breaking
  API change; Map/IndexedDict fixtures in `telos-core/tests/fixtures/language`
  and `core/collections/indexed_dict.rs` were migrated by receiver name.
- `StringByteSequence`'s inherent `each((Option<Int>) -> Unit)` is renamed
  `eachOptionalByte(_)` (Telos has no nil; absence is `Option`). The trait
  witness `each((Int) -> Unit)` is now the only `each`.
- Evidence: the strict Universe analysis gate dropped from 4 to 1 error; the
  three `Iterable` conformance errors are gone, none added.
- Not verified: migrated fixtures and the language corpus cannot run until the
  Universe bootstrap works (blocked by PR2). Other callers and docs that use
  `Map.contains/includes` may remain; grep docs/examples before closing.
