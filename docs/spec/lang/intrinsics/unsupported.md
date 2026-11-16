# `unsupported()`

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the reserved `unsupported()` source form, its typing,
ordinary structured refusal, and its bilateral-operator candidate-decline
semantics.

## 1. Meaning

`unsupported()` states that the currently executing operation intentionally
does not support this receiver/operand case.

It is a legitimate runtime capability refusal, not an unfinished
implementation marker.

```telos
convert(_ value: Input) -> Output {
  if canConvert(value) {
    return doConvert(value)
  }
  unsupported()
}
```

## 2. Source form

The canonical form is exactly:

```telos
unsupported()
```

It accepts no explicit arguments.

The unqualified spelling is compiler-owned in callable position. It is not an
ordinary module function or first-class value.

Therefore:

- `let f = unsupported` is invalid;
- locals, parameters, and module functions cannot shadow/redeclare the
  reserved unqualified form;
- `unsupported(1)` and labeled-argument variants are invalid;
- `object.unsupported()` remains an ordinary receiver send.

**UNSUPPORTED-RESERVED.** Only the unqualified zero-argument call form is
intrinsic.

## 3. Static type and flow

`unsupported()` has static type `Never`.

A reached call has no normal source-level continuation and participates in
branch/match joins, definite-return/assignment analysis, refinement, and
reachability as bottom.

**UNSUPPORTED-NEVER.** `unsupported() : Never`.

**UNSUPPORTED-TERMINATES.** A reached `unsupported()` has no normal
source-level continuation.

## 4. Required lexical context

The intrinsic requires an enclosing authored member or module-function context
so the runtime can recover its lexical receiver/selector metadata.

A nested closure retains that lexical intrinsic context.

If the retained home invocation is no longer live when the closure later calls
`unsupported()`, the call is an ordinary refusal; it cannot revive an old
operator probe.

**UNSUPPORTED-CONTEXT.** The intrinsic is well-formed only where an enclosing
member/module-function context is available.

## 5. Ordinary member refusal

Outside a live bilateral candidate probe owned by the exact executing
invocation, `unsupported()` raises:

```telos
data Unsupported {
  Member(
    receiver: TypeDescriptor,
    selector: Selector,
  )

  Operands(
    operator: Selector,
    left: TypeDescriptor,
    right: TypeDescriptor,
  )
}
```

The ordinary case constructs `Unsupported::Member`:

- `receiver` is the runtime type descriptor of the lexical receiver;
- `selector` is the executing member selector.

The structured value enters the ordinary guest raise/unwind plane. It is data,
not an `Error` subclass; the current raise boundary is specified by
[Runtime errors and guest raises](../diagnostic/error-model.md), and its
`TypeDescriptor` fields by
[Runtime typing reflection](../reflection/runtime-typing.md).

**UNSUPPORTED-MEMBER.** Ordinary execution raises
`Unsupported::Member(receiver, selector)`.

## 6. Bilateral operator candidate decline

Language-level bilateral operator evaluation may enter a direct or reflected
candidate under a VM-owned probe.

If the exact live invocation that owns that probe reaches `unsupported()`,
the intrinsic does **not** construct `Unsupported::Member`. It terminates that
candidate through a private operator-decline control transfer, allowing the
bilateral dispatcher to try the other orientation.

Conceptually:

```text
candidate invocation
    -> unsupported()
    -> private operator decline
    -> dispatcher resumes at the candidate's decline continuation
```

The decline is not a Telos value. It has no class or surface type, cannot be
stored/reflected/caught, and cannot escape the VM control stack.

Ownership is exact:

- only the probe owned by the intrinsic context's live home invocation can
  consume the decline;
- an unrelated probe cannot consume it;
- an escaped closure whose home invocation is no longer live raises ordinary
  `Unsupported::Member`;
- native candidate bodies use the same private decline boundary rather than a
  surface sentinel.

**UNSUPPORTED-PROBE.** A live owning bilateral probe consumes
`unsupported()` as a private candidate decline.

**UNSUPPORTED-INTERNAL.** The decline control result is never a Telos value.

**UNSUPPORTED-PROBE-OWNERSHIP.** Only the exact live candidate invocation that
owns a probe can decline through it.

## 7. Explicit sends are ordinary

Bilateral syntax and explicit sends are different operations.

```telos
left + right
```

may establish a bilateral candidate probe.

By contrast:

```telos
left.+(right)
right.+(from: left)
```

are ordinary sends. If their selected body reaches `unsupported()`, they
raise `Unsupported::Member`; they do not initiate the opposite orientation.

**UNSUPPORTED-EXPLICIT-SEND.** Explicit member sends never acquire bilateral
fallback merely because the body executes `unsupported()`.

## 8. No less-specific arm retry

Route selection for one orientation completes before the selected
implementation runs.

If the selected arm executes `unsupported()`, the whole current orientation
declines. Dispatch does not retry a less-specific arm of the same selector.

An entry/admission failure that occurs *before* a bilateral candidate member is
entered may itself decline the candidate under the bilateral probe rules; that
is separate from executing this intrinsic.

**UNSUPPORTED-NO-ARM-FALLTHROUGH.** A selected arm's refusal declines the
orientation, not to another arm of the same route set.

See [Route Sets](../dispatch/route-sets.md).

## 9. Exhaustion

If every eligible direct/reflected orientation is absent, inadmissible, or
declines, bilateral evaluation raises:

```telos
Unsupported::Operands(
  operator: directSelector,
  left: TypeDescriptor.of(left),
  right: TypeDescriptor.of(right),
)
```

The operands are recorded in original source order.

The reflected selector is derivable from the operator model and is not part of
the surface payload.

**UNSUPPORTED-EXHAUSTED.** Exhausting bilateral candidates raises
`Unsupported::Operands`.

## 10. Static evaluation

If static evaluation directly reaches `unsupported()`, it produces no static
value; the current evaluator reports a static raise. Operator-specific runtime
decline remains a runtime dispatch/control mechanism.

## 11. Relationship to the other bottom intrinsics

- [`unimplemented()`](unimplemented.md) reports missing implementation and
  never declines.
- [`unreachable()`](unreachable.md) is a fatal invariant violation and never
  declines.

## 12. Normative invariants

| ID | Rule |
|---|---|
| UNSUPPORTED-RESERVED | only the unqualified zero-argument call form is intrinsic |
| UNSUPPORTED-NEVER | the intrinsic has static type `Never` |
| UNSUPPORTED-TERMINATES | a reached intrinsic has no normal continuation |
| UNSUPPORTED-CONTEXT | an enclosing member/module-function context is required |
| UNSUPPORTED-MEMBER | ordinary execution raises `Unsupported::Member` |
| UNSUPPORTED-PROBE | an owning bilateral probe consumes the call as candidate decline |
| UNSUPPORTED-INTERNAL | candidate decline is private VM control, not a Telos value |
| UNSUPPORTED-PROBE-OWNERSHIP | only the exact live owner invocation may decline its probe |
| UNSUPPORTED-EXPLICIT-SEND | explicit sends do not gain bilateral fallback |
| UNSUPPORTED-NO-ARM-FALLTHROUGH | refusal does not retry a less-specific arm |
| UNSUPPORTED-EXHAUSTED | bilateral exhaustion raises `Unsupported::Operands` |
