# Runtime intrinsic catalog and rollout policy

Status: **RATIFIED CATALOG PRIORITY**

The catalog separates canonical operation semantics from physical representation lanes. Inclusion in this document means “approved target family,” not “automatically intrinsic-eligible at every call site.” Exact semantic authority remains mandatory.

The rollout is intentionally ordered by:

```text
execution frequency
× dispatch/activation overhead removed
× kernel cheapness
× proof simplicity
× allocation savings
÷ semantic/implementation risk
```

---

## Tier 0 — forcing slice

The first end-to-end forcing operation is:

```text
NumberMul
representation: Guarded(ImmediateIntImmediateInt)
coverage: FastShapeOnly
```

Rationale:

- representative of the hot arithmetic send problem;
- machine kernel is tiny;
- checked overflow exercises the important Int promotion rule;
- existing Ecom fiscal/pricing work gives a meaningful whole-program benchmark;
- it forces semantic proof, VM execution, artifact persistence, scratch-free lowering, and canonical kernel factoring without requiring the entire numeric catalog.

Do not begin with division, modulo, or mixed numeric coercion.

---

## Tier 1 — immediate Int arithmetic core

Immediately after the forcing slice passes all gates:

```text
NumberAdd
NumberSub
NumberMul
```

First lane:

```text
ImmediateInt × ImmediateInt
```

Required behavior:

- guarded raw representation test;
- zero allocation when result fits immediate Int;
- checked machine arithmetic;
- i128-based exact overflow normalization;
- overflow remains an intrinsic slow path, not generic fallback.

---

## Tier 2 — Int comparison predicates

Add:

```text
NumberLess
NumberLessEqual
NumberGreater
NumberGreaterEqual
NumberCompare
```

First lane:

```text
ImmediateInt × ImmediateInt
```

These are higher priority than richer arithmetic because the successful kernel is nearly ideal:

```text
guard
-> signed compare
-> immediate Bool/Ordering
```

No arithmetic overflow and no result allocation.

After baseline predicate execution is stable, enable predicate + branch fusion.

---

## Tier 3 — Float arithmetic and predicates

Add:

```text
NumberAdd
NumberSub
NumberMul
NumberLess
NumberLessEqual
NumberGreater
NumberGreaterEqual

FloatIsFinite
FloatIsNaN
FloatIsInfinite
FloatAbs
```

Primary shape:

```text
Float × Float
Float
```

Float is immediate binary64, so these lanes are zero-allocation and may become `Guaranteed` wherever representation proof is strong enough.

Preserve exact Telos/IEEE behavior for NaN, infinities, signed zero, and subnormals.

---

## Tier 4 — immediate Bool and Char operations

### Bool

```text
BoolNot
```

Lazy `and`/`or` and conditional control remain compiler-owned control-flow lowering rather than ordinary scalar RIF kernels.

### Char

Prioritize:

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
CharHash
```

Simple lowercase/uppercase conversion is added only where current Char semantics remain allocation-free and exact.

---

## Tier 5 — collection and String lengths

High-priority structural reads:

```text
ListLength
ArrayLength
VectorLength
SliceLength
TupleSize
BytesSize
StringByteCount
```

These are strong RIF candidates because:

- canonical kernels are tiny;
- results are immediate Int;
- no allocation is required;
- public wrapper activation often dominates actual work.

Canonical wrapper elimination follows later through certification rather than selector peepholes.

---

## Tier 6 — indexed reads and projections

Add:

```text
ListAt
ArrayAt
VectorAt
SliceAt
TupleAt
BytesAt
DataGet / exact data projection where not already better served by dedicated bytecode
```

Priority goes to operations returning:

- an existing `Value`;
- immediate byte/Int;
- allocation-free `Some(value)` metadata;
- immediate `None`.

Index normalization/bounds behavior must be shared with canonical primitive helpers.

---

## Tier 7 — String equality/hash/read-only structure

Add:

```text
StringRawEquals
StringHash
StringByteAt
StringIsCharBoundary
```

Then, where measured:

```text
StringByteSlice
```

A slice that constructs a new String remains semantically allocating; RIF removes dispatch/activation overhead but does not claim zero allocation.

---

## Tier 8 — certified trivial wrappers

After opt.runtime.source-wrapper-intrinsics certificate infrastructure lands, certify wrappers that add no semantics.

First targets:

| Wrapper | Delegated operation |
|---|---|
| `List.size` | `ListLength` |
| `Array.size` | `ArrayLength` |
| `Vector.size` | `VectorLength` |
| `Slice.size` | `SliceLength` |
| `Tuple.size` | `TupleSize` |
| `Bytes.size` | `BytesSize` |
| `Option.isSome` | exact Option-tag predicate |
| `Option.isNone` | exact Option-tag predicate |

`String.isEmpty` should be certified to an explicit canonical operation/fused predicate only when the certificate model can represent the equivalence cleanly. Do not proliferate semantic operation IDs solely to mirror every wrapper name.

---

## Tier 9 — complete-domain Int lanes

Once immediate lanes prove the architecture, remove LargeInt redispatch for covered canonical operations.

Add intrinsic semantic slow lanes for:

```text
ImmediateInt × LargeInt
LargeInt × ImmediateInt
LargeInt × LargeInt
```

for:

```text
+
-
*
comparisons
equality/hash witnesses
```

Borrow existing LargeInt operands rather than cloning them.

This tier upgrades relevant sites toward:

```text
RuntimeIntrinsicCoverage::CompleteSemanticDomain
```

---

## Tier 10 — Int bit kernels

Add measured bitwise operations:

```text
IntBitAnd
IntBitOr
IntBitXor
IntBitNot
IntShiftLeft
IntShiftRight
IntBitCount
IntBitLength
IntTrailingZeros
```

Immediate lanes come first.

LargeInt lanes follow only where they remove meaningful generic dispatch and can reuse canonical arbitrary-precision helpers.

---

## Tier 11 — equality/hash witnesses

High-leverage protocol specialization targets:

```text
Int equality/hash
String equality/hash
Symbol equality/hash
Char equality/hash
Bool equality/hash
```

especially inside Map/Set probes.

These require exact witness/conformance authority and should use the same resolved-executor substrate only after opt.call.statically-selected-direct-invoke/conformance architecture is stable.

---

## Tier 12 — Range and iterator stepping

Targets:

- Range stepping;
- canonical numeric iterator `next`;
- String iteration;
- collection iteration;
- Map/Set iterator advancement.

These can remove large protocol/call overhead from loops but require stronger witness and state-transition proofs than scalar RIF.

They are not first-wave intrinsics.

---

## Tier 13 — richer numeric operations

Only after core lanes are measured:

```text
NumberDiv
NumberFloorDiv
NumberMod
NumberNegate
FloatFloor
FloatCeil
FloatTruncated
FloatRounded
FloatTotalCompare
FloatFma
FloatCopySign
FloatScalePow2
```

These have richer error, sign, conversion, or numeric-limit semantics and therefore require more extensive canonical kernel factoring.

---

## Tier 14 — transcendental/native math

Candidates:

```text
sqrt cbrt exp exp2 expm1
ln ln1p log log2 log10
sin cos tan asin acos atan atan2
sinh cosh tanh asinh acosh atanh hypot
```

These are lower priority because the host kernel itself is comparatively expensive, reducing the relative share of dispatch/activation overhead.

Add only when profiles justify it.

---

## Tier 15 — mutation

Deferred until heap mutation contracts are explicit.

Potential later candidates:

```text
ListSet
ListPush
ArraySet
BytesSet
BytesFill
BytesCopyInto
```

Blockers:

- exact heap-byte accounting;
- GC/write barriers;
- rooting during growth/reallocation;
- resource limits;
- alias/version semantics.

No mutation RIF lands before those contracts.

---

## Explicit exclusions from the scalar catalog

Do not treat these as ordinary scalar RIF merely because they are common:

- lazy Bool `and`/`or`;
- callback-based collection methods;
- arbitrary user source wrappers;
- dynamic protocol dispatch without exact witness authority;
- reflection operations whose observable result depends on full object-model machinery;
- operations that require checked/intercepted activation semantics.

Those need control-flow lowering, certification, protocol specialization, or ordinary invocation respectively.

---

## Rollout rule

An operation family advances only after the preceding forcing infrastructure has demonstrated:

```text
semantic parity
+ source-free artifact parity
+ structural dispatch/activation removal
+ correct allocation behavior
+ acceptable guard hit rate
+ no material whole-program regression
```

The catalog is not a checklist to implement eagerly. It is the approved expansion order once evidence supports each tier.
