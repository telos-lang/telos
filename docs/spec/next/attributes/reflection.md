# Attribute reflection and provenance

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: observation of applied attributes and attribute-produced
effects through Telos's existing reflection model.

This proposal is subordinate to the accepted reflection and dispatch owners:
[Reflection](../../lang/reflection/README.md),
[Runtime typing reflection](../../lang/reflection/runtime-typing.md),
[Reflection metadata](../../lang/reflection/metadata.md),
[Callable reflection](../../lang/dispatch/callable-reflection.md),
[Surfaces](../../lang/dispatch/surfaces.md),
[Structural reflection](../../lang/reflection/structural.md), and
[dispatch authority](../../lang/dispatch/authority.md).

## 1. One reflection ontology

> **Attributes annotate and elaborate existing reflection identities; they do
> not replace them.**

A mediated, transformed, represented, or registered declaration keeps its
canonical type/declaration/route identity. The proposal introduces no
`DecoratedMethod`, `AttributeRoute`, `DecoratedSurface`, or separate
attribute invocation system.

## 2. Method attributes

Accepted callable reflection already defines
`MethodDescriptor.attributes: PositionalPack<Any>`. That field remains the
canonical reflected Pack of attribute values attached to one logical method
arm.

The attribute proposal does not replace it with a parallel table and does not
require a canonical `method.attributes<A>()` primitive. Typed filtering may
be ordinary library convenience over the Pack.

A `DynamicMethod` continues to reflect through its existing
`descriptor`; `MethodTable` and `UnboundFrozenFamily.methods` continue to expose
MethodDescriptors.

Discovering attribute metadata grants no executable-method acquisition or
invocation authority.

## 3. Method effect provenance

Frozen provenance augments the existing MethodDescriptor through an accessor,
not a competing method identity:

```telos
impl MethodDescriptor {
  native attributeApplications
    -> PositionalPack<AttributeApplicationDescriptor>
}
```

The returned descriptors describe effects attached to the same logical arm.
They cannot be converted into `DynamicMethod`, `Method`, selected-arm
evidence, continuations, or compiler elaboration contexts.

## 4. Surface and route identity

`SurfaceDescriptor`, `SurfaceEntry`, `RouteDescriptor`, and
`CallableSignature` remain structural/type-contract descriptors. Applied
attributes and effect provenance are not fields of their semantic identity.

Thus:

```telos
@retry(every: 13s, maximum: 5)
fetch(_ id: Id) -> Item { ... }
```

has the same selector, callable signature, route identity and structural
surface entry as the same source declaration without `@retry`.

## 5. Nominal declaration metadata

Class/data/trait attributes do not become fields of `TypeDescriptor` or the
identity-bearing representation of `TypeConstructor`.

They are exposed by a descriptive projection keyed by the existing canonical
constructor:

```telos
intrinsic data DeclarationMetadata internal(
  declaration: TypeConstructor,
  attributes: PositionalPack<Any>,
  applications: PositionalPack<AttributeApplicationDescriptor>,
  storageMembers: PositionalPack<StorageMemberDescriptor>,
  components: PositionalPack<DataComponentDescriptor>,
  variants: PositionalPack<DataVariantDescriptor>,
)

impl TypeConstructor {
  native declarationMetadata(
    viewedFrom viewer: Module
  ) -> DeclarationMetadata
}
```

The query obeys the same viewer/access/world constraints as other reflection
operations. Supplying a viewer does not manufacture authority unavailable to
the caller. Private storage/member metadata is filtered exactly as ordinary
reflection authority requires.

`DeclarationMetadata` and the descriptor products below are immutable
`data`, matching the accepted reflection rule that immutable reflected facts
are values while live namespaces/capabilities remain identity-bearing classes.

Changing passive metadata does not change TypeDescriptor or TypeConstructor
semantic identity.

Runtime `Behavior` remains the accepted behavior identity. This proposal may
add only a descriptive convenience projection:

```telos
impl Behavior {
  native declarationMetadata -> Option<DeclarationMetadata>
}
```

For source-backed behavior it returns metadata keyed to that behavior's
canonical `TypeConstructor`; source-less generated behavior returns
`Option::None` unless its owning specification defines equivalent source
metadata. This does not add a parallel `Behavior.attributes` identity path.

## 6. Storage-member metadata

Attributes on class fields/stored properties need a descriptive home without
turning hidden/physical layout into source fields:

```telos
intrinsic data StorageMemberKind {
  Field
  Property
}

intrinsic data StorageMemberDescriptor internal(
  owner: TypeConstructor,
  sourceIndex: Int,
  name: Symbol,
  kind: StorageMemberKind,
  logicalType: TypeDescriptor,
  isMutable: Bool,
  attributes: PositionalPack<Any>,
  applications: PositionalPack<AttributeApplicationDescriptor>,
)
```

`sourceIndex` is declaration order, not a physical object offset. A
`@signal`, `@atomic`, or representation attribute can therefore be
reflected without fabricating a behavioral selector or exposing hidden
storage.

## 7. Data component and variant metadata

Product/Sum reflection continues to own `ProductShape`, `OrderedShape`,
`UnorderedShape`, and `Variant`. Attribute metadata never changes those
structural values.

Component and variant metadata are descriptive:

```telos
intrinsic data DataComponentDescriptor internal(
  owner: TypeConstructor,
  variant: Option<Symbol>,
  sourceIndex: Int,
  name: Option<Symbol>,
  logicalType: TypeDescriptor,
  attributes: PositionalPack<Any>,
  applications: PositionalPack<AttributeApplicationDescriptor>,
)

intrinsic data DataVariantDescriptor internal(
  owner: TypeConstructor,
  sourceIndex: Int,
  name: Symbol,
  attributes: PositionalPack<Any>,
  applications: PositionalPack<AttributeApplicationDescriptor>,
  components: PositionalPack<DataComponentDescriptor>,
)
```

For product data, `variant` is `Option::None`. A component owned by a sum
variant records `Option::Some(variantName)`; its `sourceIndex` is local to
that variant. Variant order and component order remain declaration order.

A physical representation attribute may change component storage while
`logicalType` and the structural Product/Sum description remain unchanged.
Likewise, attributes attached to a sum variant are reflected through
`DataVariantDescriptor` rather than changing the structural
`Variant(name, shape)` value.

## 8. Application and effect descriptors

```telos
intrinsic data AttributeStage {
  Static
  RuntimeRetained
}

intrinsic data AttributeTargetDescriptor {
  Declaration(_ owner: TypeConstructor)
  Method(_ method: MethodDescriptor)
  StorageMember(_ owner: TypeConstructor, _ sourceIndex: Int)
  DataComponent(
    _ owner: TypeConstructor,
    _ variant: Option<Symbol>,
    _ sourceIndex: Int,
  )
  DataVariant(_ owner: TypeConstructor, _ sourceIndex: Int)
}

intrinsic data AttributeEffectDescriptor {
  HiddenState
  StorageRepresentation
  ImplementationTransform
  ImplementationProvider
  Registration
  RuntimeMediation
}

intrinsic data AttributeApplicationDescriptor internal(
  sourceOrdinal: Int,
  value: Any,
  stage: AttributeStage,
  target: AttributeTargetDescriptor,
  effects: PositionalPack<AttributeEffectDescriptor>,
)
```

These are immutable descriptive values. Their identities do not act as
compiler target/context authority.

## 9. Hidden layout and runtime state

Hidden attribute slots are absent from ordinary source-field/component
reflection and from behavioral surfaces.

Ordinary attribute provenance exposes only the safe effect category
(`HiddenState` or `StorageRepresentation`). It does not expose hidden-state
types, physical representation types, raw offsets, VM slot indexes, hidden
receivers, mutable `LayoutSlot` handles, continuations, or live
cache/lock/breaker/reactive state.

A compiler/debugger may expose richer implementation provenance only through a
separately authorized tooling capability. Such privileged diagnostics are not
part of ordinary runtime reflection.

Representation attributes never replace the reflected logical type with their
physical storage type.

## 10. Registration

Registration records refer to existing canonical declarations. Registration
does not create another route, method, SurfaceEntry, or executable reflection
handle.

Framework registries own their key/duplicate semantics. Heterogeneous runtime
erasure is permitted only after a statically checked adapter has been created.

## 11. Worlds, authority, and snapshots

Attribute metadata follows the publication world/snapshot of its owning
descriptor. Later publication does not mutate a previously captured
MethodDescriptor or DynamicMethod descriptor.

Cached metadata grants no stronger viewer/access authority. Metadata discovery
never bypasses callable acquisition, holder, route, visibility, or checked
boundary rules.

## 12. Reflection representation and cost

Frozen attached attributes should be exposed as immutable Packs/views over
publication-owned metadata where practical. Implementations should avoid
cloning an entire attribute vector into a fresh List for every query.

This optimization may not weaken immutable observation, viewer authority,
world lifetime, or canonical value identity.

## 13. Invariants

| ID | Rule |
|---|---|
| ATTR-REFL-ONE-ONTOLOGY | attributes enrich existing reflection identities rather than creating decorated identity hierarchies |
| ATTR-REFL-METHOD-DESCRIPTOR | callable attribute values remain MethodDescriptor metadata |
| ATTR-REFL-METHOD-PROVENANCE | effect provenance is an accessor on the existing descriptor identity |
| ATTR-REFL-NO-SURFACE-METADATA | attributes/effects do not participate in SurfaceDescriptor/RouteDescriptor/CallableSignature identity |
| ATTR-REFL-DECL-METADATA | nominal declaration attributes are descriptive metadata keyed to TypeConstructor |
| ATTR-REFL-STORAGE-METADATA | field/property attributes are descriptive and do not expose physical layout |
| ATTR-REFL-COMPONENT-METADATA | component and variant attributes do not alter Product/Sum structural descriptors |
| ATTR-REFL-NO-AUTHORITY | metadata/provenance observation grants neither execution nor elaboration authority |
| ATTR-REFL-LOGICAL-TYPE | representation attributes preserve reflected logical types |
| ATTR-REFL-SNAPSHOT | attribute metadata follows owning descriptor publication-world rules |
| ATTR-REFL-NO-LIVE-STATE | ordinary reflection exposes frozen safe provenance categories, not hidden representation or mutable runtime policy state |
