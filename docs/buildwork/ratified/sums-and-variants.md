# Sums and variants

Status: ratified within the future proposal, revised 2026-11-07. Extends
[class-tower.md](../../spec/lang/objects/class-tower.md). Proposes related changes to
[reified-types.md](reified-types.md), [selectors.md](selectors.md),
[surfaces.md](surfaces.md) and TDR-0080 §13 if adopted.

Product and Sum classify structural shape. `SumData` supplies the
universal instance-side operation shared by sum values, the `Sum` conformance
supplies family reflection, and `Variant` carries exact-variant metadata.
Nothing reflective is generated on a sum or variant class.

## Traits

```telos
trait Product {
  type Kind: ProductKind
}

/// A declaration-defined closed family of variants.
///
/// Compiler-derived for sum roots only. The provided class-side member reads
/// canonical sum metadata and remains viewer-relative.
trait Sum {
  final const native Self.variants(
    viewedFrom viewer: Module
  ) -> VariantSetDescriptor
}
```

- **SUM-SEALED.** `Product` and `Sum` are both compiler-derived sealed
  classification traits. They do not unconditionally expose structural payload
  shape (AUTH-STRUCTURAL-CLASSIFICATION, AUTH-STATIC-SHAPE-PUBLIC,
  [reflection-authority.md](reflection-authority.md)).
- **SUM-DISJOINT.** `Sum` holds for sum roots only. `Product` holds for product
  declarations and every exact variant. No type has both, and conformance doesn't
  flow between a variant and its root: `Option<Int>::Some |= Product` and
  `Option<Int> |= Sum`, but neither opposite pair.
- **SUM-ROOT-CLASS.** `S |= Sum` holds exactly when the direct superclass of `S`'s
  class is `SumData`. Both facts come from one declaration, so they can't drift apart.
- **SUM-CONFORMANCE-EXACT.** Trait conformance does not follow nominal inheritance.
  A variant is a subclass of its sum root but does not thereby conform to `Sum`.
  Root membership and trait evidence remain separate facts.
- **SUM-VARIANTS.** `Self.variants(viewedFrom:)` is provided by the sealed
  `Sum` trait and is available only through conformance of the sum root. It is not
  an inherent class-side member copied into the root, and variant metaclasses do not
  acquire it merely by inheriting from the root's metaclass.
- **PRODUCT-STATIC.** `Product` gains no runtime members, so a variant's
  conformance costs nothing at runtime.
- **SUM-GLOBAL-CONFORMANCE.** `Product` and `Sum` conformance is global and
  compiler-derived. Visibility affects shape observation, not conformance.
- **VARIANT-PRIVACY.** A caller may know a value belongs to a sum without
  authority to enumerate private variants or inspect private payload fields.
  Reflection cannot bypass source visibility or exhaustiveness rules.

## `SumData`

```telos
native primitive class SumData is Data {
  /// This value's exact variant. Total.
  final const native variant -> Variant
}
```

- **SUMDATA-ENTRY.** `variant` is the one sum-specific instance member supplied
  by the common base class. `x: SumData` is the runtime type for "some sum
  value", and `x.variant` is total.
- **SUMDATA-NOT-SUM.** `SumData !|= Sum`. The base class ranges over unrelated
  sum families and has no single closed variant set of its own.
- **SUMDATA-RESERVED.** By FIN-NO-REDEFINE, a sum can't declare a variant component
  or member named `variant`. The sealed `Sum` default supplies the class-side
  `variants` selector for sum roots. Products aren't affected.
- **VARIANT-NO-GEN.** The compiler generates no reflective method per sum or per
  variant. `SumData#variant` and the `Sum` default read the variant tables the VM
  already registers.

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
| `Self.values` for all-nullary sums | Deferred: likely a library operation over `Enum + Bounded`, not a `Sum` member |
| `Enum` for all-nullary sums | Explicit only: write `deriving Enum`; automatic conformance is never inferred from sum shape |
| Ordering | Not derived from sum declaration order; `Ord` remains independent |
| `successor`, `predecessor` | Owned by `Enum`, not `Sum` |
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
- **`docs/specs/objects/enums.md`.** Closed-sum runtime semantics adopt the
  `SumData` base and `variant` vocabulary. `Enum` remains an ordinary core trait
  name, not a declaration keyword or a second algebraic declaration category.
  A nullary sum opts into enumeration with trailing `deriving Enum`; the derived
  coordinate uses applicable variants in declaration order.
- **TDR-0080 §13.** Adopts the vocabulary above.

## Implementation

- `telos-core/src/vm/adt.rs:103-104`: sum roots take `SumData` as their parent.
- `telos-core/src/vm/adt.rs:85`: variant classes get an ordinary metaclass.
- `packages/universe/src/reflection/structural.telos`: declare `SumData`, move family enumeration to the sealed `Sum` default, and update `Variant`.
- `telos-semantic/src/structural_reflection.rs:432`: build `(owner, selector)`, and
  add member projections for the derived attributes.
- Confirm that `EnumVariantDuplicate`
  (`telos-semantic/src/checker/algebraic_declaration.rs:345`) rejects equal
  selectors.
- Add `deriving Enum` validation/lowering for sum declarations: reject any declared
  payload variant; for each exact application, map applicable nullary variants densely
  in declaration order without reusing `Variant.index`.

## Open

- **`owner`'s type.** `TypeDescriptor` at runtime and `Type` statically must be
  one thing, or convert totally. Probe 06 decides.
- **Record-shaped variant selectors.** VARIANT-ID needs each to be well-defined and
  unique, including under label reordering.
- **Public structural capability spelling.** The exact API for statically
  exposing globally public product/sum shape remains open; it cannot expose
  private structure through an unconditional associated type.
- **ENUM-DERIVING-EXPLICIT.** A sum receives `Enum` conformance only when its
  declaration explicitly writes `deriving Enum`; nullary shape alone never implies it.
- **ENUM-DERIVING-NULLARY.** `deriving Enum` is well-formed on a sum only when every
  declared variant is nullary. A payload-bearing variant rejects the derivation even if
  it is impossible for some particular type application.
- **ENUM-DERIVING-APPLICABLE.** For an exact applied sum, the derived enumeration
  consists of that application's applicable variants in source declaration order,
  densely reindexed from zero. GADT-inapplicable variants are skipped.
- **ENUM-DERIVING-INDEX.** `Enum.ordinal` is the dense coordinate above and is never
  defined to be `Variant.index`. The latter remains the source-definition position,
  so gaps caused by inapplicable variants do not leak into the enumeration.
- **ENUM-DERIVING-AUTHORITY.** Writing `deriving Enum` intentionally exports the
  ability to construct/enumerate values through the `Enum` API, including values of
  otherwise non-public nullary variants. It does not expose their selectors, names,
  `Variant` metadata or payload reflection; those remain viewer-relative.

Future tests should verify that `Rational |= Product` remains true outside its
owner while private `ProductShape` is unavailable there, and that public
variant enumeration and payload shape vary by viewer without changing global
`Sum` conformance.
