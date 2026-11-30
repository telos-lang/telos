# Attributes for Telos NEXT

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

This subtree specifies a typed attribute model for Telos. It is intentionally
staged under `docs/spec/next/`: accepted owners under `docs/spec/lang/`
remain authoritative until this proposal is promoted or those owners are
explicitly amended.

The revision in this subtree has been checked against the current `next`
parser, Universe source surface, trait/conformance syntax, argument/Pack model,
and the accepted typed-dispatch/interception specifications.

This candidate is subordinate to accepted semantic owners elsewhere under
`docs/spec/`. Attribute-specific rules specialize those owners but do not
redefine type identity, dispatch, reflection authority, static evaluation, or
numeric suffix semantics.

## Design goal

Attributes should provide the ergonomics normally associated with dynamic
languages and annotation-heavy frameworks without turning a checked Telos
declaration into a mutable runtime method dictionary.

An attribute may participate in five orthogonal capabilities:

| Capability | May do | May not do |
|---|---|---|
| metadata | attach a typed value; static values are preferred for durable metadata | change layout or behavior |
| layout | reserve hidden class state or replace physical backing for existing logical storage | create fields/components/members |
| implementation | wrap or supply the body of an already-declared callable | create a selector or route arm |
| dynamic behavior | pre-bind typed runtime mediation to existing declarations | widen a surface, freeze one caller surface onto the declaration, or attach later |
| registration | publish a typed framework record for an existing declaration | create dispatch entries |

The load-bearing invariant is:

> **ATTR-NO-ARBITRARY-MEMBERS.** An attribute cannot create an arbitrary
> callable declaration. Any callable whose implementation or runtime behavior
> is controlled by an attribute already has canonical declaration identity,
> selector, route-arm contract, generic binder, argument/result contract,
> visibility, owner and finality before the attribute may affect it.

A compiler-owned derivation such as `deriving Init`, `deriving (Eq, Hash)`,
or another separately specified derivation may create its own authorized
semantic products. That authority belongs to the derivation, not to an
attribute.

## Attribute call and constant syntax

Attribute construction uses ordinary call-argument Pack syntax:

```telos
@signal
@retry(every: 13s, maximum: 5)
@route(method: httpVerb.Get, path: "/users/:id")
```

Labels and ordinary line breaking are part of the candidate syntax.

Numeric suffixes such as `13s` and `5m` are not attribute syntax. They use
Telos's general binding-backed numeric suffix rule and keep the same meaning
inside and outside attributes:

```text
13s ≡ s(13)
5m  ≡ m(5)
```

Suffix bindings use ordinary lexical resolution; aliases and shadowing work,
and no global unit registry is introduced. Static privileged configuration
requires the desugared call to be statically valid.

One placement completion is still required for data products: component-level
attributes must be retained symmetrically for tuple-shaped and record-shaped
data. See [syntax-and-migration.md](syntax-and-migration.md).

## Existing foundation reused

The `next` Universe already declares:

```telos
export trait Attribute {}
```

Current compilation already retains user attributes for runtime attachment/reflection. This proposal preserves that passive/runtime-metadata role and adds typed privileged declaration protocols. Only an application that affects publication (or is consumed by a static derivation) must be statically reducible.

Runtime mediation reuses the accepted dispatch ontology:

- `CallSite<S>`
- `ArmOf<S>`
- `Intercepted<S>`
- exact selector and fixed route-generic evidence from the accepted
  `Invocation<S, Site, Arm>` model

Proxy `Intercept<S>` remains the precedent for handler typing, but declaration
mediation deliberately does **not** reuse proxy `Proceed` semantics.
Declaration attributes use the surface-polymorphic `DeclarationIntercept<R>`
wrapper because one nominal declaration may be called through several valid
surfaces S. The VM selects the ordinary route/Arm once, then creates a
`DeclarationInvocation<R,S,Site,Arm>` carrying that accepted call evidence
plus a repeatable cursor into the declaration's frozen mediation chain.
`proceed()` resumes at the next mediator or effective implementation;
`forward(to:)` remains the explicit fresh-send operation. No second dispatch
kernel or untyped Message path is introduced.

## Documents

| Document | Focus |
|---|---|
| [syntax-and-migration.md](syntax-and-migration.md) | verified syntax, attribute-call Pack arguments, component placement and trailing `deriving` |
| [construction-and-constants.md](construction-and-constants.md) | ordinary construction, constants, and `13s`/`5m` numeric suffix values |
| [staging-and-const.md](staging-and-const.md) | static configuration versus compiler-staged hooks and runtime behavior |
| [verification.md](../../../implementation-spec/architecture-history/attributes/candidate-spec-verification.md) | repository audit evidence, corrections made, implementation gaps |
| [model.md](model.md) | typed values, targets, applicability, authority, logical/physical state |
| [developer-api.md](developer-api.md) | complete proposed Universe-facing attribute author API |
| [lifecycle.md](lifecycle.md) | phase ordering, transactionality, freezing and publication |
| [composition-and-materialization.md](composition-and-materialization.md) | stacking, materialization, artifact identity and hot-path rules |
| [reflection.md](reflection.md) | alignment with MethodDescriptor, Behavior, TypeConstructor, surfaces and structural reflection |
| [layout.md](layout.md) | hidden slots, storage representation and implementation derivation |
| [dynamic.md](dynamic.md) | frozen typed runtime interception |
| [deriving.md](deriving.md) | coordination with nominal trait derivation |
| [case-reactive.md](case-reactive.md) | reactive `@signal`, `@computed`, `@effect` |
| [case-resilience.md](case-resilience.md) | retry, timing, synchronization, breaker and transaction policies |
| [case-representation-and-provision.md](case-representation-and-provision.md) | `@lazy` and config/RPC body provision |
| [case-metadata-registration.md](case-metadata-registration.md) | ORM/serialization metadata and HTTP/CLI/test/event registration |

## Capability separation

The compiler-recognized protocols are deliberately narrow:

```text
Attribute
    attachment + passive metadata

LayoutDerive
    hidden/physical representation only

ImplementationDerive
    implementation of existing declarations only

DynamicBehavior / DynamicClassBehavior
    frozen typed runtime mediation only

RegistrationDerive
    typed framework registration only
```

An attribute may implement several protocols. For example `@signal`
explicitly conforms to `Attribute` and also implements layout and
implementation derivation; `@effect` adds layout and dynamic behavior;
`@column` implements only `Attribute`.

The privileged protocols are not supertraits of `Attribute`. Attachment
eligibility and each privileged capability are separate evidence, avoiding
redundant implied parent conformances for multi-capability attributes.

## Core invariants

| ID | Rule |
|---|---|
| ATTR-TYPED-VALUE | every applied user attribute is type-checked as a value whose type conforms to `Attribute` |
| ATTR-ARGS-CALL-PACK | `@name(...)` uses the ordinary Telos call-argument Pack grammar, including labels and normal line breaking |
| ATTR-SUFFIX-ORDINARY | binding-backed numeric suffixes retain ordinary lexical resolution and call semantics inside attributes |
| ATTR-STATIC-CONFIG | privileged/publication-affecting attribute values, and metadata consumed by static derivation, are statically reduced |
| ATTR-NO-ARBITRARY-MEMBERS | attributes cannot create selectors, route arms, methods, properties, components, associated types or trait conformances |
| ATTR-EXISTING-TARGET | implementation/dynamic/registration products refer to canonical existing nominal declaration targets |
| ATTR-CONTRACT-PRESERVED | an attribute cannot change the callable contract of its target |
| ATTR-LAYOUT-HIDDEN | hidden layout state is not ordinary source-visible semantic state |
| ATTR-DATA-STATE-CLOSED | data layout preserves component-complete allocation-identity-free semantics |
| ATTR-DERIVING-AUTHORITY | nominal derived conformance belongs only to an independently authorized derivation |
| ATTR-DERIVING-TRAILING | `deriving` is only a trailing clause after the declaration body; there is no header position |
| ATTR-DERIVATION-SET | a `deriving (...)` clause is an unordered duplicate-free request set |
| ATTR-DERIVING-EXPLICIT | Eq and Hash conformances are derived only on explicit request; Hash never implies Eq |
| ATTR-COMPONENT-SYMMETRY | tuple and record data components accept and retain the same `attribute*` prefix |
| ATTR-FROZEN-INSTALLATION | layout, implementation, registration and mediation topology are immutable after publication |
| ATTR-RUNTIME-STATE | installed runtime behavior may maintain ordinary mutable state where its target permits it |
| ATTR-ATOMIC-PUBLICATION | all declaration attribute effects commit atomically or none publish |
| ATTR-DECL-SURFACE-SEPARATE | declaration installation targets nominal declarations; runtime caller surface S remains per-call evidence |
| ATTR-NO-ERASURE | typed mediation does not erase a normal typed call merely to implement an attribute |

## Alignment with accepted specification owners

| Concern | Accepted/current owner this proposal must preserve |
|---|---|
| type and reified identity | [Type values](../../lang/typing/type-values.md) and [runtime typing reflection](../../lang/reflection/runtime-typing.md) |
| callable descriptors and executable acquisition | [Callable reflection](../../lang/dispatch/callable-reflection.md) |
| surfaces, routes and interception | [Dispatch](../../lang/dispatch/README.md) |
| Product/Sum structure | [Structural reflection](../../lang/reflection/structural.md) |
| declaration modifiers/origin | [Source declarations](../../lang/objects/source-declarations.md) |
| static values/calls/materialization | [Static evaluation](../../lang/typing/static-evaluation.md) |
| numeric suffix call sugar | ordinary lexical/name/call semantics; attributes add no suffix-specific lookup or evaluator |

The detailed reflection integration is specified in [reflection.md](reflection.md).

## Non-goals

This proposal does not add runtime class reopening, post-publication attribute
attachment, arbitrary AST macros, selector synthesis, implicit structural trait
conformance, or a second dispatch system. Third-party runtime wrapping of an
already-published object remains a proxy/capability problem.
