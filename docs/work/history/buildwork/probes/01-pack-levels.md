# 01. Pack types and pack values

Is a pack a type, a kind, or both? Do the ratified signatures agree? (Seeds 1, 2)

## Insight

There is no kind question. There is a level question, and the ratified specs
cross it in their most central signatures.

The canonical model has two levels (`docs/spec/lang/typing/type-level-domains.md:294`,
`TL-TYPE-VALUE-SEPARATION` at `:387`):

| Spelling | Level | Inhabited by |
|---|---|---|
| `Pack<Int, String>` | proper type | value packs such as `Pack(1, "a")` |
| `Pack(Int, String)` | static value | is itself an inhabitant of `PositionalPack<Type>` |

So `G: PositionalPack<Type>` is coherent. Classifiers are proper types
(TDR-0101), and `G` is a static value of the proper type `Pack<*: Type>`.
`PositionalPack<SelectorSlot>` is the same proper type form with a different
element. Seed 1 is not a defect, and `DOM-NO-SUBKIND` isn't involved.

The defect is that buildwork uses one classifier for both levels:

- `surfaces.md:39` declares `type Arguments: CompletePack<Type>`, which makes
  `Arguments` a static pack value. The table at `surfaces.md:46-51` then lists
  proper types such as `Pack<String>`. By `fits(a, T) iff a ∈ T`
  (`type-level-domains.md:322`), `Pack<String>` is a `Type`, not a pack of types.
- `typed-dispatch.md:62-66` declares `Message<A: CompletePack<Type>, R>` with a
  component `arguments: A`. That puts a static value in type position. The
  existing idiom is `data Query<***C> { all: Pack<***C> }`
  (`telos-semantic/tests/semantic/capabilities/rest_contracts.rs:392`).
- `typed-dispatch.md:70` applies `Message<Pack<***: Any>, Any>`, passing a proper
  type to the same classifier.
- `surfaces.md:51` gives `Pack<*: Int>` as `Arguments`. A static pack value has
  concrete entries and no remainder, so this can't be a value of
  `CompletePack<Type>` at all.
- `surfaces.md:207` and `:260`, and `typed-interception.md:131`, use `()` for an
  empty `G`. `()` is `Unit`, and `Pack() != Unit` is canonical (`PACK-DISTINCT`,
  `docs/spec/lang/product/recognized-products.md:629`).

So three empties exist, and buildwork uses two of them for this role:

| Spelling | What it is |
|---|---|
| `()` | the Unit value and type |
| `Pack()` | the empty static pack value, correct for `G` |
| `Pack<>` | the empty proper Pack type, correct for a route's `Arguments` |

## Reasoning for a resolution

Two consistent readings exist for `A` and `Arguments`:

| | L1: proper type | L2: static pack |
|---|---|---|
| Declaration | `<A> where A <: Pack<***: ...>` | `<***A>` |
| Component | `arguments: A` | `arguments: Pack<***A>` |
| Open remainder (`sum(*)`) | expressible | not expressible |
| Top for `AnyMessage` | expressible | not expressible |
| Variance | ordinary, on a proper type | undefined across a pack binder |
| Matches existing idiom | partly | yes |
| Language gap | no associated-type subtype bound found in `docs/spec/lang/typing/associated-types.md` | none |

**Candidate resolution (undecided): L1 for `A` and `Arguments`; `G` stays a static
value.** L2 can't express `AnyMessage` or rest-capable routes, and both are
ratified. L1 also keeps `DOM-CANONICAL-BINDER`, which already demands the `where`
form (`type-level-domains.md:122-130`).

`G` has a second problem: `PositionalPack<Type>` can't hold every route generic.
See PL-07.

## Probes

### PL-01. Proper type where a static pack is required

- **Gate:** C, `dev check`
- **Tests:** whether `TL-TYPE-VALUE-SEPARATION` is enforced at an associated type.
- **Spec prediction:** rejected.

```telos
trait Shape { type Arguments: CompletePack<Type> }
data A()
impl Shape for A { type Arguments = Pack<String> }
```

| Outcome | Meaning |
|---|---|
| Rejected | The `CallShape` table is ill-classified as written. L1 needs a new bound form, or L2 a table rewrite. |
| Accepted | The checker conflates the levels. The rule is unenforced, which is its own finding. |

Result: not run.

### PL-02. Static pack value at the same classifier

- **Gate:** C, `dev check`
- **Tests:** the positive counterpart of PL-01, with both lanes.
- **Spec prediction:** accepted.

```telos
trait Shape { type Arguments: CompletePack<Type> }
data B()
impl Shape for B { type Arguments = Pack(String, debug: Bool) }
```

Result: not run.

### PL-03. Static pack value in type position

- **Gate:** C, `dev check`
- **Tests:** whether the `Message` declaration form is legal, against the idiom.
- **Spec prediction:** the first file is rejected, the second accepted.

```telos
data M<A: CompletePack<Type>>(_ arguments: A)
```

```telos
data N<***A>(_ arguments: Pack<***A>)
```

| Outcome | Meaning |
|---|---|
| First rejected | `Message` must change, whichever of L1 or L2 is chosen. |
| First accepted | An implicit lift from pack value to pack type exists. Specify it, since no spec does. |

Result: not run.

### PL-04. The three empties at a `G` classifier

- **Gate:** C, `dev check`
- **Tests:** which spelling fits `PositionalPack<Type>`.
- **Spec prediction:** only `Pack()` is accepted.

```telos
data K<G: PositionalPack<Type>>()
type X = K<()>
```

```telos
data K<G: PositionalPack<Type>>()
type X = K<Pack()>
```

```telos
data K<G: PositionalPack<Type>>()
type X = K<Pack<>>
```

Result: not run.

### PL-05. A static pack can't carry a remainder

- **Gate:** C, `dev check`
- **Tests:** the claim that L2 can't express `Pack<*: Int>`.
- **Spec prediction:** both rejected.

```telos
const r: CompletePack<Type> = Pack<*: Int>
```

```telos
const r: CompletePack<Type> = Pack(*: Int)
```

| Outcome | Meaning |
|---|---|
| Both rejected | L2 is out for rest-capable routes. |
| Either accepted | Find out what value it denotes. L2 may be viable after all. |

Result: not run.

### PL-06. L1 viability

- **Gate:** C, `dev check`
- **Tests:** whether a proper type bounded by the Pack top supports `Message`'s
  needs: bound, covariance, and upcast to a top.
- **Spec prediction:** accepted under the canonical lane rules. Uses `+` variance
  markers (`telos-ast/src/parser.rs:3362`).

```telos
data M<+A, +R>(_ arguments: A) where A <: Pack<***: ...>
class Probe {
  Self.widen(_ m: M<Pack<Int, debug: Bool>, Int>) -> M<Pack<***: Any>, Any> { m }
  Self.top(_ m: M<Pack<Int>, Int>) -> M<Pack<***: ...>, Any> { m }
}
```

| Outcome | Meaning |
|---|---|
| Accepted | L1 works today for `Message`. Only the associated-type bound is missing. |
| `where` on `data` rejected | L1 needs that form too. Add it to the decision's cost. |
| Upcast rejected | Read with LS-01 in [04-lane-subtyping.md](04-lane-subtyping.md). |

Result: not run.

### PL-07. Route generics beyond `Type`

- **Gate:** C, `dev check`
- **Tests:** whether methods can have binders that `G: PositionalPack<Type>`
  (`surfaces.md:202`) and `TypeParameterDescriptor.kind: Kind`
  (`reflection.md:32-37`) can't describe.
- **Spec prediction:** unknown. TDR-0095 §12 doesn't oblige every declaration
  category to accept value parameters.

```telos
class C {
  f<N: Int>() -> Int { N }
  g<F: Type -> Type>(_ x: F<Int>) -> F<Int> { x }
  h<*Ts>(*xs: *Ts) -> Int { 0 }
  i<**Ls>(**xs: **Ls) -> Int { 0 }
}
```

| Outcome | Meaning |
|---|---|
| Any accepted | `G` is too narrow, and `CallKey` can't key that route. Candidate: one entry per binder, with `G: PositionalPack<Any>` and pack binders as nested pack values. The descriptor needs `BinderMode` and a classifier. |
| All rejected | `G` is adequate today. Record it as a restriction on routes. |

Result: not run.

### PL-P1. Rewrite audit

- **Gate:** P
- **Tests:** the size of the change under L1.
- **Desk result:** every site below needs an edit.

| Site | Now | Under L1 |
|---|---|---|
| `surfaces.md:39`, `:231` | `type Arguments: CompletePack<Type>` | a subtype bound on the Pack top |
| `typed-dispatch.md:62`, `:72`, `:126`, `:156` | `<A: CompletePack<Type>, R>` | `<A, R> where A <: Pack<***: ...>` |
| `typed-dispatch.md:83` | `decode<B: CompletePack<Type>>()` | `decode<B>() where B <: Pack<***: ...>` |
| `methods.md:110` | `invoke<A: CompletePack<Type>, R>` | as above |
| `surfaces.md:207`, `:260`, `:273-274` | `()` | `Pack()` |
| `typed-interception.md:131` | `CallKey<S, sel, ()>` | `CallKey<S, sel, Pack()>` |
| `typed-dispatch.md:70` | `Pack<***: Any>` | see LS-03 for `Any` versus `...` |
