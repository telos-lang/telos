# `unimplemented()`

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the reserved `unimplemented()` source form, its typing,
control-flow effect, lexical context, and runtime `Unimplemented` raise.

## 1. Meaning

`unimplemented()` states that the currently executing declared behavior exists
but its implementation is intentionally incomplete.

It is a development/stub signal. It does not mean that the operation is
semantically unsupported.

```telos
parse() -> Node {
  unimplemented()
}
```

## 2. Source form

The canonical form is exactly:

```telos
unimplemented()
```

It accepts no explicit arguments.

The unqualified spelling `unimplemented` is compiler-owned in callable
position. It is not an ordinary module function, binding, or first-class value.

Therefore:

- `let f = unimplemented` is invalid;
- a local, parameter, or module function cannot shadow/redeclare the reserved
  unqualified form;
- `unimplemented(1)` and labeled-argument variants are invalid;
- an explicit receiver send such as `object.unimplemented()` is ordinary
  dispatch and is not this intrinsic.

**UNIMPL-RESERVED.** Only the unqualified zero-argument call form is intrinsic.

## 3. Static type and flow

`unimplemented()` has static type `Never`.

It has no normal continuation. The semantic checker therefore treats a reached
call as terminating for branch joins, definite-return/assignment analysis,
match typing, refinement, and reachability.

```telos
let value =
  if available {
    compute()
  } else {
    unimplemented()
  }
```

The expression above has the type of `compute()`.

**UNIMPL-NEVER.** `unimplemented() : Never`.

**UNIMPL-TERMINATES.** A reached `unimplemented()` has no normal source-level
continuation.

## 4. Required lexical context

The intrinsic requires an enclosing authored member or module-function context.

That context supplies the declaration identity needed to construct the
structured runtime failure.

A lexically nested closure retains the enclosing member's intrinsic context.

A top-level expression with no member/module-function context cannot use
`unimplemented()`.

**UNIMPL-CONTEXT.** The intrinsic is well-formed only where an enclosing
member/module-function context is available.

## 5. Structured runtime raise

Reaching the intrinsic at runtime constructs and raises:

```telos
data Unimplemented(
  holder: TypeDescriptor,
  selector: Selector,
)
```

The source program supplies neither field.

- `holder` is the declaring holder of the executing implementation, not
  necessarily the runtime class of the receiver.
- `selector` is the selector of the executing authored behavior.
- for module functions, the runtime uses the canonical hidden module receiver
  when necessary to reify the exact synthetic module-behavior holder.

The structured value is delivered through the ordinary guest raise/unwind
plane. It is not a fatal VM fault. The current guest-raise/class boundary is
specified by [Runtime errors and guest raises](../diagnostic/error-model.md), and
`TypeDescriptor` by [Runtime typing reflection](../reflection/runtime-typing.md).

**UNIMPL-HOLDER.** `Unimplemented.holder` denotes the declaring holder of the
executing implementation.

**UNIMPL-SELECTOR.** `Unimplemented.selector` denotes the executing authored
selector.

**UNIMPL-STRUCTURED.** Reaching `unimplemented()` raises a structured
`Unimplemented` value; it does not return a sentinel.

## 6. Operators

`unimplemented()` never means bilateral-operator decline.

If a direct or reflected operator candidate reaches `unimplemented()`, the
structured `Unimplemented` raise propagates. The other orientation is not
attempted merely because implementation is missing.

**UNIMPL-NO-DECLINE.** `unimplemented()` never participates in operator
fallback.

## 7. Static evaluation

If static evaluation reaches `unimplemented()`, no static value is produced.
The current static evaluator reports a static raise. An untaken branch
containing the intrinsic does not fail merely because the syntax is present.

## 8. Relationship to other bottom intrinsics

- [`unsupported()`](unsupported.md) is an intentional capability refusal and
  may decline a bilateral operator candidate.
- [`unreachable()`](unreachable.md) is a fatal invariant violation and does
  not enter the guest raise plane.

`Unimplemented` and `Unsupported` are distinct structured surface types.

## 9. Normative invariants

| ID | Rule |
|---|---|
| UNIMPL-RESERVED | only the unqualified zero-argument call form is intrinsic |
| UNIMPL-NEVER | the intrinsic has static type `Never` |
| UNIMPL-TERMINATES | a reached intrinsic has no normal continuation |
| UNIMPL-CONTEXT | an enclosing member/module-function context is required |
| UNIMPL-HOLDER | the raised payload records the declaring holder |
| UNIMPL-SELECTOR | the raised payload records the executing selector |
| UNIMPL-STRUCTURED | runtime execution raises a structured `Unimplemented` value |
| UNIMPL-NO-DECLINE | operator dispatch never treats it as candidate refusal |
