# Attribute composition, materialization, and reflection

Status: **candidate normative amendment for Telos NEXT**, revised 2026-11-20.

Semantic ownership: evaluation independence, executable stacking, static
materialization, artifacts, and reflection consequences of staged attributes.

## 1. Configuration evaluation is independent

Each privileged attribute application is first reduced as an ordinary static
value. One application's configuration evaluation cannot observe mutable
compile-time state left by another application.

Thus source order does not alter the meaning of `s(3)`, imported constants,
or other static configuration expressions.

Composition begins only after applications have been individually resolved and
their phase effects are known.

## 2. Fixed cross-tier precedence

Executable composition has fixed tier precedence:

```text
declaration runtime mediation
        |
        v
implementation transforms
        |
        v
provided / source / compiler-derived base implementation
```

Source order never moves an implementation transform outside declaration
mediation.

Layout is established before later phases consume attribute-owned slots.
Registration is orthogonal to call-wrapper order.

## 3. Same-tier source order

Within one executable tier, source order is outer-to-inner.

For:

```telos
@timed
@retry(every: s(3), maximum: 5)
fetch(...) -> Item { ... }
```

the runtime dynamic chain is:

```text
timed(
  retry(
    effective implementation
  )
)
```

Reversing the attributes reverses that dynamic wrapper order.

The same rule applies to multiple implementation transforms.

## 4. Static policy, dynamic execution

A runtime-heavy attribute freezes policy configuration and installation
topology, not live runtime observations.

For example:

```telos
@retry(every: s(3), maximum: 5)
```

freezes:

```text
every   = Duration(3 seconds)
maximum = 5
mediator exists = true
```

At runtime, the mediator may:

- sleep or schedule according to the frozen duration;
- observe runtime failures;
- call `proceed()` repeatedly;
- use runtime clocks;
- consult services;
- mutate its own hidden receiver state.

It may not add/remove/reorder mediators or alter the declaration surface.

## 5. Materialization

A privileged configuration is reduced once:

```text
source expression
    -> StaticValue
    -> canonical materialization descriptor
    -> runtime immutable payload
```

The source initializer is not rerun at module load merely to configure the
published declaration.

Materialization may use immediate values, shared immutable objects, flat data,
or another representation preserving the same semantic static value.

## 6. Artifact and incremental identity

Publication fingerprints must include at least:

```text
attribute nominal declaration identity
canonical reduced configuration value
canonical target identity/schema
selected privileged conformance
normalized attribute effects
static dependencies consumed during reduction
relevant derivation dependencies
```

Two source spellings that reduce to the same value may share normalized
configuration identity, while dependency edges still record which exported
constants/callables were consumed.

Cold and incremental analysis must agree.

## 7. Reflection remains one ontology

Attributes do not create a second reflection system.

Existing declaration/type reflection remains authoritative:

```text
TypeDescriptor
TypeConstructor
Behavior
Method
MethodTable
SurfaceDescriptor
SurfaceEntry
RouteDescriptor
Invocation
```

Attribute reflection enriches those identities with frozen metadata and
provenance.

A method mediated by `@retry` remains the same canonical reflected method
with the same callable contract and route identity.

## 8. Reflected values and staging

Typed queries such as:

```telos
method.attributes<retry>()
```

return the applied attribute values for the reflected world.

Tooling/provenance reflection may additionally distinguish whether an
application was:

```text
Static
RuntimeRetained
```

without granting mutation authority.

Static applications may expose their canonical reduced configuration and
effect provenance. Passive runtime-retained applications expose the value once
materialized in the runtime world.

## 9. Hidden layout and physical representation

Hidden attribute slots are implementation state, not ordinary reflected
fields/components.

Reflection may expose descriptive provenance such as the logical hidden state
type and owning attribute application, but not raw physical offsets, receiver
identity, or mutable builder/context objects.

A storage representation attribute does not change the reflected logical
property/component type.

## 10. Runtime fast path

Undecorated sends must not perform attribute lookup or scan attribute values.

Publication should lower dynamic mediation to a frozen descriptor/pointer so
the ordinary path can test mediation directly and invoke the effective
implementation with no attribute-list traversal.

Invocation/context façade values may be stack/frame views; the specification
does not require heap allocation.

## 11. Invariants

| ID | Rule |
|---|---|
| ATTR-COMPOSE-PURE-CONFIG | application configuration evaluation has no order-visible mutable compile-time state |
| ATTR-TIER-PRECEDENCE | dynamic mediation surrounds implementation transforms and the base implementation |
| ATTR-ORDER-WITHIN-TIER | same-tier effects compose source-order outer-to-inner |
| ATTR-FROZEN-POLICY | publication freezes configuration and topology, not runtime state-machine decisions |
| ATTR-MATERIALIZE-STATIC | privileged runtime payloads derive from canonical static values |
| ATTR-REFLECTION-ONE | attribute provenance enriches existing reflection identities rather than replacing them |
| ATTR-HOTPATH-NO-SCAN | normal sends do not discover behavior by scanning attached attributes |
