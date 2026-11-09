# Class tower

Status: ratified within the future proposal on 2026-11-05, revised 2026-11-07. Proposes amendments
to TDR-0035 (the root class) and TDR-0080 §1 (the category table). Built on by
[sums-and-variants.md](sums-and-variants.md) and
[recognized-products.md](recognized-products.md).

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
  stays a classifier with no instances (NEVER-INTRINSIC, [type-forms.md](type-forms.md)).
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
  component: it sends `hash` to it ([core-traits.md](core-traits.md)), and a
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
  /// `Hash` receives (HASH-DATA, core-traits.md). Never a witness itself (HASH-EXPLICIT-WITNESS).
  internal native structuralHash -> Int
  const native ==(_ other: Any) -> Bool
}
```

- **DATA-MEMBERSHIP.** A `data` declaration sits under `Data` when its declared
  components, after type-argument substitution, are the value's complete state.
  - Covered: ordinary, `native` and `intrinsic` products and sums, including
    `Tuple`, `Record`, `Pack`, the descriptors and errors.
  - Not applicable: `Any` is a class, and `Never` and the other type forms are
    `intrinsic type`, not `data` (FORM-NOT-DATA, [type-forms.md](type-forms.md)).
- **DATA-TRANSPARENT.** Transparent means no hidden state, not public components.
  `data Rational private(…)` is `Data`, so opaque user values need no category of
  their own.
- **DATA-KEY-RELATION.** Public structural `==`, derived key equivalence and derived key hash are distinct operations. The latter two recursively use component `Hash` key witnesses (KEY-DATA-COMPOSES), including for Float components.
- **DATA-DERIVED.** The compiler derives metadata, not methods. `==` and `toString` are
  inherited natives over the logical product view, and `impl` may override them. `hash` is not
  inherited: each eligible `data` declaration gets a guarded entry that targets
  `structuralHash`, present only where derived `Hash` holds (HASH-DATA, COND-ENTRY,
  [core-traits.md](core-traits.md)). `===` is excluded (VALUE-EGAL).
- **DATA-NO-CLASS.** `data class` is not a category. `@data class` migrates to
  `data`, or to `class` when it needs identity or mutation. No mechanism for
  deriving members on a `class` is specified, except identity `Eq` and `Hash`
  (DERIVE-IDENTITY, [core-traits.md](core-traits.md)). TDR-0072, which proposal 5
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
  carries this routed base implicitly (PROT-ANY-BASE).
- **OBJECT-IDENTITY-SURFACE.** A member owned specifically by `Object` must
  depend on, or be valid under, Object's allocation/identity laws.
- **ANY-NAME-DEFERRED.** A value-level `name` member is not part of the
  universal `Any` surface while its collision semantics remain open. This
  does not affect `Behavior#name` or `x.class.name`. A future decision may
  place a value-level `name` member, but PROT-ANY-BASE does not imply one.

The proposed `Object` surface splits as follows:

| Members | Home |
|---|---|
| `class`, `toString`, `==`, `!=`, `matches`, `understands`, `perform`, `respondsTo`, `doesNotUnderstand`, `methodFor` | `Any` |
| `name` | deferred; not part of the implicit `Any` base |
| `is`, `===` | `Any`, as `final intrinsic` facades with no runtime method (FIN-INTRINSIC, [final-members.md](final-members.md)) |
| `class=(_)`, `identityHash`, `rawAttributes`, `attachAttribute`, `freezeAttributes`, `invariantEnter`, `invariantExit` | `Object` |
| `<`, `<=`, `>`, `>=` | `PartialOrd` (ORD-NOT-UNIVERSAL, [core-traits.md](core-traits.md)) |
| `hash` | `Hash` conformers only (HASH-NOT-UNIVERSAL); it is not part of the implicit `Any` base. |

## Proposed amendments if adopted

- **TDR-0035.** `Any`, not `Object`, is the root class.
- **`surfaces.md`.** Behavioral rows preserve the implicit routed `Any` base
  (PROT-ANY-BASE); `data` also includes its non-universal inherited tower behavior.

## Implementation

- `telos-core/src/universe/core_classes.rs`: create `Any`, `Value`, `Data` and
  `SumData`. Re-parent `Object`, `Number`, `String` and `Symbol`, and
  place semantic `Bool` under `SumData` while retaining an immediate encoding
  if desired. Keep the private Nil/uninitialized sentinel outside the surface
  tower.
- `telos-core/src/vm/data.rs:27`: product classes take `Data` as their parent.
- `packages/universe/src/object/object.telos` and `typing/types.telos`: apply the
  surface split and the `Any` change. See
  [final-members.md](final-members.md#implementation) for `is` and `===`.
- Annotations that use `Object` to mean "anything" become `Any`.
- Regenerate `artifacts/universe.telosc`.
- Check `TypeDescriptor::Top` and `TestOf` against the class `Any`.
- Add a stratum bit to the class descriptor. Immediates answer by tag.
- Gate on `scripts/bench.sh vm` and the Wren comparison benchmarks, because
  lookup chains get longer.

## Open

- **Immutable `native class` collections.** `Range` and `Bag` document themselves
  as immutable but sit under `Collection`.
- **Value-level `name`.** Whether it belongs on `Object`, another capability,
  or nowhere remains open. It collides with components named `name`, while
  `x.class.name` already supplies behavior/class naming. ANY-NAME-DEFERRED
  keeps it out of the implicit `Any` base until this is resolved.
- **Functional update.** `with` isn't a copy. It may need a signature per
  declaration, and applies only to an exact variant, never to a sum root.
- **Default inheritability of `class`.**
