# RIF-005 — Structural standard-library fast paths

Priority: **P1**  
State: **OPEN**

## Goal

Directly execute cheap native storage operations after exact canonical callable proof.

## First wave

- String byteCount/size;
- String byteAt;
- String equality/hash if profiling justifies;
- List rawLength/rawAt;
- Array rawLength/rawAt;
- Slice rawLength/rawAt;
- Vector rawLength/rawAt;
- Tuple rawSize/rawAt;
- Bytes rawSize/rawAt.

## Why these matter

Many public Universe methods are thin Telos wrappers around these native floors. Even before source-wrapper elimination, exact native calls can skip lookup/activation. After RIF-006, a public wrapper such as `List.size` can skip both the source frame and raw primitive call boundary.

## Mutation

Defer rawSet/rawPush/fill/copy until read-only kernels are stable.

Mutation intrinsics must call the exact storage helper that performs:

- write barriers/rooting;
- heap byte accounting;
- bounds/type checks;
- mutation/version semantics.

## Files

- `packages/universe/src/string.telos`;
- `packages/universe/src/collection/{list,array,slice,vector,bytes}.telos`;
- `packages/universe/src/tuple.telos`;
- corresponding `telos-core/src/primitive/*.rs` modules.

## Acceptance

Structural counters show method/native activation removed for the exact sites, with no change to bounds/errors/Unicode/storage semantics.
