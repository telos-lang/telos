# Structural reflection

Status: **authoritative for Telos NEXT**, accepted 2026-11-16; recognized-product/sum buildwork consolidated 2026-11-29.

Semantic ownership: the public Product/Sum structural reflection vocabulary in
`universe.reflect.structural` and the relationship of the recognized
`Tuple`, `Record`, and `Pack` families to that vocabulary.

Full structural subtype, row, literal, and pattern semantics remain owned by
their dedicated specifications until those domains are separately promoted.

## 1. Product capabilities

The public structural capabilities are:

```telos
trait Product {
  type Kind: ProductKind
  type Shape: ProductShape
}

trait OrderedProduct {
  type OrderedShape: OrderedShape
  type Entries: CompletePack<Type>
  type PositionalEntries: PositionalPack<Type>
  type LabeledEntries: LabeledPack<Type>
}

trait UnorderedProduct {
  type UnorderedShape: UnorderedShape
}
```

These traits describe semantic structure. `OrderedProduct` and
`UnorderedProduct` are not required to inherit from `Product`; a compiler may
derive the relevant capabilities independently from canonical declaration
shape.

## 2. Product descriptors

`ProductKind` distinguishes `Ordered` and `Unordered`.
`ProductShape` carries the corresponding `OrderedShape` or
`UnorderedShape`.

Ordered shapes use independent positional and labeled tails:

```telos
intrinsic data OrderedTail<Rest> {
  Closed
  Typed(_ valueType: Type)
  Unconstrained
  Captured(_ rest: Rest)
}
```

Unordered shapes use:

```telos
intrinsic data Presence { Required Optional }

intrinsic data UnorderedTail {
  Closed
  Typed(_ keyType: Type, _ valueType: Type)
  Unconstrained(_ keyType: Type)
  Captured(_ rest: UnorderedShape)
}
```

`FieldLookup` distinguishes required, optional, absent and unknown lookup
results. `UnorderedShape.View` is a one-step structural decomposition, not a
requirement to allocate a recursive list of descriptors.

## 3. Sum capability

The current Sum reflection capability is:

```telos
trait Sum {
  type Variants: Variants
}

intrinsic data Variant(
  _ name: Symbol,
  _ shape: ProductShape,
)

type Variants = PositionalPack<Variant>
type VariantNames = PositionalPack<Symbol>
```

A Variant describes the immediate product payload shape of one algebraic
alternative. Reflection of a recursive payload records the recursive Type; it
does not recursively expand the entire declaration graph.

Variant order is declaration order. Repeated variant names are not collapsed by
reflection merely because their symbols are equal.

## 4. Recognized structural families

The primordial structural families are source declarations:

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
intrinsic data Pack<***Es>(***Es)
```

They are nominal owners recognized by the compiler. Recognition gives them
special structural syntax/typing privileges; it does not make them anonymous
or erase their declaration identity.

Equivalent reflected shapes do not make `Tuple`, `Record`, `Pack`, or a
user-declared product nominally identical.

Recognition is by canonical owner identity, never by declaration name or shape imitation. A user declaration named `Tuple`, `Record`, or `Pack` receives no recognized structural privilege.

`Unit` is the nullary Tuple specialization. `Pack()` and an empty Record remain distinct values/types despite also being empty products.

Recognized-owner privileges concern syntax/type formation/structural relations; they do not weaken ordinary `Data` value laws or reflection authority.

## 5. Pack

Pack has independent positional and labeled lanes. `PositionalPack<T>`,
`LabeledPack<T>`, and `CompletePack<T>` are ordinary Pack specializations.

The runtime Pack view operations are one-step views and may share backing
storage. Structural semantics do not require recursive cons allocation.

## 6. Tuple

Tuple is ordered. Positional entries precede labeled entries, and labeled entry
order is significant to the Tuple value.

The current Tuple API also contains historical `TypePack`,
`LabeledTypePack`, and `CompleteTypePack` projection names. They are
compatibility surface; the canonical cross-domain reflection vocabulary uses
the Pack-based types from `universe.reflect.structural`.

## 7. Record

Record is an unordered structural type family keyed by `FieldKey`:

```telos
type FieldKey = Symbol | String | Int | Bool
```

The runtime Record value API preserves insertion order for enumeration
(`labelAt`, `keyAt`). That observable iteration order is distinct from the
semantic identity of an `UnorderedShape`, which is a field-keyed structure.

Consequently reflection must not infer that an unordered product has become an
ordered product merely because its runtime value API can enumerate fields in a
stable order.

## 8. Reflection authority

Classification and observation are distinct. Knowing that a type participates
in Product/Sum reflection does not by itself authorize exposure of otherwise
private structural metadata.

Viewer-sensitive runtime type reflection is governed by
[Runtime typing reflection](../reflection/runtime-typing.md) and [Reflection authority](../reflection/authority.md). Cached structural
metadata is never authority.

## 9. Normative invariants

| ID | Rule |
|---|---|
| STRUCT-PRODUCT-SHAPE | Product reflection uses ProductKind/ProductShape |
| STRUCT-INDEPENDENT-CAPABILITIES | Product, OrderedProduct and UnorderedProduct need not form an inheritance chain |
| STRUCT-SUM-VARIANTS | Sum reflection exposes a declaration-ordered Pack of Variant descriptors |
| STRUCT-VARIANT-IMMEDIATE | Variant shape describes immediate payload structure only |
| STRUCT-RECOGNIZED-NOMINAL | Tuple, Record and Pack remain distinct nominal owners |
| STRUCT-PACK-LANES | Pack keeps positional and labeled lanes distinct |
| STRUCT-RECORD-ENUM-ORDER | runtime Record enumeration order does not redefine unordered structural identity |
| STRUCT-CACHE-NOT-AUTHORITY | reflected structural metadata cannot leak stronger viewer authority |
