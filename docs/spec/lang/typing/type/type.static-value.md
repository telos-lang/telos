# Telos Type Algebra Registry — `type.static-value`

> **Registry migration:** stable law identifiers are retained. Current owning language specifications control any conflicts; this relocation is not a compiler-conformance result.

**Status:** Normative foundational specification  
**Registry family:** `type.static-value`  
**Identifier range used here:** `T0250–T0264`

## Purpose

This file defines the static-value universe used by exact types, static generic arguments, type-level computation, static `data` values, and `const` calls ([TDR-0098](../../../../decisions/accepted/0098-static-data-is-decided-per-value.md), [TDR-0100](../../../../decisions/accepted/0100-const-is-the-static-call-contract.md)).

A runtime value does not automatically become a type-level value. `staticValue(v)` means the compiler can represent `v` with stable semantic identity during type checking. A static value is classified by the proper type it inhabits (its classifier); that proper type is not a kind. This gives Telos a coherent bridge between value-level domains and type-level computation without using arbitrary runtime equality as type identity.

## Laws

```telos
@id(T0250)
@name(type.static-value.equivalence.reflexive)
StaticEquivalenceReflexive<v> {
    if staticValue(v) {
        staticEquivalent(v, v)
    }
}

@id(T0251)
@name(type.static-value.equivalence.symmetric)
StaticEquivalenceSymmetric<a, b> {
    if staticEquivalent(a, b) {
        staticEquivalent(b, a)
    }
}

@id(T0252)
@name(type.static-value.equivalence.transitive)
StaticEquivalenceTransitive<a, b, c> {
    if staticEquivalent(a, b) and staticEquivalent(b, c) {
        staticEquivalent(a, c)
    }
}

@id(T0253)
@name(type.static-value.domain)
StaticValueDomain<v, A> {
    if staticValue(v) and canonicalType(v) == A {
        classifier(v) == A
    }
}

@id(T0254)
@name(type.static-value.domain-compatible-equivalence)
StaticEquivalenceDomainCompatible<a, b> {
    if staticEquivalent(a, b) {
        classifier(a) == classifier(b)
    }
}

@id(T0255)
@name(type.static-value.types)
TypesAreStaticValues<A> {
    if kind(A) == Type {
        staticValue(A)
    }
}

@id(T0256)
@name(type.static-value.substitution)
StaticValueSubstitution<F, a, b> {
    if staticEquivalent(a, b)
        and wellFormed(F<a>)
        and wellFormed(F<b>)
    {
        F<a> == F<b>
    }
}


@id(T0257)
@name(type.static-value.type-identity)
StaticTypeEquivalenceMatchesTypeIdentity<A, B> {
    if kind(A) == Type and kind(B) == Type {
        staticEquivalent(A, B) iff A == B
    }
}

@id(T0258)
@name(type.static-value.runtime-equality.not-authority)
RuntimeEqualityDoesNotDefineStaticIdentity<a, b> {
    runtimeEqual(a, b) doesNotImply staticEquivalent(a, b)
}

@id(T0259)
@name(type.static-value.no-implicit-promotion)
RuntimeValueNotImplicitlyStatic<v> {
    runtimeValue(v) doesNotImply staticValue(v)
}

@id(T0260)
@name(type.static-value.data.canonical-construction)
StaticDataConstruction<D, C, ***As> {
    if staticEligibleConstructor(D::C) and staticValues(***As) {
        staticValue(D::C(***As))
    }
}

@id(T0261)
@name(type.static-value.no-identity)
IdentityBearingValuesAreNotStatic<v> {
    if identityBearing(v) {
        not staticValue(v)
    }
}

@id(T0262)
@name(type.static-value.const-agreement)
ConstCallAgreement<f, ***As, v> {
    if constCall(f, ***As) and staticResult(f, ***As) == v {
        staticEquivalent(runtimeResult(f, ***As), v)
    }
}

@id(T0263)
@name(type.static-value.const-determinism)
ConstCallHistoryIndependent<f, ***As, h1, h2> {
    staticOutcome(f, ***As, h1) == staticOutcome(f, ***As, h2)
}

@id(T0264)
@name(type.static-value.residual-call-identity)
ResidualCallIdentity<f, ***As, ***Bs> {
    if staticEquivalent(***As, ***Bs) {
        residualCall(f, ***As) == residualCall(f, ***Bs)
    }
}
```

## Notes

### Static equivalence

`staticEquivalent` is the identity relation used for compile-time values. It is an equivalence relation and is kind-compatible. It is deliberately distinct from an overloadable runtime `==` operation.

### Static domains

A static value `v` built at proper type `A` is classified by `A`. Thus a static integer is classified by `Int`, `true` by `Bool`, and `Direction::North` by `Direction`. Acceptance by a wider classifier is membership: `42` fits `Number` because `42 ∈ Number`.

### Types as static values

Proper types are themselves static values of kind `Type`. This is the ordinary type-level universe and does not imply that every runtime value is statically reifiable.

### Type identity bridge

Proper types are static values of kind `Type`, and their static equivalence is exactly semantic type identity. This lets generic substitution use one static-value equivalence relation across type and non-type static arguments without weakening type identity.

### Static data (T0260–T0261)

A data construction is a static value exactly when its constructor is static-eligible (the canonical compiler-derived constructor, or a user constructor whose body is static-eligible) and every argument is static. Identity-bearing values (class instances, mutable collections, closures that escape) are never static values, so a class type has no static inhabitants.

### `const` calls (T0262–T0264)

A `const` call that reduces statically to `v` returns a value static-equivalent to `v` when run at runtime (CONST-AGREEMENT). Static outcomes do not depend on memoization, cache state, or evaluation history (budget accounting included). A call that cannot reduce in a type position is an opaque residual identified by its callee and canonical arguments. See [Static Evaluation](../static-evaluation.md).

## Identity-bearing declared objects

The canonical instance introduced by a source [`object`
declaration](../../objects/object-declarations.md) is identity-bearing and is
not a static value under the current static-value universe. Canonical
declaration cardinality does not make runtime allocation identity portable or
compile-time semantic identity.

Consequently, under the current rules:

```text
singletonObject(O, C)  does not imply  staticValue(O)
singletonObject(O, C)  does not imply  wellFormed(exact(O))
```

Any future declaration-backed exact-object feature must explicitly amend both
this specification and [`type.exact`](type.exact.md); it cannot arise merely
from the fact that `C` has one inhabitant.

## Explicitly deferred laws

- serialization/reification requirements for static values
- which runtime constants are promoted automatically (none, under T0259)
- floating-point static identity details
- compile-time object identity
- singleton-kind surface syntax
