# Complete Tuple type reflection shape

**Status:** Draft reflection algebra specification  
**Depends on:** `02-tuple-type-shape-and-open-lanes.md`, `05-tuple-type-member-algebra.md`, `19-static-tuple-backing-and-views.md`
**Owns:** Complete Tuple descriptor algebra, topology and reflection round trips.

## Purpose

This document replaces the current split `TypeDescriptor::Tuple` / `TypeDescriptor::Pack` reflection algebra with one complete Tuple shape descriptor.

Reflection must be able to represent every **canonical concrete/open Tuple shape** that can be expressed as fixed entries plus lane remainders:

- closed positional Tuple;
- closed labeled Tuple;
- mixed Tuple;
- open positional remainder;
- open labeled remainder;
- both open remainders;
- Unit.

Unresolved heterogeneous variadic lane expressions such as `TupleFromPacks<*Ts>` are a distinct symbolic type-level problem addressed explicitly below; they must not be approximated as homogeneous open remainders.

## Verified current reflection split

The Universe currently defines:

```telos
TypeDescriptor {
  ...
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Pack(_ shape: PackShapeDescriptor)
  ...
}
```

`PackShapeDescriptor` retains:

- ordered fixed elements;
- each element's optional label;
- independent positional tail;
- independent labeled tail.

`TypeDescriptor::Tuple` retains only a positional sequence of element descriptors.

The runtime descriptor materializer explicitly rejects:

```text
labeled runtime tuple descriptors are not represented by TypeDescriptor.Tuple
```

and open runtime Tuple forms are likewise unsupported by the Tuple descriptor case.

This is a genuine reflection hole.

The Pack reflection case already contains the shape information required to close it.

## Target descriptor algebra

The target reflection surface is conceptually:

```telos
intrinsic data TupleElementDescriptor {
  Positional(_ descriptor: TypeDescriptor)
  Labeled(_ label: Symbol, _ descriptor: TypeDescriptor)
}

intrinsic data TupleTailDescriptor {
  Closed
  Unconstrained
  Typed(_ descriptor: TypeDescriptor)
}

intrinsic data TupleShapeDescriptor(
  elements: (*: TupleElementDescriptor),
  positionalTail: TupleTailDescriptor,
  labeledTail: TupleTailDescriptor,
)

intrinsic data TypeDescriptor {
  ...
  Tuple(_ shape: TupleShapeDescriptor)
  ...
}
```

The names TupleElementDescriptor, TupleTailDescriptor, TupleShapeDescriptor and the TypeDescriptor::Tuple case above are the target public source API, including the elements, positionalTail and labeledTail fields. Implementation syntax details must follow ordinary Telos declarations without changing the specified information or public names.

There is no final `TypeDescriptor::Pack` case.

## Fixed element order

`TupleShapeDescriptor.elements` preserves canonical Tuple fixed-entry order:

1. fixed positional entries in order;
2. fixed labeled entries in encounter/canonical Tuple order.

A positional entry may not appear after a labeled fixed entry.

This matches the semantic Tuple type representation.

## Positional element

A positional fixed element is:

```telos
TupleElementDescriptor::Positional(typeDescriptor)
```

No synthetic numeric label is stored.

Its descriptor index is its fixed-entry sequence coordinate; executable positional ordinal admission uses the actual Tuple shape and spec 25, not the position in an arbitrary reflected descriptor sequence.

## Labeled element

A labeled fixed element is:

```telos
TupleElementDescriptor::Labeled(label, typeDescriptor)
```

The exact canonical Symbol label is part of Tuple shape, including selector/subscript identities per spec 02.

Duplicate fixed labels are malformed.

## Fixed-entry presence

Tuple fixed entries are always required.

Current durable metadata's `TupleElementRef` carries a generic `StructuralMemberPresenceRef` field because the metadata schema shares structural machinery, but canonical Tuple semantics reject `Optional` presence. The metadata validator already fails closed for optional elements in both closed and open Tuple nodes, and source syntax does not admit optional Tuple members.

Therefore `TupleElementDescriptor` deliberately has **no presence field**.

Descriptor planning/projection must reject forged or compatibility metadata whose Tuple element presence is anything other than `Required`; it must not erase `Optional` into a required reflected entry.

## Lane tails

Each Tuple lane has an independent tail descriptor.

### Closed

```telos
TupleTailDescriptor::Closed
```

means no additional entries in that lane.

### Unconstrained

```telos
TupleTailDescriptor::Unconstrained
```

means additional entries may exist without a more specific reflected element type contract.

### Typed

```telos
TupleTailDescriptor::Typed(T)
```

means additional entries in that lane satisfy the reflected type `T`.

The tail descriptor reflects canonical semantic type shape, not runtime value cardinality. Spec 02 owns normalization: a typed Never remainder canonicalizes to Closed (including descriptor projection/import); Typed(Any) and Unconstrained retain distinct descriptor states with equal membership bounds. A required Never entry remains an uninhabited fixed component, never optional or silently deleted.

## Unit

Unit is reflected as the unique closed empty Tuple shape:

```text
elements       = ()
positionalTail = Closed
labeledTail    = Closed
```

The final canonical reflection surface uses this Tuple case for Unit; no distinct Unit/empty-Pack descriptor case may denote an alternative shape. Historical encodings normalize through the versioned compatibility boundary.

## Closed positional Tuple

For:

```telos
(Int, String)
```

reflection produces:

```text
TupleShapeDescriptor(
  elements: (
    Positional(Int),
    Positional(String),
  ),
  positionalTail: Closed,
  labeledTail: Closed,
)
```

## Closed labeled/mixed Tuple

For:

```telos
(Int, name: String, ready: Bool)
```

reflection preserves the labels:

```text
elements: (
  Positional(Int),
  Labeled(#name, String),
  Labeled(#ready, Bool),
)
```

This closes the current `TypeDescriptor::Tuple` information loss.

## Open positional Tuple

For:

```telos
(Int, *: String)
```

reflection is:

```text
fixed elements:
  Positional(Int)

positionalTail:
  Typed(String)

labeledTail:
  Closed
```

## Open labeled Tuple

For:

```telos
(name: String, **: Any)
```

reflection retains the fixed `name` entry plus an open labeled tail.

An open labeled tail does not imply that any particular dynamic label exists.

## Complete open Tuple

A complete remainder normalizes lane-wise.

For:

```telos
(***: Any)
```

both tails are:

```text
positionalTail = Typed(Any)
labeledTail    = Typed(Any)
```

For:

```telos
(***: ...)
```

or the equivalent `(...)`, both tails are `Unconstrained`.

A complete remainder cannot coexist with separate `*` or `**` remainder declarations after canonical parsing/normalization.

The descriptor planner must not lower this to a separate Pack shape.

## Symbolic variadic Tuple compositions

The semantic/metadata type systems can also retain proper Tuple terms whose entry sequence is still symbolic, for example an unresolved `TupleFromPacks { positionals, labeled }` derived from a variadic type binder such as `*Ts`.

A fixed-entry-plus-remainder `TupleShapeDescriptor` cannot exactly represent an arbitrary heterogeneous symbolic sequence:

```telos
Tuple<*Ts>
```

is not equivalent to:

```telos
(*: Any)
```

or to any homogeneous typed remainder. `Ts` may later specialize to a finite heterogeneous sequence, and its exact arity/order are part of the resulting Tuple type.

Therefore the Stable Tuples reflection rules are:

1. when runtime/generic specialization resolves symbolic lanes to a canonical Tuple shape, normalize first and reflect the resulting `TupleShapeDescriptor`;
2. while a symbolic lane remains unresolved, reflection must fail closed with an explicit unsupported/unreified-symbolic-shape result **unless** a future public reflection extension represents symbolic variadic lane terms exactly;
3. never approximate `TupleFromPacks` with `Unconstrained` or `Typed(Any)` tails.

If exact reflection of source expressions such as `TypeDescriptor.reflect<Tuple<*Ts>>()` under an unresolved variadic binder becomes a language requirement, the descriptor algebra needs an additional symbolic-lane representation—for example a descriptor of type-pack/static-domain terms or explicit lane-expansion segments. That extension is orthogonal to Pack→Tuple unification and is not silently invented by this spec.

Current `DescriptorPlan` already blocks `TypeNode::TupleFromPacks`, so this rule preserves fail-closed behavior while making the limitation explicit.

## Descriptor projection round trip

Projecting a valid `TypeDescriptor::Tuple(shape)` back into a runtime type must reconstruct:

- the exact fixed labels;
- the exact fixed element types;
- positional remainder;
- labeled remainder.

Closed shapes may use a closed Tuple runtime node.

Open shapes use the runtime's open Tuple representation.

The round trip must preserve the canonical shape (not pre-normalization source spelling), and must not produce Runtime Pack identity. A descriptor fixed-element sequence is metadata about a type, not an executable fixed-slot proof for a value.

## Malformed descriptor rejection

Descriptor projection must fail closed for:

- positional element after a labeled fixed element;
- duplicate fixed labels;
- invalid tail case;
- invalid nested descriptor;
- shape nesting beyond reflection limits;
- an impossible Tuple topology.

Reflection values are public data and cannot be trusted merely because they use the right constructors.

## Descriptor planner

The internal descriptor plan should converge from:

```rust
DescriptorPlan::Tuple(Vec<DescriptorPlan>)
DescriptorPlan::Pack(PackShapePlan<DescriptorPlan>)
```

to one shape-capable Tuple form.

Conceptually:

```rust
DescriptorPlan::Tuple(TupleShapePlan<DescriptorPlan>)
```

where:

```rust
TupleShapePlan<T> {
    elements: Vec<(Option<Box<str>>, T)>,
    positional_tail: TupleTailPlan<T>,
    labeled_tail: TupleTailPlan<T>,
}
```

Exact Rust names are not normative.

## Runtime descriptor plan

The same consolidation applies to the runtime-only reification plan.

Current:

```text
RuntimePlan::Tuple(Vec<RuntimePlan>)
RuntimePlan::Pack(PackShapePlan<RuntimePlan>)
```

becomes one complete Tuple plan.

This removes the current code branch that rejects labeled Tuple descriptors.

## Portable metadata TypeNode

The durable semantic type metadata must eventually encode Tuple shapes with the same information.

If current metadata has separate:

```text
TypeNode::Tuple
TypeNode::OpenTuple
TypeNode::Pack
```

compatibility readers may translate them into one internal Tuple shape.

The final schema should not require `Pack` to retain labels/remainders that Tuple itself owns semantically.

Artifact versioning is specified separately.

## Runtime overlay

Current runtime overlay has separate:

```text
Tuple
OpenTuple
Pack
OpenPack
```

with essentially the same ordered entries/remainder topology.

The target runtime overlay must preserve closed/open optimization if useful, but not semantic owner distinction.

Possible target:

```text
Tuple(elements)
OpenTuple {
  elements,
  positional_remainder,
  labeled_remainder,
}
```

where both closed and open forms allow labels.

A single shape node is also acceptable if it is efficient.

## Tail terminology

Current internal names such as `RuntimePackRemainder`, `PackTailPlan`, and `PackShapePlan` should migrate to Tuple/ordered-lane terminology once Pack identity is removed.

Renaming may be staged after semantic consolidation to reduce simultaneous churn.

The final architecture should not retain Pack terminology for a type feature that belongs to Tuple.

## Other reflection sequences

Fields such as:

```telos
Applied.arguments
Existential.arguments
Union.members
Intersection.members
Routes.arms
RecordRowDescriptor.fields
```

are ordered reflection sequences.

After Stable Tuples migration, their source types should be canonical Tuple sequence forms such as:

```telos
(*: TypeDescriptor)
(*: CallableSignature)
(*: RecordFieldDescriptor)
```

rather than `PositionalPack<T>`.

This source-surface migration is separate from the Tuple type descriptor shape itself but shares the same semantic rule.

## Structural equality/hash

`TypeDescriptor` structural equality and hash must include, for Tuple:

- ordered fixed-entry kind (positional/labeled);
- label for labeled entries;
- nested element descriptor exactness/equality as specified;
- positional tail case and payload;
- labeled tail case and payload.

Two descriptors that differ only by old Tuple-vs-Pack encoding but canonicalize to the same final Tuple shape must compare as the same semantic type after compatibility import.

## Reflection formatting

String/display formatting should use canonical Tuple type syntax.

Examples:

```text
()
(Int, String)
(Int, name: String)
(*: String)
(name: String, **: Any)
(***: Any)
(***: ...)
```

Formatting distinguishes typed Any and unconstrained tails even though admission bounds coincide (02). For mixed tail states, print each lane separately. It should not expose `Pack<...>` for canonical Tuple shapes after migration.

## Source compatibility

During deprecation, an old Pack type may be converted to the canonical Tuple shape before being surfaced to new reflection APIs only when its migration is explicitly authorized under spec 31. Historical descriptor readability is not authority to execute or reinterpret a legacy product.

If an explicitly versioned compatibility API needs to expose historical Pack identity, it must be isolated from the canonical `TypeDescriptor` algebra.

The default reflection system must not perpetuate Pack.

## Required tests

Reflection tests must cover:

- Unit;
- closed positional Tuple;
- closed labeled Tuple;
- mixed Tuple;
- open positional remainder;
- open labeled remainder;
- both open remainders;
- typed and unconstrained tails;
- duplicate-label rejection in descriptor projection;
- descriptor→runtime-type→descriptor round trip;
- runtime-type→descriptor→runtime-type equivalence;
- old Pack compatibility canonicalization;
- structural hash/equality parity;
- no `TypeDescriptor::Pack` in final reflected values.

## Deletion gate

The old `PackElementDescriptor`, `PackTailDescriptor`, `PackShapeDescriptor`, and `TypeDescriptor::Pack` may be removed only after:

- Tuple descriptor shape is complete;
- descriptor projection handles labels/open tails;
- metadata/runtime planners emit Tuple shape;
- every reflection consumer is migrated;
- compatibility artifact decoding is versioned.

The information currently carried by Pack reflection must be migrated, not discarded.
