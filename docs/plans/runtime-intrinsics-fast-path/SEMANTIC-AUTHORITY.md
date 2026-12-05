# Semantic authority and eligibility

## 1. Intrinsic eligibility is checker/lowering-owned

`telos-core` must not infer an intrinsic from:

- selector spelling;
- source owner name text;
- nominal type text;
- a primitive function pointer;
- an inline-cache hit;
- a successful previous execution.

Semantic analysis/lowering publishes the eligibility fact.

## 2. Required proof

A runtime-intrinsic projection should contain enough evidence to answer:

1. Which canonical callable/operation was selected?
2. Why is that selection legal at this site?
3. Which operand shape is proven?
4. Which runtime facts can invalidate the proof?
5. Which generic/conformance/caller-authority obligations remain?
6. What exact slow path preserves semantics on miss?

Conceptually:

```rust
struct RuntimeIntrinsicLoweringSpec {
    intrinsic: RuntimeIntrinsicId,
    callable: CallableId,
    authority: RuntimeIntrinsicAuthoritySpec,
    operand_shape: RuntimeIntrinsicOperandShape,
    fallback: RuntimeIntrinsicFallbackSpec,
}
```

## 3. Numeric operators

Numeric operator intrinsic lowering consumes LANG003 bilateral plans.

First-slice eligibility:

- exactly one executable bilateral orientation;
- exact selected canonical callable identity;
- exact supported operand domain;
- canonical numeric kernel registered for that callable;
- no unresolved interception/call-environment behavior the kernel would bypass;
- runtime invalidation rule representable by a cheap guard.

If both direct and reflected candidates remain semantically live, keep the site generic in the first implementation.

## 4. Native primitive mapping

Add a runtime-intrinsic mapping separate from `NativeIntrinsicId`.

For native operations this may be generated from primitive metadata:

```text
PrimitiveKey / exact typed arm
  -> RuntimeIntrinsicId
```

Validation must ensure:

- owner/side/selector/typed-arm identity matches;
- arity and declared types agree with the intrinsic descriptor;
- expected effects/raises contract is compatible;
- the registered runtime kernel corresponds to the same canonical primitive.

## 5. Source wrappers

Source-authored standard-library wrappers require a stronger proof than "same selector".

For a future `List.size -> rawLength` intrinsic, publish a checker/compiler-owned certificate tied to:

- canonical callable identity;
- exact semantic body identity/fingerprint;
- exact target of the wrapper operation;
- absence of extra observable behavior.

If the source body changes, the certificate must fail and generic compilation must continue.

No public source syntax is required for the first implementation.

## 6. Interaction with effects

Intrinsic execution may bypass callable activation, so effect/control metadata must be explicit.

First-wave scalar intrinsics should be pure or have tightly specified VM-local effects.

Defer operations that depend on:

- arbitrary callbacks;
- scheduling;
- IO;
- reflection;
- dynamic interception;
- mutation with complex barriers;
- non-local control.

Collection mutation can be added later only when the intrinsic reuses the same storage/GC/write-barrier helper as the native primitive.

## 7. Generic/conformance evidence

An exact callable is not sufficient if its semantics depend on runtime type/conformance environments.

Eligibility classes:

```text
NoEnvironment
ReusableClosedEnvironment
InvocationDependentEnvironment
```

Start with `NoEnvironment`.

If an intrinsic requires invocation-dependent evidence, use RTO-004 selected activation until there is a specific design proving that the kernel can consume the evidence directly.

## 8. Interception and checked boundaries

Do not intrinsic-lower a call if doing so would skip a language-visible interception or checked boundary unless the semantic authority explicitly states that the intrinsic operation is outside/inside those mechanisms exactly as required.

RIF removes execution overhead, not semantic boundaries.
