# Telos Type Algebra Registry — `type.type-value`

> **Registry migration:** stable law identifiers are retained. Current owning language specifications control any conflicts; this relocation is not a compiler-conformance result.

**Status:** Normative specification  
**Registry family:** `type.type-value`  
**Identifier range used here:** `T1080–T1095`

## Purpose

This file defines the laws of reified type values and the membership kernel
([TDR-0096](../../../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md),
[TDR-0097](../../../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md),
[TDR-0103](../../../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md),
[TDR-0101](../../../../decisions/accepted/0101-classifiers-are-proper-types.md)).
The surface and protocol are specified by [Type Values](../type-values.md). The `is`
operator is specified by [Type Tests](../type-tests.md).

## Domain and notation

```telos
reify(e)            // the runtime value of static entity e
denote(t)           // the proper type a runtime type value t denotes
TypeForm<k>         // reified type-level entities of kind k
SubtypeOf<B>        // reified proper types whose denotation is <: B
TestOf<B>         // those that also carry complete runtime membership evidence
Narrow<B>         // trait capability; not a proper type or lattice constructor
Meta<C>             // class objects k with instances(k) <: C
instances(k)        // the proper type of instances of class object k's class and its subclasses
classifier(e)       // the canonical classifier of static entity e
admits(t, v)        // the result of t.admits(v)
asTest(t)         // the result of t.asTest
apply(t, As)        // the result of t.apply(*As)
kernel(v, T)        // the membership kernel's answer for v ∈ T
```

`classifier`, `Kind`, and the bound references are defined in [Type-Level and Static Domains](../type-level-domains.md).

## Laws

```telos
@id(T1080)
@name(type.type-value.carrier)
ReifiedEntityInhabitsClassifier<e, T> {
    if classifier(e) == T {
        reify(e) : T
    }
}

@id(T1081)
@name(type.type-value.denotation)
ReifiedTypeDenotesItself<A> {
    if kind(A) == Type {
        denote(reify(A)) == A
    }
}

@id(T1082)
@name(type.type-value.identity)
RuntimeTypeIdentityIsSemanticIdentity<A, B> {
    if kind(A) == Type and kind(B) == Type {
        runtimeEqual(reify(A), reify(B)) iff A == B
    }
}

@id(T1083)
@name(type.type-value.subtype-of.covariant)
SubtypeOfCovariant<A, B> {
    if A <: B {
        SubtypeOf<A> <: SubtypeOf<B>
    }
}

@id(T1084)
@name(type.type-value.subtype-of.top)
SubtypeOfAnyIsType {
    SubtypeOf<Any> == Type
}

@id(T1085)
@name(type.type-value.testable.subtype-of)
TestableRefinesSubtypeOf<B> {
    TestOf<B> <: SubtypeOf<B>
}

@id(T1086)
@name(type.type-value.meta)
ClassObjectsAreTestableTypeValues<C> {
    Meta<C> <: TestOf<C>
}

@id(T1087)
@name(type.type-value.closed)
RuntimeTypeValuesAreClosed<t> {
    if runtimeValue(t) and t : AnyForm {
        closedForm(denote(t))
    }
}

@id(T1088)
@name(type.type-value.dynamic-not-type)
DynamicBoundaryIsNotAType {
    not (reify(Boundary::Dynamic) : AnyForm)
}

@id(T1089)
@name(type.type-value.kernel.sound)
KernelIsSemanticMembership<v, T> {
    kernel(v, T) iff v ∈ T
}

@id(T1090)
@name(type.type-value.admits)
AdmitsIsKernelMembership<t, v, B> {
    if t : TestOf<B> {
        admits(t, v) == kernel(v, denote(t))
    }
}

@id(T1091)
@name(type.type-value.runtime-rhs-refinement)
RuntimeRightSideRefines<t, v, A, B> {
    if t : TestOf<B> and v : A and kernel(v, denote(t)) {
        v : A & B
    }
}

@id(T1092)
@name(type.type-value.class-object-instances)
ClassObjectDenotesInstances<k> {
    if classObject(k) {
        denote(k) == instances(k)
        kind(instances(k)) == Type
    }
}

@id(T1093)
@name(type.type-value.testable.bound)
TestablePreservesBound<t, u, B> {
    if t : SubtypeOf<B> and asTest(t) == Some(u) {
        u : TestOf<B>
    }
}

@id(T1094)
@name(type.type-value.apply.result)
ApplyResultClassifier<t, P, R, *As> {
    if t : TypeForm<Arrow(P, R)> and fitsAll(As, P) {
        apply(t, As) : substitute(R, As)
    }
}

@id(T1095)
@name(type.type-value.testable.type-test-conformance)
TestableConformsToTypeTest<B> {
    // Deferred historical obligation; not an active law.
    TestOf<B> |= Narrow<B>
}
```

## Law notes

### T1080 — `ReifiedEntityInhabitsClassifier`

Reification respects classifiers: a proper type reifies to a value of `Type`, a type function
of kind `k` to a value of `TypeForm<k>`, and a static value of classifier `T` to a value of
`T` (DOM-REIFY).

**Kind:** Cross-subsystem coherence invariant  
**Depends on:** T0061–T0063

### T1081–T1082 — Denotation and identity

A reified proper type denotes exactly that type, and runtime equality of type values is
semantic type identity, whatever the representation (class object, interned immediate, or
overlay descriptor). Object identity of descriptors is not semantic identity (T1050–T1078).

**Kind:** Cross-subsystem coherence invariants  
**Depends on:** T0001–T0003, T0257, T1080

### T1083–T1086 — The type-value lattice

`SubtypeOf` is covariant, `SubtypeOf<Any>` is `Type`, `TestOf<B>` refines `SubtypeOf<B>`,
and by the parallel metaclass rule every class object below `C`, generic or not, is a testable
type value of `C` (DOM-META).

**Kind:** Semantic laws  
**Depends on:** T0100–T0106, T0200–T0205, T0750–T0766, T1081

### T1087 — `RuntimeTypeValuesAreClosed`

A runtime type value never contains a generic parameter, an unresolved projection, or
`Self`.

**Kind:** Representation invariant  
**Depends on:** T1080

### T1088 — `DynamicBoundaryIsNotAType`

`Dynamic` is the canonical boundary term `Boundary::Dynamic`. It is not a reified
type-level entity, so it can never be the right side of a runtime `is`.

**Kind:** Well-formedness invariant  
**Depends on:** T1080

### T1089–T1091 — The membership kernel

The kernel decides semantic membership. `admits` is kernel membership. A runtime `is`
whose right side has static type `TestOf<B>` refines a subject of type `A` to `A & B` in
its positive branch. Every
membership surface (`is`, type patterns, `catch` handler matching, `admits`, reflective
`matches`, and static `is`) uses this one relation (TT-KERNEL).

**Kind:** Cross-subsystem coherence invariants  
**Depends on:** T0100–T0106, T1050–T1078, T1085, T1086

### T1092 — `ClassObjectDenotesInstances`

A class object denotes the proper type of the instances of its class and subclasses. For a
generic origin this is the union of all its applications, and the generic constructor is a
separate type-level entity whose value is not the class object.

**Kind:** Semantic law  
**Depends on:** T0050, T1081, T1086

### T1093 — `TestablePreservesBound`

Making a `SubtypeOf<B>` value testable keeps its bound: the result is a `TestOf<B>`.

**Kind:** Semantic law  
**Depends on:** T1083, T1085

### T1094 — `ApplyResultClassifier`

Applying an arrow-kinded type value returns a value of the arrow's result classifier after
bound-level substitution: a type value for a type constructor, and an ordinary value (for
example a `Bool`) for a value-returning type function.

**Kind:** Cross-subsystem coherence invariant  
**Depends on:** T0069, T1080

### T1095 — `TestableConformsToTypeTest`

Narrow<B> is a trait capability, not a proper type or a type-lattice constructor.
T1095 is a deferred historical obligation; the ID is reserved for traceability,
not evidence of a blanket conformance. The current type-form specification
requires actual witness evidence and the same canonical membership relation.

**Kind:** Deferred, not an active conformance invariant

**Depends on:** T1085, TT-ONE-MEMBERSHIP-KERNEL

## Explicitly deferred laws

- runtime membership for applied generics without retained specialization evidence
- `reified` binder witnesses
- variance of `TypeForm<K>` beyond invariance in `K`
