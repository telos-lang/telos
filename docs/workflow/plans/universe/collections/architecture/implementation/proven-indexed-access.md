# Proven indexed-access optimization

## Preconditions — align public indexed-read semantics first

Production work on this optimization is blocked on the implementation/spec drift recorded in `../../analysis/indexed-access-spec-drift.md`.

`docs/spec/` is authoritative and now distinguishes strict/direct access from optional `get` for List/Array/Bytes, while current source/runtime/tests still retain parts of the older total-`at` model. Proven-index lowering must optimize the **accepted public contract**, not fossilize the legacy primitive behavior.

Required sequencing:

1. migrate public source wrappers/tests to the authoritative direct-versus-optional model;
2. keep or deliberately revise the internal `rawAt` ABI separately;
3. establish canonical normalized-index source patterns;
4. only then enable proven-index lowering on those paths.

The optimizer must never make optimized and unoptimized public methods disagree about whether an invalid direct access raises or yields absence.

## Problem

Several native indexed collections intentionally expose a narrow internal `rawAt(index)` seam. The primitive itself normalizes negative indexes and validates bounds.

Telos source often performs the same normalization/bounds proof immediately before calling `rawAt`.

Examples:

```text
List.get / subscript / default lookup
Array.get / subscript / default lookup
Bytes.get / subscript / default lookup
Vector.at/get/subscript
Slice.get
Buffer.get
iterators and canonical indexed loops
```

That can produce duplicated work:

```text
source: normalize negative + compare with size
runtime primitive: normalize again + compare with size
```

## Existing raw-read contracts differ

### Absence-sentinel raw reads

`List`, `Array`, and `Bytes` raw reads normalize indexes and return the kernel absence sentinel when out of range.

### Failing raw reads

`Vector`, `Slice`, and `Buffer` normalize indexes and treat out-of-range raw access as a runtime error/internal invalid access.

The optimization must preserve these differences at public source boundaries.

## Non-goal

Do **not** add public/internal Telos selectors such as:

```text
unsafeAt
uncheckedAt
rawAtUnchecked
```

Such methods would make compiler proof obligations user-addressable and permanently widen the primitive floor.

## Compiler fact

Introduce a private fact:

```text
ProvenIndex {
  receiver identity/version fact,
  normalized index,
  lower bound = 0,
  upper bound < logical length used by the proof
}
```

The proof is valid only if the receiver's relevant length cannot change between proof and read.

## Mutation sensitivity

### Immutable/fixed-length receivers

Straightforward:

- Vector;
- Slice visible length;
- fixed-length Array;
- Bytes fixed length.

### Mutable-length receivers

List and Buffer require stronger reasoning.

A proof can cross only operations known not to alter length.

Invalidators include:

- List push/splice/clear/insert/remove;
- unknown calls that can alias/mutate the List;
- Buffer push;
- unknown calls that can alias/mutate the Buffer.

Indexed `set` does not alter length but can alter value.

## Lowering options

### Option A — inline primitive mechanics into compiler IR

If native primitive calls become transparent/inlinable enough, ordinary range analysis can remove duplicate normalization and bounds branches while retaining the same heap access.

This is conceptually cleanest and should be tried first.

### Option B — generic VM-private proven indexed read

If native-boundary opacity prevents Option A, add one compiler/VM-private operation:

```text
LoadIndexedProven(receiver, normalizedIndex, representationKind)
```

or equivalent typed intrinsic metadata.

This is **not** a Telos-visible native selector.

It may cover:

- List;
- Array;
- Vector;
- Slice;
- Buffer;
- Bytes;
- future FrozenStorage/BoundedStorage.

Each representation still uses its canonical heap accessor.

### Option C — native call-site proof metadata

Attach a proven-normalized-index flag to an internal primitive invocation and let the VM choose a checked or proven path.

This avoids a new opcode but complicates primitive-call metadata.

Choose from compiler architecture after disassembly/profiling.

## Source pattern

Canonical source proof:

```telos
let n = source.size
let mut i = index
if i < 0 { i = n + i }
if i >= 0 and i < n {
  return source.rawAt(i)
}
```

Once the branch is taken, `i` is canonical.

Compiler should prefer the already normalized `i` rather than the original `index` when the accepted public operation admits negative indexing and source has already normalized it.

For strict direct access whose accepted domain excludes a negative index, the source guard raises before any raw access and no negative normalization should be invented merely because the legacy primitive supports it.

This source cleanup is part of the indexed-access alignment migration and should land before optimization.

## Loop proof

Canonical iteration:

```telos
let n = source.size
let mut i = 0
while i < n {
  use source.rawAt(i)
  i = i + 1
}
```

For fixed-length/nonmutated source, compiler can prove every read in range and hoist length.

## Error semantics

The proven access itself cannot produce an out-of-range user error because its dominating source proof has already selected only the valid path.

For invalid public input:

- the source's `None`, default value, callback, or IndexError branch still executes;
- the proven operation is unreachable.

If proof cannot be established, retain ordinary `rawAt` exactly.

## Type/value semantics

List/Array raw absence sentinels can be ambiguous when T itself admits `None`; public source already resolves that through the bounds proof.

A proven read returns the stored Value directly, never the absence sentinel.

That is another reason this must be compiler-private and proof-backed.

## GC

Reading an existing Value does not mutate heap state and needs no write barrier.

Slice reads must retain the backing owner semantics already enforced by SliceObject.

## Future storage reuse

`FrozenStorage.rawAt` and `BoundedStorage.rawAt` are natural consumers.

BTree and PersistentVector loops should not require an additional collection-specific unchecked access mechanism.

## Tests

Optimization enabled/disabled equivalence for:

- every valid/invalid positive/negative index around boundaries according to each **accepted public method's** contract;
- strict direct access versus optional `get` behavior after the indexed-access migration;
- `None` stored as a legitimate List/Array value;
- List mutation between proof and candidate read (optimization must invalidate);
- Buffer push between proof/read;
- Array value mutation without length change;
- Slice over mutable Array backing;
- object Values across GC;
- loops with early break/error;
- aliases passed to unknown calls.

## Performance probe

Measure P12 across:

- one-off get/subscript;
- full scans;
- BTree/PersistentVector internal storage loops;
- Heap sift loops.

Metrics:

- bytecodes/read;
- branches/read;
- primitive activations/read;
- ns/read;
- code size.

## Acceptance

Prefer Option A if existing compiler architecture can see through the primitive boundary.

Use a VM-private generic operation only when measurement shows the native call remains an optimization barrier.

No user-visible unsafe indexing API is justified by this program.
