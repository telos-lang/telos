# Typed families

Status: ratified within the future proposal, revised 2026-11-04. Closes G4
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
  - the receiver's static type is exact: `data`, an exact case, a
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
| **Unbound** | `UnboundFamily<S, P>` from `&S#render(...)` | `MethodFamily<S, P>` from `S >> #render(...)`; `Method<H, Sel>` ([methods.md](methods.md)) |
| **Bound** | `Family<P>` from `&x.render(...)` | `BoundMethodFamily<P>` from `methodFamily.bind(x)`; `BoundMethod<H, Sel>` |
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
  (SURF-ACCESS-RELATIVE).
  - For an inheritable `S`, the fragment's tail stays open. Matching
    selectors that only a subclass adds are not statically activatable; reach
    them through `DynamicFamily`.
- **FAM-EXACT-PRESENT.** An exact reference whose selector isn't in `S::Surface`
  is a compile error.
- **FAM-PATTERN-EMPTY-OK.** A pattern reference may produce an empty
  fragment. That is linted, not an error.

## Virtual families

```telos
/// Bound, late-bound family over fragment P. Covariant in P.
native primitive class Family<P> is Function where P |= Protocol {
  native spec -> FamilySpec
}

/// Unbound, late-bound family over fragment P of S. Structural static data.
/// Covariant in P, contravariant in S.
intrinsic data UnboundFamily<S, P> internal(spec: FamilySpec) where P |= Protocol

impl<S, P> UnboundFamily<S, P> where P |= Protocol {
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
  observe, families observe too, including dev and REPL redefinition.
- **FAM-TYPED-NO-MISS.** Typed virtual activations never reach dNU. Declared
  classes are closed, and both `class=` and proto objects are monotone, so the
  fragment's entries always resolve to routes that are subtypes.
- **FAM-NO-RECEIVER.** No family exposes its receiver.
- **FAM-UNBOUND-AS-FUNCTION.** An `UnboundFamily<S, P>` whose fragment has
  exactly one Method or Getter entry with route `(A…) -> R` is also a
  `(S, A…) -> R`. That is what lets `shapes.map(&Shape#area)` type-check. An
  erased generic route takes its type arguments from the expected type
  (FAM-ERASED-INSTANTIATE, [core-traits.md](core-traits.md)).

## Exact families

```telos
/// Unbound snapshot of the effective implementations of `owner` that match a spec.
/// FAM-OWNER-BOUND: S <: owner. Covariant in P, contravariant in S.
native primitive class MethodFamily<S, P> where P |= Protocol {
  native spec -> FamilySpec
  native owner -> TypeDescriptor
  native methods -> PositionalPack<DynamicMethod>
  /// Typed lookup of one captured implementation. Never needs a holder check
  /// (S <: owner <: holder, MTH-HOLDER-BOUND).
  native methodFor<Sel: Selector>(_ selector: Sel) -> Method<S, Sel> where P |= Responds<Sel>
  /// Never checks the receiver (FAM-OWNER-BOUND).
  native bind(_ receiver: S) -> BoundMethodFamily<P>
}

/// Bound snapshot. Activation invokes the captured implementation directly (MTH-EXACT-ENTRY).
/// Covariant in P.
native primitive class BoundMethodFamily<P> is Function where P |= Protocol {
  native spec -> FamilySpec
}

/// Single-entry form.
type BoundMethod<H, Sel: Selector> = BoundMethodFamily<Pick<H, SelectorPattern.exactly(Sel)>>
```

`>>` is declaration-level. It is typed on the metaclass, takes a static class
operand and a literal pattern, and its result is a compile-time constant:

```telos
impl<C> Meta<C> {
  /// Always a snapshot family. An exact selector gives a one-entry family.
  /// The receiver must be a static class value, so owner == C.
  const >><Pat: SelectorPattern>(_ pattern: Pat) -> MethodFamily<C, Pick<C, Pat>>
}

const routes = Router >> #route(...)                    // constant
const one = Shape >> #render(_)                         // one-entry MethodFamily (SEL-LITERAL-LIFT)

// A runtime class (someClass: Meta<Shape>, maybe a Circle) goes through checked reflection:
let fam = someClass.methodFamily<Circle, Pick<Circle, #render(...)>>(matching: .Pattern(#render(...)))
let bound = someClass.boundMethodFamily<Pick<Shape, #render(...)>>(matching: .Pattern(#render(...)), on: shape)
```

- **FAM-SPEC-UNIFORM.** `>>` has one return type. Its result is always a
  `MethodFamily`, whether the argument is an exact selector or a pattern:
  - exact is the one-entry case;
  - a single `Method` comes from `Meta<C>#method(_:)` or from
    `methodFor(_:)` ([methods.md](methods.md)).

  Live references behave the same way: `&x.render(_)` and `&x.render(...)`
  both produce `Family<P>`.

- **FAM-SNAPSHOT-EFFECTIVE.** A snapshot captures the owner's *effective*
  implementations:
  - its own methods, inherited methods and trait-provided members;
  - `forward` stubs;
  - conditional members that hold (SURF-CONDITIONAL).

  Overrides are resolved as seen from the owner.
- **FAM-SNAPSHOT-FROZEN.** Activation never dispatches. It calls the captured
  implementation, even on an instance of a subclass that overrides it.
- **FAM-OWNER-BOUND.** In `MethodFamily<S, P>`, `S` is always a subtype of
  `owner`.
  - **Consequence:** `bind` and `methodFor` never check at runtime, since any
    `r: S` satisfies `r <: owner`.
  - **Contravariance in `S` is sound,** because narrowing `S` preserves the
    bound.
  - **Construction:** `>>` establishes the bound by construction (owner is the
    static `C`). Reflective construction checks it once, at creation
    ([reflection.md](reflection.md)).
  - **What it prevents:** binding `Circle#area` to a `Square`. A snapshot
    taken from `Circle` can only be typed `MethodFamily<S, …>` with
    `S <: Circle`.
- **FAM-VARIANCE.**
  - `Family<P>`, `BoundMethodFamily<P>` and `MethodFamily<S, P>` are
    covariant in `P`.
  - `UnboundFamily<S, P>` and `MethodFamily<S, P>` are contravariant in `S`.

## Activation

The same typing applies to `Family<P>`, `BoundMethodFamily<P>` and, after
`bind`, `UnboundFamily`:

| Syntax | Kind | Typing |
|---|---|---|
| `f(args)` | Method | `P \|= Accepts<sel, G>`; result `ResultAt<P, sel, G>` |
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

- **FAM-AUTHORITY-CAPTURED.** A family carries the authority of the module
  that created it. Activation checks access against that authority, so a
  typed activation can't raise `AccessError`. This matches closures, which
  already delegate the same way.
- **FAM-ESCAPE-LINT.** A family whose fragment includes non-public entries
  triggers a lint when it escapes its creating module, for example as a
  return value, an exported field or an argument to another module, unless
  the delegation is marked deliberate.

## Invariants

| ID | Statement |
|---|---|
| FAM-NO-SEARCH | typed families never pattern-match at runtime |
| FAM-DEVIRT | exact receiver types, final entries and constant families bind directly |
| FAM-STATIC | families with static receiver and spec are constants; const routes evaluate at compile time |
| FAM-FRAGMENT | a family's type is `Pick<S, spec>` from the referencing module's viewpoint |
| FAM-EXACT-PRESENT | an exact reference to an absent selector is a compile error |
| FAM-PATTERN-EMPTY-OK | empty pattern families are linted |
| FAM-VIRTUAL | activating a virtual family is exactly the corresponding send |
| FAM-TYPED-NO-MISS | typed virtual activations never reach dNU |
| FAM-NO-RECEIVER | no family exposes its receiver |
| FAM-UNBOUND-AS-FUNCTION | a single-entry unbound family is a function that takes the receiver first |
| FAM-SPEC-UNIFORM | `>>` always returns `MethodFamily`; exact selectors give one-entry families |
| FAM-SNAPSHOT-EFFECTIVE | snapshots capture effective implementations as seen from the owner |
| FAM-SNAPSHOT-FROZEN | exact families never dispatch |
| FAM-OWNER-BOUND | `S <: owner` in `MethodFamily<S, P>`; established at construction, so `bind` never checks |
| FAM-VARIANCE | families are covariant in the fragment and contravariant in the unbound receiver type |
| FAM-ACTIVATION-KIND-EXPLICIT | the activation kind comes from syntax |
| FAM-TYPED-ACTIVATION | activations outside the fragment are compile errors |
| FAM-NO-NAME-ALIAS | family members are a fixed set |
| FAM-THROUGH-PROXY | virtual families over proxies route through stubs |
| FAM-AUTHORITY-CAPTURED | activation uses the creating module's authority |
| FAM-ESCAPE-LINT | escaping families with non-public entries are linted |
