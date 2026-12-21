# Runtime Tuple physical representations

**Status:** Draft implementation specification  
**Depends on:** `01-canonical-tuple-value-semantics.md`, `04-unit-nullary-tuple-identity.md`, `09-structural-accessor-lowering.md`
**Owns:** Runtime carrier representations, root/view layout, GC and representation-independent observation.

## Purpose

This document defines the permitted runtime representations of one semantic Tuple value after first-class Pack identity is retired.

The governing rule is:

> Public Tuple semantics are singular; physical representation is plural.

A Tuple may therefore be immediate, densely rooted, or view-backed without creating distinct language types.

## Verified current implementation

Today the runtime already has three relevant representation ideas:

1. `Unit` is the immediate representation of `Tuple<>`.
2. A positive-arity Tuple root is:
   ```rust
   TupleObject {
       descriptor: RuntimeAnonymousProductDescriptorId,
       storage: ProductStorage,
   }
   ```
3. Pack implements an O(1) slice representation using:
   ```text
   root ObjRef
   positional start/length
   labeled start/length
   ```

Tuple and Pack roots both ultimately use the same product descriptor/layout/storage subsystem.

The current heap enum stores `Object::Tuple(TupleObject)` directly, while `Object::Pack(Box<PackObject>)` is boxed specifically to preserve the shared arena slot size.

This matters to Stable Tuples: adding Pack's four range fields directly to every Tuple root would make ordinary Tuple representation heavier for functionality used only by views.

## Target representation family

The semantic Tuple domain admits at least:

```text
semantic Tuple
    │
    ├── Unit
    │     immediate nullary value
    │
    ├── Tuple root
    │     descriptor
    │     ProductStorage
    │
    └── Tuple view
          root ObjRef
          positional range
          labeled range
```

The root/view implementation tranche need not implement metadata-backed carriers immediately. The completed representation family also includes stable metadata-backed reflection Tuples (spec 22). Every published carrier must satisfy the same checked contracts before it is admitted into unguarded primitive/intrinsic lanes.

## Compact-root invariant

A positive-arity ordinary Tuple root must remain a compact owner of:

```text
runtime anonymous-product descriptor
+
ProductStorage
```

Slice/view range metadata must **not** become a mandatory field cost paid by every ordinary Tuple root.

An implementation may realize this with a distinct internal heap payload such as:

```rust
Object::Tuple(TupleObject)
Object::TupleView(Box<TupleViewObject>)
```

or another representation with equivalent space behavior.

The exact Rust names are not normative. The invariant is that enabling views does not bloat the common root payload with per-view range state.

## Tuple root

A root owns the complete backing storage for one finite Tuple value.

Its descriptor identifies the root's complete ordered shape:

- positional count;
- ordered labeled symbols;
- physical product layout;
- any retained exact runtime type information required by runtime typing.

The root storage is immutable after publication.

No Tuple mutation operation may obtain mutable access to `ProductStorage`.

## Tuple view

A view is a first-class Tuple value whose visible components are borrowed immutably from a Tuple root.

Conceptually:

```rust
struct TupleViewObject {
    root: ObjRef,
    positional_start: u32,
    positional_len: u32,
    labeled_start: u32,
    labeled_len: u32,
}
```

The view owns no component values and no copied label array.

Its visible shape is derived from:

- its two active ranges; and
- the root Tuple descriptor/shape.

## Ultimate-root invariant

A Tuple view always references the ultimate Tuple root.

A view must never form a chain:

```text
view
  → view
      → view
          → root
```

Slice/view composition normalizes immediately to:

```text
view
  → root
```

with composed lane offsets.

This guarantees O(1) view access independent of the number of previous slicing operations.

## Empty representation

No heap-allocated empty Tuple root or empty Tuple view exists.

If both visible lanes have zero length, the representation is canonical Unit:

```text
positional_len == 0
and
labeled_len == 0
    ⇒ Unit
```

This applies to:

- literal construction;
- dynamic construction;
- range slicing;
- lane projection;
- rest capture;
- slice-of-slice composition.

## Runtime class

All semantic Tuple representations report the Tuple runtime class:

```text
Unit       → Tuple class
Tuple root → Tuple class
Tuple view → Tuple class
```

The internal heap variant must never become a public class distinction.

## Shape visibility

A view's visible ordered shape is:

```text
root positional range
++
root labeled range
```

The visible labeled symbols are the selected contiguous subsequence of the root's label array.

Hidden root labels and values do not participate in the view's Tuple shape, equality, exactness, hashing, indexing, or iteration.

## Product layout interaction

Root storage continues to use dense root logical indexes required by `ProductLayout`.

View-relative Tuple coordinates are translated at the representation boundary.

For a root:

```text
Positional(i) → root logical i

Labeled(i)
    → root positional length + i
```

For a view:

```text
Positional(i)
    → root positional_start + i

Labeled(i)
    → root positional length
      + root labeled_start
      + i
```

The semantic layer does not encode these root physical offsets. A fixed-slot proof from spec 25 is relative to the visible receiver, not the backing; a guaranteed variable-coordinate access still translates the normalized visible total index. Check arity/range addition and physical layout independently of the semantic payload type.

## GC tracing

The existing Pack slice tracer establishes the target ownership model.

A Tuple root traces every GC-bearing `Value` component represented in its `ProductStorage`.

A Tuple view traces only its root reference:

```text
Tuple root
    → visible and hidden component references in root storage

Tuple view
    → root
```

The root then retains all backing components.

A view does not independently trace selected elements because doing so would duplicate ownership knowledge and would not keep the root storage itself alive.

## Root-retention consequence

An O(1) view may keep values outside its visible ranges alive because the entire root remains reachable.

For example:

```text
large root
    ↓
small surviving view
```

retains the root's backing until the view dies.

This is a deliberate baseline tradeoff for O(1) slicing.

A later optimizer may detach/copy a long-lived small view when profiling and escape information justify the cost, but eager detachment is not part of the slicing contract.

## Semantic exactness

Tuple `===` is structural semantic exactness, not allocation identity.

The existing language exactness specification already requires Tuple exactness to compare:

- the same structural Tuple shape; and
- corresponding components recursively by `===`.

Therefore these may be exact:

```text
root === equivalent independent root
root === equivalent view
view === equivalent view
```

when their visible Tuple shape and corresponding component exactness agree.

A representation change may not change `===`.

## Ordinary equality and hashing

Likewise `==` and Tuple hashing observe visible Tuple semantics rather than heap payload kind.

Root/view differences are forbidden from affecting:

- label order;
- positional count;
- values;
- equality;
- hash;
- iteration order.

The current Tuple source already defines equality/hash from structural labels and elements; its observation kernels must be generalized to accept views.

## Runtime typing

A root descriptor describes the root's complete physical shape.

A view may derive its visible shape from root metadata and ranges rather than allocating a duplicate descriptor merely to perform ordinary observations.

If exact runtime type reification requires a retained specialized type distinct from the root type, it may be attached to the view using the runtime's existing object-associated runtime-type mechanism or an equivalent authenticated facility. Spec 24 owns the exact visible type and membership contract. Never use a hidden root type or relabel an incompatible reified result as the specialized checked expression type.

This specification does not require descriptor duplication for every view.

## Construction policy

Ordinary Tuple construction creates:

- Unit for zero elements;
- a compact root for positive arity.

It does not create a view merely because some inputs came from another Tuple.

View creation belongs to operations whose semantics are explicitly projection/slicing/capture over stable backing.

## Representation predicates

Internal code must stop treating:

```rust
matches!(heap.get(id), Object::Tuple(_))
```

as equivalent to:

```text
value is semantically a Tuple
```

once view representation exists.

Tuple-aware VM boundaries must use a representation-independent Tuple query/view API.

This applies to:

- primitive argument validation;
- star expansion;
- equality/exactness;
- hashing;
- reflection;
- structural slot bytecode;
- dynamic indexing;
- iteration.

## Artifact boundary

Portable semantic artifacts describe Tuple semantics, not heap variants.

Executable artifacts may encode dedicated Tuple operations, but must not require a particular root/view object layout beyond the runtime version's validated execution contract.

Heap representation changes alone must not alter semantic fingerprints.

## Required tests

The representation test matrix must prove:

- Unit is the nullary Tuple representation;
- positive ordinary construction uses compact root storage;
- view creation does not mutate the root;
- a view points directly to the ultimate root;
- root/view values report the same Tuple class;
- root/view exactness is structural and representation-independent;
- root/view equality and hash agree for equivalent visible values;
- GC rooting a view keeps its root/backing alive;
- dropping the final view allows the root/backing to be collected;
- no Pack heap identity is required by any Tuple operation.

## Performance gates

Spec 42 P01/P06/P07 qualify the compact root layout, allocation-free Unit, visible mapping and hot access requirements below. Validated deferred visible type authority (24/38/39) must not introduce per-element work into ordinary view construction.

The implementation must verify that introducing views does not regress ordinary root cost.

At minimum:

- fixed positive Tuple construction retains today's compact root payload model;
- root size/count/index operations remain O(1);
- view size/count/index operations are O(1);
- no slice-range fields are added to every ordinary root;
- no labels or component arrays are copied merely to create a view.
