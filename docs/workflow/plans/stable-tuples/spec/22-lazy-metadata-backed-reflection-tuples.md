# Lazy metadata-backed reflection Tuples

**Status:** Draft runtime/reflection optimization specification  
**Depends on:** `14-runtime-tuple-physical-representations.md`, `21-complete-tuple-type-reflection-shape.md`
**Owns:** Metadata-backed carriers, acquisition/snapshot authority, reification and lifetime.

## Purpose

This document defines a lazy Tuple representation backed directly by immutable semantic metadata for reflection sequences.

The goal is to remove the current eager pattern:

```text
plan every nested descriptor
→ recursively reify every nested descriptor
→ collect Vec<Value>
→ build positional Pack
→ store Pack inside reflected descriptor
```

when the program may inspect only one element, only the size, or none of the sequence at all.

## Verified current eager behavior

The current descriptor materializer uses helpers equivalent to:

```rust
fn descriptors(&mut self, plans: &[DescriptorPlan]) -> Outcome<Value> {
    let values = plans
        .iter()
        .map(|plan| self.descriptor(plan))
        .collect::<Outcome<Vec<_>>>()?;

    self.pack(values)
}
```

The `pack` helper calls `positional_pack`, which calls `finish_pack_value`.

Therefore nested reflection sequences are ordinarily reified eagerly as first-class Pack values during descriptor construction.

The same `positional_pack` pattern appears throughout route/declaration reflection.

## Target semantic surface

Reflection sequence fields are ordinary Tuple values.

Examples include:

```telos
TypeDescriptor::Applied.arguments
TypeDescriptor::Union.members
CallableSignature.parameters
RecordRowDescriptor.fields
TypeConstructor.parameters
```

Their source types are positional Tuple sequence forms such as:

```telos
(*: TypeDescriptor)
(*: ParameterDescriptor)
```

The runtime is free to realize those Tuple values lazily.

## Existing reflection-view precedent

The runtime already has a reflection-specific immutable view representation:

```text
RouteView {
    Arc<[Value]> backing
    start
    len
}
```

It supports O(1) count, index, and sub-window creation, and its source explicitly defines the payload as frozen at acquisition.

`RouteView` is currently exposed through dedicated reflection view classes rather than Tuple, so Stable Tuples does not simply relabel that object. It is nevertheless direct evidence that:

- reflection backing can be shared immutably;
- subviews need not copy elements;
- an escaping view can safely retain Arc-owned backing;
- acquisition snapshot semantics must be preserved.

The generic metadata-backed Tuple representation should reuse these principles rather than rebuilding eager Packs.

## Metadata Tuple representation

A reflection Tuple may be represented by immutable metadata coordinates rather than copied `ProductStorage`.

Conceptually:

```rust
MetadataTupleView {
    source: MetadataSequenceSource,
    start: u32,
    len: u32,
    element_kind: MetadataTupleElementKind,
    reification_context: ...,
}
```

The exact payload is implementation-defined.

The important property is that ordinary Tuple operations can read the sequence without first materializing every element.

## Source authority

A metadata-backed Tuple must identify an authoritative immutable source.

Examples:

- `MetadataPoolId` + type-node argument range;
- `MetadataPoolId` + callable parameter range;
- `MetadataPoolId` + declaration parameter range;
- an immutable descriptor-plan sequence owned by a stable reflection object;
- an installed, committed append-only runtime-overlay node or equivalent owned immutable overlay backing.

The view must not retain an unauthenticated pointer into temporary planning storage.

Not every current descriptor entry point is pool-keyed. In particular, `reify_published_slot` currently accepts a borrowed `&SemanticMetadataBundle`, and direct descriptor-plan materialization can operate on a transient `DescriptorPlan`.

Therefore laziness is permitted only when the producer can promote its source to durable ownership/identity. Otherwise it must either:

- retain an owned immutable plan/backing with a lifetime independent of the materializer stack; or
- use the dense Tuple fallback.

A borrowed planner slice may never escape merely because its contents originated from metadata.

## Metadata pool lifetime

The current VM `RuntimeTypingRegistry` stores loaded metadata pools as:

```rust
Vec<Arc<LoadedSemanticMetadata>>
```

and registration appends pools to that registry.

A metadata-backed Tuple may therefore use stable pool IDs/owned Arc-backed source identity while the VM exists.

The installed runtime type overlay is also append-only after nodes are committed, but **provisional IDs created inside `RuntimeTypingOverlayTypeTransaction` are not durable backing authority**: dropping an uncommitted transaction discards those nodes. A lazy Tuple may reference an overlay ID only after the owning node has been committed to a stable overlay, or it must retain its own immutable owned backing.

The representation must still validate source indices and must not assume arbitrary external references remain alive.

## Snapshot semantics

A lazy reflection Tuple is a snapshot of the reflection authority captured when its enclosing reflected value is acquired; it is not implicitly a live query against mutable runtime state.

For durable type metadata this is straightforward because the metadata pool is immutable.

For reflection domains that depend on runtime world/viewer state—such as dynamic route reflection—the lazy source must retain a frozen snapshot or equivalent acquisition authority. The current route-reflection subsystem already records immutable payloads and a `world_version` at acquisition.

A later element access must therefore not rescan the current dispatch world and silently return different members from those represented when the reflection object was created.

If a reflection producer cannot supply immutable snapshot backing, it must eagerly snapshot the relevant values/identities before publishing a lazy Tuple.

## Tuple class identity

A metadata-backed reflection sequence is semantically just Tuple. Zero visible entries canonicalize to Unit even for an initially empty metadata sequence, not only after slicing.

It must report:

```text
class == Tuple
```

and participate in the same Tuple:

- size;
- indexing;
- slicing;
- iteration;
- equality/exactness;
- hashing;
- spreading.

There is no `MetadataTuple` public class.

## Size

`size`, `positionalSize`, and `labeledSize` for a positional reflection sequence should read metadata counts directly.

For the common positional-only reflection sequence:

```text
size == metadata length
positionalSize == metadata length
labeledSize == 0
```

No nested descriptor is reified.

## Indexed element access

For:

```telos
descriptor.arguments[0]
```

the runtime should:

1. bounds-check index 0 against metadata length;
2. locate only metadata element 0;
3. reify only that descriptor/value;
4. return it.

No sibling element must be reified merely because the sequence is first-class Tuple. The declared open sequence type does not prove index zero exists; use spec 25's presence facts rather than the known payload type. If a separately proved fixed slot exists, spec 09 applies. Safe at and raising subscript preserve their distinct result/error contracts and any specialized Option recipe.

## Iteration

Iteration reifies one visible element at a time.

A metadata Tuple iterator conceptually carries:

```text
Tuple source
+
current index
```

and calls the element reifier lazily.

The iterator must preserve the ordinary Tuple order.

## Slicing

Slicing a metadata-backed positional sequence is O(1):

```text
same metadata source
+
adjusted start/len
```

An empty slice is Unit.

A full slice may reuse the receiver.

A slice does not eagerly reify the selected elements.

## Positionals/labeled views

Most reflection sequence fields are positional-only.

For such a Tuple:

- `positionals` may return the receiver;
- `labeled` returns Unit.

If future metadata-backed mixed Tuples exist, the same two-lane view model from spec `15` applies.

## Element reification

The metadata Tuple representation delegates each element to a typed reifier appropriate for its source.

Examples:

```text
type argument node
    → TypeDescriptor

callable parameter metadata
    → ParameterDescriptor

route arm metadata
    → CallableSignature
```

The reifier must use the same canonical reflection algebra as eager materialization.

Lazy execution may not change the reflected value. Validate publication authority, topology, indices and required metadata integrity before exposure; defer element reification only where failure timing is permitted by the canonical reflection contract. If eager acquisition would observably fail and no equivalent validation can establish it, retain the eager fallback rather than silently defer the error.

## Memoization

Element reification may be memoized when profitable.

Possible policies:

- no per-element cache;
- cache only reified heap Values;
- weak cache;
- small inline cache;
- source-specific shared cache.

Memoization is an optimization.

The semantics require only that repeated reads produce semantically exact reflected values.

## Rooting and GC

A metadata Tuple contains metadata coordinates rather than child heap Values until elements are reified.

Therefore its tracer must root only heap handles actually stored in its representation.

Reified returned descriptors are ordinary Values and are rooted by their consumer/runtime location.

The metadata source itself is retained through VM registry/owned backing, not through fake Value child edges.

## Exactness

A metadata-backed Tuple compares by visible Tuple semantics.

For two reflection sequence Tuples:

```text
same visible length
+
corresponding reflected elements ===
```

determines Tuple exactness.

The runtime may use stronger metadata-identity fast paths where sound.

Different metadata pools containing semantically equivalent descriptor sequences must not become inexact merely because their source IDs differ.

## Hashing

Tuple hash may be computed lazily over elements.

A hash operation necessarily observes every component required by Tuple hash semantics, so it may reify/inspect every element.

It still need not first allocate a dense Tuple root.

If metadata can supply an equivalent canonical structural hash without element Value creation, the runtime may use it as a certified fast path.

## Equality

Ordinary Tuple equality can similarly stream over metadata elements.

The operation may short-circuit on the first unequal element.

It should not allocate a dense Tuple root solely to run equality.

## Spreading

Expanding a reflection Tuple into an outgoing call or Tuple construction may iterate/reify visible elements directly into the destination argument builder.

It need not create a dense intermediate root.

## Escape

Unlike frame-local rest capture, a metadata-backed Tuple can itself be a stable first-class Tuple representation if its metadata source has VM-stable ownership.

Therefore ordinary escape from the constructing reflection function does **not** inherently require dense materialization.

This is a key optimization difference:

```text
frame-local virtual rest
    → must promote before frame lifetime ends

metadata-backed Tuple
    → may remain represented after escape
```

## Representation-independent Tuple kernels

The runtime Tuple observation boundary must accept:

- Unit;
- dense root;
- root slice/view;
- metadata-backed reflection Tuple.

Tuple primitives must not rely on matching only `Object::Tuple(TupleObject)`.

Spec 14 owns the carrier boundary; after metadata carriers are published, all public operations must support them or use a semantics-preserving fallback. No intrinsic can assume root-only representation.

## Reflection construction

A descriptor constructor should no longer require an already-built Tuple Value for every sequence field.

It may accept an internal metadata Tuple source and publish that as the field's Tuple value.

If the data object layout requires an ordinary `Value`, the metadata Tuple view itself is that Value.

No Pack publication step is needed.

## Descriptor-plan interaction

For metadata already expressed as `DescriptorPlan` trees, the implementation should avoid first recursively constructing all child descriptor plans solely to create a sequence.

Possible design:

- retain source metadata coordinates in the plan;
- construct a lazy sequence source directly;
- defer per-element plan conversion/reification until access.

The exact planner boundary can evolve independently.

## Runtime overlay sequences

A runtime overlay type may not have a durable `MetadataPoolId`.

For overlay-owned reflection sequences, the runtime may use:

- immutable Arc-backed overlay sequence storage;
- a copied compact descriptor-plan vector;
- a dense Tuple fallback.

The lazy guarantee is strongest for durable metadata; overlay support may be incremental.

## Source-free artifacts

Lazy reflection must work after package source has been removed.

The backing authority is semantic metadata/artifact data, not AST/source text.

Qualification must include source-free artifact loading followed by reflected sequence access.

## Failure behavior

If metadata coordinates are invalid or the expected pool/node is unavailable, reflection fails through the existing explicit reflection/runtime error path.

It must not silently produce an empty Tuple or partial descriptor sequence.

## Required counters

Performance instrumentation should distinguish:

```text
reflection Tuple created
metadata-backed reflection Tuple created
dense reflection Tuple created
reflection element reified
reflection element cache hit
reflection Tuple densified
reflection Tuple slice created
```

These counters make eager-allocation regressions visible.

## Required tests

Tests must prove:

- constructing an Applied descriptor does not reify arguments when never accessed;
- `arguments.size` reifies zero argument descriptors;
- `arguments[0]` reifies only argument 0;
- iteration reifies incrementally;
- slicing does not reify elements;
- empty slice → Unit;
- root metadata Tuple and equivalent dense Tuple compare correctly;
- hashing/equality remain representation-independent;
- metadata Tuple survives escape;
- source-free artifact reflection works;
- GC does not retain unrelated reflected descriptor objects merely because the metadata Tuple exists;
- no Pack value is allocated for canonical reflection sequence fields.

## Performance gates

Spec 37 requires preservation of acquisition and failure barriers. Spec 42 P10/P11 separately measure committed-source observation and acquisition, with fresh and memoized selection controls.

The following are hard optimization gates:

```text
descriptor.arguments not observed
    → 0 sequence element reifications

descriptor.arguments.size
    → 0 sequence element reifications

descriptor.arguments[0]
    → 1 sequence element reification

descriptor.arguments[a..b]
    → O(1) Tuple-view creation
       + 0 immediate element reifications
```

A dense fallback is permitted for unsupported source kinds or cases where ownership, validation, or failure-timing equivalence cannot be established. It is not the canonical path for qualified immutable metadata sources.

## Independent qualification of acquisition and observation

Track acquisition validation, metadata/descriptor planning, carrier allocation and nested descriptor reification separately. Zero reifications is not proof of O(1) acquisition or zero planning. Only qualified already-validated indexable metadata can support constant-time observation without redoing potentially linear acquisition validation. Memoization must preserve exact reflected child identity and the frozen viewer/world snapshot; do not use ordinary value equality alone as proof of reification identity.
