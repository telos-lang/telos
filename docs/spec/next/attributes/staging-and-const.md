# Attribute staging and the `const` boundary

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: the boundary between ordinary static evaluation,
compiler-staged attribute elaboration, and runtime behavior.

This document depends on the current static-evaluation owner
[Static Evaluation](../../lang/typing/static-evaluation.md). Attribute staging
reuses that evaluator and its value, call, budget, dependency, and
materialization rules. It adds only scoped compiler-issued attribute
capabilities; it does not define another compile-time language or static value
domain.

## 1. Three distinct stages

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

For:

```telos
@retry(every: 13s, maximum: 5)
fetch(_ id: Id) -> Result<Item, NetworkError> { ... }
```

`13s` has the ordinary binding-backed suffix meaning `s(13)`. If the
resolved `s` binding is statically callable, the complete `retry` value is
reduced during declaration elaboration. Waiting, failure observation and
repeated `proceed()` calls remain runtime behavior.

## 2. Static reduction requirement

After ordinary attribute type checking and canonical target formation, the
compiler determines whether an application has an applicable privileged/static
consumer:

```text
LayoutDerive
ImplementationDerive
RegistrationDerive
DynamicBehavior
DynamicClassBehavior
```

A separately specified compiler derivation that consumes the attribute during
declaration formation is also a static consumer.

If any such consumer is selected, the complete attribute configuration must
finish as `Reduced(value)` before the first privileged hook executes. A
closed application may not remain symbolic, dynamic, budget-exceeded, or
otherwise unresolved.

**ATTR-PRIVILEGED-STATIC.** Publication-affecting configuration is a closed
static Telos value.

## 3. Passive metadata lane

An application with no privileged/static consumer may retain the existing
runtime attachment/materialization behavior. This compatibility lane grants no
compiler declaration capability and cannot affect layout, implementation,
registration, or mediation topology.

Static passive metadata is preferred for artifact persistence and deterministic
reflection, but this proposal does not require all passive values to become
static immediately.

## 4. No static fallback

If privileged configuration cannot reduce statically, compilation fails with
`attribute.non-static-configuration`.

The compiler never degrades an intended privileged application to passive
metadata merely because static reduction failed.

## 5. Hooks are compiler-staged, not `const`

Privileged requirements remain ordinary methods:

```telos
trait DynamicBehavior<R, Target> {
  bind(
    _ target: Target,
    _ context: DynamicContext<R, Target>,
  ) -> Unit
}
```

They are not declared `const`. Ordinary `const` is a value-level
static/runtime agreement contract. Attribute hooks execute only in
compiler-owned declaration elaboration and receive capabilities with no
ordinary runtime analogue.

## 6. Hook execution subset

Hook bodies use the ordinary static-expression subset plus the following
compiler-issued effects:

```text
reject
reserve
represent
transform
provide
publish
intercept
```

These operations append normalized effects to the current declaration
transaction. They are not ordinary `const native` calls. User declarations
with the same selector names acquire no privilege.

Calls from hooks to ordinary Telos helpers obey normal exact-resolution,
static-eligibility, cross-package `const`, deterministic budget, and
dependency rules.

## 7. Numeric suffixes

Binding-backed numeric suffixes keep their ordinary call semantics:

```text
13s ≡ s(13)
5m  ≡ m(5)
```

A suffix in privileged configuration is static exactly when its desugared
ordinary call is static. Aliases and shadowing use ordinary lexical/module
resolution; there is no global unit registry or attribute-specific suffix
resolver.

The native `i`/`j`/`k` algebraic suffix path remains distinct.

## 8. Runtime information

Publication-affecting configuration may not depend on runtime I/O,
environment/process state, clocks, randomness, mutable global state,
class-instance identity, scheduler state, or unresolved dynamic dispatch.

Installed runtime behavior may use those facilities normally. For example a
feature-gate attribute freezes a key while its runtime interceptor consults the
live feature service.

## 9. Diagnostics

`attribute.non-static-configuration` retains the underlying static failure
and the original source span. A suffix source such as `13s` therefore reports
the ordinary call failure for `s(13)` without losing the written suffix
location.

## 10. Invariants

| ID | Rule |
|---|---|
| ATTR-STAGE-THREE | construction, elaboration, and runtime execution are distinct stages |
| ATTR-STATIC-BEFORE-HOOK | required configuration reduces before privileged hook execution |
| ATTR-HOOK-NOT-CONST | privileged protocol methods are compiler-staged rather than source `const` contracts |
| ATTR-HOOK-STATIC-SUBSET | hook computation reuses the ordinary static subset |
| ATTR-HOOK-SCOPED-EFFECTS | only exact compiler-issued contexts add declaration effects |
| ATTR-SUFFIX-ORDINARY-CALL | suffix configuration has the same static semantics as its ordinary-call desugaring |
| ATTR-RUNTIME-CHOICE | runtime data may choose what installed behavior does, never whether frozen topology exists |
