# Telos Type Algebra Registry — `type.data`

> **Registry migration:** stable law identifiers are retained. Current owning language specifications control any conflicts; this relocation is not a compiler-conformance result.

**Status:** Normative specification  
**Registry family:** `type.data`  
**Identifier range used here:** `T0850–T0875`

## Purpose

This file defines the semantic laws of Telos `data` declarations.

`data` introduces value domains with nominal type identity and one or more constructors/variants. A data value is a **static value** when it is built statically from a static-eligible constructor with static arguments; the same declaration serves runtime and static code ([TDR-0098](../../../../decisions/accepted/0098-static-data-is-decided-per-value.md)). Its static-value laws are T0864–T0875. An exact case type is distinct from a static case value. The singleton type of a static value is `exact(value)`. Case-type identity and qualification are governed by the current sum specification. Laws T0852–T0863 concerning variants or case decomposition apply to sum-shaped declarations, not arbitrary product data.

This specification focuses on constructor identity, variant membership, closed-domain decomposition, constructor disjointness, and generic specialization consistency.

## Domain and notation

Conceptually:

```telos
data Option<T> {
    None
    Some(T)
}

data Direction {
    North
    East
    South
    West
}

const heading = Direction::North        // a static value classified by Direction
```

Notation used below:

- `D::V` denotes a variant/constructor associated with data domain `D`.
- For runtime `data`, `caseType(D::V)` denotes the variant type corresponding to a runtime constructor case.
- A statically built case is a static value classified by `D`; `exact(D::V)` denotes its singleton proper type when needed.
- `closed(D)` means the domain is statically closed.
- `variants(D)` denotes the declared case set.

## Laws

```telos
@id(T0850)
@name(type.data.kind)
DataTypeKind<D> {
    kind(D) == Type
}

@id(T0851)
@name(type.data.nominal.identity)
DataNominalIdentity<D1, D2> {
    if decl(D1) != decl(D2) {
        D1 != D2
    }
}

@id(T0852)
@name(type.data.variant.member)
DataVariantSubtype<D, V> {
    if V in variants(D) {
        caseType(D::V) <: D
    }
}

@id(T0853)
@name(type.data.variant.distinct)
DistinctDataVariants<D, V1, V2> {
    if V1 != V2 {
        caseType(D::V1) != caseType(D::V2)
    }
}

@id(T0854)
@name(type.data.variant.disjoint)
DistinctDataVariantsDisjoint<D, V1, V2> {
    if V1 != V2 {
        caseType(D::V1) & caseType(D::V2) == Never
    }
}

@id(T0855)
@name(type.data.closed)
DataDomainClosed<D> {
    if declarationClosed(D) {
        closed(D)
    }
}

@id(T0856)
@name(type.data.closed.decomposition)
ClosedDataDecomposition<D> {
    if closed(D) {
        D == union(caseTypes(variants(D)))
    }
}

@id(T0857)
@name(type.data.closed.exhaustive)
ClosedDataCasesExhaustive<D, v> {
    if closed(D) and v : D {
        exists V in variants(D) where v : caseType(D::V)
    }
}

@id(T0858)
@name(type.data.constructor.result)
DataConstructorResult<D, V, ***As> {
    if constructor(D::V, ***As) {
        D::V(***As) : D
    }
}

@id(T0859)
@name(type.data.constructor.case-membership)
DataConstructorCaseMembership<D, V, ***As> {
    if constructor(D::V, ***As) {
        D::V(***As) : caseType(D::V)
    }
}

@id(T0860)
@name(type.data.constructor.tag-stable)
DataConstructorTagStable<D, V, ***As> {
    tag(D::V(***As)) == V
}

@id(T0861)
@name(type.data.generic.specialization)
GenericDataSpecialization<D, A, B> {
    if not staticEquivalent(A, B) {
        D<A> != D<B>
    }
}

@id(T0862)
@name(type.data.generic.variant-specialization)
GenericVariantSpecialization<D, V, A, B> {
    if not staticEquivalent(A, B) {
        caseType(D<A>::V) != caseType(D<B>::V)
    }
}

@id(T0863)
@name(type.data.generic.constructor-result)
GenericDataConstructorResult<D, V, A, x> {
    if x : A and constructor(D<A>::V, x) {
        D<A>::V(x) : D<A>
    }
}

@id(T0864)
@name(type.data.static.domain)
StaticDataValueDomain<D, v> {
    if staticValue(v) and v : D {
        classifier(v) == D
    }
}

@id(T0865)
@name(type.data.static.closed-constructors)
DataConstructorFamilyClosed<D> {
    closedConstructorFamily(D)
}

@id(T0866)
@name(type.data.static.nullary-variant)
NullaryVariantIsStatic<D, V> {
    if V in nullaryVariants(D) {
        staticValue(D::V)
        classifier(D::V) == D
    }
}

@id(T0867)
@name(type.data.static.variant.exact-subtype)
NullaryVariantExactSubtype<D, V> {
    if V in nullaryVariants(D) {
        exact(D::V) <: D
    }
}

@id(T0868)
@name(type.data.static.variant.distinct)
NullaryVariantsDistinct<D, V1, V2> {
    if V1 != V2 {
        not staticEquivalent(D::V1, D::V2)
    }
}

@id(T0869)
@name(type.data.static.constructor-not-type-function)
DataConstructorIsNotATypeFunction<D, V> {
    not typeLevel(D::V)
}

@id(T0870)
@name(type.data.static.constructor-application)
StaticConstructorApplication<D, V, a, A> {
    if parameterType(D::V) == A
        and staticEligibleConstructor(D::V)
        and staticValue(a)
        and a : A
    {
        staticValue(D::V(a))
        classifier(D::V(a)) == D
    }
}

@id(T0871)
@name(type.data.static.constructor-application-identity)
StaticConstructorApplicationIdentity<D, V, a, b> {
    if staticEquivalent(a, b) {
        staticEquivalent(D::V(a), D::V(b))
    }
}

@id(T0872)
@name(type.data.static.constructor-injective)
StaticConstructorInjective<D, V, a, b> {
    if transparentConstructor(D::V)
        and staticEquivalent(D::V(a), D::V(b))
    {
        staticEquivalent(a, b)
    }
}

@id(T0873)
@name(type.data.static.exhaustive)
StaticDataExhaustive<D, x> {
    if staticValue(x) and x : D {
        exists V in constructors(D) where constructedBy(x, D::V)
    }
}

@id(T0874)
@name(type.data.static.finite-nullary-decomposition)
FiniteNullaryDataDecomposition<D> {
    if finiteNullaryDomain(D) {
        D == union(exactValues(nullaryVariants(D)))
    }
}

@id(T0875)
@name(type.data.static.runtime-representation)
StaticDataValuesMaterialize<D, v> {
    if staticValue(v) and v : D {
        runtimeRepresentable(v)
    }
}
```

## Law notes

The retired declaration spelling `type data` produces the error
`data.retired-type-data`. Its fix removes the `type` prefix, leaving an ordinary
`data` declaration. Associated declarations follow the same rule.

### T0850 / T0851 — Data identity

A `data` declaration introduces a proper nominal type with declaration-based identity.

**Kind:** Semantic laws  
**Depends on:** T0750–T0754

### T0852–T0854 — Variant relations

Each variant belongs to its parent domain, distinct variants remain distinct, and distinct cases are disjoint.

**Kind:** Semantic data laws  
**Depends on:** T0100–T0104, T0515

### T0855–T0857 — Closed data domains

A closed data domain is exhausted by its declared cases.

**Kind:** Semantic finite-domain laws  
**Depends on:** T0450–T0465

### T0858–T0860 — Runtime constructors

Applying a runtime data constructor produces a value in both the constructor case and the enclosing data type, with a stable variant tag.

**Kind:** Semantic constructor laws  
**Depends on:** T0852

### T0861–T0863 — Generic data specialization

Generic data specializations preserve generic argument identity and constructor result specialization.

**Kind:** Cross-family semantic laws  
**Depends on:** T0800–T0824

### T0864–T0868 — Static data values

A statically built data value is classified by `D`. Every data declaration is closed by its constructor family. A nullary case such as `Direction::North` is a static value classified by `Direction`; it is not a proper type because it occurs at type level, and its singleton type is `exact(Direction::North)`. This is uniform with literals: a static `20` is classified by `Int`.

**Kind:** Semantic static-domain laws  
**Depends on:** `type.kind`, `type.static-value`, and `type.exact`

### T0869–T0872 — Static constructor application

A data constructor is a value-level constructor, not a kinded type function. Applying a static-eligible constructor to static arguments yields a static value classified by `D`. Application respects static equivalence, and transparent constructors are injective. Every data constructor is transparent.

**Kind:** Static constructor laws  
**Depends on:** T0864–T0868, `type.static-value`, and constructor identity laws

### T0873 — `StaticDataExhaustive`

Every static inhabitant of `D` originates from one of its declared constructors. This does **not** imply that the domain is finite; constructors with payloads may induce infinitely many static values.

**Kind:** Static-domain closure law  
**Depends on:** T0865–T0872

### T0874 — `FiniteNullaryDataDecomposition`

Only a finite nullary data domain decomposes directly into a finite union of exact singleton types. Parameterized domains such as `Bound<Int>` are closed by constructors but are not assumed finite.

**Kind:** Cross-family finite-domain law  
**Depends on:** T0864–T0873 and `type.union`

### T0875 — `StaticDataValuesMaterialize`

Every static data value has a runtime representation: it materializes as an ordinary immutable data instance through the materialization path of [Static Evaluation §12](../static-evaluation.md). There are no static-only data domains.

**Kind:** Semantic/runtime boundary law  
**Depends on:** T0850, T0864

## Explicitly deferred laws

- GADT result refinement
- existential constructor arguments
- constructor pattern refinement
- recursive data domains
- representation/layout
- singleton-elision syntax
- whether an individual static case may be used directly as a singleton kind without `exact(...)`
- direct constructor-as-type shorthand
- reflection over constructor metadata
