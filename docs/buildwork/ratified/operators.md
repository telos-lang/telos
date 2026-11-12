# Bilateral operators and reflected dispatch

Status: draft amendment to the future proposal.

Builds on `core-traits.md`, `selectors.md`, `route-sets.md`, `typed-dispatch.md`, `core-errors.md`, and `reified-types.md`.

This specification defines the relationship between binary operator syntax, direct operator capabilities such as `Add<R>`, reflected selectors such as `+(from)`, route-set selection, and `unsupported()`.

## Model

A bilateral operator expression is compiler-owned orchestration over ordinary typed routes. It does not introduce another method namespace, another overload mechanism, or another trait-dispatch mechanism.

For addition:

```telos
left + right
```

has two possible candidates:

```telos
left.+(right)              // direct candidate:    #+(_)
right.+(from: left)        // reflected candidate: #+(from)
```

`#+(_)` and `#+(from)` are distinct exact selectors.

An explicit send remains an explicit send:

```telos
left.+(right)
right.+(from: left)
```

Neither explicit form performs bilateral fallback.

### OPERATOR-EXACT-SELECTORS

Every candidate is an ordinary exact selector with an ordinary route set. Operator syntax never creates an untyped operation.

For `+`:

```text
direct selector     #+(_)
reflected selector  #+(from)
```

The canonical selector spelling follows `selectors.md`; labels do not contain a trailing colon.

### OPERATOR-REGISTRY

The compiler owns a finite mapping from operator syntax to its candidate strategy.

An operator may have:

1. only a direct selector;
2. a direct selector plus a distinct reflected selector; or
3. a direct selector plus a swapped invocation of the same selector with a specified result adaptation.

Addition uses strategy 2.

`<=>` uses strategy 3: the reflected candidate invokes `<=>(_)` with the operands swapped and reverses the returned `Ordering`. It therefore has no `<=>(from)` selector.

Unary operators have no reflected candidate.

## Capability traits

The direct addition capability is:

```telos
trait Add<R> {
  type Output
  +(_ other: R) -> Self::Output
}
```

The same pattern is used by binary operator capabilities whose result or right-hand operand is not intrinsically fixed.

### OP-TRAIT-DIRECT

`Add<R>` constrains the direct selector `#+(_)` only.

It does not require, declare, install, synthesize, or select `#+(from)`.

The corresponding reflected capability is a separate trait:

```telos
trait RAdd<L> {
  type Output
  +(from left: L) -> Self::Output
}
```

`RAdd<L>` constrains `#+(from)` only. Direct and reflected conformances are
independent. The other heterogeneous binary operators follow the same pattern,
such as `Sub<R>` with `RSub<L>` and `Mul<R>` with `RMul<L>`. Unary operators
have no reflected capability.

This preserves the core-trait rule that traits are generic bounds and semantic contracts, not alternate dispatch paths.

### OP-TRAIT-OUTPUT

For:

```telos
T |= Add<R, Output = O>
```

the effective direct route set of `T` at `#+(_)` must cover argument type `R` with a result that satisfies `O`.

Ordinary route-set variance, coverage, generic instantiation, and conditional-entry rules establish this witness.

For example:

```telos
class Timestamp {
  +(_ duration: Duration) -> Timestamp { ... }
}

impl Add<Duration> for Timestamp {
  type Output = Timestamp
}
```

The reflected result follows the same rule: `T |= RAdd<L, Output = O>` means
the effective `#+(from)` route on `T` covers left operands of type `L` with a
result satisfying `O`.

### OP-TRAIT-LAW

Conformance to `Add<R>` claims that the direct operation semantically supports admitted `R` operands.

Conformance to `RAdd<L>` makes the corresponding claim for the reflected
operation and admitted `L` operands.

A conforming implementation that deliberately declines an admitted operand using `unsupported()` violates the semantic capability law, just as an `Eq` implementation may violate equivalence laws without creating an ill-typed program.

The runtime behavior of such a violation remains defined by this specification.

Ordinary operation failures are not declines. Overflow, division by zero, domain errors, resource errors, and user-raised errors propagate normally.

## Candidate ordering

Both operands are evaluated exactly once, left to right, before candidate selection.

Candidate ordering uses the operands' exact reified runtime types within the captured `DispatchWorld`.

### OP-REFLECTED-SUBCLASS-FIRST

When the right operand's exact class is a strict subclass of the left operand's exact class, an applicable reflected candidate is probed before the direct candidate.

This gives a more specialized right-hand type an opportunity to implement mixed operations unknown to the ancestor.

Otherwise the direct candidate is probed first.

Conceptually:

```text
if exactType(right) is a strict nominal subtype of exactType(left):
    reflected
    direct
else:
    direct
    reflected
```

A candidate that is statically impossible may be omitted without changing the semantics.

This ordering affects only candidate priority. Selection inside either candidate's route set follows the ordinary route-set rules.

## Candidate probing

A candidate probe performs:

```text
exact selector lookup
→ conditional applicability
→ route generic instantiation
→ route-set arm admission
→ least-arm selection
→ invocation
```

All behavior-sensitive stages use the operator expression's captured `DispatchWorld`.

### OP-PROBE-NO-ENTRY

If the candidate has no applicable exact entry, the candidate declines.

A missing direct candidate does not immediately produce `MessageNotUnderstood`; bilateral dispatch proceeds to the reflected candidate.

### OP-PROBE-NO-ARM

If an entry exists but no arm in its effective route set admits the evaluated operand, the candidate declines.

It does not raise the ordinary route-set `TypeError` while running as a bilateral probe.

The same explicit send outside a bilateral probe follows ordinary send rules.

### OP-PROBE-SELECTED-ARM

When several arms admit the operand, ordinary route-set least-arm selection chooses exactly one arm.

If that selected arm invokes `unsupported()`, the whole candidate declines.

The implementation never retries a less-specific arm from the same route set.

This preserves route-set specificity as semantic dispatch rather than exception-based overload fallback.

## `unsupported()`

`unsupported()` is an intrinsic control operation of static type `Never`.

It is not an `Unsupported` value and does not construct an error merely by being evaluated.

### OP-DECLINE-CONTEXT

Its behavior depends on the dynamic invocation context of the enclosing method.

Inside a bilateral candidate probe:

```text
unsupported()
→ terminate the candidate invocation
→ return the VM-internal decline marker
→ continue bilateral dispatch with the next candidate
```

Inside any ordinary invocation:

```text
unsupported()
→ raise Unsupported::Member(receiverType, selector)
```

This includes explicit operator sends:

```telos
a.+(b)
b.+(from: a)
```

### OP-DECLINE-NONLOCAL

A closure lexically inside an operator candidate that invokes `unsupported()` uses the language's existing non-local method-return mechanism and declines the enclosing candidate.

The decline marker cannot be intercepted by ordinary Telos code.

### OP-DECLINE-INTERNAL

The decline marker:

- has no Telos class or type;
- is not an inhabitant of `Any`;
- cannot be stored;
- cannot be compared;
- cannot be returned by user code;
- cannot appear in reflection;
- cannot appear in an artifact constant;
- cannot be caught as an `Error`.

Native implementations use the same internal decline channel.

## Exhaustion

If every candidate is absent or declines, the operator expression raises:

```telos
Unsupported::Operands(
  operator: #+(_),
  left: TypeDescriptor.of(left),
  right: TypeDescriptor.of(right),
)
```

The `operator` component records the canonical direct selector for the operator expression. The reflected selector is derivable from the compiler's operator registry where one exists.

### OP-ERROR-SEPARATION

`Unsupported::Member` represents failure of an explicitly invoked member.

`Unsupported::Operands` represents exhaustion of bilateral operator dispatch.

They are not interchangeable.

## Result typing

Operator typing chooses a site result before execution. Runtime fallback may not invalidate that type.

### OP-DIRECT-BOUND-RESULT

At a generic site proven by:

```telos
L |= Add<R, Output = O>
```

the result of:

```telos
left + right
```

is `O`, subject to any more precise ordinary static refinement already established by the operator checker.

`Add<R>` does not assert the existence of the reflected candidate.

### OP-REFLECTED-STATIC-SUB

When static analysis can prove that a reflected candidate can pre-empt or replace a direct candidate, its result must be a subtype of the operator site's result.

A violation is a compile-time error.

This generalizes the existing reflected-subclass result rule.

### OP-REFLECTED-CHECKED

When the reflected candidate is reachable only because of runtime type information or because the direct candidate dynamically declined, its returned value is checked against the operator site's reified expected result.

A mismatch raises the ordinary result `TypeError`.

No reflected operator can inject a value outside the statically promised result type.

## Route sets

A direct or reflected selector may itself be multi-arm:

```telos
data Complex<T>(re: T, im: T) {
  +(_ other: Complex<T>) -> Complex<T> { ... }
  +(_ other: Quaternion<T>) -> Quaternion<T> { ... }

  +(from other: T) -> Complex<T> { ... }
}
```

Route selection happens independently inside the direct and reflected candidates.

A decline after selecting one arm declines that candidate as a whole:

```text
direct route set
  → select least arm
  → selected arm declines
  → reflected candidate

not:

direct route set
  → select least arm
  → selected arm declines
  → next direct arm
```

## Explicit sends

The distinction between operator syntax and sends is intentional:

```telos
a + b
```

is bilateral.

```telos
a.+(b)
```

is an ordinary send of `#+(_)`.

```telos
b.+(from: a)
```

is an ordinary send of `#+(from)`.

Consequently, `unsupported()` in either explicit send raises `Unsupported::Member`; it cannot silently invoke the other operand.

Reflection, `perform`, `Method`, `Family`, and proxies likewise observe the individual selectors. They do not implicitly reconstruct the bilateral operator expression.

## Generic example

```telos
sum<A, B>(_ a: A, _ b: B) -> <A as Add<B>>::Output
  where A |= Add<B>
{
  a + b
}
```

The bound proves the direct capability and the result type.

A runtime reflected candidate may participate according to bilateral dispatch, but it cannot widen the promised result.

## Invariants

| ID | Statement |
|---|---|
| OPERATOR-EXACT-SELECTORS | direct and reflected candidates use ordinary exact selectors |
| OPERATOR-REGISTRY | the compiler explicitly defines each operator's reflection strategy |
| OP-TRAIT-DIRECT | `Add<R>` constrains only the direct selector |
| OP-TRAIT-REFLECTED | `RAdd<L>` constrains only the reflected selector |
| OP-TRAIT-OUTPUT | the corresponding direct or reflected route witnesses the associated `Output` |
| OP-TRAIT-LAW | a direct or reflected trait claims support for its admitted operand domain |
| OP-REFLECTED-SUBCLASS-FIRST | a strict RHS subclass gets reflected priority |
| OP-PROBE-NO-ENTRY | missing candidate entry declines |
| OP-PROBE-NO-ARM | an operator-probe route miss declines rather than raising |
| OP-PROBE-SELECTED-ARM | a selected arm's decline abandons the candidate, not merely the arm |
| OP-DECLINE-CONTEXT | `unsupported()` declines only in bilateral probe context |
| OP-DECLINE-INTERNAL | decline is not a Telos value |
| OP-ERROR-SEPARATION | explicit-member failure and bilateral exhaustion use different `Unsupported` variants |
| OP-DIRECT-BOUND-RESULT | an `Add<R>` bound determines the generic direct result contract |
| OP-REFLECTED-STATIC-SUB | statically reachable reflected results preserve the site result |
| OP-REFLECTED-CHECKED | dynamically reached reflected results are checked |
