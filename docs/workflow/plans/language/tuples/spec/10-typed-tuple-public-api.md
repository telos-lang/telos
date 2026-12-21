# Typed Tuple public API

**Status:** Draft normative API proposal  
**Depends on:** `05-tuple-type-member-algebra.md`, `07-structural-labeled-access.md`
**Owns:** Final Universe Tuple API and temporary source convenience policy.

## Purpose

This document defines the target Universe-facing Tuple API after Pack retirement.

The API must expose the types developers actually work with. It must not use `Dynamic` where Tuple type information already provides a safe result type, and it must not expose private `rawX` operations solely to wrap them in public one-line forwarding members.

## Source declaration

The recognized Tuple declaration remains conceptually:

```telos
export intrinsic data Tuple<***Es>(***Es)
```

Its documentation should describe an immutable ordered structural product rather than a merely fixed-length positional collection.

Concrete values are finite and exact. Tuple types may contain open positional or labeled remainders.

## Intrinsic type members

The target type-level surface is:

```telos
impl<***Es> Tuple<***Es> {
  intrinsic type Positionals: Type
  intrinsic type Labeled: Type
  intrinsic type Element: Type
  intrinsic type At<I: Int>: Type
  intrinsic type Map<F: Type -> Type>: Type
}
```

The semantics are defined by `05-tuple-type-member-algebra.md`.

## Primitive public operations

The target source surface contains directly typed public operations conceptually equivalent to:

```telos
impl<***Es> Tuple<***Es> {
  native size -> Int
  native positionalSize -> Int
  native labeledSize -> Int

  native positionals -> Self::Positionals
  native labeled -> Self::Labeled
  native labelAt(_ index: Int) -> Symbol

  native at(_ index: Int) -> Option<Self::Element>
  native get(_ label: Symbol) -> Option<Self::Labeled::Element>

  native [_ index: Int] -> Self::Element
  native [_ label: Symbol] -> Self::Labeled::Element
  native [_ range: Range] -> (*: Self::Positionals::Element, **: Self::Labeled::Element)
}
```

The exact syntax may need to use the existing owner-qualified form rather than `Self::...`; the semantic result types are normative.

## Exact structural access versus dynamic API

The public dynamic API above does not replace structural projection.

For:

```telos
t.0
t.other
```

the result type is the exact component type and lowering is structural when admitted by specs 06/07 (including behavioral-first named resolution).

For:

```telos
t[i]
t[symbol]
```

an unknown runtime Int key uses `Self::Element`; an unknown runtime Symbol uses `Self::Labeled::Element`. Known static keys must refine the checked result through the canonical callable contracts and shape calculus in `25-tuple-lookup-and-slice-shape-calculus.md`. This is not optional optimization. Physical fixed-slot projection is permitted only with sufficient fixed-slot evidence; guaranteed variable-coordinate access uses the distinct checked lowering contract (09). The range envelope preserves independent lane bounds and closes effectively empty lanes; use an internal canonical type operation if the illustrative nested syntax is not supported.

## Negative indexing

The existing dynamic behavior where negative integer indexes count from the end is preserved for `at(index)` and integer subscript access unless a later general collection specification changes it consistently across collections.

Dot-ordinal syntax remains non-negative and compile-time structural.

## Error behavior

`at(index)` is non-raising and returns `None` for an out-of-range dynamic index.

`get(label)` is non-raising and returns `None` when the runtime label is absent.

Integer/Symbol subscripts have the raising contracts owned by spec 13; ordinary source checking diagnoses statically impossible raising keys as specified by 25.

Range subscript follows the canonical Range bound/error semantics in spec 13, the mandatory result shape in 25, and the representation policy in 15.

## Lane projections

`positionals` returns a Tuple containing the positional lane with the exact `Self::Positionals` type.

`labeled` returns a Tuple containing the labeled lane with the exact `Self::Labeled` type.

These operations should ordinarily be O(1) immutable views rather than element copies.

Empty results are Unit.

## Label access

`labelAt(index)` addresses the label's **non-negative zero-based** index within the labeled lane, not the Tuple total-order index.

It raises the canonical bounds error for a negative or out-of-range labeled-lane index.

The current host primitive happens to reuse the shared end-relative sequence-index normalizer and therefore accepts negative indexes. Stable Tuples treats that as an implementation accident: `labelAt` is shape introspection, not end-relative element indexing. The direct native implementation must use the explicit non-negative labeled-lane contract.

A separate `labeledSize` makes the valid coordinate domain explicit.

## Composite convenience operations

Operations that perform meaningful composition may remain ordinary Telos source.

Examples include:

```telos
first -> Option<Self::At<0>> = self.at(0)
last -> Option<Self::At<-1>> = self.at(-1)
toString -> String
iter -> ...
zipped -> ...
==
!=
hash
```

They should use the typed primitive surface rather than private raw operations. Generic checking of first/last must retain the symbolic At projection in the specialized at call; Option<Never> remains inhabited by None.

The implementation may later add intrinsics where profiling demonstrates value.

## No `Dynamic` key union API

The final source should not expose:

```telos
get(_ key: Dynamic) -> Dynamic
[_ key: Dynamic] -> Dynamic
```

merely to multiplex integers, Symbols, and Ranges in one source body.

Typed overloads/routes express the actual API and give the checker exact parameter/result contracts.

## Existing default/fallback conveniences

The current Tuple surface also exposes Dynamic forms equivalent to:

```telos
[_ key: Dynamic, default: Dynamic] -> Dynamic
get(_ key: Dynamic, orElse: (Dynamic) -> Dynamic) -> Dynamic
```

Stable Tuples does not silently preserve those untyped signatures.

The final API deprecates and removes these conveniences in favor of `at(Int)`, `get(Symbol)`, and ordinary `Option` combinators. See the final convenience and compatibility policy below.

The primitive Tuple API specified here does not require a default/fallback operation to remain native. If compatibility overloads are kept during migration, they should be source-level typed composition over the canonical primitive methods and must not reintroduce a `Dynamic` multiplexor.

Likewise, legacy `get(Int)` may remain temporarily as a typed compatibility alias for `at(Int)`, but the final canonical distinction is `at(Int)` for integer lookup and `get(Symbol)` for label lookup.

## No private access wrapper duplication

The final source should not require a pattern such as:

```telos
private access(_ key: Int | Symbol) -> ...
get(_ key: Dynamic) -> Dynamic = self.access(key)
```

The public typed native operations implement the primitive behavior directly.

Shared host kernels may be factored in Rust without creating extra language-level members.

## No `rawAtChecked`

A private source alias such as:

```telos
private rawAtChecked(_ index: Int) = rawAt(index)
```

adds no semantic value and is removed.

Internal Rust helpers may distinguish checked/unchecked indexes when useful, but that distinction does not require duplicate Universe selectors.

## No public/native wrapper pairs

Patterns such as:

```telos
internal native rawSize -> Int
size -> Int = self.rawSize
```

and:

```telos
internal native rawPositionals -> ...
positionals -> ... = self.rawPositionals
```

are removed.

The public member itself is native when the operation is fundamentally primitive.

## No Tuple-specific DNU field API

The target Tuple source does not implement labeled fields through `doesNotUnderstand`.

Fixed labels are structural projections. Dynamic labels use the explicit Symbol API.

The generic language DNU mechanism remains available for genuinely unresolved behavioral sends.

## Construction bridges

An internal operation such as today's `rawFromList` should not remain merely because historical native-backed code used it.

Where conversion from a homogeneous List is semantically useful, it should be expressed as a typed conversion with an honest open Tuple result type.

Where the operation is only VM/compiler assembly machinery, it should move out of the Universe public/member surface entirely.

This bridge cannot simply be deleted at the first source edit: current `TupleZipIter` and Bytes code call `Tuple.rawFromList`. Those sites must first migrate to an internal Tuple-construction facility or an honest typed conversion before the selector is removed.

## Source quality criterion

`packages/universe/src/tuple.telos` should become useful documentation of Tuple semantics for an ordinary Telos developer.

The implementation should not force the source file to expose VM implementation accidents such as raw selectors, untyped multiplexing, or Pack-specific compatibility machinery.

## Migration compatibility

Pack-specific public APIs may forward to Tuple during migration, but new Tuple code must not depend on them. Spec 32 owns the consumer migration, including old positional-only integer indexing, cursor view contracts and native/source coherence. It adds no new mandatory final Tuple methods.

The final Tuple API imports no first-class Pack type for message signatures, DNU arguments, views, or type-member results.

## Final convenience and compatibility policy

The final canonical API excludes both legacy Dynamic default/fallback multiplexors and the integer spelling get(Int). The supported primitive operations are at(Int), get(Symbol), and the three typed subscript routes, together with the lane/size/label accessors and first/last. Existing callers migrate to the relevant safe Option operation and ordinary Option composition or explicit branching.

During a source migration window, a typed compatibility adapter may preserve an old spelling when its key/result and evaluation semantics can be expressed honestly. Such adapters have ordinary callable authority, not implicit canonical static-key refinement. Eager default evaluation and lazy orElse callback evaluation are different contracts: preserve the former's argument evaluation even on success, and invoke the latter only on absence with its original key. Do not rewrite an eager argument into a lazy thunk or the reverse without preserving effects. A compatibility adapter that cannot represent the legacy Dynamic contract soundly is rejected/deprecated with migration guidance, not retained as a second permanent Tuple API. No new final convenience names are required by this specification.

## labelAt diagnostic boundary

labelAt(Int) is ordinary typed raising introspection. A negative or out-of-range argument raises IndexError (including a statically known one); no mandatory static-impossible diagnostic or dependent result refinement is added for this route in the initial feature. Required static evaluation of the call propagates its actual failure. Spec 25's source diagnostic for raising static integer/Symbol subscripts does not apply to labelAt.
