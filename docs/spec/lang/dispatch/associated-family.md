# AssociatedFamily

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-11-30.

This specification owns the typed semantics of first-class callable capabilities
acquired from an associated `::` surface.

Associated lookup itself is defined by the callable-reference and type-member
specifications. Structural associated surfaces are defined by
[surfaces.md](surfaces.md). General Family/Method capability semantics remain
owned by [typed-callables.md](typed-callables.md).

## 1. Meaning

`AssociatedFamily<P>` is a complete first-class callable capability over an
associated callable surface.

It retains:

- one associated owner;
- one selector or selector-pattern specification;
- the typed associated protocol fragment `P`;
- the viewer/authority provenance under which that capability was acquired.

It has **no hidden instance receiver**.

Associated invocation is therefore not encoded as a class-side send merely to
reuse receiver-bound `Family<P>` machinery.

```telos
native primitive class AssociatedFamily<+P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
  native owner -> TypeDescriptor
}
```

`P` is covariant under the same ordinary protocol subtype relation as
`Family<P>`, including closed-tail exactness. Explicit bound Family
restriction does not change AssociatedFamily variance or introduce an
AssociatedFamily restriction API.

- **AFAM-DISTINCT.** AssociatedFamily is distinct from receiver-bound Family.
- **AFAM-NO-RECEIVER.** AssociatedFamily contains no synthetic instance
  receiver.
- **AFAM-OWNER-TYPED.** The owner is reified as its canonical
  `TypeDescriptor`, including applied generic arguments.
- **AFAM-FRAGMENT-COVARIANT.** The associated protocol fragment `P` is
  covariant.
- **AFAM-AUTHORITY.** Acquisition and activation retain the viewer/authority
  provenance of the associated capability.

## 2. Associated surface fragment

Behavior-bearing types expose a distinct associated surface:

```telos
T::Associated
```

The canonical aliases are:

```telos
type AssociatedSurfaceOf<T> = T::Associated

type PickAssociatedOf<T, P: SelectorPattern> =
  AssociatedSurfaceOf<T>::Pick<P>
```

For a statically known owner `T` and associated selector pattern `Ptn`, the
typed capability fragment is:

```text
PickAssociatedOf<T, Ptn>
```

This is intentionally separate from `PickOf<T,Ptn>`, which projects the
instance/dot-dispatch surface.

- **AFAM-SURFACE-DISTINCT.** AssociatedFamily is indexed by `T::Associated`,
  never by `T::Surface`.
- **AFAM-PICK-VIEWER.** Associated surface projection and picking use the
  acquisition site's viewer.
- **AFAM-NO-DOT-SUBSTITUTION.** Failure of associated lookup is never repaired
  by searching dot/class-object behavior.

## 3. Acquisition

Representative references are:

```telos
&Option<Int>::Some(_)
&Option<Int>::Some(...)
&Option<Int>::Some...

&Parser::parse(_)
&Parser::parse(...)

&Option<Int>::None
```

Representative types are:

```text
&Option<Int>::Some(_)
    : AssociatedFamily<
        PickAssociatedOf<Option<Int>, #Some(_)>
      >

&Parser::parse(...)
    : AssociatedFamily<
        PickAssociatedOf<Parser, #parse(...)>
      >
```

Exact references retain their exact selector even when an associated
declaration is backed by a symbolic rest route. Pattern and whole-family
references retain the corresponding symbolic selector domain.

Constructing the capability does not invoke the associated operation.

- **AFAM-REFERENCE-EXACT.** Exact associated references preserve the exact
  selector specialization.
- **AFAM-REFERENCE-PATTERN.** Pattern references retain symbolic selector
  domains rather than enumerating possible exact selectors.
- **AFAM-REFERENCE-NO-INVOKE.** Acquisition performs no associated invocation.

## 4. Activation

Activation uses the retained associated owner, specification and typed fragment.

For an exact activation selector `Sel`, fixed route generics `G`, and
complete static argument pack `A`, typed activation requires:

```text
P |= Applies<Sel, G, A>
```

and returns:

```text
ResultFor<P, Sel, G, A>
```

Multi-arm associated callables use the same route-set coverage, generic fixing,
coherence and least-arm selection kernels as ordinary typed dispatch.

Associated activation does not:

- create an instance receiver;
- dispatch to the owner as a runtime class object;
- reinterpret `::` as dot dispatch;
- search a module-function surface.

- **AFAM-TYPED.** Proven associated activation is governed by the retained
  protocol fragment.
- **AFAM-ROUTE.** Multi-arm activation uses the ordinary `Applies`,
  `ResultFor` and least-arm kernels.
- **AFAM-NO-INSTANCE-SEND.** Associated activation never synthesizes an
  instance send.
- **AFAM-NO-CLASS-OBJECT-SEND.** Associated activation is not dot dispatch on
  the owner value.

## 5. Getter-shaped associated capabilities

A singleton associated value and a Getter-shaped associated reference are
different values.

For example:

```telos
const noneValue = Option<Int>::None
const noneCapability = &Option<Int>::None
```

The first evaluates the associated singleton value.

The second produces an `AssociatedFamily` whose retained fragment is
Getter-shaped. It may be activated through the ordinary Getter capability API:

```telos
noneCapability.get()
noneCapability.value
```

It does not become a nullary Method invocation merely because the Getter has no
selector slots.

- **AFAM-GETTER-DISTINCT.** Associated Getter activation remains distinct from
  nullary Method activation.
- **AFAM-SINGLETON-REFERENCE.** Referencing a singleton Getter does not eagerly
  fetch the singleton value.

## 6. Constructors and variants

Payload and nullary constructors may be referenced as associated callable
families.

```telos
&Option<Int>::Some(_)
&Variants::Nullary()
&Variants::Nullary...
```

Constructor activation constructs only when the capability is activated.

A nullary constructor remains Method-shaped and is not interchangeable with an
associated singleton Getter.

- **AFAM-CONSTRUCTOR-DEFERRED.** Constructor references defer construction until
  activation.
- **AFAM-CONSTRUCTOR-KIND.** Constructor selector kind remains part of callable
  identity.

## 7. Modules are ordinary bound Families

Module functions are **not** AssociatedFamily operations.

Modules are first-class behavior-bearing runtime values. A module-function
reference captures the canonical module value as its bound receiver and
produces ordinary `Family<P>`.

```telos
const f = &clamp(...)
```

inside the defining module, or the equivalent qualified/imported reference,
therefore follows the module-family rules in
[Module Functions and Module Behavior](../callables/functions.md).

There is no `ModuleAssociatedFamily` and module-function references do not use
`T::Associated`.

- **AFAM-MODULE-DISTINCT.** Module-function references produce bound Family
  capabilities, not AssociatedFamily.
- **AFAM-NO-MODULE-SPECIALIZATION.** AssociatedFamily introduces no
  module-specific callable hierarchy.

## 8. Function and erasure boundaries

`AssociatedFamily<P>` is a concrete core `Function` representation because
its execution context is complete apart from explicit call arguments.

When its precise callable contract is erased to `Function`, activation uses
the ordinary erased-Function checked boundary. No separate
`AnyAssociatedFamily` is required by this specification.

This does not prohibit a future library erasure wrapper if an API needs to
preserve associated-family identity after erasing `P`; such a wrapper would
not introduce new dispatch semantics.

- **AFAM-FUNCTION.** AssociatedFamily is a complete Function.
- **AFAM-ERASED-FUNCTION.** Erasing to Function reuses the existing checked
  Function boundary.
- **AFAM-NO-EXTRA-ERASURE-KIND.** This specification does not introduce a core
  AnyAssociatedFamily capability.

## 9. DispatchWorld

Associated activation participates in the current DispatchWorld architecture.
One activation uses one captured immutable world for all behavior-sensitive
selection phases required by the associated callable.

The current world model remains normative until a separate architecture
proposal explicitly replaces it.

- **AFAM-WORLD.** Associated activation uses one coherent DispatchWorld.
- **AFAM-WORLD-COMPAT.** Existing typed associated capabilities remain subject
  to WORLD-PROOF-STABLE compatibility.

## Invariants

| ID | Statement |
|---|---|
| AFAM-DISTINCT | AssociatedFamily is not receiver-bound Family |
| AFAM-NO-RECEIVER | no instance receiver is synthesized |
| AFAM-OWNER-TYPED | owner identity is a canonical TypeDescriptor |
| AFAM-SURFACE-DISTINCT | associated fragments come from T::Associated |
| AFAM-ROUTE | activation shares ordinary route-set semantics |
| AFAM-GETTER-DISTINCT | Getter and nullary Method activation remain distinct |
| AFAM-MODULE-DISTINCT | module-function references remain ordinary bound Families |
| AFAM-FUNCTION | AssociatedFamily is a complete Function |
| AFAM-WORLD | one associated activation uses one coherent DispatchWorld |
