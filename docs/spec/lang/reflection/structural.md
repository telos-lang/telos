# Structural reflection

Status: **authoritative for Telos NEXT**, accepted 2026-11-16; relocated and
reconciled with reflection authority, unified product semantics, and closed-sum
structural contracts on 2026-11-30; amended 2026-12-01; amended by
[TDR-0111](../../../decisions/accepted/0111-stable-tuples-single-ordered-product.md) (2026-12-14: `TypeDescriptor` and `TupleShapeDescriptor` reflect canonical `Tuple`/`Unit` shapes; proper `Pack` descriptors retired).

Semantic ownership: compiler-derived Product/Sum classification, the public
structural descriptor vocabulary in `universe.reflect.structural`, viewer-scoped
structural observation, and the reflection relationship of recognized
`Tuple` and `Record` families.

Product state, construction, decomposition, and sum declaration semantics remain
owned by the [product specifications](../product/README.md). Reflection authority is
owned by [Reflection authority](authority.md). Reified runtime type identity is owned
by [Runtime typing reflection](runtime-typing.md).

## 1. Classification is not observation

Structural classification is a global semantic fact.

A declaration may be compiler-classified as:

- `Product`;
- `OrderedProduct`;
- `UnorderedProduct`;
- `Sum`.

Viewer authority does not create or remove those classifications.

The classification capabilities are compiler-derived. Ordinary user `impl`
declarations cannot manufacture Product/Sum identity for an unrelated declaration.

The authoritative classification surface does **not** grant unconditional access to
complete private shape. Semantically it is equivalent to:

```telos
trait Product {
  type Kind: ProductKind
}

trait OrderedProduct {}
trait UnorderedProduct {}
trait Sum {}
```

`OrderedProduct` and `UnorderedProduct` may be derived independently of an
inheritance relation with `Product`; what matters is that the compiler establishes
one coherent structural classification.

An unconditional public associated type such as:

```telos
type Shape: ProductShape
type Variants: Variants
```

cannot be part of the universal Product/Sum classification contract when it could
reveal structure unavailable to some valid viewer.

This is the central boundary:

```text
classification
    global, compiler-derived

shape observation
    authority-sensitive
```

## 2. Product descriptor vocabulary

`ProductKind` distinguishes:

```telos
intrinsic data ProductKind {
  Ordered
  Unordered
}
```

`ProductShape` carries the corresponding structural descriptor:

```telos
intrinsic data ProductShape {
  Ordered(_ shape: OrderedShape)
  Unordered(_ shape: UnorderedShape)
}
```

These are descriptive values. Possession of one does not itself grant authority to
obtain a stronger descriptor for the same semantic type.

### Ordered products

Ordered shapes retain independent positional and labeled lanes and their tails:

```telos
intrinsic data OrderedTail<Rest> {
  Closed
  Typed(_ valueType: Type)
  Unconstrained
  Captured(_ rest: Rest)
}

type PositionalTail = OrderedTail<PositionalPack<Type>>
type LabeledTail = OrderedTail<LabeledPack<Type>>

intrinsic data OrderedShape(
  _ entries: CompletePack<Type>,
  _ positionalTail: PositionalTail,
  _ labeledTail: LabeledTail,
)
```

A viewer-scoped ordered product projection is a visible projected prefix where the
underlying product uses visibility-restricted components. It does not expose
slot-only coordinates through ordinary structural observation.

### Unordered products

Unordered shapes use keyed field metadata:

```telos
intrinsic data Presence {
  Required
  Optional
}

intrinsic data FieldInfo(
  _ valueType: Type,
  _ presence: Presence,
)

intrinsic data ProductField(
  _ key: FieldKey,
  _ valueType: Type,
  _ presence: Presence,
)

type FixedFields = { **[FieldKey]: FieldInfo }

intrinsic data UnorderedTail {
  Closed
  Typed(_ keyType: Type, _ valueType: Type)
  Unconstrained(_ keyType: Type)
  Captured(_ rest: UnorderedShape)
}

intrinsic data UnorderedShape(
  _ fields: FixedFields,
  _ tail: UnorderedTail,
)
```

`FieldLookup` distinguishes required, optional, absent, and unknown results.
`UnorderedShape.View` is a one-step structural decomposition, not a requirement to
allocate a recursive list.

A viewer-scoped unordered product projection contains the visible projected
`FieldKey` subset. Absence from that projection is not proof that the semantic
value has no inaccessible or slot-only state.

## 3. Viewer-scoped structural observation

The public reflection model distinguishes the global classification above from an
authority-scoped structural view.

Conceptually, runtime type reflection exposes:

```telos
descriptor.structural(viewedFrom: viewer) -> StructuralObservation
```

with source-owned descriptive data equivalent to:

```telos
intrinsic data StructuralObservation {
  NonStructural
  Product(_ kind: ProductKind, _ shape: ProductShape)
  Sum(
    _ requirements: StructuralRequirements,
    _ variants: Variants,
  )
}
```

The returned value is a **projection for that viewer**, not a proof that no additional
inaccessible declaration structure exists.

Therefore:

- omitted product components may be inaccessible rather than absent;
- omitted root structural requirements may be inaccessible rather than nonexistent;
- omitted variants may be inaccessible rather than nonexistent;
- omitted payload components may be inaccessible rather than absent.

Within a viewer-scoped `ProductShape`, a `Closed` ordered/unordered tail means
that the **projected surface** has no further observable entries. It is not, by
itself, proof that the semantic value has no inaccessible or slot-only coordinates.
The same rule applies to a `Variant.shape` carried by a viewer-scoped sum
observation.

Code requiring proof of a declaration's complete structural universe must possess an
operation/capability that explicitly promises complete observation. The general
classification traits do not provide that proof.

Complete declaration metadata, where separately authorized, may describe otherwise
nonprojectable structural facts. That still does not create a value-extraction route
for slot-only state.

## 4. Sum structural descriptors

A sum root is not a product.

Its viewer-scoped structural observation contains two distinct projections:

1. root structural requirements common to every applicable exact case;
2. viewer-observable exact variants and their immediate payload product shapes.

### Root structural requirements

A root structural requirement is reflected separately from variant payload state:

```telos
intrinsic data StructuralRequirement(
  _ name: Symbol,
  _ valueType: Type,
)

type StructuralRequirements =
  PositionalPack<StructuralRequirement>
```

A `StructuralRequirement` describes a common structural projection contract. It
does **not** describe a slot, root storage coordinate, constructor argument, or shared
`DataComponentId`.

The declaration's semantic requirement identity remains distinct from every
case-local component that witnesses it.

Requirement visibility is enforced by structural observation authority. The
descriptor above therefore need not embed a second access-control mechanism merely
to prevent weaker viewers from observing a requirement they cannot name.

### Variants

Immediate variant descriptors remain:

```telos
intrinsic data Variant(
  _ name: Symbol,
  _ shape: ProductShape,
)

type Variants = PositionalPack<Variant>
type VariantNames = PositionalPack<Symbol>
```

`Variant.shape` describes the immediate exact-case payload product as observable to
the viewer. It includes ordinary case-owned components that happen to witness root
structural requirements; those components are not removed or duplicated merely
because a root contract refers to them.

Root structural requirements are **not** folded into a synthetic common product
shape, and they do not make the sum root conform to `Product`.

Reflection of a recursive payload records recursive `Type` references rather than
recursively expanding the entire declaration graph.

Visible variants preserve declaration order. Repeated visible variant names are not
collapsed merely because their Symbols are equal.

## 5. Authority rules

Structural reflection obeys the general reflection authority model.

- Product/Sum classification is global and viewer-independent.
- Product shape observation is viewer-relative.
- Sum root-requirement observation is viewer-relative.
- Variant identity and payload observation are viewer-relative where declaration
  access restricts them.
- Cached or interned structural descriptors are data, never permission.
- A descriptor obtained under stronger authority cannot be reused as authorization
  for a weaker viewer.
- Reflection cannot synthesize a getter or decomposition path for slot-only state.
- Diagnostics and reflection must not reveal inaccessible names, types, positions,
  or counts merely to explain a weaker structural view.

The authoritative access model is [Reflection authority](authority.md).

## 6. Recognized structural families

The primordial recognized product families are:

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
`Tuple` (`intrinsic data Tuple<***Es>(***Es)`) is the single public ordered product (proper `Pack` is retired per TDR-0111).
```

Recognition is by canonical owner identity, never by declaration name or shape
imitation.

Recognition grants syntax, type-formation, and canonical descriptor privileges; it
does not erase nominal owner identity or grant observation authority over arbitrary
user data.

`Tuple` is the single public ordered product (proper `Pack` is retired per TDR-0111). `Record` is an unordered product keyed
by `FieldKey`.

`Unit = Tuple<>` is the nullary Tuple specialization. `Record<>`
remain distinct exact types.

The detailed value laws and recognized-owner semantics are owned by
[Recognized products](../product/recognized-products.md).

## 7. Tuple and Record reflection details

`Tuple` retains independent positional and labeled lanes (proper `Pack` is retired per TDR-0111).
Internal kinded binder lanes (`PositionalPack`, `LabeledPack`, `CompletePack`) are private type-level representations only.
specializations.

Tuple labels do not turn Tuple into an unordered product. Positional entries precede
labeled entries in its ordered structural shape, and labeled order remains
significant.

Record semantic identity is keyed by `FieldKey`:

```telos
type FieldKey = Symbol | String | Int | Bool
```

A runtime Record API may separately preserve insertion/enumeration order. That
observable enumeration order does not redefine the semantic identity of
`UnorderedShape`.

## 8. Static shape exposure

A static associated complete-shape projection is legal only when exposing that shape
cannot reveal information inaccessible to a valid user of the projection.

Therefore the general Product/Sum classification traits do not themselves promise
complete `Shape`, `Entries`, `UnorderedShape`, or `Variants` associated types.

Recognized public structural families and other declarations whose complete
structural surface is globally public may expose static shape operations through
their owning specifications.

For opaque or partially visible user data, complete static shape requires explicitly
authorized structural reflection rather than universal trait projection.

### Symbolic and unavailable component evidence

Structural classification, observable shape topology and component type
specialization are separate judgments. An abstract type parameter does not
by itself make an otherwise known shape unavailable. A symbolic type may
appear in a descriptor only where the descriptor domain can represent it
with its correct binder and scope. For example, the entries of Pair<T> may
retain T symbolically and specialize to Int when observing Pair<Int>.

Constructor-local existential parameters retain their own scopes; a reflected
case of Expression<Int> may still contain a constructor-local U. No free
existential variable may escape through a public descriptor. If the current
descriptor domain cannot faithfully express its scope, the projection remains
stuck rather than fabricating or erasing the type. This rule does not ratify
a new public binder-bearing descriptor syntax or change the runtime Type domain.

Specialization preserves its actual outcome through the semantic boundary:

| Evidence | Outcome |
|---|---|
| Canonical, admissible type | Reduced descriptor |
| Scoped symbolic type | Faithful symbolic descriptor where admissible; otherwise stuck |
| Unresolved associated projection | Stuck with original projection evidence |
| Unavailable semantic prerequisite | Blocked with its actual reason |
| Invalid request | Invalid |
| Broken compiler invariant | Internal error |

Do not collapse these states into an unqualified absent type. Unit, Any and
arbitrary concrete types are never substitutes for missing evidence.

Filter inaccessible components before materializing observable types. Hidden
component specialization failures do not independently block a known observable
shape; complete-state operations retain their own evidence obligations. Ordered
variant shapes preserve positional and labeled lanes, and unordered variants
preserve visible FieldKeys, using the same canonical projection authority as
decomposition. Static shape admission remains subject to the authority rules
above, including when symbolic.

### Implementation-alignment note

The current Universe source at
`packages/universe/src/reflect/structural.telos` still contains unconditional
associated shape projections on `Product`, `OrderedProduct`, `UnorderedProduct`,
and `Sum`. It also does not yet expose the canonical
`TypeDescriptor.structural(viewedFrom:)` projection described here.

Those are implementation migration gaps relative to this authority-safe
specification; existing implementation surface is not authority for leaking private
structure.

## 9. Normative invariants

| ID | Rule |
|---|---|
| `STRUCT-CLASSIFICATION-GLOBAL` | Product/Sum classification is compiler-derived and viewer-independent. |
| `STRUCT-CLASSIFICATION-NO-SHAPE-LEAK` | Universal classification traits do not unconditionally expose private complete shape. |
| `STRUCT-PRODUCT-SHAPE` | Product reflection uses ProductKind/ProductShape descriptor vocabulary. |
| `STRUCT-VIEWER-PROJECTION` | Structural observation is a viewer-scoped projection, not proof of complete hidden structure. |
| `STRUCT-PROJECTION-CLOSED` | A Closed tail in a viewer projection closes the projected surface, not necessarily the hidden semantic structure. |
| `STRUCT-ORDERED-PREFIX` | Authority-filtered ordered product observation preserves the visible projected prefix. |
| `STRUCT-UNORDERED-FILTERED` | Authority-filtered unordered product observation preserves the visible key subset. |
| `STRUCT-SUM-ROOT-REQUIREMENTS` | Sum reflection represents root structural requirements separately from variant payload state. |
| `STRUCT-SUM-NOT-PRODUCT` | Common structural requirements do not make a sum root a Product. |
| `STRUCT-SUM-VARIANTS` | Visible Variant descriptors preserve declaration order and immediate payload shape. |
| `STRUCT-VARIANT-IMMEDIATE` | Variant shape describes immediate case-owned payload structure only. |
| `STRUCT-RECOGNIZED-NOMINAL` | Tuple and Record remain distinct nominal owners (proper Pack retired per TDR-0111). |
| `STRUCT-TUPLE-LANES` | Tuple keeps positional and labeled lanes distinct. |
| `STRUCT-RECORD-ENUM-ORDER` | Runtime Record enumeration order does not redefine unordered structural identity. |
| `STRUCT-STATIC-SHAPE-AUTH` | Complete static shape exposure requires globally public shape or explicit authority. |
| `STRUCT-CACHE-NOT-AUTHORITY` | Reflected structural metadata cannot amplify viewer authority. |
| `STRUCT-SYMBOLIC-SCOPE` | Symbolic descriptors preserve scope; unrepresentable scoped evidence remains stuck. |
| `STRUCT-EVIDENCE-NO-FABRICATION` | Specialization outcomes remain distinct and no missing type is fabricated. |
| `STRUCT-FILTER-BEFORE-SPECIALIZE` | Inaccessible fields do not impose observable type-materialization obligations. |
