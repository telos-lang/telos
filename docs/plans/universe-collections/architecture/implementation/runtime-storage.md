# Runtime storage implementation specification

## Current repository facts

The current heap already contains two close precedents:

- `BufferObject { logical_capacity, elements: Vec<Value> }` — bounded mutable initialized-prefix storage.
- `VectorObject { elements: Box<[Value]> }` — immutable dense storage.

`ArrayObject` additionally demonstrates runtime-enforced immutability through its `frozen` flag.

Therefore C02 should **not** invent an unrelated storage engine. The implementation should reuse/generalize these representations.

## Recommended first implementation

### Mutable side

Prefer extending the existing Buffer storage mechanics rather than creating a second Vec-backed bounded object.

Required operations at the heap layer:

```rust
BufferObject::insert(index, value)
BufferObject::remove(index) -> Value
BufferObject::freeze_copy() -> Box<[Value]>
BufferObject::freeze_slice(start, end) -> Box<[Value]>
```

`insert/remove` use `Vec::insert/remove` or equivalent slice movement after bounds/capacity validation. For B-tree capacities around 32, the bounded O(B) movement is expected and easy to measure.

The source-facing `BoundedStorage<T>` draft may ultimately become:

1. an internal facade over extended `Buffer<T>`; or
2. a dedicated internal native class backed by BufferObject.

Option 1 has less runtime duplication and is preferred if module/private native member organization is clean.

### Immutable side

Add a general immutable dense storage representation. Implementation choices in preference order:

1. generalize `VectorObject` payload into a reusable `ImmutableDenseStorage` used by both Vector and FrozenStorage while retaining distinct semantic classes;
2. introduce `FrozenStorageObject(Box<[Value]>)` sharing the same implementation helpers;
3. use a runtime-frozen `ArrayObject` hidden behind a source wrapper if Value/alias semantics are proven clean.

Do not make BTreeNode itself a native heap object in C02.

## Why VectorObject cannot simply masquerade as FrozenStorage

Runtime class identity is currently selected from `Object` variants. `Object::Vector` maps to the Universe Vector class. Reusing the exact object variant for a different Telos nominal type would therefore require representation/class decoupling.

That refactor may be worthwhile eventually, but C02 should not broaden into a whole heap class-tag redesign.

## Proposed Rust shape if separate storage is chosen

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct FrozenStorageObject {
    elements: Box<[Value]>,
}

impl FrozenStorageObject {
    pub(crate) fn new(elements: Box<[Value]>) -> Self;
    pub fn len(&self) -> usize;
    pub fn get(&self, index: usize) -> Option<Value>;
    pub fn elements(&self) -> &[Value];
}
```

Object integration:

```text
Object::FrozenStorage(FrozenStorageObject)
Heap::alloc_frozen_storage
Heap::frozen_storage / as_frozen_storage
trace.rs visits every element
value/mod.rs maps variant to internal FrozenStorage class
heap_size accounting includes element payload
```

The class can remain unexported from ordinary Universe collection API.

## Buffer mutation contract

### insert

Preconditions:

- `index <= len`;
- `len < logical_capacity`.

Failure must leave the buffer unchanged.

Implementation order:

1. validate index/capacity;
2. insert/move;
3. publish new initialized length implicitly through Vec length.

### remove

Precondition `index < len`.

Returns removed value and shifts suffix left.

Vec truncation ensures removed trailing references are no longer traced.

### freeze_copy

Copies exactly initialized prefix to boxed immutable storage.

The mutable Buffer remains valid and independent after freeze.

This makes alias semantics trivial for the first implementation.

### freeze_slice

Validate `0 <= start <= end <= len`, copy only that range.

Used by B-tree split. It must not invoke Telos behavior or element equality.

## Primitive layer

Primitive methods should be thin validation/allocation adapters:

```text
FrozenStorage.empty
FrozenStorage.size
FrozenStorage.rawAt
BoundedStorage(capacity)
BoundedStorage.rawAt/rawSet/rawPush
BoundedStorage.rawInsert/rawRemove
BoundedStorage.freeze/freezeSlice
```

No primitive accepts a median, child index, map key, comparator, or B-tree node.

## Native surface registration

If new native classes are used, update the canonical native declaration/surface generation machinery rather than hand-registering an ad-hoc runtime method table.

Expected touch points include:

- Universe class bootstrap/core class table;
- native primitive module registration;
- generated native surface verification;
- heap Object variant/accessors/tracing/render/type-name paths;
- artifact constant support only if FrozenStorage may occur as a static/materialized constant.

## Artifact/static values

Do not add artifact serialization for transient BTree node storage until needed.

If BTreeMap later becomes a static constant/materializable Value, the artifact layer must serialize logical collection contents/evidence or a stable storage recipe—not raw ObjRef identities.

## Zero-copy seal follow-up

A consuming `seal` optimization is explicitly post-baseline.

Possible safe mechanism:

```rust
fn take_initialized(&mut self) -> Vec<Value>
```

followed by invalidating/emptying the builder before publishing immutable storage.

But source aliases to the builder can still exist, so semantic invalidation must be explicit. Do not expose this optimization until alias behavior is proven.

## Tests

Rust unit tests must cover:

- zero/full capacity;
- insertion at 0/middle/end;
- removal at 0/middle/end;
- overlap-safe shifts;
- freeze independence;
- slice freeze bounds;
- ResourceLimit reservation failure;
- object-valued elements surviving GC;
- removed elements no longer traced;
- primitive type/bounds diagnostics;
- no partial mutation on error.
