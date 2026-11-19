# Attributes for Telos NEXT

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-19.

This subtree specifies a typed attribute model for Telos. It is intentionally
staged under `docs/spec/next/`: accepted owners under `docs/spec/lang/`
remain authoritative until this proposal is promoted or those owners are
explicitly amended.

The revision in this subtree has been checked against the current `next`
parser, Universe source surface, trait/conformance syntax, argument/Pack model,
and the accepted typed-dispatch/interception specifications.

## Design goal

Attributes should provide the ergonomics normally associated with dynamic
languages and annotation-heavy frameworks without turning a checked Telos
declaration into a mutable runtime method dictionary.

An attribute may participate in five orthogonal capabilities:

| Capability | May do | May not do |
|---|---|---|
| metadata | attach a typed static value | change layout or behavior |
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

A compiler-owned derivation such as `deriving Init`, `deriving(Eq, Hash)`,
or another separately specified derivation may create its own authorized
semantic products. That authority belongs to the derivation, not to an
attribute.

## Current source syntax retained

The proposal uses the current `@name(...)` syntax. Current Telos parses:

```telos
@signal
@retry(3)
@route(httpVerb.Get, "/users/:id")
```

Current attribute argument lists are positional expression lists. This is
important: spellings such as `@retry(maximum: 3)` are **not current syntax**.
Rich **privileged** configuration can be passed as one statically reducible ordinary expression:

```telos
data retryOptions(
  maximum: Int,
  backoff: Backoff,
)

data retry(_ options: retryOptions)
impl Attribute for retry {}

@retry(retryOptions(maximum: 3, backoff: Backoff.exponential))
```

The labels in `retryOptions(...)` belong to an ordinary call expression,
which already supports labeled arguments. The outer attribute argument remains
one positional expression.

One placement completion is required for data products: component-level
attributes must be retained symmetrically for tuple-shaped and record-shaped
data. Current parsing is incomplete there; [syntax-and-migration.md](syntax-and-migration.md)
states that gap explicitly.

Lowercase nominal identifiers are accepted by the current declaration parser,
so source-facing attribute types may be named `signal`, `retry`,
`computed`, and so on. This proposal deliberately uses that convention.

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
- `Invocation<S, Site, Arm>`
- live/repeatable `Proceed`

Proxy `Intercept<S>` remains the precedent for handler typing. Declaration
attributes use the surface-polymorphic `DeclarationIntercept<R>` wrapper
specified here because one nominal declaration may be called through several
valid surfaces S. Its runtime frame contains the accepted
`Invocation<S,Site,Arm>`; no second dispatch kernel or untyped Message path is
introduced.

## Documents

| Document | Focus |
|---|---|
| [syntax-and-migration.md](syntax-and-migration.md) | verified current syntax, proposed semantic extensions, migration boundaries |
| [verification.md](verification.md) | repository audit evidence, corrections made, implementation gaps |
| [model.md](model.md) | typed values, targets, applicability, authority, logical/physical state |
| [developer-api.md](developer-api.md) | complete proposed Universe-facing attribute author API |
| [lifecycle.md](lifecycle.md) | phase ordering, composition, transactionality, freezing and publication |
| [layout.md](layout.md) | hidden slots, storage representation and implementation derivation |
| [dynamic.md](dynamic.md) | frozen typed runtime interception |
| [deriving.md](deriving.md) | coordination with nominal trait derivation |
| [case-reactive.md](case-reactive.md) | reactive `@signal`, `@computed`, `@effect` |
| [case-resilience.md](case-resilience.md) | retry, timing, synchronization, breaker and transaction policies |
| [case-representation-and-provision.md](case-representation-and-provision.md) | lazy/weak/atomic/bits and config/RPC body provision |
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
| ATTR-ARGS-POSITIONAL | `@name(...)` uses the current positional-only attribute argument grammar |
| ATTR-STATIC-CONFIG | privileged/publication-affecting attribute values, and metadata consumed by static derivation, are statically reduced |
| ATTR-NO-ARBITRARY-MEMBERS | attributes cannot create selectors, route arms, methods, properties, components, associated types or trait conformances |
| ATTR-EXISTING-TARGET | implementation/dynamic/registration products refer to canonical existing nominal declaration targets |
| ATTR-CONTRACT-PRESERVED | an attribute cannot change the callable contract of its target |
| ATTR-LAYOUT-HIDDEN | hidden layout state is not ordinary source-visible semantic state |
| ATTR-DATA-STATE-CLOSED | data layout preserves component-complete allocation-identity-free semantics |
| ATTR-DERIVING-AUTHORITY | nominal derived conformance belongs only to an independently authorized derivation |
| ATTR-FROZEN-INSTALLATION | layout, implementation, registration and mediation topology are immutable after publication |
| ATTR-RUNTIME-STATE | installed runtime behavior may maintain ordinary mutable state where its target permits it |
| ATTR-ATOMIC-PUBLICATION | all declaration attribute effects commit atomically or none publish |
| ATTR-DECL-SURFACE-SEPARATE | declaration installation targets nominal declarations; runtime caller surface S remains per-call evidence |
| ATTR-NO-ERASURE | typed mediation does not erase a normal typed call merely to implement an attribute |

## Non-goals

This proposal does not add runtime class reopening, post-publication attribute
attachment, arbitrary AST macros, selector synthesis, implicit structural trait
conformance, or a second dispatch system. Third-party runtime wrapping of an
already-published object remains a proxy/capability problem.
