# Attributes for Telos NEXT

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

This subtree specifies the proposed typed attribute model requested for the next language revision. It is intentionally staged under `docs/spec/next/` while the accepted owners under `docs/spec/lang/` remain authoritative. Adoption requires promotion or explicit amendment of the overlapping accepted owners.

## Purpose

Telos attributes provide Python-like and framework-like dynamism without allowing a library to mutate the type system after the compiler has made promises about a declaration. The design therefore separates five powers:

| Power | What an attribute may do | What it may not do |
|---|---|---|
| metadata | attach a typed immutable value | change layout or behavior |
| layout | reserve hidden physical state or select a storage representation | create semantic components or public members |
| implementation | transform or provide the body of an already-declared callable | manufacture a selector, route, or method declaration |
| dynamic behavior | install typed interception for an already-declared callable or an existing class surface | widen the surface or rewrite its callable contract |
| registration | emit immutable framework registration records referring to existing declarations | create dispatch entries |

The central rule is:

> **ATTR-NO-ARBITRARY-MEMBERS.** An attribute never creates an arbitrary callable declaration. A callable whose implementation or runtime behavior is controlled by an attribute must already exist as a canonical declaration, or must be a compiler-owned declaration created by an independently authorized language derivation.

That rule connects attributes directly to Telos's type-safe dispatch and derivation work. The compiler knows every selector, route arm, generic binder, argument pack, result, effect/raise contract, visibility, owner, finality fact, and trait-conformance obligation before attribute implementation or interception is committed.

## Naming

User-facing attribute names are lowercase and resolve directly to ordinary Telos attribute values:

```telos
data signal()
impl Attribute for signal {}

data retry(maximum: Int)
impl Attribute for retry {}

class Cart {
  @signal
  mut quantity: Int = 1

  @retry(maximum: 3)
  synchronize() -> Void { ... }
}
```

There is no `Attribute` suffix convention and no compiler-only lowercase namespace in this proposal. Compiler-owned protocols and capability types keep ordinary type naming (`Attribute`, `LayoutDerive`, `LayoutContext`, `DynamicBehavior`, and so on); the lowercase rule applies to source-facing attribute values.

## Documents

| Document | Ownership |
|---|---|
| [model.md](model.md) | attachment, targets, phase model, static attribute values, authority boundaries |
| [developer-api.md](developer-api.md) | complete proposed Universe-facing typed API for authoring attributes |
| [lifecycle.md](lifecycle.md) | elaboration order, transactionality, stacking, freezing, inheritance and publication |
| [layout.md](layout.md) | hidden slots, storage adapters, implementation transforms and body provision |
| [dynamic.md](dynamic.md) | typed pre-publication interception and runtime behavior |
| [deriving.md](deriving.md) | coordination with `deriving Eq, Hash`, other derivations and nominal conformance |
| [case-reactive.md](case-reactive.md) | `@signal`, `@computed`, `@effect` reactive library |
| [case-resilience.md](case-resilience.md) | `@retry`, `@timed`, `@synchronized`, `@circuitBreaker`, `@transaction` |
| [case-representation-and-provision.md](case-representation-and-provision.md) | `@lazy`, `@weak`, `@atomic`, `@bits`, `@config`, `@rpc` |
| [case-metadata-registration.md](case-metadata-registration.md) | ORM/serialization metadata, HTTP/CLI/test/event registration |

## Relationship to accepted specifications

This proposal is intentionally built on the accepted NEXT model instead of reviving the older decorator metaobject APIs.

- Typed call and route evidence comes from `docs/spec/lang/dispatch/`.
- Runtime interception reuses `Invocation<S, Site, Arm>` and `Intercept<S>` from `docs/spec/lang/dispatch/interception.md`.
- Attributes do not redefine selector identity or route-set admission.
- Traits remain nominal evidence under `docs/spec/lang/objects/traits.md`.
- `Eq` and `Hash` remain the capabilities defined by `docs/spec/lang/traits/equality.md` and `hashing.md`.
- Accepted derivation remains owned by `docs/spec/lang/traits/derivation.md`; this proposal only defines attribute coordination rules.
- Data components remain the complete semantic state of a `data` value. Attribute-owned physical storage never becomes an extra data component.

## Design summary

An attribute application is a statically elaborated typed value. Ordinary trait conformance determines which compiler protocol, if any, the value participates in. The protocol supplies no magical source syntax: it merely gives the compiler a typed hook to invoke during declaration formation.

```telos
data logged()
impl Attribute for logged {}

impl<S, C> DynamicBehavior<S, C> for logged
  where C |= ArmOf<S>
{
  bind(
    _ target: CallableTarget<S, C>,
    _ context: DynamicContext<S, C>,
  ) -> DynamicPlan<S, C> {
    context.intercept(self)
  }
}
```

The attribute configuration is fixed before publication. Runtime code may be highly dynamic: it may consult clocks, feature flags, dependency trackers, services, registries, retry state, transaction state, or receiver-local hidden storage. What remains static is the **contract and installation topology**.

## Core invariants

| ID | Rule |
|---|---|
| ATTR-TYPED-VALUE | every applied attribute is a typed value whose type conforms to `Attribute` |
| ATTR-STATIC-CONFIG | attribute construction and any value that changes layout/installation is statically determined during declaration elaboration |
| ATTR-NO-ARBITRARY-MEMBERS | attributes cannot create selectors, route arms, methods, getters, setters, components, associated types or trait conformances |
| ATTR-EXISTING-TARGET | implementation transforms and dynamic behavior refer to canonical existing callable targets |
| ATTR-CONTRACT-PRESERVED | attribute implementation/runtime mediation preserves the target's exact callable contract |
| ATTR-LAYOUT-HIDDEN | reserved layout state is not a semantic field/component/member and is absent from the declared surface |
| ATTR-DATA-STATE-CLOSED | data attributes cannot add semantic or identity-sensitive per-value state beyond declared components |
| ATTR-DERIVING-AUTHORITY | only an explicit/independently authorized `deriving` rule creates derived nominal conformance |
| ATTR-FROZEN-INSTALLATION | attribute configuration, layout plan, provided implementations, wrapper chain and interception topology are immutable after publication |
| ATTR-RUNTIME-STATE | runtime state owned by an installed behavior may mutate according to its ordinary type semantics |
| ATTR-ATOMIC-PUBLICATION | declaration formation commits all attribute products atomically or publishes none of them |
| ATTR-NO-ERASURE | typed attribute mediation does not route ordinary typed calls through an untyped Message/dNU path |

## Non-goals

This proposal does not add runtime class reopening, post-publication decorator attachment, user-defined selector synthesis, macro AST rewriting, arbitrary compiler plugins, new syntax for attribute declarations, or an alternate trait system. Proxies remain the mechanism for third-party per-object wrapping when the original declaration is not owned by the author.
