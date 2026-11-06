# Core traits

Status: ratified within the future proposal on 2026-11-06. Builds on
[class-tower.md](class-tower.md),
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md) and
[core-errors.md](core-errors.md). Proposes replacing rules in
`docs/specs/iterator.md`, `docs/specs/numeric-capabilities.md` and the
"no `Hashable` or `Comparable`" rules in `docs/specs/collection-families.md` if
adopted by those specifications' owners.

Operators in Telos are ordinary sends, so a type can define `+` without any
trait.

- **CORE-BOUND-ONLY.** A core trait is a bound for generic code plus a statement
  of laws. It is never the mechanism that defines an operator or adds a dispatch
  path (P1). Laws are documented obligations, not compiler proofs.

## Naming

- **NAME-NO-ABLE.** No trait, type or alias uses a capability suffix (`-able`,
  `-ible`).
- **NAME-CAPABILITY.** A capability is named by its verb or a standard short
  noun: `Hash`, `Add`, `Iterate`.
- **NAME-NO-INTO.** A name states the capability, not a conversion the user never
  performs. `Iterate` replaces both `Iterable` and the `IntoIterator` form.
- **NAME-NO-LAW-CLAIM.** A trait doesn't claim laws its instances break, so it is
  `Num`, not `Ring`.

| Current | Proposed |
|---|---|
| `Addable`, `Subtractable`, `Multipliable`, `Negatable` | `Add`, `Sub`, `Mul`, `Neg` |
| `IntegerPower` | `Pow` |
| `Iterable`, `Iterator` | `Iterate`, `Iter` |
| `IterableSupport` | `IterSupport`, until default methods can name `Self::Item` in a local |
| `RealEmbeddable`, `BasisRealizable<B>` | `EmbedReal`, `RealizeBasis<B>` |
| `-Iterator` types | `-Iter`: `MappedIter`, `FilterIter`, `FilterMapIter`, `FlatMapIter`, `FlattenIter`, `ChainIter`, `SkipIter`, `SkipWhileIter`, `TakeIter`, `TakeWhileIter`, `MapWhileIter`, `InspectIter`, `IndexedIter`, `ListIter`, `SetIter`, `MapIter`, `MapKeysIter`, `MapValuesIter`, `MapEntriesIter`, `TupleIter`, `BytesIter`, `RangeIter` |
| `StrictZipIterator` | `ZipIter`, since strict zip is the only zip |

`MappedIter` and `MapIter` are distinct on purpose: the first is the adapter, the
second is `Map`'s iterator. `Hashable`, `Comparable`, `Cloneable` and `Printable`
appear only in canonical spec prose and leave with this rename.

## Equality and hashing

```telos
/// `==` is an equivalence relation on Self: reflexive, symmetric and transitive.
trait Eq {
  ==(_ other: Any) -> Bool
}

/// Stable while the value is stored. Equivalent keys hash equally.
trait Hash {
  hash -> Int
}
```

- **EQ-LAW.** `Eq` adds a law, not a route: `Any#==` already answers every value.
  So Telos has no `PartialEq`. A witness takes `Any`, as DSP-OVERRIDE-VARIANCE
  requires of any override of `Any#==`.
- **HASH-AGREE.** `a ≈ b` implies `a.hash == b.hash`. `≈` is `==`, except for numbers,
  where it is the SameValueZero key relation of `docs/specs/numeric-types.md:53`.
- **HASH-NO-EQ-SUPER.** `Hash` has no `Eq` supertrait, which is what lets `Float`
  be `Hash` without being `Eq`.
- **HASH-NO-MUTABLE.** Mutable collections keep structural `==` and never conform to
  `Hash`. `List<T> |= Eq` holds when `T |= Eq`.
- **HASH-NOT-UNIVERSAL.** `hash` is not on `Any`. A send of `hash` to a type that
  doesn't conform is a compile error, or `MessageNotUnderstood` under `Dynamic`.
- **HASH-KERNEL.** `Number`, `String`, `Symbol`, `Bool` and `Nil` keep native `hash`
  and conform explicitly.
- **HASH-DATA.** `Data` holds an internal structural native. Derived `Hash` exposes
  it as `hash` only where the conformance holds (SURF-CONDITIONAL), so
  `Pair<Int, List<Int>>` has no `hash` member.
- **HASH-OBJECT.** `Object` declares `identityHash`. A class with identity `==` exposes
  it as `hash` through DERIVE-IDENTITY. A class that overrides `==` writes its own
  witness or doesn't conform.
- **HASH-NO-BLANKET.** No blanket conformance exists on `Value`, `Data` or `Object`.
  - On `Value` or `Data`: `Pair<Int, Int>` and `Pair<Int, List<Int>>` share one class,
    but only the first has a stable hash that agrees with `==`.
  - On `Object`: it would make `List |= Hash`, and no negative impl can remove that. It
    would also assert a law `List` doesn't keep (TOWER-LAWS).

  Conformance is decided at compile time per applied type, never per runtime value.
- **HASH-OVERRIDE-PAIR.** A subclass of a `Hash` type that overrides `==` must also
  override `hash`, or it is a compile error. `Map<A, V>` can hold a subclass instance, so
  the subclass inherits the law. The compiler can't prove the new hash correct, only that
  the author addressed it.

```telos
class Account { … }                             // identity ==: derives Eq and Hash

class Tag {                                     // overrides ==: no derivation
  ==(_ other: Any) -> Bool { … }
}

impl Hash for Tag {
  hash -> Int = self.name.hash
}
```

## Ordering

```telos
/// Selector `compare(_)`, operator `<=>`. May answer `Unordered`.
trait PartialOrd {
  compare(_ other: Self) -> Ordering
  <(_ other: Self) -> Bool = (self <=> other) === Ordering::Less
  <=(_ other: Self) -> Bool {
    let order = self <=> other
    order === Ordering::Less or order === Ordering::Equal
  }
  >(_ other: Self) -> Bool = (self <=> other) === Ordering::Greater
  >=(_ other: Self) -> Bool {
    let order = self <=> other
    order === Ordering::Greater or order === Ordering::Equal
  }
}

/// A total order consistent with `==`.
trait Ord |= PartialOrd + Eq {
  min(_ other: Self) -> Self
  max(_ other: Self) -> Self
  clamp(_ low: Self, _ high: Self) -> Self
}
```

- **ORD-NOT-UNIVERSAL.** `<`, `<=`, `>` and `>=` are not on `Any`. On `Any` they would
  type-check for every value and fail at runtime, `Number#<(_ other: Number)` would
  break DSP-OVERRIDE-VARIANCE, and `Responds<#<(_)>` would be vacuous.
- **ORD-TOTAL-LAW.** `compare` on `Self` never answers `Unordered` for an `Ord` type.
  This is a law and not a narrowed result type: `Int` has one `compare(_ other: Number)`,
  which can receive NaN. An ordered algorithm raises when an `Ord` type answers
  `Unordered`.
- **ORD-COMPARE-DIRECT.** The checker's direct selector for `<=>` is `compare(_)`,
  matching the compiler.

| Type | `Eq` | `Hash` | `PartialOrd` | `Ord` |
|---|---|---|---|---|
| `Int` | yes | yes | yes | yes |
| `Float` | no | yes | yes | no; `totalCompare` is its explicit total order |
| `Rational`, `Duration`, `Timestamp`, `Instant`, `UtcOffset`, `Date`, `Time`, `DateTime`, `StringIndex` | explicit | explicit | explicit | explicit |
| `String`, `Symbol`, `Bool`, `Nil` | yes | yes | where `compare` is declared | where `compare` is declared |
| `data` | derived | derived | explicit | explicit |
| Mutable collections | when elements are `Eq` | never | no | no |
| `class` with identity `==` | derived | derived | explicit | explicit |
| `class` overriding `==` | explicit | explicit | explicit | explicit |

## Operators

```telos
trait Add { +(_ other: Self) -> Self }
trait Sub { -(_ other: Self) -> Self }
trait Mul { *(_ other: Self) -> Self }
trait Div { /(_ other: Self) -> Self }
trait FloorDiv { ~/(_ other: Self) -> Self }
trait Mod { %(_ other: Self) -> Self }
trait Pow { **(_ exponent: Int) -> Self }
trait Neg { - -> Self }

trait BitAnd { &(_ other: Self) -> Self }
trait BitOr { |(_ other: Self) -> Self }
trait BitXor { ^(_ other: Self) -> Self }
trait BitNot { ~ -> Self }
trait Shl { <<(_ shift: Int) -> Self }
trait Shr { >>(_ shift: Int) -> Self }

/// Available operations only. No ring or field laws are claimed.
trait Num |= Add + Sub + Mul + Neg + Zero + One {}
trait Frac |= Num + Div {}
```

| Trait | Conforms | Excluded because |
|---|---|---|
| `Add`, `Sub`, `Mul` | `Int`, `Float`, `Rational`, and `Complex<T>`, `Quaternion<T>` by their component capabilities | |
| `Neg` | `Int`, `Float`, `Rational` | |
| `Div` | `Float`, `Rational`, `Complex<T>` by its component capabilities | `Int / Int` is `Float` |
| `FloorDiv` | `Int` | `Float ~/ Float` is `Int` |
| `Mod` | `Int`, `Float` | |
| `Pow` | `Rational` | `Int ** negative` is `Float` |
| Bit traits | `Int` | |

- **OP-CLOSED.** Core operator traits are closed over `Self`. There is no `Add<R>`
  with an `Output`: it needs `T |= Add<T, Output = T>` in ordinary generic code, and
  one selector has one signature, so one class can't vary `Output` by `R`.
- **OP-MIXED-CONCRETE.** Mixed-type operators such as `Timestamp + Duration` are
  ordinary sends and need no trait.
- **OP-MIXED-GENERIC.** Mixed-type generic code uses the surface layer, not a parallel
  trait family:

  ```telos
  scale<S>(_ k: S) -> Vector<ResultOf<T, #*(_)>>
    where T |= Accepts<#*(_), ()>, Pack<S> <: ArgsOf<T, #*(_)>
  ```

  Erased generic routes name `G` instead: `Accepts<#*(_), (S)>`.
- **OP-FLOOR-LAW.** For `Int`, `(a ~/ b) * b + a % b == a`. `Mod` is named for floor
  remainder, Haskell's `mod`, not Rust's truncating `Rem`.
- `and`, `or` and `not` have no traits. `S >> #sel` is typed on `Meta<C>` and doesn't
  involve `Shr`.

## Numeric routes and generic witnesses

`Number#+(_ other: Number) -> Self` promises `Int` for `1 + 2.5`. Generic routes state
each result without type functions:

```telos
native primitive class Number is Value {
  const native primitive +<erased R>(_ other: R) -> Number where R <: Number
}

native primitive class Int is Number {
  // Int + Int is Int; Int + Float is Float; Int + Number is Number.
  const native primitive +<erased R>(_ other: R) -> R where R <: Number
}

native primitive class Float is Number {
  const native primitive +<erased R>(_ other: R) -> Float where R <: Number
}

impl Add for Int {}     // witness at R = Int
impl Add for Float {}   // witness at R = Float
```

`-` and `*` take the same shape. `/` stays `(Number) -> Float` and `~/` becomes
`(Number) -> Int`. On `Int`, `**` returns `Number`.

- **WIT-INSTANCE.** An `impl` witness `∀G. A -> R` satisfies a monomorphic requirement
  `A' -> R'` when one `G` makes `A' <: A[G]` and `R[G] <: R'`. `G` comes from
  first-order matching, so the result is deterministic. Subclass overrides still need
  equal generic arity.
- **WIT-ERASED.** The witness's type parameters must be marked `erased`: no frame
  observes them. A send through `T |= Add` has an empty `G` at its site and dispatches
  by selector, so a reified frame would have no descriptors, and supplying them from
  conformance evidence would add a dispatch path (P1). In this version `erased` is legal
  only on `native` methods in `universe`.
- **WIT-SURFACE.** Row subtyping uses the same rule, so `Int |= Add` and `Int`'s surface
  agree: an erased generic route is a subtype of a monomorphic route that WIT-INSTANCE
  accepts.
- **WIT-ERASED-NO-SITE.** Erased routes record no `G` in the send-site constant. Inline
  caches and primitive paths don't change.
- **FAM-ERASED-INSTANTIATE.** A reference such as `&Int#+(_)` takes `G` from its expected
  type: `xs.reduce(using: &Int#+(_))` has expected type `(Int, Int) -> Int`. With no
  expected type it is a compile error.

## Reflected operators

Reflected selectors such as `+(from:)` are separate selectors, so override variance
doesn't relate them to `+(_)`. Without these rules, a proven `a + b` at `T |= Add` could
run a subclass's `+(from:)` and return any type.

- **OP-TRAIT-DIRECT.** Operator traits constrain only the direct route. There are no
  reflected traits.
- **OP-REFLECTED-SUB.** If `B <: A` and `B` declares a reflected operator accepting `A`,
  its result is a subtype of the result of `A`'s direct route. This is checked at `B`'s
  declaration and covers the reflected-first path, which needs a strict subclass.
- **OP-REFLECTED-CHECKED.** A reflected candidate reached through a decline is a dynamic
  route, and its result is checked against the site's `R` (DSP-RESULT-EXPECTS).
- **OP-PROBE-ENTRY.** In a bilateral probe frame, an argument that fails the entry check
  declines instead of raising. A monomorphic `+(_ other: Rational)` then takes part in
  bilateral dispatch with no `unsupported()` call.
- **OP-STATIC-BOUND.** Static target selection treats a bare type-parameter operand as
  its bound. `1 + custom`, where `custom` defines `+(from:)` and isn't a `Number`, refutes
  the direct route and selects the reflected one.

## Iteration

```telos
/// One stateful, single-pass traversal. After `None`, `next` stays `None`.
trait Iter {
  type Item
  next -> Option<Self::Item>
  // map, filter, take, skip, zip and the other adapters are provided here.
}

/// A value that can produce a traversal. Unless it is itself an `Iter`, each read
/// of `iter` starts an independent traversal.
trait Iterate where Self::Cursor |= Iter, <Self::Cursor as Iter>::Item == Self::Item {
  type Item
  type Cursor
  iter -> Self::Cursor
  // each, fold, find, any, all and the other consumers are provided here.
}

impl<I> Iterate for I where I |= Iter {
  type Item = <I as Iter>::Item
  type Cursor = I
  iter -> I = self
}

trait Collect {
  type Item
  Self.collect<I>(_ source: I) -> Self where I |= Iterate<Item = Self::Item>
}

impl<T> Collect for List<T> { type Item = T }
impl<T> Collect for Set<T> where T |= Hash { type Item = T }
impl<K, V> Collect for Map<K, V> where K |= Hash { type Item = (key: K, value: V) }
```

- **ITER-SELECTOR.** `iter` replaces the getter `iterator`. `for` sends `iter` once and
  then `next`. The semantics in `docs/specs/iterator.md` otherwise stand, including
  `next` as a getter. Static structural `for` is unaffected.
- **ITER-BLANKET.** The blanket impl is the only source of `iter` on an `Iter`. The
  `iterator` default on the trait and the copies on each adapter go away.
- **ITER-CURSOR-TYPE.** "Cursor" as an associated type names the traversal `iter`
  produces. There is still no public position protocol separate from the traversal.
- **ITER-TYPED-CONSUMERS.** Consumers return no `Dynamic` collection:

  ```telos
  // On Iterate:
  collect<C>() -> C where C |= Collect<Item = Self::Item>
  toSet -> Set<Self::Item> where Self::Item |= Hash
  toMap<K, V>() -> Result<Map<K, V>, CollectionConflict>
    where Self::Item == (key: K, value: V), K |= Hash
  group<K>(by key: (Self::Item) -> K) -> Map<K, List<Self::Item>> where K |= Hash
  partition(where predicate: (Self::Item) -> Bool) -> (List<Self::Item>, List<Self::Item>)
  ```

- **ITER-CONTAINS-UNBOUNDED.** `contains` stays unbounded, because every value has `==`
  and `[1.0].contains(1.0)` must work.
- **SEQ-RESERVED.** `Seq` is reserved for ordered positional access
  (`Seq |= Iterate + Size + Index<Int>`). It is the candidate for probe 10's
  `PositionalPack<T>` surface, once probe 10 settles lanes.

## Keyed collections

```telos
native class Map<K, V> is Collection where K |= Hash { … }
native class Set<T> is Collection where T |= Hash { … }
```

- **KEY-HASH.** `Map`, `Set`, `Bag`, `MutableBag`, `OrderedSet` and `IndexedDict` require
  their key or member type to conform to `Hash`. `Bijection<K, V>` requires it of both.
  `RangeMap` is order-keyed and is not covered.
- **KEY-NO-DYNAMIC.** `Dynamic` doesn't discharge the bound
  (`docs/specs/generic-constraints.md:336`), so `Map<Dynamic, V>` is a compile error.
- **KEY-PROPAGATES.** A wrapper restates the bound. There are no implied bounds.
- **ANY-HASH.** `any Hash` is the explicit type for heterogeneous keys. It meets the
  criterion at `errors.md:16`.
  - **ANY-HASH-SELF.** `any Hash |= Hash`.
  - **ANY-KEY-RELATION.** Numeric keys held as `any Hash` keep SameValueZero, so `1` and
    `1.0` are one key.
  - A `Dynamic` value enters through a visible check: `if d is any Hash { … }`.
- **GEN-INFER-ANY.** Under DSP-DYNAMIC-GENERIC-INFER, an unmatched parameter bounded by
  `T |= Tr`, with `Tr` dispatchable, takes `any Tr`.
- **KEY-ADMISSION-RETAINED.** The runtime key admission check stays until reflective
  construction of a keyed collection also checks the bound. Removing it is then a
  separate, benchmarked change.

## Derived conformance

These use the guarded rules of `docs/specs/objects/traits.md:821`, computed by the
compiler and never written by hand. The `data` rules apply to every `data`, including
recognized products (RECOG-DATA).

- **DERIVE-EQ.** `D |= Eq` when every component is `Eq` and `==` isn't overridden.
- **DERIVE-HASH.** `D |= Hash` when every component is `Hash` and neither `==` nor `hash`
  is overridden.
- **DERIVE-OVERRIDE-EXPLICIT.** A `data` that overrides `==` or `hash` states its own
  conformance: `impl Hash for Rational {}`.
- **DERIVE-IDENTITY.** A class derives `Eq` and `Hash` when its effective `==` is the root
  native and its class chain declares no `hash`. Identity is reflexive and stable even
  with mutable fields, so the laws hold, and `List` is excluded by its own `==`. Declared
  classes are closed, so this is decided at declaration.
- **DERIVE-NO-ORD.** Ordering is never derived, because field order shouldn't silently
  define an ordering.

`data Point(x: Float, y: Float)` is therefore `Hash` but not `Eq`. A component of type
`Any`, `Dynamic` or `any Error` blocks both, so such errors are not hash keys. A `data`
with an `Account` component derives both, since `Account` does.

## Supporting traits

```telos
trait Zero { Self.zero -> Self }
trait One { Self.one -> Self }
trait Bounded { Self.min -> Self; Self.max -> Self }
trait Step { succ -> Self; pred -> Self }
trait Default { Self.default -> Self }
trait Clone where Self <: Object { clone -> Self }
trait Size { size -> Int; isEmpty -> Bool = self.size == 0 }
trait Index<K> { type Output; [_ key: K] -> Self::Output }
trait IndexMut<K> |= Index<K> { [_ key: K] = (_ value: Self::Output) -> Unit }
```

`Semigroup`, `Monoid`, `Additive` and `Multiplicative` keep their names, since `Sum` and
`Product` are sealed reflection traits. `Step` stands in for Haskell's `Enum`, which the
class tower owns. `Size` avoids "measure", which the Measure package uses. `Clone` is
limited to `Object` by VALUE-NO-COPY.

## Not adopted

| Trait | Why |
|---|---|
| `PartialEq` | `Any#==` already fills the role. |
| `Add<R>`, `Output` | See OP-CLOSED. |
| `From<S>`, `Into<T>` | Every `From` application shares `Self.from(_)`, so Rust's many-impl pattern fails under one selector, one signature. Use labeled constructors such as `Self.from(int:)`. |
| `Show`, `Display` | `toString` is universal and carries no law (TOWER-LAWS). This waits for a formatting design around `TextWriter`. |
| `Call` | BW-028 owns the name. |
| `Enum`, `Product`, `Sum`, `Fold`, `Stream`, `Generator` | These names are taken. |

The dispatchability rule of `errors.md:16` already rejects `any Add` and `any Ord`
(`Self` in argument position) and `any Iter` (an associated type). Subclasses don't
inherit these conformances (`docs/specs/objects/traits.md:949`): `Shape#+ -> Shape` can't
witness `Add` for `Circle`.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| [class-tower.md](class-tower.md) | ORD-NOT-UNIVERSAL, HASH-NOT-UNIVERSAL, HASH-OBJECT and HASH-DATA change the surface split and `Data`. Closes "`Hash` on mutable collections". VALUE-WELL-FOUNDED sends `hash` to `Object` components. DATA-NO-CLASS allows DERIVE-IDENTITY. |
| [typed-dispatch.md](typed-dispatch.md) | WIT-INSTANCE, WIT-ERASED-NO-SITE and GEN-INFER-ANY. |
| [surfaces.md](surfaces.md) | WIT-SURFACE. |
| [families.md](families.md) | FAM-ERASED-INSTANTIATE. |
| [core-errors.md](core-errors.md) | The reflected-operator rules. |
| [errors.md](errors.md) | ERR-EXISTENTIAL-EQ no longer covers hashing. |
| [recognized-products.md](recognized-products.md) | `Iterable` becomes `Iterate`. |
| `docs/specs/iterator.md` | The new names, and `:487` rewords "no public cursor" per ITER-CURSOR-TYPE. |
| `docs/specs/numeric-capabilities.md` | The operator tables here would replace the current tables. |
| `docs/specs/collection-families.md:14`, `:309` | KEY-HASH would replace "no `Hashable` or `Comparable` requirement". |
| `docs/specs/numeric-types.md:53` | Unchanged. |

## Implementation

| Stage | Work |
|---|---|
| Before step 1 | Mechanical renames with no semantic change: `numbers/capabilities.telos`, `collections/iteration/.telos`, and the selector strings at `telos-core/src/compiler/lib/expr.rs:150`, `telos-semantic/src/checker/iteration.rs:254`, `telos-core/src/vm/dispatch.rs:231`, `telos-core/src/compiler/boundedness.rs:66` and `telos-core/src/artifact/validate.rs`. Regenerate `artifacts/universe.telosc`. |
| Step 2, class tower | Declare `Eq`, `Hash`, `PartialOrd` and `Ord`. Move the comparison operators off `Any`. Add `impl Ord` for each type in the table that declares `compare`. Decide `Substring#compare(_ other: Dynamic)`. |
| Step 6, surfaces | Derived conformance including DERIVE-IDENTITY, HASH-OVERRIDE-PAIR, KEY-HASH, `Collect`, typed consumers, WIT-SURFACE. Then HASH-NOT-UNIVERSAL, which must land with or after KEY-HASH, since collections rely on proven keys. |
| Step 7, typed dispatch | WIT-INSTANCE, `Number` routes, the OP rules, the fix to `binary_target_refutes` and `binary_target_may_accept` (`telos-semantic/src/checker/expression.rs:5989-6010`), `TryInvokeExact` entry checks (`telos-core/src/vm/dispatch.rs:2938`), ORD-COMPARE-DIRECT. |

Gate steps 2 and 7 on `scripts/bench.sh vm` and the Wren comparisons, because comparison
sends, operator dispatch and native return paths change.

**Package consumer.** `QuantityScalar` (`packages/measure/src/algebra/scalar.telos:5`)
reduces to `Frac + PartialOrd`. `ProductKind<Rhs>` and `QuotientKind<Rhs>` are type-level
kind traits and stay.

## To confirm

These motivating findings come from static reading. None has been run, and the rules above
stand either way. Each result only sets how urgent the matching fix is.

| Finding | Source |
|---|---|
| A reflected candidate can return the wrong type through a proven send. | `telos-core/src/vm/dispatch.rs:2924`, `typed-dispatch.md:198` |
| `1 + 2.5` is typed `Int`. No special case found in `expression.rs`; other checker files not ruled out. | `packages/universe/src/scalar/number.telos:11` |
| `a <=> b` is checked as `b.compare(a)`. | `telos-semantic/src/checker/expression.rs:5515`, `telos-core/src/compiler/lib/expr.rs:3221` |
| Which keyed classes actually hash their keys. Inferred from names and spec text, not native code. | `packages/universe/src/collections/` |
| Which VM bootstrap or native paths send `hash` to arbitrary values. | not read |
| Which `Collection` subclasses override `==`. One that doesn't derives identity `Eq` and `Hash` under DERIVE-IDENTITY. | `packages/universe/src/collections/` |

## Open

- **Inferred `Dynamic` keys.** The explicit footprint is 20 lines in 8 files. Keys
  inferred as `Dynamic` become compile errors and can only be counted once the bound
  lands and the corpus compiles.
- **Default methods naming `Self::Item`.** The limit noted at
  `collections/iteration/.telos:342` may keep `IterSupport` alive.
- **`Iterate<Item = …>` constraints.** A note from 2026-11-05 records associated-type
  equality failing on `chain` with concrete generic subjects. Recheck this before
  `Collect` depends on it.
- **`RangeMap` ordering bound.** `Ord`, or `PartialOrd` with a rejection path.
- **Key types** for `Map.from` (`collections/map.telos:120`) and `Module#metadata`
  (`reflection/module.telos:44`), to align with
  [reflection-metadata.md](reflection-metadata.md).
- **`Testable` rename.** Behind probe 06.
- **Erased source methods.** Extending `erased` beyond natives needs a checker proof that
  a body never depends on `G`.
- **Narrowing `Ord#compare`.** Possible if type functions over routes arrive.
- **Streaming `Hasher`.** Including any HashDoS hardening. `hash -> Int` stands until then.
- **`===`-keyed collection.** It would accept any value with no bound, since `===` is
  always stable. It can't replace `Map`, because `1` and `1.0` must stay one key under
  SameValueZero.
- **`Show`.** See Not adopted.

## Invariants

| ID | Statement |
|---|---|
| CORE-BOUND-ONLY | core traits are bounds plus laws, never a dispatch path |
| NAME-NO-ABLE | no capability suffixes in names |
| NAME-CAPABILITY | capabilities are named by verb or standard short noun |
| NAME-NO-INTO | names state the capability, not a conversion |
| NAME-NO-LAW-CLAIM | a trait claims no law its instances break |
| EQ-LAW | `Eq` adds a law to `Any#==`; there is no `PartialEq` |
| HASH-AGREE | equivalent keys hash equally, with SameValueZero for numbers |
| HASH-NO-EQ-SUPER | `Hash` has no `Eq` supertrait |
| HASH-NO-MUTABLE | mutable collections never conform to `Hash` |
| HASH-NOT-UNIVERSAL | `hash` is not on `Any` |
| HASH-KERNEL | kernel values keep native `hash` and conform explicitly |
| HASH-DATA | `data` exposes `hash` only where derived `Hash` holds |
| HASH-OBJECT | `identityHash` is on `Object`; a class exposes it as `hash` only through DERIVE-IDENTITY or its own witness |
| HASH-NO-BLANKET | no blanket `Hash` on `Value`, `Data` or `Object`; conformance is per applied type |
| HASH-OVERRIDE-PAIR | a subclass of a `Hash` type that overrides `==` must override `hash` |
| ORD-NOT-UNIVERSAL | comparison operators are not on `Any` |
| ORD-TOTAL-LAW | `Ord` excludes `Unordered` by law; ordered algorithms raise on a violation |
| ORD-COMPARE-DIRECT | the direct selector for `<=>` is `compare(_)` in checker and compiler |
| OP-CLOSED | core operator traits are closed over `Self` |
| OP-MIXED-CONCRETE | mixed-type operators need no trait |
| OP-MIXED-GENERIC | mixed-type generic code uses `Accepts` |
| OP-FLOOR-LAW | `Int` floor division and `%` agree |
| OP-TRAIT-DIRECT | operator traits constrain only the direct route |
| OP-REFLECTED-SUB | a subclass's reflected result is a subtype of the ancestor's direct result |
| OP-REFLECTED-CHECKED | a reflected candidate reached through a decline has its result checked |
| OP-PROBE-ENTRY | an entry-check failure in a probe frame declines |
| OP-STATIC-BOUND | static target selection treats a bare type-parameter operand as its bound |
| WIT-INSTANCE | a generic witness may satisfy a monomorphic requirement by one instantiation |
| WIT-ERASED | such a witness has `erased` parameters; native `universe` methods only in this version |
| WIT-SURFACE | row subtyping agrees with WIT-INSTANCE |
| WIT-ERASED-NO-SITE | erased routes record no `G` at the send site |
| FAM-ERASED-INSTANTIATE | references to erased routes take `G` from the expected type |
| ITER-SELECTOR | `iter` replaces `iterator` |
| ITER-BLANKET | the blanket impl is the only source of `iter` on an `Iter` |
| ITER-CURSOR-TYPE | `Cursor` names the traversal type, not a position protocol |
| ITER-TYPED-CONSUMERS | consumers return no `Dynamic` collection |
| ITER-CONTAINS-UNBOUNDED | `contains` needs no bound |
| SEQ-RESERVED | `Seq` is reserved for ordered positional access |
| KEY-HASH | keyed collections require `Hash` |
| KEY-NO-DYNAMIC | `Dynamic` doesn't discharge the key bound |
| KEY-PROPAGATES | wrappers restate the bound |
| ANY-HASH | `any Hash` is the explicit type for heterogeneous keys |
| ANY-HASH-SELF | `any Hash \|= Hash` |
| ANY-KEY-RELATION | `any Hash` numeric keys keep SameValueZero |
| GEN-INFER-ANY | an unmatched parameter with a dispatchable trait bound takes `any Tr` |
| KEY-ADMISSION-RETAINED | the runtime admission check stays until reflective construction checks the bound |
| DERIVE-EQ | `data` is `Eq` when its components are |
| DERIVE-HASH | `data` is `Hash` when its components are |
| DERIVE-OVERRIDE-EXPLICIT | overriding `==` or `hash` requires explicit conformance |
| DERIVE-IDENTITY | a class with root `==` and no declared `hash` derives `Eq` and `Hash` |
| DERIVE-NO-ORD | ordering is never derived |
