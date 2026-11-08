# Bottom-producing control intrinsics

Status: proposed.

This specification defines the Telos intrinsic operations:

```telos
unimplemented()
unsupported()
unreachable()
```

All three terminate the current source-level continuation and have static type `Never`.

Their runtime meanings are intentionally different.

It builds on:

- `core-errors.md`;
- `errors.md`;
- `route-sets.md`;
- `core-traits.md`;
- `reflection.md`;
- `reflection-metadata.md`;
- the reflected-operator specification.

---

# 1. Purpose

Telos distinguishes three fundamentally different reasons why an executable path does not continue normally:

```text
unimplemented()
    a declared operation exists but its implementation is missing

unsupported()
    the current receiver/operand combination intentionally does not
    support the requested operation

unreachable()
    execution has entered a state the program declares impossible
```

These distinctions affect diagnostics, catchability, bilateral operator dispatch and tooling.

They must not be collapsed into one generic exception or panic facility.

---

# 2. Intrinsic definitions

The three forms are compiler/runtime intrinsics.

Their conceptual signatures are:

```telos
intrinsic unimplemented() -> Never
intrinsic unsupported() -> Never
intrinsic unreachable() -> Never
```

These signatures describe their type-system behavior. They are not ordinary Telos source implementations.

There is no source body equivalent to:

```telos
unimplemented() -> Never { ... }
```

because their semantics require compiler/VM execution context.

---

# 3. They are not ordinary global functions

The spellings:

```telos
unimplemented()
unsupported()
unreachable()
```

are intrinsic call forms.

They do not denote first-class global function values.

Therefore the following is invalid:

```telos
let f = unsupported
```

as is shadowing or redefining an intrinsic:

```telos
unsupported() -> Int { 42 }
```

The intrinsic names are reserved in callable position.

They cannot be:

- overloaded;
- imported from another package;
- replaced by local bindings;
- reflected as ordinary global callable objects;
- assigned;
- passed as values.

This keeps their control-flow semantics independent of ordinary dynamic dispatch.

---

# 4. Static type

Every intrinsic has type:

```telos
Never
```

Thus:

```telos
unimplemented() : Never
unsupported()   : Never
unreachable()   : Never
```

`Never` is the bottom type for normal expression typing.

Consequently, each intrinsic is valid in a context expecting any result type.

For example:

```telos
parse() -> Node {
  unimplemented()
}
```

and:

```telos
convert() -> Target {
  unsupported()
}
```

and:

```telos
decode() -> Instruction {
  unreachable()
}
```

need no fictitious return value.

---

# 5. Control-flow typing

All three forms are terminators.

After:

```telos
unimplemented()
```

or:

```telos
unsupported()
```

or:

```telos
unreachable()
```

the current source-level continuation is unreachable.

The checker therefore uses them in:

- definite return analysis;
- definite assignment analysis;
- branch result typing;
- match typing;
- flow refinement;
- reachability analysis.

For example:

```telos
let value =
  if available {
    compute()
  } else {
    unimplemented()
  }
```

has the type of `compute()`.

---

# 6. Overview of runtime semantics

| Intrinsic | Meaning | Catchable | Ordinary execution | Bilateral operator probe |
|---|---|---:|---|---|
| `unimplemented()` | implementation missing | yes | raises `Unimplemented` | raises `Unimplemented` |
| `unsupported()` | operation intentionally unsupported | yes, when surfaced as an Error | raises `Unsupported::Member` | declines current candidate |
| `unreachable()` | invariant violation | no | fatal trap | fatal trap |

Only `unsupported()` has operator-probe-specific behavior.

---

# 7. `unimplemented()`

## 7.1 Meaning

`unimplemented()` declares:

> The current member is part of the program's declared API or behavior, but its implementation has not yet been provided.

It is primarily a development, bootstrapping and deliberate-stub mechanism.

It does **not** mean that the operation is permanently unsupported.

---

# 8. `Unimplemented`

The corresponding structured error is:

```telos
data Unimplemented(
  holder: TypeDescriptor,
  selector: Selector,
)

impl Error for Unimplemented {
  message -> String {
    "\(holder).\(selector) is not implemented"
  }
}
```

`holder` identifies the type that declares the member whose implementation is missing.

It is not necessarily the runtime class of the receiver.

`selector` identifies the member being executed.

---

# 9. Frame-derived `unimplemented()` context

An invocation such as:

```telos
unimplemented()
```

constructs its `Unimplemented` payload from compiler/VM member context.

Conceptually:

```telos
Unimplemented(
  holder: currentDeclaringHolder,
  selector: currentSelector,
).raise()
```

The source program does not manually supply these fields.

The declaring holder must agree with the holder used by method reflection for the executing implementation.

---

# 10. `unimplemented()` is always an Error path

`unimplemented()` never performs operator decline.

Even when executed from a binary operator candidate:

```telos
+(_ other: Number) -> Number {
  unimplemented()
}
```

the expression:

```telos
a + b
```

raises `Unimplemented`.

Telos does not proceed to a reflected candidate.

This is intentional.

A missing implementation is an implementation defect or deliberate stub, not evidence that the receiver rejects the operand.

Allowing reflected fallback would hide the missing implementation.

---

# 11. Catching `Unimplemented`

`Unimplemented` conforms to the ordinary `Error` model and may be caught through the normal typed error mechanisms.

This allows development tools and tests to distinguish:

```text
not implemented yet
```

from:

```text
legitimately unsupported
```

No common `UnsupportedOrUnimplemented` grouping trait is implied.

The two are semantically separate.

---

# 12. `unsupported()`

## 12.1 Meaning

`unsupported()` declares:

> The currently executing operation intentionally does not support this receiver, operand combination or execution case.

It is a legitimate runtime capability answer.

It does not imply unfinished implementation work.

---

# 13. `Unsupported`

The corresponding structured error family is:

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

impl Error for Unsupported {
  message -> String {
    match self {
      Unsupported::Member(r, s) =>
        "\(r) does not support \(s)"

      Unsupported::Operands(o, l, r) =>
        "unsupported operands for \(o): \(l) and \(r)"
    }
  }
}
```

The cases have distinct meanings.

### `Unsupported::Member`

An explicitly invoked member does not support the requested operation.

### `Unsupported::Operands`

A bilateral operator site exhausted every eligible direct and reflected candidate.

---

# 14. Ordinary `unsupported()` execution

In an ordinary member invocation:

```telos
stream.seek(offset)
```

a body may execute:

```telos
unsupported()
```

The intrinsic raises:

```telos
Unsupported::Member(
  receiver: TypeDescriptor.of(stream),
  selector: #seek(_),
)
```

The receiver descriptor is the receiver's runtime type.

The selector is the executing member selector.

The program does not manually construct these values.

---

# 15. Bilateral operator decline

`unsupported()` has a special meaning when executed inside a member frame entered as a bilateral operator candidate probe.

For:

```telos
left + right
```

suppose the direct candidate enters:

```telos
left.+(right)
```

and executes:

```telos
unsupported()
```

The VM does **not** immediately construct or raise `Unsupported::Member`.

Instead, the current candidate terminates with an internal decline signal.

Conceptually:

```text
direct candidate
      ↓
unsupported()
      ↓
VM-internal DECLINE
      ↓
bilateral dispatcher continues
```

The reflected candidate may then be attempted.

---

# 16. Decline is not a Telos value

The bilateral decline signal:

- has no Telos class;
- has no Telos type;
- is not `Any`;
- is not `Never`;
- cannot be stored;
- cannot be returned as a value;
- cannot be compared;
- cannot be reflected;
- cannot be caught through `on(_)`;
- cannot be constructed by source code.

`Never` is the static type of the **source expression** `unsupported()`.

The VM-internal decline signal is an implementation mechanism for terminating the candidate frame.

These are separate concepts.

---

# 17. Exhausted bilateral operation

If every eligible direct and reflected candidate is:

- absent;
- inadmissible;
- rejected by an entry check;
- or explicitly declined with `unsupported()`;

then the bilateral operator as a whole raises:

```telos
Unsupported::Operands(
  operator: directOperatorSelector,
  left: TypeDescriptor.of(left),
  right: TypeDescriptor.of(right),
)
```

For:

```telos
left + right
```

the operator descriptor is:

```telos
#+(_)
```

The reflected selector is derivable from the compiler's operator registry and need not be stored separately in the error.

---

# 18. Explicit operator sends are ordinary calls

The syntax:

```telos
left + right
```

creates a bilateral operator site.

These do not:

```telos
left.+(right)
right.+(from: left)
```

They are explicit ordinary sends.

Therefore:

```telos
left.+(right)
```

whose selected body executes:

```telos
unsupported()
```

raises:

```telos
Unsupported::Member(...)
```

It does not attempt:

```telos
right.+(from: left)
```

Only language-level bilateral operator evaluation interprets `unsupported()` as candidate decline.

---

# 19. No route fallback within an orientation

Suppose:

```telos
+(_ other: Float) -> Number {
  unsupported()
}

+(_ other: Number) -> Number {
  ...
}
```

and normal route selection chooses the `Float` arm.

The intrinsic does not ask route dispatch to try another direct overload.

Instead:

```text
select +(_: Float)
      ↓
unsupported()
      ↓
decline whole direct orientation
      ↓
consider reflected orientation
```

The same rule applies to reflected route sets.

This preserves deterministic most-specific route selection.

---

# 20. Entry-check decline

A bilateral operator candidate does not need an explicit:

```telos
unsupported()
```

merely because its parameter type does not accept the current operand.

For:

```telos
+(_ other: Rational) -> Rational {
  ...
}
```

a non-`Rational` operand encountered during a bilateral probe causes the candidate's entry check to decline.

It does not raise an ordinary argument/type failure merely to participate in bilateral dispatch.

`unsupported()` is for a selected implementation that intentionally declines despite passing its entry conditions.

---

# 21. Closures and `unsupported()`

A lexically nested closure may execute `unsupported()` while the enclosing operator candidate frame is dynamically active.

In that case, `unsupported()` uses the existing non-local return mechanism to terminate the enclosing candidate.

For example:

```telos
+(_ other: Number) -> Number {
  let check = {
    if not accepts(other) {
      unsupported()
    }
  }

  check()
  compute(other)
}
```

When invoked during a bilateral probe, `unsupported()` exits the candidate, not merely the closure.

If a decline escapes beyond the dynamic extent of a valid operator probe boundary, it must not leak as an internal marker.

It is converted to the ordinary `Unsupported::Member` behavior.

---

# 22. `unsupported()` and trait witnesses

An operator trait witness such as:

```telos
impl Add<R> for L
```

or:

```telos
impl RAdd<L> for R
```

promises semantic coverage of the corresponding operand domain.

If such an implementation calls:

```telos
unsupported()
```

for a value admitted by the witness, the implementation violates the trait's capability law.

The runtime behavior remains defined and safe: bilateral dispatch may decline that candidate.

The type checker is not required to prove arbitrary implementation bodies incapable of such a law violation.

Tooling may diagnose obvious violations.

---

# 23. `unreachable()`

## 23.1 Meaning

`unreachable()` declares:

> Reaching this point violates an invariant assumed by the program.

It is not an ordinary recoverable error.

It is not a synonym for:

```telos
unsupported()
```

or:

```telos
unimplemented()
```

or an assertion/contract failure.

---

# 24. `unreachable()` has no Error type

There is intentionally no:

```telos
data Unreachable
```

and no:

```telos
on(Unreachable) { ... }
```

Reaching `unreachable()` is a fatal invariant violation.

The runtime aborts the current execution according to the Telos fatal-fault policy and emits a diagnostic.

It does not unwind as an `Error`.

---

# 25. Fatal diagnostic

A diagnostic should identify at least:

- the source location of `unreachable()`;
- the executing member/function where available;
- a bounded stack/origin trace where runtime policy permits.

Conceptually:

```text
fatal: unreachable code executed
  at parser.telos:84
  in Parser.parsePrimary()
```

The exact presentation is a tooling concern.

The semantic requirement is that the failure remains distinguishable from a catchable `Error`.

---

# 26. `unreachable()` is not undefined behavior

Executing:

```telos
unreachable()
```

must deterministically trap.

It does **not** grant the compiler permission to invoke arbitrary language-level undefined behavior if control reaches the intrinsic.

The optimizer may use its `Never` type and terminating nature for normal control-flow reasoning.

It must preserve the semantic requirement:

```text
if reached
    → fatal trap
```

unless compile-time reasoning proves the entire path impossible and removes it.

Telos does not acquire an implicit equivalent of an unchecked undefined-behavior primitive through `unreachable()`.

---

# 27. `unreachable()` inside bilateral operators

`unreachable()` never means candidate decline.

For example:

```telos
+(_ other: Number) -> Number {
  unreachable()
}
```

inside:

```telos
left + right
```

causes a fatal invariant violation.

The reflected candidate is not attempted.

This is required because the implementation has asserted:

> execution of this path is impossible

rather than:

> this operand pair is unsupported.

---

# 28. `unreachable()` versus contracts

A contract failure means that a runtime program condition was checked and found false.

For example:

```telos
require index >= 0
```

may produce a structured `ContractViolation`.

By contrast:

```telos
unreachable()
```

means that the program's internal reasoning says execution should never have reached that statement.

Expected invalid external input, ordinary precondition failures and recoverable state errors must not use `unreachable()` merely to obtain a shorter implementation.

Use the appropriate `Error`, `Result`, contract or validation mechanism instead.

---

# 29. Example distinction

```telos
class Calculator {
  compute(_ operation: Operation) -> Number {
    match operation {
      Operation::Implemented(x) => calculate(x)

      Operation::FutureFeature =>
        unimplemented()

      Operation::Unsupported(x) =>
        unsupported()

      Operation::Impossible =>
        unreachable()
    }
  }
}
```

The three branches mean:

```text
FutureFeature
    API exists, implementation is missing
    → raise Unimplemented

Unsupported
    operation is legitimately unavailable
    → raise Unsupported::Member

Impossible
    this state contradicts an invariant
    → fatal trap
```

---

# 30. Example inside an operator

```telos
data Matrix(...) {
  *(_ other: Numeric) -> Matrix {
    if other is Scalar {
      return scale(other)
    }

    unsupported()
  }
}
```

During:

```telos
matrix * x
```

the selected direct candidate may decline and allow:

```telos
x.*(from: matrix)
```

to run.

But:

```telos
matrix.*(x)
```

is an explicit send.

If the body executes `unsupported()`, it raises:

```telos
Unsupported::Member(...)
```

instead of performing bilateral fallback.

---

# 31. Lexical validity

`unimplemented()` and ordinary-member `unsupported()` require an enclosing member context from which their structured diagnostics can be derived.

The checker must therefore reject their use where no meaningful member invocation context exists, unless another specification explicitly provides equivalent frame metadata.

Nested closures lexically contained within a member retain the enclosing member's intrinsic context.

`unreachable()` requires no member context and is valid anywhere executable expressions are permitted.

---

# 32. Native implementations

Native/intrinsic member implementations participate in the same semantics.

A native operator primitive may decline without constructing a surface `Unsupported` value.

It uses the same VM-internal decline channel as source `unsupported()`.

Native code must not expose the internal decline marker to Telos values.

Native implementations of `unimplemented()` and `unreachable()` likewise preserve the surface distinctions defined here.

---

# 33. Tooling expectations

Tooling should treat the three intrinsics differently.

## `unimplemented()`

Suitable diagnostics include:

```text
declared implementation remains a stub
```

Test infrastructure may detect or catch `Unimplemented` to mark incomplete behavior where policy permits.

## `unsupported()`

Tooling should treat this as an intentional runtime capability refusal.

It must not automatically classify it as unfinished implementation.

## `unreachable()`

Tooling should treat execution as an invariant failure.

A debugger should stop at the source site when possible.

It is not a recoverable breakpoint exception.

---

# 34. No generic `todo` alias

This specification does not introduce:

```telos
todo()
```

because the intended semantics are already expressible more precisely:

```telos
unimplemented()
```

for unfinished code.

A generic `todo()` would either duplicate `unimplemented()` or blur the distinction between unfinished implementation and other fatal paths.

---

# 35. No generic `panic` semantics implied

This specification does not define a general:

```telos
panic(...)
```

facility.

If Telos later gains an explicit user-requested abort primitive, it is a separate semantic operation:

```text
unimplemented()
    missing implementation

unsupported()
    legitimate capability refusal

unreachable()
    violated invariant

panic/abort
    deliberate unconditional termination
```

The design of such a facility is outside this specification.

---

# 36. Canonical zero-argument forms

The canonical intrinsic forms take no arguments:

```telos
unimplemented()
unsupported()
unreachable()
```

No overloads accepting arbitrary strings are defined by this specification.

Compiler diagnostics already have access to source location and member metadata.

A later diagnostic facility may provide structured reasons without changing the fundamental semantics of these intrinsics.

---

# 37. Normative rules

- **BOTTOM-INTRINSIC.** `unimplemented()`, `unsupported()` and `unreachable()` are compiler/runtime intrinsics, not ordinary global functions.

- **BOTTOM-NEVER.** Every intrinsic has static type `Never`.

- **BOTTOM-TERMINATES.** Every intrinsic terminates the current source-level continuation.

- **BOTTOM-NO-FIRST-CLASS.** None of the intrinsic names denotes a first-class callable value.

- **UNIMPL-ERROR.** `unimplemented()` raises `Unimplemented(holder, selector)`.

- **UNIMPL-HOLDER.** `Unimplemented.holder` is the holder that declares the executing member implementation.

- **UNIMPL-NO-DECLINE.** `unimplemented()` never declines an operator candidate and never triggers reflected fallback.

- **UNIMPL-SEPARATE.** `Unimplemented` and `Unsupported` remain semantically distinct error types.

- **UNSUPPORTED-MEMBER.** In an ordinary member frame, `unsupported()` raises `Unsupported::Member(receiver, selector)`.

- **UNSUPPORTED-PROBE.** In a bilateral operator probe frame, `unsupported()` terminates the current candidate with the VM-internal decline signal.

- **UNSUPPORTED-INTERNAL.** The decline signal is not a Telos value and cannot cross into surface semantics.

- **UNSUPPORTED-NO-ROUTE-FALLTHROUGH.** A selected route arm that executes `unsupported()` declines the entire orientation rather than trying a less-specific arm.

- **UNSUPPORTED-EXHAUSTED.** Exhaustion of all bilateral candidates raises `Unsupported::Operands`.

- **UNSUPPORTED-EXPLICIT-SEND.** Explicit selector sends do not interpret `unsupported()` as bilateral fallback.

- **UNSUPPORTED-CLOSURE.** A nested closure executing `unsupported()` while its enclosing candidate is active terminates that candidate through the existing non-local return mechanism.

- **UNREACHABLE-FATAL.** `unreachable()` reports a fatal invariant violation and does not construct an `Error`.

- **UNREACHABLE-NO-CATCH.** `unreachable()` cannot be caught using ordinary error handling.

- **UNREACHABLE-NO-DECLINE.** `unreachable()` never causes bilateral operator fallback.

- **UNREACHABLE-TRAP.** Reaching `unreachable()` deterministically traps; it is not a source-level undefined-behavior primitive.

- **BOTTOM-CONTEXT.** `unimplemented()` and `unsupported()` require sufficient enclosing member metadata to derive their structured context; `unreachable()` does not.

---

# 38. Amendments to existing specifications

## `core-errors.md`

Retain:

```telos
data Unimplemented(...)
data Unsupported { Member(...), Operands(...) }
```

and the existing internal operator-decline architecture.

Move the normative definitions of the three intrinsic call forms to this document.

Add `unreachable()` and its fatal semantics.

## `route-sets.md`

Retain candidate-decline and no-fallthrough behavior.

Reference this document for the semantics of the actual `unsupported()` intrinsic.

## Reflected operator specification

Use this document as the authority for the control result produced when a direct or reflected bilateral candidate executes `unsupported()`.

`unimplemented()` and `unreachable()` never participate in candidate fallback.

## Error handling

`Unimplemented` and `Unsupported` remain ordinary structured `Error` values.

No `Unreachable` error type is introduced.

Fatal invariant failures remain outside the catchable `Error` hierarchy.