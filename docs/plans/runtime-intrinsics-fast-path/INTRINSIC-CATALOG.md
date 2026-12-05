# Runtime intrinsic catalog and rollout policy

This catalog separates **operation semantics** from **fast representation shape**. Entries are candidates, not automatic authorization.

## Phase 0 — one measured numeric operation

Use RTO-001 evidence to select one of:

| Operation | First fast shape | Notes |
|---|---|---|
| NumberAdd | ImmediateInt × ImmediateInt | cheap, overflow promotes |
| NumberSub | ImmediateInt × ImmediateInt | cheap, overflow promotes |
| NumberMul | ImmediateInt × ImmediateInt | likely Ecom fiscal hotspot |
| NumberFloorDiv | ImmediateInt × ImmediateInt | richer divide/error law |
| NumberMod | ImmediateInt × ImmediateInt | richer sign/zero law |

Prefer add/sub/mul unless counters strongly favor division/remainder.

## Phase 1 — core numeric arithmetic

Operation families:

```text
NumberAdd
NumberSub
NumberMul
NumberDiv
NumberFloorDiv
NumberMod
NumberCompare
NumberNegate
```

Potential shapes:

```text
ImmediateInt × ImmediateInt
Float × Float
Float × ImmediateInt
ImmediateInt × Float
```

Do not assume `Int × Int` means immediate. LargeInt remains fallback until a separate lane is implemented.

## Phase 2 — Int bit kernels

Operations:

```text
IntBitAnd
IntBitOr
IntBitXor
IntBitNot
IntShiftLeft
IntShiftRight
IntBitAt
IntBitCount
IntBitLength
IntTrailingZeros
```

First shapes should be immediate-only where the existing primitive already has a cheap machine lane.

## Phase 3 — Float scalar kernels

Strong early candidates:

```text
FloatAbs
FloatIsNaN
FloatIsFinite
FloatIsInfinite
FloatIsNormal
FloatIsSubnormal
FloatIsPositiveZero
FloatIsNegativeZero
FloatNextUp
FloatNextDown
FloatUlp
```

Later:

```text
FloatFloor
FloatCeil
FloatTruncated
FloatRounded
FloatToIntExact
FloatTotalCompare
FloatFma
FloatCopySign
FloatScalePow2
```

The latter set interacts with BigInt/numeric limits or more complex semantics and needs broader tests.

## Phase 4 — immediate values

### Bool

Candidate:

```text
BoolNot
```

Keep lazy `and`/`or` and conditional selectors in compiler-owned control lowering.

### Char

Candidates:

```text
CharCodePoint
CharUtf8Length
CharIsAscii
CharIsAsciiDigit
CharIsAsciiAlphabetic
CharIsAsciiLowercase
CharIsAsciiUppercase
CharIsAsciiAlphanumeric
CharIsAsciiHexDigit
CharIsWhitespace
CharIsControl
CharSimpleLowercase
CharSimpleUppercase
CharHash
```

### Option

Candidates:

```text
OptionIsSome
OptionIsNone
OptionUnwrapOr
OptionFlatten
```

Callback-based methods remain later control/protocol work.

## Phase 5 — structural native kernels

### String

First:

```text
StringByteCount
StringByteAt
StringEquals
StringHash
StringByteSlice
StringIsCharBoundary
```

Later search/decode/case conversion.

### Collections

Read-only first:

```text
ListLength
ListAt
ArrayLength
ArrayAt
SliceLength
SliceAt
VectorLength
VectorAt
TupleSize
TupleAt
BytesSize
BytesAt
```

Mutation later:

```text
ListSet
ListPush
ArraySet
BytesSet
BytesFill
BytesCopyInto
```

Mutation requires exact GC/write/accounting helper reuse.

## Phase 6 — native math module functions

Candidates:

```text
sqrt cbrt exp exp2 expm1 ln ln1p log log2 log10
sin cos tan asin acos atan atan2
sinh cosh tanh asinh acosh atanh hypot
```

These are exact native-call candidates, but their host kernel cost is much larger than scalar predicates; measure before prioritizing.

## Phase 7 — certified source wrappers

Potential wrapper-to-operation mappings:

| Wrapper | Underlying intrinsic |
|---|---|
| List.size | ListLength |
| Array.size | ArrayLength |
| Slice.size | SliceLength |
| Vector.size | VectorLength |
| Tuple.size | TupleSize |
| Bytes.size | BytesSize |
| String.isEmpty | StringByteCount + zero test, or dedicated certified op |
| Option.isSome | OptionIsSome |
| Option.isNone | OptionIsNone |

Do not create a dedicated operation merely to mirror every wrapper if a small future inliner can represent it better.

## Phase 8 — protocol kernel specialization

Potential high-leverage work:

- exact iterator `next`;
- Range stepping;
- String iterators;
- Map/Set iterators;
- exact Hash witnesses for Int/String/Symbol/Char/Bool;
- exact equality witnesses inside Map/Set probes.

These require conformance/witness authority and belong after scalar intrinsics.

## Priority heuristic

Prefer operations with:

```text
high execution frequency
× very cheap actual kernel
× high current dispatch/activation overhead
× simple exact proof
× low semantic risk
```

This is why `Float.isFinite` or `List.size` may eventually have a larger relative speedup than a transcendental math function even if the latter is computationally expensive.
