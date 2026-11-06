# Sums and variants

Status: ratified within the future proposal, revised 2026-11-06. Extends
[class-tower.md](class-tower.md). Proposes related changes to
[reified-types.md](reified-types.md), [selectors.md](selectors.md),
[surfaces.md](surfaces.md) and TDR-0080 §13 if adopted.

The trait declares, the base class implements, and the descriptor carries.
Nothing reflective is generated on a sum or variant class.

## Traits

```telos
trait Product {
  type Kind: ProductKind
}

trait Sum {}
```

- **SUM-SEALED.** `Product` and `Sum` are both compiler-derived sealed
  classification traits. They do not unconditionally expose structural shape
  (AUTH-STRUCTURAL-CLASSIFICATION, AUTH-STATIC-SHAPE-PUBLIC,
  [reflection-authority.md](reflection-authority.md)).
- **SUM-DISJOINT.** `Sum` holds for sum roots only. `Product` holds for product
  declarations and every exact variant. No type has both, and conformance doesn't
  flow between a variant and its root: `Option<Int>::Some |= Product` and
  `Option<Int> |= Sum`, but neither opposite pair.
- **SUM-ROOT-CLASS.** `S |= Sum` holds exactly when the direct superclass of `S`'s
  class is `Enum`. Both facts come from one declaration, so they can't drift apart.
- **PRODUCT-STATIC.** `Product` gains no runtime members, so a variant's
  conformance costs nothing at runtime.
- **SUM-GLOBAL-CONFORMANCE.** `Product` and `Sum` conformance is global and
  compiler-derived. Visibility affects shape observation, not conformance.
- **VARIANT-PRIVACY.** A caller may know a value belongs to a sum without
  authority to enumerate private variants or inspect private payload fields.
  Reflection cannot bypass source visibility or exhaustiveness rules.

## `Enum`

```telos
native primitive class Enum is Data {
  /// This value's exact variant. Total.
  final const native variant -> Variant
  /// Variant identities and visible metadata for the named viewer.
  final const native Self.variants(viewedFrom viewer: Module) -> VariantSetDescriptor
}
```

- **ENUM-ENTRY.** These two members are `Enum`'s runtime variant queries.
  `x: Enum` is the runtime type for "some sum value".
- **ENUM-RESERVED.** By FIN-NO-REDEFINE, a sum can't declare a variant component
  or member named `variant`, or a class-side member named `variants`. Products
  aren't affected.
- **VARIANT-NO-GEN.** The compiler generates no reflective method per sum or per
  variant. Natives read the variant table the VM already registers.

## `Variant`

```telos
/// One variant of one exact sum type. Interned (REFL-INTERNED).
intrinsic data Variant private(
  owner: TypeDescriptor,
  selector: Selector,
)

impl Variant {
  /// Authority-filtered metadata, including selector, owner, index and payload shape.
  const native metadata(viewedFrom viewer: Module) -> VariantDescriptor
}
```

For `Shape::Rect(width: 2.0, height: 3.0)` in
`data Shape { Circle(radius: Float)  Rect(width: Float, height: Float) }`:

| Expression | Result |
|---|---|
| `x.variant.metadata(viewedFrom: here).selector` | `#Rect(width, height)` |
| `x.variant.metadata(viewedFrom: here).index` | `1` |
| `x.variant.metadata(viewedFrom: here).shape` | the visible payload shape |
| `Shape.variants(viewedFrom: here)` | variants visible to this viewer, in declaration order |

- **VARIANT-ID.** A `Variant`'s identity is `(owner, selector)`, matching
  `VariantId`. Selectors are unique within an owner, while base names are not.
  Every other member is derived from this pair.
- **VARIANT-INDEX.** `index` is the zero-based declaration position. It isn't a
  discriminant, ABI value, or wire id. Reordering declarations changes it
  without changing identity, so persisted data stores the selector.
- **VARIANT-OWNER.** Variant identity records the exact root, so
  `Some(1).variant != Some("a").variant`. Identity remains stable while its
  metadata is projected for a viewer.
- **SUM-COHERENT.** A viewer's variant and shape metadata agree with its
  descriptor projection. A private variant may be absent from a weaker
  viewer's projected set without changing global `S |= Sum` conformance.

## Variant classes

- **VARIANT-CLASS.** Each variant has one class: a leaf, directly under its root,
  named like `Option::Some`, and shared by all applications (TDR-0080 §9).
- **VARIANT-METACLASS.** Each variant class has an ordinary metaclass, so the
  parallel rule holds without exception and `x.class` reaches the root's class-side
  methods.

## What isn't derived

| Candidate | Ruling |
|---|---|
| Flat `name`, `index`, `selector` on values | Rejected: they collide with payload components |
| `isCircle`-style predicates per variant | Rejected: `is` and `match` already do this |
| `copy`, `clone` | Rejected: VALUE-NO-COPY |
| `Self.values` for all-nullary sums | Deferred: needs conditional availability |
| Ordering, `successor`, `predecessor` | Deferred to the derived-behavior policy |
| Unfiltered runtime payload access | Rejected: structural observation is authority-sensitive |

## Vocabulary

- **VARIANT-WORD.** The surface and specs say `variant`, never `case`. Declaration
  syntax doesn't change.

| Earlier wording | Current proposal wording |
|---|---|
| exact case type | exact variant type |
| case-only behavior | variant-only behavior |
| case behavior class | variant class |
| closed-case contract | closed-variant contract |

This table records legacy vocabulary only; active proposal rules use the right
column.

Rust internals such as `ExactCase`, `AdtCaseObject`, `CaseDiscriminant` and
`AlgebraicCasePayloadKind` follow in a separate mechanical commit.

## Proposed amendments if adopted

- **`reified-types.md`.** The descriptor uses
  `Variant(_ sum: TypeDescriptor, _ selector: Selector)`, since a base name
  can't distinguish `Rect(_)` from `Rect(_, _)` (already ratified by BW-094).
- **`reflection-authority.md`.** Product/sum classification stays global;
  private shape and variant metadata are viewer-filtered.
- **`selectors.md`.** `Selector` gains `const symbol -> Symbol` and
  `const baseName -> Symbol`.
- **`surfaces.md`.** Use `exact variant D::V` for exact variant types.
- **`docs/specs/structural-sums.md`.**
  - §2 adopts the `Variant` above.
  - §3's family example uses distinct selectors, `Number(_)` and `Number(_, _)`,
    because parameter types don't create overloads.
  - §6 reads `variant.name` instead of matching positional components.
- **`docs/specs/objects/enums.md`.** This spec assigns declaration order its
  observable significance.
- **TDR-0080 §13.** Adopts the vocabulary above.

## Implementation

- `telos-core/src/vm/adt.rs:103-104`: sum roots take `Enum` as their parent.
- `telos-core/src/vm/adt.rs:85`: variant classes get an ordinary metaclass.
- `packages/universe/src/reflection/structural.telos`: update `Sum` and `Variant`.
- `telos-semantic/src/structural_reflection.rs:432`: build `(owner, selector)`, and
  add member projections for the derived attributes.
- Confirm that `EnumVariantDuplicate`
  (`telos-semantic/src/checker/algebraic_declaration.rs:345`) rejects equal
  selectors.

## Open

- **`owner`'s type.** `TypeDescriptor` at runtime and `Type` statically must be
  one thing, or convert totally. Probe 06 decides.
- **Record-shaped variant selectors.** VARIANT-ID needs each to be well-defined and
  unique, including under label reordering.
- **Public structural capability spelling.** The exact API for statically
  exposing globally public product/sum shape remains open; it cannot expose
  private structure through an unconditional associated type.

Future tests should verify that `Rational |= Product` remains true outside its
owner while private `ProductShape` is unavailable there, and that public
variant enumeration and payload shape vary by viewer without changing global
`Sum` conformance.
