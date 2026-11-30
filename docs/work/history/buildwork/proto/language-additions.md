# Language additions

Status: proposed 2026-11-05. Everything `packages/proto` needs from the language,
apart from the stub primitive in [kernel.md](kernel.md).

## Selector-keyed records

A selector record is an immutable record whose keys are exact selectors and whose
fields can have any type.

```telos
let table = {
  #area: 1.0,
  #render(_, debug): |doc: Document, debug flag: Bool| { … },
}
// type: { #area: Float, #render(_, debug): (Document, debug: Bool) -> Image }
```

```telos
intrinsic data Kind {
  …
  /// Selector-keyed rows whose fields can have any type.
  SelectorRecord(_ field: Type)
}
```

- **SREC-KIND.** `SelectorRecord` is its own kind (`DOM-NO-SUBKIND`). It uses the
  shared row implementation (`RowData<Selector>`, SURF-KIND), so the record-row laws
  hold. It differs from `SelectorRow` in having no callable-entry law and no dispatch
  meaning: a selector record is data. It has no surface entries for its keys.
- **SREC-LITERAL-KEYS.** Literal keys are exact selector literals. Computed keys and
  patterns aren't allowed. A duplicate key is a compile error.
- **SREC-CLOSED.** Record types are closed by default. A value with a key outside a
  closed type isn't a subtype of it, so a misspelled key is a compile error.
- **SREC-SUB.** Subtyping follows records: same keys in a closed target, covariant per
  field, and optional fields of the target may be absent. Selector records are
  immutable, so covariance is sound.
- **SREC-EMPTY.** `{}` is a selector record only where the expected type is one.

Access, for the package's own use:

```telos
/// Compiler-derived for selector record types. No user conformances.
intrinsic trait SelectorRecordRow {
  intrinsic type Lookup<Sel: Selector>: Type
}

impl<R> R where R |= SelectorRecordRow {
  /// The field at a statically known key.
  const at<Sel: Selector>(_ key: Sel) -> R::Lookup<Sel>
  /// Keys in canonical selector order.
  const keys -> PositionalPack<Selector>
}
```

Reflection gains a descriptor case:

```telos
intrinsic data SelectorRecordFieldDescriptor(key: Selector, type: TypeDescriptor, presence: Presence)
intrinsic data SelectorRecordRowDescriptor(fields: PositionalPack<SelectorRecordFieldDescriptor>)

intrinsic data TypeDescriptor {
  …
  SelectorRecord(_ row: SelectorRecordRowDescriptor)
}
```

## Expected type from a bound

Closures in a section have no annotations, so their types must come from context.

```telos
methods<B>(_ bodies: B) -> … where B <: S::Surface::Bodies<S>::AllOptional
```

- **SREC-BOUND-EXPECTED.** For a parameter of type `B`, where `B` is a type parameter
  with a bound `B <: E`, the argument is checked with `E` as its expected type. `B` is
  then inferred as the type synthesized for the argument: the fields present, with the
  types their expressions have after that check.
- A closure field takes parameter types from its expected field type. An explicit
  annotation stays legal when the annotated closure is a subtype of the expected type:

  ```telos
  .methods({ #area: |me: protocol { radius -> Float }| 3.14159 * me.radius * me.radius })
  ```

  That narrower annotation doesn't reduce the requirement. It stays `S`.

This rule is the design's largest risk (probe P1 in [verification.md](verification.md)).

## Row operators

These extend the intrinsic `Protocol` trait of [surfaces.md](../ratified/surfaces.md).

```telos
intrinsic trait Protocol {
  …
  /// Union. Any shared key is a static error, whatever the routes (ROW-ADD).
  intrinsic type Add<Other>: Type where Other |= Protocol
  /// Union where Other wins, restricted by ROW-REFINE.
  intrinsic type Refine<Other>: Type where Other |= Protocol
  /// Entries whose selectors are keys of selector record B. An absent key is a static error.
  intrinsic type PickKeys<B>: Type
  /// PickKeys, plus the setter entry of each key (ROW-PICK-SLOTS).
  intrinsic type PickSlots<B>: Type
  /// Selector record types derived from this row (see "Row maps").
  intrinsic type Bodies<S>: Type
  intrinsic type Overrides<S>: Type
  intrinsic type Inits: Type
  intrinsic type VarInits: Type
}

/// Compiler-derived: every key of this row is in P, and Refine<P, Self> is well formed.
intrinsic trait FitsIn<P> {}
```

Aliases, following the existing library:

```telos
type Add<A, B>    = A::Surface::Add<B::Surface>
type Refine<A, B> = A::Surface::Refine<B::Surface>
```

- **ROW-ADD.** `Add<A, B>` is a static error if `A` and `B` share a selector, even at
  equal routes. `Merge` can't serve here: it accepts equal routes, and every section
  takes its routes from the same `S`, so it would accept a duplicate key.
- **ROW-REFINE.** `Refine<P, Own>` has `Own`'s entries and every entry of `P` whose
  selector isn't in `Own`. For each selector `k` in both, all of these must hold, or
  it's a static error:
  1. `k` isn't final in `P`.
  2. `Own`'s route for `k` is a subtype of `P`'s route (SURF-ROUTE-VARIANCE).
  3. If `k` is a getter and `P` has its setter, or `k` is a setter and `P` has its
     getter, the two routes for `k` are equal (DSP-MUTABLE-INVARIANT).

  So `Refine<P, Own> <: P` always holds. Rule 3 reads rows alone and needs no slot
  flag. It's conservative: it also rejects a computed getter narrowing a getter whose
  setter is an ordinary method.
- **ROW-PICK-SLOTS.** `PickSlots<B>` contains each key of `B` and its setter, which is
  the one setter selector for that getter's base. The setter is computed inside the
  operator, so `SetterOf` isn't a public type function.
- **ROW-SUBTYPE-TOTAL.** All these operators are decidable on ground rows. When a type
  parameter or open row variable leaves one undetermined, the term stays stuck until
  it's resolved (SURF-ASSUMED).

## Row maps

Each map takes a surface row to a closed selector record type.

| Map | Entry of the row | Field |
|---|---|---|
| `Bodies<S>` | `sel: (A…) -> R` | `sel: (S, A…) -> R` |
| `Overrides<S>` | `sel: (A…) -> R` | `sel: (S, (A…) -> R, A…) -> R` |
| `Inits` | getter `sel: () -> V` | `sel: () -> V` |
| `VarInits` | getter `sel: () -> V` whose setter has route `(V) -> Unit` | `sel: () -> V` |

```telos
// With S = protocol { render(_ doc: Document, debug: Bool) -> Image }
// Bodies<S> is { #render(_, debug): (S, Document, debug: Bool) -> Image }
// Overrides<S> is { #render(_, debug):
//   (S, (Document, debug: Bool) -> Image, Document, debug: Bool) -> Image }
```

- **ROW-MAP-SKIPS.** The maps omit generic, rest-capable, final and sacred entries.
  Closures still cannot implement generic route declarations or labeled/complete-rest route forms; fixed labeled Closure parameters are specified by [closure-labels.md](../../../../spec/lang/callables/closure-labels.md).
- **ROW-MAP-SLOT-ORDER.** The self and `next` parameters are positional and come first,
  so labeled slots keep their positions after them (SEL-SLOT-ORDER).

## Not needed

These `proto.md` additions drop out of v1:

| Addition | Why |
|---|---|
| `Entry<Sel, R>` | Rows come from `S`, through `PickKeys` and `PickSlots`. |
| `SetterOf<Sel>` | Internal to `PickSlots`. |
| `(***A) -> R` and `***A` binders in public signatures | Row maps derive field types. The kernel takes packs. |
| `Tr::Provided` | `with<Tr>` is deferred. |
| `Routed<D>` | `forwarding` is deferred. |
| Typed class synthesis | Stubs replace it. |

`SURF-SUB-MONOTONE` (probe `05`) wasn't read. Review it before treating it as
unnecessary, since `Refine` chains may need the same property.
