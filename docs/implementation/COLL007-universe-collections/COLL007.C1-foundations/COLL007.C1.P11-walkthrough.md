# COLL007.C1.P11 retained ordering

Work started at `201284b75` on `candidate/foundational-consolidation-20261216`
with local edits. The user requested R001 through the compiler and runtime
before ordered integration. [R001](../../../workflow/plans/universe/collections/DECISIONS.md)
records the choice and its lifetime cost.

## Implementation

The [source wrapper](../../../../packages/universe/src/collection/btree_order.telos)
defines the comparison once as a real generic operator. The compiler uses
the normal semantic bilateral plan, including both orientations and the
private decline continuation. Only the canonical builtin capture method
acquires a [retained operation](../../../../telos-core/src/vm/retained_bilateral.rs).
Its block holds lexical type and conformance environments. Both lookups use
the captured immutable world, including the test for a more specific
reflected method. Ordinary calls outside the operator see current behavior.

The executable carries the stable factory identity and nested prototype.
The validator checks that the installed method agrees with that identity.
The reader checks the binary operation before enabling acquisition.
The writer rejects a comparison already bound to a runtime world.
An earlier development image lacked the factory identity. The incremental
builder rejected that image and rebuilt its 271 modules. A second build
reused all 271 modules, recomputed zero queries and produced identical bytes.

## Evidence across generic calls

Class-side bodies need their declaration's bounds alongside method bounds.
For a projected item such as `<I as Iterate>::Item`, the semantic layer
normalizes the source and implied obligation in the caller's proof context.
A different subject still fails. The executable validator and emitter share
the same checked specialization, including receiver and selected evidence.
The validator follows selected trait calls through their invocation pool.

A user-defined ordered key exposed a second boundary. A generated factory
sent only its direct slots to its initializer. The activation reported
`SourceProof(Missing)`. The compiler now checks the paired declarations'
complete layouts in the same type store and forwards the inherited slots
too. The reader verifies the installed factory, paired specialized send,
selector, count and slot order. A synthetic send has no source call body.

## Focused results

- Three semantic tests passed. They cover declaration and method bounds
  together, projected evidence with a wrong-subject rejection, and an
  existing exact header prerequisite.
- The [core regression](../../../../telos-core/tests/core/collections/retained_order.rs)
  passed against the rebuilt, strictly selected builtin image. It publishes
  replacement direct and reflected behavior, forces collection, then checks
  an old root, a child, an initially empty lineage, freeze and thaw, heaps
  and newly acquired orders. It checks subclass preference, decline in
  either direction, exhaustion, equal representatives and Unordered.
- The ordered CLI consumer compiled and ran in separate processes with
  source bootstrap denied. The core test verified the local source
  digest as part of strict artifact selection.

The focused gates establish IMPLEMENTED and FOCUSED_TESTED for this plan.
The broader route, resource and optimization matrix remains separate.
