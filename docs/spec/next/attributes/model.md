# Attribute semantic model

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: attribute values, target formation, applicability, privilege
separation, and the boundary between static declaration formation and dynamic
runtime execution.

## 1. Attribute values

The current Universe marker is:

```telos
trait Attribute {}
```

Conformance grants attachment/metadata eligibility only. It does not grant
layout, implementation, dispatch, conformance, or reflection-mutation
authority.

A source application is first type-checked as an attribute construction whose
result type conforms to `Attribute`.

Current Telos already supports retained/runtime user attributes. This proposal
does not require every passive metadata value to become a compile-time value.

When an application selects a privileged declaration protocol, its
publication-affecting configuration must be statically reducible. Thus:

```telos
@retry(every: 13s, maximum: 5)
fetch(_ request: Request) -> Response { ... }
```

must statically form the `retry(every: 13s, maximum: 5)` configuration before the compiler invokes
`DynamicBehavior`.

Likewise, passive metadata consumed by a compile-time derivation must be
statically available to that derivation. Passive metadata used only at runtime
may retain the ordinary runtime attachment/materialization behavior.

Nullary `@signal` denotes the nullary attribute application of `signal()`.

## 2. Static configuration, dynamic execution

Any attribute configuration that changes layout, implementation topology, target selection, registration identity, or runtime-mediation installation must reduce during declaration elaboration and becomes a dependency of the frozen declaration product.

Runtime code produced by that plan remains ordinary dynamic Telos code.

For example, `@featureGate("new-ranking")` freezes the key and the fact that
the method is mediated. The installed runtime handler may read the current
feature-gate service every time the method executes.

**ATTR-STATIC-CONFIG.** Runtime information may choose what an installed
behavior does, but never whether a published member/layout/interceptor exists.

## 3. No special attribute-definition grammar

An attribute is an ordinary nominal value type plus ordinary trait
implementations:

```telos
data timed()
impl Attribute for timed {}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for timed
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.intercept(self)
  }
}
```

The compiler recognizes exact privileged protocol identity. A method named
`deriveLayout` or `bind` outside the corresponding trait conformance has no
special authority.

`Attribute` remains an orthogonal attachment proof. A type used with
`@name` must conform to `Attribute`; participation in a privileged phase
requires additional conformance to that phase protocol. The privileged
protocols are not supertraits of `Attribute`.

## 4. Declaration targets versus dispatch evidence

A central distinction is:

```text
declaration formation                         runtime dispatch

nominal host R                                caller surface S
canonical member declaration                  Site |= CallSite<S>
declared argument Pack A                      Arm  |= Intercepted<S>
declared result Out                           fixed route generics
physical layout owner                         selected runtime arm
```

The left side is stable before publication. The right side may vary from call
to call.

Attribute installation therefore uses compiler-created declaration targets,
not `ArmOf<S>` as the identity of the decorated member.

Representative targets are:

```telos
DeclarationTarget<T>
ClassTarget<R>
DataTarget<D>

CallableTarget<R, A, Out>       where A: CompletePack<Type>
GetterTarget<R, T>
SetterTarget<R, T>
NullaryMethodTarget<R, Out>
UnaryMethodTarget<R, A, Out>

StorageTarget<R, T>
MutablePropertyTarget<R, T>
DataComponentTarget<D, T>

PendingCallableTarget<R, A, Out>
PendingGetterTarget<R, T>
```

This separation is necessary because one source declaration may be reached
through several valid protocol surfaces, and a generic declaration exists
before any runtime route-generic instantiation has been selected.

**ATTR-CANONICAL-TARGET.** Privileged attribute hooks receive canonical
declaration products; selector strings, AST addresses, reflected descriptors,
and runtime selected-arm keys are not declaration-mutation authority.

## 5. Applicability

An application is legal when the attribute value's type has an applicable
privileged-protocol conformance for the compiler-created target.

For example `@signal` can provide:

```telos
impl<R, T>
  LayoutDerive<R, MutablePropertyTarget<R, T>>
  for signal
  where MutablePropertyTarget<R, T> |= StatefulLayoutTarget<R>
{
  ...
}
```

and therefore does not apply to an arbitrary method or immutable data
component.

Additional constraints are ordinary Telos constraints. An atomic
representation can require `T |= AtomicRepresentable`; a registration
attribute can restrict itself to `NullaryMethodTarget<R, Unit>`.

A callable can expose both a general `CallableTarget<R,A,Out>` and one or more
compiler-derived refinement views such as `GetterTarget<R,T>`. For each
attribute application/protocol phase the compiler selects the unique
most-specific applicable target view. Incomparable applicable views are an
ambiguity error; the compiler does not pick by declaration order.

**ATTR-APPLICABILITY-TYPED.** Target legality is resolved by ordinary
conformance/constraint checking over compiler-created target views, not by a
library-owned string target whitelist.

**ATTR-TARGET-MOST-SPECIFIC.** Protocol applicability chooses one unique
most-specific target view or reports ambiguity.

## 6. Closed structural surface

Except for an independently authorized language derivation:

```text
Surface(after attribute effects) = Surface(before privileged attribute effects)
```

Attributes cannot add or rewrite:

- selector identity;
- route arms;
- getter/setter declarations;
- class fields or data components;
- associated types;
- nominal trait conformances;
- generic binders or constraints;
- parameter/result contracts;
- declaration visibility/finality;
- superclass or sum variants.

An implementation provider fills one existing body obligation. It does not
create the member.

## 7. Privileged capability split

### Layout

`LayoutDerive` may reserve hidden receiver-local state on an eligible
identity-bearing host or select a physical representation for existing logical
storage.

### Implementation

`ImplementationDerive` may wrap an existing body or satisfy one explicitly
pending body obligation.

### Dynamic behavior

`DynamicBehavior` and `DynamicClassBehavior` pre-bind runtime mediation to
existing declarations. Runtime delivery is surface-polymorphic and reuses the
accepted `Site`/selected-`Arm`/selector/fixed-generic call evidence, while using
a declaration-specific continuation cursor rather than proxy `Proceed`.

### Registration

`RegistrationDerive` emits immutable framework records referring to existing
declarations.

The powers are intentionally orthogonal. Implementing one privileged protocol
does not grant the others.

## 8. Runtime declaration interception is surface-polymorphic

Proxy interception uses `Intercept<S>` because a proxy is created with one
explicit promised surface S.

A declaration-owned attribute has a different granularity: the same nominal
method can be called through different valid surfaces. Therefore declaration
runtime mediation uses:

```telos
trait DeclarationIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

The runtime provides the actual caller surface and selected-arm evidence.
`DeclarationInvocation` preserves the accepted call facts for
`Invocation<S,Site,Arm>`—Site, selected Arm, selector, fixed route generics and
Arm-typed arguments—but owns a distinct declaration-mediation continuation.
Its repeatable `proceed()` resumes from the next cursor in the frozen mediator
chain and ultimately enters the already-selected effective implementation. It
does not perform proxy-style target reselection.

A declaration interceptor therefore cannot assume one fixed surface merely
because it was installed on one nominal member, and repeated `proceed()` cannot
recursively rediscover the same current or outer mediator.

## 9. Logical versus physical state

Hidden layout state is implementation state.

For identity-bearing classes it may contain caches, locks, reactive nodes,
breaker state, and similar runtime machinery.

For data, declared components remain the complete semantic state. A data
attribute may change the physical representation of an existing component only
when exact type, construction, component projection, `===`, `Eq`, `Hash`,
pattern matching, and reflection remain representation-independent.

Hidden/physical state is never automatically a derivation component.

## 10. Scoped authority

Every privileged context is compiler-created and scoped to:

- one declaration transaction;
- one exact attribute application;
- one admitted target or target closure;
- one publication world.

Reflection metadata is not mutation authority.

Slot keys are names only within an exact attribute application; another
attribute cannot acquire a slot merely by guessing `#state`.

For dynamic behavior, the runtime creates
`DeclarationInvocation<R,S,Site,Arm>` only for an event actually mediated by
that declaration plan. Receiver-local state access therefore derives from that
opaque host proof rather than ambient dynamic scope or a publicly exposed
receiver.

## 11. Data-component placement

Class member/field attributes already have a stable attachment position.
Data-component attributes require the small parser/AST completion specified by
[syntax-and-migration.md](syntax-and-migration.md): tuple and record components
retain the same attribute prefix in canonical component metadata.

This is a placement completion, not a new attribute-definition mechanism.

## 12. Reflection

Reflection is specified in [reflection.md](reflection.md) and composes with the
accepted reflection and dispatch owners under `docs/spec/lang`.

The canonical rules are:

- method attribute values are observed through the existing
  `MethodDescriptor.attributes` metadata field;
- `SurfaceDescriptor`, `RouteDescriptor`, and `CallableSignature` are not
  widened with attribute metadata;
- nominal declaration attributes are descriptive metadata keyed to
  `TypeConstructor`, not fields of type identity;
- component attributes are descriptive component metadata and do not alter
  Product/Sum structural shape;
- hidden layout and runtime mediation may expose frozen provenance, never raw
  offsets, continuations, mutable contexts, or live policy state;
- reflected metadata grants no invocation or compiler-elaboration authority.

## 13. Diagnostics

| Diagnostic | Meaning |
|---|---|
| `attribute.not-attribute` | resolved value does not conform to `Attribute` |
| `attribute.non-static-configuration` | publication-affecting input is not statically reducible |
| `attribute.illegal-target` | no applicable privileged protocol for the target |
| `attribute.target-ambiguous` | two or more incomparable target views are applicable in one privileged phase |
| `attribute.surface-mutation` | a plan attempts structural surface change |
| `attribute.storage-illegal` | target cannot host requested representation/state |
| `attribute.pending-provider-ambiguous` | more than one provider claims one pending body |
| `attribute.pending-provider-unsatisfied` | deferred declaration-only body remains unsatisfied |
| `attribute.implementation-conflict` | implementation plans conflict |
| `attribute.dynamic-not-interceptable` | target cannot participate in declaration mediation |
| `attribute.derivation-unauthorized` | attribute attempts nominal conformance synthesis |
| `attribute.publication-conflict` | combined plans fail atomic validation |

## 14. Model invariants

| ID | Rule |
|---|---|
| ATTR-TYPED-VALUE | applications are type-checked as values conforming to `Attribute` |
| ATTR-PRIVILEGE-ORTHOGONAL | privileged protocol evidence is additional to, not an implied replacement for, `Attribute` evidence |
| ATTR-CANONICAL-TARGET | privileged hooks consume canonical nominal declaration targets |
| ATTR-DECL-DISPATCH-SPLIT | declaration target identity is distinct from per-surface runtime Arm evidence |
| ATTR-APPLICABILITY-TYPED | protocol conformance and constraints determine legality |
| ATTR-TARGET-MOST-SPECIFIC | applicability selects one unique most-specific target view or rejects ambiguity |
| ATTR-SURFACE-PRESERVED | attribute effects do not create/change declared structural surface |
| ATTR-CAPABILITY-SPLIT | layout, implementation, dynamic behavior, and registration are separate authorities |
| ATTR-RUNTIME-SURFACE-POLYMORPHIC | declaration mediation accepts the runtime caller surface rather than freezing one surface at installation |
| ATTR-LOGICAL-PHYSICAL | semantic declaration state is distinct from hidden physical state |
| ATTR-DATA-STATE-CLOSED | data attributes preserve component-complete value semantics |
| ATTR-REFLECTION-FROZEN | reflection exposes products, never mutation builders |
