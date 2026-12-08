# Lazy Iter fusion legality

State: provisional semantic contract for experiments/prototypes.

## Scope

This document governs fusion of canonical lazy `Iter` pipelines only. Eager collection deforestation is separate.

## Required identities

Fusion may not be admitted from selector spelling.

The compiler must establish the exact implementations for:

- source `iter` / source cursor behavior;
- every adapter constructor and `next` implementation;
- terminal implementation;
- callback target where callback specialization is attempted.

Dynamic callbacks may remain dynamic inside one fused traversal if traversal semantics are otherwise exact.

## Evaluation invariants

A fused traversal must preserve:

- source item order;
- number of source pulls;
- callback invocation count;
- callback order;
- exactly-once evaluation of callback arguments;
- short-circuit termination;
- sticky exhaustion where observable;
- error timing/order;
- mutation visibility;
- non-local return behavior;
- fiber yield/suspension and reentry;
- generic/conformance evidence;
- GC/root lifetime.

## Adapter laws for initial linear lane

### map

For each yielded upstream item, mapper executes exactly once before downstream consumer.

### filter

Predicate executes exactly once per upstream yielded item. Rejected values produce no downstream mapper/consumer call.

A direct consumer-passing lowering may implement rejection as loop continue.

An internal Step lowering may represent it as Skip.

### take

A non-positive exhausted count must not pull upstream. Existing `take(0)` fixture establishes this observable law.

### inspect

Callback effect occurs before the original value is yielded downstream.

## Terminal laws

### fold

Reducer executes once for every value yielded by the adapter chain, left-to-right.

### find/any/all/none

Stop source consumption immediately at the first decisive result.

Later source/callback operations must not execute.

## Source-specific legality

### Vector

Preferred first source. Immutable storage removes source-mutation aliasing. Preserve indexed element order and exact extent.

### List

ListIter reads live size/storage until it first observes exhaustion, then `_done` makes exhaustion sticky. Fused code must preserve append/remove effects that occur through callbacks before exhaustion unless non-alias/mutation proof removes that possibility.

### Array

Length is fixed but elements are mutable. Future element reads must occur after preceding callback effects.

### Range

Preserve first-pull validation and exact error timing for absent/nonintegral/descending bounds.

### Map/Set

Preserve native encounter-order cursor semantics and public product behavior. Use T0047 trusted cursor authority for nonescaping product elision; do not reimplement cursor traversal under HOF.

## Non-local returns

A callback containing a Telos non-local return cannot initially be body-inlined into a worker whose frame is not the callback's home activation.

Traversal fusion may still preserve the ordinary Block callback call.

Callback body specialization must initially decline this case.

## Suspension/reentry

Callbacks may yield/suspend. A fused representation must retain all live source/adapter state across reentry exactly as ordinary objects would.

The first body-specializing prototype may exclude suspension if no explicit state representation is available. A compiler-only Step/state representation may later help.

## Failure mode

Any missing legality fact means ordinary lazy Iter objects and calls remain. Fusion is an optimization, never semantic authority.
