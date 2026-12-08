# Telos capture and upvalue semantics

Source-confirmed against `feat/const-data` HEAD `89fa9338f45d` on 2026-12-08.

## Compiler capture descriptors

`compiler/lib/scope.rs::resolve_upvalue_in` recursively resolves a captured name.

- immediately enclosing local: mark that local captured and add an `UpvalueDescriptor { is_local: true, index }`;
- outer capture: chain through the enclosing closure with `is_local: false`;
- descriptors are deduplicated by `(index, is_local)`.

Current capture inference is binding-based, not Rust-style projected-place capture.

## Runtime shared-cell identity

`vm/dispatch.rs::capture_upvalue` maintains one shared open upvalue cell per absolute stack slot. Two closures capturing the same live local receive the same heap cell.

`Upvalue` is:

```text
Open { fiber, slot }
Closed(Value)
```

An open capture therefore denotes a mutable/shared location, not merely the current value.

## Fiber ownership

Open upvalues record the owning fiber. Reads and writes resolve against the live VM stack if that fiber is current, otherwise against the parked fiber stack. A closure resumed on a different fiber therefore still observes the correct captured location.

## Closing

`close_upvalues_from` copies stack values into their cells before the corresponding slots are reclaimed. Frame-return, scope-exit and native-stack truncation paths close affected cells.

## Reads and writes

`GetUpvalue` and `GetUpvalueChecked` read through the cell and preserve uninitialized-binding diagnostics. `SetUpvalue` writes through an open cell to its owning fiber stack or replaces the value of a closed cell.

## Optimization consequence

A capture may be replaced by an explicit value argument only when the compiler proves that shared cell identity, mutation visibility, late initialization and fiber-relative location semantics are unnecessary for that capture.

Immutable value availability is therefore distinct from upvalue-cell eliminability.
