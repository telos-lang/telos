# Attribute staging and the `const` boundary

Status: **candidate normative amendment for Telos NEXT**, revised 2026-11-20.

Semantic ownership: the boundary between ordinary static evaluation,
compiler-staged attribute elaboration, and runtime behavior.

This document depends on the normative [Static Evaluation](../../../specs/static-evaluation.md)
specification. Attribute staging extends that evaluator with scoped
compiler-issued capabilities; it does not redefine the static value domain.

## 1. Three distinct phases

An attribute application participates in three semantically distinct phases:

```text
source/type checking
    ordinary attribute construction

declaration elaboration
    static reduction when required
    privileged hook execution
    bounded transaction effects

runtime
    materialized constants
    implementation transforms
    declaration mediation
    mutable policy state
```

These phases must not be conflated.

For:

```telos
@retry(every: s(3), maximum: 5)
fetch(_ id: Id) -> Result<Item, NetworkError> { ... }
```

the value `retry(every: Duration(...), maximum: 5)` is formed statically.
The retry loop and delay behavior are runtime operations.

## 2. When static reduction is required

After ordinary attribute type checking and canonical target formation, the
compiler determines whether an application has an applicable privileged/static
consumer.

The privileged consumers are:

```text
LayoutDerive
ImplementationDerive
RegistrationDerive
DynamicBehavior
DynamicClassBehavior
```

and any separately specified compiler derivation that consumes the attribute
during declaration formation.

If at least one such consumer is selected, the complete configuration value
must reduce to `Reduced(value)` in the ordinary static evaluator before the
first privileged hook executes.

A closed application may not remain `Symbolic`, `Dynamic`,
`BudgetExceeded`, or otherwise unresolved.

**ATTR-PRIVILEGED-STATIC.** Publication-affecting configuration is a closed
static Telos value.

## 3. Passive metadata lane

An attribute that conforms only to `Attribute`, and which has no static
consumer for the current declaration, may retain the existing runtime
attachment/materialization behavior.

This compatibility lane does not grant access to compiler declaration
capabilities and does not participate in layout, implementation, registration,
or mediation topology.

A future tightening may require all declaration metadata to be static, but that
is not required by this amendment.

## 4. No fallback

If a privileged application cannot reduce statically, compilation fails.

For example:

```telos
let delay = runtimeConfig.retryDelay

@retry(every: delay, maximum: 5) // invalid
fetch(...) -> Item { ... }
```

must produce `attribute.non-static-configuration`.

The compiler must not silently attach `retry` as passive metadata and omit
its behavior.

## 5. Privileged hooks are not `const` callables

The privileged protocol requirements remain ordinary method declarations:

```telos
trait DynamicBehavior<R, Target> {
  bind(
    _ target: Target,
    _ context: DynamicContext<R, Target>,
  ) -> Unit
}
```

They are not declared `const`.

Ordinary `const` means that a value-level callable may execute statically and
at runtime with static/runtime agreement. Attribute hooks instead execute only
as compiler-owned declaration elaboration and receive capabilities that have no
ordinary runtime analogue.

The compiler recognizes the exact privileged protocol requirement and invokes
it in the attribute-elaboration stage.

## 6. Hook execution subset

A privileged hook may use all ordinary constructs admitted by static
evaluation, including deterministic control flow, immutable static data,
matching, arithmetic, exact static calls, and local evaluator state.

It additionally receives exact compiler-issued capability operations such as:

```text
reject
reserve
represent
transform
provide
publish
intercept
```

These operations append effects to the current declaration transaction. They
are not ordinary `const native` functions and do not establish a general
compile-time effect mechanism.

User-defined methods with the same names have no privilege.

## 7. Calls made by hooks

Calls from a hook to ordinary Telos helpers follow the normal static-call
rules:

- the target must resolve exactly;
- the body must be static-eligible;
- every required argument must be static;
- a call crossing a package boundary requires a declared `const` callee;
- ordinary forbidden effects remain forbidden.

Within a package, normal inferred static eligibility applies.

Therefore attribute staging does not create a back door around
`SE-CONST-BOUNDARY`.

## 8. Forbidden configuration observations

Publication-affecting configuration may not depend on runtime-only facts such
as:

- filesystem, network, process environment, or other I/O;
- wall or monotonic clocks;
- randomness;
- runtime mutable module state;
- class-instance identity;
- fibers, scheduler state, threads, or async execution;
- unresolved dynamic dispatch.

Runtime behavior installed by the attribute may use those facilities normally.

A feature-gate attribute therefore freezes a key:

```telos
@featureGate(key: "new-ranking")
```

and the installed runtime interceptor may later ask the live feature service
whether that key is enabled.

## 9. Diagnostics

`attribute.non-static-configuration` is the attribute-facing diagnostic for
a privileged application that cannot reduce. It should retain the underlying
static cause, for example:

```text
attribute.non-static-configuration:
@retry configuration must be a closed static value

caused by:
static.callee-not-const:
Duration.seconds(_) is not declared const across this package boundary
```

Budget, cycle, and cancellation outcomes remain distinct and deterministic.

## 10. Invariants

| ID | Rule |
|---|---|
| ATTR-STAGE-THREE | construction, elaboration, and runtime execution are distinct stages |
| ATTR-STATIC-BEFORE-HOOK | required configuration reduces before privileged hook execution |
| ATTR-HOOK-NOT-CONST | privileged protocol methods are compiler-staged, not source `const` contracts |
| ATTR-HOOK-STATIC-SUBSET | hook computation reuses the ordinary static subset |
| ATTR-HOOK-SCOPED-EFFECTS | only exact compiler-issued contexts add declaration effects |
| ATTR-RUNTIME-CHOICE | runtime data may choose what installed behavior does, never whether frozen topology exists |
