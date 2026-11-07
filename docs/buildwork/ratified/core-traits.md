# Core traits

Status: ratified within the future proposal on 2026-11-06, revised 2026-11-07. Builds on
[class-tower.md](class-tower.md),
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md) and
[core-errors.md](core-errors.md). Proposes replacing rules in
`docs/specs/iterator.md`, `docs/specs/numeric-capabilities.md`, the core-trait
rules in `docs/specs/objects/traits.md`, the closed-sum terminology in
`docs/specs/objects/enums.md`, and the "no `Hashable` or `Comparable`" rules in
`docs/specs/collection-families.md` if
adopted by those specifications' owners.

Operators in Telos are ordinary sends, so a type can define `+` without any
trait. `is` and `===` are the exceptions: they are compiler-owned and can't be
defined by a type (FIN-INTRINSIC, [final-members.md](final-members.md)).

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
| `Testable<B>`, `TypeTest<B>` | `TestOf<B>`, `Narrow<B>` ([type-forms.md](type-forms.md)) |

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
- **KEY-EQUIVALENCE / KEY-HASH-WITNESS.** Every `Hash` conformance carries canonical key-equivalence and key-hash evidence. The relation is total, reflexive, symmetric and transitive (KEY-EQUIVALENCE-LAW); equivalent keys have equal key hashes (KEY-HASH-AGREE / HASH-AGREE). Collections consume this witness rather than guessing from runtime categories. Key equivalence is distinct from public `==` and `===` (KEY-NO-EQ-CONFLATION).
- **KEY-NUMERIC-SVZ.** Numeric evidence implements SameValueZero across Int, Float and LargeInt: all NaNs form one key class, signed zeros form one class, and exactly equal integral representations form one class. Each class has one matching hash.
- **KEY-DATA-COMPOSES.** Derived Data key equivalence compares corresponding component witnesses recursively, with different exact data types or cases unequal; key hash combines their hashes. Ordinary structural `==` remains unchanged. Identity-derived keys use identity and identity hash.
- **KEY-CUSTOM-WITNESS.** The semantic `Hash` witness carries the paired operations. A user-defined `Hash` with lawful `Eq` may use its `Eq` as key equivalence. A user-defined `Hash` without `Eq` supplies a companion `KeyEq` conformance:

  ```telos
  trait KeyEq {
    keyEquivalent(_ other: Any) -> Bool
  }
  ```

  The compiler attaches that operation to the canonical `Hash` witness; `Hash` has no `KeyEq` supertrait. The implementation must return false for values outside its key domain, except for explicitly shared key domains whose participants agree symmetrically and transitively on comparison and hashing. A hash-only conformance without derived or explicit key evidence is rejected. As with `Eq`, the compiler checks the witness exists but does not claim to prove its laws.
- **HASH-NO-EQ-SUPER.** `Hash` has no `Eq` supertrait, which is what lets `Float`
  be `Hash` without being `Eq`.
- **HASH-NO-MUTABLE.** Mutable collections keep structural `==` and never conform to
  `Hash`. `List<T> |= Eq` holds when `T |= Eq`.
- **HASH-NOT-UNIVERSAL.** `hash` is not on `Any`. A send of `hash` to a type that
  doesn't conform is a compile error, or `MessageNotUnderstood` under `Dynamic`.
- **HASH-KERNEL.** `Number`, `String` and `Symbol` keep their kernel/native
  hashing rules and explicit conformance. `Bool`, as a `data` sum, receives
  `Eq`/`Hash` through ordinary derived-data rules; an optimized native hash may
  implement that derived behavior. The private Nil sentinel is not a language
  type and has no trait conformance.
- **HASH-DATA.** `Data` holds one shared internal native, `structuralHash`. A `data`
  declaration that is eligible for derived `Hash` gets a guarded `hash` entry and component-wise key-equivalence evidence; the entry targets `structuralHash`
  (COND-ENTRY, [route-sets.md](route-sets.md)), and the guard is the derivation's component
  conditions. No per-class code is generated. So `Pair<Int, List<Int>>` has no `hash` member,
  statically (SURF-CONDITIONAL) and at runtime (COND-DYNAMIC).
- **HASH-EXPLICIT-WITNESS.** `structuralHash` never witnesses an explicit impl.
  `impl Hash for Rational {}` compiles only if `Rational` declares `hash` itself. Otherwise a
  `data` that overrides only `==` would silently break HASH-AGREE.
- **HASH-OBJECT.** `Object` declares `identityHash`. A class with identity `==` exposes
  it as `hash` through DERIVE-IDENTITY. A class that overrides `==` writes its own
  witness or doesn't conform.
- **HASH-NO-BLANKET.** No blanket conformance exists on `Value`, `Data` or `Object`.
  - On `Value` or `Data`: `Pair<Int, Int>` and `Pair<Int, List<Int>>` share one class,
    but only the first has complete key-equivalence and hash evidence.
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

impl Eq + Hash for Tag {
  hash -> Int = self.name.hash
}
```

## Ordering

```telos
/// May answer `Unordered`.
trait PartialOrd {
  <=>(_ other: Self) -> Ordering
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
- **ORD-TOTAL-LAW.** `<=>` on `Self` never answers `Unordered` for an `Ord` type.
  This is a law and not a narrowed result type: `Int` has one `<=>(_ other: Number)`,
  which can receive NaN. An ordered algorithm raises when an `Ord` type answers
  `Unordered`.
- **ORD-SELECTOR.** `<=>` has one selector, `<=>(_)`, in the checker, compiler and VM. It
  is an ordinary, overridable, bilateral send. `compare(_)` has no alias and becomes an
  ordinary name, so `<=>` never consults it. `Float#totalCompare`, `TermOrder.compare` and
  `Goals.compare` are unrelated and stay.
- **ORD-REFLECTED-REVERSE.** The reflected candidate is also `<=>(_)`, with operands swapped
  and the result reversed. There is no `<=>(from:)`: reversal is well defined, and a second
  selector would require two methods per type. Override variance gives OP-REFLECTED-SUB for
  this operator.

| Type | `Eq` | `Hash` | `PartialOrd` | `Ord` |
|---|---|---|---|---|
| `Int` | yes | yes | yes | yes |
| `Float` | no | yes | yes | no; `totalCompare` is its explicit total order |
| `Rational`, `Duration`, `Timestamp`, `Instant`, `UtcOffset`, `Date`, `Time`, `DateTime`, `StringIndex` | explicit | explicit | explicit | explicit |
| `String`, `Symbol` | yes | yes | where `<=>` is declared | where `<=>` is declared |
| `Bool` | derived | derived | where `<=>` is declared | where `<=>` is declared |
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
  with an `Output`: it needs `T |= Add<T, Output = T>` in ordinary generic code. A class can still
  answer several operand types with a route set ([route-sets.md](route-sets.md)).
- **OP-MIXED-CONCRETE.** Mixed-type operators such as `Timestamp + Duration` are
  ordinary sends and need no trait.
- **OP-MIXED-GENERIC.** Mixed-type generic code uses the surface layer, not a parallel
  trait family:

  ```telos
  scale<S>(_ k: S) -> Vector<ResultFor<T, #*(_), (), Pack<S>>>
    where T |= Applies<#*(_), (), Pack<S>>
  ```

- **OP-FLOOR-LAW.** For `Int`, `(a ~/ b) * b + a % b == a`. `Mod` is named for floor
  remainder, Haskell's `mod`, not Rust's truncating `Rem`.
- `and`, `or` and `not` have no traits. `S >> #sel` is `Behavior#>>`
  ([families.md](families.md)) and doesn't involve `Shr`.

## Numeric routes

`Number#+(_ other: Number) -> Self` promises `Int` for `1 + 2.5`. Route sets state each
result ([route-sets.md](route-sets.md#number)):

```telos
native primitive class Number is Value {
  const native primitive +(_ other: Number) -> Number
}

native primitive class Int is Number {
  const native primitive +(_ other: Int) -> Int
  const native primitive +(_ other: Float) -> Float
  const native primitive +(_ other: Number) -> Number
}

native primitive class Float is Number {
  const native primitive +(_ other: Number) -> Float
}

impl Add for Int {}     // covered by the Int arm
impl Add for Float {}   // contravariance: Float <: Number
```

`-` and `*` take the same shape. `/` stays `(Number) -> Float` and `~/` becomes
`(Number) -> Int`. On `Int`, `**` returns `Number`.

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

`Map<Never, V>` may satisfy its `Hash` key bound through
NEVER-VACUOUS-TRAIT when the elaborated `Hash` contract is eligible. This is
compiler-derived evidence only; it does not give `Never` a runtime `hash`
member.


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
  - **ANY-KEY-RELATION / KEY-EXISTENTIAL.** `any Hash` retains a heterogeneous key witness capable of comparing exact values and hashing them. Numeric keys retain SameValueZero, so `1` and `1.0` are one key. Incompatible key domains compare unequal; cross-type numeric evidence agrees on the shared numeric key classes.
  - A `Dynamic` value enters through a visible check: `if d is any Hash { … }`.
- **GEN-INFER-ANY.** Under DSP-DYNAMIC-GENERIC-INFER, an unmatched parameter bounded by
  `T |= Tr`, with `Tr` dispatchable, takes `any Tr`.
- **KEY-ADMISSION-RETAINED.** The runtime key admission check stays until reflective
  construction of a keyed collection also checks the bound. Removing it is then a
  separate, benchmarked change.

## Derived conformance

The `data` rules below apply to products and sums alike, including nullary
variants such as `Bool::True` and `Bool::False`.

These use the guarded rules of `docs/specs/objects/traits.md:821`, computed by the
compiler and never written by hand. The `data` rules apply to every `data`, including
recognized products (RECOG-DATA).

- **DERIVE-EQ.** `D |= Eq` when every component is `Eq` and `==` isn't overridden.
- **DERIVE-HASH.** `D |= Hash` when every component provides a complete `Hash` key witness and neither `==` nor `hash` is overridden. Both key equivalence and hash compose recursively.
- **DERIVE-OVERRIDE-EXPLICIT.** A `data` that overrides `==` or `hash` states its own
  conformance: `impl Hash for Rational {}`.
- **DERIVE-IDENTITY.** A class derives `Eq` and `Hash` when its effective `==` is the root
  native and its class chain declares no `hash`. Identity is reflexive and stable even
  with mutable fields, so the laws hold, and `List` is excluded by its own `==`. Declared
  classes are closed, so this is decided at declaration.
- **DERIVE-NO-ORD.** Ordering is never derived, because field order shouldn't silently
  define an ordering.

### Recursive `data`

`docs/specs/generic-constraints.md:333` makes a cyclic rule application a non-proof. Applied
to derivation, that rejects `data Expr { Lit(Int), Add(Expr, Expr) }` and
`data Tree(children: List<Tree>)`, which are the ordinary cases. Derived `Eq` and `Hash` get an
exception, and nothing else does.

- **DERIVE-COINDUCTIVE.** While proving `D |= Eq` or `D |= Hash`, reaching the same
  `(subject, trait)` again counts as success when the cycle passes through a derived `data`
  step. Every other obligation must still hold, including explicit conditional impls such as
  `List<T> |= Eq where T |= Eq`. User-written guarded rules and every other trait stay
  inductive.
  - It is limited to `Eq` and `Hash` because they have no associated types and no members that
    return `Self`-dependent types, so a cycle can't fabricate type-level evidence.
- **DERIVE-SCC-ATOMIC.** Evidence for a strongly connected group of types publishes all at
  once or not at all, which is the "no partial evidence" rule applied to the group. A refutation
  made while an assumption was open is never memoized, so the answer doesn't depend on which
  member was asked first.
- **DERIVE-REGULAR.** If a cycle in the component graph grows its type arguments, nothing is
  derived. `data Nested<T>` containing `Nested<List<T>>` is the example. The author writes an
  explicit impl, and the diagnostic says so. Cycles that return to the same instantiation, or
  to a finite set of them, are regular.
- **EQ-CYCLE-DEPTH.** `Eq` laws apply only where `==` terminates. A mutable `List` can contain
  itself, so structural `==` on such a value raises `ResourceExhausted::Depth` when the descent
  passes the depth limit, instead of looping. `hash` has no such case: value edges are
  well-founded (VALUE-WELL-FOUNDED), mutable collections are never `Hash`, and identity-hashed
  objects don't descend.

| Type | `Eq` | `Hash` |
|---|---|---|
| `data Expr { Lit(Int), Add(Expr, Expr) }` | yes | yes |
| `data Tree(children: List<Tree>)` | yes | no; `List` is never `Hash` (HASH-NO-MUTABLE) |
| `data Nested<T> { Leaf(T), Wrap(Nested<List<T>>) }` | no; explicit impl | no; explicit impl |

`data Point(x: Float, y: Float)` is therefore `Hash` but not `Eq`. A component of type
`Any`, `Dynamic` or `any Error` blocks both, so such errors are not hash keys. A `data`
with an `Account` component derives both, since `Account` does.

`Zero` and `Default` are not vacuously satisfied by `Never`: their `Self.*`
requirements need class-side witnesses (NEVER-VACUOUS-TRAIT).

## Supporting traits

```telos
trait Zero { Self.zero -> Self }
trait One { Self.one -> Self }
trait Bounded { Self.min -> Self; Self.max -> Self }

/// A value domain with a discrete integer coordinate.
///
/// Valid ordinals form one contiguous interval of Int. Boundary operations are
/// total: they answer None instead of raising or wrapping.
trait Enum where Self <: Value {
  ordinal -> Int
  Self.fromOrdinal(_ ordinal: Int) -> Option<Self>
  successor -> Option<Self>
  predecessor -> Option<Self>
}

trait Default { Self.default -> Self }
trait Clone where Self <: Object { clone -> Self }
trait Size { size -> Int; isEmpty -> Bool = self.size == 0 }
trait Index<K> { type Output; [_ key: K] -> Self::Output }
trait IndexMut<K> |= Index<K> { [_ key: K] = (_ value: Self::Output) -> Unit }
```

`Semigroup`, `Monoid`, `Additive` and `Multiplicative` keep their names, since `Sum` and
`Product` are sealed reflection traits. `Enum` is the discrete-value capability; the sum
tower now uses `SumData`, so the Haskell-established name is available. `Size` avoids
"measure", which the Measure package uses. `Clone` is limited to `Object` by
VALUE-NO-COPY.

- **ENUM-VALUE.** `Enum` is an ordinary law-bearing capability on `Value`, not a
  structural-sum classifier. Non-sum values may conform, and sum roots do not conform
  merely because they are sums.
- **ENUM-ROUNDTRIP.** For `T |= Enum`, `T.fromOrdinal(x.ordinal)` is
  `Some(y)` with `y === x` for every `x: T`; conversely, if
  `T.fromOrdinal(i)` is `Some(x)`, then `x.ordinal == i`.
- **ENUM-CONTIGUOUS.** The valid ordinals of one `Enum` type form one contiguous
  interval of `Int`. An integer strictly between two valid ordinals is also valid.
- **ENUM-TOTAL.** `successor`, `predecessor` and `fromOrdinal` do not raise merely
  because an enumeration boundary is reached. `successor` and `predecessor` answer
  `None` at the corresponding edge.
- **ENUM-ADJACENT.** Where the adjacent ordinal is representable,
  `successor` / `predecessor` agree with `fromOrdinal(ordinal ± 1)`.
  The implementation may avoid forming an overflowing intermediate `Int`.
- **ENUM-ORTHOGONAL.** `Enum`, `Sum`, `Product`, `Ord` and `Bounded` are
  independent capabilities/classifications. `Sum` enumerates variants; `Enum`
  enumerates values. None is a supertrait consequence of another.
- **ENUM-ORD-AGREE.** When `T |= Enum + Ord`, the semantic order must agree with
  ordinal order: for `a, b: T`, `a.ordinal < b.ordinal` exactly when
  `(a <=> b) === Ordering::Less`.
- **ENUM-EXPLICIT-DERIVE.** Sum shape never implicitly derives `Enum`. A sum opts
  in by writing trailing `deriving Enum`.
- **ENUM-DERIVE-NULLARY.** The compiler accepts `deriving Enum` only when every
  declared variant is nullary. Payload-bearing sums must provide an ordinary explicit
  `Enum` implementation if they genuinely have a discrete value domain.
- **ENUM-DERIVE-APPLICABLE.** For an exact applied sum, the generated ordinal domain
  is the applicable variants in source order, densely numbered from zero. This keeps
  GADT applications contiguous while preserving `Variant.index` as distinct
  declaration metadata.
- **ENUM-DERIVE-AUTHORITY.** `deriving Enum` is an explicit behavioral export by the
  sum declaration. It may construct otherwise non-public nullary variant values through
  `fromOrdinal`, but it grants no reflective authority over those variants.

## Not adopted

| Trait | Why |
|---|---|
| `PartialEq` | `Any#==` already fills the role. |
| `Add<R>`, `Output` | See OP-CLOSED. |
| `Into<T>` | A `.into` send names no target (FROM-NO-INTO). `From<S>` is adopted, and used through `as` ([conversions.md](conversions.md)). |
| `Show`, `Display` | `toString` is universal and carries no law (TOWER-LAWS). This waits for a formatting design around `TextWriter`. |
| `Call` | BW-028 owns the name. |
| `Product`, `Sum`, `Fold`, `Stream`, `Generator` | These names are taken. |
| `Step` | Superseded by `Enum`, whose total boundary semantics are explicit. |

The dispatchability rule of `errors.md:16` already rejects `any Add` and `any Ord`
(`Self` in argument position) and `any Iter` (an associated type). Subclasses don't
inherit these conformances (`docs/specs/objects/traits.md:949`): `Shape#+ -> Shape` can't
witness `Add` for `Circle`.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| [class-tower.md](class-tower.md) | ORD-NOT-UNIVERSAL, HASH-NOT-UNIVERSAL, HASH-OBJECT and HASH-DATA change the surface split and `Data`. Closes "`Hash` on mutable collections". VALUE-WELL-FOUNDED sends `hash` to `Object` components. DATA-NO-CLASS allows DERIVE-IDENTITY. |
| [typed-dispatch.md](typed-dispatch.md) | GEN-INFER-ANY. |
| [core-errors.md](core-errors.md) | The reflected-operator rules. |
| [errors.md](errors.md) | ERR-EXISTENTIAL-EQ no longer covers hashing. |
| [recognized-products.md](recognized-products.md) | `Iterable` becomes `Iterate`. |
| `docs/specs/iterator.md` | The new names, and `:487` rewords "no public cursor" per ITER-CURSOR-TYPE. |
| `docs/specs/generic-constraints.md:333`, `:736` | Cyclic applications stay non-proofs, with one exception: DERIVE-COINDUCTIVE for derived `Eq` and `Hash`. |
| `docs/specs/numeric-capabilities.md` | The operator tables here would replace the current tables. |
| `docs/specs/objects/traits.md`, `docs/specs/objects/enums.md`, `docs/specs/source-declarations.md` | Adopt `Enum` as the ordinary discrete-value capability while keeping closed-sum `data` separate under `SumData`; add trailing `deriving Enum` for eligible nullary sums. |
| `docs/specs/collection-families.md:14`, `:309` | KEY-HASH would replace "no `Hashable` or `Comparable` requirement". |
| `docs/specs/numeric-types.md:53` | Unchanged. |
| `docs/specs/complex-numbers.md:16`, `docs/specs/telosdoc/semantic-links.md:287` | `compare` becomes `<=>` (ORD-SELECTOR). |

## Implementation

| Stage | Work |
|---|---|
| Before step 1 | Mechanical renames with no semantic change: `numbers/capabilities.telos`, `collections/iteration/.telos`, and the selector strings at `telos-core/src/compiler/lib/expr.rs:150`, `telos-semantic/src/checker/iteration.rs:254`, `telos-core/src/vm/dispatch.rs:231`, `telos-core/src/compiler/boundedness.rs:66` and `telos-core/src/artifact/validate.rs`. Regenerate `artifacts/universe.telosc`. |
| Step 2, class tower | Declare `Eq`, `Hash`, `PartialOrd`, `Ord` and `Enum`; withdraw the proposed `Step` trait. Move the comparison operators off `Any`. Add `impl Ord` for each type in the table that declares `<=>`. Decide `Substring#<=>(_ other: Dynamic)`. Apply ORD-SELECTOR: `telos-core/src/compiler/lib/expr.rs:3221`, `telos-semantic/src/checker/expression.rs:6049`, `telos-core/src/universe/primitives.rs:195`, `telos-core/src/primitive/number.rs:766`, `telos-semantic/src/const_native.rs:96`, the text at `telos-core/src/error.rs:286` and `telos-core/src/bytecode.rs:671`, about 18 `.telos` declarations and 91 `.compare(` lines outside `TermOrder` and `Goals` (a text count, not audited). A `<=>` miss on a type declaring `compare(_)` gets a "did you mean `<=>`" hint. |
| Step 6, surfaces | Derived conformance including DERIVE-IDENTITY, HASH-OVERRIDE-PAIR, KEY-HASH, `Collect`, typed consumers. Then HASH-NOT-UNIVERSAL, which must land with or after KEY-HASH, since collections rely on proven keys. |
| Step 7, typed dispatch | `Number` route sets ([route-sets.md](route-sets.md)), the OP rules, the fix to `binary_target_refutes` and `binary_target_may_accept` (`telos-semantic/src/checker/expression.rs:5989-6010`), `TryInvokeExact` entry checks (`telos-core/src/vm/dispatch.rs:2938`). |

Gate steps 2 and 7 on `scripts/bench.sh vm` and the Wren comparisons, because comparison
sends, operator dispatch and native return paths change. `x.compare(y)` is a single send,
while `x <=> y` runs the bilateral sequence, so rewritten internal calls may get slower.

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
| `a <=> b` is checked as `b.compare(a)` today: the checker looks up a direct `<=>(_)` and a reflected `compare(_)`, while the compiler uses `compare(_)` for both. ORD-SELECTOR removes the mismatch. | `telos-semantic/src/checker/expression.rs:5515`, `:6049`, `telos-core/src/compiler/lib/expr.rs:3221` |
| `a.<=>(b)` parses as an explicit send. The parser's member-name tables accept the token, but this wasn't confirmed after `.`. It decides whether a non-bilateral spelling exists. | `telos-ast/src/parser.rs:7718`, `:10164` |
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
- **Narrowing `Ord#<=>`.** Possible if type functions over routes arrive.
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
| HASH-AGREE | key-witness-equivalent keys hash equally |
| HASH-NO-EQ-SUPER | `Hash` has no `Eq` supertrait |
| HASH-NO-MUTABLE | mutable collections never conform to `Hash` |
| HASH-NOT-UNIVERSAL | `hash` is not on `Any` |
| HASH-KERNEL | Number/String/Symbol use kernel hashing; Bool follows derived-data Hash; the private Nil sentinel has no conformance |
| HASH-DATA | `data` has a guarded `hash` entry over one shared native, present only where derived `Hash` holds |
| HASH-EXPLICIT-WITNESS | `structuralHash` never witnesses an explicit `Hash` impl; the type must declare `hash` |
| HASH-OBJECT | `identityHash` is on `Object`; a class exposes it as `hash` only through DERIVE-IDENTITY or its own witness |
| HASH-NO-BLANKET | no blanket `Hash` on `Value`, `Data` or `Object`; conformance is per applied type |
| HASH-OVERRIDE-PAIR | a subclass of a `Hash` type that overrides `==` must override `hash` |
| ENUM-VALUE | `Enum` is a discrete-value capability on `Value`, independent of sum structure |
| ENUM-ROUNDTRIP | `ordinal` and `fromOrdinal` are mutual inverses on valid coordinates |
| ENUM-CONTIGUOUS | valid ordinals form one contiguous integer interval |
| ENUM-TOTAL | enumeration boundaries answer `None`; they do not raise or wrap |
| ENUM-ADJACENT | successor/predecessor agree with adjacent valid ordinals |
| ENUM-ORTHOGONAL | `Enum`, `Sum`, `Product`, `Ord` and `Bounded` imply none of each other |
| ENUM-ORD-AGREE | where both hold, `Enum` ordinal order agrees with `Ord` |
| ENUM-EXPLICIT-DERIVE | sum shape alone never derives `Enum`; the declaration writes `deriving Enum` |
| ENUM-DERIVE-NULLARY | derived `Enum` is accepted only when every declared variant is nullary |
| ENUM-DERIVE-APPLICABLE | exact applications densely enumerate applicable variants in source order |
| ENUM-DERIVE-AUTHORITY | `deriving Enum` exports value enumeration, not private variant metadata |
| ORD-NOT-UNIVERSAL | comparison operators are not on `Any` |
| ORD-TOTAL-LAW | `Ord` excludes `Unordered` by law; ordered algorithms raise on a violation |
| ORD-SELECTOR | `<=>` has the one overridable selector `<=>(_)`, with no `compare(_)` alias |
| ORD-REFLECTED-REVERSE | the reflected candidate is `<=>(_)` with swapped operands and a reversed result |
| OP-CLOSED | core operator traits are closed over `Self` |
| OP-MIXED-CONCRETE | mixed-type operators need no trait |
| OP-MIXED-GENERIC | mixed-type generic code uses `Applies` |
| OP-FLOOR-LAW | `Int` floor division and `%` agree |
| OP-TRAIT-DIRECT | operator traits constrain only the direct route |
| OP-REFLECTED-SUB | a subclass's reflected result is a subtype of the ancestor's direct result |
| OP-REFLECTED-CHECKED | a reflected candidate reached through a decline has its result checked |
| OP-PROBE-ENTRY | an entry-check failure in a probe frame declines |
| OP-STATIC-BOUND | static target selection treats a bare type-parameter operand as its bound |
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
| DERIVE-COINDUCTIVE | a derived `Eq` or `Hash` cycle through `data` is success; all other proofs stay inductive |
| DERIVE-SCC-ATOMIC | evidence for a cyclic group publishes whole, and assumption-dependent refutations are never memoized |
| DERIVE-REGULAR | a cycle that grows its type arguments derives nothing; an explicit impl is required |
| EQ-CYCLE-DEPTH | structural `==` on a self-containing value raises `ResourceExhausted::Depth` |
