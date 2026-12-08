# Telos collection traversal and current abstraction boundaries

Source-confirmed checkpoint, `feat/const-data` HEAD `89fa9338f45d`, 2026-12-08.

## Generic terminals

The generic `Iterate` implementation traverses through the public cursor protocol. For `fold`, for example, the source-level structure is:

```text
it = self.iter
acc = initial
step = it.next
while step.isSome:
    val = step.unwrap
    acc = f.call(acc, val)
    step = it.next
return acc
```

`find`, `any`, `all` and `none` short-circuit directly from equivalent loops.

## Adapter traversal

Each lazy adapter's `next` recursively invokes its upstream `next`. A `map -> filter -> terminal` chain therefore composes traversal semantically, but does so through layered Telos method/callback calls and intermediate iterator state objects.

The pipeline already requires only one logical source traversal; the optimization problem is primarily representation and dispatch elimination, not converting multiple lazy traversals into one.

## Source-specific iterators

Concrete collections expose source iterators such as `ListIter`, `ArrayIter`, `MapIter`, `SetIter`, `RangeIter` and others. Some native iterators already have dedicated Rust primitives (e.g. `MapIter.next`, `SetIter.next`).

This supports a two-level optimization model:

1. specialize/inline adapter and callback layers;
2. select a source-specific traversal kernel when its representation contract is proven.

## Measurement requirements

Before implementation, measure per element:

- iterator `next` activations;
- callback activations;
- Option wrapper operations/materialization;
- adapter object allocations;
- source iterator allocation;
- terminal frame/dispatch costs.

No dynamic allocation or timing measurements are recorded in this checkpoint.
