---
ticket_code: T0005
---

# opt.data.structural-stdlib-fast-paths — Structural String and collection read intrinsics

Priority: **P1**  
State: **CLOSED / VERIFIED**  
Depends on: stable opt.proof.runtime-intrinsic-identity-and-proof/opt.bytecode.bytecode-and-vm-execution substrate; opt.call.selected-call-intrinsic-lowering for ordinary selected-call publication.  
Wrapper elimination depends on: opt.runtime.source-wrapper-intrinsics.

## 1. Objective

Bypass method/native activation for exact canonical structural reads whose actual semantic work is a direct storage query, equality/hash kernel, or indexed read.

The first structural campaign is deliberately read-only.

The successful target is:

```text
exact selected callable
-> object/storage representation guard
-> canonical storage helper
-> immediate/existing Value result
```

without:

- selector lookup;
- method lookup;
- native activation;
- wrapper frame;
- iterator construction;
- unnecessary allocation.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../KERNEL-FACTORIZATION.md](../../plans/optimization/runtime/intrinsics/KERNEL-FACTORIZATION.md)
- [../INTRINSIC-CATALOG.md](../../plans/optimization/runtime/intrinsics/INTRINSIC-CATALOG.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

## 3. Rollout order

Implement in this order, subject to actual counters inside each tier:

### Tier A — length/size floors

```text
ListLength
ArrayLength
VectorLength
SliceLength
TupleSize
BytesSize
StringByteCount
```

### Tier B — indexed reads/projections

```text
ListAt
ArrayAt
VectorAt
SliceAt
TupleAt
BytesAt
```

and exact data projection only where not already better served by existing dedicated bytecode.

### Tier C — String read-only structure

```text
StringRawEquals
StringHash
StringByteAt
StringIsCharBoundary
```

### Tier D — allocating read transformations

Only after read-only lanes are stable:

```text
StringByteSlice
```

where canonical semantics construct a new String.

Mutation is not part of this ticket.

---

## 4. Exact callable authority

opt.data.structural-stdlib-fast-paths handles the exact underlying canonical structural operation.

For example:

```text
List.rawLength
```

may be authorized here.

A source wrapper:

```text
List.size -> self.rawLength
```

is **not** automatically authorized by opt.data.structural-stdlib-fast-paths.

Removing the wrapper frame requires opt.runtime.source-wrapper-intrinsics certification.

No method-name matching.

---

## 5. Representation guard

Object-backed structural intrinsics require the minimum physical storage/carrier proof required by the canonical helper.

Do not use a broad `Value::class()` check if the executor can validate the exact object/storage representation directly.

However, object extraction must remain safe and consistent with the heap representation.

The shape vocabulary should distinguish real storage families where executors need different validation, e.g.:

```text
StringObject
ListObject
ListObjectImmediateInt
...
```

Do not collapse unrelated object types into a generic “Obj” fast shape if that would force secondary dynamic type dispatch inside every hit.

---

## 6. Length kernels

Current canonical pattern for collection length should factor to:

```text
validated backing storage
-> storage.len()
-> checked/immediate Int result
```

For ordinary representable collection sizes, result is immediate Int and allocation-free.

If a storage size can exceed immediate Int or has a language-level size limit, preserve canonical policy exactly.

Do not silently cast unchecked host `usize` to Telos `i64` if current semantics enforce a bound.

---

## 7. Indexed read kernel contract

Every indexed read must reuse one canonical helper for:

- accepted index representation;
- negative-index normalization;
- bounds policy;
- error vs Option policy;
- storage access;
- result wrapping.

Do not duplicate index arithmetic per executor.

Example logical shape:

```text
validated collection
validated immediate index
-> canonical normalize_index
-> storage lookup
-> existing Value or None/Some representation
```

---

## 8. Option-producing read allocation

Where the canonical API returns Option:

```text
Some(existing Value)
None
```

use the existing Some-depth metadata representation.

Expected:

```text
heap allocation = 0
```

for the Option wrapper itself.

An object element remains the same underlying object reference wrapped through `Value` metadata.

---

## 9. Tuple/data projection

Tuple/data reads should use exact canonical storage access.

Before adding an intrinsic, check whether the compiler already has a stronger dedicated projection bytecode such as direct data-component access.

Optimization hierarchy:

```text
scalar replacement / dedicated direct projection
> runtime intrinsic structural projection
> selected call
> generic dispatch
```

Do not route an already compiler-owned direct operation through RIF just for uniformity.

---

## 10. String byte count

`StringByteCount` should become one of the first structural operations.

Kernel:

```text
validated String storage
-> byte length
-> immediate Int
```

Expected:

- no String copy;
- no UTF-8 decode;
- no iterator;
- zero allocation.

---

## 11. String raw equality

Use the same canonical equality helper/storage comparison as the ordinary native path.

Do not route through public Telos equality dispatch.

Expected result:

```text
immediate Bool
```

Expected allocation:

```text
0
```

Preserve any Telos-specific distinction between raw storage equality and broader semantic equality.

---

## 12. String hash

Use the exact canonical hashing policy.

Do not switch to a different host hasher merely because RIF can access the bytes directly.

Preserve:

- seed/policy behavior;
- result normalization;
- bounded immediate Int result where applicable.

Expected result path should allocate zero unless the existing canonical hash semantics inherently allocate, which must be documented before admission.

---

## 13. String byte/index operations

`StringByteAt` and boundary predicates must preserve:

- UTF-8 byte indexing semantics;
- valid/invalid boundary rules;
- Option/error behavior;
- negative-index policy if any;
- no accidental Unicode scalar interpretation when the operation is byte-oriented.

Do not conflate byte, scalar, grapheme, or code-point APIs.

---

## 14. String slices

A byte slice that returns a new String remains semantically allocating.

RIF may remove:

- method lookup;
- native activation;
- argument ABI;

but it must still:

- validate bounds/boundaries canonically;
- allocate the semantic result object;
- preserve identity semantics;
- root operands during allocation.

Do not report this operation as zero-allocation.

---

## 15. Mutation exclusion

Do not add in opt.data.structural-stdlib-fast-paths:

```text
ListSet
ListPush
ArraySet
BytesSet
BytesFill
BytesCopyInto
```

Blockers include:

- exact live-byte accounting on storage growth/shrink;
- write barriers;
- GC rooting;
- resource limits;
- aliasing/versioning;
- iterator invalidation rules.

A direct backing-container operation is not sufficient evidence of semantic safety.

---

## 16. Canonical helper extraction

Expected primitive owners include:

```text
telos-core/src/primitive/string.rs
telos-core/src/primitive/list.rs
telos-core/src/primitive/array.rs
telos-core/src/primitive/slice.rs
telos-core/src/primitive/vector.rs
telos-core/src/primitive/tuple.rs
telos-core/src/primitive/bytes.rs
```

Factor helpers at the storage-semantic boundary.

The ordinary primitive and RIF executor use the same helper.

Do not put storage algorithms in `vm/dispatch.rs`.

---

## 17. Runtime executor additions

Append only the executors that have canonical helpers and admitted operations.

Examples:

```text
StringByteCount
StringRawEquals
StringHash
ListLength
ListRawAt
...
```

Executor naming should distinguish semantic operation/physical lane where necessary but remains runtime-local.

No operation-specific portable bytecodes.

---

## 18. GC/rooting

Read-only, nonallocating operations should not trigger GC.

Allocating String transformations must keep receiver/arguments rooted on the VM stack through result allocation.

Indexed reads returning object values must preserve the object's GC visibility.

Add GC-stress tests for any structural intrinsic that can allocate.

---

## 19. Structural counters

For each operation family measure:

```text
attempts
fast hits
representation misses
generic fallbacks
native activations removed
intrinsic allocations
```

For indexed reads also record Option-result distribution if useful for workload analysis, but do not use it for semantic authority.

---

## 20. Tests — length

For every implemented storage family:

- empty;
- singleton;
- representative larger storage;
- maximum practical fixture;
- source path vs artifact path;
- exact result type;
- zero allocation.

---

## 21. Tests — indexed read

Cover:

- first index;
- last index;
- negative index where supported;
- just out of range;
- far out of range;
- empty storage;
- immediate element;
- object element;
- nested Some behavior where applicable;
- specialization metadata;
- source-free artifact parity.

---

## 22. Tests — String

Cover:

- empty;
- ASCII;
- multi-byte UTF-8;
- embedded NUL if valid;
- boundary/non-boundary byte indices;
- equal and unequal same-length strings;
- hash parity;
- byte-count parity;
- allocation assertions.

---

## 23. Structural acceptance

A successful nonallocating structural hit must execute zero:

- selector decode/intern;
- hierarchy/method lookup;
- native activation/context;
- native argument container;
- wrapper frame for the exact raw canonical callable;
- iterator construction;
- accidental result allocation.

A certified public source wrapper may still require opt.runtime.source-wrapper-intrinsics before its own frame disappears.

---

## 24. Non-goals

opt.data.structural-stdlib-fast-paths does not own:

- wrapper certification;
- mutation;
- callbacks/collection higher-order methods;
- general String search/decode algorithms;
- protocol witness specialization;
- virtualization/scalar replacement.

---

## 25. Exit criteria

opt.data.structural-stdlib-fast-paths is complete when the implemented structural read families:

1. execute through exact callable authority;
2. use canonical shared storage helpers;
3. skip method/native activation;
4. preserve exact bounds/UTF-8/Option semantics;
5. allocate nothing for operations whose semantic result is immediate/existing;
6. survive source-free artifact capture/admission/materialization;
7. show measurable structural removal in real workloads.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
