# RIF-005 — Structural String/collection runtime intrinsics

Priority: **P1**  
State: **OPEN**

## Goal

Skip method/native activation for exact built-in structural reads whose physical storage helper is already canonical.

## Read-only first wave

Suggested order from measured frequency:

```text
StringByteCount
ListLength
ArrayLength
SliceLength
VectorLength
TupleSize
BytesSize

then

StringByteAt
ListAt
ArrayAt
SliceAt
VectorAt
TupleAt
BytesAt
```

## Proof

Require exact canonical callable identity.

For a public source wrapper such as `List.size`, use RIF-006; this ticket alone handles the exact underlying native structural operation.

## Kernel factoring

Call the same storage helper as native primitive.

Do not duplicate:

- bounds checks;
- negative-index behavior;
- Option wrapping;
- UTF-8 boundary rules;
- storage type checks.

## Mutation is separate

Do not add `rawSet`, `rawPush`, `fill`, or copy operations in the first read-only patch.

Mutation must preserve:

- heap write barriers/rooting;
- guest allocation accounting;
- object/storage versioning;
- all current type/bounds errors.

## Files

Native primitive modules include:

- `string.rs`;
- `list.rs`;
- `array.rs`;
- `slice.rs`;
- `vector.rs`;
- `tuple.rs`;
- `bytes.rs`.

Universe wrapper sources provide workload/context but are not changed merely to enable native intrinsics.

## Metrics

For each candidate:

- calls;
- current activation count;
- kernel execution count;
- intrinsic hit rate;
- bytes/time if operation allocates.

## Exit criteria

Read-only structural hit performs no method lookup or callable activation and remains exactly source-free portable.
