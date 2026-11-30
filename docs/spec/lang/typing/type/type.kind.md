# Telos Type Algebra Registry — `type.kind`

> **Registry migration:** stable law identifiers are retained. Current owning language specifications control any conflicts; this relocation is not a compiler-conformance result.

**Status:** Normative foundational specification  
**Registry family:** `type.kind`  
**Identifier range used here:** `T0050–T0069`

## Purpose

This file defines the foundational well-kindedness laws of the Telos type system.

Kinds determine which type-level entities may appear where, which arguments may be supplied to type constructors, and which semantic relations are well formed. The subtype solver must never be used as a fallback mechanism for deciding an ill-kinded expression.

Kinds classify type-level entities only. Every static entity is classified by a proper type, its classifier: type-level entities of kind `k` inhabit `TypeForm<k>`, and static values inhabit the proper type they are built at ([TDR-0095](../../../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0101](../../../../decisions/accepted/0101-classifiers-are-proper-types.md), [Type-Level and Static Domains](../type-level-domains.md)). A proper type is not a kind. The tower closes because `Type = TypeForm<Kind::Type>` is itself a proper type of kind `Type`.

## Domain and notation

The conceptual notation used here is:

```telos
kind(X)          // the kind of type-level entity X
classifier(X)    // the canonical classifier of static entity X: TypeForm<kind(X)> or canonicalType(X)
F<A>             // type-level application
K1 -> K2         // constructor kind
***K -> R        // variadic constructor kind
wellFormed(E)    // E is semantically well formed
illFormed(E)     // E must be rejected before semantic solving
```

`A: K` in prose means that `A` has kind `K`. Proper types have kind `Type`. `Arrow`, `Single`, `Positional`, `Kind::Bound`, and `BoundType` refer to the intrinsic declarations of [Type-Level and Static Domains](../type-level-domains.md). `canonicalType(v)` is the canonical proper type a static value is built at (its nominal or structural type, not its exact singleton). `elab(D)` is the classifier a classifier expression elaborates to. `substitute(R, As)` replaces the bound levels of `R` with the arguments `As`.

## Laws

```telos
@id(T0050)
@name(type.kind.unique)
KindUnique<X, K1, K2> {
    if kind(X) == K1 and kind(X) == K2 {
        K1 == K2
    }
}

@id(T0051)
@name(type.kind.type-classifies-proper-types)
TypeKindClassifiesProperTypes<A> {
    if properType(A) {
        kind(A) == Type
        classifier(A) == Type
    }
}

@id(T0052)
@name(type.kind.static-value-domain)
StaticValueClassifierIsCanonicalType<v> {
    if staticValue(v) {
        classifier(v) == canonicalType(v)
    }
}


@id(T0053)
@name(type.kind.identity-preserving)
IdentityPreservesKind<A, B> {
    if A == B {
        kind(A) == kind(B)
    }
}

@id(T0054)
@name(type.kind.application.result)
TypeApplicationResultKind<F, A, K1, K2> {
    if kind(F) == K1 -> K2 and kind(A) == K1 {
        kind(F<A>) == K2
    }
}

@id(T0055)
@name(type.kind.application.argument-required)
TypeApplicationRequiresArgumentKind<F, A, K1, K2> {
    if kind(F) == K1 -> K2 and kind(A) != K1 {
        illFormed(F<A>)
    }
}

@id(T0056)
@name(type.kind.application.partial)
PartialTypeApplicationKind<F, A, K1, K2, K3> {
    if kind(F) == K1 -> K2 -> K3 and kind(A) == K1 {
        kind(F<A>) == K2 -> K3
    }
}

@id(T0057)
@name(type.kind.application.full)
FullTypeApplicationKind<F, A, B, K1, K2, K3> {
    if kind(F) == K1 -> K2 -> K3
        and kind(A) == K1
        and kind(B) == K2
    {
        kind(F<A, B>) == K3
    }
}

@id(T0058)
@name(type.kind.application.variadic)
VariadicTypeApplicationKind<F, ***As, K, R> {
    if kind(F) == ***K -> R and kinds(***As) == ***K {
        kind(F<***As>) == R
    }
}

@id(T0059)
@name(type.kind.identity.compatible-operands)
TypeIdentityRequiresCompatibleKinds<A, B> {
    if wellFormed(A == B) {
        kind(A) == kind(B)
    }
}

@id(T0060)
@name(type.kind.subtype.proper-type-operands)
SubtypeRequiresProperTypeOperands<A, B> {
    if wellFormed(A <: B) {
        kind(A) == Type
        kind(B) == Type
    }
}

@id(T0061)
@name(type.kind.domain.unique)
ClassifierUnique<X, T1, T2> {
    if classifier(X) == T1 and classifier(X) == T2 {
        T1 == T2
    }
}

@id(T0062)
@name(type.kind.type-form-classifier)
TypeFormClassifierIsExactKind<a, k> {
    a ⦂ TypeForm<k> iff (typeLevel(a) and kind(a) == k)
}

@id(T0063)
@name(type.kind.type-of-type)
TypeIsAProperType {
    kind(Type) == Type
    classifier(Type) == Type
}

@id(T0064)
@name(type.kind.application.value-parameter)
ValueParameterApplicationClassifier<F, a, A, R> {
    if kind(F) == Arrow([Single A], R)
        and staticValue(a)
        and a : A
    {
        classifier(F<a>) == R
    }
}

@id(T0065)
@name(type.kind.no-subkinding)
KindArgumentsRequireCanonicalEquality<F, A, K1, R> {
    if kind(F) == Arrow([Single TypeForm<K1>], R) and kind(A) != K1 {
        illFormed(F<A>)
    }
}

@id(T0066)
@name(type.kind.pack-binder-domain)
PackBinderClassifier<Ts, D> {
    if positionalBinder(Ts, D) {
        classifier(Ts) == PositionalPack<elab(D)>
    }
}

@id(T0067)
@name(type.kind.telescope.first-order)
TelescopeFirstOrder<x, D> {
    if classifierMentions(D, x)
        and classifier(x) != Kind
        and classifier(x) != Type
    {
        illFormed(D)
    }
}

@id(T0068)
@name(type.kind.bound.closed)
KindBoundIsClosed<F, P, R, i, l> {
    if kind(F) == Arrow(P, R) and mentionsBound(P[i], l) {
        l < i
    }
}

@id(T0069)
@name(type.kind.application.result-classifier)
ArrowResultIsClassifier<F, P, R, *As> {
    if kind(F) == Arrow(P, R) and fitsAll(As, P) {
        classifier(F<*As>) == substitute(R, As)
    }
}
```

## T0050 — `KindUnique`

Every well-formed type-level entity has one semantic kind in a given typing environment.

Different syntax may denote the same kind, and kind expressions may themselves normalize, but an entity may not simultaneously have two semantically distinct kinds.

**Kind:** Semantic law  
**Depends on:** T0001–T0003

## T0051 — `TypeKindClassifiesProperTypes`

`Kind::Type` classifies proper types, and the canonical classifier of a proper type is `Type`.

**Kind:** Foundational kind law  
**Depends on:** T0050

## T0052 — `StaticValueClassifierIsCanonicalType`

A static value is classified by the proper type it is built at: `classifier(42) == Int`, `classifier(true) == Bool`, and `classifier(Direction::North) == Direction`. A proper type is not a kind; static values are not "kinds because they are compile-time".

**Kind:** Foundational classifier law  
**Depends on:** T0051


## T0053 — `IdentityPreservesKind`

Semantically identical type-level entities must have identical kinds.

This prevents semantic identity from collapsing entities that inhabit different levels of the type language. If two expressions have different kinds, they cannot be semantically identical under the ordinary `==` relation.

**Kind:** Cross-family semantic law  
**Depends on:** T0001–T0003, T0050

## T0054 — `TypeApplicationResultKind`

Applying a constructor of kind `K1 -> K2` to an argument of kind `K1` produces a result of kind `K2`.

This is the fundamental kinding rule for type-level application.

**Kind:** Semantic law  
**Depends on:** T0050

## T0055 — `TypeApplicationRequiresArgumentKind`

Type-level application is ill formed when the supplied argument does not inhabit the constructor's required input kind.

The compiler must reject the application as a kind error. It must not manufacture an unresolved type, ask the subtype solver to decide the mismatch, or silently reinterpret the constructor.

**Kind:** Well-formedness invariant  
**Depends on:** T0050, T0054

## T0056 — `PartialTypeApplicationKind`

A multi-argument constructor may be partially applied when its kind permits partial application. The result retains the unapplied portion of the constructor kind.

The conceptual arrow notation is right-associative:

```text
K1 -> K2 -> K3
==
K1 -> (K2 -> K3)
```

**Kind:** Semantic law  
**Depends on:** T0054

## T0057 — `FullTypeApplicationKind`

Supplying all required arguments to a multi-argument constructor produces the constructor's result kind.

`F<A, B>` is conceptual notation for full application; an implementation may internally represent it as nested application if Telos's type-constructor model is curried.

**Kind:** Semantic law  
**Depends on:** T0054, T0056

## T0058 — `VariadicTypeApplicationKind`

A variadic type constructor accepts a pack whose element kinds match the constructor's variadic input kind and produces the declared result kind.

This law is generic variadic-application notation. Concrete Telos variadic
lanes and their binder domains are defined in
[`type-level-domains.md`](../type-level-domains.md): `*Ts` binds
`PositionalPack<δ>`, `**Ls` binds `LabeledPack<δ>` (or `TypeForm<Row(δ)>` for
Record field binders), and `***Es` binds `CompletePack<δ>`, where `δ` is the
elaborated element classifier.
Packs of types are static values, not kinds; this law does not prescribe a new source
syntax.

**Kind:** Semantic law  
**Depends on:** T0054

## T0059 — `TypeIdentityRequiresCompatibleKinds`

The semantic identity relation is only well formed between kind-compatible operands.

This does not require an implementation to evaluate both kinds before every equality check. It requires the observable semantics to reject or prevent cross-kind equality expressions rather than treating them as ordinary unequal proper types.

**Kind:** Well-formedness invariant  
**Depends on:** T0001–T0003, T0050, T0053

## T0060 — `SubtypeRequiresProperTypeOperands`

The ordinary `<:` relation is defined over proper types. Both operands must therefore have kind `Type`.

Higher-kinded constructor variance or constructor-level relations, if Telos later supports them, must be specified explicitly rather than being smuggled through ordinary proper-type subtyping.

**Kind:** Well-formedness invariant  
**Depends on:** T0050

## T0061 — `ClassifierUnique`

Every well-formed static entity has one canonical classifier.

**Kind:** Semantic law  
**Depends on:** T0050, T0052

## T0062 — `TypeFormClassifierIsExactKind`

A static entity inhabits `TypeForm<k>` exactly when it is a type-level entity of kind `k`. Because `TypeForm` is invariant in its kind, this law also yields the absence of subkinding.

**Kind:** Foundational classifier law  
**Depends on:** T0061

## T0063 — `TypeIsAProperType`

`Type = TypeForm<Kind::Type>` is a proper type, so `Type` has kind `Type` and is its own classifier. The tower closes here; there is no metakind above `Type`.

**Kind:** Foundational kind law  
**Depends on:** T0051, T0062

## T0064 — `ValueParameterApplicationClassifier`

Arrow kinds range over classifiers. Applying a type function whose parameter classifier is `A` to a static value of `A` yields an entity of the arrow's result classifier. This is how `Vector<Float, 3>` and `IsSubtype<A, B>: Bool` are kinded.

**Kind:** Semantic law  
**Depends on:** T0052, T0054

## T0065 — `KindArgumentsRequireCanonicalEquality`

A `TypeForm<k>` parameter accepts an argument only when its kind is canonically equal to `k`. There is no subkinding, and arrow kinds are invariant.

**Kind:** Well-formedness invariant  
**Depends on:** T0055, T0061

## T0066 — `PackBinderClassifier`

A positional pack binder with element classifier `D` binds a static pack value of `PositionalPack<elab(D)>`. The labeled and complete lanes follow the same rule with `LabeledPack` and `CompletePack`.

**Kind:** Semantic law  
**Depends on:** T0058, T0061

## T0067 — `TelescopeFirstOrder`

A classifier may mention an earlier binder only when that binder is classified by `Kind` or `Type`. Kind checking therefore stays first-order.

**Kind:** Well-formedness invariant  
**Depends on:** T0061, T0065

## T0068 — `KindBoundIsClosed`

Inside an arrow kind, a parameter may mention a bound reference (`Kind::Bound(l)` or `BoundType<l>`) only for a lower level `l`; the result may mention any parameter level. Bound references never occur outside an arrow, so every kind value is closed and observable at runtime.

**Kind:** Well-formedness invariant  
**Depends on:** T0054, T0067

## T0069 — `ArrowResultIsClassifier`

Applying a constructor of kind `Arrow(P, R)` to arguments that fit `P` yields an entity whose classifier is `R` with the arguments substituted for its bound levels. For a type constructor the result is a type-level entity; for a value-returning type function such as `IsSubtype` the result is a static value of `R`.

**Kind:** Semantic law  
**Depends on:** T0054, T0064, T0068

## Explicitly deferred laws

This file does not yet define:

- implicit kind generalization and higher-rank kind quantification
- reflective `T::Type` / `.type` semantics
- constructor variance
- generic constructor injectivity
- associated-type projection kinds
- type-function reduction
- higher-kinded subtyping, if Telos ever introduces it

The current ownership boundary is:

- classifiers, bound references, and pack binder classifiers: [`type-level-domains.md`](../type-level-domains.md);
- associated type projection ownership and kinds:
  [`type-members.md`](../type-members.md) and
  [`associated-types.md`](../associated-types.md);
- reflective type-form access, if additional source syntax is provided:
  [`runtime-reflection.md`](../../reflection/runtime-typing.md) and the owning
  type-member specification;
- projection and type-function reduction:
  [`type.projection-type-function.md`](type.projection-type-function.md);
- constructor variance:
  [`type.generic-constructor-variance.md`](type.generic-constructor-variance.md);
- runtime type-form descriptors and their `.kind` observation:
  [`Runtime Typing Reflection`](../../reflection/runtime-typing.md).

No source-level reflective `T::Type` or `.type` shorthand is introduced by
this registry. Ordinary associated-type projection syntax remains governed by
the type-member specifications. Any additional reflection syntax must be
specified by its owning language feature and preserve T0050–T0069.
Higher-kinded subtyping remains deferred.
