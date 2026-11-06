# Sums and variants

Status: ratified within the future proposal on 2026-11-05. Extends
[class-tower.md](class-tower.md). Proposes related changes to
[reified-types.md](reified-types.md), [selectors.md](selectors.md),
[surfaces.md](surfaces.md) and TDR-0080 §13 if adopted.

The trait declares, the base class implements, and the descriptor carries.
Nothing reflective is generated on a sum or variant class.

## Traits

```telos
trait Product {
  type Kind: ProductKind
  type Shape: ProductShape
}

trait Sum {
  type Variants: Variants
  variant -> Variant
  Self.variants -> Self::Variants
}
```

- **SUM-SEALED.** `Product` and `Sum` are both compiler-derived sealed traits.
- **SUM-DISJOINT.** `Sum` holds for sum roots only. `Product` holds for product
  declarations and every exact variant. No type has both, and conformance doesn't
  flow between a variant and its root: `Option<Int>::Some |= Product` and
  `Option<Int> |= Sum`, but neither opposite pair.
- **SUM-ROOT-CLASS.** `S |= Sum` holds exactly when the direct superclass of `S`'s
  class is `Enum`. Both facts come from one declaration, so they can't drift apart.
- **PRODUCT-STATIC.** `Product` gains no runtime members, so a variant's
  conformance costs nothing at runtime.

## `Enum`

```telos
native primitive class Enum is Data {
  /// This value's exact variant. Total.
  final const native variant -> Variant
  /// Declared variants, in declaration order (SUM-ORDER).
  final const native Self.variants -> Variants
}
```

- **ENUM-ENTRY.** These two members are `Enum`'s whole protocol, and they witness
  `Sum`'s requirements. `any Sum` stays ill-formed because `Sum` has an associated
  type, so `x: Enum` is the runtime type for "some sum value".
- **ENUM-RESERVED.** By FIN-NO-REDEFINE, a sum can't declare a variant component
  or member named `variant`, or a class-side member named `variants`. Products
  aren't affected.
- **VARIANT-NO-GEN.** The compiler generates no reflective method per sum or per
  variant. Natives read the variant table the VM already registers.

## `Variant`

```telos
/// One variant of one exact sum type. Interned (REFL-INTERNED).
intrinsic data Variant internal(
  owner: TypeDescriptor,
  selector: Selector,
)

impl Variant {
  /// Zero-based declaration position (VARIANT-INDEX).
  const native index -> Int
  /// Payload shape, specialized for `owner`.
  const native shape -> ProductShape

  /// Base name. Identifies a family and may repeat within a sum (SUM-FAMILY).
  const name -> Symbol { selector.baseName }
  /// The interned full selector symbol.
  const symbol -> Symbol { selector.symbol }
  const arity -> Int { selector.arity }
  const isNullary -> Bool { arity == 0 }
  const exactType -> TypeDescriptor { TypeDescriptor::Variant(owner, selector) }
  /// Display text, such as "Option::Some(_)".
  const qualifiedName -> String { … }
}
```

For `Shape::Rect(width: 2.0, height: 3.0)` in
`data Shape { Circle(radius: Float)  Rect(width: Float, height: Float) }`:

| Expression | Result |
|---|---|
| `x.variant.selector` | `#Rect(width, height)` |
| `x.variant.symbol` | the interned symbol of that selector |
| `x.variant.name` | `#Rect` |
| `x.variant.index` | `1` |
| `x.variant.owner` | `Shape` |
| `x.variant.arity` | `2` |
| `x.variant.qualifiedName` | `"Shape::Rect(width, height)"` |
| `Shape.variants` | both variants, in declaration order |

- **VARIANT-ID.** A `Variant`'s identity is `(owner, selector)`, matching
  `VariantId`. Selectors are unique within an owner, while base names are not.
  Every other member is derived from this pair.
- **VARIANT-INDEX.** `index` is the zero-based declaration position. It isn't a
  discriminant, an ABI value or a wire id. Reordering declarations changes it
  without changing identity, so persisted data stores the selector.
- **VARIANT-OWNER.** `x.variant.owner` is `x`'s exact root, so
  `Some(1).variant != Some("a").variant`. `S.variants` uses the receiver's type
  arguments. On an unapplied `Option`, `owner` is the generic form, with
  `Parameter` descriptors.
- **SUM-COHERENT.** At runtime, `S.variants` equals `<S as Sum>::Variants`,
  `v.shape` equals the `Product::Shape` of `v.exactType`, and
  `S.variants[x.variant.index] == x.variant`.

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
| Runtime payload access | Deferred: must honor REFL-VIEWER |

## Vocabulary

- **VARIANT-WORD.** The surface and specs say `variant`, never `case`. Declaration
  syntax doesn't change.

| Current | Proposed |
|---|---|
| `TypeDescriptor::Case(sum, name)` | `TypeDescriptor::Variant(sum, selector)` |
| exact-case type | exact variant type |
| case-only behavior | variant-only behavior |
| case behavior class | variant class |
| closed-case contract | closed-variant contract |

Rust internals such as `ExactCase`, `AdtCaseObject`, `CaseDiscriminant` and
`AlgebraicCasePayloadKind` follow in a separate mechanical commit.

## Proposed amendments if adopted

- **`reified-types.md`.** `Case(_ sum, _ name: Symbol)` becomes
  `Variant(_ sum: TypeDescriptor, _ selector: Selector)`, since a base name can't
  distinguish `Rect(_)` from `Rect(_, _)`.
- **`selectors.md`.** `Selector` gains `const symbol -> Symbol` and
  `const baseName -> Symbol`.
- **`surfaces.md`.** The `exact case D::Case` row becomes `exact variant D::V`.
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
- **`Product` on opaque data.** Every product `data` derives `Product`, so
  `<Rational as Product>::Shape` may expose what a private constructor hides.
  Limiting the evidence to the constructor's access domain needs a coherence check.
