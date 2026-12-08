# Telos Iter architecture

Source-confirmed against `feat/const-data` HEAD `89fa9338f45d`, 2026-12-08.

## Protocol

`packages/universe/src/iteration/iter.telos` defines:

```text
trait Iter {
  type Item
  next -> Option<Self::Item>
  ...
}
```

Adapters are ordinary Telos classes.

## Adapter representation

`MappedIter<I,U>` stores mutable upstream iterator, mapper callback and done flag.

`FilterIter<I>` stores mutable upstream iterator, predicate callback and done flag.

`TakeIter<I>` stores mutable upstream iterator, remaining count and done flag.

`InspectIter<I>` stores mutable upstream iterator, callback and done flag.

Each `next` method pulls from `_upstream.next`, checks `Option`, and invokes its callback where required.

A nested pipeline therefore has a structural shape analogous to:

```text
TakeIter<
  FilterIter<
    MappedIter<
      SourceIter,
      Mapper
    >
  >
>
```

but each layer is a Telos object/protocol activation rather than Rust's monomorphized generic value.

## Terminal traversal

`Iterate` default methods in `iteration/iterate.telos` implement `each`, `find`, `any`, `all`, `fold`, `reduce`, `toList` and related terminals as explicit loops over:

```text
it.next
step.isSome
step.unwrap
callback.call(...)
```

This is a strong architectural match for the Rust research: Telos already has lazy adapter composition, but currently exposes repeated iterator protocol, Option, callback and adapter representation costs to the compiler/runtime.

## Optimization opportunity

The first fusion target should not require inventing a public stream abstraction. The existing `Iter` layer already supplies the semantic state-machine contract.

Research should determine whether compiler specialization can lower a known adapter chain plus terminal into an internal consumer/source loop while preserving:

- exact adapter order;
- `take(0)` non-consumption;
- sticky exhaustion;
- callback execution count/order;
- source-specific mutation/live-view rules;
- errors and suspension.

T0047 owns existing iterator allocation/cursor work and must be reused.
