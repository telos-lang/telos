# Class tower

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

Semantic ownership: the nominal root hierarchy and the Object/Value/Data/SumData strata. The universal routed surface itself is owned by [dispatch/surfaces.md](../dispatch/surfaces.md), and member finality by [final-members.md](final-members.md).

One dispatch model covers every value. Two strata differ in what sameness means.

```text
Any                                  answers the universal protocol
├── Object                           identity is the allocation
│   ├── Behavior
│   │   ├── Class
│   │   └── Metaclass
│   └── every `class` declaration, except KERNEL-VALUE
└── Value                            identity is structure; immutable
    ├── Number (Int, Float)          kernel opaque values
    ├── String, Symbol, Char         kernel opaque values
    ├── Nil                          private kernel Value class (VM sentinel only)
    └── Data                         state is exactly the declared components
        ├── Tuple, Record, Pack      recognized products
        ├── Point, Rational …        product declarations
        └── SumData                     every sum root
            ├── Bool
            │   ├── Bool::True       variant classes; immediate representation permitted
            │   └── Bool::False
            └── Option<T>
                ├── Option::Some     variant classes
                └── Option::None
```

## Where a fact lives

| Fact | Lives in | Because |
|---|---|---|
| Unconditional law about every instance | the hierarchy | fixed at declaration, so the runtime can rely on it at construction |
| Opt-in capability | a trait | can be added later by `impl` |
| Property of an applied type (deep immutability, derivable `Hash`) | a derived trait | varies with type arguments |

- **TOWER-LAWS.** A superclass edge asserts that every law of the parent holds
  for the child, so laws only get stronger going down. A node exists only if it
  carries a law, or a protocol defined by that law, that no sibling shares.

## Roots

- **TOWER-ROOT.** `Any` is both the root class and the top type. A
  `native primitive class Any` replaces `intrinsic data Any` in
  `typing/types.telos`, and `TypeDescriptor::Top` still denotes it. `Object`'s
  superclass becomes `Any`, and `Any class`'s superclass is `Class`. `Never`
  stays a classifier with no instances (NEVER-INTRINSIC, the type-form specification).
- **TOWER-STRATA.** Only the kernel declares direct subclasses of `Any`: in this
  proposal,
  `Object` and `Value`. As types, `Any = Object ⊎ Value` and
  `Object ⊓ Value = Never`. A further stratum needs an amendment.
- **TOWER-NO-CROSS.** Superclass edges never cross strata. A class written under
  the object laws may mutate `self` or key on its identity, which a value can't
  honor. An identity class under a value would break its closed state. Traits
  share behavior across strata.
- **TOWER-IMPLICIT.** Declarations never name these roots. `class` defaults to
  `Object`, product `data` sits under `Data`, and sum `data` sits under `SumData`.
  `data` takes no `is`. `Value`, `Data` and `SumData` have no source subclasses:
  the compiler parents them.
- **TOWER-DEPTH.** A variant class is at most five edges below `Any`, so subtype
  tests in the Value stratum use a constant-size display.

Classes are objects, so every metaclass chain reaches `Object` through `Class`:

```text
Option class → SumData class → Data class → Value class → Any class → Class → Behavior → Object → Any
Account class →                         Object class → Any class → Class → Behavior → Object → Any
```

## Identity

- **VALUE-EGAL.** `===` holds exactly when no operation can tell its operands
  apart. It is a `final intrinsic` member of `Any`, so it can't be overridden and
  has no runtime method (FIN-INTRINSIC, [final-members.md](final-members.md)).

  ```text
  x === y  ⟺  stratum(x) = stratum(y) ∧
              Object:  same allocation
              Value:   same exact type ∧ corresponding components are ===
                       (kernel opaque values: same canonical representation)
  ```

  `==` stays semantic and overridable. `Float` keeps IEEE `==`, while `===`
  compares bits, so `+0.0 === -0.0` is false and a NaN is `===` to itself.
- **VALUE-WELL-FOUNDED.** Value-to-value edges have no cycles. Structural `===` stops
  at `Object` components. Native structural `hash` doesn't traverse an `Object`
  component: it sends `hash` to it (the [hashing specification](../traits/hashing.md)), and a
  user-written `hash` that cycles back is its author's responsibility. The native
  traversals need no cycle detection, and run iteratively to respect TDR-0059.
- **VALUE-NO-MUTATION.** A value has no in-place mutation visible through an
  alias. TDR-0080 §8 lets the implementation share or copy, so such a mutation
  would make representation observable. Any future `p.x = v` on a value place
  means rebinding the place to an updated value. Shared mutable state inside a
  value is a component holding an `Object`.
- **VALUE-NO-COPY.** Values have no `copy` or `clone`, because `x.copy()` couldn't
  be told apart from `x`.
- **OBJECT-ONLY.** Identity hashes, weak references, identity collections,
  finalizers, dynamic attributes and class reassignment exist only on `Object`,
  and are typed `T: Object`.

## `Data`

```telos
native primitive class Value is Any {}

native primitive class Data is Value {
  native toString -> String
  /// Target of the guarded `hash` entry that each `data` declaration eligible for derived
  /// `Hash` receives (HASH-DATA, [derived conformance](../traits/derivation.md)). Never a witness itself (HASH-EXPLICIT-WITNESS).
  internal native structuralHash -> Int
  const native ==(_ other: Any) -> Bool
}
```

- **DATA-MEMBERSHIP.** A `data` declaration sits under `Data` when its declared
  components, after type-argument substitution, are the value's complete state.
  - Covered: ordinary, `native` and `intrinsic` products and sums, including
    `Tuple`, `Record`, `Pack`, the descriptors and errors.
  - Not applicable: `Any` is a class, and `Never` and the other type forms are
    `intrinsic type`, not `data` (FORM-NOT-DATA, the type-form specification).
- **DATA-TRANSPARENT.** Transparent means no hidden state, not public components.
  `data Rational private(…)` is `Data`, so opaque user values need no category of
  their own.
- **DATA-KEY-RELATION.** Public structural `==`, derived key equivalence and derived key hash are distinct operations. The latter two recursively use component `Hash` key witnesses (KEY-DATA-COMPOSES), including for Float components.
- **DATA-DERIVED.** The compiler derives metadata, not methods. `==` and `toString` are
  inherited natives over the logical product view, and `impl` may override them. `hash` is not
  inherited: each eligible `data` declaration gets a guarded entry that targets
  `structuralHash`, present only where derived `Hash` holds (HASH-DATA, COND-ENTRY,
  [derived conformance](../traits/derivation.md)). `===` is excluded (VALUE-EGAL).
- **DATA-NO-CLASS.** `data class` is not a category. `@data class` migrates to
  `data`, or to `class` when it needs identity or mutation. No mechanism for
  deriving members on a `class` is specified, except identity `Eq` and `Hash`
  (DERIVE-IDENTITY, [derived conformance](../traits/derivation.md)). TDR-0072, which proposal 5
  cited, is retired.
- **DATA-NO-ABSTRACT.** Users can't declare abstract nodes under `Value`. Traits
  cover open value families, and sums cover closed ones.

## Placement

- **KERNEL-VALUE.** `Number`, `Int`, `Float`, `String`, `Symbol`, and `Char` stay
  `native primitive class` but sit under `Value`. Their state is opaque, so they
  fail DATA-MEMBERSHIP. `Char` is an opaque kernel `Value` comparing Unicode scalar values.
  This is the only exception to `class` meaning `Object`.
- **TOWER-BOOL-SUM.** `Bool` is the canonical closed two-variant value sum:
  ```telos
  native data Bool {
    True
    False
  }
  ```
  under `SumData`. Inherent behavior is supplied by `impl Bool`. The VM preserves its
  immediate boolean encoding; physical immediacy does not make it an Object or exempt it
  from ordinary sum/Data semantics.
- **TOWER-PRIVATE-NIL-VALUE.** `Nil` is a private canonical kernel Value class under `Value`.
  It is not exported, non-constructible, and unavailable to ordinary guest source. Raw sentinel
  values may not escape the VM across guest-visible boundaries.
- **EXACT-SUMS.** Generic sum runtime values retain their exact applied semantic type
  using the canonical runtime semantic-type substrate (`RuntimeTypeRef` / `RuntimeTypeRecipe`).

| Declaration | Position |
|---|---|
| `Number`, `Int`, `Float`, `String`, `Symbol`, `Char` | `Value` |
| `Tuple`, `Record`, `Pack`, and so `Unit` | `Data` |
| Product `data`, including descriptors and errors | `Data` |
| Sum `data`, including `Option`, `Result` and `Ordering` | `SumData` |
| `Behavior`, `Class`, `Metaclass`, `Module`, `Package`, `Project`, `object` singletons | `Object` |
| `Function`, `Fiber`, `Future`, resource handles | `Object` |
| `Collection` and its subclasses | `Object` |
| `Bool` | `SumData` → `Data` → `Value` |
| `Nil` | `Value` (private canonical kernel class, not exported) |

- **ANY-UNIVERSAL-SURFACE.** A routed member promised for every value is owned
  by `Any`, not by the identity-bearing `Object` stratum. Protocol syntax
  carries this routed base implicitly (PROT-ROOT-IMPLICIT).
- **OBJECT-IDENTITY-SURFACE.** A member owned specifically by `Object` must
  depend on, or be valid under, Object's allocation/identity laws.
- **ANY-NAME-NOT-UNIVERSAL.** A value-level `name` member is not part of the
  universal `Any` surface and is not root-reserved. This does not affect
  `Behavior#name` or `x.class.name`. Ordinary types may use `name` according
  to their own declared surfaces.

The root-surface ownership split is:

| Members | Home |
|---|---|
| `class`, `toString`, `==`, `!=`, `matches`, `understands`, `send(_, with)`, `respondsTo`, `doesNotUnderstand`, `methodFor` | `Any`; these are the closed routed reserved base from `dispatch/surfaces.md` |
| `name` | not part of the implicit `Any` base and not reserved by the root-surface model |
| `is`, `===` | `Any`, as `final intrinsic` facades with no runtime method (FIN-INTRINSIC, [final-members.md](final-members.md)) |
| `class=(_)`, `identityHash`, `rawAttributes`, `attachAttribute`, `freezeAttributes`, `invariantEnter`, `invariantExit` | `Object` |
| `<`, `<=`, `>`, `>=` | `PartialOrd` (ORD-NOT-UNIVERSAL, [ordering](../traits/ordering.md)) |
| `hash` | `Hash` conformers only (HASH-NOT-UNIVERSAL); it is not part of the implicit `Any` base. |

## Cross-specification invariants

- **TOWER-SURFACE-OWNER.** The exact routed `Any` selector set is not duplicated
  here; [surfaces.md](../dispatch/surfaces.md) is authoritative.
- **TOWER-FINAL-OWNER.** `final` constrains behavioral replacement only;
  [final-members.md](final-members.md) and the dispatch suite own mediation
  semantics.
- **TOWER-OBJECT-TERM.** The nominal class `Object` is the identity-bearing
  stratum below `Any`. Lower-case "object" may still be used generically for
  any Telos runtime value participating in object semantics; that terminology
  does not make `Value <: Object`.
