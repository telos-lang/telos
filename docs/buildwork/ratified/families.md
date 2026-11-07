# Typed families

Status: ratified within the future proposal, revised 2026-11-07. Closes G4
within the proposal. Builds on
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md),
[reflection.md](reflection.md) and [methods.md](methods.md). Proposes a future
family model that differs from `docs/specs/callables/families.md` and
`references.md`; those specifications remain current until their owners adopt
the change.

## What is static

Telos has no monkey-patching: declared classes are closed, and `class=` is
tooling-only and only moves to a subtype. Proto objects change only
monotonically (PROTO-MONOTONE, [proto.md](../proto/proto.md)), which keeps every
rule below true for them. So "runtime resolution" in a family is never a
*search*. It is only *late binding*, meaning the choice among subclass
overrides. Three questions are answered separately:

| Question | Answered | How |
|---|---|---|
| Which selectors does the family admit? | always statically | the fragment `Pick<S::Surface, pattern>` of the receiver's static type |
| Which selector does an activation hit? | always statically, for typed activations | formed from the activation syntax and the (reified) argument shape |
| Which implementation runs? | statically when the receiver class is pinned; otherwise late-bound | see FAM-DEVIRT |

- **FAM-NO-SEARCH.** A typed family never matches patterns at runtime. At
  runtime, a virtual family is just its receiver; the pattern is type-level
  information. Pattern matching at runtime happens only for `DynamicFamily`.
- **FAM-DEVIRT.** A virtual activation binds directly, at zero dispatch cost,
  when any one of these holds:
  - the receiver's static type is exact: `data`, an exact variant, a
    non-inheritable class, or a singleton;
  - the entry is `final`;
  - the family is constant (FAM-STATIC).

  Otherwise it is one ordinary send with its own inline cache, the same cost
  as writing `x.render(doc)`. Trait-bounded generics and `any Tr` are
  late-bound in the same way. Specializing generic code per reified `T` is an
  optimization the VM may perform, not a semantic rule.
- **FAM-STATIC.** A family whose receiver, if it has one, and whose spec are
  static values is a `const` value. If its route is `const` and its arguments
  are static, its activation is const-evaluated at compile time.

## The matrix

Families vary along two axes:
- **resolution:** *virtual* (the receiver's class picks the implementation)
  or *exact* (the implementation is fixed at construction);
- **binding:** *bound* (the receiver is captured) or *unbound* (the receiver
  is supplied at activation).

A single selector is the one-entry case of a pattern.

|  | Virtual | Exact |
|---|---|---|
| **Unbound** | `UnboundFamily<S, P>` from `&S#render(...)` | `MethodFamily<S, P>` from `S >> #render(...)`; `Method<H, Sel, F>` ([methods.md](methods.md)) |
| **Bound** | `Family<P>` from `&x.render(...)` | `BoundMethodFamily<P>` from `methodFamily.bind(x)`; `BoundMethod<H, Sel, F>` |
| **Checked (Dynamic)** | `DynamicFamily` from `&d.render(...)` | `DynamicMethod` ([methods.md](methods.md)) |

Uses:

| Form | Typical use |
|---|---|
| `Family<P>` | callbacks, partial application, handing out exactly a fragment of authority |
| `UnboundFamily<S, P>` | higher-order use (`shapes.map(&Shape#area)`, `people.sortBy(&Person#age)`), typed property paths (`&Person#name...` gets and sets on any `Person`), dispatch tables |
| `MethodFamily<S, P>` | reflection over overload sets: routing a request by shape (`Router >> #route(...)`), serializers, proxy and `forward` synthesis |
| `BoundMethodFamily<P>` | fixing a receiver to a specific class's implementations, regardless of overrides, as in decorators calling the base implementation |
| `DynamicFamily` | `Dynamic` interop, with `typed<P>()` to enter typed code |

## Spec and fragment

```telos
/// Which selectors a family admits.
intrinsic data FamilySpec {
  Exact(_ selector: Selector)
  Pattern(_ pattern: SelectorPattern)
}
```

- **FAM-FRAGMENT.** A family over static type `S` with spec `p` has fragment
  `Pick<S, p>`, computed from the referencing module's viewpoint
  (SURF-ACCESS-RELATIVE). Exact picks use `Resolve`, so a rest declaration can
  materialize the closed exact one-entry fragment for a requested selector;
  broad patterns retain matching rest capability symbolically.
  - For an inheritable `S`, the fragment's tail stays open. Matching
    selectors that only a subclass adds are not statically activatable; reach
    them through `DynamicFamily`.
- **FAM-EXACT-PRESENT.** An exact reference requires `S |= Understands<Sel>`.
  An exact-row miss is therefore legal when a compatible rest declaration
  resolves `Sel`; only failure of both exact and rest resolution is a compile
  error.
- **FAM-PATTERN-EMPTY-OK.** A pattern reference may produce an empty
  fragment. That is linted, not an error.

## Virtual families

```telos
/// Bound, late-bound family over fragment P. Covariant in P.
native primitive class Family<P> is Function where P |= Protocol {
  native spec -> FamilySpec
}

/// Unbound, late-bound family over fragment P of S.
/// Identity-bearing because it carries immutable creator-authority provenance.
/// Covariant in P, contravariant in S.
native primitive class UnboundFamily<S, P> is Object where P |= Protocol {
  native spec -> FamilySpec
  native bind(_ receiver: S) -> Family<P>
}

/// Bound family over a Dynamic receiver. Activation is a checked Dynamic send.
native primitive class DynamicFamily is Function {
  native spec -> FamilySpec
  /// Succeeds when the receiver's reified surface <: P and the spec admits P's entries.
  native typed<P>() -> Result<Family<P>, TypeError> where P |= Protocol
}
```

Reference forms:

| Reference | Type |
|---|---|
| `&x.render(_)`, `&x.render(...)`, `&x.value...`, `&x[_]=` with `x: S` | `Family<Pick<S, …>>` |
| `&S#render(_)`, `&S#render(...)`, `&S#name...` | `UnboundFamily<S, Pick<S, …>>` |
| `&Option<Int>::Some(_)` | `Family<Pick<Option<Int>::Associated, #Some(_)>>` |
| `&d.render(_)` with `d: Dynamic` | `DynamicFamily` |

`&S#…` is the new unbound reference form. `S` is a type, as in the selector
literal `#render(_)` and the documentation convention `Shape#area`.

- **FAM-VIRTUAL.** This replaces FAM-BOUND-LOOKUP-LIVE. Activating a virtual
  family *is* the send `receiver.sel(args)`:
  - ordinary dispatch;
  - ordinary interception through proxies (FAM-THROUGH-PROXY);
  - final members bind directly.

  There are no family-specific lookup semantics. Whatever ordinary sends
  observe, families observe too, including dev and REPL redefinition. Each
  activation captures the latest world (WORLD-FAMILY-LIVE).
- **FAM-LIVE-WORLD.** A virtual Family activation is a fresh ordinary send and
  captures the latest published world at that activation; possession of the
  Family does not freeze an implementation.
- **FAM-TYPED-NO-MISS.** Typed virtual activations never reach dNU. Declared
  classes are closed, and both `class=` and proto objects are monotone, so the
  fragment's entries always resolve to routes that are subtypes.
- **FAM-NO-RECEIVER.** No family exposes its receiver.
- **FAM-UNBOUND-AS-FUNCTION.** An `UnboundFamily<S, P>` whose fragment has
  exactly one Method or Getter entry with route `(A…) -> R` is also a
  `(S, A…) -> R`. That is what lets `shapes.map(&Shape#area)` type-check. A
  multi-arm entry follows ROUTE-UNBOUND-FUNCTION ([route-sets.md](route-sets.md)).

## Exact families

```telos
/// Unbound snapshot of the effective implementations of `owner` that match a spec.
/// FAM-OWNER-BOUND: S <: owner. Covariant in P, contravariant in S.
native primitive class MethodFamily<S, P> where P |= Protocol {
  native spec -> FamilySpec
  native owner -> TypeDescriptor
  /// Concrete declarations captured by the snapshot. A rest declaration appears once.
  native methods -> PositionalPack<DynamicMethod>
  /// Typed lookup of one captured implementation. Never needs a holder check
  /// (S <: owner <: holder, MTH-HOLDER-BOUND). The route comes from the owner's fragment `P`,
  /// never from `S` (FAM-OWNER-BOUND, MTH-ROUTE).
  native methodFor<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel)
    -> Method<S, Sel, ArmRoute<P, Sel, A>> where P |= Understands<Sel>
  /// Never checks the receiver (FAM-OWNER-BOUND).
  native bind(_ receiver: S) -> BoundMethodFamily<P>
}

/// Bound snapshot. Activation invokes the captured implementation directly (MTH-EXACT-ENTRY).
/// Covariant in P.
native primitive class BoundMethodFamily<P> is Function where P |= Protocol {
  native spec -> FamilySpec
}

/// Closed protocol form with exactly one required entry `{ Sel: F }`. This is the fragment of
/// SURF-PICK-EXACT-CLOSED, and the one row primitive added for typed methods (MTH-ROUTE).
intrinsic type OneEntry<Sel: Selector, F>: Protocol

/// Exact bound Method: one receiver and one captured arm, not a family.
native primitive class BoundMethod<H, Sel: Selector, F> is Function {}

```

`Behavior#>>` is one `final const intrinsic native` member
([final-members.md](final-members.md)). The compiler folds and refines a static use, and
everything else runs the runtime route:

```telos
native primitive class Behavior is Object {
  /// Always a snapshot family. An exact selector gives a one-entry family.
  final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily
}

/// Top of every snapshot. Inspectable through `methods`, but not bindable.
type AnyMethodFamily = MethodFamily<Never, protocol {}>

const routes = Router >> #route(...)    // MethodFamily<Router, Pick<Router, #route(...)>>; constant
const one = Shape >> #render(_)         // one-entry MethodFamily (SEL-LITERAL-LIFT)

let extract = |p: SelectorPattern| Shape >> p   // result: MethodFamily<Shape, protocol {}>
let anyClass = someClass >> #render(...)        // AnyMethodFamily; someClass: Meta<Shape> may be a Circle
let viaRef = &Shape.>>(_)                       // reference to the runtime route

// A typed result from a runtime class still goes through checked reflection:
let fam = someClass.methodFamily<Circle, Pick<Circle, #render(...)>>(matching: .Pattern(#render(...)))
let bound = someClass.boundMethodFamily<Pick<Shape, #render(...)>>(matching: .Pattern(#render(...)), on: shape)
```

- **BEH-SHIFT-REFINE.** The declared result is the top, and each static operand refines it.
  `>>` has one arm (ROUTE-KINDS), and each refinement is a subtype of the declared result
  (FAM-VARIANCE):

  | Receiver | Pattern | Result |
  |---|---|---|
  | static class `C` | static `Pat` | `MethodFamily<C, Pick<C, Pat>>`, constant |
  | static class `C` | runtime | `MethodFamily<C, protocol {}>` |
  | any other class value | static or runtime | `AnyMethodFamily` |

- **BEH-SHIFT-AGREE.** A folded result and the runtime route capture the same snapshot for
  the same operands (FIN-INTRINSIC-AGREE).
- **BEH-SHIFT-PATTERN-ONLY.** The runtime route takes a `SelectorPattern` value only.
  - A runtime `Selector` needs `SelectorPattern.exactly(s)`.
  - A `Symbol` isn't decoded at runtime. In `dyn >> #x`, the receiver is unknown, so the
    literal stays a `Symbol` and fails the boundary check. Write
    `dyn >> (#x as SelectorPattern)` ([conversions.md](conversions.md)).
- **BEH-SHIFT-ABSENT.** A static exact selector that neither exact lookup nor
  rest resolution can satisfy is a compile error (FAM-EXACT-PRESENT). At
  runtime the same unresolved selector gives an empty family.
- **BEH-SHIFT-DYNAMIC.** `dyn >> y` is an ordinary send, because `dyn` may not be a class.
  When it holds a class, the send reaches the runtime route.
- **BEH-SHIFT-AUTHORITY.** The result carries the authority of the module that wrote the
  `>>`, and a reference `&Shape.>>(_)` uses the module that created the reference
  (FAM-AUTHORITY-CAPTURED).

- **FAM-SPEC-UNIFORM.** `>>` has one declared return type. Its result is always a
  `MethodFamily`, whether the argument is an exact selector or a pattern:
  - exact is the one-entry case;
  - a single `Method` comes from `Meta<C>#method(_)` or from
    `methodFor(_)` ([methods.md](methods.md)).

  Live references behave the same way: `&x.render(_)` and `&x.render(...)`
  both produce `Family<P>`.

- **FAM-SNAPSHOT-EFFECTIVE.** A snapshot captures the owner's *effective*
  implementations:
  - its own methods, inherited methods and trait-provided members;
  - `forward` stubs;
  - conditional members that hold (SURF-CONDITIONAL).

  Overrides are resolved as seen from the owner. Rest-capable declarations
  are captured once; `methodFor(exactSel)` may resolve one and returns a
  `Method` whose selector is `exactSel` while its declaration route remains
  reflectably rest-capable.
- **FAM-SNAPSHOT-FROZEN.** Activation never dispatches on the receiver's class,
  though it selects among frozen arms (ROUTE-SNAPSHOT). It calls the captured
  implementation, even on an instance of a subclass that overrides it. The captured
  arms and implementations remain fixed after publication (WORLD-FAMILY-SNAPSHOT).
- **FAM-SNAPSHOT-WORLD.** A MethodFamily/BoundMethodFamily snapshot retains
  the exact implementations and dispatch world captured at creation; later
  publication never rewrites it.
- **FAM-OWNER-BOUND.** In `MethodFamily<S, P>`, `S` is always a subtype of
  `owner`.
  - **Consequence:** `bind` and `methodFor` never check at runtime, since any
    `r: S` satisfies `r <: owner`.
  - **Contravariance in `S` is sound,** because narrowing `S` preserves the
    bound.
  - **Construction:** `>>` establishes the bound by construction: the owner is the
    static `C`, or `S` is `Never` when the class isn't static. Reflective construction
    checks it once, at creation ([reflection.md](reflection.md)).
  - **What it prevents:** binding `Circle#area` to a `Square`. A snapshot
    taken from `Circle` can only be typed `MethodFamily<S, …>` with
    `S <: Circle`.
  - **What it doesn't do:** narrowing `S` preserves receiver validity only. Result types
    come from `P`, which is fixed by the owner, and never from `S`. `methodFor` and `bind`
    take their routes from `P` (MTH-ROUTE).
- **FAM-VARIANCE.**
  - `Family<P>`, `BoundMethodFamily<P>` and `MethodFamily<S, P>` are
    covariant in `P`.
  - `UnboundFamily<S, P>` and `MethodFamily<S, P>` are contravariant in `S`.

## Activation

The same typing applies to `Family<P>`, `BoundMethodFamily<P>` and, after
`bind`, `UnboundFamily`:

| Syntax | Kind | Typing |
|---|---|---|
| `f(args)` | Method | `P \|= Applies<sel, G, A>`; result `ResultFor<P, sel, G, A>` |
| `f.get()` | Getter | the fragment's getter route |
| `f.set(value)` | Setter | the setter route; the result is `Unit` |
| `f[args]` | SubscriptGet | the subscript-get route |
| `f[args] = value` | SubscriptSet | the subscript-set route |

An `UnboundFamily` is activated after binding: `f.bind(x).get()`,
`f.bind(x).set(value)`, `f.bind(x)(args)`. A single-entry unbound family can
also be called directly with the receiver as its first positional argument,
`f(x, args)` (FAM-UNBOUND-AS-FUNCTION). There is no `on:` form: it would put a
labeled slot before positional ones (SEL-SLOT-ORDER), and could clash with the
target method's own labels.

- **FAM-ACTIVATION-KIND-EXPLICIT** (kept). The activation kind comes from the
  syntax and is part of the selector.
- **FAM-TYPED-ACTIVATION.** An activation outside the fragment is a compile
  error. Runtime capability mismatch exists only for `DynamicFamily`.
- **FAM-NO-NAME-ALIAS.** Family members are a fixed set: `spec`, `get`,
  `set`, call and subscript activation, plus `bind` and `methodFor` where
  declared. The accessor aliases `f.value` and `f.value = v` are removed.

## Authority

- **FAM-AUTHORITY-STATE.** A value carrying family invocation authority is an
  identity-bearing capability object, never structural `data` with hidden
  provenance. In particular `UnboundFamily` is an Object even though its
  `spec` is structural/static. Structural equality can therefore never make
  values with different provenance observationally equal.


- **FAM-AUTHORITY-CAPTURED.** A family carries hidden, immutable provenance
  for the authority under which its fragment was acquired. Activation uses
  that captured authority, so typed activation cannot raise `AccessError`.
  This matches closures, which already delegate captured authority.
- **FAM-AUTHORITY-PROVENANCE.** Each authority-bearing family retains the
  authority of its creator; wrapping, binding, storage, conversion, or movement
  cannot replace it.
- **FAM-AUTHORITY-NO-ESCALATE.** No operation on a family can increase its
  authority or grant access to members outside the captured fragment.
- **FAM-DELEGATION-CAPABILITY.** A family containing private/non-public
  members may be intentionally delegated. After legitimate delegation,
  possession is sufficient to invoke the captured fragment; the recipient
  need not independently have the creator's lexical access.
- **FAM-DELEGATION-DIAGNOSTIC.** Returning, exporting, storing into public or
  exported state, or passing across a module boundary an authority-bearing
  family is diagnosed unless delegation is explicitly marked where the
  compiler can identify that boundary.
- **FAM-ESCAPE-LINT.** This diagnostic audits capability delegation. It is not
  the safety boundary; safety comes from controlled acquisition and immutable
  provenance (AUTH-LINT-NOT-SAFETY, [reflection-authority.md](reflection-authority.md)).
- **FAM-DELEGATION-GENERALITY.** Any future restriction on delegation must
  also cover closures and equivalent capabilities, not families alone.

Family authority is not part of the behavioral surface type: `Family<P>` and
related family types are not parameterized by module authority.

## Invariants

| ID | Statement |
|---|---|
| FAM-AUTHORITY-STATE | authority-bearing family values are identity capabilities; structural data never hides provenance |
| FAM-NO-SEARCH | typed families never pattern-match at runtime |
| FAM-DEVIRT | exact receiver types, final entries and constant families bind directly |
| FAM-STATIC | families with static receiver and spec are constants; const routes evaluate at compile time |
| FAM-FRAGMENT | a family's type is `Pick<S, spec>` from the referencing module's viewpoint |
| FAM-EXACT-PRESENT | an exact reference requires Understands; compatible rest resolution counts as present |
| FAM-PATTERN-EMPTY-OK | empty pattern families are linted |
| FAM-VIRTUAL | activating a virtual family is exactly the corresponding send |
| FAM-TYPED-NO-MISS | typed virtual activations never reach dNU |
| FAM-NO-RECEIVER | no family exposes its receiver |
| FAM-UNBOUND-AS-FUNCTION | a single-entry unbound family is a function that takes the receiver first |
| BEH-SHIFT-REFINE | static `>>` operands refine the declared top result |
| BEH-SHIFT-AGREE | folded and runtime `>>` capture the same snapshot |
| BEH-SHIFT-PATTERN-ONLY | the runtime route takes `SelectorPattern` values only |
| BEH-SHIFT-ABSENT | a static missing exact selector is an error; at runtime it gives an empty family |
| BEH-SHIFT-DYNAMIC | `dyn >> y` is an ordinary send |
| BEH-SHIFT-AUTHORITY | `>>` results carry the writing module's authority |
| FAM-SPEC-UNIFORM | `>>` always returns `MethodFamily`; exact selectors give one-entry families |
| FAM-SNAPSHOT-EFFECTIVE | snapshots capture effective implementations as seen from the owner |
| FAM-SNAPSHOT-WORLD | snapshot families retain captured implementations/world across later publication |
| FAM-LIVE-WORLD | each virtual Family activation is a fresh latest-world ordinary send |
| FAM-SNAPSHOT-FROZEN | exact families never dispatch on the receiver's class |
| FAM-OWNER-BOUND | `S <: owner` in `MethodFamily<S, P>`; established at construction, so `bind` never checks; it bounds receivers, and routes come from `P` |
| FAM-VARIANCE | families are covariant in the fragment and contravariant in the unbound receiver type |
| FAM-ACTIVATION-KIND-EXPLICIT | the activation kind comes from syntax |
| FAM-TYPED-ACTIVATION | activations outside the fragment are compile errors |
| FAM-NO-NAME-ALIAS | family members are a fixed set |
| FAM-THROUGH-PROXY | virtual families over proxies route through stubs |
| FAM-AUTHORITY-CAPTURED | a family retains immutable provenance from its creator |
| FAM-AUTHORITY-PROVENANCE | family operations preserve captured authority |
| FAM-AUTHORITY-NO-ESCALATE | family operations cannot increase authority |
| FAM-DELEGATION-CAPABILITY | possession after legitimate delegation allows invocation |
| FAM-DELEGATION-DIAGNOSTIC | identifiable cross-module delegation is audited |
| FAM-ESCAPE-LINT | the lint audits delegation; provenance enforces the authority boundary |
| FAM-DELEGATION-GENERALITY | any future delegation restriction covers equivalent capabilities |
