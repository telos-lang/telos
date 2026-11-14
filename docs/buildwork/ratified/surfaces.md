# Surfaces and protocols

Status: ratified within the future proposal, revised 2026-11-07 (G2, layers L0,
L2 and L3). Adapts `considering/proposal-4.md` §3 and §5, with these changes:
- generic routes and `Accepts<Sel, G>`;
- sound subtyping for optional entries;
- conditional members;
- agreement between runtime and static surfaces, given
  [reified-types.md](reified-types.md).

A type's behavior is called its **surface**. A surface contains a finite
exact-selector row plus symbolic rest-capable Method clauses. The exact row
uses the same row machinery as records; rest clauses are kept symbolically and
are never expanded into an unbounded set of selectors. A send is typed from
its exact selector in the same exact-before-rest phase order dispatch uses.

## L0: kind and type form

```telos
intrinsic data Kind {
  Type
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
  Row(_ field: Type)                // FieldKey-keyed rows (records)
  SelectorRow(_ route: Type)        // Selector-keyed rows (surfaces); entries are callable types
  Bound(_ level: Int)
}
```

- **SURF-KIND.** `SelectorRow` is a separate kind, not a sub-kind of `Row`
  (`DOM-NO-SUBKIND`). The row algebra is shared:
  - the implementation makes the row generic over its key (`RowData<K>`);
  - the record-row laws hold for any key domain;
  - one extra law applies to selector rows: every entry is a callable type.
- Protocol forms are represented as `TypeData::Surface(SurfaceRowId)`.
  The interned surface representation includes both the exact row and its
  normalized symbolic rest clauses.

### Symbolic rest clauses

- **SURF-REST-SYMBOLIC.** A rest-capable Method contributes one symbolic
  `DispatchRoute::RestMethod(base, shape)` clause, not one entry per accepted
  arity/label sequence.
- **SURF-REST-EXACT-DOMAIN.** Call sites, selector patterns, messages and call
  keys still range over exact `Selector` values. Resolving a rest clause for
  exact `Sel` synthesizes the callable route at `Sel`'s exact argument
  shape before generic/arm selection continues.
- **SURF-REST-OPERATORS.** `Pick`, `Omit`, `Merge`, `Override`,
  `Optional`, `Closed`, `MapResults` and `MapArguments` preserve symbolic
  rest acceptance exactly. Implementations may normalize a clause together
  with a selector-pattern filter; they must not enumerate accepted selectors.
- **SURF-REST-ORDER.** Runtime/reflection descriptors retain effective rest
  clauses in dispatch precedence order. Exact selector lookup across the full
  eligible hierarchy completes before any rest clause is considered.

## L2: call shapes

```telos
/// Compiler-derived for every monomorphic callable type, rest-capable ones included.
intrinsic trait CallShape {
  type Arguments: CompletePack<Type>     // both lanes; the setter value is the last positional
  type Result
}
```

| Selector kind | Route | `Arguments` |
|---|---|---|
| Getter `name` | `() -> String` | `Pack<>` |
| Setter `name=(_)` | `(String) -> Unit` | `Pack<String>` |
| Method `render(_, debug)` | `(Document, debug: Bool) -> Image` | `Pack<Document, debug: Bool>` |
| SubscriptGet `[_]` | `(Int) -> T` | `Pack<Int>` |
| SubscriptSet `[_]=(_)` | `(Int, T) -> Unit` | `Pack<Int, T>` |
| Rest-capable `sum(*)` | `(*Int) -> Int` | `Pack<*: Int>` |
| Generic `map<U>(_)` | `<U>((T) -> U) -> List<U>` | polymorphic, so it doesn't conform to `CallShape`. Instantiate it with `Accepts`. |

- **PACK-SUB.** Packs are immutable, so pack subtyping is covariant:
  - `P <: Q` when both have the same slots and labels in the same order, and
    each component of `P` is a subtype of the matching component of `Q`;
  - every complete pack is a subtype of `Pack<***: Any>`.

  `AnyMessage` depends on this rule ([typed-dispatch.md](typed-dispatch.md)).

## Protocols

```telos
protocol Renderer {
  render(_ doc: Document, debug: Bool) -> Image
  const name -> String
  ...                                                    // anonymous open tail
}

protocol MaybeFlush { flush()? -> Unit; ... }            // optional entry, open row

let sink: protocol { flush() -> Unit; ... } = …          // anonymous open protocol type

logged<**R>(_ x: protocol { name -> String; **R })       // captured tail (`**R`)
  -> protocol { name -> String; **R }

protocol Pair { first -> Int; second -> Int }            // closed row (no tail)

protocol Mapper<T> { map<U>(_ f: (T) -> U) -> List<U> }  // generic routes allowed
```

- **PROT-TAIL.** Protocols are closed unless they contain an explicit open (`...`)
  or captured (`**R`) tail:
  - no tail => closed row;
  - terminal `...` => anonymous open tail (`...`);
  - terminal `**R` => captured tail (`**R`).
  `Closed<_>` closes the tail of a computed surface.
- **PROT-STRUCTURAL-EQ.** `protocol P { … }` is a transparent alias of a
  surface row. Equal rows are the same type.
- **PROT-REGULAR.** A recursive protocol must have finitely many distinct unfoldings, checked at
  declaration. `protocol Tree { children -> List<Tree> }` is regular.
  `protocol P<T> { wrap -> P<List<T>> }` is rejected, since its expansion is an infinite set
  of distinct types.
- **PROT-COINDUCTIVE.** Recursive surfaces compare coinductively: a pair reached again while
  being compared is assumed to hold, not refuted. Recursive rows intern as a minimized cyclic
  graph, so equal rows stay one type (PROT-STRUCTURAL-EQ, REIFY-INTERNED).
- **PROT-NOT-CONFORMANCE.** A protocol relates to other types only through
  `<:`, never through `|=`. Trait conformance stays nominal and explicit.
- **PROT-NO-FINAL.** Protocols can't mark entries `final`.
- **PROT-ANY-BASE.** Every protocol surface has the same implicit routed
  universal base declared by `Any`. Source protocol syntax omits these entries;
  a closed protocol row closes only the extension tail beyond the base. Structural
  row equality/subtyping and row operators preserve the base automatically.
  Bodyless `is` and `===` remain outside rows (FIN-INTRINSIC-ABSENT).
  Attenuation cannot remove the universal base, but universal operations cannot
  manufacture call keys for omitted extension entries.

## L3: surfaces

```telos
/// Compiler-derived for every behavior-bearing type. No user conformances.
intrinsic trait Behavioral {
  /// Selector-keyed row of this type's members, as seen from the evaluating module.
  type Surface |= Protocol
  /// Associated (`::`) callable surface: constructors, cases and associated
  /// singleton getters. It is not dot-dispatch on the owner object.
  type Associated |= Protocol
}

/// Compiler-derived for protocol forms. These type members are the row
/// primitives; every other surface operator is an alias over them.
intrinsic trait Protocol {
  /// Exact lookup (mirrors `respondsTo`).
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  /// Exact lookup first, then rest-compatible lookup (mirrors `understands`).
  intrinsic type Resolve<Sel: Selector>: FieldLookup
  intrinsic type Pick<P: SelectorPattern>: Type
  intrinsic type Omit<P: SelectorPattern>: Type
  /// Union; an entry present in both with non-equivalent routes is a static error.
  intrinsic type Merge<Other>: Type where Other |= Protocol
  /// Union; `Other` wins on shared keys.
  intrinsic type Override<Other>: Type where Other |= Protocol
  intrinsic type Optional<P: SelectorPattern>: Type
  intrinsic type AllOptional: Type
  intrinsic type Closed: Type
  /// Rebuild each interceptable extension route with F applied to its result or arguments,
  /// under any generic binder. The implicit Any base, final and sacred entries keep their
  /// routes (SURF-MAP-SKIPS).
  intrinsic type MapResults<F: Type -> Type>: Type
  intrinsic type MapArguments<F: Type -> Type>: Type
}
```

- **SURF-NEVER-NOT-BEHAVIORAL.** `Never` does not derive `Behavioral` and has
  no `Surface`/`Associated` projection. Bottom subtyping is decided by
  NEVER-BOTTOM-FIRST before surface decomposition; it never fabricates members.

What `T::Surface` projects for each kind of type:

| Subject | `T::Surface` | Tail |
|---|---|---|
| `data D<A…>` | component getters, plus `impl` members whose `where` clauses hold at `A…` | closed |
| non-inheritable `class C<A…>` | instance methods through the hierarchy, conditional members as for `data`, plus `forward` stubs | closed |
| inheritable `class C<A…>` | same | open |
| exact variant `D::V` | as for `D` | closed |
| `trait Tr`, `any Tr` | requirements plus provided members, including elaborated supertraits | open |
| `Meta<C>` | class-side methods, through the metaclass hierarchy | open; closed if `C` is non-inheritable |
| module | its export table | closed |
| protocol form | itself | as declared |

- **SURF-CONDITIONAL.** For an applied type, the surface includes exactly
  conditional entries whose advertised contracts are certified for every admissible exact receiver subtype (COND-UNIFORM-CONTRACT).
  `List<Int>::Surface` has `sum` when `Int |= Add + Zero`; `List<String>::Surface`
  doesn't have it.
  - Only impls visible to the viewing module contribute to a *static* surface. That narrows
    what a viewer can prove and nothing else (VIEW-ACCESS-ONLY).
  - Coherence guarantees at most one contributing impl per arm pack
    (ROUTE-COHERENT, [route-sets.md](route-sets.md)), so the surface has a
    single answer.
- **SURF-ACCESS-RELATIVE.** A surface is computed relative to the viewing
  module. Inaccessible members are absent, never present-but-failing.
- **SURF-REIFIED-AGREES.** For the same semantic/world snapshot, ground `T` and authorized viewer `m`, static `T::Surface` and runtime surface reflection for `m` return the same certified accessible entries. A ground type need not denote one exact runtime specialization.
- **COND-UNIFORM-CONTRACT.** Static availability of a conditional route contract requires canonical proof that every admissible exact receiver `S <: T` has an effective entry satisfying that contract in the relevant world, including argument coverage, results, access and generic bounds. A uniform fallback may establish coverage. Unknown is not proof: omit the uncertified entry or reject the call. The proof must cover future admissible specializations, not only loaded ones. An inhabited `Option<Never>` participates; it is not the class-side `Never` exception.
- **COND-EXACT-RECEIVER / COND-VIEW-NOT-SELECTION.** The exact receiver specialization and captured world determine executable behavior. Viewer-relative proof and reflection do not select runtime arms. Class identity locates candidates; it does not establish conditional applicability.
- **COND-ONE-AUTHORITY / COND-PROVEN-CARRIES-EVIDENCE.** Static proof, lowering, runtime guard recipes and reflection derive from canonical conditional-domain and conformance products. A proven send carries its certified contract and dependencies, not an instruction to call a fixed impl. The runtime does not rerun source proof search.
- **COND-DYNAMIC-GUARD / COND-GUARD-BEFORE-ROUTE.** Runtime-safe, deterministic guard recipes execute no arbitrary user code and filter candidates for the exact ground receiver before generic inference and arm selection. Reject forms whose required guard cannot be represented safely.
- **COND-ABSENT-IS-MISS / COND-CACHE-EXACT.** An absent contribution allows inherited or unconditional fallback; if none remains, the result is a terminal selector miss. An existing entry with no admitting arm yields `TypeError`. Cache applicability by world, exact receiver type and selector.

### Viewers

The subtype relation reads a surface, and a surface is relative to a viewer. This section
fixes which viewer each use takes, so that one question has one answer.

- **VIEW-ACCESS-ONLY.** The viewer decides *access* and nothing else. Impl visibility narrows
  static proof only. Runtime tests (`is`, entry checks, arm selection) see the linked world,
  as ROUTE-GLOBAL-ARMS says of arms. So the viewer affects the answer only through
  non-public entries.
- **VIEW-EVALUATED.** A `Surface(…)` descriptor is an already-evaluated row. Comparing two of
  them reads only their entries, and takes no viewer.
- **VIEW-KEY.** The viewer is a semantic input to `<:` only when the
  comparison may observe non-public entries. It collapses to `Public` when
  every reached type is public-only. An implementation may memoize
  `(A, B, V)` under REIFY-RELATION-CACHE; if effective behavior is consulted,
  the cache is additionally scoped/guarded by the captured DispatchWorld
  (REIFY-RELATION-WORLD). Do not shortcut with "true under `Public` implies
  true under every viewer": optional and exact entries are not monotone as
  more entries become visible.
- **VIEW-FLUSH.** Loading/reloading does not require a semantic global cache
  flush. Publication of a new DispatchWorld makes prior behavior-sensitive
  entries ineligible unless their key/guard proves them world-independent.
  Eviction or retention changes only cost.
- **VIEW-SITES.** Each use of the relation names its viewer:

  | Site | Viewer |
  |---|---|
  | `x is P`, `match`, `on(…)` | the module containing the expression |
  | Dynamic entry check, arm selection | the route's or arm's declaring module (ROUTE-VIEWER) |
  | Result check against `R` | the sending module |
  | `T::Surface` in generic code | the module whose text spells it, so instantiating elsewhere reveals nothing new |
  | `Proxy.of`, `Proxy.transforming` | the call site's module, passed by the compiler |
  | `TypeDescriptor#<:(_ other)` | `Public` |
  | `isSubtype(of:, viewedFrom:)` | the named viewer, under REFL-VIEWER authority |
- **SURF-OPS-CLOSED.** Every row operator returns a protocol form, so
  operators chain: `S::Surface::Pick<P>::Omit<Q>`.
- **SURF-PICK-EXACT-CLOSED.** If `S::Surface::Resolve<sel>` is known
  `Required(route)`, then `Pick<S, SelectorPattern.exactly(sel)>` is the
  closed one-entry fragment `{ sel: route }`, even when `S::Surface` is
  open and even when the route is supplied by a rest declaration.
  - The fragment contains the route resolved at `sel`'s exact shape, not the
    symbolic rest clause.
  - If resolution of `sel` is not known, the term stays stuck
    (SURF-ASSUMED).
  - FAM-UNBOUND-AS-FUNCTION and equality with closed protocols depend on this
    law.
- **SURF-ENTRY-FINAL.** A surface entry projected from a final member carries
  a `final` flag, which is part of the row.
  - A final entry is a subtype of the same entry without the flag, so a
    nominal surface is still a subtype of a protocol that requires that entry.
  - `Pick` and `Omit` preserve the flag.
  - Protocol forms can't declare the flag (PROT-NO-FINAL).
  - Bodyless `final intrinsic` members project no entry (FIN-INTRINSIC-ABSENT,
    [final-members.md](final-members.md)). `Behavior#>>` has a runtime route, so it projects
    an ordinary final entry (FIN-INTRINSIC-NATIVE).
- **SURF-SACRED.** Whether an entry is sacred (non-routable) is decided by its
  selector alone, so sacred entries need no flag.
- **SURF-MAP-SKIPS.** `MapResults` and `MapArguments` rebuild only extension
  entries that are neither final nor sacred. The implicit `Any` base and all
  final/sacred entries keep their routes.

## Subtyping

- **SURF-WIDTH-SUB.** `P <: Q` when all of these hold:
  - every required exact entry `sel` of `Q` resolves in `P`, with a
    route that is a subtype of `Q`'s route;
  - every symbolic rest requirement of `Q` is covered by `P` over its
    accepted exact-selector set, with compatible routes at every covered
    selector shape;
  - if `Q` is exact, `P` admits no selectors beyond `Q` and is exact
    itself.
  Rest coverage is structural; runtime argument values/types never choose it.
- **SURF-ROUTE-VARIANCE.** Routes compare by callable subtyping: parameters
  contravariant, results covariant. Generic routes compare under alpha-renamed
  binders with *equivalent* bounds (ROUTE-EQUAL-BOUNDS). Route sets compare by ROUTE-SUB
  ([route-sets.md](route-sets.md)).
- **ROUTE-EQUAL-BOUNDS.** Two generic routes are comparable only when their binders have
  equal arity and equivalent bounds, position by position, after alpha-renaming. Contravariant
  bounds would be the full F<: rule for bounded quantifiers, which is undecidable. This is the
  kernel rule, and the checker already takes it (`telos-semantic/src/checker/declaration.rs`
  aligns binders and requires the same normalized constraints). The cost is that an override
  can't widen a generic bound.
- **SURF-OPTIONAL-SOUND.** An optional entry `sel?` in `Q` is satisfied when
  either:
  - `P` has `sel`, required or optional, with a route that is a subtype; or
  - `P` is exact and lacks `sel`.

  An open `P` that lacks `sel` does *not* satisfy it, because its hidden tail
  might provide `sel` at an incompatible route.

## Membership as conformance

```telos
/// Compiler-derived: holds when `S::Surface::Lookup<Sel>` is `Required(R)`; then Route == R.
/// R may be polymorphic.
intrinsic trait Responds<Sel: Selector> { type Route }

/// Compiler-derived: holds when `S::Surface::Resolve<Sel>` is `Required(R)`, rest-capable
/// entries included; Route is R at Sel's shape.
intrinsic trait Understands<Sel: Selector> { type Route }

/// Compiler-derived: S |= Understands<Sel>, and G instantiates that route
/// (G's arity matches the route's generic parameters and each argument meets its bound).
/// Route is the instantiated callable type: monomorphic for one arm, an intersection
/// for a route set, and it conforms to CallShape only for one arm (ROUTE-ACCEPTS).
/// For a monomorphic route, G is the empty pack.
intrinsic trait Accepts<Sel: Selector, G: PositionalPack<Type>> {
  type Route
}

/// Compiler-derived: S's route set for Sel at G covers pack A (ROUTE-COVER). Route has
/// Arguments == A and Result == the ROUTE-RESULT type.
intrinsic trait Applies<Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>> {
  type Route |= CallShape
}
```

- `()` is the empty type pack. `S |= Accepts<Sel, ()>` holds exactly when
  `S |= Understands<Sel>` and the route is monomorphic.
- **SURF-DERIVED-ONLY.** Derivation is the only evidence for these traits. No
  user `impl`s exist.
- **SURF-ASSUMED.** When `S` is a type parameter, the conformance must be
  assumed in a `where` clause. When a protocol's open row variable leaves the
  lookup undetermined, the conformance is stuck until that variable is
  resolved.

## Call keys

A *call key* bundles one instantiated route of `S` (an **exact** selector
together with its type arguments) into a single type. A rest-backed call key
still carries the exact selector the caller sent; declaration rest shape is
not encoded in `Sel`. Handlers that range over every route
of a surface then need one type parameter instead of two.

```telos
/// Opaque key type: the route of `S` for selector `Sel` at type arguments `G` and pack `A`.
/// Well-formed only when S |= Applies<Sel, G, A>.
intrinsic type CallKey<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>

/// Compiler-derived: C |= Call<S> holds exactly for the key types CallKey<S, Sel, G, A>.
intrinsic trait Call<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Pack: CompletePack<Type>          // A
  type Arguments: CompletePack<Type>     // == Pack
  type Result                            // = ResultFor<S, Sel, Generics, Pack>
}

/// Compiler-derived refinement: keys that may reach the handler; exact target finality can bypass it.
/// These are the only keys a proxy stub passes to a handler.
intrinsic trait Intercepted<S> |= Call<S> {}

/// The corresponding route, keyed against another surface (used by transformers).
/// Follows arm correspondence on mapped surfaces (ROUTE-REKEY); otherwise it is
/// CallKey<T, C::Sel, C::Generics, C::Pack>.
intrinsic type Rekey<C, T>
```

- **SURF-MAP-REKEY.** For `C |= Intercepted<S>`, these equations hold:

  ```text
  Rekey<C, MapResults<S, F>>::Result      == F<C::Result>
  Rekey<C, MapResults<S, F>>::Arguments   == C::Arguments
  Rekey<C, MapArguments<S, F>>::Result    == C::Result
  Rekey<C, MapArguments<S, F>>::Arguments == C::Arguments with F applied to each slot
  ```

  They are what let a transformer's body type-check while `C` is still
  abstract. They hold only for `Intercepted` keys, because SURF-MAP-SKIPS
  leaves every other entry unmapped.

- **CALL-SELECTOR-EXACT.** `CallKey::Sel` is always the exact operation
  selector. Rest resolution may choose a rest declaration, but never rewrites
  `Sel` to a declaration marker.
- **CALL-KEY-UNIQUE.** Each `(S, Sel, G, A)` with `S |= Applies<Sel, G, A>` has
  exactly one key type, and every key type comes from such a tuple.
- **CALL-MATCH-REFINES.** In an arm of `match C::Sel { #render(_, debug) => … }`
  the checker adds the equation `C::Sel == #render(_, debug)`.
  If that selector has one arm, it also fixes `C::Pack`, and if that arm is
  monomorphic, `C::Generics == ()`. Then `C::Arguments` and `C::Result` reduce to
  the route's types. A multi-arm selector refines further with `match C::Arguments`
  (ROUTE-KEY-MATCH).
- Users rarely name keys. They're inferred at typed `perform` sites and
  supplied by proxy stubs.

## Alias library

All of these are transparent aliases.

```telos
type SurfaceOf<T> = T::Surface

type RouteOf<S, Sel: Selector>  = <S as Responds<Sel>>::Route
type ArgsOf<S, Sel: Selector>   = <S as Accepts<Sel, ()>>::Route::Arguments   // monomorphic routes
type ResultOf<S, Sel: Selector> = <S as Accepts<Sel, ()>>::Route::Result

type RouteAt<S, Sel: Selector, G: PositionalPack<Type>>  = <S as Accepts<Sel, G>>::Route
type ArgsAt<S, Sel: Selector, G: PositionalPack<Type>>   = RouteAt<S, Sel, G>::Arguments
type ResultAt<S, Sel: Selector, G: PositionalPack<Type>> = RouteAt<S, Sel, G>::Result

type RouteFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = <S as Applies<Sel, G, A>>::Route
type ResultFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = RouteFor<S, Sel, G, A>::Result

type Pick<S, P: SelectorPattern>     = S::Surface::Pick<P>
type Omit<S, P: SelectorPattern>     = S::Surface::Omit<P>
type Remove<S, Sel: Selector>        = S::Surface::Omit<SelectorPattern.exactly(Sel)>
type Merge<A, B>                     = A::Surface::Merge<B::Surface>
type Override<A, B>                  = A::Surface::Override<B::Surface>
type Optional<S, P: SelectorPattern> = S::Surface::Optional<P>
type Closed<S>                       = S::Surface::Closed

type Readonly<S> =
  S::Surface::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>

type MapResults<S, F: Type -> Type>   = S::Surface::MapResults<F>
type MapArguments<S, F: Type -> Type> = S::Surface::MapArguments<F>
type Async<S>                         = MapResults<S, Task>

type FamilyOf<S, P: SelectorPattern> = Family<Pick<S, P>>
```

## Typing a send

For `x.m(args)` with `x: T`:

1. Form selector `sel` from the call shape.
2. Find the effective entry:
   - if `T |= Responds<sel>`, use that entry;
   - otherwise, if `T |= Understands<sel>`, use the compatible rest entry;
   - otherwise the send is a compile error (DSP-UNPROVEN-REJECTED).
3. If the instantiated entry has **one arm**:
   - infer/fix `G` by the ordinary generic-call rules;
   - require `T |= Accepts<sel, G>`;
   - type the call by `RouteAt<T, sel, G>` / `ResultAt<T, sel, G>`.
4. If the entry has **two or more arms**:
   - synthesize the static argument pack `A` under ROUTE-INFER-SYNTH;
   - fix `G` from explicit type arguments or argument-side constraints and
     declared bounds only (ROUTE-G-NO-RESULT-INFER);
   - substitute that one `G` into every arm;
   - require `T |= Applies<sel, G, A>` (ROUTE-COVER);
   - type the call by `RouteFor<T, sel, G, A>`, with result
     `ResultFor<T, sel, G, A>`.
5. Check/subsume that completed result against any contextual expected type.
   The expected result never participates in multi-arm `G` inference or arm
   selection.
6. Record the fixed `G`, caller pack `A`, selector and static result bound
   in the send-site constant.

- **SURF-MULTIARM-TYPING.** `RouteAt`, `ArgsAt`, `ResultAt`, `ArgsOf`
  and `ResultOf` apply only to one-arm instantiated entries. A multi-arm
  call is typed exclusively through `Applies`, `RouteFor` and
  `ResultFor`.
- **SURF-TYPING-MATCHES-DISPATCH.** These phases match runtime dispatch:
  receiver/effective entry first, one `G` fixed, then arm selection for a
  multi-arm entry. Static context may reject a completed result but cannot
  change which arm would run.

For `f(_ x: Int) -> Int` and `f(_ x: String) -> String`, a call with an
`Int` uses the matching arm and result. A call with a statically broad
`Any` argument is accepted only when `Applies<sel, G, A>` proves route
coverage; its result is `ResultFor<T, sel, G, A>`.

Narrowing for optional entries:

```telos
if x.respondsTo(#flush()) { x.flush() }   // branch assumes T |= Responds<#flush()>
x.flush?()                                 // Option<ResultOf<…>>; ResultOf is one-arm only
```

## Invariants

| ID | Statement |
|---|---|
| PROT-ANY-BASE | every protocol row carries the same implicit routed Any base; exactness closes only the extension tail |
| SURF-NEVER-NOT-BEHAVIORAL | Never has no behavioral surface; bottom subtyping is primitive |
| SURF-KIND | selector rows are their own kind; record-row laws hold for any key domain |
| SURF-REST-SYMBOLIC | rest-capable Methods are symbolic surface clauses, never infinitely expanded exact entries |
| SURF-REST-EXACT-DOMAIN | rest resolution consumes an exact Selector and produces the route at that exact shape |
| SURF-REST-OPERATORS | surface operators preserve symbolic rest acceptance without enumeration |
| SURF-REST-ORDER | exact lookup completes before ordered rest resolution |
| CALL-SELECTOR-EXACT | call keys retain the caller's exact selector even when a rest declaration handles it |
| PACK-SUB | pack subtyping is covariant per slot; every complete pack is a subtype of `Pack<***: Any>` |
| PROT-OPEN | protocols are open unless `exact` |
| PROT-STRUCTURAL-EQ | equal rows are the same type |
| PROT-NOT-CONFORMANCE | protocols relate only through `<:` |
| SURF-CONDITIONAL | conditional surfaces contain contracts certified over admissible exact receiver subtypes |
| SURF-ACCESS-RELATIVE | surfaces are relative to the viewing module |
| SURF-REIFIED-AGREES | static and reflected surfaces agree for the same viewer and snapshot |
| VIEW-ACCESS-ONLY | a viewer decides access only; impl visibility narrows static proof |
| VIEW-EVALUATED | a `Surface(…)` descriptor compares with no viewer |
| VIEW-KEY | viewer is a semantic relation input only when non-public entries are observable; any cache is bounded and world-scoped when behavior-sensitive |
| VIEW-FLUSH | new-world publication invalidates/guards behavior-sensitive cache reuse; global flushing is not semantic |
| VIEW-SITES | every use of `<:` names its viewer |
| SURF-OPS-CLOSED | row operators return protocol forms |
| SURF-PICK-EXACT-CLOSED | `Pick` with an exact pattern over a known entry is a closed one-entry fragment |
| SURF-WIDTH-SUB | width subtyping over required entries |
| SURF-ROUTE-VARIANCE | routes compare by callable subtyping, with equivalent bounds on generic routes |
| SURF-MULTIARM-TYPING | multi-arm sends use `Applies`/`RouteFor`/`ResultFor`; `RouteAt` is for one arm |
| ROUTE-EQUAL-BOUNDS | generic routes compare under alpha-renaming with equivalent bounds, never contravariant ones |
| PROT-REGULAR | a recursive protocol has finitely many unfoldings |
| PROT-COINDUCTIVE | recursive surfaces compare coinductively and intern as minimized cyclic graphs |
| SURF-OPTIONAL-SOUND | an open subtype must have an entry to satisfy an optional one |
| SURF-ENTRY-FINAL | final entries carry a flag in the row; a final entry is a subtype of the unflagged entry |
| SURF-SACRED | sacredness is decided by the selector |
| SURF-MAP-SKIPS | `MapResults` and `MapArguments` leave final and sacred entries unchanged |
| SURF-MAP-REKEY | for `Intercepted` keys, a mapped surface's route reduces to `F` applied to the original |
| SURF-DERIVED-ONLY | `Responds`, `Understands`, `Accepts`, `Call`, `Intercepted`, `CallShape`, `Behavioral` and `Protocol` have no user impls |
| CALL-KEY-UNIQUE | one key type per `(S, Sel, G, A)` |
| CALL-MATCH-REFINES | matching on `C::Sel` refines the selector, and fixes `Pack` and `Generics` when the selector has one monomorphic arm |
| SURF-TYPING-MATCHES-DISPATCH | send typing follows dispatch phase order |
