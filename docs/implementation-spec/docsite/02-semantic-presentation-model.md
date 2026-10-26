# 02 — Semantic presentation model

This document specifies the compiler-side data model: what `PresentationSectionV1`'s
API-surface half carries after the redesign, how each entity is identified, and which facts
are explicit fields instead of encoded text. It closes defects D1–D4, D6 (the data half),
D9, D10, and D14 from [01](01-current-state-baseline.md).

Naming convention: existing wire types in `phalcom-compiler-artifact/src/presentation.rs`
(`PortableApiSymbol`, `PortableApiMember`, `PortableApiSignature`, `PortableApiSignatureToken`,
`PortableApiRelationship`) keep their names to bound the diff. New types follow the `V1`
suffix convention already used by the record half (`PortableDocMemberSideV1`,
`DocumentationRetentionV1`). The Rust below is the contract's shape, not final syntax;
field names may change, the invariants may not.

## 1. Design stance

The wire carries **entities** (symbols and members), **a reference table**, **signatures**
as flat element streams with semantic roles, and **relationships**. Everything a renderer
needs to make an atom interactive is one of: a reference index on a token, an anchor on a
member, or an edge in `relationships`. There is no field whose only meaning is "a string the
frontend should split on dots".

## 2. Typed targets

A **target** is a stable semantic identity. It reuses the identity types in
`phalcom-type-meta/src/identity.rs` rather than inventing a docs-only identity system.

```rust
pub enum PortableApiTargetV1 {
    /// A module-level declaration: class, trait, data, type alias, function, constant.
    Declaration(StableDeclarationRef),
    /// The class object of a declaration (its metaclass).
    Metaclass(StableDeclarationRef),
    Callable(StableCallableRef),            // carries StableDispatchSide
    Field(StableFieldRef),                  // carries StableDispatchSide
    DataComponent(StableDataComponentRef),
    Variant(StableVariantRef),
    VariantField(StableVariantFieldRef),
    /// An associated type declared by a trait. Identity is owner + source-level name.
    AssociatedType { owner: StableDeclarationRef, name: Box<str> },
    TypeMember(StableTypeMemberRef),
    /// A generic binder. `owner` is the declaring declaration or callable.
    TypeParameter { owner: PortableApiBinderOwnerV1, index: u32, name: Box<str> },
    /// A distinguished type or kind with no ordinary declaration site.
    Foundation(PortableApiFoundationV1),
}

pub enum PortableApiBinderOwnerV1 {
    Declaration(StableDeclarationRef),
    Callable(StableCallableRef),
}

pub enum PortableApiFoundationV1 { Any, Never, Unit, Dynamic, Type /* the kind of proper types */ }
```

Rules:

- **T1.** `AssociatedType` is identified by the owning trait and the source-level name, not
  by `AssociatedTypeRequirementId::index`. The compiler resolves index → name when it builds
  the target; two traits may reuse a name without aliasing because `owner` differs (DS-I6).
- **T2.** `TypeParameter` identity is `(owner, index)`. `name` is carried because binder
  names are display data and `index` alone is not human-readable; equality ignores `name`.
- **T3.** `Metaclass(d)` exists exactly when the compiler's hierarchy publishes a class
  object for `d` (OQ-5 settles which declaration kinds qualify; the default assumes classes
  and any declaration with class-side callables the hierarchy reifies).
- **T4.** `Foundation` is for entities that are not module declarations. Which of `Any`,
  `Never`, `Unit`, and `Type` are Universe declarations versus intrinsic `TypeData` nodes
  is [O]; task A3 records the answer and moves any Universe-declared entity to
  `Declaration` so there is one identity per entity. `Dynamic` is included because it is
  referenced by signatures, but it carries `lattice_position: Outside` in the graph
  (DS-I8, [06](06-hierarchy-and-type-system-explorer.md) §6).
- **T5.** Targets are totally ordered (derive `Ord`) so reference tables encode
  deterministically (DS-I10).

### 2.1 Doc ids

The bundle and the URLs address entities by a string **doc id**, a pure function of the
target. It is defined once, in [04](04-bundle-and-reference-index.md) §2, and used by
routes, anchors, search, and graph nodes. The compiler stores targets; only the bundle
projection renders doc ids. Existing local ids (`collections.iteration.MappedIterator`) are
preserved for declarations so current links survive.

## 3. References

```rust
pub struct PortableApiReferenceV1 {
    pub target: PortableApiTargetV1,
    /// The short spelling used in signatures: `Object`, `Item`, `I`.
    pub display_name: Box<str>,
    /// The fully qualified spelling used in previews: `object.object.Object`.
    pub qualified_name: Box<str>,
    /// Coarse kind for previews and iconography when the target is not defined in this artifact.
    pub kind: PortableApiReferenceKindV1,
}
```

The section gains a `references: Vec<PortableApiReferenceV1>` table, sorted by `target`,
deduplicated. Signature tokens carry `Option<u32>` indexes into it (§5). The table is the
source of the bundle's `referenceIndex` ([04](04-bundle-and-reference-index.md) §3).

- **R1.** `display_name` and `qualified_name` are stored, not derived, so a reference to a
  declaration the artifact does not define (another package, the Universe) still renders
  (DS-I7). The artifact need not contain the referent's record.
- **R2.** `display_name` is produced by the compiler's `SemanticTypePresenter`
  ([03](03-signature-presentation.md) §2). For ordinary declarations it is the declaration
  name; for a metaclass it is `<name> class`; for an associated type `Item`; for a field
  `_upstream`. Its qualified form is the dotted path, with the owner prefix for members
  (`MappedIterator._upstream`, `collections.iteration.Iterator.Item`).
- **R3.** A reference never embeds documentation text. Summaries come from the defining
  symbol when the bundle has it; otherwise the preview shows names and kind only.
- **R4.** The table is project-closed in the sense of the existing external-project rules:
  `PresentationSectionV1::collect_external_projects` must include projects named by
  reference targets so the artifact's external closure remains accurate.

## 4. Symbols, kinds, and declaration shapes

### 4.1 Symbol kind versus member kind

Today one enum, `PortableApiSymbolKind`, names both declarations and members, which is why
a data component is published as `Field` (D4). The redesign splits them.

```rust
/// What a top-level symbol is.
pub enum PortableApiSymbolKind {
    Module, Class, Metaclass, Trait, Data, TypeAlias, Function, Constant,
}

/// What a member of a symbol is.
pub enum PortableApiMemberKindV1 {
    InstanceField, ClassField, DataComponent, Variant, VariantField,
    Constructor, Method, Operator, Property, AssociatedType, TypeMember, StaticCase,
}
```

- **K1.** `PortableApiSymbolKind::Enum` is removed. An algebraic `data` declaration is
  `Data` whose shape is `Sum`. The retired `enum` keyword already never appears in
  rendered declarations.
- **K2.** `Constructor` is a member kind derived from `SourceCallableKind::Constructor`
  in the semantic source index. A constructor is also a class-side callable
  (`dispatch_side: Class`); the member kind only groups it. [R] for the source-kind
  attribute; task A5 verifies the field name.
- **K3.** `Operator` is derived from the selector, exactly as `is_operator` does today;
  it moves from a bundle-time guess to a published kind.
- **K4.** Wire tags for both enums are reassigned densely and the decoder rejects unknown
  tags, as it does now.

### 4.2 Declaration shape

The symbol gains a `shape` that states what the declaration **is**, replacing the loose
`superclass`, `conformances`, and `type_params` fields.

```rust
pub enum PortableApiDeclarationShapeV1 {
    Class {
        effective_superclass: Option<PortableApiReferenceIndex>, // None only for the root `Object`
        superclass_origin: PortableApiSuperclassOriginV1,
        metaclass: PortableApiReferenceIndex,
    },
    Metaclass {
        instance_class: PortableApiReferenceIndex,
        effective_superclass: PortableApiReferenceIndex,         // parent metaclass, or `Class` for `Object class`
    },
    DataProduct,                                                 // components are members of kind DataComponent
    DataSum,                                                     // variants are members of kind Variant
    Trait { refines: Box<[PortableApiReferenceIndex]> },
    TypeAlias,
    Function,
    Constant,
    Module,
}

pub enum PortableApiSuperclassOriginV1 { Explicit, ImplicitObject, Root }
```

Rules:

- **S1 (closes D1).** `effective_superclass` is always present for a class except the root.
  A class that omitted its superclass has `ImplicitObject` and a reference to `Object`.
  `Object` itself has `Root` and `None`. The renderer never suppresses `is Object`; the
  signature stream ([03](03-signature-presentation.md) §4) always contains it.
- **S2.** `superclass_origin` is visible only in previews and tooling. It never changes the
  declaration text. A class that wrote `class A is Object` explicitly has `Explicit`, an
  implicit one has `ImplicitObject`; both render identically.
- **S3.** `metaclass` is a reference to a `Metaclass(d)` target. A class page links it in
  the relationship strip ([05](05-declaration-pages.md) §6).
- **S4.** `type_params` as a bare `Box<[Box<str>]>` is removed. Binders are
  `TypeParameter` targets referenced from the signature; the ordered list is recoverable
  from the signature's binder group role (`GenericParameters`, [03](03-signature-presentation.md) §5).
- **S5.** Conformances are **not** in the shape. They are `ConformsTo` relationship
  edges (§8, DS-I3).

## 5. Members

```rust
pub struct PortableApiMember {
    pub id: PortableApiTargetV1,               // typed identity (new)
    pub anchor: Box<str>,                      // page-unique anchor
    pub name: Box<str>,
    pub kind: PortableApiMemberKindV1,         // was PortableApiSymbolKind
    pub dispatch_side: Option<PortableDispatchSideV1>, // Instance | Class; callables and fields
    pub mutability: Option<PortableApiMutabilityV1>,   // fields only
    pub parent: Option<PortableApiTargetV1>,   // VariantField → Variant; otherwise the owner
    pub signature_id: Option<Box<str>>,
    pub type_provenance: Option<PortableApiTypeProvenanceV1>, // fields, components, variant fields
    pub deprecated: Option<Box<str>>,
    pub flags: PortableApiMemberFlagsV1,       // abstract, final, native, primitive
    pub summary: Option<Box<str>>,
    pub body_markdown: Option<Box<str>>,
}
```

- **M1.** `dispatch_side` replaces `side: Option<PortableDocMemberSideV1>`. It is a fact
  about the member; whether it renders as `Self.new` or `new` is context (DS-I5, §6).
- **M2 (closes D3).** `mutability` is set from `FieldSemanticSignature::mutable` for
  `InstanceField`/`ClassField`, and is `Immutable` for `DataComponent`s (ADR-0080: data
  components are never mutable). It is `None` for non-storage members.
- **M3.** Fields are enumerated from `surface.instance.fields_by_name` today. The
  redesign also enumerates class-side stored fields (`ClassField`, ADR-0015
  `class-side-stored-static-fields`) so metaclass storage is representable.
- **M4.** `deprecated`, `flags` replace badges the frontend currently infers. They are the
  only per-member badges allowed (DS-I11, [05](05-declaration-pages.md) §9).
- **M5.** `PortableApiMember` is unique per `(owner symbol, anchor)` and per `id`.
  Anchors are stable encodings: callables `"{selector}:{instance|class}"`, fields
  `"{name}:field"` or `"{name}:class-field"`, components `"{local}:component"`, variants
  `"{selector}:variant"`, variant fields `"{variant-anchor}.{index}"`, associated types
  `"{name}:assoc"`. The suffix set is part of the contract because the bundle and the
  frontend share it for deep links.

### 5.1 Type provenance

```rust
pub enum PortableApiTypeProvenanceV1 {
    Declared,          // DeclaredTypeBasis::SourceAnnotation
    CompilerInferred,  // InitializerInference, BodyInference, ContextualTyping, PatternDecomposition
    TrustedNative,     // NativeSignature
    Generated,         // DeclarationSemantics, ConstructorSemantics
    Unknown,           // Unspecified, or DeclaredTypeState::Unknown
    Dynamic,           // DeclaredTypeState::Dynamic
}
```

The mapping reads `DeclaredTypeFact::basis` and `state`; it must stay in step with
`PublishedTypeAuthority` in `metadata/export.rs` so the two vocabularies do not drift. The
main declaration line never changes: it shows the type. The hover card for the member shows
`Compiler inferred` and similar ([05](05-declaration-pages.md) §7). This addresses D16.

## 6. Class-side members and the metaclass entity

The object model makes class-side behaviour a property of a class object
(ADR-0002 metaclass tower; ADR-0035 hierarchy policy). The presentation exposes that.

- **C1.** For each class, the compiler publishes a `Metaclass` symbol whose id target is
  `Metaclass(d)`, name `"<D> class"`, and shape `Metaclass { instance_class,
  effective_superclass }`.
- **C2 (no duplication).** A `Metaclass` symbol has an **empty `members` list on the
  wire**. Its member set is, by definition, the class-side members of its instance class
  (those with `dispatch_side == Class`), including constructors and `ClassField`s. The
  bundle projection materialises the metaclass page from that rule. This keeps one member
  record per entity and keeps `StableCallableRef { side: Class }` the sole callable identity.
- **C3.** The parallel rule is data, not code: for every class `X` with superclass `Y`,
  `relationships` contains `X → Y [Inherits]`, `X class → Y class [Inherits]`, and
  `X → X class [MetaclassOf]`. For `Object`, a single metaclass edge `Object class → Class
  [Inherits]` replaces the parallel pair, where `Class` is the direct superclass of `Object class`
  in `VM::create_class` (verified by D1; `Class.superclass` then reaches `Behavior`).
  **Provenance of the rule.** The semantic snapshot carries no metaclass data
  ([01](01-current-state-baseline.md) §3, fact 3); the tower is maintained at runtime by
  `VM::create_class`. The presentation therefore *derives* these edges from the snapshot's
  superclass edges with one documented function, `metaclass_projection(hierarchy)`, whose
  behaviour is exactly the language rule and not a naming convention. A conformance test
  builds a fixture class chain in the VM and asserts the runtime's metaclass `superclass`
  chain equals the presentation's metaclass `Inherits` edges (AT-GRAPH-3,
  [08](08-acceptance-tests.md)), so the two cannot silently diverge. AT-GRAPH-1 asserts the
  edges mechanically.
- **C4.** `InstanceOf` is published as `X class → Metaclass [InstanceOf]`. Verified by D1:
  `Metaclass` is a stable native primitive class in `packages/universe/src/object/metaclass.ph`
  (`object.metaclass.Metaclass`), and `VM::create_class` sets `class_mut(metaclass).set_class(metaclass_class)`
  where `metaclass_class` is `Metaclass`.
- **C5.** Trait and data declarations: verified by D1 that `VM::create_class` creates class objects
  only for `class` declarations. Trait and data declarations do not have class objects or metaclass
  entities (settling OQ-5). Class-side callables of a declaration without a published metaclass
  render in a "Static members" section on the declaration page ([05](05-declaration-pages.md) §6.3).

## 7. Relationships as the single graph authority

`PortableApiRelationshipKind` gains `MetaclassOf`, `InstanceOf`, and `Subtypes`:

```rust
pub enum PortableApiRelationshipKind {
    Contains, Inherits, ConformsTo, Refines, Requires, Implements, Overrides,
    MetaclassOf, InstanceOf,
    Subtypes,   // proper-type lattice covering edges; emitted in Slice D (OQ-4)
}
```

Endpoints change from `Box<str>` doc ids to `PortableApiTargetV1`, so an edge can end at
any entity including external ones and associated types.

- **G1 (closes D10).** `PortableApiSymbol::superclass` and `PortableApiSymbol::conformances`
  are **removed**. The bundle derives `superclass`, `subclasses`, `conformances`,
  `implementedBy`, and `metaclass` from edges. There is one writer and one reader of
  topology.
- **G2.** Edge meaning is fixed:

| Kind | Source → target | Meaning |
|---|---|---|
| `Contains` | module or declaration → child | structural containment |
| `Inherits` | class (or metaclass) → superclass (or super-metaclass) | single-inheritance chain |
| `ConformsTo` | declaration → trait | conformance contribution |
| `Refines` | trait → trait | trait refinement |
| `Requires` | trait → requirement member | requirement ownership |
| `Implements` | member → requirement | implementation of a requirement |
| `Overrides` | member → member | override |
| `MetaclassOf` | class → its metaclass | class-object relation (not inheritance) |
| `InstanceOf` | metaclass → class of the metaclass | runtime classification |

- **G3.** Edges are sorted and deduplicated by `(source, target, kind)` as today.
- **G4.** Subtype-lattice edges (`Never <: A <: Any`) are **not** modelled as
  `Inherits`. The explorer's lattice mode uses a distinct
  `Subtypes` kind, restricted to the finite declared-and-foundational universe
  ([06](06-hierarchy-and-type-system-explorer.md) §6). This is called out so that nobody
  routes lattice edges through class inheritance (DS-I8). OQ-4 records the decision.

## 8. Signature table

`PortableApiSignature` keeps `id` and an ordered element stream, but its element type
carries semantic roles and layout (full specification in
[03](03-signature-presentation.md) §3–§5):

```rust
pub struct PortableApiSignature {
    pub id: Box<str>,
    pub shape: PortableApiSignatureShapeV1,   // Declaration | Callable | Storage | Component | Variant | Constraint
    pub elements: Box<[PortableApiSignatureElementV1]>,
}
```

Signature ids keep the current deterministic form (`sig:{symbol}` and `{symbol}#{anchor}`)
so existing member links and tests stay meaningful.

## 9. Wire, versioning, and validation

- **W1.** The change is made **in place** to `PRESENTATION_SCHEMA_V1`, as the originating
  brief directs: no ecosystem has installed artifacts that must keep decoding, and the
  committed `artifacts/universe.telosc` lacks `PRESENTATION` entirely [V]. There is no
  dual decoder and no adapter layer. OQ-1 asks the owner to confirm in place versus a
  version bump, because an in-place layout change makes a stale V1 artifact fail with a
  structural decode error rather than a version error. The recommended mitigation under
  in-place is that the producer fingerprint changes with the encoder, so stale artifacts
  are rejected as stale before decoding is attempted; task A1 verifies that claim and
  falls back to a version bump if it does not hold.
- **W2.** Encoding stays canonical: sections and tables sorted, no map iteration order
  dependence (DS-I10, `TLD-I1`).
- **W3.** Budgets: the section gains limits for `references` count, `elements` per
  signature, group nesting depth, and relationship count, added to `ValidationLimits`
  alongside existing counts. Decoding goes through `AllocationBudget` as today.
- **W4 (referential validation).** On decode:
  1. every `Option<u32>` reference index is in range;
  2. every `Declaration`/`Metaclass`/member target defined in this section is unique;
  3. every signature id referenced by a symbol or member exists, and ids are unique;
  4. member anchors are unique per symbol;
  5. relationship endpoints resolve to a defined entity **or** a reference-table entry
     (external is legal, dangling is not);
  6. a `Class` shape with `superclass_origin == Root` has no `effective_superclass`, and
     every other class shape has one;
  7. no symbol carries both a shape and a conflicting kind (`Class` kind ↔ `Class` shape).
- **W5.** `collect_external_projects` includes projects from reference targets and
  relationship endpoints so package closure stays complete.
- **W6.** Stale-artifact behavior: the Universe artifact must be rebuilt after the change;
  tests that read `artifacts/universe.telosc` are gated on that rebuild
  ([09](09-implementation-plan.md) task A8).

## 10. What the compiler stops doing

| Today | After |
|---|---|
| Emit `@class ` modifier tokens | Emit `dispatch_side` only |
| Emit `let` for fields | Emit `mut`/bare per `mutability` |
| Skip `is Object` | Always emit effective superclass |
| Format types to one string | Emit a recursive element stream with references |
| Publish components as `Field` | Publish `DataComponent` |
| Publish `superclass`/`conformances` fields | Publish edges only |
| Print `::{index}` for associated types | Resolve to source name and a reference |
