# TELOS-NEXT

---

## bottom-intrinsics.md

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

---

## class-tower.md

# Class tower

Status: ratified within the future proposal on 2026-11-05, revised 2026-11-07. Proposes amendments
to TDR-0035 (the root class) and TDR-0080 §1 (the category table). Built on by
[sums-and-variants.md](sums-and-variants.md) and
[recognized-products.md](recognized-products.md).

One dispatch model covers every value. Two strata differ in what sameness means.

```text
Any                                  answers the universal protocol
├── Object                           identity is the allocation
│   ├── Behavior
│   │   ├── Class
│   │   └── Metaclass
│   └── every `class` declaration, except KERNEL-VALUE
└── Value                            identity is structure; immutable
    ├── Number (Int, Float)          kernel opaque values
    ├── String, Symbol
    └── Data                         state is exactly the declared components
        ├── Tuple, Record, Pack      recognized products
        ├── Point, Rational …        product declarations
        └── SumData                     every sum root
            ├── Bool
            │   ├── Bool::True       variant classes; immediate representation permitted
            │   └── Bool::False
            └── Option<T>
                ├── Option::Some     variant classes
                └── Option::None
```

## Where a fact lives

| Fact | Lives in | Because |
|---|---|---|
| Unconditional law about every instance | the hierarchy | fixed at declaration, so the runtime can rely on it at construction |
| Opt-in capability | a trait | can be added later by `impl` |
| Property of an applied type (deep immutability, derivable `Hash`) | a derived trait | varies with type arguments |

- **TOWER-LAWS.** A superclass edge asserts that every law of the parent holds
  for the child, so laws only get stronger going down. A node exists only if it
  carries a law, or a protocol defined by that law, that no sibling shares.

## Roots

- **TOWER-ROOT.** `Any` is both the root class and the top type. A
  `native primitive class Any` replaces `intrinsic data Any` in
  `typing/types.telos`, and `TypeDescriptor::Top` still denotes it. `Object`'s
  superclass becomes `Any`, and `Any class`'s superclass is `Class`. `Never`
  stays a classifier with no instances (NEVER-INTRINSIC, [type-forms.md](type-forms.md)).
- **TOWER-STRATA.** Only the kernel declares direct subclasses of `Any`: in this
  proposal,
  `Object` and `Value`. As types, `Any = Object ⊎ Value` and
  `Object ⊓ Value = Never`. A further stratum needs an amendment.
- **TOWER-NO-CROSS.** Superclass edges never cross strata. A class written under
  the object laws may mutate `self` or key on its identity, which a value can't
  honor. An identity class under a value would break its closed state. Traits
  share behavior across strata.
- **TOWER-IMPLICIT.** Declarations never name these roots. `class` defaults to
  `Object`, product `data` sits under `Data`, and sum `data` sits under `SumData`.
  `data` takes no `is`. `Value`, `Data` and `SumData` have no source subclasses:
  the compiler parents them.
- **TOWER-DEPTH.** A variant class is at most five edges below `Any`, so subtype
  tests in the Value stratum use a constant-size display.

Classes are objects, so every metaclass chain reaches `Object` through `Class`:

```text
Option class → SumData class → Data class → Value class → Any class → Class → Behavior → Object → Any
Account class →                         Object class → Any class → Class → Behavior → Object → Any
```

## Identity

- **VALUE-EGAL.** `===` holds exactly when no operation can tell its operands
  apart. It is a `final intrinsic` member of `Any`, so it can't be overridden and
  has no runtime method (FIN-INTRINSIC, [final-members.md](final-members.md)).

  ```text
  x === y  ⟺  stratum(x) = stratum(y) ∧
              Object:  same allocation
              Value:   same exact type ∧ corresponding components are ===
                       (kernel opaque values: same canonical representation)
  ```

  `==` stays semantic and overridable. `Float` keeps IEEE `==`, while `===`
  compares bits, so `+0.0 === -0.0` is false and a NaN is `===` to itself.
- **VALUE-WELL-FOUNDED.** Value-to-value edges have no cycles. Structural `===` stops
  at `Object` components. Native structural `hash` doesn't traverse an `Object`
  component: it sends `hash` to it ([core-traits.md](core-traits.md)), and a
  user-written `hash` that cycles back is its author's responsibility. The native
  traversals need no cycle detection, and run iteratively to respect TDR-0059.
- **VALUE-NO-MUTATION.** A value has no in-place mutation visible through an
  alias. TDR-0080 §8 lets the implementation share or copy, so such a mutation
  would make representation observable. Any future `p.x = v` on a value place
  means rebinding the place to an updated value. Shared mutable state inside a
  value is a component holding an `Object`.
- **VALUE-NO-COPY.** Values have no `copy` or `clone`, because `x.copy()` couldn't
  be told apart from `x`.
- **OBJECT-ONLY.** Identity hashes, weak references, identity collections,
  finalizers, dynamic attributes and class reassignment exist only on `Object`,
  and are typed `T: Object`.

## `Data`

```telos
native primitive class Value is Any {}

native primitive class Data is Value {
  native toString -> String
  /// Target of the guarded `hash` entry that each `data` declaration eligible for derived
  /// `Hash` receives (HASH-DATA, core-traits.md). Never a witness itself (HASH-EXPLICIT-WITNESS).
  internal native structuralHash -> Int
  const native ==(_ other: Any) -> Bool
}
```

- **DATA-MEMBERSHIP.** A `data` declaration sits under `Data` when its declared
  components, after type-argument substitution, are the value's complete state.
  - Covered: ordinary, `native` and `intrinsic` products and sums, including
    `Tuple`, `Record`, `Pack`, the descriptors and errors.
  - Not applicable: `Any` is a class, and `Never` and the other type forms are
    `intrinsic type`, not `data` (FORM-NOT-DATA, [type-forms.md](type-forms.md)).
- **DATA-TRANSPARENT.** Transparent means no hidden state, not public components.
  `data Rational private(…)` is `Data`, so opaque user values need no category of
  their own.
- **DATA-KEY-RELATION.** Public structural `==`, derived key equivalence and derived key hash are distinct operations. The latter two recursively use component `Hash` key witnesses (KEY-DATA-COMPOSES), including for Float components.
- **DATA-DERIVED.** The compiler derives metadata, not methods. `==` and `toString` are
  inherited natives over the logical product view, and `impl` may override them. `hash` is not
  inherited: each eligible `data` declaration gets a guarded entry that targets
  `structuralHash`, present only where derived `Hash` holds (HASH-DATA, COND-ENTRY,
  [core-traits.md](core-traits.md)). `===` is excluded (VALUE-EGAL).
- **DATA-NO-CLASS.** `data class` is not a category. `@data class` migrates to
  `data`, or to `class` when it needs identity or mutation. No mechanism for
  deriving members on a `class` is specified, except identity `Eq` and `Hash`
  (DERIVE-IDENTITY, [core-traits.md](core-traits.md)). TDR-0072, which proposal 5
  cited, is retired.
- **DATA-NO-ABSTRACT.** Users can't declare abstract nodes under `Value`. Traits
  cover open value families, and sums cover closed ones.

## Placement

- **KERNEL-VALUE.** `Number`, `Int`, `Float`, `String` and `Symbol` stay
  `native primitive class` but sit under `Value`. Their state is opaque, so they
  fail DATA-MEMBERSHIP. This is the only exception to `class` meaning `Object`.
- **TOWER-BOOL-SUM.** `Bool` is the closed two-variant value sum
  `Bool::True | Bool::False` under `SumData`. The VM may preserve its immediate
  boolean encoding; physical immediacy does not make it an Object or exempt it
  from ordinary sum/Data semantics.
- **TOWER-PRIVATE-SENTINEL.** The runtime's private Nil/uninitialized sentinel
  is not a surface value and has no semantic position under `Any`, `Object`
  or `Value`. A VM-only nil class/tag is representation metadata, not a source
  type, class identity or trait-conformance target.

| Declaration | Position |
|---|---|
| `Number`, `Int`, `Float`, `String`, `Symbol` | `Value` |
| `Tuple`, `Record`, `Pack`, and so `Unit` | `Data` |
| Product `data`, including descriptors and errors | `Data` |
| Sum `data`, including `Option`, `Result` and `Ordering` | `SumData` |
| `Behavior`, `Class`, `Metaclass`, `Module`, `Package`, `Project`, `object` singletons | `Object` |
| `Function`, `Fiber`, `Future`, resource handles | `Object` |
| `Collection` and its subclasses | `Object` |
| `Bool` | `SumData` → `Data` → `Value` |
| private VM Nil/uninitialized sentinel | outside the surface semantic tower |

- **ANY-UNIVERSAL-SURFACE.** A routed member promised for every value is owned
  by `Any`, not by the identity-bearing `Object` stratum. Protocol syntax
  carries this routed base implicitly (PROT-ANY-BASE).
- **OBJECT-IDENTITY-SURFACE.** A member owned specifically by `Object` must
  depend on, or be valid under, Object's allocation/identity laws.
- **ANY-NAME-DEFERRED.** A value-level `name` member is not part of the
  universal `Any` surface while its collision semantics remain open. This
  does not affect `Behavior#name` or `x.class.name`. A future decision may
  place a value-level `name` member, but PROT-ANY-BASE does not imply one.

The proposed `Object` surface splits as follows:

| Members | Home |
|---|---|
| `class`, `toString`, `==`, `!=`, `matches`, `understands`, `perform`, `respondsTo`, `doesNotUnderstand`, `methodFor` | `Any` |
| `name` | deferred; not part of the implicit `Any` base |
| `is`, `===` | `Any`, as `final intrinsic` facades with no runtime method (FIN-INTRINSIC, [final-members.md](final-members.md)) |
| `class=(_)`, `identityHash`, `rawAttributes`, `attachAttribute`, `freezeAttributes`, `invariantEnter`, `invariantExit` | `Object` |
| `<`, `<=`, `>`, `>=` | `PartialOrd` (ORD-NOT-UNIVERSAL, [core-traits.md](core-traits.md)) |
| `hash` | `Hash` conformers only (HASH-NOT-UNIVERSAL); it is not part of the implicit `Any` base. |

## Proposed amendments if adopted

- **TDR-0035.** `Any`, not `Object`, is the root class.
- **`surfaces.md`.** Behavioral rows preserve the implicit routed `Any` base
  (PROT-ANY-BASE); `data` also includes its non-universal inherited tower behavior.

## Implementation

- `telos-core/src/universe/core_classes.rs`: create `Any`, `Value`, `Data` and
  `SumData`. Re-parent `Object`, `Number`, `String` and `Symbol`, and
  place semantic `Bool` under `SumData` while retaining an immediate encoding
  if desired. Keep the private Nil/uninitialized sentinel outside the surface
  tower.
- `telos-core/src/vm/data.rs:27`: product classes take `Data` as their parent.
- `packages/universe/src/object/object.telos` and `typing/types.telos`: apply the
  surface split and the `Any` change. See
  [final-members.md](final-members.md#implementation) for `is` and `===`.
- Annotations that use `Object` to mean "anything" become `Any`.
- Regenerate `artifacts/universe.telosc`.
- Check `TypeDescriptor::Top` and `TestOf` against the class `Any`.
- Add a stratum bit to the class descriptor. Immediates answer by tag.
- Gate on `scripts/bench.sh vm` and the Wren comparison benchmarks, because
  lookup chains get longer.

## Open

- **Immutable `native class` collections.** `Range` and `Bag` document themselves
  as immutable but sit under `Collection`.
- **Value-level `name`.** Whether it belongs on `Object`, another capability,
  or nowhere remains open. It collides with components named `name`, while
  `x.class.name` already supplies behavior/class naming. ANY-NAME-DEFERRED
  keeps it out of the implicit `Any` base until this is resolved.
- **Functional update.** `with` isn't a copy. It may need a signature per
  declaration, and applies only to an exact variant, never to a sum root.
- **Default inheritability of `class`.**

---

## closure-labels.md

# Closure labels

Status: ratified within the future proposal on 2026-11-05. Proposes adding
closure labels, which would change the restrictions in
`docs/specs/callables/closures.md` and `arguments.md` if adopted.

Closures gain labeled parameters, so a closure can implement any non-generic,
non-rest route.

```telos
|doc: Document, debug flag: Bool| { … }     // route (Document, debug: Bool) -> R
|x, y| { … }                                // unchanged
|x: Int| { … }                              // unchanged: typed and positional
```

- **CLO-LABEL-FORM.** A labeled closure parameter is written `label name` or
  `label name: T`, the two-word form methods use for a distinct label.
- **CLO-POSITIONAL-UNCHANGED.** `x` and `x: T` stay positional in a closure.
  This differs from methods, where `x: T` is labeled, but `|x: T|` is already
  in wide use and must keep its meaning.
- **CLO-SLOT-ORDER.** Labeled parameters follow positional ones
  (SEL-SLOT-ORDER). A terminal `*rest` stays positional and precedes them.
- **CLO-LABELS-IN-TYPE.** Labels are part of the closure's callable type and
  of its route, as for methods. They participate in activation:
  `f(doc, debug: true)`.

`**rest` and `***rest` in closures are not part of this decision.

## Invariants

| ID | Statement |
|---|---|
| CLO-LABEL-FORM | labeled closure parameters use the two-word form |
| CLO-POSITIONAL-UNCHANGED | `x` and `x: T` remain positional in closures |
| CLO-SLOT-ORDER | labeled closure parameters follow positional ones |
| CLO-LABELS-IN-TYPE | labels are part of a closure's callable type |

---

## conversions.md

# Conversions

Status: ratified within the future proposal on 2026-11-06. Builds on
[selectors.md](selectors.md), [core-traits.md](core-traits.md) and
[final-members.md](final-members.md). Proposes adding an `as` expression and a `From` trait
to `docs/specs`, and replacing the runtime Symbol handling in
`docs/specs/callables/reflection.md`, if adopted by those specifications' owners.

A user-defined conversion is always explicit: `e as T`, backed by `From<S>`. An annotation
never runs one. Compiler-owned adoption of literals, such as a selector literal at a
`Selector` site, stays implicit, because it builds the value directly instead of converting
an existing one.

```telos
trait From<S> {
  Self.from(_ value: S) -> Self
}

impl<T> From<T> for Plane<T> where T |= Zero {
  Self.from(_ value: T) -> Plane<T> { Plane(value, T.zero) }
}

let c = n as Plane<Int>      // From<Int>
let d: Plane<Int> = n        // error: suggests `as`
let e = dog as Animal        // upcast, same object
let f = animal as Dog        // error: use `is` or `match`
let g = [1, 2] as List<Int>  // compiler-owned literal adoption
```

## `as`

- **AS-CHECK.** `e as T` accepts everything `let tmp: T = e` accepts, with the same meaning,
  and additionally `From<S>`.
- **AS-ORDER.** The first match wins:
  1. subsumption, which keeps the same value;
  2. compiler-owned adoption of a literal;
  3. `From<S>` for `T`, where `S` is the exact static type of `e`.
- **AS-NO-DOWNCAST.** `as` never narrows. The diagnostic points to `is` or `match`.
- **AS-DYNAMIC.** `From` is never selected from a `Dynamic` source. `dyn as T` does what
  `let x: T = dyn` does. It can fail, but it can't silently produce a different value.
- **AS-ONE-STEP.** Conversions don't chain or lift through containers, so
  `List<Int> as List<Float>` is an error. They never convert a receiver, satisfy a bound or
  take part in inference.
- **AS-COMPLETE-TARGET.** `T` must be complete. `x as Plane<_>` is an error.
- **AS-PRECEDENCE.** `as` binds looser than `|` and tighter than relations. So
  `1 + 2i as Complex<Int>` covers the whole region, and `Shape >> #x as T` groups as
  `(Shape >> #x) as T`. `x as T < y` reads `T<y` as generic arguments and needs parentheses.

## `From`

```telos
impl From<Animal> for Description { Self.from(_ a: Animal) -> Self { … } }
impl From<Dog> for Description { Self.from(_ d: Dog) -> Self { … } }

let animal: Animal = Dog()
let a = animal as Description
let b = Description.from(animal)
// In the same dispatch world, both select the Dog arm.
```

An implementation that logs, mutates observable state, may raise, does not
terminate, or has unknown effect/termination evidence does not satisfy
`From`, even if its result type is correct. A native implementation must carry
the same evidence through canonical native metadata.

- **CONV-AS-STATIC-ADMISSION.** For static source type `S`, `T |= From<S>` proves
  that the target's conversion route set covers `S`.
- **CONV-AS-SEND.** After `as` selects user conversion under AS-ORDER, conversion
  uses ordinary route-set selection for `T.from(e)`.
- **CONV-AS-AGREE.** For the same value, target, and dispatch world, `e as T`
  and `T.from(e)` select the same arm. A runtime subtype may select a more
  specific arm when static `From<S>` evidence proves coverage for `S`
  (CONV-RUNTIME-SPECIALIZE).
- **FROM-TERMINATES.** Every `From<S>` implementation has proven termination
  under the language's termination model.
- **FROM-NO-RAISE.** Every `From<S>` implementation has no ordinary raised-error
  exit.
- **FROM-PURE.** The implementation's effect summary is within the
  conversion-pure effect set. Allocation required to produce the result may be
  allowed; observable mutation, I/O, scheduling, nondeterminism, environmental
  reads, and unknown opaque effects are excluded unless the effect model
  explicitly classifies an operation as observationally pure.
- **FROM-UNKNOWN-REJECTED.** Unknown effect, raise, or termination evidence does
  not satisfy the `From` contract.
- **FROM-NATIVE-EVIDENCE.** Native implementations provide effect, raise, and
  termination facts through the canonical native metadata pipeline. There is
  no separate hand-maintained `From` allowlist.
- **FROM-RESOURCE-ORTHOGONAL.** A conversion has no domain-level conversion
  failure. For every admitted source under ordinary runtime resource
  availability, it produces a target value. Ambient resource exhaustion and
  fatal VM failure are outside this conversion-domain guarantee.
- The `From<S>` trait carries these intrinsic semantic implementation
  requirements. An implementation need not repeat effect attributes when it
  satisfies the requirements.
- Compiler-enforced requirements are termination, no ordinary raises, and the
  permitted effect set. Meaning preservation, and losslessness or fidelity
  where promised by a specific API, remain library/semantic laws rather than
  compiler theorems.
- Partial conversions remain `parse`-style methods returning `Result`. Lossy
  conversions remain named, so `3.7 as Int` and non-literal `Int as Float`
  are errors.
- **FROM-ROUTE-SET.** Each application is one arm of `Self.from(_)`; a direct
  `X.from(a)` is an ordinary multi-arm send, and `as` uses the same selection
  (CONV-SEND, CONV-AS-SEND). `impl From<S>` ownership is ROUTE-ORPHAN
  ([route-sets.md](route-sets.md)).
- **FROM-NO-BLANKET.** There is no reflexive `From<T> for T`. Subsumption already covers it
  (AS-ORDER), and a blanket impl would overlap with user impls.
- **FROM-NO-INTO.** There is no `Into<T>`. A `.into` send names no target, so it can't work
  on a `Dynamic` or late-bound receiver, and `let y = x.into()` has nothing to infer from.
  Named conversions such as `toFloat` and `toList` stay.
- **CONV-NO-USER-IMPLICIT.** A user impl never runs without `as`, and there is no user trait
  for literal adoption. `let x: T = e` accepts only subsumption and compiler-owned adoption.
  Open-world algebraic realization is the one remaining exception (see [Open](#open)).

## Compiler-owned adoption

These forms are checked against their expected type. None of them converts an existing value.

| Form | Rule |
|---|---|
| `[...]` | `docs/specs/sequence-literals.md` selects the family directly. |
| `Some(42)` at `Option<Int>` | `docs/specs/typing/inference-and-annotations.md:242` finds the owner. |
| `2i`, `1 + 2i` | Algebraic realization, unchanged except as listed under [Open](#open). |
| `#…` at `Selector` or `SelectorPattern` | The Symbol rules below. |

## Symbol to `Selector` and `SelectorPattern`

The compiler converts Symbols it can validate at compile time. A runtime `Symbol` can hold any
text, and `Selector.parse` returns a `Result`, so a runtime conversion stays explicit.

| Source | At `Selector` | At `SelectorPattern` | At `Symbol`, `Any` or no expectation |
|---|---|---|---|
| `#move` | getter | `exactly(getter)` | Symbol |
| `#move(_)`, `#move=(_)`, `#[_]`, `#[_]=(_)` | exact | `exactly(sel)` | Symbol |
| `#move(...)`, `#move...`, `#move=`, `#[...]`, `#[...]=` | error | pattern | Symbol |
| `#+`, `#-` | error | error | Symbol |
| `#+(_)`, `#-()` | exact | `exactly(sel)` | Symbol |
| `#+...` | error | pattern | Symbol |
| `#"quoted"` | error | error | Symbol |
| `const s = #move` | `as` only | `as` only | Symbol |
| `s: Symbol` at runtime | error | error | Symbol |

- **SYM-LITERAL-ADOPT.** An unquoted `#…` literal adopts a concrete expected `Selector` or
  `SelectorPattern` at any expected site, following the table. The result is a static value
  (SEL-STATIC). `#move` at `SelectorPattern` is `exactly(getter move)`, so reaching a pattern
  directly and through `Selector` agree with SEL-LITERAL-LIFT.
- **SYM-LITERAL-INFER.** When the expected type is an unsolved static inference
  variable bounded by `Selector` or `SelectorPattern`, the literal first
  forms its unique static selector/pattern value and its singleton solves that
  variable. This is what permits `Circle.method(#area)` and typed
  `perform(#area, ...)` to infer selector/call-key parameters. It does not
  coerce a literal to an already-bound abstract parameter whose value is
  unknown.
- **SYM-PATTERN-NOT-SELECTOR.** A pattern-shaped literal at `Selector` is a compile error.
- **SYM-OPERATOR-SLOTS.** A bare operator literal has no selector meaning. It must spell its
  slots, as in `#+(_)` or `#-()`, because operators have no getter and `#-` would be ambiguous.
- **SYM-QUOTED-TEXT.** `#"quoted"` is text, so it never adopts. Use `parse`.
- **SYM-CONST-AS.** A `const` Symbol value converts through `as`, validated at compile time.
  It doesn't adopt implicitly.
- **SYM-RUNTIME-EXPLICIT.** A runtime `Symbol` uses `Selector.parse(s.toString)` or
  `SelectorPattern.parse(s.toString)`. `as` is a compile error because parsing an arbitrary runtime Symbol is fallible; no such conversion can satisfy FROM-NO-RAISE / FROM-TERMINATES.
- **SYM-EQ-LITERAL.** In `==` and `!=`, an unquoted `#…` literal adopts the other operand's
  static `Selector` or `SelectorPattern` type, in either operand order. Without this,
  `sel == #move` compares a `Selector` to a `Symbol` and is silently false (SEL-DERIVED-EQ).
- **SYM-UNION-UNIQUE.** At `Selector | SelectorPattern`, `#move` has two viable targets, which
  is a compile error requiring `as`. At `Selector | Symbol`, it stays `Symbol` by subsumption.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| `docs/specs/typing/inference-and-annotations.md:232` | No change to annotations. `as` is specified next to it, as a new form. |
| `docs/specs/callables/reflection.md:135`, `:155` | Symbols are no longer decoded at runtime by `>>` ([families.md](families.md)). |
| `docs/specs/numeric-types.md:34`, `docs/specs/complex-numbers.md:14`, `docs/specs/quaternions.md:9` | "No implicit conversion" stays true of user conversions. The Complex text is already stale about imaginary literals. |
| [core-traits.md](core-traits.md) | `From<S>` is adopted here. `Into<T>` stays not adopted. |

## Implementation

`as` and `From` have no dependency on the class tower and can land with step 7. The Symbol
rules need `Selector` as data, so they land after step 4.

| Location | Work |
|---|---|
| `telos-ast/src/parser.rs:8545` | `as` as an infix form at AS-PRECEDENCE. The keyword is already reserved, and is used only by imports and qualified projections. |
| `telos-semantic/src/checker/expression.rs:3011` | `synthesize_symbol_expr` applies the table for concrete expectations and SYM-LITERAL-INFER for unsolved bounded static parameters. |
| `telos-semantic/src/checker/expression.rs:5518` | SYM-EQ-LITERAL. |
| `telos-common/src/selector.rs:184` | Conversion uses `try_decode_exact`. `Selector::decode` falls back to a getter over any text. |
| `packages/universe/src/reflection/selector.telos:19`, `:60` | `Selector.from(_ value: Dynamic)` and `SelectorPattern.from(_ value: Dynamic)` leave with [selectors.md](selectors.md). |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| Precedence fits `parse_binary` and `parse_range`, and generic-argument speculation falls back on `x < y as T > (z)`. | `telos-ast/src/parser.rs:8545`, `:780` |
| Three `along` witnesses on `Quaternion` coexist at runtime, which `From<A>` and `From<B>` rely on. | `packages/universe/src/numbers/quaternion.telos:42-58` |
| `contains`-style methods taking `Any` keep a `#…` argument as `Symbol`, which has the same trap as SYM-EQ-LITERAL. | `packages/universe/src/collections/` |

## Open

- **Open-world algebraic realization.** `let p: Plane<Int> = 5` works today through
  `RealEmbeddable` and is the only user-defined implicit left, and it also accepts locals
  through `algebraic_realization.rs:299`. Limiting `fromReal` and basis realization to `Complex`
  and `Quaternion` would make CONV-NO-USER-IMPLICIT unconditional. User algebras would then write
  `5 as Plane<Int>` and lose `2i`, unless `RealizeBasis` stays open as a literal-syntax exception.
- **`let f: Float = 1`.** Not adopted, per `docs/specs/numeric-types.md:34`.
- **Partial targets.** `x as Plane<_>` could solve holes through `From` impls later.

## Invariants

| ID | Statement |
|---|---|
| AS-CHECK | `as` accepts everything an annotation accepts, with the same meaning, plus `From` |
| AS-ORDER | subsumption, then literal adoption, then `From` |
| AS-NO-DOWNCAST | `as` never narrows |
| AS-DYNAMIC | `From` is never selected from a `Dynamic` source |
| AS-ONE-STEP | no chaining, container lifting, receiver conversion, bound satisfaction or inference |
| AS-COMPLETE-TARGET | the target of `as` has no holes |
| AS-PRECEDENCE | `as` sits between `\|` and relations |
| CONV-AS-STATIC-ADMISSION | `From<S>` statically proves conversion route coverage for `S` |
| CONV-AS-SEND | `as` uses ordinary `Self.from(_)` route selection |
| CONV-AS-AGREE | `as` and direct `T.from(e)` select the same arm in one dispatch world |
| CONV-RUNTIME-SPECIALIZE | a runtime subtype may select a more-specific covered arm |
| FROM-TERMINATES | every `From` implementation has proven termination |
| FROM-NO-RAISE | every `From` implementation has no ordinary raised-error exit |
| FROM-PURE | every `From` implementation satisfies the conversion-pure effect set |
| FROM-UNKNOWN-REJECTED | unknown semantic evidence does not satisfy the contract |
| FROM-NATIVE-EVIDENCE | native evidence uses the canonical metadata pipeline |
| FROM-RESOURCE-ORTHOGONAL | resource exhaustion is outside domain-level conversion failure |
| FROM-ROUTE-SET | `From` applications are arms of `Self.from(_)` |
| FROM-NO-BLANKET | no reflexive `From` impl |
| FROM-NO-INTO | there is no `Into` |
| CONV-NO-USER-IMPLICIT | user impls run only through `as` |
| SYM-LITERAL-INFER | selector/pattern literals may solve an unsolved static parameter bounded by the corresponding static-data type |
| SYM-LITERAL-ADOPT | unquoted `#…` literals adopt `Selector` or `SelectorPattern` statically |
| SYM-PATTERN-NOT-SELECTOR | a pattern-shaped literal is never a `Selector` |
| SYM-OPERATOR-SLOTS | operator literals spell their slots to adopt |
| SYM-QUOTED-TEXT | quoted symbols never adopt |
| SYM-CONST-AS | `const` Symbols convert through `as` |
| SYM-RUNTIME-EXPLICIT | runtime Symbols go through `parse` |
| SYM-EQ-LITERAL | `==` and `!=` adopt the other operand's selector type |
| SYM-UNION-UNIQUE | adoption at a union needs one viable target |

Future implementation tests should accept a pure terminating conversion and
reject ordinary raises, observable mutation, I/O, unknown effects, and unknown
termination. They should also compare `as` and `T.from` arm selection for a
runtime subtype and verify that native conversions are admitted only through
canonical metadata.

---

## core-errors.md

# Core errors

Status: ratified within the future proposal on 2026-11-04. Closes G5 within the
proposal. Proposes converting every remaining universe error class to `data`,
and classifying each VM `RuntimeError` variant (`telos-core/src/error.rs`).

Amended within the proposal on 2026-11-05 (BW-076 to BW-078): `Unsupported`
becomes a two-case sum,
`Unimplemented.holder` is pinned to the declaring type, and the bilateral
operator decline marker becomes VM-internal (OP-DECLINE-NEVER).

## Conversion rules

- **ERR-SUBCLASS-TO-TRAIT.** An old error subclass hierarchy that callers
  catch hierarchically becomes a grouping supertrait. Each former class
  becomes a `data` type implementing it. `on(ArgumentFailure)` keeps catching
  what `on(ArgumentError)` used to catch.
- **ERR-FAMILY-TO-SUM.** Sibling classes that together form a closed family
  become one `data` sum, as `IndexError`, `KeyError` and `SliceError` become
  `IndexingError`.
- **ERR-SHARED-PAYLOAD.** When many cases share the same payload, use a
  product with a kind sum, as `IoError` does. Otherwise use a sum with
  per-case payloads.
- **ERR-NO-SINGLETONS.** Sentinel singletons (`Unimplemented.instance`, the
  `unsupported` constant) are removed. Each raise builds a value carrying its
  context. `data` equality makes identity sentinels unnecessary. The bilateral
  operator decline marker is not a surface value either (OP-DECLINE-NEVER).
- **ERR-FATAL-NOT-ERROR.** A VM internal-invariant failure is not an `Error`.
  It is not catchable, and it aborts the fiber with a diagnostic. Only
  `Error` values unwind through `on(_)`.
- **ERR-TYPED-AWAY.** A runtime failure that the proposal's ratified type rules make
  impossible in typed code survives only on Dynamic paths. There it raises
  `TypeError`, `ArgumentError` or `MessageNotUnderstood`, never a bespoke
  error.

Every type below derives `message` from its components (ERR-DERIVED-MESSAGE)
and has no stored `message` component. `impl` blocks are omitted unless they
add something beyond `message`.

## Grouping traits

```telos
trait ArgumentFailure |= Error {}
trait NumericFailure |= Error {}
// Already ratified within the proposal: NetworkError, ParseFailure (errors.md)
```

## Arguments

```telos
/// A callable rejected an argument value that its type admits.
data ArgumentError(
  selector: Option<Selector>,       // None when raised outside a known callable
  slot: Option<Int>,                // slot order: positional, then labeled
  reason: String,
)
impl Error + ArgumentFailure for ArgumentError { message -> String { … } }

impl ArgumentError {
  /// Fills `selector` from the raising frame (REIFY-FRAME) and leaves `slot` empty.
  native Self.because(_ reason: String) -> ArgumentError
}

/// An interval argument was rejected.
data IntervalError(lower: Any, upper: Any, problem: IntervalProblem)
data IntervalProblem { Unordered, EmptyWhereNonEmptyRequired }
impl Error + ArgumentFailure for IntervalError { message -> String { … } }
```

## Collections

```telos
/// Strict access failed.
data IndexingError {
  Index(index: Int, count: Int)
  Key(key: Any)
  Slice(lower: Int, upper: Int, count: Int)
}

/// Building or updating a collection hit a conflict.
data CollectionConflict {
  DuplicateKey(key: Any)                       // map literal construction
  BijectionConflict(key: Any, value: Any)
  RangeOverlap(lower: Any, upper: Any)         // strict RangeMap insertion
}

/// A strict zip found operands of unequal length.
data ZipLengthMismatch(
  position: Int,          // index at which the first operand ran out
  exhausted: Int,         // 0-based index of that operand
)
```

Keys and bounds are `Any`. Catch sites rarely know the collection's type
arguments, and derived equality over `Any` dispatches `==`.

## Arithmetic and numerics

```telos
/// A primitive arithmetic operation failed.
data ArithmeticError {
  DivisionByZero(operation: Selector)
  Overflow(operation: Selector, target: TypeDescriptor)
  Conversion(operation: Selector, from: TypeDescriptor, to: TypeDescriptor)
  NonFinite(operation: Selector)
  InvalidShift(count: Int)
  InvalidBitIndex(index: Int)
  Undefined(operation: Selector)               // for example, an operation with no defined value at its arguments
}
impl Error + NumericFailure for ArithmeticError { message -> String { … } }

/// A numerical algorithm failed.
data NumericalError {
  OutOfRange(operation: Selector)              // a valid argument or result outside the supported range
  DidNotConverge(operation: Selector, iterations: Int)
}
impl Error + NumericFailure for NumericalError { message -> String { … } }
```

`Rational.failDivisionByZero`, which forces a division by zero to raise, is
replaced by raising `ArithmeticError::DivisionByZero(#/(_))` directly.

## Text

```telos
/// Bytes are not valid UTF-8.
data Utf8Error(validUpTo: Int, errorLength: Option<Int>)

/// Text did not parse as a value of `target` (Int, Float, Bool, …).
data ValueParseError(
  target: TypeDescriptor,
  position: TextPosition,
  reason: ValueParseReason,
)
data ValueParseReason { Empty, InvalidCharacter, Overflow, Underflow, InvalidLiteral }
impl Error + ParseFailure for ValueParseError { message -> String { … } }

/// Selector text did not parse (selectors.md).
data SelectorSyntaxError(position: TextPosition, reason: String)
impl Error + ParseFailure for SelectorSyntaxError { message -> String { … } }

/// `Selector.make` received components that violate selector formation.
data SelectorFormationError {
  SlotOrder                                    // a labeled slot precedes a positional one
  KindBaseMismatch(kind: SelectorKind, base: SelectorBase)
  DuplicateLabel(label: Symbol)
}
```

```telos
/// URI text did not parse (reflection-metadata.md).
data UriSyntaxError(position: TextPosition, reason: String)
impl Error + ParseFailure for UriSyntaxError { message -> String { … } }
```

`IntParseError`, `FloatParseError` and `BoolParseError` become
`ValueParseError`. Catch with `on(ValueParseError)` and match on `target`, or
with `on(ParseFailure)`.

## Unwrapping, matching and contracts

```telos
/// `Option` or `Result` unwrapping failed.
data UnwrapError {
  EmptyOption(note: Option<String>)            // `note` holds an `expect(_)` message
  ErrResult(error: Any, note: Option<String>)
}
impl Error for UnwrapError {
  message -> String { … }
  /// An `ErrResult` whose payload is an error chains it.
  cause -> Option<AnyError> {
    match self {
      UnwrapError::ErrResult(e, _) => if e is AnyError { Some(e) } else { None }   // REIFY-TYPETEST narrows
      UnwrapError::EmptyOption(_) => None
    }
  }
}

/// A refutable destructuring or a non-exhaustive Dynamic match found no arm.
data MatchError(value: Any)

/// A design-by-contract check failed.
data ContractViolation(
  kind: ContractKind,
  holder: TypeDescriptor,
  selector: Option<Selector>,      // None for class invariants checked outside a member
  condition: String,               // the contract's source text
)
data ContractKind { Precondition, Postcondition, Invariant }
```

`Result<T, E>.get()` where `E |= Error` raises `e` itself (errors.md).
General `unwrap()`/`expect(_)` instead raise `UnwrapError::ErrResult`; if the
payload itself conforms to `Error`, `cause` chains it. Thus `ErrResult` is the
typed wrapper for general extraction failure rather than an unreachable
non-Error-only branch.

## Operations, time, concurrency, resources

```telos
/// A declared member has no implementation yet.
/// `holder` is the type that *declares* the member, not the receiver's type
/// (UNIMPL-HOLDER), matching the holder of `Method<H, Sel>` (methods.md).
data Unimplemented(holder: TypeDescriptor, selector: Selector)
impl Error for Unimplemented {
  message -> String { "\(holder).\(selector) is not implemented" }
}

/// The receiver intentionally does not support the operation.
data Unsupported {
  /// A member the receiver's type deliberately lacks. `receiver` is the
  /// receiver's runtime type.
  Member(receiver: TypeDescriptor, selector: Selector)
  /// A bilateral operator whose direct and reflected candidates both declined.
  /// The reflected selector is derivable from `operator`.
  Operands(operator: Selector, left: TypeDescriptor, right: TypeDescriptor)
}
impl Error for Unsupported {
  message -> String {
    match self {
      Unsupported::Member(r, s)      => "\(r) does not support \(s)"
      Unsupported::Operands(o, l, r) => "unsupported operands for \(o): \(l) and \(r)"
    }
  }
}

/// An operation exceeded its time budget.
data Timeout(after: Duration, operation: Option<Selector>)

/// A fiber operation is not possible in the current execution context.
data FiberError {
  YieldAcrossNativeFrame(native: Option<Selector>)
  DeadFrame
}

/// A user-visible mutation was rejected.
data MutationError {
  ConcurrentCollection(collection: String)
  FrozenCollection(collection: String)
  ImmutableVariantPayload
}

/// A runtime resource limit was reached.
data ResourceExhausted {
  Memory(requested: Int)
  Capacity(requested: Int, limit: Int)         // list, byte buffer, interner and option-nesting limits
  Depth(limit: Int)                            // call or recursion depth, including `==` descent (EQ-CYCLE-DEPTH)
  TypeDepth(limit: Int)                        // reified type nesting (REIFY-LIMIT)
  SendArity(found: Int, limit: Int)
}

/// The platform entropy source failed.
data EntropyError(osCode: Option<Int>)
```

- **RESOURCE-MEMORY-BUDGET.** `ResourceExhausted::Memory` means a
  Telos/runtime-managed allocation budget rejected a request while reserved
  capacity still exists to construct the structured error. It does not promise
  recovery from arbitrary host/global allocator exhaustion. `requested` is
  recorded in a bounded domain representable as `Int`.
- **MEMORY-HOST-OOM-FATAL.** Host/global allocator failure outside that managed
  policy is fatal under ERR-FATAL-NOT-ERROR. The runtime does not recursively
  attempt to allocate a ResourceExhausted value, traceback, rendered string or
  ordinary raise envelope after such failure.
- **RAISE-MEMORY-DEGRADED.** Managed memory exhaustion may use a bounded
  degraded envelope: structured error identity and minimal origin are
  authoritative; full traceback/rendering may be deferred or omitted.

- `unimplemented()` and `unsupported()` become intrinsic helpers of type
  `Never`. They fill `holder`, `receiver` and `selector` from the raising
  frame (REIFY-FRAME). Neither type has an instance, `call` or global.
- `Unimplemented` and `Unsupported` stay separate types (UNIMPL-SEPARATE):
  tests and tooling catch the first to skip stubs, while the second is a
  legitimate runtime answer. Neither joins a grouping trait, since nothing
  catches them hierarchically.
- `IoErrorKind::Unsupported` (errors.md) is a platform kind of `IoError`. It
  is not caught by `on(Unsupported)`.

### Operator decline

Bilateral operators (`+`, `<=>` and the like) let a candidate decline an
operand pair so the VM tries the reflected candidate. The decline signal is
not a surface value.

- **OP-DECLINE-NEVER.** `unsupported()` behaves like a `return` from the
  enclosing method and has type `Never`. Its effect depends on how the frame
  was entered:

  | Entry | Effect of `unsupported()` |
  |---|---|
  | Bilateral probe (`TryInvokeExact`) | The frame returns the VM-internal decline marker. `JumpIfUnsupported` branches on it. |
  | Any other send, e.g. `a.+(b)` | Raises `Unsupported::Member(receiver, selector)`, filled from the frame. |

- **OP-DECLINE-INTERNAL.** The decline marker has no class and cannot be
  named, stored, returned, or compared by user code. The VM root
  `SemanticRoots.unsupported` is removed. Native primitives decline through
  the same internal channel. A decline that reaches a non-probe return
  boundary is converted to `Unsupported::Member`.
- **OP-DECLINE-EXHAUSTED.** When both candidates decline or are absent,
  `RaiseUnsupported` raises `Unsupported::Operands(operator, left, right)`.
- A closure inside an operator body that calls `unsupported()` uses the
  existing non-local `return` path to the enclosing method.
- An entry-check failure in a probe frame also declines (OP-PROBE-ENTRY). The typing
  of reflected candidates is in [core-traits.md](core-traits.md#reflected-operators).

Gate: `scripts/bench.sh vm` and the Wren comparisons, because native return
paths and operator dispatch change.
- `UseAfterCloseError` and the stream errors already live in `StreamError`
  (errors.md).


## VM `RuntimeError` mapping

The table is exhaustive for the current Rust `RuntimeError` enum. Variants
that typed semantics make impossible are either rejected before execution or
classified as an implementation invariant if they nevertheless reach the VM.

| VM variants | Becomes |
|---|---|
| `Raise` | the raise envelope `Raised` (errors.md) |
| `DivideByZero`, `NumericOverflow`, `NumericConversion`, `NonFiniteNumber`, `InvalidShift`, `InvalidBitIndex`, `UndefinedNumericOperation`, `NumericLimit` | `ArithmeticError` cases |
| `NumericText` | `ValueParseError` |
| `Type`, `TypeConversion`, `InvalidCompareReturn` | `TypeError` with the matching site |
| `InvalidHash` | `TypeError(site: Result(#hash))` |
| `Arity`, `ArgumentError`, `DuplicateArgumentLabel`, `ComputedLabelNotSymbol`, `NonIterableStarOperand`, `InvalidStarStarOperand`, `InvalidStarStarStarOperand`, `NonSymbolMapKeyInExpansion`, `NonSymbolRecordKeyInExpansion`, `RecordFieldKeyType`, `RecordLabelNotSymbol`, `DuplicateProductLabel` | Dynamic paths only (ERR-TYPED-AWAY): `TypeError(site: Argument(…))` or `ArgumentError` |
| `SelectorPatternMismatch` | `DynamicFamily` only: `TypeError(site: Argument(…))` |
| `AssociatedFamilyNoMatchingCandidate` | Dynamic/reflective associated-family call only: `TypeError(site: Argument(…))` |
| `NotAnAssociatedFamily`, `InstantiateNonClass`, `AccessFieldsNonInstance`, `AbstractClass`, `DirectEnumRootInstantiation` | typed code rejects the operation; a Dynamic/reflective boundary raises `TypeError(site: Boundary)` |
| `StrictZipLengthMismatch` | `ZipLengthMismatch` |
| `PatternMismatch` | `MatchError` |
| `UnsupportedOperation` | `Unsupported::Operands` |
| `ResourceLimit`, `ListCapacityLimit`, `ByteBufferLimit`, `DepthExceeded`, `OptionNestingLimit`, `SendArityExceedsLimit` | `ResourceExhausted` cases |
| `ListAllocationFailure`, `ByteBufferAllocation` | `ResourceExhausted::Memory` only after the allocation attempt is routed through RESOURCE-MEMORY-BUDGET; unrecoverable host OOM is MEMORY-HOST-OOM-FATAL instead |
| `DeadFrameError` | `FiberError::DeadFrame` |
| `ConcurrentMutation` | `MutationError::ConcurrentCollection` |
| `FrozenMutation` | `MutationError::FrozenCollection` |
| `ImmutableCasePayload` | `MutationError::ImmutableVariantPayload` |
| `UndefinedVariable`, `UninitializedBinding`, `UninitializedField` | source/definite-initialization diagnostics. If malformed or stale executable state lets one reach ordinary VM execution, it is fatal; `Dynamic` does not make lexical names dynamically valid. |
| `InvalidSetSuper`, `InvalidSetClass`, `FrozenNamespace`, `NotAllowed`, `InvalidSuperClass`, `IncompatibleMethodLayout`, `DuplicateRestMethodFamily` | tooling/declaration time: `AccessError` under tooling authority, otherwise compile/link rejection |
| `InvalidVariantPayloadSlot`, `UnknownVariantId` | fatal internal invariant: source cannot manufacture an invalid registered-variant slot/id |
| `Message` | legacy catch-all has no stable surface mapping and must have zero construction sites before this proposal is adopted; any residual execution is fatal |
| `Internal` | fatal (ERR-FATAL-NOT-ERROR) |

## Migration map

| Old class | New |
|---|---|
| `ArgumentError` | `ArgumentError` (`data`) + `ArgumentFailure` |
| `InvalidIntervalError` | `IntervalError` |
| `IndexError`, `KeyError`, `SliceError` | `IndexingError` |
| `DuplicateKeyError`, `BijectionConflictError`, `RangeOverlapError` | `CollectionConflict` |
| `ZipLengthMismatchError` | `ZipLengthMismatch` |
| `NumericalRangeError`, `NumericalEvaluationError` | `NumericalError` |
| `Utf8Error` | `Utf8Error` (`data`) |
| `IntParseError`, `FloatParseError`, `BoolParseError` | `ValueParseError` |
| `UnwrapError` | `UnwrapError` (`data`) |
| `PreconditionError`, `PostconditionError`, `InvariantError` | `ContractViolation` |
| `Unimplemented`, `Unsupported` | `Unimplemented`, `Unsupported` (`data`, no singletons) |
| `TimeoutError` | `Timeout` |
| `CannotYieldAcrossNativeFrame` | `FiberError::YieldAcrossNativeFrame` |
| `UseAfterCloseError`, `UnflushedError`, `ConcurrentOperationError`, `StreamProtocolError`, `WriteZeroError` | `StreamError` (errors.md) |
| `EntropyError` | `EntropyError` (`data`) |
| `MessageNotUnderstood` | `MessageNotUnderstood` (`data`, errors.md) |

Package-level errors (`telogue`, `measure`, `nanoid` and others) follow the
same rules in their own packages. They are not part of the universe
migration.

## Invariants

| ID | Statement |
|---|---|
| RESOURCE-MEMORY-BUDGET | catchable memory exhaustion is a managed-budget rejection with reserve available |
| MEMORY-HOST-OOM-FATAL | unrecoverable host allocator exhaustion is fatal and does not allocate an Error |
| RAISE-MEMORY-DEGRADED | managed memory exhaustion may omit/defer nonessential envelope materialization |
| ERR-SUBCLASS-TO-TRAIT | hierarchically caught subclass trees become grouping supertraits |
| ERR-FAMILY-TO-SUM | closed sibling families become one `data` sum |
| ERR-SHARED-PAYLOAD | many cases sharing a payload become a product plus a kind |
| ERR-NO-SINGLETONS | no sentinel error singletons; every raise carries context |
| ERR-FATAL-NOT-ERROR | internal VM faults are fatal, never `Error` values |
| ERR-TYPED-AWAY | failures impossible in typed code surface only on Dynamic paths, as `TypeError`, `ArgumentError` or `MessageNotUnderstood` |
| OP-DECLINE-NEVER | `unsupported()` is `Never`: it declines in a bilateral probe frame and raises `Unsupported::Member` elsewhere |
| OP-DECLINE-INTERNAL | the decline marker is VM-internal and never a surface value |
| OP-DECLINE-EXHAUSTED | both candidates declining raises `Unsupported::Operands` |
| UNIMPL-HOLDER | `Unimplemented.holder` is the declaring type |
| UNIMPL-SEPARATE | `Unimplemented` and `Unsupported` stay separate types |

---

## core-traits.md

# Core traits

Status: ratified within the future proposal on 2026-11-06, revised 2026-11-07. Builds on
[class-tower.md](class-tower.md),
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md) and
[core-errors.md](core-errors.md). Proposes replacing rules in
`docs/specs/iterator.md`, `docs/specs/numeric-capabilities.md`, the core-trait
rules in `docs/specs/objects/traits.md`, the closed-sum terminology in
`docs/specs/objects/enums.md`, and the "no `Hashable` or `Comparable`" rules in
`docs/specs/collection-families.md` if
adopted by those specifications' owners.

Operators in Telos are ordinary sends, so a type can define `+` without any
trait. `is` and `===` are the exceptions: they are compiler-owned and can't be
defined by a type (FIN-INTRINSIC, [final-members.md](final-members.md)).

- **CORE-BOUND-ONLY.** A core trait is a bound for generic code plus a statement
  of laws. It is never the mechanism that defines an operator or adds a dispatch
  path (P1). Laws are documented obligations, not compiler proofs.

## Naming

- **NAME-NO-ABLE.** No trait, type or alias uses a capability suffix (`-able`,
  `-ible`).
- **NAME-CAPABILITY.** A capability is named by its verb or a standard short
  noun: `Hash`, `Add`, `Iterate`.
- **NAME-NO-INTO.** A name states the capability, not a conversion the user never
  performs. `Iterate` replaces both `Iterable` and the `IntoIterator` form.
- **NAME-NO-LAW-CLAIM.** A trait doesn't claim laws its instances break, so it is
  `Num`, not `Ring`.

| Current | Proposed |
|---|---|
| `Addable`, `Subtractable`, `Multipliable`, `Negatable` | `Add`, `Sub`, `Mul`, `Neg` |
| `IntegerPower` | `Pow` |
| `Iterable`, `Iterator` | `Iterate`, `Iter` |
| `IterableSupport` | `IterSupport`, until default methods can name `Self::Item` in a local |
| `RealEmbeddable`, `BasisRealizable<B>` | `EmbedReal`, `RealizeBasis<B>` |
| `-Iterator` types | `-Iter`: `MappedIter`, `FilterIter`, `FilterMapIter`, `FlatMapIter`, `FlattenIter`, `ChainIter`, `SkipIter`, `SkipWhileIter`, `TakeIter`, `TakeWhileIter`, `MapWhileIter`, `InspectIter`, `IndexedIter`, `ListIter`, `SetIter`, `MapIter`, `MapKeysIter`, `MapValuesIter`, `MapEntriesIter`, `TupleIter`, `BytesIter`, `RangeIter` |
| `StrictZipIterator` | `ZipIter`, since strict zip is the only zip |
| `Testable<B>`, `TypeTest<B>` | `TestOf<B>`, `Narrow<B>` ([type-forms.md](type-forms.md)) |

`MappedIter` and `MapIter` are distinct on purpose: the first is the adapter, the
second is `Map`'s iterator. `Hashable`, `Comparable`, `Cloneable` and `Printable`
appear only in canonical spec prose and leave with this rename.

## Equality and hashing

```telos
/// `==` is an equivalence relation on Self: reflexive, symmetric and transitive.
trait Eq {
  ==(_ other: Any) -> Bool
}

/// Stable while the value is stored. Equivalent keys hash equally.
trait Hash {
  hash -> Int
}
```

- **EQ-LAW.** `Eq` adds a law, not a route: `Any#==` already answers every value.
  So Telos has no `PartialEq`. A witness takes `Any`, as DSP-OVERRIDE-VARIANCE
  requires of any override of `Any#==`.
- **KEY-EQUIVALENCE / KEY-HASH-WITNESS.** Every `Hash` conformance carries canonical key-equivalence and key-hash evidence. The relation is total, reflexive, symmetric and transitive (KEY-EQUIVALENCE-LAW); equivalent keys have equal key hashes (KEY-HASH-AGREE / HASH-AGREE). Collections consume this witness rather than guessing from runtime categories. Key equivalence is distinct from public `==` and `===` (KEY-NO-EQ-CONFLATION).
- **KEY-NUMERIC-SVZ.** Numeric evidence implements SameValueZero across Int, Float and LargeInt: all NaNs form one key class, signed zeros form one class, and exactly equal integral representations form one class. Each class has one matching hash.
- **KEY-DATA-COMPOSES.** Derived Data key equivalence compares corresponding component witnesses recursively, with different exact data types or cases unequal; key hash combines their hashes. Ordinary structural `==` remains unchanged. Identity-derived keys use identity and identity hash.
- **KEY-CUSTOM-WITNESS.** The semantic `Hash` witness carries the paired operations. A user-defined `Hash` with lawful `Eq` may use its `Eq` as key equivalence. A user-defined `Hash` without `Eq` supplies a companion `KeyEq` conformance:

  ```telos
  trait KeyEq {
    keyEquivalent(_ other: Any) -> Bool
  }
  ```

  The compiler attaches that operation to the canonical `Hash` witness; `Hash` has no `KeyEq` supertrait. The implementation must return false for values outside its key domain, except for explicitly shared key domains whose participants agree symmetrically and transitively on comparison and hashing. A hash-only conformance without derived or explicit key evidence is rejected. As with `Eq`, the compiler checks the witness exists but does not claim to prove its laws.
- **HASH-NO-EQ-SUPER.** `Hash` has no `Eq` supertrait, which is what lets `Float`
  be `Hash` without being `Eq`.
- **HASH-NO-MUTABLE.** Mutable collections keep structural `==` and never conform to
  `Hash`. `List<T> |= Eq` holds when `T |= Eq`.
- **HASH-NOT-UNIVERSAL.** `hash` is not on `Any`. A send of `hash` to a type that
  doesn't conform is a compile error, or `MessageNotUnderstood` under `Dynamic`.
- **HASH-KERNEL.** `Number`, `String` and `Symbol` keep their kernel/native
  hashing rules and explicit conformance. `Bool`, as a `data` sum, receives
  `Eq`/`Hash` through ordinary derived-data rules; an optimized native hash may
  implement that derived behavior. The private Nil sentinel is not a language
  type and has no trait conformance.
- **HASH-DATA.** `Data` holds one shared internal native, `structuralHash`. A `data`
  declaration that is eligible for derived `Hash` gets a guarded `hash` entry and component-wise key-equivalence evidence; the entry targets `structuralHash`
  (COND-ENTRY, [route-sets.md](route-sets.md)), and the guard is the derivation's component
  conditions. No per-class code is generated. So `Pair<Int, List<Int>>` has no `hash` member,
  statically (SURF-CONDITIONAL) and at runtime (COND-DYNAMIC).
- **HASH-EXPLICIT-WITNESS.** `structuralHash` never witnesses an explicit impl.
  `impl Hash for Rational {}` compiles only if `Rational` declares `hash` itself. Otherwise a
  `data` that overrides only `==` would silently break HASH-AGREE.
- **HASH-OBJECT.** `Object` declares `identityHash`. A class with identity `==` exposes
  it as `hash` through DERIVE-IDENTITY. A class that overrides `==` writes its own
  witness or doesn't conform.
- **HASH-NO-BLANKET.** No blanket conformance exists on `Value`, `Data` or `Object`.
  - On `Value` or `Data`: `Pair<Int, Int>` and `Pair<Int, List<Int>>` share one class,
    but only the first has complete key-equivalence and hash evidence.
  - On `Object`: it would make `List |= Hash`, and no negative impl can remove that. It
    would also assert a law `List` doesn't keep (TOWER-LAWS).

  Conformance is decided at compile time per applied type, never per runtime value.
- **HASH-OVERRIDE-PAIR.** A subclass of a `Hash` type that overrides `==` must also
  override `hash`, or it is a compile error. `Map<A, V>` can hold a subclass instance, so
  the subclass inherits the law. The compiler can't prove the new hash correct, only that
  the author addressed it.

```telos
class Account { … }                             // identity ==: derives Eq and Hash

class Tag {                                     // overrides ==: no derivation
  ==(_ other: Any) -> Bool { … }
}

impl Eq + Hash for Tag {
  hash -> Int = self.name.hash
}
```

## Ordering

```telos
/// May answer `Unordered`.
trait PartialOrd {
  <=>(_ other: Self) -> Ordering
  <(_ other: Self) -> Bool = (self <=> other) === Ordering::Less
  <=(_ other: Self) -> Bool {
    let order = self <=> other
    order === Ordering::Less or order === Ordering::Equal
  }
  >(_ other: Self) -> Bool = (self <=> other) === Ordering::Greater
  >=(_ other: Self) -> Bool {
    let order = self <=> other
    order === Ordering::Greater or order === Ordering::Equal
  }
}

/// A total order consistent with `==`.
trait Ord |= PartialOrd + Eq {
  min(_ other: Self) -> Self
  max(_ other: Self) -> Self
  clamp(_ low: Self, _ high: Self) -> Self
}
```

- **ORD-NOT-UNIVERSAL.** `<`, `<=`, `>` and `>=` are not on `Any`. On `Any` they would
  type-check for every value and fail at runtime, `Number#<(_ other: Number)` would
  break DSP-OVERRIDE-VARIANCE, and `Responds<#<(_)>` would be vacuous.
- **ORD-TOTAL-LAW.** `<=>` on `Self` never answers `Unordered` for an `Ord` type.
  This is a law and not a narrowed result type: `Int` has one `<=>(_ other: Number)`,
  which can receive NaN. An ordered algorithm raises when an `Ord` type answers
  `Unordered`.
- **ORD-SELECTOR.** `<=>` has one selector, `<=>(_)`, in the checker, compiler and VM. It
  is an ordinary, overridable, bilateral send. `compare(_)` has no alias and becomes an
  ordinary name, so `<=>` never consults it. `Float#totalCompare`, `TermOrder.compare` and
  `Goals.compare` are unrelated and stay.
- **ORD-REFLECTED-FROM.** The reflected candidate is `<=>(from:)`, sent to the right
  operand with the left operand as `from`, like every other reflected operator. It answers
  for the whole site (`left <=> right`), so the VM applies no result reversal. A type that
  wants cross-type ordering declares `<=>(from:)` explicitly. Override variance gives
  OP-REFLECTED-SUB for this operator.

| Type | `Eq` | `Hash` | `PartialOrd` | `Ord` |
|---|---|---|---|---|
| `Int` | yes | yes | yes | yes |
| `Float` | no | yes | yes | no; `totalCompare` is its explicit total order |
| `Rational`, `Duration`, `Timestamp`, `Instant`, `UtcOffset`, `Date`, `Time`, `DateTime`, `StringIndex` | explicit | explicit | explicit | explicit |
| `String`, `Symbol` | yes | yes | where `<=>` is declared | where `<=>` is declared |
| `Bool` | derived | derived | where `<=>` is declared | where `<=>` is declared |
| `data` | derived | derived | explicit | explicit |
| Mutable collections | when elements are `Eq` | never | no | no |
| `class` with identity `==` | derived | derived | explicit | explicit |
| `class` overriding `==` | explicit | explicit | explicit | explicit |

## Operators

```telos
trait Add { +(_ other: Self) -> Self }
trait Sub { -(_ other: Self) -> Self }
trait Mul { *(_ other: Self) -> Self }
trait Div { /(_ other: Self) -> Self }
trait FloorDiv { ~/(_ other: Self) -> Self }
trait Mod { %(_ other: Self) -> Self }
trait Pow { **(_ exponent: Int) -> Self }
trait Neg { - -> Self }

trait BitAnd { &(_ other: Self) -> Self }
trait BitOr { |(_ other: Self) -> Self }
trait BitXor { ^(_ other: Self) -> Self }
trait BitNot { ~ -> Self }
trait Shl { <<(_ shift: Int) -> Self }
trait Shr { >>(_ shift: Int) -> Self }

/// Available operations only. No ring or field laws are claimed.
trait Num |= Add + Sub + Mul + Neg + Zero + One {}
trait Frac |= Num + Div {}
```

| Trait | Conforms | Excluded because |
|---|---|---|
| `Add`, `Sub`, `Mul` | `Int`, `Float`, `Rational`, and `Complex<T>`, `Quaternion<T>` by their component capabilities | |
| `Neg` | `Int`, `Float`, `Rational` | |
| `Div` | `Float`, `Rational`, `Complex<T>` by its component capabilities | `Int / Int` is `Float` |
| `FloorDiv` | `Int` | `Float ~/ Float` is `Int` |
| `Mod` | `Int`, `Float` | |
| `Pow` | `Rational` | `Int ** negative` is `Float` |
| Bit traits | `Int` | |

- **OP-CLOSED.** Core operator traits are closed over `Self`. There is no `Add<R>`
  with an `Output`: it needs `T |= Add<T, Output = T>` in ordinary generic code. A class can still
  answer several operand types with a route set ([route-sets.md](route-sets.md)).
- **OP-MIXED-CONCRETE.** Mixed-type operators such as `Timestamp + Duration` are
  ordinary sends and need no trait.
- **OP-MIXED-GENERIC.** Mixed-type generic code uses the surface layer, not a parallel
  trait family:

  ```telos
  scale<S>(_ k: S) -> Vector<ResultFor<T, #*(_), (), Pack<S>>>
    where T |= Applies<#*(_), (), Pack<S>>
  ```

- **OP-FLOOR-LAW.** For `Int`, `(a ~/ b) * b + a % b == a`. `Mod` is named for floor
  remainder, Haskell's `mod`, not Rust's truncating `Rem`.
- `and`, `or` and `not` have no traits. `S >> #sel` is `Behavior#>>`
  ([families.md](families.md)) and doesn't involve `Shr`.

## Numeric routes

`Number#+(_ other: Number) -> Self` promises `Int` for `1 + 2.5`. Route sets state each
result ([route-sets.md](route-sets.md#number)):

```telos
native primitive class Number is Value {
  const native primitive +(_ other: Number) -> Number
}

native primitive class Int is Number {
  const native primitive +(_ other: Int) -> Int
  const native primitive +(_ other: Float) -> Float
  const native primitive +(_ other: Number) -> Number
}

native primitive class Float is Number {
  const native primitive +(_ other: Number) -> Float
}

impl Add for Int {}     // covered by the Int arm
impl Add for Float {}   // contravariance: Float <: Number
```

`-` and `*` take the same shape. `/` stays `(Number) -> Float` and `~/` becomes
`(Number) -> Int`. On `Int`, `**` returns `Number`.

## Reflected operators

Reflected selectors such as `+(from:)` are separate selectors, so override variance
doesn't relate them to `+(_)`. Without these rules, a proven `a + b` at `T |= Add` could
run a subclass's `+(from:)` and return any type.

- **OP-TRAIT-DIRECT.** Operator traits constrain only the direct route. There are no
  reflected traits.
- **OP-REFLECTED-SUB.** If `B <: A` and `B` declares a reflected operator accepting `A`,
  its result is a subtype of the result of `A`'s direct route. This is checked at `B`'s
  declaration and covers the reflected-first path, which needs a strict subclass.
- **OP-REFLECTED-CHECKED.** A reflected candidate reached through a decline is a dynamic
  route, and its result is checked against the site's `R` (DSP-RESULT-EXPECTS).
- **OP-PROBE-ENTRY.** In a bilateral probe frame, an argument that fails the entry check
  declines instead of raising. A monomorphic `+(_ other: Rational)` then takes part in
  bilateral dispatch with no `unsupported()` call.
- **OP-STATIC-BOUND.** Static target selection treats a bare type-parameter operand as
  its bound. `1 + custom`, where `custom` defines `+(from:)` and isn't a `Number`, refutes
  the direct route and selects the reflected one.

## Iteration

```telos
/// One stateful, single-pass traversal. After `None`, `next` stays `None`.
trait Iter {
  type Item
  next -> Option<Self::Item>
  // map, filter, take, skip, zip and the other adapters are provided here.
}

/// A value that can produce a traversal. Unless it is itself an `Iter`, each read
/// of `iter` starts an independent traversal.
trait Iterate where Self::Cursor |= Iter, <Self::Cursor as Iter>::Item == Self::Item {
  type Item
  type Cursor
  iter -> Self::Cursor
  // each, fold, find, any, all and the other consumers are provided here.
}

impl<I> Iterate for I where I |= Iter {
  type Item = <I as Iter>::Item
  type Cursor = I
  iter -> I = self
}

trait Collect {
  type Item
  Self.collect<I>(_ source: I) -> Self where I |= Iterate<Item = Self::Item>
}

impl<T> Collect for List<T> { type Item = T }
impl<T> Collect for Set<T> where T |= Hash { type Item = T }
impl<K, V> Collect for Map<K, V> where K |= Hash { type Item = (key: K, value: V) }
```

- **ITER-SELECTOR.** `iter` replaces the getter `iterator`. `for` sends `iter` once and
  then `next`. The semantics in `docs/specs/iterator.md` otherwise stand, including
  `next` as a getter. Static structural `for` is unaffected.
- **ITER-BLANKET.** The blanket impl is the only source of `iter` on an `Iter`. The
  `iterator` default on the trait and the copies on each adapter go away.
- **ITER-CURSOR-TYPE.** "Cursor" as an associated type names the traversal `iter`
  produces. There is still no public position protocol separate from the traversal.
- **ITER-TYPED-CONSUMERS.** Consumers return no `Dynamic` collection:

  ```telos
  // On Iterate:
  collect<C>() -> C where C |= Collect<Item = Self::Item>
  toSet -> Set<Self::Item> where Self::Item |= Hash
  toMap<K, V>() -> Result<Map<K, V>, CollectionConflict>
    where Self::Item == (key: K, value: V), K |= Hash
  group<K>(by key: (Self::Item) -> K) -> Map<K, List<Self::Item>> where K |= Hash
  partition(where predicate: (Self::Item) -> Bool) -> (List<Self::Item>, List<Self::Item>)
  ```

- **ITER-CONTAINS-UNBOUNDED.** `contains` stays unbounded, because every value has `==`
  and `[1.0].contains(1.0)` must work.
- **SEQ-RESERVED.** `Seq` is reserved for ordered positional access
  (`Seq |= Iterate + Size + Index<Int>`). It is the candidate for probe 10's
  `PositionalPack<T>` surface, once probe 10 settles lanes.

## Keyed collections

`Map<Never, V>` may satisfy its `Hash` key bound through
NEVER-VACUOUS-TRAIT when the elaborated `Hash` contract is eligible. This is
compiler-derived evidence only; it does not give `Never` a runtime `hash`
member.


```telos
native class Map<K, V> is Collection where K |= Hash { … }
native class Set<T> is Collection where T |= Hash { … }
```

- **KEY-HASH.** `Map`, `Set`, `Bag`, `MutableBag`, `OrderedSet` and `IndexedDict` require
  their key or member type to conform to `Hash`. `Bijection<K, V>` requires it of both.
  `RangeMap` is order-keyed and is not covered.
- **KEY-NO-DYNAMIC.** `Dynamic` doesn't discharge the bound
  (`docs/specs/generic-constraints.md:336`), so `Map<Dynamic, V>` is a compile error.
- **KEY-PROPAGATES.** A wrapper restates the bound. There are no implied bounds.
- **ANY-HASH.** `any Hash` is the explicit type for heterogeneous keys. It meets the
  criterion at `errors.md:16`.
  - **ANY-HASH-SELF.** `any Hash |= Hash`.
  - **ANY-KEY-RELATION / KEY-EXISTENTIAL.** `any Hash` retains a heterogeneous key witness capable of comparing exact values and hashing them. Numeric keys retain SameValueZero, so `1` and `1.0` are one key. Incompatible key domains compare unequal; cross-type numeric evidence agrees on the shared numeric key classes.
  - A `Dynamic` value enters through a visible check: `if d is any Hash { … }`.
- **GEN-INFER-ANY.** Under DSP-DYNAMIC-GENERIC-INFER, an unmatched parameter bounded by
  `T |= Tr`, with `Tr` dispatchable, takes `any Tr`.
- **KEY-ADMISSION-RETAINED.** The runtime key admission check stays until reflective
  construction of a keyed collection also checks the bound. Removing it is then a
  separate, benchmarked change.

## Derived conformance

The `data` rules below apply to products and sums alike, including nullary
variants such as `Bool::True` and `Bool::False`.

These use the guarded rules of `docs/specs/objects/traits.md:821`, computed by the
compiler and never written by hand. The `data` rules apply to every `data`, including
recognized products (RECOG-DATA).

- **DERIVE-EQ.** `D |= Eq` when every component is `Eq` and `==` isn't overridden.
- **DERIVE-HASH.** `D |= Hash` when every component provides a complete `Hash` key witness and neither `==` nor `hash` is overridden. Both key equivalence and hash compose recursively.
- **DERIVE-OVERRIDE-EXPLICIT.** A `data` that overrides `==` or `hash` states its own
  conformance: `impl Hash for Rational {}`.
- **DERIVE-IDENTITY.** A class derives `Eq` and `Hash` when its effective `==` is the root
  native and its class chain declares no `hash`. Identity is reflexive and stable even
  with mutable fields, so the laws hold, and `List` is excluded by its own `==`. Declared
  classes are closed, so this is decided at declaration.
- **DERIVE-NO-ORD.** Ordering is never derived, because field order shouldn't silently
  define an ordering.

### Recursive `data`

`docs/specs/generic-constraints.md:333` makes a cyclic rule application a non-proof. Applied
to derivation, that rejects `data Expr { Lit(Int), Add(Expr, Expr) }` and
`data Tree(children: List<Tree>)`, which are the ordinary cases. Derived `Eq` and `Hash` get an
exception, and nothing else does.

- **DERIVE-COINDUCTIVE.** While proving `D |= Eq` or `D |= Hash`, reaching the same
  `(subject, trait)` again counts as success when the cycle passes through a derived `data`
  step. Every other obligation must still hold, including explicit conditional impls such as
  `List<T> |= Eq where T |= Eq`. User-written guarded rules and every other trait stay
  inductive.
  - It is limited to `Eq` and `Hash` because they have no associated types and no members that
    return `Self`-dependent types, so a cycle can't fabricate type-level evidence.
- **DERIVE-SCC-ATOMIC.** Evidence for a strongly connected group of types publishes all at
  once or not at all, which is the "no partial evidence" rule applied to the group. A refutation
  made while an assumption was open is never memoized, so the answer doesn't depend on which
  member was asked first.
- **DERIVE-REGULAR.** If a cycle in the component graph grows its type arguments, nothing is
  derived. `data Nested<T>` containing `Nested<List<T>>` is the example. The author writes an
  explicit impl, and the diagnostic says so. Cycles that return to the same instantiation, or
  to a finite set of them, are regular.
- **EQ-CYCLE-DEPTH.** `Eq` laws apply only where `==` terminates. A mutable `List` can contain
  itself, so structural `==` on such a value raises `ResourceExhausted::Depth` when the descent
  passes the depth limit, instead of looping. `hash` has no such case: value edges are
  well-founded (VALUE-WELL-FOUNDED), mutable collections are never `Hash`, and identity-hashed
  objects don't descend.

| Type | `Eq` | `Hash` |
|---|---|---|
| `data Expr { Lit(Int), Add(Expr, Expr) }` | yes | yes |
| `data Tree(children: List<Tree>)` | yes | no; `List` is never `Hash` (HASH-NO-MUTABLE) |
| `data Nested<T> { Leaf(T), Wrap(Nested<List<T>>) }` | no; explicit impl | no; explicit impl |

`data Point(x: Float, y: Float)` is therefore `Hash` but not `Eq`. A component of type
`Any`, `Dynamic` or `any Error` blocks both, so such errors are not hash keys. A `data`
with an `Account` component derives both, since `Account` does.

`Zero` and `Default` are not vacuously satisfied by `Never`: their `Self.*`
requirements need class-side witnesses (NEVER-VACUOUS-TRAIT).

## Supporting traits

```telos
trait Zero { Self.zero -> Self }
trait One { Self.one -> Self }
trait Bounded { Self.min -> Self; Self.max -> Self }

/// A value domain with a discrete integer coordinate.
///
/// Valid ordinals form one contiguous interval of Int. Boundary operations are
/// total: they answer None instead of raising or wrapping.
trait Enum where Self <: Value {
  ordinal -> Int
  Self.fromOrdinal(_ ordinal: Int) -> Option<Self>
  successor -> Option<Self>
  predecessor -> Option<Self>
}

trait Default { Self.default -> Self }
trait Clone where Self <: Object { clone -> Self }
trait Size { size -> Int; isEmpty -> Bool = self.size == 0 }
trait Index<K> { type Output; [_ key: K] -> Self::Output }
trait IndexMut<K> |= Index<K> { [_ key: K] = (_ value: Self::Output) -> Unit }
```

`Semigroup`, `Monoid`, `Additive` and `Multiplicative` keep their names, since `Sum` and
`Product` are sealed reflection traits. `Enum` is the discrete-value capability; the sum
tower now uses `SumData`, so the Haskell-established name is available. `Size` avoids
"measure", which the Measure package uses. `Clone` is limited to `Object` by
VALUE-NO-COPY.

- **ENUM-VALUE.** `Enum` is an ordinary law-bearing capability on `Value`, not a
  structural-sum classifier. Non-sum values may conform, and sum roots do not conform
  merely because they are sums.
- **ENUM-ROUNDTRIP.** For `T |= Enum`, `T.fromOrdinal(x.ordinal)` is
  `Some(y)` with `y === x` for every `x: T`; conversely, if
  `T.fromOrdinal(i)` is `Some(x)`, then `x.ordinal == i`.
- **ENUM-CONTIGUOUS.** The valid ordinals of one `Enum` type form one contiguous
  interval of `Int`. An integer strictly between two valid ordinals is also valid.
- **ENUM-TOTAL.** `successor`, `predecessor` and `fromOrdinal` do not raise merely
  because an enumeration boundary is reached. `successor` and `predecessor` answer
  `None` at the corresponding edge.
- **ENUM-ADJACENT.** Where the adjacent ordinal is representable,
  `successor` / `predecessor` agree with `fromOrdinal(ordinal ± 1)`.
  The implementation may avoid forming an overflowing intermediate `Int`.
- **ENUM-ORTHOGONAL.** `Enum`, `Sum`, `Product`, `Ord` and `Bounded` are
  independent capabilities/classifications. `Sum` enumerates variants; `Enum`
  enumerates values. None is a supertrait consequence of another.
- **ENUM-ORD-AGREE.** When `T |= Enum + Ord`, the semantic order must agree with
  ordinal order: for `a, b: T`, `a.ordinal < b.ordinal` exactly when
  `(a <=> b) === Ordering::Less`.
- **ENUM-EXPLICIT-DERIVE.** Sum shape never implicitly derives `Enum`. A sum opts
  in by writing trailing `deriving Enum`.
- **ENUM-DERIVE-NULLARY.** The compiler accepts `deriving Enum` only when every
  declared variant is nullary. Payload-bearing sums must provide an ordinary explicit
  `Enum` implementation if they genuinely have a discrete value domain.
- **ENUM-DERIVE-APPLICABLE.** For an exact applied sum, the generated ordinal domain
  is the applicable variants in source order, densely numbered from zero. This keeps
  GADT applications contiguous while preserving `Variant.index` as distinct
  declaration metadata.
- **ENUM-DERIVE-AUTHORITY.** `deriving Enum` is an explicit behavioral export by the
  sum declaration. It may construct otherwise non-public nullary variant values through
  `fromOrdinal`, but it grants no reflective authority over those variants.

## Not adopted

| Trait | Why |
|---|---|
| `PartialEq` | `Any#==` already fills the role. |
| `Add<R>`, `Output` | See OP-CLOSED. |
| `Into<T>` | A `.into` send names no target (FROM-NO-INTO). `From<S>` is adopted, and used through `as` ([conversions.md](conversions.md)). |
| `Show`, `Display` | `toString` is universal and carries no law (TOWER-LAWS). This waits for a formatting design around `TextWriter`. |
| `Call` | BW-028 owns the name. |
| `Product`, `Sum`, `Fold`, `Stream`, `Generator` | These names are taken. |
| `Step` | Superseded by `Enum`, whose total boundary semantics are explicit. |

The dispatchability rule of `errors.md:16` already rejects `any Add` and `any Ord`
(`Self` in argument position) and `any Iter` (an associated type). Subclasses don't
inherit these conformances (`docs/specs/objects/traits.md:949`): `Shape#+ -> Shape` can't
witness `Add` for `Circle`.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| [class-tower.md](class-tower.md) | ORD-NOT-UNIVERSAL, HASH-NOT-UNIVERSAL, HASH-OBJECT and HASH-DATA change the surface split and `Data`. Closes "`Hash` on mutable collections". VALUE-WELL-FOUNDED sends `hash` to `Object` components. DATA-NO-CLASS allows DERIVE-IDENTITY. |
| [typed-dispatch.md](typed-dispatch.md) | GEN-INFER-ANY. |
| [core-errors.md](core-errors.md) | The reflected-operator rules. |
| [errors.md](errors.md) | ERR-EXISTENTIAL-EQ no longer covers hashing. |
| [recognized-products.md](recognized-products.md) | `Iterable` becomes `Iterate`. |
| `docs/specs/iterator.md` | The new names, and `:487` rewords "no public cursor" per ITER-CURSOR-TYPE. |
| `docs/specs/generic-constraints.md:333`, `:736` | Cyclic applications stay non-proofs, with one exception: DERIVE-COINDUCTIVE for derived `Eq` and `Hash`. |
| `docs/specs/numeric-capabilities.md` | The operator tables here would replace the current tables. |
| `docs/specs/objects/traits.md`, `docs/specs/objects/enums.md`, `docs/specs/source-declarations.md` | Adopt `Enum` as the ordinary discrete-value capability while keeping closed-sum `data` separate under `SumData`; add trailing `deriving Enum` for eligible nullary sums. |
| `docs/specs/collection-families.md:14`, `:309` | KEY-HASH would replace "no `Hashable` or `Comparable` requirement". |
| `docs/specs/numeric-types.md:53` | Unchanged. |
| `docs/specs/complex-numbers.md:16`, `docs/specs/telosdoc/semantic-links.md:287` | `compare` becomes `<=>` (ORD-SELECTOR). |

## Implementation

| Stage | Work |
|---|---|
| Before step 1 | Mechanical renames with no semantic change: `numbers/capabilities.telos`, `collections/iteration/.telos`, and the selector strings at `telos-core/src/compiler/lib/expr.rs:150`, `telos-semantic/src/checker/iteration.rs:254`, `telos-core/src/vm/dispatch.rs:231`, `telos-core/src/compiler/boundedness.rs:66` and `telos-core/src/artifact/validate.rs`. Regenerate `artifacts/universe.telosc`. |
| Step 2, class tower | Declare `Eq`, `Hash`, `PartialOrd`, `Ord` and `Enum`; withdraw the proposed `Step` trait. Move the comparison operators off `Any`. Add `impl Ord` for each type in the table that declares `<=>`. Decide `Substring#<=>(_ other: Dynamic)`. Apply ORD-SELECTOR: `telos-core/src/compiler/lib/expr.rs:3221`, `telos-semantic/src/checker/expression.rs:6049`, `telos-core/src/universe/primitives.rs:195`, `telos-core/src/primitive/number.rs:766`, `telos-semantic/src/const_native.rs:96`, the text at `telos-core/src/error.rs:286` and `telos-core/src/bytecode.rs:671`, about 18 `.telos` declarations and 91 `.compare(` lines outside `TermOrder` and `Goals` (a text count, not audited). A `<=>` miss on a type declaring `compare(_)` gets a "did you mean `<=>`" hint. |
| Step 6, surfaces | Derived conformance including DERIVE-IDENTITY, HASH-OVERRIDE-PAIR, KEY-HASH, `Collect`, typed consumers. Then HASH-NOT-UNIVERSAL, which must land with or after KEY-HASH, since collections rely on proven keys. |
| Step 7, typed dispatch | `Number` route sets ([route-sets.md](route-sets.md)), the OP rules, the fix to `binary_target_refutes` and `binary_target_may_accept` (`telos-semantic/src/checker/expression.rs:5989-6010`), `TryInvokeExact` entry checks (`telos-core/src/vm/dispatch.rs:2938`). |

Gate steps 2 and 7 on `scripts/bench.sh vm` and the Wren comparisons, because comparison
sends, operator dispatch and native return paths change. `x.compare(y)` is a single send,
while `x <=> y` runs the bilateral sequence, so rewritten internal calls may get slower.

**Package consumer.** `QuantityScalar` (`packages/measure/src/algebra/scalar.telos:5`)
reduces to `Frac + PartialOrd`. `ProductKind<Rhs>` and `QuotientKind<Rhs>` are type-level
kind traits and stay.

## To confirm

These motivating findings come from static reading. None has been run, and the rules above
stand either way. Each result only sets how urgent the matching fix is.

| Finding | Source |
|---|---|
| A reflected candidate can return the wrong type through a proven send. | `telos-core/src/vm/dispatch.rs:2924`, `typed-dispatch.md:198` |
| `1 + 2.5` is typed `Int`. No special case found in `expression.rs`; other checker files not ruled out. | `packages/universe/src/scalar/number.telos:11` |
| `a <=> b` is checked as `b.compare(a)` today: the checker looks up a direct `<=>(_)` and a reflected `compare(_)`, while the compiler uses `compare(_)` for both. ORD-SELECTOR removes the mismatch. | `telos-semantic/src/checker/expression.rs:5515`, `:6049`, `telos-core/src/compiler/lib/expr.rs:3221` |
| `a.<=>(b)` parses as an explicit send. The parser's member-name tables accept the token, but this wasn't confirmed after `.`. It decides whether a non-bilateral spelling exists. | `telos-ast/src/parser.rs:7718`, `:10164` |
| Which keyed classes actually hash their keys. Inferred from names and spec text, not native code. | `packages/universe/src/collections/` |
| Which VM bootstrap or native paths send `hash` to arbitrary values. | not read |
| Which `Collection` subclasses override `==`. One that doesn't derives identity `Eq` and `Hash` under DERIVE-IDENTITY. | `packages/universe/src/collections/` |

## Open

- **Inferred `Dynamic` keys.** The explicit footprint is 20 lines in 8 files. Keys
  inferred as `Dynamic` become compile errors and can only be counted once the bound
  lands and the corpus compiles.
- **Default methods naming `Self::Item`.** The limit noted at
  `collections/iteration/.telos:342` may keep `IterSupport` alive.
- **`Iterate<Item = …>` constraints.** A note from 2026-11-05 records associated-type
  equality failing on `chain` with concrete generic subjects. Recheck this before
  `Collect` depends on it.
- **`RangeMap` ordering bound.** `Ord`, or `PartialOrd` with a rejection path.
- **Key types** for `Map.from` (`collections/map.telos:120`) and `Module#metadata`
  (`reflection/module.telos:44`), to align with
  [reflection-metadata.md](reflection-metadata.md).
- **Narrowing `Ord#<=>`.** Possible if type functions over routes arrive.
- **Streaming `Hasher`.** Including any HashDoS hardening. `hash -> Int` stands until then.
- **`===`-keyed collection.** It would accept any value with no bound, since `===` is
  always stable. It can't replace `Map`, because `1` and `1.0` must stay one key under
  SameValueZero.
- **`Show`.** See Not adopted.

## Invariants

| ID | Statement |
|---|---|
| CORE-BOUND-ONLY | core traits are bounds plus laws, never a dispatch path |
| NAME-NO-ABLE | no capability suffixes in names |
| NAME-CAPABILITY | capabilities are named by verb or standard short noun |
| NAME-NO-INTO | names state the capability, not a conversion |
| NAME-NO-LAW-CLAIM | a trait claims no law its instances break |
| EQ-LAW | `Eq` adds a law to `Any#==`; there is no `PartialEq` |
| HASH-AGREE | key-witness-equivalent keys hash equally |
| HASH-NO-EQ-SUPER | `Hash` has no `Eq` supertrait |
| HASH-NO-MUTABLE | mutable collections never conform to `Hash` |
| HASH-NOT-UNIVERSAL | `hash` is not on `Any` |
| HASH-KERNEL | Number/String/Symbol use kernel hashing; Bool follows derived-data Hash; the private Nil sentinel has no conformance |
| HASH-DATA | `data` has a guarded `hash` entry over one shared native, present only where derived `Hash` holds |
| HASH-EXPLICIT-WITNESS | `structuralHash` never witnesses an explicit `Hash` impl; the type must declare `hash` |
| HASH-OBJECT | `identityHash` is on `Object`; a class exposes it as `hash` only through DERIVE-IDENTITY or its own witness |
| HASH-NO-BLANKET | no blanket `Hash` on `Value`, `Data` or `Object`; conformance is per applied type |
| HASH-OVERRIDE-PAIR | a subclass of a `Hash` type that overrides `==` must override `hash` |
| ENUM-VALUE | `Enum` is a discrete-value capability on `Value`, independent of sum structure |
| ENUM-ROUNDTRIP | `ordinal` and `fromOrdinal` are mutual inverses on valid coordinates |
| ENUM-CONTIGUOUS | valid ordinals form one contiguous integer interval |
| ENUM-TOTAL | enumeration boundaries answer `None`; they do not raise or wrap |
| ENUM-ADJACENT | successor/predecessor agree with adjacent valid ordinals |
| ENUM-ORTHOGONAL | `Enum`, `Sum`, `Product`, `Ord` and `Bounded` imply none of each other |
| ENUM-ORD-AGREE | where both hold, `Enum` ordinal order agrees with `Ord` |
| ENUM-EXPLICIT-DERIVE | sum shape alone never derives `Enum`; the declaration writes `deriving Enum` |
| ENUM-DERIVE-NULLARY | derived `Enum` is accepted only when every declared variant is nullary |
| ENUM-DERIVE-APPLICABLE | exact applications densely enumerate applicable variants in source order |
| ENUM-DERIVE-AUTHORITY | `deriving Enum` exports value enumeration, not private variant metadata |
| ORD-NOT-UNIVERSAL | comparison operators are not on `Any` |
| ORD-TOTAL-LAW | `Ord` excludes `Unordered` by law; ordered algorithms raise on a violation |
| ORD-SELECTOR | `<=>` has the one overridable selector `<=>(_)`, with no `compare(_)` alias |
| ORD-REFLECTED-FROM | the reflected candidate is `<=>(from:)` and its result is the site's result, not reversed |
| OP-CLOSED | core operator traits are closed over `Self` |
| OP-MIXED-CONCRETE | mixed-type operators need no trait |
| OP-MIXED-GENERIC | mixed-type generic code uses `Applies` |
| OP-FLOOR-LAW | `Int` floor division and `%` agree |
| OP-TRAIT-DIRECT | operator traits constrain only the direct route |
| OP-REFLECTED-SUB | a subclass's reflected result is a subtype of the ancestor's direct result |
| OP-REFLECTED-CHECKED | a reflected candidate reached through a decline has its result checked |
| OP-PROBE-ENTRY | an entry-check failure in a probe frame declines |
| OP-STATIC-BOUND | static target selection treats a bare type-parameter operand as its bound |
| ITER-SELECTOR | `iter` replaces `iterator` |
| ITER-BLANKET | the blanket impl is the only source of `iter` on an `Iter` |
| ITER-CURSOR-TYPE | `Cursor` names the traversal type, not a position protocol |
| ITER-TYPED-CONSUMERS | consumers return no `Dynamic` collection |
| ITER-CONTAINS-UNBOUNDED | `contains` needs no bound |
| SEQ-RESERVED | `Seq` is reserved for ordered positional access |
| KEY-HASH | keyed collections require `Hash` |
| KEY-NO-DYNAMIC | `Dynamic` doesn't discharge the key bound |
| KEY-PROPAGATES | wrappers restate the bound |
| ANY-HASH | `any Hash` is the explicit type for heterogeneous keys |
| ANY-HASH-SELF | `any Hash \|= Hash` |
| ANY-KEY-RELATION | `any Hash` numeric keys keep SameValueZero |
| GEN-INFER-ANY | an unmatched parameter with a dispatchable trait bound takes `any Tr` |
| KEY-ADMISSION-RETAINED | the runtime admission check stays until reflective construction checks the bound |
| DERIVE-EQ | `data` is `Eq` when its components are |
| DERIVE-HASH | `data` is `Hash` when its components are |
| DERIVE-OVERRIDE-EXPLICIT | overriding `==` or `hash` requires explicit conformance |
| DERIVE-IDENTITY | a class with root `==` and no declared `hash` derives `Eq` and `Hash` |
| DERIVE-NO-ORD | ordering is never derived |
| DERIVE-COINDUCTIVE | a derived `Eq` or `Hash` cycle through `data` is success; all other proofs stay inductive |
| DERIVE-SCC-ATOMIC | evidence for a cyclic group publishes whole, and assumption-dependent refutations are never memoized |
| DERIVE-REGULAR | a cycle that grows its type arguments derives nothing; an explicit impl is required |
| EQ-CYCLE-DEPTH | structural `==` on a self-containing value raises `ResourceExhausted::Depth` |

---

## data-product-bodies.md

# Telos NEXT — Product `data` Declaration Bodies

**Status:** Proposed specification section  
**Scope:** Inherent behavior declared directly on ordered and unordered product `data`.  
**Out of scope:** Sum-root inline behavior, variant-local bodies, independent body-declared instance storage.

## 1. Ordered product bodies

An ordered product may contain an inherent-behavior body after its component list:

```telos
data Counter(_ head: Int) {
  tail -> Stream<Int>
    = Counter(head + 1)
}
```

The parenthesized component list defines structural state.

The braces define inherent behavior.

A nullary ordered product with behavior remains explicit:

```telos
data Marker() {
  description -> String = "marker"
}
```

## 2. Unordered product bodies

An unordered product declares structural components and inherent behavior in the same braces:

```telos
data Point {
  x: Float
  y: Float

  magnitudeSquared -> Float
    = x * x + y * y

  Self.origin -> Point
    = Point(x: 0, y: 0)
}
```

Component declarations define the unordered structural row.

Getter, method, subscript, class-side, and other ordinary member declarations define behavior.

The parser and elaborator distinguish component declarations from behavioral member declarations by their existing declaration forms.

## 3. Sum bodies remain restricted

A braced body containing variant declarations defines a sum:

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

This specification does not permit ordinary inherent behavioral members in a sum body.

Shared sum behavior continues to be written in an `impl`.

A body MUST NOT mix:

- variant declarations and unordered product components;
- variant declarations and the new inline product behavior.

## 4. Body members are ordinary inherent members

Members declared directly in either product form use ordinary member grammar and ordinary member semantics.

Ordered example:

```telos
data Point(_ x: Float, _ y: Float) {
  translated(_ dx: Float, _ dy: Float) -> Point
    = Point(x + dx, y + dy)
}
```

Unordered example:

```telos
data Point {
  x: Float
  y: Float

  translated(_ dx: Float, _ dy: Float) -> Point
    = Point(x: x + dx, y: y + dy)
}
```

Ordinary modifiers such as access, `const`, `final`, and `overload` retain their ordinary meanings.

## 5. Equivalence with inherent `impl`

Moving an inherent behavioral member between a product declaration and an inherent `impl` MUST NOT change its member semantics.

For example:

```telos
data Counter(_ head: Int) {
  tail -> Counter = Counter(head + 1)
}
```

and:

```telos
data Counter(_ head: Int)

impl Counter {
  tail -> Counter = Counter(head + 1)
}
```

install the same inherent member.

The same rule applies to unordered products.

`impl` remains appropriate when implementation size, organization, generated code, or separation of concerns makes the declaration body crowded.

Trait conformance remains explicit:

```telos
impl SomeTrait for Counter {
  ...
}
```

Inline product behavior does not implicitly create trait conformance.

## 6. Shared coherence

Declaration-body members and inherent-`impl` members contribute to the same behavioral surface.

Two explicit declarations of the same member arm are subject to ordinary coherence regardless of source placement.

The declaration body has no precedence over `impl`.

Absent another explicit override rule, this is a duplicate:

```telos
data Counter(_ head: Int) {
  tail -> Counter = Counter(head + 1)
}

impl Counter {
  tail -> Counter = Counter(head + 2)
}
```

## 7. Direct component bindings

Inside an instance member owned by a product declaration, each named structural component is available as an implicit receiver-state binding.

Ordered:

```telos
data Point(_ x: Float, _ y: Float) {
  magnitudeSquared -> Float = x * x + y * y
}
```

Unordered:

```telos
data Point {
  x: Float
  y: Float

  magnitudeSquared -> Float = x * x + y * y
}
```

Bare component binding:

- directly reads the semantic component;
- does not require a synthesized getter;
- does not perform overridable dispatch;
- is available for private components to owner-authorized implementation code.

Ordinary local lexical bindings may shadow component bindings according to normal lexical name-resolution rules.

## 8. Qualified member access remains behavioral

Direct component binding and ordinary member dispatch are distinct.

Bare:

```telos
x
```

inside the owning implementation denotes direct structural component access.

Qualified:

```telos
self.x
```

uses ordinary member-access rules when a member `x` exists.

The compiler MUST NOT define bare component access merely as an overridable getter send.

## 9. Owner authority

Members written directly in a product declaration execute with declaration-owner authority.

An inherent `impl` legally authorized to implement the locally owned type has equivalent access to that type's non-public structural components.

Refactoring an inherent member from the declaration body into an authorized `impl` MUST NOT remove its access to private components.

## 10. Body declarations cannot add independent instance state

Every product component must be declared in the product's structural form:

- in the parenthesized component list for ordered products;
- as an unordered component declaration in the braced row for unordered products.

Behavioral declarations MUST NOT synthesize independent instance backing storage outside that structural state.

Any general property syntax that would synthesize class-style backing storage MUST either:

1. be rejected in product `data`; or
2. be defined elsewhere to denote an existing structural component.

Computed behavior is permitted.

## 11. Synthesized component getters

When a named component receives a synthesized getter, the getter is a faithful projection of that component.

It MUST return the corresponding structural component value.

An explicit behavioral member MUST NOT redefine the same getter selector to return unrelated behavior.

A conflicting declaration is a compile-time error unless another specification introduces a coherent customization mechanism.

Structural component identity does not depend on getter synthesis.

## 12. Initialization boundary

Inline product behavior does not make a complete receiver available during component initialization.

A component initializer MUST NOT call an ordinary instance member on a partially initialized `self`.

Class-side or module-level helpers remain available when ordinary typing and authority permit them.

## 13. Normative invariants

| ID | Requirement |
|---|---|
| `DATA-BODY-ORDERED` | `data D(...) { ... }` places behavior after ordered state. |
| `DATA-BODY-ROW` | Unordered `data D { ... }` may contain row components and inherent behavior. |
| `DATA-BODY-SUM-RESTRICTED` | Sum bodies do not gain ordinary inherent behavior in this specification. |
| `DATA-BODY-INHERENT` | Product declaration-body behavior is ordinary inherent behavior. |
| `DATA-BODY-NOT-STATE` | Behavioral declarations do not add structural state. |
| `DATA-BODY-IMPL-EQUIV` | Equivalent inherent body/`impl` placement does not change member semantics. |
| `DATA-BODY-COHERENCE` | Body and `impl` declarations share ordinary member coherence. |
| `DATA-COMPONENT-BINDING` | Owner instance members may directly bind named structural components. |
| `DATA-COMPONENT-NO-DISPATCH` | Bare component binding is not an overridable getter send. |
| `DATA-BODY-OWNER-AUTH` | Inline product behavior has declaration-owner authority. |
| `DATA-BODY-NO-BACKING` | Behavioral declarations cannot add independent instance backing storage. |
| `DATA-GETTER-FAITHFUL` | A synthesized component getter returns exactly its component. |

---

## data-product-construction-decomposition-authority.md

# Telos NEXT — `data` Construction, Decomposition, and Authority

**Status:** Proposed specification section  
**Scope:** Construction, defaults, visibility, initialization, decomposition, reflection, equality, and rendering for ordered and unordered product `data`.

## 1. Shared construction model

Every product `data` has one compiler-owned primary structural constructor.

The primary constructor is not an ordinary open user-extensible method family.

Its accepted explicit inputs are derived from:

- the complete structural component set;
- component defaults;
- component access;
- constructor access;
- product kind.

Authority changes which components a caller may explicitly provide. It does not change the semantic product shape.

## 2. Ordered component visibility

For an ordered product with components:

```text
c0, c1, ..., cn-1
```

component access MUST become no more permissive from left to right.

Every viewer therefore observes a prefix.

If a declaration would create a visible component after an inaccessible component, it is ill-formed.

## 3. Ordered defaults

For an ordered product, defaulted components MUST form a suffix:

```text
required*
defaulted*
```

If `ci` has an initializer, every later `cj` MUST also have an initializer.

`Option<T>` or another optional type does not imply omission. Omission requires a declared initializer.

Define `requiredEnd` as the number of leading non-defaulted components.

## 4. Ordered constructor admission

For caller authority `A`, let `visibleEnd(A)` be the length of the caller-visible component prefix.

Let `M` be the number of explicitly supplied positional components.

Construction is valid only if:

```text
requiredEnd <= M <= visibleEnd(A)
```

Every omitted suffix component is initialized by its declared initializer.

The constructor must not be declared more permissively than the least-visible required component permits.

## 5. Unordered component visibility

An unordered product is keyed by `FieldKey`.

Component access is independent per key; no left-to-right monotonicity rule applies.

For authority `A`, let:

```text
Visible(A)
```

be the set of component keys the caller may explicitly observe/initialize.

Source order and canonical key order do not constrain this visibility set.

## 6. Unordered defaults

Defaults on unordered components are independent.

A defaulted field does not force later source fields to be defaulted.

Let:

```text
Fields
Required = { k in Fields | component k has no initializer }
Defaulted = Fields - Required
```

A component's optionality for construction comes only from its initializer, not from its value type.

## 7. Unordered constructor admission

Let:

```text
S
```

be the set of keys explicitly supplied by the caller.

Construction is valid only if:

```text
Required ⊆ S
S ⊆ Visible(A)
```

and every omitted key has a declared initializer.

The primary constructor's access MUST be at least as restrictive as every required component. Equivalently, every caller admitted to the constructor must be authorized to explicitly initialize every required key.

The constructor is represented as one structural construction schema. The implementation MUST NOT eagerly synthesize one ordinary overload for every accepted subset of defaulted keys.

## 8. Explicit argument evaluation

Explicit argument expressions are evaluated once according to ordinary Telos call-evaluation order.

After successful evaluation, their values are assigned to the corresponding semantic component slots/keys.

For unordered construction, source spelling order of labeled arguments controls expression evaluation; canonical `FieldKey` order does not.

## 9. Default initializer evaluation

After explicit inputs have been assigned, omitted component initializers execute in declaration source order.

This rule applies to both product kinds.

For ordered products, source order is also component order.

For unordered products, declaration source order is initialization order only; it is not structural coordinate identity.

A default initializer executes with declaration-owner authority.

## 10. Definite initialization

Every semantic component MUST be initialized exactly once before publication.

A default initializer may read only component bindings definitely initialized before it executes.

An initializer MUST NOT rely on a complete first-class `self`.

Ordinary instance-member dispatch on a partially initialized receiver is forbidden.

Class-side or module-level helpers may be used when ordinary typing and authority permit them.

The compiler MUST reject a dependency that is not definitely initialized for every construction form in which the initializer may execute.

## 11. Publication

A product value becomes observable as a completed instance only after all semantic components are initialized and any applicable construction validation has completed.

No partially initialized `data` value may escape as a completed value.

## 12. Ordered decomposition

A caller may explicitly bind only components in its visible ordered prefix.

A rest-free ordered product pattern is exact: it claims complete semantic coverage.

For:

```telos
data Counter(
  _ head: Int,
  private _ step: Int = 1,
)
```

outside the owner:

```telos
Counter(head, ...)
```

may be valid, while:

```telos
Counter(head)
```

is invalid because it falsely claims complete coverage.

## 13. Unordered decomposition

An unordered pattern selects components by key, not by source or canonical position.

A caller may bind only keys in `Visible(A)`.

Conceptually:

```telos
User {
  name,
  active,
  ...
}
```

binds exactly those visible keys and discards the unmatched remainder.

A rest-free unordered product pattern is exact and must account for the complete semantic key set.

Reordering keys in an unordered pattern does not change which components it denotes.

## 14. Product rest

In a product pattern, `...` means:

> accept and discard all unmatched structural components.

For an ordered product, the remainder is the unbound suffix.

For an unordered product, the remainder is the unselected key set.

The rest marker:

- does not bind the remainder;
- does not materialize a remainder value;
- does not delegate structural authority;
- does not imply an open runtime product type.

## 15. Reflection authority

`Product` conformance and product kind are global facts.

Full structural shape may be authority-sensitive.

Construction, decomposition, and structural reflection MUST derive access decisions from the same component-access metadata.

A viewer projection is topology-specific:

```text
ordered: visible prefix
unordered: visible key subset
```

A weaker caller MUST NOT recover inaccessible component names, types, positions, keys, or values through privileged cached metadata.

## 16. Diagnostics

Diagnostics MUST NOT reveal structural metadata unavailable to the caller.

For an unprivileged caller they MUST NOT disclose:

- hidden component count;
- hidden component names or keys;
- hidden component types;
- exact hidden positions.

A diagnostic may state that exact structural coverage is unavailable and suggest a rest pattern.

## 17. Equality and hashing

Visibility does not affect complete-state operations.

For product `data`:

- `===` uses exact type and complete corresponding component state;
- structural `==` uses complete state unless explicitly overridden;
- derived `Eq` and `Hash` obligations include every component, including private components.

Ordered components correspond by ordinal coordinate.

Unordered components correspond by `FieldKey`.

Unordered equality and hashing MUST NOT depend on source declaration order.

## 18. Generated rendering

Compiler-provided structural rendering MUST NOT reveal inaccessible structural metadata.

For unordered products, any deterministic field traversal uses canonical `FieldKey` order, not source order.

Generated rendering may expose only globally exportable structure and may use an opaque remainder marker.

An explicitly author-written public `toString` is ordinary behavior and may intentionally expose information chosen by the author.

## 19. Interaction with product declaration bodies

Behavior declared directly in either product form does not affect construction or decomposition shape.

Direct component bindings in owner-authorized behavior refer to the complete semantic state, including private components.

Moving inherent behavior to an authorized `impl` does not alter these structural rules.

## 20. Normative invariants

| ID | Requirement |
|---|---|
| `DATA-ORDERED-ACCESS` | Ordered component visibility narrows monotonically left-to-right. |
| `DATA-ORDERED-DEFAULT-SUFFIX` | Ordered defaulted components form a suffix. |
| `DATA-ROW-ACCESS` | Unordered component visibility is an authority-filtered key set. |
| `DATA-ROW-DEFAULT-INDEPENDENT` | Unordered defaults are independent per key. |
| `DATA-CTOR-EXPLICIT` | Compiler never silently changes declared constructor access. |
| `DATA-CTOR-REQUIRED` | Every admitted caller can explicitly initialize every required component. |
| `DATA-CTOR-ORDERED-VIEW` | Ordered construction accepts only the caller-visible prefix. |
| `DATA-CTOR-ROW-VIEW` | Unordered construction accepts only caller-visible keys. |
| `DATA-CTOR-ROW-SCHEMA` | Unordered construction uses one schema, not an exponential set of generated overloads. |
| `DATA-INIT-EXACTLY-ONCE` | Every component is initialized exactly once. |
| `DATA-INIT-SOURCE-ORDER` | Omitted defaults execute in declaration source order. |
| `DATA-INIT-OWNER` | Omitted defaults execute with declaration-owner authority. |
| `DATA-INIT-NO-PARTIAL-SELF` | Initialization cannot expose a completed `self` before publication. |
| `DATA-DECOMP-AUTH` | Patterns may bind only structurally observable components. |
| `DATA-DECOMP-EXACT` | Rest-free product patterns claim complete semantic coverage. |
| `DATA-DECOMP-REST` | `...` discards unmatched components without observing or capturing them. |
| `DATA-DECOMP-ROW-KEYED` | Unordered decomposition selects by `FieldKey`. |
| `DATA-REFLECTION-AUTH` | Reflection uses the same authority metadata as construction and decomposition. |
| `DATA-DIAG-NO-LEAK` | Diagnostics do not expose inaccessible shape details. |
| `DATA-EQUALITY-COMPLETE` | Equality and derived hashing use complete state regardless of visibility. |
| `DATA-RENDER-SAFE` | Compiler-generated rendering does not expose inaccessible structure. |

---

## data-product-model.md

# Telos NEXT — `data` Product Model

**Status:** Proposed specification section  
**Scope:** Ordered and unordered product-shaped `data`, recognized products, complete structural state, and the product/sum boundary.  
**Out of scope:** Mixed products, sum-root inline behavior, variant-local bodies, functional update, transient/nonsemantic fields.

## 1. Core law

A `data` value is an immutable `Value` whose declared structural components are its complete semantic state.

Behavior declared for the type is not structural state and does not participate in product identity.

A product `data` MUST NOT contain independent hidden instance state outside its declared structural components.

## 2. Product kinds

A product has exactly one structural coordinate topology.

Telos defines two product kinds:

1. **Ordered product** — components are identified by ordinal position.
2. **Unordered product** — components are identified by `FieldKey`.

There are no mixed products.

## 3. Ordered products

An ordinary parenthesized product declaration is ordered:

```telos
data Point(_ x: Float, _ y: Float)
```

Its semantic coordinates are:

```text
0: x : Float
1: y : Float
```

The following are ordered products under this specification:

- ordinary `data D(...)`;
- `Tuple`;
- `Pack`;
- nullary parenthesized products;
- ordered exact-variant payloads under the existing sum model.

A component name or tuple label does not make an ordered product unordered.

## 4. Unordered products

An ordinary braced product declaration is unordered:

```telos
data Point {
  x: Float
  y: Float
}
```

Its semantic coordinates are the component `FieldKey`s:

```text
#x -> Float
#y -> Float
```

Source order is declaration metadata and initialization order. It is not structural coordinate identity.

Canonical `FieldKey` order MAY be used for deterministic reflection, rendering, iteration, hashing traversal, or storage. Canonical order MUST NOT create positional product semantics.

The recognized `Record` is also an unordered product:

```telos
intrinsic data Record<**Fs> { **Fs }
```

Nominal unordered products and `Record` share keyed coordinate semantics but remain distinct types according to ordinary nominal/recognized-product identity rules.

## 5. Braced `data`: unordered product or sum

A declaration of the form:

```telos
data Name {
  ...
}
```

is not intrinsically a sum.

Its structural declarations determine its category.

### Unordered product

A body containing unordered component declarations defines a product:

```telos
data User {
  name: String
  age: Int
}
```

### Sum

A body containing variant declarations defines a sum under the existing sum specification:

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

A declaration MUST NOT mix unordered product components and sum variants.

This specification does not add ordinary behavioral members to sum bodies.

A braced declaration containing no variants is interpreted as an unordered product; zero-variant sums are not introduced by this specification.

## 6. Structure and behavior are distinct

Both product kinds may carry inherent behavior.

Ordered:

```telos
data Rectangle(_ width: Float, _ height: Float) {
  area -> Float = width * height
}
```

Unordered:

```telos
data Rectangle {
  width: Float
  height: Float

  area -> Float = width * height
}
```

In both declarations, `area` is behavior and is not a structural component.

Adding, removing, or moving an inherent behavioral member MUST NOT change:

- product kind;
- component coordinates;
- exact structural identity;
- construction shape;
- decomposition shape;
- structural reflection;
- structural equality or hashing inputs.

## 7. Complete-state consequences

Every semantic component participates in complete-state operations regardless of visibility.

Component visibility does not remove a component from:

- `===`;
- structural `==`;
- derived `Eq` or `Hash` obligations;
- structural hashing;
- exact product shape;
- exact decomposition completeness.

Privacy is an authority rule over construction, observation, decomposition, and reflection. It does not remove private state from the value.

## 8. Component identity

Ordered components are identified by ordinal coordinate.

Unordered components are identified by `FieldKey`.

Component identity is independent of:

- synthesized getter selectors;
- source layout;
- physical storage slot;
- behavioral member declarations.

For unordered products, source order, canonical key order, and physical storage order are distinct.

## 9. Product classification and authority

Whether a type conforms to `Product` and which product kind it has are global semantic facts.

Authority MAY restrict which component metadata a caller can observe.

Authority MUST NOT change:

- exact type identity;
- `Product` conformance;
- product kind;
- semantic component coordinates.

## 10. Sum declarations

Existing sum declarations remain sums:

```telos
data Result<T, E> {
  Ok(_ value: T)
  Err(_ error: E)
}
```

This specification does not introduce:

- sum-root behavioral members inside the sum body;
- variant-local bodies;
- mixed variant/component bodies.

Exact variants continue to follow the existing sum specification and its `Product` classification rules.

## 11. Normative invariants

| ID | Requirement |
|---|---|
| `DATA-STATE-COMPLETE` | Declared structural components are the complete semantic state. |
| `DATA-NO-HIDDEN-STATE` | Product `data` has no independent instance state outside structural components. |
| `DATA-PRODUCT-ONE-KIND` | Every product has exactly one coordinate topology. |
| `DATA-PRODUCT-NO-MIXED` | Ordered and unordered coordinates cannot coexist in one product. |
| `DATA-ORDERED-COORD` | Ordered components are identified by ordinal coordinate. |
| `DATA-ROW-COORD` | Unordered components are identified by `FieldKey`. |
| `DATA-ROW-NO-POSITION` | Source/canonical order does not create row positional identity. |
| `DATA-BRACED-CLASSIFY` | A braced `data` is classified by its structural declarations, not by braces alone. |
| `DATA-NO-VARIANT-FIELD-MIX` | A declaration cannot mix sum variants with unordered product components. |
| `DATA-BEHAVIOR-NOT-STATE` | Inherent members do not become structural components. |
| `DATA-AUTH-IDENTITY` | Authority does not alter type identity, product kind, or component identity. |
| `DATA-COMPLETE-EQUALITY` | Complete-state equality and hashing include every semantic component. |

---

## descriptor-canonicalization.md

# Descriptor canonicalization

Status: ratified within the future proposal on 2026-11-06.

This document defines canonical formation of reified descriptor values. It does
not define a second type algebra. Semantic equivalence, subtyping, and union and
intersection laws remain owned by the canonical Telos type system. Descriptor
construction normalizes through that authority before interning
([reified-types.md](reified-types.md)).

## Canonical representation

- **DESC-INTERN-REPRESENTATION.** A `TypeId` identifies one interned canonical
  descriptor representation.
- **DESC-EQUIVALENCE-SEMANTIC.** Semantic type equivalence is defined by the
  canonical type relation, not by pointer or intern-node equality alone.
- **DESC-CANONICAL-UNIQUE.** Within a fragment whose canonicalizer is complete,
  semantically equivalent values normalize to the same descriptor
  representation and therefore the same `TypeId`.
- **DESC-INTERN-NOT-PROOF.** Outside such fragments, distinct canonical
  representations may still be semantically equivalent. Intern-node identity
  is not a substitute for semantic equivalence unless the relevant fragment
  guarantees canonical completeness.

## Intersections

Every stored `TypeDescriptor::Intersection` is canonical and normalized.

- **DESC-INTERSECTION-NORMAL.** All intersection descriptors use the canonical
  type-algebra normalizer.
- **DESC-INTERSECTION-FLAT.** An intersection never directly contains another
  intersection.
- **DESC-INTERSECTION-IDENTITIES.** Formation applies the existing identities:

  ```text
  A & Any   = A
  A & Never = Never
  A & A     = A
  A & B     = A, when A <: B
  ```

- **DESC-INTERSECTION-CARDINALITY.** After normalization, zero members become
  `Any`/`Top`, one member is represented directly, and two or more members use
  `TypeDescriptor::Intersection`.
- **DESC-INTERSECTION-ORDER.** Members are ordered by deterministic semantic
  descriptor fingerprint, never source order, display text, memory address,
  source binder names, or process-local allocation IDs.
- **DESC-NO-DISTRIBUTIVE-EXPANSION.** Formation does not require distributing
  intersection over union. Semantic equivalence may be broader than one eager
  structural representation where full normalization would be pathological.

For example, when no stronger subtype reduction applies, `A & B`, `B & A`,
`A & A & B`, and `A & Any & B` have one normalized representation.

## Generic binders

- **DESC-BINDER-SEMANTIC.** A generic binder's semantic identity is its scope
  and canonical position. Source names such as `T` and `U` are metadata only.
- **DESC-ALPHA.** `f<T>(_ x: T) -> T` and `f<U>(_ x: U) -> U` have the same
  canonical callable descriptor.
- **DESC-BINDER-SCOPE.** Nested binders and shadowing use an unambiguous
  canonical identity, such as binder depth plus parameter index. Its concrete
  implementation representation is not prescribed here.
- **DESC-BOUND-NORMAL.** Bounds are normalized and canonically ordered wherever
  source order is nonsemantic. Thus `T |= Hash, T <: Value` and `U <: Value,
  U |= Hash` do not differ solely by binder spelling or bound order.
- **DESC-SOURCE-NAME-METADATA.** Source parameter names remain available in
  declaration/reflection metadata. They do not participate in callable type
  identity, route-set equality, protocol equality, or canonical route ordering.

## Semantic fingerprints

`DescriptorFingerprint` is a buildwork concept, not necessarily a Telos-visible
type.

- **DESC-FINGERPRINT-DETERMINISTIC.** The same normalized semantic
  representation has the same fingerprint.
- **DESC-FINGERPRINT-NO-SOURCE-NAME.** A fingerprint excludes generic source
  binder names and source-order accidents.
- **DESC-FINGERPRINT-NO-RUNTIME-ID.** A fingerprint excludes pointer addresses,
  session-local interner numbers, and runtime object allocation identity.
- **DESC-FINGERPRINT-ORDERING.** `ROUTE-CANONICAL` may use the fingerprint as a
  stable tie-breaker for otherwise unordered canonical arm packs
  ([route-sets.md](route-sets.md)). A durable artifact fingerprint uses an
  explicitly portable encoding; it does not persist an in-memory `TypeId`.

## Singleton descriptors

A singleton descriptor may be formed only from a canonical static semantic
value admitted by the static-value subsystem.

- **DESC-SINGLETON-STATIC.** Arbitrary runtime values cannot form singleton
  type descriptors.
- **DESC-SINGLETON-NO-PROMOTION.** `TypeDescriptor.of(v)` does not create a
  singleton descriptor merely because the concrete runtime value is known;
  for example, `TypeDescriptor.of(3) == Int`.
- **DESC-SINGLETON-CANONICAL.** Interning keys singleton payloads by canonical
  static-value identity, not arbitrary runtime `Any` representation. An
  implementation may use `Singleton(StaticValueId)` internally while
  reflective projection materializes a Telos value.
- **DESC-SINGLETON-NO-HEAP-CAPTURE.** A singleton descriptor never retains an
  arbitrary mutable runtime object graph.
- **DESC-SINGLETON-PORTABLE.** Only static values with portable artifact
  encodings may be persisted in portable compiled artifacts. Session-local
  static values, if supported, remain nonportable.

Conceptually, `Singleton(mutableList)`, `Singleton(openFile)`, and
`Singleton(arbitraryClosure)` are invalid. `Singleton(#render(_))` and a
canonical static symbol are valid where the static-value subsystem admits
them.

## Complexity and artifacts

- **DESC-NORMALIZATION-BOUNDED.** Normalization terminates for supported
  descriptor fragments and does not require exponential distributive
  expansion. Subtype-redundancy elimination may use memoized semantic relation
  queries. If a future explicit budget is exhausted, the normalizer must not
  assert an incorrect equivalence.
- Portable artifacts encode descriptor payloads portably. Process-local
  interner IDs and runtime identities are not artifact identities.

## Examples and future tests

Future implementation tests should verify:

- alpha-equivalent callable descriptors and reordered equivalent bounds
  intern identically;
- intersection permutations, duplicates, `Any`, and known redundant
  supertypes normalize as specified without distributive expansion;
- arbitrary runtime heap values are rejected as singleton payloads, while
  admitted static values use canonical identity;
- fingerprints are stable across source binder renaming and do not depend on
  process-local IDs;
- session-local static values cannot enter portable artifacts.

---

## ellipsis.md

# Ellipsis

Status: ratified within the future proposal on 2026-11-05. Proposes converting
the `Ellipsis` singleton class (`packages/universe/src/object/ellipsis.telos`)
to nullary `data`.

## The type

```telos
/// The value of the expression `...`.
data Ellipsis()

impl Ellipsis {
  toString -> String = "..."
  toRepr   -> String = "..."
}
```

A nullary `data` type has exactly one semantic value per exact applied type
([data-objects.md](../../specs/objects/data-objects.md), Nullary Data
Objects), so `... === Ellipsis()` holds by structural `===`. `==` and `hash`
are derived, and the hash is constant. `data` is non-inheritable, so the old
`@sealed` is redundant.

## Rules

- **ELL-VALUE-ONLY.** Only the expression `...` evaluates to `Ellipsis()`.
  Two other spellings are not reified as it:

  | Spelling | Meaning | Reified as |
  |---|---|---|
  | `#route(_, ...)` | selector-pattern metasyntax | the pattern's own `data` cases (selectors.md) |
  | `(...)`, `Pack<...>` | contextual type-level ellipsis | type forms (reified-types.md) |

- **ELL-NULLARY-DATA.** `Ellipsis` is a nullary `data` type, not a class and
  not an `object`. It has no state and no identity need, so an `object`
  declaration is the wrong contract. The following are removed:
  - `Ellipsis.instance`, `Ellipsis.create` and `Ellipsis.call`;
  - the lowercase `ellipsis` global;
  - the hand-written `==`, `hash`, `toString` and `toRepr` bodies;
  - the lazy `_instance` slot.
- **ELL-NO-ROOT.** `SemanticRoots.ellipsis` and its GC root are removed. The
  expression `...` still lowers to `GetEllipsis` (opcode 71), kept for
  artifact V1 compatibility. The opcode now pushes the canonical `Ellipsis()`
  value, not a bootstrap-published root.

## To verify before implementation

1. The constant pool and `.telosc` capture can represent a nullary `data`
   constant. `telos-core/src/artifact/capture.rs` rejects some constants as
   non-portable.
2. An explicit `impl` overrides derived `toString` and `toRepr`.
3. A plain (non-`native`) `data Ellipsis()` needs no `UniverseKey` entry, as
   `Ordering` does.

## Migration

- `relations_sameness_matches_understands.telos` changes
  `... === Ellipsis.instance` to `... === Ellipsis()`.
- `packages/universe/docs/module-map.md` drops the `ellipsis` export.

## Invariants

| ID | Statement |
|---|---|
| ELL-VALUE-ONLY | only the expression `...` evaluates to `Ellipsis()` |
| ELL-NULLARY-DATA | `Ellipsis` is nullary `data`; no instance, call or global |
| ELL-NO-ROOT | no VM semantic root for `Ellipsis` |

---

## errors.md

# Errors

Status: ratified within the future proposal, revised 2026-11-06. Proposes replacing
the class-rooted model in `packages/universe/src/errors/error.telos` and
amending ADR-0031 (the raisable root) if adopted.

Errors are `data` values that conform to the nominal trait `Error`. Error
hierarchies are expressed with supertraits (`|=`). Closed families of errors
are `data` sums.

## The trait

```telos
/// Behavioral contract of every raisable value.
/// Dispatchable: no `Self` in argument position, no associated types, no
/// class-side requirements, so `any Error` is well-formed.
trait Error {
  /// One-line human-readable description. The raise envelope renders it.
  message -> String

  /// The error that led to this one. Leaf errors keep the default.
  cause -> Option<AnyError> = None

  /// Raise this error. `throw e` lowers to `e.raise()`.
  final native raise() -> Never
}

/// Existential: a value together with its reified type, where that type |= Error.
type AnyError = any Error

/// Grouping traits are supertraits of `Error`.
trait NetworkError |= Error {}
```

`cause`'s `= None` is an expression-bodied provided member, not a default
argument, so ADR-0036 is unaffected. For `final`, see
[final-members.md](final-members.md).

## Rules for error types

- **ERR-COMPONENT-SATISFIES.** A `data` component getter satisfies a
  requirement when it has the same selector and *exactly* the required type.
  The impl block may then be empty:

  ```telos
  data ConfigError(message: String)
  impl Error for ConfigError {}
  ```

- **ERR-COMPONENT-CLASH.** A component with a required selector but a
  different type is a compile error. So write `cause: Option<AnyError>`, or
  name the component `underlying: AnyError` and provide
  `cause -> Option<AnyError> = Some(underlying)`.
- **ERR-DERIVED-MESSAGE.** Built-in errors compute `message` from their
  structured components and never store it. User errors may store it, relying
  on ERR-COMPONENT-SATISFIES.
- **ERR-LEAF-NO-CAUSE.** Leaf errors declare no `cause` component.
- **ERR-ENVELOPE.** Origin, traceback and help text live in the raise
  envelope, never in the value, because `data` equality must not see them
  (ADR-0062). The old `_kind` and `_displaced` slots are removed:
  - kind is the error's type or case;
  - displacement is envelope metadata.
- **ERR-EXISTENTIAL-EQ.** Derived equality on an `AnyError` component compares the
  reified types first, then dispatches `==`. `Error` has no `Eq` or `Hash` supertrait,
  so a `data` with such a component derives neither `Eq` nor `Hash`
  ([core-traits.md](core-traits.md#derived-conformance)).

## Raising and catching

```telos
/// Runtime envelope of a raise. VM-owned; not structural.
native class Raised {
  native error -> AnyError
  native origin -> SourceLocation
  native traceback -> Traceback
  native help -> Option<String>
}
```

- `throw e` requires `e: E` where `E |= Error`. It lowers to `e.raise()`.
- `Block#on(_)(_)` matches through the membership kernel (NARROW-NOT-AUTHORITY,
  [type-forms.md](type-forms.md)):
  - a concrete type: `on(ParseError)`;
  - an exact variant: `on(IndexingError::Key(_))`;
  - a trait: `on(NetworkError)`, decided by the runtime conformance
    environment and covering every implementor through supertrait elaboration.
- The handler binds `e` at the matched type, or at `any Tr` for a trait. It can
  optionally bind the envelope too: `on(E) { e, raised -> … }`.
- `any NetworkError <: any Error` follows from the supertrait rule.
- Fatal VM failures are not `Error` values and do not construct `Raised`.
  In particular MEMORY-HOST-OOM-FATAL terminates through the runtime fatal
  path rather than attempting an ordinary catchable raise.

## `Result`

```telos
data Result<T, E> {
  Ok(_ value: T)
  Err(_ error: E)          // `Err`, not `Error`, so it can't collide with the trait
}

impl<T, E> Result<T, E> {
  /// General extraction: any Err is represented as structured UnwrapError.
  unwrap() -> T {
    match self {
      Result::Ok(v) => v
      Result::Err(e) => UnwrapError::ErrResult(e, None).raise()
    }
  }

  expect(_ note: String) -> T {
    match self {
      Result::Ok(v) => v
      Result::Err(e) => UnwrapError::ErrResult(e, Some(note)).raise()
    }
  }
}

impl<T, E> Result<T, E> where E |= Error {
  /// Direct error propagation for error-typed Results.
  get() -> T { match self { Result::Ok(v) => v; Result::Err(e) => e.raise() } }
}

impl<T> Block<T> {
  attempt() -> Result<T, AnyError> { … }
}
```

`E` is unconstrained on the type itself. `unwrap` and `expect` therefore work
for every error payload by raising `UnwrapError::ErrResult`; its `cause` chains
payloads that themselves conform to `Error`. Operations that specifically use
the payload's error meaning, such as `get`, carry `where E |= Error`.

## Core error types

### `TypeError`

```telos
/// A runtime type check failed.
data TypeError(
  expected: TypeDescriptor,
  /// What the VM tested: the value's most specific reified type.
  actual: TypeDescriptor,
  site: TypeCheckSite,
)

/// Where the failed check sits.
data TypeCheckSite {
  Argument(_ selector: Selector, _ slot: Int)   // slot order: positional, then labeled
  Assigned(_ selector: Selector)                // setter or subscript-set value
  Result(_ selector: Selector)                  // see DSP-RESULT-EXPECTS
  Field(_ owner: TypeDescriptor, _ name: Symbol)
  Cast
  Boundary                                      // a Dynamic → typed crossing
}

impl Error for TypeError {
  message -> String { "expected \(expected), got \(actual) at \(site)" }
}
```

`TypeError` doesn't carry the offending value. Add a `value: Any` component
only if handlers turn out to need it.

- **ERR-ROUTE-ARM-MISS.** When a selector entry exists but no route-set arm
  admits the call, the runtime error remains `TypeError`: `expected` is the
  normalized union from ROUTE-DIAG-EXPECTED-UNION, `actual` is the actual
  reified argument type, and `site` is the failing `Argument` or `Assigned`
  position. If the selector is absent entirely, dispatch follows the terminal
  miss and dNU rules instead. Static diagnostics may show route candidates,
  uncovered atoms, and meet-arm explanations without changing the runtime
  error representation.

### `MessageNotUnderstood` and `AccessError`

```telos
/// A terminal dispatch miss (DSP-DNU-ONLY-ON-MISS).
data MessageNotUnderstood(
  receiver: Any,
  sent: AnyMessage,            // `sent`, not `message`: ERR-COMPONENT-CLASH
)

impl Error for MessageNotUnderstood {
  message -> String {
    "\(receiver.class.name) does not understand '\(sent.selector)' with \(sent.argumentTypes) -> \(sent.expects)"
  }
}

impl MessageNotUnderstood {
  selector -> Selector { sent.selector }
  /// Near-miss selectors on the receiver's class, computed when asked for.
  suggestions -> List<Selector> { … }
}

/// An inaccessible method was selected. This is not a miss (DSP-ACCESS-NOT-MISS).
data AccessError(receiver: Any, selector: Selector)
impl Error for AccessError { message -> String { … } }
```

- `receiver` is `Any`, not a descriptor. Handlers and proxies need the
  object, and its class can be derived from it.
- `Message` carries the sender's types. See
  [typed-dispatch.md](typed-dispatch.md).
- The access-level component of `AccessError` waits on the access
  specification.

### Parse failures

```telos
/// Position in source text. `offset` (UTF-8 bytes, 0-based) is the authority.
/// `line` and `column` are 1-based; `column` counts code points.
data TextPosition(offset: Int, line: Int, column: Int)

/// Grouping trait for every parser's errors: `on(ParseFailure)` catches them all.
trait ParseFailure |= Error {
  position -> TextPosition
}

/// Universe fallback for parsers without their own error sum.
data ParseError(position: TextPosition, reason: String)
impl Error + ParseFailure for ParseError {
  message -> String { "\(position.line):\(position.column): \(reason)" }
}
```

Parsers with real structure, such as `semver`'s `VersionParseError` and the
text `IntParseError`, keep their own `data` sums and implement
`Error + ParseFailure`.

### I/O

```telos
/// A host I/O failure.
data IoError(
  kind: IoErrorKind,
  operation: IoOperation,
  path: Option<Path>,
  osCode: Option<Int>,
)

data IoErrorKind {
  NotFound, PermissionDenied, AlreadyExists, NotADirectory, IsADirectory,
  DirectoryNotEmpty, ReadOnlyFilesystem, StorageFull, UnexpectedEnd, TimedOut,
  ConnectionRefused, ConnectionReset, BrokenPipe, Unsupported, Other
}

data IoOperation {
  Open, Read, Write, Seek, Flush, Close, Remove, Rename,
  CreateDirectory, ReadDirectory, Metadata, Connect, Accept
}

impl Error for IoError { message -> String { … } }

/// Stream and resource protocol failures (`io.md` §Error identity).
data StreamError {
  Unflushed
  ConcurrentOperation
  InvalidByteCount(_ count: Int)
  WriteZero
  UseAfterClose
}
impl Error for StreamError { message -> String { … } }
```

- The runtime retries EINTR, so interruption is never surfaced as an error.
  Cancellation is a separate mechanism.
- Catch with `on(IoError)`, then match on `e.kind`.
- `NetworkError` is for protocol-level `data` errors (DNS, TLS). A conformance
  can't depend on `IoError`'s `kind`.

## Migration

1. Add `trait Error`, `final`, and `Result::Err`.
2. Rename the native root class to `ErrorObject`, with
   `impl Error for ErrorObject`. Trait conformance is not inherited:
   every legacy subclass that remains raisable during migration receives its
   own explicit `impl Error` (or is converted to its final `data` form)
   before `raise`/`throw` adopt the trait bound.
3. Move universe errors to `data` one module at a time, following the
   catalog and migration map in [core-errors.md](core-errors.md).
4. Make `raise` and `throw` accept `AnyError`.
5. Deprecate subclassing `ErrorObject`, then remove it.

Local `class TypeError is Error` declarations in `examples/telos-typing` and
`examples/symbolic` would shadow the core `TypeError`. Rename them during
migration.

---

## families.md

# Typed families

Status: ratified within the future proposal, revised 2026-11-07. Closes G4
within the proposal. Builds on
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md),
[reflection.md](reflection.md) and [methods.md](methods.md). Proposes a future
family model that differs from `docs/specs/callables/families.md` and
`references.md`; those specifications remain current until their owners adopt
the change.

## What is static

Telos has no monkey-patching: declared classes are closed, and `class=` is
tooling-only and only moves to a subtype. Proto objects change only
monotonically (PROTO-MONOTONE, [proto.md](../proto/proto.md)), which keeps every
rule below true for them. So "runtime resolution" in a family is never a
*search*. It is only *late binding*, meaning the choice among subclass
overrides. Three questions are answered separately:

| Question | Answered | How |
|---|---|---|
| Which selectors does the family admit? | always statically | the fragment `Pick<S::Surface, pattern>` of the receiver's static type |
| Which selector does an activation hit? | always statically, for typed activations | formed from the activation syntax and the (reified) argument shape |
| Which implementation runs? | statically when the receiver class is pinned; otherwise late-bound | see FAM-DEVIRT |

- **FAM-NO-SEARCH.** A typed family never matches patterns at runtime. At
  runtime, a virtual family is just its receiver; the pattern is type-level
  information. Pattern matching at runtime happens only for `DynamicFamily`.
- **FAM-DEVIRT.** A virtual activation binds directly, at zero dispatch cost,
  when any one of these holds:
  - the receiver's static type is exact: `data`, an exact variant, a
    non-inheritable class, or a singleton;
  - the entry is `final`;
  - the family is constant (FAM-STATIC).

  Otherwise it is one ordinary send with its own inline cache, the same cost
  as writing `x.render(doc)`. Trait-bounded generics and `any Tr` are
  late-bound in the same way. Specializing generic code per reified `T` is an
  optimization the VM may perform, not a semantic rule.
- **FAM-STATIC.** A family whose receiver, if it has one, and whose spec are
  static values is a `const` value. If its route is `const` and its arguments
  are static, its activation is const-evaluated at compile time.

## The matrix

Families vary along two axes:
- **resolution:** *virtual* (the receiver's class picks the implementation)
  or *exact* (the implementation is fixed at construction);
- **binding:** *bound* (the receiver is captured) or *unbound* (the receiver
  is supplied at activation).

A single selector is the one-entry case of a pattern.

|  | Virtual | Exact |
|---|---|---|
| **Unbound** | `UnboundFamily<S, P>` from `&S#render(...)` | `MethodFamily<S, P>` from `S >> #render(...)`; `Method<H, Sel, F>` ([methods.md](methods.md)) |
| **Bound** | `Family<P>` from `&x.render(...)` | `BoundMethodFamily<P>` from `methodFamily.bind(x)`; `BoundMethod<H, Sel, F>` |
| **Checked (Dynamic)** | `DynamicFamily` from `&d.render(...)` | `DynamicMethod` ([methods.md](methods.md)) |

Uses:

| Form | Typical use |
|---|---|
| `Family<P>` | callbacks, partial application, handing out exactly a fragment of authority |
| `UnboundFamily<S, P>` | higher-order use (`shapes.map(&Shape#area)`, `people.sortBy(&Person#age)`), typed property paths (`&Person#name...` gets and sets on any `Person`), dispatch tables |
| `MethodFamily<S, P>` | reflection over overload sets: routing a request by shape (`Router >> #route(...)`), serializers, proxy and `forward` synthesis |
| `BoundMethodFamily<P>` | fixing a receiver to a specific class's implementations, regardless of overrides, as in decorators calling the base implementation |
| `DynamicFamily` | `Dynamic` interop, with `typed<P>()` to enter typed code |

## Spec and fragment

```telos
/// Which selectors a family admits.
intrinsic data FamilySpec {
  Exact(_ selector: Selector)
  Pattern(_ pattern: SelectorPattern)
}
```

- **FAM-FRAGMENT.** A family over static type `S` with spec `p` has fragment
  `Pick<S, p>`, computed from the referencing module's viewpoint
  (SURF-ACCESS-RELATIVE). Exact picks use `Resolve`, so a rest declaration can
  materialize the closed exact one-entry fragment for a requested selector;
  broad patterns retain matching rest capability symbolically.
  - For an inheritable `S`, the fragment's tail stays open. Matching
    selectors that only a subclass adds are not statically activatable; reach
    them through `DynamicFamily`.
- **FAM-EXACT-PRESENT.** An exact reference requires `S |= Understands<Sel>`.
  An exact-row miss is therefore legal when a compatible rest declaration
  resolves `Sel`; only failure of both exact and rest resolution is a compile
  error.
- **FAM-PATTERN-EMPTY-OK.** A pattern reference may produce an empty
  fragment. That is linted, not an error.

## Virtual families

```telos
/// Bound, late-bound family over fragment P. Covariant in P.
native primitive class Family<P> is Function where P |= Protocol {
  native spec -> FamilySpec
}

/// Unbound, late-bound family over fragment P of S.
/// Identity-bearing because it carries immutable creator-authority provenance.
/// Covariant in P, contravariant in S.
native primitive class UnboundFamily<S, P> is Object where P |= Protocol {
  native spec -> FamilySpec
  native bind(_ receiver: S) -> Family<P>
}

/// Bound family over a Dynamic receiver. Activation is a checked Dynamic send.
native primitive class DynamicFamily is Function {
  native spec -> FamilySpec
  /// Succeeds when the receiver's reified surface <: P and the spec admits P's entries.
  native typed<P>() -> Result<Family<P>, TypeError> where P |= Protocol
}
```

Reference forms:

| Reference | Type |
|---|---|
| `&x.render(_)`, `&x.render(...)`, `&x.value...`, `&x[_]=` with `x: S` | `Family<Pick<S, …>>` |
| `&S#render(_)`, `&S#render(...)`, `&S#name...` | `UnboundFamily<S, Pick<S, …>>` |
| `&Option<Int>::Some(_)` | `Family<Pick<Option<Int>::Associated, #Some(_)>>` |
| `&d.render(_)` with `d: Dynamic` | `DynamicFamily` |

`&S#…` is the new unbound reference form. `S` is a type, as in the selector
literal `#render(_)` and the documentation convention `Shape#area`.

- **FAM-VIRTUAL.** This replaces FAM-BOUND-LOOKUP-LIVE. Activating a virtual
  family *is* the send `receiver.sel(args)`:
  - ordinary dispatch;
  - ordinary interception through proxies (FAM-THROUGH-PROXY);
  - final members bind directly.

  There are no family-specific lookup semantics. Whatever ordinary sends
  observe, families observe too, including dev and REPL redefinition. Each
  activation captures the latest world (WORLD-FAMILY-LIVE).
- **FAM-LIVE-WORLD.** A virtual Family activation is a fresh ordinary send and
  captures the latest published world at that activation; possession of the
  Family does not freeze an implementation.
- **FAM-TYPED-NO-MISS.** Typed virtual activations never reach dNU. Declared
  classes are closed, and both `class=` and proto objects are monotone, so the
  fragment's entries always resolve to routes that are subtypes.
- **FAM-NO-RECEIVER.** No family exposes its receiver.
- **FAM-UNBOUND-AS-FUNCTION.** An `UnboundFamily<S, P>` whose fragment has
  exactly one Method or Getter entry with route `(A…) -> R` is also a
  `(S, A…) -> R`. That is what lets `shapes.map(&Shape#area)` type-check. A
  multi-arm entry follows ROUTE-UNBOUND-FUNCTION ([route-sets.md](route-sets.md)).

## Exact families

```telos
/// Unbound snapshot of the effective implementations of `owner` that match a spec.
/// FAM-OWNER-BOUND: S <: owner. Covariant in P, contravariant in S.
native primitive class MethodFamily<S, P> where P |= Protocol {
  native spec -> FamilySpec
  native owner -> TypeDescriptor
  /// Concrete declarations captured by the snapshot. A rest declaration appears once.
  native methods -> PositionalPack<DynamicMethod>
  /// Typed lookup of one captured implementation. Never needs a holder check
  /// (S <: owner <: holder, MTH-HOLDER-BOUND). The route comes from the owner's fragment `P`,
  /// never from `S` (FAM-OWNER-BOUND, MTH-ROUTE).
  native methodFor<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel)
    -> Method<S, Sel, ArmRoute<P, Sel, A>> where P |= Understands<Sel>
  /// Never checks the receiver (FAM-OWNER-BOUND).
  native bind(_ receiver: S) -> BoundMethodFamily<P>
}

/// Bound snapshot. Activation invokes the captured implementation directly (MTH-EXACT-ENTRY).
/// Covariant in P.
native primitive class BoundMethodFamily<P> is Function where P |= Protocol {
  native spec -> FamilySpec
}

/// Closed protocol form with exactly one required entry `{ Sel: F }`. This is the fragment of
/// SURF-PICK-EXACT-CLOSED, and the one row primitive added for typed methods (MTH-ROUTE).
intrinsic type OneEntry<Sel: Selector, F>: Protocol

/// Exact bound Method: one receiver and one captured arm, not a family.
native primitive class BoundMethod<H, Sel: Selector, F> is Function {}

```

`Behavior#>>` is one `final const intrinsic native` member
([final-members.md](final-members.md)). The compiler folds and refines a static use, and
everything else runs the runtime route:

```telos
native primitive class Behavior is Object {
  /// Always a snapshot family. An exact selector gives a one-entry family.
  final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily
}

/// Top of every snapshot. Inspectable through `methods`, but not bindable.
type AnyMethodFamily = MethodFamily<Never, protocol {}>

const routes = Router >> #route(...)    // MethodFamily<Router, Pick<Router, #route(...)>>; constant
const one = Shape >> #render(_)         // one-entry MethodFamily (SEL-LITERAL-LIFT)

let extract = |p: SelectorPattern| Shape >> p   // result: MethodFamily<Shape, protocol {}>
let anyClass = someClass >> #render(...)        // AnyMethodFamily; someClass: Meta<Shape> may be a Circle
let viaRef = &Shape.>>(_)                       // reference to the runtime route

// A typed result from a runtime class still goes through checked reflection:
let fam = someClass.methodFamily<Circle, Pick<Circle, #render(...)>>(matching: .Pattern(#render(...)))
let bound = someClass.boundMethodFamily<Pick<Shape, #render(...)>>(matching: .Pattern(#render(...)), on: shape)
```

- **BEH-SHIFT-REFINE.** The declared result is the top, and each static operand refines it.
  `>>` has one arm (ROUTE-KINDS), and each refinement is a subtype of the declared result
  (FAM-VARIANCE):

  | Receiver | Pattern | Result |
  |---|---|---|
  | static class `C` | static `Pat` | `MethodFamily<C, Pick<C, Pat>>`, constant |
  | static class `C` | runtime | `MethodFamily<C, protocol {}>` |
  | any other class value | static or runtime | `AnyMethodFamily` |

- **BEH-SHIFT-AGREE.** A folded result and the runtime route capture the same snapshot for
  the same operands (FIN-INTRINSIC-AGREE).
- **BEH-SHIFT-PATTERN-ONLY.** The runtime route takes a `SelectorPattern` value only.
  - A runtime `Selector` needs `SelectorPattern.exactly(s)`.
  - A `Symbol` isn't decoded at runtime. In `dyn >> #x`, the receiver is unknown, so the
    literal stays a `Symbol` and fails the boundary check. Write
    `dyn >> (#x as SelectorPattern)` ([conversions.md](conversions.md)).
- **BEH-SHIFT-ABSENT.** A static exact selector that neither exact lookup nor
  rest resolution can satisfy is a compile error (FAM-EXACT-PRESENT). At
  runtime the same unresolved selector gives an empty family.
- **BEH-SHIFT-DYNAMIC.** `dyn >> y` is an ordinary send, because `dyn` may not be a class.
  When it holds a class, the send reaches the runtime route.
- **BEH-SHIFT-AUTHORITY.** The result carries the authority of the module that wrote the
  `>>`, and a reference `&Shape.>>(_)` uses the module that created the reference
  (FAM-AUTHORITY-CAPTURED).

- **FAM-SPEC-UNIFORM.** `>>` has one declared return type. Its result is always a
  `MethodFamily`, whether the argument is an exact selector or a pattern:
  - exact is the one-entry case;
  - a single `Method` comes from `Meta<C>#method(_)` or from
    `methodFor(_)` ([methods.md](methods.md)).

  Live references behave the same way: `&x.render(_)` and `&x.render(...)`
  both produce `Family<P>`.

- **FAM-SNAPSHOT-EFFECTIVE.** A snapshot captures the owner's *effective*
  implementations:
  - its own methods, inherited methods and trait-provided members;
  - `forward` stubs;
  - conditional members that hold (SURF-CONDITIONAL).

  Overrides are resolved as seen from the owner. Rest-capable declarations
  are captured once; `methodFor(exactSel)` may resolve one and returns a
  `Method` whose selector is `exactSel` while its declaration route remains
  reflectably rest-capable.
- **FAM-SNAPSHOT-FROZEN.** Activation never dispatches on the receiver's class,
  though it selects among frozen arms (ROUTE-SNAPSHOT). It calls the captured
  implementation, even on an instance of a subclass that overrides it. The captured
  arms and implementations remain fixed after publication (WORLD-FAMILY-SNAPSHOT).
- **FAM-SNAPSHOT-WORLD.** A MethodFamily/BoundMethodFamily snapshot retains
  the exact implementations and dispatch world captured at creation; later
  publication never rewrites it.
- **FAM-OWNER-BOUND.** In `MethodFamily<S, P>`, `S` is always a subtype of
  `owner`.
  - **Consequence:** `bind` and `methodFor` never check at runtime, since any
    `r: S` satisfies `r <: owner`.
  - **Contravariance in `S` is sound,** because narrowing `S` preserves the
    bound.
  - **Construction:** `>>` establishes the bound by construction: the owner is the
    static `C`, or `S` is `Never` when the class isn't static. Reflective construction
    checks it once, at creation ([reflection.md](reflection.md)).
  - **What it prevents:** binding `Circle#area` to a `Square`. A snapshot
    taken from `Circle` can only be typed `MethodFamily<S, …>` with
    `S <: Circle`.
  - **What it doesn't do:** narrowing `S` preserves receiver validity only. Result types
    come from `P`, which is fixed by the owner, and never from `S`. `methodFor` and `bind`
    take their routes from `P` (MTH-ROUTE).
- **FAM-VARIANCE.**
  - `Family<P>`, `BoundMethodFamily<P>` and `MethodFamily<S, P>` are
    covariant in `P`.
  - `UnboundFamily<S, P>` and `MethodFamily<S, P>` are contravariant in `S`.

## Activation

The same typing applies to `Family<P>`, `BoundMethodFamily<P>` and, after
`bind`, `UnboundFamily`:

| Syntax | Kind | Typing |
|---|---|---|
| `f(args)` | Method | `P \|= Applies<sel, G, A>`; result `ResultFor<P, sel, G, A>` |
| `f.get()` | Getter | the fragment's getter route |
| `f.set(value)` | Setter | the setter route; the result is `Unit` |
| `f[args]` | SubscriptGet | the subscript-get route |
| `f[args] = value` | SubscriptSet | the subscript-set route |

An `UnboundFamily` is activated after binding: `f.bind(x).get()`,
`f.bind(x).set(value)`, `f.bind(x)(args)`. A single-entry unbound family can
also be called directly with the receiver as its first positional argument,
`f(x, args)` (FAM-UNBOUND-AS-FUNCTION). There is no `on:` form: it would put a
labeled slot before positional ones (SEL-SLOT-ORDER), and could clash with the
target method's own labels.

- **FAM-ACTIVATION-KIND-EXPLICIT** (kept). The activation kind comes from the
  syntax and is part of the selector.
- **FAM-TYPED-ACTIVATION.** An activation outside the fragment is a compile
  error. Runtime capability mismatch exists only for `DynamicFamily`.
- **FAM-NO-NAME-ALIAS.** Family members are a fixed set: `spec`, `get`,
  `set`, call and subscript activation, plus `bind` and `methodFor` where
  declared. The accessor aliases `f.value` and `f.value = v` are removed.

## Authority

- **FAM-AUTHORITY-STATE.** A value carrying family invocation authority is an
  identity-bearing capability object, never structural `data` with hidden
  provenance. In particular `UnboundFamily` is an Object even though its
  `spec` is structural/static. Structural equality can therefore never make
  values with different provenance observationally equal.


- **FAM-AUTHORITY-CAPTURED.** A family carries hidden, immutable provenance
  for the authority under which its fragment was acquired. Activation uses
  that captured authority, so typed activation cannot raise `AccessError`.
  This matches closures, which already delegate captured authority.
- **FAM-AUTHORITY-PROVENANCE.** Each authority-bearing family retains the
  authority of its creator; wrapping, binding, storage, conversion, or movement
  cannot replace it.
- **FAM-AUTHORITY-NO-ESCALATE.** No operation on a family can increase its
  authority or grant access to members outside the captured fragment.
- **FAM-DELEGATION-CAPABILITY.** A family containing private/non-public
  members may be intentionally delegated. After legitimate delegation,
  possession is sufficient to invoke the captured fragment; the recipient
  need not independently have the creator's lexical access.
- **FAM-DELEGATION-DIAGNOSTIC.** Returning, exporting, storing into public or
  exported state, or passing across a module boundary an authority-bearing
  family is diagnosed unless delegation is explicitly marked where the
  compiler can identify that boundary.
- **FAM-ESCAPE-LINT.** This diagnostic audits capability delegation. It is not
  the safety boundary; safety comes from controlled acquisition and immutable
  provenance (AUTH-LINT-NOT-SAFETY, [reflection-authority.md](reflection-authority.md)).
- **FAM-DELEGATION-GENERALITY.** Any future restriction on delegation must
  also cover closures and equivalent capabilities, not families alone.

Family authority is not part of the behavioral surface type: `Family<P>` and
related family types are not parameterized by module authority.

## Invariants

| ID | Statement |
|---|---|
| FAM-AUTHORITY-STATE | authority-bearing family values are identity capabilities; structural data never hides provenance |
| FAM-NO-SEARCH | typed families never pattern-match at runtime |
| FAM-DEVIRT | exact receiver types, final entries and constant families bind directly |
| FAM-STATIC | families with static receiver and spec are constants; const routes evaluate at compile time |
| FAM-FRAGMENT | a family's type is `Pick<S, spec>` from the referencing module's viewpoint |
| FAM-EXACT-PRESENT | an exact reference requires Understands; compatible rest resolution counts as present |
| FAM-PATTERN-EMPTY-OK | empty pattern families are linted |
| FAM-VIRTUAL | activating a virtual family is exactly the corresponding send |
| FAM-TYPED-NO-MISS | typed virtual activations never reach dNU |
| FAM-NO-RECEIVER | no family exposes its receiver |
| FAM-UNBOUND-AS-FUNCTION | a single-entry unbound family is a function that takes the receiver first |
| BEH-SHIFT-REFINE | static `>>` operands refine the declared top result |
| BEH-SHIFT-AGREE | folded and runtime `>>` capture the same snapshot |
| BEH-SHIFT-PATTERN-ONLY | the runtime route takes `SelectorPattern` values only |
| BEH-SHIFT-ABSENT | a static missing exact selector is an error; at runtime it gives an empty family |
| BEH-SHIFT-DYNAMIC | `dyn >> y` is an ordinary send |
| BEH-SHIFT-AUTHORITY | `>>` results carry the writing module's authority |
| FAM-SPEC-UNIFORM | `>>` always returns `MethodFamily`; exact selectors give one-entry families |
| FAM-SNAPSHOT-EFFECTIVE | snapshots capture effective implementations as seen from the owner |
| FAM-SNAPSHOT-WORLD | snapshot families retain captured implementations/world across later publication |
| FAM-LIVE-WORLD | each virtual Family activation is a fresh latest-world ordinary send |
| FAM-SNAPSHOT-FROZEN | exact families never dispatch on the receiver's class |
| FAM-OWNER-BOUND | `S <: owner` in `MethodFamily<S, P>`; established at construction, so `bind` never checks; it bounds receivers, and routes come from `P` |
| FAM-VARIANCE | families are covariant in the fragment and contravariant in the unbound receiver type |
| FAM-ACTIVATION-KIND-EXPLICIT | the activation kind comes from syntax |
| FAM-TYPED-ACTIVATION | activations outside the fragment are compile errors |
| FAM-NO-NAME-ALIAS | family members are a fixed set |
| FAM-THROUGH-PROXY | virtual families over proxies route through stubs |
| FAM-AUTHORITY-CAPTURED | a family retains immutable provenance from its creator |
| FAM-AUTHORITY-PROVENANCE | family operations preserve captured authority |
| FAM-AUTHORITY-NO-ESCALATE | family operations cannot increase authority |
| FAM-DELEGATION-CAPABILITY | possession after legitimate delegation allows invocation |
| FAM-DELEGATION-DIAGNOSTIC | identifiable cross-module delegation is audited |
| FAM-ESCAPE-LINT | the lint audits delegation; provenance enforces the authority boundary |
| FAM-DELEGATION-GENERALITY | any future delegation restriction covers equivalent capabilities |

---

## final-members.md

# `final` members

Status: ratified within the future proposal on 2026-11-04. `final intrinsic` and
`final intrinsic native` added on 2026-11-06.

`final` marks a member whose implementation cannot be replaced: not by a
subclass, not by a trait conformance, and not by an interceptor.

```telos
trait Error {
  message -> String
  cause -> Option<AnyError> = None
  final native raise() -> Never
}
```

## Rules

- **FIN-TARGETS.** `final` may modify an instance or class-side method of a
  class, or a *provided* member of a trait. A provided member is one with a
  body, including a `native` body.
- **FIN-HAS-BODY.** A final member must have a body, except a bodyless `final intrinsic`
  member (FIN-INTRINSIC). `final` on a trait requirement is a compile error.
- **FIN-NO-REDEFINE.** These are compile errors:
  - a subclass declares a selector that a superclass marks final;
  - an `impl` block declares a selector that the conformed trait, or any of its
    elaborated supertraits, marks final.

  Combined `impl A + B for C` blocks are checked per split conformance.
- **FIN-FORWARD.** `forward T to m` stubs may route to a final member of `m`'s
  type. That's allowed because forwarding reaches the final implementation
  unchanged.
- **FIN-NOT-INTERCEPTED / FIN-TARGET-EFFECTIVE.** A proxy checks finality against the exact target's effective entry in the current target-send world and bypasses the handler for final behavior. A nominal, protocol, existential or structural view cannot erase finality (FIN-VIEW-CANNOT-ERASE). Direct bindings and cached policy obey WORLD-CACHE.
- **FIN-TRANSFORM-PRESERVES.** A transforming proxy is constructed only if every target-final route is preserved identically by its mapped route. Reject construction otherwise. Later worlds must preserve this obligation or publication fails (FIN-PROXY-WORLD).
- **FIN-SURFACE.** Final members other than bodyless `final intrinsic` members
  (FIN-INTRINSIC-ABSENT) are ordinary entries of `T::Surface`, flagged in the row
  (SURF-ENTRY-FINAL).
  - `SurfaceEntry` carries `isFinal: Bool` ([reflection.md](reflection.md)) for visible surface information; it is not the authority for exact target finality.
  - Protocol forms cannot declare `final`. Finality is a property of an
    implementation, not of required behavior.
- **FIN-ROUTE-SET.** `final` marks every arm of a route set or none, and a final set
  admits no new arm (ROUTE-FINAL-UNIFORM, [route-sets.md](route-sets.md)).
- **FIN-DISPATCH.** A send that statically resolves to a final member may bind
  directly, without a dispatch lookup. On `any Tr` receivers, final provided
  members bind without a conformance lookup.
- **FIN-WORLD.** Finality is immutable within one published `DispatchWorld`.
  A candidate world that would add or shadow an existing final entry is
  rejected before publication.
- **FIN-DIRECT-WORLD.** Direct binding/devirtualization is valid only under
  the world assumptions that proved it. Mutable dev/REPL execution guards or
  deoptimizes the binding before it can run against another world.
- **FIN-RELOAD-BODY.** Reloading an owner-authored final body publishes a new
  world with a new implementation; it never mutates the old world's entry or
  permits a same-world override.
- **FIN-ORDER.** `final` comes first, then `const`, the implementation modifiers and
  `primitive`, as in `final native raise() -> Never`, `final const arity -> Int`,
  `final const intrinsic ===(_ other: Any) -> Bool` and
  `final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily`.

## `final intrinsic` members

Three members are compiler-owned operations, and all three are declared in source. `is` and
`===` are language operations with no runtime method. `>>` on a class object also has a
runtime route.

```telos
native primitive class Any {
  /// `x is T` and `x is not T`. Runs a certified membership plan (TDR-0103).
  final const intrinsic is<B>(_ target: TestOf<B>) -> Bool

  /// `x === y`. Total over every pair of values (VALUE-EGAL).
  final const intrinsic ===(_ other: Any) -> Bool
}

native primitive class Behavior is Object {
  /// `C >> pattern`. Folded and refined for static operands, otherwise a runtime
  /// snapshot (BEH-SHIFT-REFINE, [families.md](families.md)).
  final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily
}
```

- **FIN-INTRINSIC.** On a method, `intrinsic` means the compiler owns the operator form:
  its lowering, typing and folding at the call site. It is legal only with `final` in
  `universe`, and only for the three members above. The compiler recognizes the declaration,
  not the spelling. A bodyless instance `intrinsic` method must be `final`.
- **FIN-INTRINSIC-NATIVE.** `intrinsic` says who owns the operator form, and `native` says a
  runtime body exists, so the two may combine on these members.
  - `intrinsic` alone declares a facade with no runtime method: `is` and `===`.
  - `intrinsic native` adds a runtime route: `>>`. Its surface entry, `Method`, callable
    references, `perform` and `Dynamic` sends use that route, and its `Method` reports
    `ImplementationKind::Native`.
  - `primitive` still requires `native`, and `>>` isn't `primitive`, since
    its capture isn't irreducible.
- **FIN-INTRINSIC-AGREE.** The operator form and the runtime route of an `intrinsic native`
  member produce the same value for the same operands. The operator form may have a more
  precise static type.
- **FIN-INTRINSIC-OWNER.** `Behavior#>>` is reserved only within its owner, through
  FIN-NO-REDEFINE, so a class-side `Self.>>(_)` is a compile error. `>>(_)` on other classes
  is unrelated, as in `Int#>>`, because their instances aren't class objects. A send with a
  non-class or `Dynamic` receiver stays an ordinary send.

The next four rules apply to the bodyless members, `is` and `===`.

- **FIN-INTRINSIC-ABSENT.** The member has no method-table selector, `Method`, `Family`,
  callable reference or `T::Surface` entry.
  - `forward` and `Proxy` never stub it, so `p === p` compares the proxy itself.
  - `Responds<#===(_)>` never holds, and `respondsTo` and `understands` answer `false`.
  - This is an exception to reflective totality (P3), as TDR-0103 already makes for `is`.
- **FIN-INTRINSIC-RESERVED.** Its exact selector can't be declared in any form (class,
  `data`, trait, impl or protocol), on the instance or class side, including in `universe`.
  This widens FIN-NO-REDEFINE, since class objects also descend from `Any`. Other shapes
  stay free, such as `is(expected)` and `Goals.is(_, _)`.
- **FIN-INTRINSIC-NO-SEND.** `x.is(T)`, `x.===(y)` and `&Any#===(_)` are compile errors that
  name the operator, including on a `Dynamic` receiver. A closure replaces a reference.
  `perform(#===(_), y)` is a terminal miss and reaches ordinary dNU, which can't change what
  the operator answers.
- **FIN-INTRINSIC-TYPING.** `x === y` types as `Bool` with no dispatch lookup, for operands of
  any type, including a bare type parameter, `any Tr` and `Dynamic`. `is` keeps the typing in
  `docs/specs/typing/type-tests.md`.

Each member justifies itself against P2. `is` takes a type form or `TestOf<B>` on its right
and has one membership authority. `===` can't be written in Telos, and VALUE-EGAL needs one
total answer that no class or proxy can change. `>>` gives a static class and pattern a typed
constant result that no ordinary signature can express. Final alone would permit folding, but
not the refined type.

`<=>` is not in this group. Its selector name is fixed, but it is an ordinary, overridable
send (ORD-SELECTOR, [core-traits.md](core-traits.md)).

A closure stands in for a reference to `===` or `is`: `|x| obj === x`, or `&t.admits(_)` for a
`TestOf<B>` value. `&Shape.>>(_)` is a real reference, through the runtime route.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| TDR-0103 | `Object.is` becomes `Any#is`. `===` becomes a second facade. A method can no longer be declared with the selector `is(_)`. |
| `docs/specs/typing/type-tests.md:1467` | **Reversal.** §29 allows a user `is(_ other: Dynamic)`. Its example moves to another selector, since `s.is(x)` and `s is T` could otherwise disagree. `:60`, `:2079`, `:2109` and `:2121` name `Any`. `:1453` drops the override wording. |
| `docs/specs/source-declarations.md:19-24` | `intrinsic` and `native` may combine on a `final` method in `universe` (FIN-INTRINSIC-NATIVE). The canonical order adds `final` first and places `intrinsic` before `native`. Every other declaration keeps one implementation modifier. |
| `docs/specs/source-declarations.md:284-288` | The explicit facade designation is bodyless `final intrinsic`, with `Any#is` and `Any#===` as its only members. |
| `docs/specs/callables/reflection.md:121-157` | `Behavior >> spec` is `final const intrinsic native`, not ordinary overridable dispatch. See [families.md](families.md). |
| [class-tower.md](class-tower.md) | VALUE-EGAL states non-overriding through this section. The surface split lists `is` and `===` separately. |
| [surfaces.md](surfaces.md), [typed-interception.md](typed-interception.md) | `is` and `===` have no entry, so neither is a final or sacred entry. `>>` has an ordinary final entry. |

## Implementation

`is` and `===` land with step 2, because `Any` is `intrinsic data` until then. Until that step,
the `is` facade stays on `Object`. `>>` lands with step 8.

| Location | Work |
|---|---|
| `packages/universe/src/object/object.telos:47`, `:96-98` | Move both declarations to `Any`. |
| `telos-semantic/src/checker/context.rs:184-190` | Recognize the facade by declaration instead of the hard-coded `Object` owner. |
| `telos-semantic/src/checker/expression.rs:5518` | `BinaryOp::Same` stops resolving a selector (FIN-INTRINSIC-TYPING). |
| `telos-core/src/universe/primitives.rs:118`, `telos-core/src/primitive/object.rs:220-227` | Remove the `===(_)` primitive. `Bytecode::Same` stays the only execution path. |
| `telos-semantic/src/const_native.rs:101` | Key constant evaluation of `===` on the operator, not a callable. |
| `telos-core/src/compiler/lib/class_decl.rs:486-491` | Reserve both selectors from the facades, and drop the `universe` exemption. |
| `telos-ast/src/parser.rs:4811`, `:4853` | Accept `intrinsic native` under FIN-INTRINSIC-NATIVE, in that order. Every other pair still raises `modifier.duplicate_implementation`. |
| `telos-ast/src/ast.rs`, `telos-core/src/compiler/lib/class_decl.rs:28-29` | Carry a separate intrinsic flag next to `ImplementationKind::Native`, so `skips_bodyless_member` still installs the `>>` route. |
| `packages/universe/src/object/behavior.telos:28` | Redeclare `>>` as `final const intrinsic native`. |
| `telos-semantic/src/checker/expression.rs:5502` | BEH-SHIFT-REFINE on a class-object receiver. |
| `telos-semantic/src/const_native.rs` | Register a static implementation for `Behavior#>>`, which `const native` requires. |
| `telos-core/src/primitive/class.rs:87-135` | BEH-SHIFT-PATTERN-ONLY: remove Symbol sniffing and the `Method` result. |
| `artifacts/universe.telosc` | Regenerate. |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| The `catch` status looks stale: it says handlers still dispatch `is(_)`, but `telos-core`, `telos-semantic` and `telos-cli` contain no such selector string. The handler path wasn't traced. | `docs/specs/typing/type-tests.md:39` |
| No `.telos` source declares a single-slot `is(_)` or sends `.===(` or `#===(`. Test programs embedded in Rust weren't searched. | `packages/`, `examples/` |
| Static evaluation can discharge `is`, which `const` on the facade relies on. The specification permits it, but a narrow search of the evaluator found no support. | `docs/specs/typing/type-tests.md:450`, `telos-semantic/src/static_eval/machine.rs` |
| The checker accepts `const` on an instance `native` member, despite `const.no-static-receiver` in the specification. `Object#===` and `Number#+` already do this. | `docs/specs/source-declarations.md`, `packages/universe/src/scalar/number.telos:11` |
| A constant `MethodFamily` can materialize, since classes exist only after load. | `telos-semantic/src/const_native.rs` |

## Open

- **`ImplementationKind::Intrinsic` and `isIntrinsic`.** `is` and `===` have no `Method`, and
  `>>` reports `Native`, so neither has an inhabitant. Both are removal candidates
  ([methods.md](methods.md)).
- **Proxies over class objects.** FIN-NOT-INTERCEPTED sends `p >> pattern` to the target class,
  so a proxy that keeps this entry exposes that class's full snapshot. A proxy can drop the
  entry with `Omit`, but whether attenuating proxies must do so by default is undecided.
- **The sacred selector set.** `===` leaves it. What remains isn't enumerated in any
  ratified document.

## Out of scope

`final` on classes. Non-inheritable classes already cover closing a hierarchy.

---

## methods.md

# Typed methods

Status: ratified within the future proposal, revised 2026-11-07. Closes G7 within the
proposal. Proposes replacing the untyped `Method`, `BoundMethod` and
`Behavior#methods` in `packages/universe/src/callable/method.telos` and
`object/behavior.telos`.

A `Method` is a reified concrete implementation. It is the exact, unbound,
single-entry corner of the family matrix ([families.md](families.md)), and it
also carries the reflective metadata of a declaration. A `Method` or `DynamicMethod`
retains its exact acquired implementation across later world publication
(WORLD-METHOD-FROZEN). Ordinary sends inside that implementation remain live.

## Typed `Method`

```telos
/// Concrete implementation selected for exact call selector `Sel`, typed
/// against receiver type `H`. The source declaration may be exact or
/// rest-capable; `declarationRoute` preserves that distinction.
/// `holder` is the class that declares the implementation.
/// MTH-HOLDER-BOUND: H <: holder. MTH-ROUTE: `F` is the captured arm's own route, as seen from
/// its holder. Contravariant in H, covariant in F.
/// One arm (ROUTE-METHOD-ARM). `F` may be omitted on a one-arm selector (MTH-ELIDE).
native primitive class Method<H, Sel: Selector, F> where H |= Understands<Sel> {
  const selector -> Selector { Sel }
  native declarationRoute -> DispatchRoute
  native holder -> TypeDescriptor
  /// Source declaration signature; rest-backed methods keep Rest descriptors here.
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native isFinal -> Bool
  native isConst -> Bool

  /// Exact-entry invocation (MTH-EXACT-ENTRY): runs this implementation and never dispatches.
  /// Never checks the receiver (MTH-HOLDER-BOUND).
  /// Typed by the captured arm, never by `H` (MTH-ROUTE).
  native invokeOn<G: PositionalPack<Type>>(
    _ receiver: H,
    ***arguments: Instantiated<Sel, F, G>::Arguments,
  ) -> Instantiated<Sel, F, G>::Result

  /// Never checks the receiver (MTH-HOLDER-BOUND).
  native bind(_ receiver: H) -> BoundMethod<H, Sel, F>

  /// Typed attribute query. A reified type test filters the declaration's attributes.
  native attributes<T>() -> PositionalPack<T>
}

/// How an implementation is provided. Replaces `implementationKind -> Symbol`
/// and the `isNative`/`isIntrinsic` flags.
intrinsic data ImplementationKind {
  Source
  Native
  Intrinsic
  Primitive
  ForwardStub(_ target: Selector)
  ProxyStub
  TraitProvided(_ trait: TypeConstructor)
}
```

`F` is a single arm's route: monomorphic, or generic with its own binders. It is
never a route set (ROUTE-DESC-ONE). `Instantiated` applies a type-argument pack `G` to it by
the same reduction `Accepts` performs, so it adds no intrinsic:

```telos
/// The route `F` of `Sel`, instantiated at `G`. Conforms to CallShape. Well-formed only when
/// `G`'s arity and bounds match `F`'s binders (the `Accepts` rule); `G` is `()` for a monomorphic arm.
type Instantiated<Sel: Selector, F, G: PositionalPack<Type>> = <OneEntry<Sel, F> as Accepts<Sel, G>>::Route

/// The route of the arm of `S`'s set for `Sel` whose pack is exactly `A`. Reduces by cases:
/// `RouteFor<S, Sel, (), A>` for a monomorphic arm, and `RouteOf<S, Sel>` for a one-arm selector
/// (which may be generic, with `A` omitted). Anything else is a compile error (ROUTE-METHOD-ARM).
type ArmRoute<S, Sel: Selector, A: CompletePack<Type>>
```

`OneEntry<Sel, F>` is the closed one-entry protocol form `{ Sel: F }`, the fragment of
SURF-PICK-EXACT-CLOSED. It is the only new row primitive ([surfaces.md](surfaces.md)).

Acquisition:

```telos
impl<C> Meta<C> {
  /// Effective implementation of `Sel` as seen from this class. The receiver must be
  /// a static class value, so the holder is C or an ancestor of C. `F` is the route of
  /// the arm that C's own set holds for `A`, which is the arm that runs.
  const method<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel)
    -> Method<C, Sel, ArmRoute<C, Sel, A>> where C |= Understands<Sel>
}

const area = Circle.method(#area)                // Method<Circle, #area, F>; F is Circle's arm; constant
let m = (Shape >> #render(...)).methodFor(#render(_))
```

- **MTH-ACQUISITION.** A typed `Method` is obtained only through
  `Meta<C>#method(_)` or `MethodFamily#methodFor(_)`. Both accept an exact
  selector proven by `Understands`; an exact miss may therefore resolve
  through a compatible rest declaration. `>>` never returns a `Method`
  (FAM-SPEC-UNIFORM). Runtime selectors go through `DynamicMethod`.

- **MTH-EXACT-ENTRY** (kept). `invokeOn` and bound activation run the
  implementation directly. They never re-dispatch, and so bypass any override
  in the receiver's class.
- **MTH-HOLDER-BOUND.** In `Method<H, Sel, F>`, `H` is always a subtype of
  `holder`. The implementation's body is typed for `holder`, so every
  `r: H` is a valid receiver, and `invokeOn` and `bind` never check.
  - Every acquisition path establishes the bound:
    - `Meta<C>#method(_)` on a static class: holder is `C` or an ancestor of it;
    - `MethodFamily#methodFor(_)`: `S <: owner <: holder` (FAM-OWNER-BOUND);
    - `DynamicMethod#typed<H, Sel, F>()`: checks `H <: holder` once, at conversion.
  - `Method` is contravariant in `H`, which preserves the bound.
  - The bound covers receivers only. It says nothing about results (MTH-ROUTE).
- **MTH-ROUTE.** `invokeOn` and `bind` are typed by `F`, the captured arm's own route, and
  never by what `H` would answer. The body that runs is the arm's, so narrowing `H` can't
  change its result type. `Method` is covariant in `F` by callable subtyping, since `F`
  appears only as a route.
  - Without this, `Shape#area -> Number` and `Circle#area -> Int` would let
    `Method<Shape, #area>` upcast to `Method<Circle, #area>`, claim `Int`, and run `Shape`'s body.
  - Every acquisition path takes `F` from the arm: `ArmRoute<C, …>` for `method(_)`, the
    owner's fragment `P` for `methodFor(_)` (never the narrowed `S`), and a checked
    conversion for `DynamicMethod`.
- **MTH-ELIDE.** On a one-arm selector `F` may be omitted. `Method<Circle, #area>` elaborates
  `F` from `Circle`'s effective arm. So `Method<Shape, #area>` doesn't convert to it when
  `Circle` narrows the result, which is the correct rejection. Naming `F` in a multi-arm
  selector's generic arm is deferred (see Deferred).
- **MTH-GENERIC.** A generic implementation is instantiated per invocation:
  `G` is inferred, and `Instantiated<Sel, F, G>` must be well-formed, as for a send.
- **MTH-TYPED-ATTRIBUTES.** `attributes<A>()` replaces the `Dynamic`
  `attributes` and `attributesOfType(_)`. `Behavior` gets the same member.
  Attributes are also how members are discovered, as patterns can't select by
  name prefix (SEL-BASE-EXACT):

  ```telos
  let tests = Suite.effectiveMethods.entries.filter(|m| not m.attributes<Test>().isEmpty)
  ```
- **MTH-REFLECT-ONLY-METADATA.** A `Method` exposes descriptors and
  attributes, not its bytecode or its captured environment. Bytecode
  inspection is tooling authority.

## Exact bound methods

`BoundMethod<H, Sel, F>` stores the receiver, the exact Method/arm identity and any required captured environment. `F` is the complete selected arm route, including its argument pack `A`; neither `A` nor the result is widened to a selector family. Activation instantiates that Method's generic arguments, checks against its exact route and invokes its captured implementation. It performs no selector lookup, subclass redispatch or route selection (MTH-BIND-EXACT, MTH-BOUND-EXACT-ENTRY, MTH-BOUND-A). It is one Callable in reflection. Publication cannot replace the captured Method (MTH-BOUND-WORLD). `MethodFamily.bind` instead returns `BoundMethodFamily`, which may select among frozen arms (MTH-BOUND-FAMILY-SEPARATE).

## Checked handle: `DynamicMethod`

Some selectors are only known at runtime: methods listed from a `MethodTable`
or a snapshot, or a method looked up by a runtime `Selector`. These are
`DynamicMethod`s.

```telos
native primitive class DynamicMethod {
  /// Declaration route. Rest declarations appear once in a MethodTable.
  native route -> DispatchRoute
  /// Present only for exact declarations.
  const selector -> Option<Selector> { route.exact }
  native holder -> TypeDescriptor
  /// Source declaration signature, including Rest descriptors.
  native signature -> CallableSignature
  native kind -> ImplementationKind
  /// True when this arm is a conditional member whose guard is evaluated per receiver `TypeId` (COND-ENTRY).
  native isConditional -> Bool
  native attributes<A>() -> PositionalPack<A>
  /// Checked conversion: succeeds when H <: holder, route.accepts(Sel), and
  /// the route specialized at exact Sel has signature <: F (MTH-ROUTE).
  native typed<H, Sel: Selector, F>() -> Result<Method<H, Sel, F>, TypeError> where H |= Understands<Sel>
  /// Erased exact invocation, checked like a Dynamic send: holder check, entry check, result check.
  /// AnyMessage is the case A = Pack<***: Any>, R = Any.
  native invoke<A: CompletePack<Type>, R>(_ message: Message<A, R>, on receiver: Any) -> R
}

/// Declared implementations of one behavior: its own declarations, not inherited ones.
intrinsic data MethodTable internal(entries: PositionalPack<DynamicMethod>)

/// Result of resolving a Dynamic generic route. `typeArguments` is the exact G
/// used for selection and invocation.
intrinsic data MethodResolution(
  /// Exact selector that was resolved, even when method.route is RestMethod.
  selector: Selector,
  method: DynamicMethod,
  typeArguments: PositionalPack<TypeDescriptor>,
)

impl MethodTable {
  /// Exact declared arms only, in canonical order; rest declarations are not returned.
  native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>
  /// Exact lookup first, then compatible rest declaration; route selection
  /// occurs after the generic instantiation is already fixed.
  native resolve(
    _ selector: Selector,
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  )
    -> Option<DynamicMethod>
  /// The same generic inference and selection path as a Dynamic send.
  native resolveDynamic(_ selector: Selector, for arguments: PositionalPack<TypeDescriptor>)
    -> Option<MethodResolution>
  const count -> Int { entries.count }
}
```

`entries` contains each declaration once, including each rest declaration
once. `lookup` is exact-only. `resolve` and `resolveDynamic` first use
exact arms and only after a complete exact miss consider compatible rest
declarations in dispatch precedence order. A selected rest declaration is
specialized to the requested exact selector shape before ordinary
generic/route-arm selection. Neither operation discovers inaccessible,
conditional, unloaded, or otherwise absent declarations independently of the
table.

For a generic arm:

```telos
class C {
  f<T>(_ x: T) -> T { x }
}

let result = C.effectiveMethods.resolveDynamic(#f(_), for: Pack<Int>)
// result.method is C.f; result.typeArguments is Pack<Int>.
```

`resolveDynamic` uses the same `G` inference and arm selection as a Dynamic
send. Future tests should compare reflective resolution with dispatch for
monomorphic and generic route sets, including a table that omits an otherwise
visible arm.

- `Behavior#methods -> MethodTable` lists declared implementations.
  `Behavior#effectiveMethods -> MethodTable` adds inherited, trait-provided
  and forwarded ones, as seen from that behavior.
- **MTH-DYNAMIC-CHECKED.** `DynamicMethod#invoke` checks receiver <: holder
  on every call, evaluates the arm's guard at the receiver's `TypeId` when it is conditional
  (COND-RESPONDS), then applies DSP-DYNAMIC-ENTRY-CHECKED and
  DSP-RESULT-EXPECTS. Typed code obtains a
  `Method` only through `typed<H, Sel, F>()`.

## Deferred

- A statically typed `Method<H, Sel, F>` still needs a type-level binder form
  to name an arbitrary generic arm of a multi-arm selector. Runtime reflection
  is defined: `resolveDynamic` returns both the selected arm and the inferred
  type-argument pack.

## Invariants

| ID | Statement |
|---|---|
| MTH-EXACT-ENTRY | exact invocation never dispatches |
| MTH-DECL-ROUTE | Method.selector is the exact call selector; declarationRoute records whether its source declaration was exact or rest-capable |
| MTH-REST-ONCE | DynamicMethod/MethodTable represent one rest declaration once rather than expanding accepted selectors |
| MTH-ACQUISITION | typed methods come from `method(_)` or `methodFor(_)`, never from `>>` |
| MTH-HOLDER-BOUND | `H <: holder` in `Method<H, Sel, F>`; established at acquisition, so invocation never checks; contravariant in `H` |
| MTH-ROUTE | a method is typed by its captured arm's route `F`, never by `H`; covariant in `F` |
| MTH-ELIDE | `F` may be omitted on a one-arm selector and elaborates from the holder's effective arm |
| MTH-GENERIC | generic implementations are instantiated per invocation and checked like a send |
| MTH-TYPED-ATTRIBUTES | attribute queries are typed by reified type tests |
| MTH-REFLECT-ONLY-METADATA | methods expose metadata, not bytecode or environment |
| MTH-DYNAMIC-CHECKED | `DynamicMethod` invocation is fully checked; typed access goes through `typed<H, Sel, F>()`, which checks the holder and the arm signature |
| MTH-RESOLVE-FIXED-G | `resolve(sel, G, args)` selects after substituting supplied `G` |
| MTH-RESOLVE-DYNAMIC | `resolveDynamic(sel, args)` runs Dynamic generic inference, then fixed-`G` resolution |
| MTH-RESOLVE-SAME-KERNEL | reflective resolution reuses dispatch inference and selection |
| MTH-RESOLUTION-CARRIES-G | a resolved generic method exposes the exact `G` used for its route |
| MTH-TABLE-SCOPE | resolution searches only arms represented by the table |

---

## operators.md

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

There is no `ReflectedAdd`, `RAdd`, or equivalent core trait.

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

### OP-TRAIT-LAW

Conformance to `Add<R>` claims that the direct operation semantically supports admitted `R` operands.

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
| OP-TRAIT-OUTPUT | the direct route witnesses the associated `Output` |
| OP-TRAIT-LAW | `Add<R>` semantically claims support for its admitted RHS domain |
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

---

## recognized-products.md

# Recognized products: `Tuple`, `Record`, `Pack`

Status: ratified within the future proposal, revised 2026-11-06. Extends
[class-tower.md](class-tower.md). Proposes amendments to TDR-0080 §1 and
`docs/specs/objects/traits.md` if adopted.

These three are `data` declarations owned by `universe`. "Anonymous" is not a
category: the compiler recognizes these owners and gives them syntax and typing
privileges.

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
intrinsic data Pack<***Es>(***Es)
```

Recognition as `Tuple`, `Record`, `Pack`, or compiler-derived `Product` is not
itself authority to inspect non-public structural representation. Structural
observation follows [reflection-authority.md](reflection-authority.md).
Recognized built-in products whose structure is intrinsically public continue
to expose their shape normally.

## Rules

- **RECOG-DATA.** They obey the laws of `Data`. TDR-0080 §4 determines state by
  "the declaration and its type arguments", and here the type arguments supply the
  whole shape. `Pair<A, B>` and `Tuple<A, B>` have different owners and stay
  non-interchangeable.
- **RECOG-OWNER.** Recognition is by owner identity, never by shape. A user `data`
  with the same name or shape is ordinary.
- **RECOG-PRIVILEGES.** Recognition grants exactly the following. All of it concerns
  types and syntax, and none of it changes a value law.

  | Privilege | `Tuple` | `Record` | `Pack` |
  |---|---|---|---|
  | Literal syntax | `(a, x: b)`, `()` | `{a: 1}` | none |
  | Relation between applications | lanes | rows | PACK-SUB |
  | Open type forms | remainders | tails | remainders |
  | Canonical compiler form | `TypeData::Tuple` | `TypeData::Record` | `TypeData::Pack` |
  | Intrinsic type members | yes | yes | yes |

  A runtime value's reified type is always closed (REIFY-EXACT).
- **RECOG-UNIT.** `Unit = Tuple<>` is the nullary singleton of TDR-0080 §7, not a
  special case. `Pack()` and `Record<>` stay distinct types.
- **RECOG-NO-COLLECTION.** `Tuple` stops being a subclass of `Collection`, which
  is an empty class in the Object stratum. Iteration stays with its `Iterate`
  conformance ([core-traits.md](core-traits.md)).
- **RECOG-OVERRIDES.** The handwritten `==`, `hash` and `toString` on `Tuple` and
  `Record` are overrides of `Data`'s natives. They go away once TDR-0080 §11's
  layout convergence lands.
- **RECOG-DESCRIPTORS.** Applying a recognized owner always normalizes to its
  product descriptor, never `Applied`. The `Tuple` form must carry labels and
  remainders, and a `Pack` form must exist. Probe 06 sets their exact shape. The
  owner is still reachable through `TypeConstructor`, with `DeclarationForm::Data`.
- **RECOG-CONFORMANCE.** `(Int, String)` and `Tuple<Int, String>` are one type, so
  spelling can't decide conformance. Closed and generic applications are ordinary
  conformance targets under ordinary coherence rules. Open forms aren't targets.
- **RECOG-SURFACE.** The `data` row's component getters in
  [surfaces.md](surfaces.md) apply to named components only, because variadic entries
  have no selectors. Label collisions with members stay with probe 05. The tower adds
  no exposure: `Data` declares no new selector, and these types don't inherit
  `SumData#variant`.
- **RECORD-CANONICAL-ORDER.** `keyAt`, `labelAt`, iteration and rendering use
  canonical `FieldKey` order. Otherwise two records that are `===` could be told
  apart by `keyAt(0)`, breaking VALUE-EGAL. Field expressions still evaluate in source
  order: only storage and observation are canonical. `Tuple` is unaffected, because
  its label sequence is part of its identity.

## Proposed amendments if adopted

- **TDR-0080 §1.** The category table becomes:

  ```text
  (...)   syntax for Tuple, a recognized product declaration
  {...}   syntax for Record, a recognized product declaration
  data    nominal transparent immutable products and closed sums
  class   nominal opaque object abstractions
  trait   behavioral/conformance abstractions
  ```

- **`docs/specs/objects/traits.md:493`.** RECOG-CONFORMANCE replaces the exclusion
  for `Tuple` and `Record`. Function types and other structural type expressions stay
  excluded.
- **`docs/specs/structural-products.md:412`.** Canonical order now also governs runtime
  observation.
- **`packages/universe/src/collections/record.telos:25`.** Drop "insertion-ordered".
- **`packages/universe/src/reflection/structural.telos:13`.** `Product` covers every
  product declaration and exact variant, not only tuples and records.

## Implementation

- `telos-core/src/universe/core_classes.rs:134-136`: all three take `Data` as their
  parent. Create `Data` first during bootstrap.
- Read `telos-core/src/universe/primitives.rs:976` before removing the `Collection`
  edge, because it still references `collection_class`.
- Make the record natives (`rawKeyAt`, `rawLabelAt`, `rawValueAt`) follow canonical
  order.

---

## reflected-operators.md

# Reflected operator traits and bilateral operator dispatch

Status: proposed.

This specification defines the nominal traits, static typing rules, route selection, runtime specialization and reflection model for bilateral binary operators.

It supersedes the previous rules that core operator traits are closed over `Self` and that reflected operators have no corresponding traits.

It builds on:

- `core-traits.md`;
- `route-sets.md`;
- `selectors.md`;
- `surfaces.md`;
- `typed-dispatch.md`;
- `reified-types.md`;
- `core-errors.md`.

## 1. Goals

Binary operators are relations between two operand types, even though their implementations remain ordinary receiver-oriented Telos methods.

For an expression:

```telos
left + right
```

Telos admits two implementation orientations:

```telos
left.+(right)          // direct
right.+(from: left)    // reflected
```

The direct and reflected forms implement the **same ordered operation**. Changing the receiver does not swap the semantic order of the operands.

Reflected operators exist primarily for open-world extension. A downstream type can define how an existing upstream type operates with it without retroactively modifying the upstream type.

For example, the core `Float` type cannot know about every future numeric type:

```telos
1.0 + complex
```

The downstream `Complex` type may therefore provide:

```telos
+(from left: Float) -> Complex
```

to implement `Float + Complex`.

The type system must represent both orientations as explicit capabilities.

---

# 2. Terminology

For a binary operator expression:

```telos
left OP right
```

let:

```text
L = static type of left
R = static type of right
```

The **direct candidate** has `left` as receiver.

The **reflected candidate** has `right` as receiver while preserving the original semantic operand order.

For addition:

```text
direct:
    left.+(right)

reflected:
    right.+(from: left)
```

The expression itself is a **bilateral operator site**.

A bilateral operator site is distinct from an explicit method send:

```telos
left.+(right)
right.+(from: left)
```

Explicit sends invoke exactly the selected member and do not reconstruct bilateral operator semantics.

---

# 3. Canonical reflected selectors

A reflected binary operator has a distinct selector whose single argument slot is labeled `from`.

For example:

```telos
+(from left: Float) -> Complex
```

has canonical selector:

```telos
#+(from)
```

not:

```text
#+(from:)
```

Selector identity follows the normal Telos structural selector model: base, kind and ordered slots.

The direct selector remains:

```telos
#+(_)
```

Thus:

```text
#+(_)       !=      #+(from)
```

They are independent dispatch keys.

The same rule applies to the other reflected binary operators.

---

# 4. Direct operator traits

Binary operator traits are heterogeneous and carry an associated result type.

```telos
trait Add<R> {
  type Output
  +(_ other: R) -> Self::Output
}

trait Sub<R> {
  type Output
  -(_ other: R) -> Self::Output
}

trait Mul<R> {
  type Output
  *(_ other: R) -> Self::Output
}

trait Div<R> {
  type Output
  /(_ other: R) -> Self::Output
}

trait FloorDiv<R> {
  type Output
  ~/_ other: R) -> Self::Output
}

trait Mod<R> {
  type Output
  %(_ other: R) -> Self::Output
}

trait Pow<R> {
  type Output
  **(_ exponent: R) -> Self::Output
}

trait BitAnd<R> {
  type Output
  &(_ other: R) -> Self::Output
}

trait BitOr<R> {
  type Output
  |(_ other: R) -> Self::Output
}

trait BitXor<R> {
  type Output
  ^(_ other: R) -> Self::Output
}

trait Shl<R> {
  type Output
  <<(_ shift: R) -> Self::Output
}

trait Shr<R> {
  type Output
  >>(_ shift: R) -> Self::Output
}
```

> Note: the `FloorDiv` declaration above is intended as `~/(_ other: R)`; the parser grammar owns the exact tokenization of `~/`.

Unary operators remain unary capabilities and have no reflected counterpart:

```telos
trait Neg {
  - -> Self
}

trait BitNot {
  ~ -> Self
}
```

A later generalization may introduce associated outputs for unary operators independently of reflected dispatch.

---

# 5. Reflected operator traits

Every ordinary heterogeneous binary operator capability has a corresponding reflected capability.

```telos
trait RAdd<L> {
  type Output
  +(from left: L) -> Self::Output
}

trait RSub<L> {
  type Output
  -(from left: L) -> Self::Output
}

trait RMul<L> {
  type Output
  *(from left: L) -> Self::Output
}

trait RDiv<L> {
  type Output
  /(from left: L) -> Self::Output
}

trait RFloorDiv<L> {
  type Output
  ~/(from left: L) -> Self::Output
}

trait RMod<L> {
  type Output
  %(from left: L) -> Self::Output
}

trait RPow<L> {
  type Output
  **(from left: L) -> Self::Output
}

trait RBitAnd<L> {
  type Output
  &(from left: L) -> Self::Output
}

trait RBitOr<L> {
  type Output
  |(from left: L) -> Self::Output
}

trait RBitXor<L> {
  type Output
  ^(from left: L) -> Self::Output
}

trait RShl<L> {
  type Output
  <<(from left: L) -> Self::Output
}

trait RShr<L> {
  type Output
  >>(from left: L) -> Self::Output
}
```

The `R` prefix means **reflected**.

It does not mean that the operands have been semantically reversed.

For example:

```telos
impl RSub<Float> for Complex
```

means that `Complex`, while occupying the right-hand side, implements:

```text
Float - Complex
```

not:

```text
Complex - Float
```

Likewise:

```telos
impl RMul<Scalar> for Matrix
```

means that the receiver `Matrix` implements:

```text
Scalar * Matrix
```

---

# 6. Trait witness meaning

A direct conformance:

```telos
L |= Add<R, Output = O>
```

means:

> Every value admitted by `R` is supported as the right operand of the direct `+` capability of `L`, producing a result compatible with `O`.

A reflected conformance:

```telos
R |= RAdd<L, Output = O>
```

means:

> Every value admitted by `L` is supported as the left operand of the reflected `+` capability owned by `R`, producing a result compatible with `O`.

The same law applies to the other operator pairs.

Trait conformance is therefore a stronger claim than the mere existence of one conditionally applicable route.

A route set witnesses a conformance only when its effective admitted domain covers the trait operand type and all corresponding results satisfy the associated output requirement.

For example:

```telos
data Complex(re: Float, im: Float) {
  +(_ other: Complex) -> Complex { ... }

  +(from left: Float) -> Complex {
    Complex(left + re, im)
  }
}

impl Add<Complex> for Complex {}
impl RAdd<Float> for Complex {}
```

---

# 7. Static bilateral typing

For an operator site:

```telos
left + right
```

with static operand types `L` and `R`, the checker independently determines whether it has:

```text
D = statically admissible direct route
F = statically admissible reflected route
```

Nominal trait conformances provide one source of such evidence:

```text
D from:
    L |= Add<R, Output = OD>

F from:
    R |= RAdd<L, Output = OR>
```

Concrete route-set or surface evidence may also establish an admissible route where ordinary Telos member typing permits it.

The operator expression is rejected only when neither orientation is statically admissible.

---

# 8. Static proof orientation

Every well-typed bilateral operator site records how its static validity was established.

Conceptually:

```text
OperatorProof =
    Direct
  | Reflected
  | Bilateral
```

This is compiler/type-system metadata. It need not be a source-instantiable `data` type.

The states mean:

| Direct proof | Reflected proof | Static proof |
|---|---|---|
| yes | no | `Direct` |
| no | yes | `Reflected` |
| yes | yes | `Bilateral` |
| no | no | ill-typed |

`Reflected` therefore has a precise static meaning:

> The operator site is well typed because the right-hand operand provides the required reflected capability.

For example:

```telos
scale<M>(_ scalar: Scalar, _ matrix: M)
  -> <M as RMul<Scalar>>::Output
  where M |= RMul<Scalar>
{
  scalar * matrix
}
```

The static proof for `scalar * matrix` is reflected.

The type system therefore knows that the expression does not depend on:

```telos
Scalar |= Mul<M>
```

---

# 9. Static proof is not always runtime route identity

The static proof orientation and the eventual runtime implementation are separate concepts.

Telos uses open-world subtype and route specialization.

A static proof of:

```text
Reflected
```

means that reflection proves the expression legal.

It does not universally guarantee that the reflected method must execute when runtime subtypes can introduce a more-specific direct candidate.

Likewise, a static direct proof does not prohibit an eligible more-specific reflected runtime candidate.

Therefore Telos distinguishes:

```text
static capability proof
```

from:

```text
runtime candidate selection
```

When exact/final operand information proves that no runtime specialization can introduce the opposite orientation, the compiler may lower a site directly to the statically known orientation.

Otherwise the site retains bilateral runtime semantics.

---

# 10. Site result type

Every operator site has one static result type.

Let:

```text
OD = direct static output
OR = reflected static output
```

The following rules apply.

## 10.1 Direct-only proof

If only the direct route is statically admitted:

```text
Result(left + right) = OD
```

## 10.2 Reflected-only proof

If only the reflected route is statically admitted:

```text
Result(left + right) = OR
```

## 10.3 Both routes admitted

When both routes are statically admitted, the direct route defines the site's primary result contract:

```text
Result(left + right) = OD
```

and the reflected route must satisfy:

```text
OR <: OD
```

If that relationship cannot be established, the bilateral site is rejected.

Telos does not implicitly widen the site to an arbitrary union or least common supertype merely because two dispatch orientations exist.

This preserves useful generic result precision and keeps runtime candidate selection substitutable with the static contract.

---

# 11. Runtime specialization and result preservation

A runtime candidate introduced through a more-specific exact runtime type may execute only if its result satisfies the already-established site result type.

Conceptually:

```text
runtimeCandidate.Result <: site.Result
```

When the compiler can establish this relationship statically, it must do so.

Where a candidate is reached only through dynamic runtime specialization, the existing typed-dispatch result expectation check applies.

A reflected fallback can therefore change **which implementation runs**, but never widen the static type of:

```telos
left OP right
```

---

# 12. Candidate ordering

A bilateral operator site may have a direct candidate, reflected candidate, or both.

The default candidate precedence is:

1. reflected specialization when the right-hand runtime type is a strict nominal subtype of the left-hand runtime type and an applicable reflected candidate exists;
2. otherwise direct;
3. then the remaining reflected candidate when direct is absent or declines.

The strict-subtype preference preserves downstream subtype specialization: a generic base implementation must not automatically suppress an operation specifically supplied by the more-specialized right-hand value.

For unrelated operand types with both candidates applicable, direct orientation has precedence.

Exact candidate-order rules form part of the operator ABI and must not depend on source declaration order.

---

# 13. Route-set selection

Direct and reflected selectors each have their own route set.

For:

```telos
left + right
```

the direct candidate performs route selection for:

```telos
left.+(right)
```

The reflected candidate independently performs route selection for:

```telos
right.+(from: left)
```

Each candidate performs the normal exact-selector and route-selection process:

1. exact selector lookup;
2. generic instantiation;
3. conditional applicability;
4. route admission;
5. most-specific arm selection;
6. argument entry checks;
7. invocation.

The route set is selected independently for each orientation.

---

# 14. Candidate absence and decline

Within bilateral dispatch, either of the following declines the current orientation:

- no applicable selector entry;
- no route arm admits the operand;
- an entry check fails in probe mode;
- the selected implementation executes `unsupported()`.

A candidate decline is not an `Error`.

It is an internal bilateral-dispatch control result.

If the direct candidate declines, dispatch may continue with the reflected candidate.

If the reflected candidate declines and no further candidate remains, bilateral dispatch is exhausted.

---

# 15. No overload fallthrough after `unsupported()`

Suppose a direct route set contains:

```telos
+(_ other: Float) -> Number { ... }
+(_ other: Number) -> Number { ... }
```

and the `Float` arm is selected.

If that selected arm executes:

```telos
unsupported()
```

Telos does **not** continue by selecting the less-specific `Number` arm.

Instead:

```text
selected direct arm
        ↓
unsupported()
        ↓
decline entire direct candidate
        ↓
try reflected candidate
```

The same rule applies to reflected route sets.

`unsupported()` is therefore not exception-driven overload backtracking.

Route selection happens once per orientation.

---

# 16. Trait conformance and `unsupported()`

An explicit conformance such as:

```telos
impl Add<R> for L
```

is a semantic promise that the direct capability covers its declared operand domain.

Similarly:

```telos
impl RAdd<L> for R
```

promises reflected coverage.

An implementation that executes `unsupported()` for an operand admitted by that conformance violates the trait's capability law.

The compiler is not required to prove the absence of every such runtime path.

Runtime behavior remains defined: `unsupported()` declines the candidate according to bilateral dispatch semantics.

This distinction is intentional:

```text
trait conformance
    = static semantic promise

unsupported()
    = safe operational decline mechanism
```

Tooling may diagnose an obviously unconditional `unsupported()` implementation used as the sole witness for an operator conformance.

---

# 17. Explicit sends

These expressions are ordinary sends:

```telos
left.+(right)
right.+(from: left)
```

They do not create a bilateral operator site.

Consequently:

```telos
left.+(right)
```

never automatically invokes:

```telos
right.+(from: left)
```

and vice versa.

If an explicit send executes `unsupported()`, ordinary `unsupported()` semantics apply and `Unsupported::Member` is raised.

Only operator syntax creates bilateral candidate-decline behavior.

---

# 18. Example: `Float + Complex`

```telos
data Complex(re: Float, im: Float) {
  +(_ other: Complex) -> Complex {
    Complex(re + other.re, im + other.im)
  }

  +(from left: Float) -> Complex {
    Complex(left + re, im)
  }
}

impl Add<Complex> for Complex {}
impl RAdd<Float> for Complex {}
```

Then:

```telos
let z = Complex(2.0, 3.0)

z + Complex(4.0, 5.0)
```

has a direct implementation.

But:

```telos
1.0 + z
```

may be proven statically through:

```text
Complex |= RAdd<Float, Output = Complex>
```

and has result type:

```telos
Complex
```

The core `Float` implementation does not need to mention `Complex`.

---

# 19. Example: non-commutative reflection

Reflection does not imply operand swapping.

```telos
data Complex(re: Float, im: Float) {
  -(from left: Float) -> Complex {
    Complex(
      left - re,
      -im,
    )
  }
}

impl RSub<Float> for Complex {}
```

Then:

```telos
10.0 - Complex(2.0, 3.0)
```

means:

```text
10.0 - (2.0 + 3.0i)
```

and produces:

```telos
Complex(8.0, -3.0)
```

It does not compute:

```text
Complex(2.0, 3.0) - 10.0
```

---

# 20. Generic direct capability

Generic code that specifically requires direct ownership writes:

```telos
add<L, R>(_ left: L, _ right: R)
  -> <L as Add<R>>::Output
  where L |= Add<R>
{
  left + right
}
```

The `Add<R>` bound is a direct capability proof.

The operator expression still retains normal bilateral runtime specialization where the language's open dispatch rules permit it.

---

# 21. Generic reflected capability

Generic code can explicitly require right-hand ownership:

```telos
prepend<L, R>(_ left: L, _ right: R)
  -> <R as RAdd<L>>::Output
  where R |= RAdd<L>
{
  left + right
}
```

This is one of the primary reasons reflected traits exist.

Without `RAdd<L>`, generic code could observe only that a selector named `+(from)` happens to exist.

With the trait, it can express the stronger semantic fact that `R` participates as the right-hand implementation of `L + R`.

---

# 22. Structural surfaces remain available

Nominal operator traits do not replace Telos's structural surface machinery.

A program may still ask whether a type structurally provides:

```telos
#+(_)
```

or:

```telos
#+(from)
```

using the normal surface and route operators.

The distinction is:

```text
surface evidence
    "this callable route exists"

trait conformance
    "this type declares the semantic operator capability"
```

Both direct and reflected operator selectors participate normally in:

- `Behavioral.Surface`;
- `Lookup`;
- `Responds`;
- `Accepts`;
- `Applies`;
- method reflection;
- route reflection;
- typed interception.

---

# 23. Comparison operators

`<=>` is intentionally different.

`PartialOrd` continues to define:

```telos
<=>(_ other: Self) -> Ordering
```

Its reflected candidate reuses the same selector:

```telos
#<=>(_)
```

with the operands swapped and the result reversed:

```text
Less     ↔ Greater
Equal    ↔ Equal
Unordered ↔ Unordered
```

There is no:

```telos
RPartialOrd
```

and no:

```telos
<=>(from ...)
```

because comparison reversal has a complete, canonical semantic transformation.

Introducing a second reflected selector would duplicate every ordering implementation without adding expressive power.

The relational operators derived from `<=>` follow the same ordering model.

---

# 24. Equality

This specification does not introduce:

```telos
REq
```

or a reflected equality selector.

Equality retains its independently specified semantics.

`===` is likewise unaffected.

---

# 25. Logical and unary operators

No reflected traits exist for:

```text
-
~
not
and
or
```

when used as unary or short-circuit logical operations.

`and` and `or` remain language-level short-circuit constructs rather than bilateral method protocols.

---

# 26. Static optimization

The compiler may avoid general bilateral probing when it can prove the runtime orientation.

For example, if:

- only a reflected route is statically admitted;
- both operand types are exact/final for the purposes of operator dispatch;
- no runtime specialization can introduce a direct candidate;

then:

```telos
left + right
```

may lower directly to the reflected route.

Likewise for a provably fixed direct route.

Such optimization must preserve:

- operator diagnostics;
- source location;
- result checking;
- `unsupported()` semantics;
- interception/dispatch-world rules.

Optimization must not observably change which legal candidate wins.

---

# 27. Reflection and interception

Operator syntax is not itself a reflected `Method`.

Reflection exposes its constituent selectors and routes:

```telos
#+(_)
#+(from)
```

A `Method`, `MethodFamily`, surface, proxy or typed interceptor observes those individual call routes.

An explicit reflected invocation:

```telos
right.+(from: left)
```

is an ordinary reflected-selector send.

No general reflection operation reconstructs:

```telos
left + right
```

merely from observing one selector.

Bilateral orchestration belongs to operator syntax and the compiler/VM operator machinery.

---

# 28. Diagnostics

If neither orientation is statically admissible, a typed operator expression is rejected.

A diagnostic should identify both failed capabilities where useful:

```text
operator `+` is not defined for `L` and `R`

no direct capability:
    L does not provide Add<R>

no reflected capability:
    R does not provide RAdd<L>
```

At runtime, when a previously admitted bilateral site exhausts every applicable candidate through runtime absence or decline, the VM raises:

```telos
Unsupported::Operands(
  operator: #+(_),
  left: TypeDescriptor.of(left),
  right: TypeDescriptor.of(right),
)
```

The operator field always names the ordinary/direct operator selector.

The corresponding reflected selector is derivable from the compiler's finite operator registry.

---

# 29. Normative rules

- **OP-HETEROGENEOUS.** Binary operator traits are parameterized by the opposite operand type and carry an associated `Output`.

- **OP-REFLECTED-TRAIT.** Every ordinary reflected binary operator has a corresponding nominal `R*` trait.

- **OP-REFLECTED-ORDER.** A reflected implementation preserves the original semantic operand order.

- **OP-REFLECTED-SELECTOR.** A reflected operator uses a distinct selector with the single label `from`.

- **OP-STATIC-PROOF.** Every well-typed bilateral operator site records whether its static proof is direct, reflected or bilateral.

- **OP-STATIC-REJECT.** A typed bilateral operator site with neither direct nor reflected evidence is rejected.

- **OP-RESULT-DIRECT.** A direct-only site has the direct output type.

- **OP-RESULT-REFLECTED.** A reflected-only site has the reflected output type.

- **OP-RESULT-BILATERAL.** When both orientations are statically admitted, the direct output is the site result and the reflected output must be its subtype.

- **OP-RUNTIME-RESULT.** Every runtime-specialized candidate must satisfy the already-established site result type.

- **OP-PROOF-NOT-ROUTE.** Static proof orientation does not necessarily identify the runtime candidate when open subtype specialization remains possible.

- **OP-ROUTE-DECLINE.** No admitting route arm in a bilateral probe declines that orientation.

- **OP-ROUTE-NO-FALLTHROUGH.** `unsupported()` in the selected arm declines the entire orientation; dispatch never tries a less-specific arm of the same route set.

- **OP-CONFORMANCE-TOTAL.** An `Add<R>` or `RAdd<L>` conformance promises semantic coverage of its declared operand domain.

- **OP-EXPLICIT-SEND.** Explicit direct or reflected selector sends do not reconstruct bilateral operator dispatch.

- **OP-ORDERING-SAME-SELECTOR.** `<=>` retains its single-selector swapped-and-reversed reflected semantics and has no `RPartialOrd`.

---

# 30. Amendments to existing specifications

## `core-traits.md`

Withdraw:

```text
OP-CLOSED
OP-TRAIT-DIRECT
```

where those rules assert that operator traits are closed over `Self` or that reflected traits do not exist.

Replace the binary operator declarations with the heterogeneous direct and reflected trait families in this document.

Retain the independently specified `<=>` reflection model.

## `route-sets.md`

Retain:

```text
OP-ROUTE-DECLINE
OP-ROUTE-NO-FALLTHROUGH
OP-ROUTE-REFLECTED
OP-ROUTE-STATIC
```

but update their terminology so both direct and reflected routes may be witnessed by explicit nominal traits.

Withdraw the statement that `OP-CLOSED` stands.

## `selectors.md`

Document the canonical reflected selector spellings:

```text
+(from)
-(from)
*(from)
/(from)
~/(from)
%(from)
**(from)
&(from)
|(from)
^(from)
<<(from)
>>(from)
```

Source declarations continue to use normal labeled-parameter syntax.

## `core-errors.md`

Retain the existing bilateral decline and `Unsupported::Operands` semantics.

The dedicated bottom-intrinsics specification owns the detailed semantics of `unsupported()`.

---

## reflection-authority.md

# Reflection authority

Status: ratified within the future proposal on 2026-11-06, revised 2026-11-07.

This document defines the authority boundary for reflection and first-class
reflective capabilities. It does not introduce a general effect or capability
type system. These rules complement viewer-relative surfaces
([surfaces.md](surfaces.md)), descriptors ([reflection.md](reflection.md)),
families ([families.md](families.md)), and proxy reflection
([typed-interception.md](typed-interception.md)).

## Identity and observation

- **AUTH-IDENTITY-INDEPENDENT.** Authority never changes the semantic identity
  of a type, selector, declaration, product, sum, family fragment, or
  descriptor.
- **AUTH-OBSERVATION-RELATIVE.** Authority may restrict which metadata a caller
  can observe about an otherwise identical semantic entity.
- **AUTH-CACHE-NOT-AUTHORITY.** Metadata cached or interned under stronger
  authority is not thereby observable to a weaker caller. A cache stores data,
  not permission.
- **AUTH-DESCRIPTOR-PROJECTION.** A canonical descriptor preserves semantic
  identity, but its raw storage is not permission to inspect private structural
  fields. Public metadata queries use viewer-aware projections.

## Structural reflection

- **AUTH-STRUCTURAL-CLASSIFICATION.** Whether a type is a `Product` or `Sum`
  is a global semantic fact and does not depend on the viewing module.
- **AUTH-STRUCTURAL-SHAPE.** The shape of an opaque or private `data`
  declaration is observable only with sufficient authority. This includes
  product components and their types, the private variant universe, and
  private variant payload shape.
- **AUTH-NO-VIEWER-CONFORMANCE.** Trait conformance does not vary by viewer to
  hide structural metadata. `T |= Product` and `T |= Sum` remain global facts.
- **AUTH-STATIC-SHAPE-PUBLIC.** A public static associated `Shape` projection
  is available only when exposing it cannot reveal information inaccessible
  to any valid user of that projection.

`Product` and `Sum` remain classification traits and do not unconditionally
expose private shape. Full shape comes from authority-sensitive descriptor
reflection. A compiler-derived public structural capability may expose static
shape when the entire shape is globally public; its exact name and API remain
open.

Canonical descriptor identity may be compared independently of authority, but
the raw stored descriptor representation is not itself a public structural
reflection API. Viewer-aware projection controls which private selector,
variant, component, and payload metadata can be observed.

This applies equally to products, sums, and variants: knowing that a value
belongs to a sum does not grant authority to enumerate private variants or
inspect their payloads. Reflection cannot bypass source visibility or
exhaustiveness rules.

`Sum.variants(viewedFrom:)` is structural reflection and therefore remains
viewer-relative. `Enum`, by contrast, is an ordinary behavioral capability.
A sum opts into compiler-generated enumeration only by writing `deriving Enum`.
That explicit declaration intentionally exports the ability to construct and
enumerate its nullary values through the `Enum` API, even when a variant is
otherwise non-public; it does not export the hidden variant's selector, name,
descriptor metadata or structural reflection.

## Family capability provenance

- **AUTH-CAPABILITY-PROVENANCE.** A family that includes non-public members
  carries hidden provenance for the authority under which its fragment was
  acquired.
- **AUTH-CAPABILITY-NO-ESCALATE.** Moving, storing, binding, converting, or
  wrapping a family cannot increase its authority.
- **AUTH-CAPABILITY-POSSESSION.** Possession of a legitimately delegated,
  authority-bearing family is sufficient to invoke its captured fragment.
- **AUTH-DELEGATION-EXPLICIT.** Crossing a module authority boundary with a
  family containing non-public capability must be auditable and explicitly
  marked when the compiler can identify the boundary. Acquiring authority and
  delegating authority already acquired are distinct acts; the exact source
  syntax remains open.
- **AUTH-LINT-NOT-SAFETY.** `FAM-ESCAPE-LINT` audits delegation. It is not the
  safety boundary. Safety comes from controlled acquisition and immutable
  provenance.

The same non-delegation rule, if adopted later, must cover closures and
equivalent capabilities rather than families alone.

## Proxies

`REFL-NO-UNWRAP` remains the reflection boundary for proxies:

- proxy attenuation limits observation and capability;
- privileged cached reflection cannot unwrap through a weaker handle;
- final and sacred member rules remain separate and govern interception
  eligibility.

The exact generated proxy type and target-effective finality follow PROXY-GENERATED-TYPE and FIN-TARGET-EFFECTIVE. Authority to observe a safe stub does not grant access to target state.

## Examples and future tests

For an opaque `data Rational private(numerator: Int, denominator: Int)` outside
its owner, `Rational |= Product` may remain true while full private
`ProductShape` is unavailable. Inside the owner, privileged reflection can
observe it. A runtime cache populated inside the owner must still hide that
shape from an unprivileged viewer.

A family created with access to a private selector may be intentionally
returned as a capability. Its recipient may invoke that fragment, but cannot
manufacture a stronger family or recover unrelated private authority.

Future implementation tests should verify global `Product`/`Sum` conformance,
viewer-sensitive shape projection without changing descriptor identity, cache
non-authority, immutable family provenance across wrapping/binding, and
explicit delegation diagnostics where the compiler can identify the boundary.

---

## reflection-metadata.md

# Reflection metadata as `data`

Status: ratified within the future proposal, revised 2026-11-06. Proposes converting
the module, package and project metadata types in
`packages/universe/src/reflection` from `native class` to `data`, and decides
which reflection types remain live classes. The `typing/` subfolder is deferred
(see [Deferred](#deferred)).

## The class test

- **REFL-CLASS-TEST.** A reflection type is a `class` only if it is a *live
  handle*: it has mutable or reloadable state, or its identity is held as a
  capability. Everything else is `data`: an immutable snapshot whose
  structural equality means "same facts".

By this test `Module`, `Package` and `Project` stay `native` classes. Their
members return `data`. `Module` is a mutable namespace, `Package` is a
`Module`, and `Project` carries a session-scoped identity.

- **REFL-VALUE-DATA.** The metadata types below are `native data`, the
  `Ordering` precedent: the VM constructs them, and they carry no interning or
  static-data guarantee. `intrinsic data` stays reserved for descriptors that
  need REFL-INTERNED ([reflection.md](reflection.md)). This reflects metadata
  being a cold path.

## Values

```telos
/// Whether an export is a value or type binding, or a re-exported child module.
native data ExportKind { Binding, Module }

/// Canonical text. `parse` normalizes once; accessors derive from the text.
native data Uri internal(text: String)
impl Uri {
  native Self.parse(_ text: String) -> Result<Uri, UriSyntaxError>
  const scheme -> Option<String> { … }
  const path -> String { … }
  native toString -> String
}

native data ModuleIdentity  internal(uri: Uri)
native data PackageIdentity internal(canonical: String)
native primitive class ProjectSessionToken internal {}

/// Stable identities may cross sessions; session-local identities may not.
native data ProjectIdentity internal {
  Stable(_ key: StableProjectIdentity)
  Session(_ session: ProjectSessionToken, _ local: Int)
}
impl ProjectIdentity {
  /// False for session-local identities, which must never be persisted.
  native isStable -> Bool
}

native data PackageAuthor(name: String, email: Option<String>, url: Option<Uri>)

native data PackageRequirement(
  alias: Symbol,
  package: String,
  versionRequirement: String,       // strings: the universe cannot depend on `semver`
  optional: Bool,
)

native data PackageInfo(
  name: String,
  namespace: Symbol,
  version: Option<String>,
  authors: PositionalPack<PackageAuthor>,
  description: Option<String>,
  license: Option<String>,
  homepage: Option<Uri>,
  repository: Option<Uri>,
  requirements: PositionalPack<PackageRequirement>,
  defaultEntry: Option<String>,
  identity: PackageIdentity,
)
```

`ProjectManifest` converts the same way. Its `entry` / `defaultEntry` and
`dependencyDeclarations` / `dependencies` pairs overlap. Before the shape is
final, check on the Rust side whether the second of each pair is derived from
the first. A derived member is an `impl` member, not a component.

```telos
native data ResolvedProjectDependency(
  alias: Symbol,
  requirement: Option<PackageRequirement>,
  packageInfo: PackageInfo,
  rootPackage: Package,
  origin: Uri,
)
```

- **REFL-IDENTITY-OPAQUE.** An identity has an `internal` constructor and no
  public components. Only `isStable` is observable. Opaque identity values
  still have semantically correct equality and hashing within their defined
  scope.
- **PROJECT-ID-SCOPE.** Ephemeral `ProjectIdentity` equality includes both
  session identity and local identity.
- **PROJECT-ID-NO-CROSS-SESSION.** Two ephemeral identities from different
  sessions never compare equal merely because their local integer IDs match.
- **PROJECT-ID-SESSION-OPAQUE.** The session token is not public reflection
  authority.
- **PROJECT-ID-NO-PERSIST-SESSION.** A session-local identity cannot be written
  into a portable artifact or durable metadata representation.
- **PROJECT-ID-STABLE-PORTABLE.** Only the stable case participates in durable
  cross-session identity. Its exact key source remains a separate metadata
  decision.

For example, `Session(S1, 17) != Session(S2, 17)` and
`Session(S1, 17) == Session(S1, 17)`. Neither session-scoped value is
portable.

## Dependencies and exports

```telos
/// Closed. A case is added when the loader emits another phase.
native data DependencyPhase  { Runtime }
/// One case per `RuntimeLinkedRead` variant.
native data DependencyReason { ValueImport, StaticConstant, ModuleImport }

native data ModuleDependency(module: Module, phase: DependencyPhase, reason: DependencyReason)

/// A descriptor, not a binding: it carries no value.
native data Export(name: Symbol, kind: ExportKind, module: Module)
impl Export {
  const isModule -> Bool  { kind == ExportKind::Module }
  const isBinding -> Bool { kind == ExportKind::Binding }
}
```

- **REFL-DEP-ENUMS.** `module_dependencies` (`telos-core/src/primitive/reflection.rs`)
  stamps every edge with the symbols `#runtime` and `#selectiveValueImport`,
  even for whole-module imports and static constants. `DependencyPhase` and
  `DependencyReason` replace both symbols, and the reason is chosen from the
  link read.
- **REFL-EXPORT-SPLIT.** `Export.value` read a live binding. A `data` snapshot
  of it would go stale, so the value moves to the module.
  `ExportTable` and `ChildModuleTable` are removed. Their `names` / `keys`
  members were duplicates, and `size`, `contains` and `descriptor` are `Map`
  operations.

## Live handles

```telos
native primitive class Module {
  native name -> Symbol
  native namespace -> Symbol
  native package -> Option<Package>
  native rootPackage -> Option<Package>
  native packageInfo -> Option<PackageInfo>
  native identity -> ModuleIdentity
  /// Immutable descriptors once the module is linked.
  native exports -> Map<Symbol, Export>
  /// Live value read.
  native export(_ name: Symbol) -> Option<Any>
  native dependencies -> PositionalPack<ModuleDependency>
  const uri -> Uri { identity.uri }
  doesNotUnderstand<A: CompletePack<Type>, R>(_ message: Message<A, R>) -> R   // DNU-GENERIC-FORM
}

native primitive class Package is Module {
  native parentPackage -> Option<Package>
  native children -> Map<Symbol, Module>
  const isRoot -> Bool { parentPackage.isNone }
}
```

`Package` keeps its narrowed overrides (`package`, `rootPackage`,
`packageInfo`). `Project` stays a `native class` with `manifest`,
`rootPackage`, `dependencies`, `developmentEntry` and `identity`.

- The `__exports__`, `__export__`, `__metadata__`, `__dependencies__`,
  `__uri__`, `__name__`, `__id__`, `__path__`, `__parent__`, `__children__`,
  `__version__`, `__namespace__` and `__understands__` members are removed
  after a search confirms the compiler and LSP don't call them.
  `__understands__` is replaced by the reified `Understands` / `Responds`
  checks.
- `Module#metadata -> Map<Dynamic, Dynamic>` is out of scope. It may later
  become a typed `attributes<A>()` (MTH-TYPED-ATTRIBUTES).
- `project.telos` has no `export Project`, unlike every sibling file. Fix it
  in the migration.

## Attributes

- **REFL-ATTRIBUTE-TRAIT.** The empty `native class Attribute` root is
  replaced by a marker trait:

  ```telos
  trait Attribute {}
  ```

  Applying `@X` requires `X |= Attribute`. Classes and `data` types can both
  be attributes, and `attributes<A>()` (methods.md) filters by reified type
  test. During migration the retention mechanism `Object#attachAttribute(_)`
  accepts any `Attribute`.

## Already ratified within the proposal; migration only

- `Selector`, `SelectorPattern` ([selectors.md](selectors.md)). The old
  `call` / `from` / `new` constructors taking `Dynamic` are removed. `parse`
  and `make` replace them.
- `Message<A, R>` ([typed-dispatch.md](typed-dispatch.md)).
- `implementation.telos` holds only a doc comment. Delete it. The
  implementation-kind type is `ImplementationKind` in
  [methods.md](methods.md).

## Deferred

The `typing/` subfolder is about 40 empty `class` husks. Most map to ratified
`data`, but converting them waits on
[probe 06](../probes/06-reification-and-descriptors.md): `Type` and
`TypeDescriptor` are two reflection ontologies, and descriptor equality does
not imply type equality. Fixed decisions that do not depend on it:

- **REFL-NO-INTERNAL-RESULT.** The `TypingInternalFailure`,
  `RelationInternalFailure` and `MemberInternalFailure` cases are removed.
  An internal fault is fatal, not a value (ERR-FATAL-NOT-ERROR).
- `TypingResult`, `TypeRelationResult` and `MemberLookupResult` become `data`
  sums. They remain only for tooling queries over non-ground source types
  (REFL-TOTAL).
- `TypeUse` is tooling-only and leaves the universe.
- `ReflectionCapability` stays a class, since it is an authority token.
- `Presence` is defined once in `structural.telos` and reused by reflection
  descriptors. Merging `ProductField` with `RecordFieldDescriptor` waits on
  probe 06.
- Gaps against the ratified `TypeDescriptor`: it has no case for `Dynamic`,
  type-level lambdas or `Self`, and nothing replaces `FieldSignature`.

## To verify before implementation

1. `data` supports components that are not public (REFL-IDENTITY-OPAQUE).
2. Child modules load eagerly. If loading is lazy, keep
   `child(_ name: Symbol) -> Option<Module>` instead of the `children` map.
3. Exports cannot be rebound after linking, so the `exports` snapshot stays
   valid.
4. `native data` and `intrinsic data` differ as assumed above.
5. The Rust side of the `ProjectManifest` overlaps.

## Cost

About 30 `UniverseKey` entries (`ExportKind` through `Uri`), their heap
variants (for example `Object::ModuleDependency`), their class slots in
`telos-core/src/universe/core_classes.rs`, and the natives in
`telos-core/src/primitive/reflection.rs` are replaced. Metadata is a cold
path, so no benchmark gate applies.

## Invariants

| ID | Statement |
|---|---|
| REFL-CLASS-TEST | a reflection type is a class only if it is a live handle |
| REFL-VALUE-DATA | metadata types are `native data` |
| REFL-IDENTITY-OPAQUE | identities are opaque; only `isStable` is observable |
| PROJECT-ID-SCOPE | ephemeral equality includes session and local identity |
| PROJECT-ID-NO-CROSS-SESSION | equal local integers do not equate different sessions |
| PROJECT-ID-SESSION-OPAQUE | session tokens do not grant public reflection authority |
| PROJECT-ID-NO-PERSIST-SESSION | session-local identities are nonportable |
| PROJECT-ID-STABLE-PORTABLE | only stable identities cross sessions |
| REFL-EXPORT-SPLIT | `Export` is a descriptor; the live value is read from the module |
| REFL-DEP-ENUMS | dependency phase and reason are sums, not symbols |
| REFL-ATTRIBUTE-TRAIT | `Attribute` is a marker trait |
| REFL-NO-INTERNAL-RESULT | typing result sums have no internal-failure case |

Future tests should compare same-session and cross-session ephemeral project
identities with reused local IDs, and verify that session identities are
rejected from portable artifact encoding while stable identities remain
eligible.

---

## reflection.md

# Reflection descriptors and typed `Behavior`

Status: ratified within the future proposal, revised 2026-11-07. Closes G3 within the
proposal. Defines the descriptor types used by [reified-types.md](reified-types.md)
and [surfaces.md](surfaces.md) in the proposed model.

Every descriptor is `intrinsic data`:
- structural equality and hashing;
- interned by canonical representation (DESC-INTERN-REPRESENTATION,
  [descriptor-canonicalization.md](descriptor-canonicalization.md));
- usable as static data where its components allow.

In the proposal, descriptors replace the native class hierarchies
(`TypeDescriptor`, `AppliedType` and the others), and the `TypingResult`
wrappers on runtime paths.

## Declarations and parameters

```telos
/// Opaque identity of a source-less generated runtime type.
intrinsic data GeneratedTypeIdentity internal

/// Interned handle of a nominal declaration.
intrinsic data TypeConstructor internal(
  name: Symbol,
  module: Module,
  form: DeclarationForm,
  parameters: PositionalPack<TypeParameterDescriptor>,
)

intrinsic data DeclarationForm {
  Class(inheritable: Bool)
  Data
  Trait(supertraits: PositionalPack<TypeDescriptor>)   // elaborated, as Existential descriptors
}

intrinsic data TypeParameterDescriptor(
  name: Symbol,
  kind: Kind,
  variance: Variance,
  bounds: PositionalPack<BoundDescriptor>,
)

/// Semantic binder used by canonical callable descriptors. Source names live
/// in declaration metadata, not in this identity-bearing form.
intrinsic data GenericParameterDescriptor(
  index: Int,
  kind: Kind,
  variance: Variance,
  bounds: PositionalPack<BoundDescriptor>,
)

/// Identity used by TypeDescriptor::Parameter; it contains no source spelling.
intrinsic data ParameterIdentity {
  Declaration(_ owner: TypeConstructor, _ index: Int)
  Binder(_ depth: Int, _ index: Int)
}

intrinsic data Variance { Covariant, Contravariant, Invariant }

intrinsic data BoundDescriptor {
  Conforms(_ trait: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)   // T |= Tr<…>
  Subtype(_ upper: TypeDescriptor)                                                 // T <: U
}
```

## Callables

```telos
intrinsic data RestKind {
  Positional       // *rest
  Labeled          // **rest
  Complete         // ***rest
}

/// Type contract written on a rest parameter.
intrinsic data RestContractDescriptor {
  Unconstrained
  Element(_ type: TypeDescriptor)
  Lane(_ type: TypeDescriptor)
}

/// A callee's declared shape. Callable descriptors and surface entries use it.
intrinsic data CallableSignature(
  generics: PositionalPack<GenericParameterDescriptor>,
  parameters: PositionalPack<ParameterDescriptor>,
  result: TypeDescriptor,
  isConst: Bool,
)

intrinsic data ParameterDescriptor {
  Positional(_ type: TypeDescriptor)
  Labeled(_ label: Symbol, _ type: TypeDescriptor)
  Rest(_ kind: RestKind, _ contract: RestContractDescriptor)
  Assigned(_ type: TypeDescriptor)                   // setter value (SEL-SETTER-VALUE-EXTERNAL)
}

impl CallableSignature {
  /// Structural acceptance shape, derived from `parameters`; never stored independently.
  const parameterShape -> ParameterShape { … }
}
```

## Rows and surfaces

```telos
intrinsic data RowTail { Closed, Open }

intrinsic data RecordFieldDescriptor(key: FieldKey, type: TypeDescriptor, presence: Presence)
intrinsic data RecordRowDescriptor(fields: PositionalPack<RecordFieldDescriptor>, tail: RowTail)

/// One exact-selector entry of a surface.
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  /// Non-empty, in canonical order (ROUTE-CANONICAL, [route-sets.md](route-sets.md)).
  routes: PositionalPack<RouteDescriptor>,
  /// False for sacred selectors: never stubbed by `forward` or `Proxy.of`.
  routable: Bool,
  /// Visible finality only; target-effective finality governs proxy bypass.
  isFinal: Bool,
)

/// One arm of an admitted exact surface entry (ROUTE-DESC-ADMITTED).
intrinsic data RouteDescriptor(
  signature: CallableSignature,
  /// The declaration the arm comes from. `None` for protocol forms.
  origin: Option<TypeConstructor>,
)

/// One admitted rest-capable Method declaration. Rest declarations are not
/// expanded into infinitely many SurfaceEntry values.
intrinsic data RestSurfaceEntry(
  route: DispatchRoute,                 // always RestMethod
  presence: Presence,
  declaration: RouteDescriptor,         // declared signature, including Rest descriptors
  routable: Bool,
  isFinal: Bool,
)

/// Result of resolving one exact selector.
intrinsic data SurfaceResolution(
  entry: SurfaceEntry,                  // specialized to the requested exact selector
  declarationRoute: DispatchRoute,
)

/// A surface as seen from one viewing module (SURF-ACCESS-RELATIVE).
/// Exact entries are in canonical selector order. Rest entries are in dispatch precedence order.
intrinsic data SurfaceDescriptor(
  entries: PositionalPack<SurfaceEntry>,
  restEntries: PositionalPack<RestSurfaceEntry>,
  tail: RowTail,
)

impl SurfaceDescriptor {
  /// Exact selector lookup only; mirrors Responds/respondsTo.
  const lookup(_ selector: Selector) -> Option<SurfaceEntry> { … }
  /// Exact lookup first, then compatible rest lookup; mirrors Understands.
  const resolve(_ selector: Selector) -> Option<SurfaceResolution> { … }
}
```

`Presence` is defined once in `structural.telos` and reused for record fields
and surface rows.

- **REFL-REST-DECLARATION.** Rest reflection preserves each declaration once:
  `RestSurfaceEntry.route` records symbolic acceptance and the declaration
  signature records `*`, `**`, split-rest or `***` binding semantics.
- **REFL-RESOLVE-EXACT-VIEW.** A successful `SurfaceDescriptor.resolve(sel)`
  always returns an exact `SurfaceEntry` whose selector is `sel`. When a
  rest declaration supplies it, its callable route is specialized to that
  exact selector shape and `declarationRoute` retains the rest provenance.
- **REFL-ROUTE-ADMITTED.** `SurfaceDescriptor` and `RouteDescriptor` expose
  only route entries already admitted for their published semantic/world
  snapshot. Reflection does not bypass route well-formedness or complexity
  admission in order to synthesize metadata. This is what lets REFL-TOTAL
  remain a plain-value contract after ROUTE-ADMISSION-LIMIT.

`isConst` and `isFinal` use an `is` prefix so the component names don't
collide with the `const` and `final` keywords.

- **REFL-PARAMETER-IDENTITY.** Reflection exposes source parameter names, but
  semantic parameter references use the owning `TypeConstructor` plus
  parameter index, or binder scope plus canonical index for callable binders.
  Renaming a type parameter without changing its semantic declaration does not
  alter the represented type (DESC-BINDER-SEMANTIC, DESC-ALPHA).
- **REFL-BOUND-NORMAL.** Bounds exposed by a canonical descriptor are already
  normalized and ordered according to DESC-BOUND-NORMAL. Source-order
  inspection belongs to declaration/source metadata.

## Typed `Behavior`

```telos
native primitive class Behavior is Object {
  native name -> String
  /// Source declaration constructor, absent for source-less generated behavior.
  native constructor -> Option<TypeConstructor>
  native superclass -> Option<Behavior>
  /// Declared implementations (methods.md).
  native methods -> MethodTable
  /// Declared, inherited, trait-provided and forwarded implementations, as seen from here.
  native effectiveMethods -> MethodTable
  /// Total (REFL-TOTAL). Proxies expose only their stubs (REFL-NO-UNWRAP).
  native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
  /// Untyped unless both operands are static (BEH-SHIFT-REFINE, families.md).
  final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily
  /// Typed reflective snapshot for a runtime class or pattern. Checks once, at creation,
  /// that S <: this behavior (FAM-OWNER-BOUND) and that the snapshot's surface <: P.
  native methodFamily<S, P>(matching spec: FamilySpec) -> Result<MethodFamily<S, P>, TypeError>
    where P |= Protocol
  /// Snapshot bound to one receiver. Checks receiver <: this behavior and surface <: P.
  /// This is the usual runtime case, where no static S below the runtime class can be named.
  native boundMethodFamily<P>(matching spec: FamilySpec, on receiver: Any)
    -> Result<BoundMethodFamily<P>, TypeError>
    where P |= Protocol
  /// Typed attribute query (MTH-TYPED-ATTRIBUTES).
  native attributes<A>() -> PositionalPack<A>
  /// Membership against this behavior's exact instance type, including generated types.
  native hasInstance(_ value: Any) -> Bool
}
```

- **PROXY-CLASS-AGREES.** A proxy's `class` is its generated behavior, `TypeDescriptor.of(proxy)` denotes that exact generated type, and `proxy.class.hasInstance(proxy)` is true. Protocol membership follows its safe exposed surface; nominal target membership is false. Reflection exposes only generated identity and stubs, never the target or captures.

- **REFL-NO-SUPERCLASS-SET.** `superclass=(_)` is removed from the public
  surface. Declared classes are closed, and changing a superclass invalidates
  surfaces and caches. Tooling keeps it under debug authority. `Live#setParent`
  changes the superclass of a synthesized proto class, only after its checks
  pass ([proto.md](../proto/proto.md)).
- `Any#class -> Behavior` is universal. `Object#class=(_)` remains
  tooling/debug-only and restricted to the identity-bearing Object stratum
  (REIFY-CLASS-CHANGE).
- `MethodTable` ([methods.md](methods.md)) replaces the `Dynamic` result.
- The overridable `Behavior#>>` becomes `final const intrinsic native`. Static operands
  give a typed constant, and other uses give an inspectable snapshot. Typed results for
  runtime classes come from the checked `methodFamily<S, P>(matching)` and
  `boundMethodFamily<P>(matching,on)` ([families.md](families.md)).
- Typed `Meta<C>#method(_)` returns a `Method<C, Sel, F>`, where `F` is the arm's route (MTH-ROUTE).

## Rules

- **REFL-DATA.** All descriptors are `intrinsic data`. Native descriptor class
  hierarchies are removed.
- **REFL-INTERNED.** Reflection consumes canonical semantic type handles
  (REIFY-INTERNED). Materialized descriptor values may be cached, recreated or
  pre-materialized; their allocation identity is not semantic type identity.
  Implementations should keep common hot materialization allocation-free on a
  cache hit, but permanent strong retention of every descriptor is not a
  language requirement.
- **REFL-TOTAL.** Every member above returns a plain value on ground inputs
  ([reified-types.md](reified-types.md)).
- **REFL-VIEWER.** Surface queries take an explicit viewer.
  - Static sugar defaults the viewer to the calling module.
  - A runtime query that names a viewer it has no authority over sees only
    public members. That is also the fallback SURF-REIFIED-AGREES states.
  - `TypeDescriptor#<:` uses `Public`, and `isSubtype(of,viewedFrom)` names a viewer
    (VIEW-SITES, [surfaces.md](surfaces.md)).
- **REFL-WORLD-SNAPSHOT.** A surface/effective-method observation describes
  one published dispatch world. A returned descriptor/table remains a frozen
  observation after later publication; a later query may return another.
- **REFL-WORLD-CACHE.** Cached observations obey WORLD-CACHE and REFL-VIEWER;
  a cache never turns a more-privileged viewer's result into authority for a
  different viewer.
- **REFL-AUTHORITY.** Reflection authority controls which metadata may be
  observed; it does not change semantic type identity. The shared rules are in
  [reflection-authority.md](reflection-authority.md).

---

## reified-types.md

# Reified types and total reflection

Status: ratified within the future proposal, revised 2026-11-06. Closes G1 within the
proposal. It proposes reified generics as a future replacement for the erased
generics described in `docs/specs`.

Every runtime value knows its complete type: type arguments, exact variant,
callable signature. Every runtime type question is answered by the same
subtype relation the checker uses, and never answers "unknown".

## The model

- **REIFY-EXACT.** Every runtime value `v` has an exact reified type,
  `TypeDescriptor.of(v)`. It is *ground*: the head with every type argument
  present, no free type variables, and never `Dynamic`.
  - For a `data` sum value it includes the exact variant, as in
    `Option<Int>::Some`.
  - It is never a singleton: `TypeDescriptor.of(3)` is `Int`. Singleton
    membership is a `==` test.
- **REIFY-CONSTRUCTION.** An instance's type arguments are fixed at
  construction, using the instantiation the checker resolved, explicit or
  inferred. They never change afterwards. A `None` built where
  `Option<Int>` is expected records `Option<Int>::None`.
- **REIFY-EXACT-RECOVERABLE.** Every runtime value whose semantic type is
  reified carries or reaches enough canonical runtime metadata to recover its
  exact ground type without consulting the static reference through which the
  value is viewed. Representation is category-specific: runtime class or
  specialization descriptor, data/variant specialization, shared generic
  environment, immediate-tag metadata, or another equivalent canonical form.
- **REIFY-NO-UNIVERSAL-WORD.** Reified generics do not require one dedicated
  machine word on every generic value.
- **REIFY-SHARED-SPECIALIZATION.** Values of one exact specialization may share
  an interned specialization descriptor/environment.
- **REIFY-IMMEDIATE-SPECIALIZATION.** Immediate and nullary generic values
  preserve their exact specialization without heap allocation merely because
  they are generic.
- **REIFY-CALLABLE.** Functions, closures, bound methods, families and
  `Proceed` carry their callable type, generic parameters included. A family's
  type may be a route set ([route-sets.md](route-sets.md)); a closure's never is.
- **REIFY-FRAME.** A generic method's frame carries its type arguments. Inside
  the body, each type parameter has a ground descriptor:
  `TypeDescriptor.reflect<T>()`.
- **REIFY-EXISTENTIAL.** An `any Tr` value is the underlying value. Its
  reified type is that value's type; packing adds nothing.
- **REIFY-INTERNED.** Canonical semantic type nodes are hash-consed within an
  owning runtime type arena and may be addressed by compact `TypeId` handles.
  A handle is meaningful only with its owner and is never rebound to another
  semantic type while any live value, frame, descriptor or cache can observe
  it. Materialized `TypeDescriptor` values denote those semantic nodes;
  wrapper/allocation identity is not type identity. Semantic equivalence
  remains the shared type relation (DESC-INTERN-REPRESENTATION,
  DESC-EQUIVALENCE-SEMANTIC,
  [descriptor-canonicalization.md](descriptor-canonicalization.md)).


## Runtime type identity and lifetime

- **REIFY-ID-OWNER.** Every runtime `TypeId` belongs to an explicit canonical
  type arena. A raw numeric identifier is not portable or meaningful without
  that owner.
- **REIFY-ID-NO-REUSE.** While a type handle is reachable from a live value,
  frame, descriptor, dispatch product or cache, its arena never rebinds it to a
  different semantic type.
- **REIFY-DESCRIPTOR-WEAK.** Materialized descriptor wrappers may be weakly
  cached, recreated or pre-materialized. Wrapper lifetime is not semantic type
  lifetime.
- **REIFY-INTERNER-BOUNDED.** Runtime-created canonical type nodes are governed
  by managed resource policy. Unreferenced nodes/wrappers may be reclaimed;
  a resource ceiling fails through managed resource exhaustion rather than
  creating a process-global unbounded interner.
- **REIFY-RELATION-CACHE.** Subtype/membership memoization is sparse, bounded
  and evictable. A query may keep a local visited-pair set for termination or
  coinduction; an optional shared hot cache changes only cost.
- **REIFY-RELATION-WORLD.** A cached relation result that depends on effective
  behavior, route sets or conditional applicability is world-scoped/guarded.
  Authority-sensitive results also include their viewer under VIEW-KEY.

## Descriptors

```telos
/// A reified type. Ground for runtime values; `Parameter` appears only inside
/// generic signatures and declarations.
intrinsic data TypeDescriptor {
  Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Variant(_ sum: TypeDescriptor, _ selector: Selector)
  Existential(_ trait: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)  // any Tr
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Record(_ row: RecordRowDescriptor)
  Callable(_ signature: CallableSignature)
  Routes(_ arms: PositionalPack<CallableSignature>)   // two or more arms (ROUTE-DESC-ONE)
  Intersection(_ members: PositionalPack<TypeDescriptor>)   // two or more canonical members
  Surface(_ surface: SurfaceDescriptor)
  Generated(_ identity: GeneratedTypeIdentity, _ surface: SurfaceDescriptor)
  Union(_ members: PositionalPack<TypeDescriptor>)
  Singleton(_ value: Any)                    // admitted canonical static values only
  Meta(_ instance: TypeDescriptor)
  Parameter(_ parameter: ParameterIdentity)
  Top                                         // Any
  Bottom                                      // Never
}

impl TypeDescriptor {
  /// Exact reified type of a value. Total.
  native Self.of(_ value: Any) -> TypeDescriptor
  /// Descriptor of a type in scope, including the current frame's type parameters. Total.
  native Self.reflect<T>() -> TypeDescriptor
  /// The checker's subtype relation as seen from `Public` (VIEW-SITES). Total on descriptors that exist
  /// (REIFY-DECIDABLE); forming a type past the depth limit fails earlier (REIFY-LIMIT).
  native <:(_ other: TypeDescriptor) -> Bool
  /// Subtype test as seen from `viewer`. The viewer matters only through non-public entries
  /// (VIEW-ACCESS-ONLY), and a viewer the caller has no authority over gives `Public` (REFL-VIEWER).
  native isSubtype(of other: TypeDescriptor, viewedFrom viewer: Module) -> Bool
  /// Behavioral surface as seen from `viewer` (SURF-ACCESS-RELATIVE). Total on ground descriptors.
  native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
}
```

Canonical descriptor formation is specified by
[descriptor-canonicalization.md](descriptor-canonicalization.md).

- **REIFY-CANONICAL-CONSTRUCTION.** No subsystem directly allocates a raw
  composite descriptor node, including `Union`, `Intersection`, `Callable`,
  `Routes`, `Surface`, `Generated`, or `Singleton`. Compiler semantics,
  runtime reification, reflection, artifact loading, and VM generic
  instantiation all use the canonical descriptor factory/type-algebra
  authority before interning.
- **REIFY-ROUTES-ADMITTED.** A ground `TypeDescriptor::Routes` that is
  published to executable/runtime reflection exists only for a route set that
  has passed ROUTE-RELATION-BUDGET / ROUTE-ADMISSION-LIMIT. Declaration,
  link/load, artifact loading, and runtime synthesis validate before the
  canonical `Routes` node becomes observable. Admission-budget exhaustion is
  therefore a construction/publication failure, not a later `<:` result.
- `Singleton` is restricted by `DESC-SINGLETON-*`; the conceptual field type
  does not admit arbitrary runtime values.

- **PROXY-GENERATED-TYPE.** `GeneratedTypeIdentity` is an opaque, runtime-created canonical identity; clients cannot construct or use it to recover the target. `Generated` descriptors are constructed only through the canonical descriptor factory. A generated proxy has an opaque canonical generated identity and safe stub surface. Equivalent synthesis inputs share a type; target object identity is excluded. The generated descriptor is a subtype of its promised protocol, not the target's nominal type. Its identity participates in canonical descriptor construction and world-safe caches.

`TypeConstructor` is the interned handle of a nominal declaration (a class,
`data` type or trait), together with its declared parameters, their variance
and their bounds.

- **REIFY-TOP.** `TypeDescriptor.reflect<Any>() == TypeDescriptor::Top`.
- **REIFY-BOTTOM.** `TypeDescriptor.reflect<Never>() == TypeDescriptor::Bottom`. This
  describes `Never` and doesn't define it (NEVER-NOT-ALIAS,
  [type-forms.md](type-forms.md)).

## One relation

- **REIFY-ONE-RELATION.** Runtime subtyping is the checker's subtype relation.
  That covers declared variance, rows, surfaces, unions, existentials,
  callable types and exact variants. There is one implementation, shared by
  the semantic crate and VM. Implementations may memoize canonical type-handle
  pairs under REIFY-RELATION-CACHE; viewer-dependent answers use VIEW-KEY and
  behavior-dependent answers use REIFY-RELATION-WORLD. Cache presence or
  eviction never changes the relation. An answer reached while a recursive
  assumption is open is never published to a shared cache
  (DERIVE-SCC-ATOMIC's rule, applied here).
- **REIFY-DECIDABLE.** On ground, normalized, regular descriptors, `<:` is
  total and decidable, given these restrictions:
  - generic routes compare with equivalent bounds (ROUTE-EQUAL-BOUNDS);
  - executable/reflected route-set descriptors have passed
    REIFY-ROUTES-ADMITTED;
  - recursive protocols are regular and compare coinductively
    (PROT-REGULAR, PROT-COINDUCTIVE);
  - inheritance is non-expansive (CLASS-NON-EXPANSIVE);
  - partial type-level operators are discharged by `where` clauses
    (TYPE-PARTIAL-DISCHARGED).

  Over symbolic types the static relation is three-valued: proven, refuted or stuck. This is a
  hypothesis, not a proof. Unions, intersections and rows have no argument yet, and the
  decidability probes (DC series, [probe 11](../probes/11-decidability.md)) gate it.
- **CLASS-NON-EXPANSIVE.** Inheritance and `impl` tables are checked at declaration. A class
  whose supertype arguments grow through the inheritance graph, as in
  `class C<T> is D<List<T>>` with `class D<U> is C<…U…>`, is rejected. With variance and several
  instantiations of one trait per class, expansive tables make nominal subtyping undecidable.
- **TYPE-PARTIAL-DISCHARGED.** A type-level operator that is partial over abstract arguments,
  such as `ResultFor` or `<S as Applies<…>>::Route`, may be named only where a `where` clause
  proves it defined. A frame therefore never meets a type-level failure at runtime.
- **REIFY-LIMIT.** Polymorphic recursion still type-checks, but a reified type can grow without
  bound at runtime. Forming a descriptor deeper than the limit raises
  `ResourceExhausted::TypeDepth` at construction or frame entry. `<:` stays total because it
  only sees descriptors that already exist.
- **REIFY-TYPETEST.** `v is T` holds exactly when `TypeDescriptor.of(v) <: T`.
  The answer is always yes or no.
  - A `List<Int>` against `List<Number>` is decided by `List`'s declared
    variance.
  - A protocol test `v is P` is `of(v).surface(viewedFrom: here) <: P`, where `here` is the
    module containing the test (VIEW-SITES).
- **REFL-TOTAL.** On ground descriptors that exist, every reflective query
  (`of`, `reflect`, `<:`, `surface`, member lookup) returns a plain value.
  There are no `Unknown`, `Unavailable` or `Blocked` outcomes.
  REIFY-LIMIT, REIFY-INTERNER-BOUNDED and REIFY-ROUTES-ADMITTED reject
  unpublishable descriptors before such a query can observe them.
  `TypingContext` and `TypingResult` remain only for tooling queries over
  non-ground or unresolved source types.
- **REFL-NO-UNWRAP.** Totality has one deliberate exception. Reflection on a
  proxy sees its exact generated identity and safe stubs, never its
  target, interceptor or continuation captures; a capability exposes only its authorized surface
  ([typed-interception.md](typed-interception.md)). Without it, total
  reflection would defeat attenuation.
- Descriptor types are defined in [reflection.md](reflection.md).

## Boundary consequences

- **REIFY-ENTRY-SUBST.** A Dynamic send's entry check substitutes the
  receiver's reified type arguments and the route's type arguments into the
  declared parameter types before testing. Suppose `dyn` holds a `List<Int>`:
  `dyn.add("x")` checks `"x"` against `Int` and raises `TypeError`.
- **VALUE-TYPE-STABLE.** A value's contents always conform to its reified
  type. Typed references are checked statically, Dynamic references at entry
  by REIFY-ENTRY-SUBST, and construction by REIFY-CONSTRUCTION. So one check
  where a value crosses into typed code is enough: no checking wrappers, and
  no deferred re-checks.
- **REIFY-CLASS-CHANGE.** `Object#class=(_)` is removed from the public
  surface. It is available only under tooling and debug authority, and even
  there it is allowed only when the new reified type is a subtype of the old
  one; otherwise it raises `TypeError`. Without this guard,
  VALUE-TYPE-STABLE, surface-typed references and inline caches would break.
  The VM also moves proto objects between synthesized classes, under the same
  subtype guard (PROTO-MONOTONE, [proto.md](../proto/proto.md)). So a proto
  object's reified type can change over time, but only to a subtype.
- **Conversion is explicit.** A `List<Any>` that happens to hold only `Int`s
  is not a `List<Int>`. Use a checked conversion such as
  `List<Int>.from(_)`. Nothing is re-typed implicitly.


## Cost and representation freedom

- Exact runtime type recovery is required (REIFY-EXACT-RECOVERABLE); a
  universal per-value `TypeId` field is not.
- Generic specialization metadata should be shared when possible. A runtime
  representation stores a specialization descriptor/environment only where a
  value category needs one.
- Immediate and nullary generic representations remain legal when they retain
  exact specialization (REIFY-IMMEDIATE-SPECIALIZATION).
- Dispatch caches use exact dispatch/type identity however represented.
  Ordinary non-conditional entries should key on behavior/class when exact
  specialization is irrelevant; guarded behavior includes exact receiver type
  (COND-CACHE-EXACT).
- Relation caches follow REIFY-RELATION-CACHE and REIFY-RELATION-WORLD.

Before freezing the runtime ABI, validate exact recovery for at least a nullary
generic value such as `Option<Int>::None`, a payload variant, a generic
Object instance, a closure/bound method with reified parameters, and a
runtime-created structural type. The semantic requirement is exact recovery,
not a prescribed object word.

---

## route-sets.md

# Route sets: type overloading

Status: ratified within the future proposal on 2026-11-06. Builds on
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md),
[families.md](families.md), [methods.md](methods.md), [reflection.md](reflection.md),
[typed-interception.md](typed-interception.md), [core-traits.md](core-traits.md),
[final-members.md](final-members.md), [conversions.md](conversions.md) and
[reified-types.md](reified-types.md). Those documents carry the
changes listed under [Amendments](#amendments).

A selector may have several typed **arms**. Together they form its **route set**, the type of
its one surface entry. The exact receiver specialization and world fix the effective route set, and the reified types of the
arguments choose the arm. Arm choice lowers to one real method, so no dispatch path is added
(P1).

```telos
class Builder {
  add(_ node: Expr) -> ExprId { … }
  add(_ node: Stmt) -> StmtId { … }
}

let e: Expr = next()
builder.add(e)                // ExprId
let u: Expr | Stmt = next()
builder.add(u)                // ExprId | StmtId
let d: Dynamic = next()
builder.add(d)                // same arm choice; no admitting arm raises TypeError
```

## Dispatch worlds

A `DispatchWorld` is the coherent behavior snapshot used by one live send.
It contains, or refers to, the behavior tables, route sets, conditional
applicability, finality, trait-provided behavior and proxy metadata needed to
resolve that send. It is a runtime authority, distinct from a viewer's static
surface and from a compiler analysis snapshot.

- **WORLD-IMMUTABLE.** A published world and its behavior indexes do not change.
- **WORLD-ATOMIC-PUBLISH.** A loader builds and validates a candidate world
  before publishing it as one operation. Failure leaves the previous world active.
- **WORLD-SEND-LATEST.** An ordinary or other live send captures the latest
  published world at its send boundary. A nested send is a new operation and
  captures its own latest world.
- **WORLD-ONE-SEND.** Every behavior-sensitive step of that send uses its
  captured world, including lookup, conditional applicability, route selection,
  access and target finality. No helper substitutes a newer world mid-send.
- **WORLD-STATIC-COMPAT.** Publication without recompilation must preserve
  already-loaded static contracts: required selector coverage, route contract
  subtyping, result covariance, monotonicity, and guarded final/direct-binding
  assumptions and certificates relied on by existing proxies and loaded code. If this cannot be established, reject the candidate and require
  recompilation or restart. Route coherence, finality and conditional metadata
  are validated before publication as well. Candidate validation must not expose
  partially installed behavior; it does not promise rollback of arbitrary user
  initialization side effects. A loader unable to stage an atomic compatible
  update safely rejects that update.
- **WORLD-GLOBAL-ARM.** Linked arms are those present in the captured world;
  a later world may add compatible arms without changing an in-flight send.
- **WORLD-METHOD-FROZEN.** An exact `Method`, `DynamicMethod` or exact bound
  method retains its acquired implementation across publication. Ordinary sends
  inside its body remain live sends.
- **WORLD-FAMILY-SNAPSHOT.** `MethodFamily` and `BoundMethodFamily` retain
  their acquired arms and implementation references across publication.
- **WORLD-FAMILY-LIVE.** Activating an ordinary virtual family is a live send
  and captures the latest world at activation.
- **WORLD-PROCEED-LIVE.** Each `Proceed` call and `forward(to)` starts a live
  target send. An escaped `Proceed` therefore uses the world current at its call.
- **WORLD-PROXY-SHAPE.** A proxy's exposed stub shape is fixed at creation;
  each live target send uses its own invocation-time world. Publication must
  not silently expand an existing proxy's exposed shape.
- **WORLD-CACHE.** Behavior-sensitive caches are owned by, keyed by, or guarded
  by the world. This includes positive and negative lookups, route selection,
  conditional applicability, generic inference, proxy policy and reflection.
  A direct or final binding must also remain guarded or be covered by a proven
  compatible publication. World-local identifiers are not portable identities.

These are proposed semantics, not a claim that the current VM implements
immutable worlds or compatible live publication.

## Terms

| Term | Meaning |
|---|---|
| Arm | One typed declaration under a selector: its slot pack, result, binder and body |
| Arm pack | The arm's complete parameter pack, for example `Pack<Expr>` |
| Route set | All arms effective for one selector on one class or surface |
| Multi-arm | A route set with two or more arms |
| Head | The synthesized method that a multi-arm selector's dictionary entry holds |

The levels of callable resolution are:

| Level | Example | Chosen by |
|---|---|---|
| Pattern | `#add(...)` | Static reference syntax |
| Selector | `#add(_)` | Send shape, statically |
| Route set | `{Expr → ExprId, Stmt → StmtId}` | Exact receiver and world, late-bound |
| Arm | `add(_: Expr)` | Reified argument types |

- **ROUTE-CONCEPTUAL.** An arm is not a selector. `add(_: Expr)` has no selector literal,
  `Selector` value, symbol or dictionary key. Types name an arm by `(selector, arm pack)`.

## Model

- **ROUTE-ENTRY.** A selector has one row entry. Its route is a callable intersection:
  `((Expr) -> ExprId) & ((Stmt) -> StmtId)`. Row key uniqueness and every row law stand.
- **ROUTE-RECEIVER-FIRST.** The receiver's nominal class locates candidates; its exact specialization and captured world fix the effective route set before arm choice. A subclass's set therefore beats a superclass's set, even
  if the superclass has a more specific arm for those arguments, unless that arm is inherited
  into the subclass's set.
- **ROUTE-RUNTIME-SELECT.** Every send kind runs the least arm admitting the reified argument
  types. Static types never change which arm runs; they only prove and optimize. Adding an
  annotation or an import can't change the arm.
- **ROUTE-NO-USER-CODE.** Admission is REIFY-TYPETEST on each slot. Selection runs no Telos code.
  An `any Tr` argument is tested as its underlying value. A proxy is tested as its exact generated type; its promised protocol may admit it, while the nominal target does not.
- **ROUTE-ARGUMENT-ORDER.** Arguments are evaluated once, left to right, before selection.
- **ROUTE-NO-RESULT-SELECT.** Results and expected types never select an arm. Arms with equal
  packs are duplicates and a compile error.
- **ROUTE-NO-CONVERSION.** Implicit conversions never take part in selection. `add(1)` reaches a
  `Float` arm only if `Int <: Float`, which is false.
- **ROUTE-SINGLE-UNCHANGED.** A one-arm selector has no head. Its typing, dispatch, entry
  checks and layout are as specified elsewhere. A conditional one-arm entry has a guard but
  still no head (COND-ENTRY).

## Lowering

- **ROUTE-HEAD-LOWERING.** The dictionary entry of a multi-arm selector is a head: a real method
  whose meaning is a compiler-owned type match over arm bodies.

  ```telos
  // Conceptual.
  add(_ node: Expr | Stmt) -> ExprId | StmtId {
    match node { e: Expr => arm0(e); s: Stmt => arm1(s) }
  }
  ```

- **ROUTE-ARM-CODE.** Arm bodies are code objects referenced by the head. They have no dictionary
  entry, so SEL-RUNTIME-UNCHANGED holds.
- **ROUTE-HEAD-PER-CLASS.** A class has its own head only if its effective set differs from its
  superclass's. Otherwise it inherits the head by ordinary lookup.
- **ROUTE-OPT-NOT-SEMANTICS.** Decision trees, caches and direct binding must produce exactly the
  arm that the type match would.

## Selection

For arguments with reified types `V…`, an arm admits them when every slot's substituted parameter
type is a supertype of its `V`. Substitution uses the receiver's reified type arguments
(REIFY-ENTRY-SUBST) and the route's `G` (ROUTE-INSTANTIATE-FIRST).

- **ROUTE-LEAST.** The admitted arms have one least element under ROUTE-SPECIFIC.
  ROUTE-UNAMBIGUOUS guarantees this: two admitted arms can't be disjoint, so they are ordered or
  have a meet arm, which also admits.
- **ROUTE-SPECIFIC.** Arm `a` is at least as specific as `b` when `a`'s pack is pointwise a subtype
  of `b`'s pack.
- **ROUTE-CONDITIONAL-GUARD.** An arm from a conditional `impl` is a candidate only if its `where`
  clause holds at the receiver's reified type arguments. A guard is decided per receiver `TypeId`.
  This holds for one-arm entries too (COND-ENTRY).
- **ROUTE-MISS-TYPEERROR.** If candidate arms remain at the receiver's `TypeId` and none admits, the
  send raises `TypeError(site: Argument(selector, slot))`, except in a probe frame
  (OP-ROUTE-DECLINE). `slot` is the first slot, in slot order, at which no arm that admitted all
  earlier slots admits. If *no* candidate remains, because every arm's guard is false, the selector
  is a miss at this `TypeId` and reaches dNU. A candidate arm that doesn't admit never reaches dNU
  (DSP-DNU-ONLY-ON-MISS).

### Conditional members at runtime

`Pair<Int, Int>` and `Pair<Int, List<Int>>` may share a nominal class while having different effective entries. The nominal dictionary indexes candidates; exact receiver specialization and the captured world determine applicability.

- **COND-ENTRY / COND-DYNAMIC.** Evaluate precompiled canonical guards against the exact receiver in the send's world. A false guard removes that contribution; inherited and unconditional fallbacks remain eligible. Only a terminal absence reaches dNU.
- **COND-PROVEN.** A typed send carries the certified uniform contract and canonical evidence described by COND-UNIFORM-CONTRACT. It selects the same effective entry as a Dynamic send on the same value and world. Guard elision requires proof that it preserves that selection; static proof does not force a particular body.
- **COND-MEMO.** Guard and selection caches include world, exact receiver specialization and selector, plus generic and argument types where needed (COND-CACHE-EXACT, WORLD-CACHE).
- **COND-RESPONDS.** Ground runtime queries consume the same applicability authority. Reflection of a static surface uses its viewer-relative uniform certificate; an effective-behavior query describes the exact receiver.
- **COND-NEVER-CLASS.** A class-side send whose receiver itself is `Never` raises `TypeError`. An inhabited generic value specialized with `Never` remains subject to the ordinary uniform-contract rule.

For example, if `Option<Circle> <: Option<Shape>` but only `Shape` satisfies a conditional bound, the bound on `Shape` alone cannot certify a conditional method on `Option<Shape>`. A typed call is rejected unless another effective route uniformly covers the advertised contract. `Option<Never>::None` is included in the proof domain even though `Never` itself has no values. A Dynamic send to an exact value evaluates its exact guards and uses an applicable fallback if one exists.

## Well-formedness

Checked for every effective set: at declaration, and again at link (ROUTE-LINK-CHECK).

- **ROUTE-UNAMBIGUOUS.** Any two arms must be ordered, provably disjoint, or have a meet arm whose
  pack is equivalent to their pointwise meet.

  ```telos
  // Expr and Stmt are open traits, so a class may conform to both.
  add(_ x: Expr) -> A { … }
  add(_ x: Stmt) -> B { … }
  add(_ x: Expr & Stmt) -> A & B { … }    // required
  ```

  Diagonal overlap is treated the same way: `(A₁, B)` and `(A, B₁)`, with `A₁ <: A` and `B₁ <: B`,
  need `(A₁, B₁)`.
- **ROUTE-MONOTONE.** If `a`'s pack is a subtype of `b`'s pack, `a`'s result is a subtype of `b`'s
  result. Unordered arms' results are unrelated.
- **ROUTE-TESTABLE.** In a multi-arm set, every parameter type must be runtime-testable. These are
  rejected as a whole slot type: `Dynamic`, bare `Never`, singleton types and refinements. `Any` is
  the catch-all, and `Never` may appear as an applied type argument.
- **ROUTE-NEEDS-SLOT.** A zero-slot selector has one arm.
- **ROUTE-REST-FIXED.** Rest and labeled-rest slots are never discriminating. All arms declare equal
  rest types, and at least one other slot must differ.
- **ROUTE-NO-DEFAULTS.** Arms of a multi-arm set declare no parameter defaults, since a default would
  need a value before an arm is known.

### Disjointness

Disjointness is conservative. Whatever is not listed overlaps.

| Types | Disjoint when |
|---|---|
| Two classes or `data` types | Neither head is a subclass of the other |
| `Object` and `Value` strata | Always (TOWER-NO-CROSS) |
| Exact variants of one sum | Their variants differ |
| Sealed trait and another type | No known conformer overlaps it |
| Applied types with related heads | After upcasting to the common head, some argument is disjoint by variance (below) |
| Tuples, packs, closed records | Their shape differs, or any component is disjoint |
| Unions | Every member pair is disjoint |
| Open trait, protocol, callable type, `Any` | Never |

- **ROUTE-APPLIED-MEET.** Per type argument of a common head:
  - invariant: disjoint if the arguments aren't equivalent;
  - covariant: never disjoint, and the meet takes the meet of the arguments;
  - contravariant: never disjoint, and the meet takes the join of the arguments.

  So for covariant `Option`, `Option<Int>` and `Option<String>` meet at `Option<Never>`, which can
  be inhabited, because `None` may be reified at that type. They need an arm
  `add(_: Option<Never>)`. This guarantees a least arm instead of a runtime failure.

## Generics

- **ROUTE-GENERIC-UNIFORM.** All arms of one set have the same generic arity and equivalent bounds,
  position by position. Mixed sets, such as `add(_: List<Int>)` with `add<U>(_: List<U>)`, are
  compile errors.
- **ROUTE-RIGID.** Well-formedness treats method binders and receiver type parameters as rigid, and
  must hold at every instantiation. `add(_: T)` with `add(_: Int)` is rejected, unless `T`'s bound is
  disjoint from `Int`. `add<U>(_: U)` with `add<U>(_: List<U>)` is rejected. Use `Any` for a catch-all.
- **ROUTE-INSTANTIATE-FIRST.** `G` is fixed once and substituted into every arm, and selection then
  runs on the monomorphic arms.
  - Typed one-arm send: ordinary generic-call inference may use the language's
    normal contextual rules.
  - Typed multi-arm send: `G` is explicit or inferred from argument-side
    constraints across the covering arms, then recorded at the send site. If a
    split's covering arms infer different `G`, the send is a compile error.
  - Dynamic send: filter conditional contributions, infer one `G` from the entire
    effective set with DSP-DYNAMIC-GENERIC-INFER, substitute it in every surviving
    arm, then select the least admitting arm. No arm is retried with a different `G`.
    Canonical order is for representation, not inference or selection semantics.
- **ROUTE-G-NO-RESULT-INFER.** For a multi-arm set, the expected result type
  does not contribute constraints to `G`. Explicit type arguments,
  argument-side constraints and declared bounds fix `G` before arm
  selection. The expected type may check the completed call result, but can
  never change which arm would run.
- **ROUTE-NO-G-SELECT.** Type arguments never discriminate arms. Packs must differ.

## Typing a send

This extends step 3 of "Typing a send" in [surfaces.md](surfaces.md).

- **ROUTE-COVER.** Split the static argument pack into atoms, across union members and sealed-sum
  variants, taking the Cartesian product over slots. Each atom needs a covering arm: one whose pack
  is a supertype of the atom. Otherwise the send is a compile error, even if more specific arms exist
  below it.
- **ROUTE-RESULT.** The send's type is the union, over atoms, of the result of the least covering
  arm. ROUTE-MONOTONE makes this a sound bound for any arm that actually runs, including an arm only a
  subclass or unseen impl provides.
- **ROUTE-SPLIT-LIMIT.** Splitting is limited to 64 atoms. Beyond that the send is a compile error
  that asks for an annotation or a `match`.
- **ROUTE-DYNAMIC-ARGUMENT.** A `Dynamic` argument satisfies coverage at its slot, and its candidates
  are all arms. The result is the union over those candidates. Selection applies its check, with
  ROUTE-MISS-TYPEERROR.
- **ROUTE-INFER-SYNTH.** At a multi-arm send, each argument is synthesized with no expected type,
  unless every arm agrees on that slot's type, which then becomes the expected type. An argument that
  can't synthesize, such as an unannotated closure or an empty collection literal, is a compile error
  asking for an annotation. There is no per-arm backtracking.

The send kinds in [typed-dispatch.md](typed-dispatch.md) gain one row:

| Kind | Condition | Guarantee | Runtime cost |
|---|---|---|---|
| Selecting | proven send to a multi-arm set | arguments and result proven; arm chosen at runtime | none when directly bound, otherwise one arm selection |

A selecting send performs selection, not a check, and can't fail, because of ROUTE-COVER.

- **ROUTE-DYNAMIC.** A Dynamic send to a multi-arm set uses selection as its
  entry check, then DSP-RESULT-EXPECTS. `Message#sendTo` follows the same
  boundary checks, but its generic phase is state-sensitive:
  - nonempty `message.typeArguments` is already-fixed `G` and uses fixed-G
    resolution;
  - empty `typeArguments` lets a generic destination infer one `G` through
    DSP-DYNAMIC-GENERIC-INFER.
  `DynamicMethod#invoke` never selects (ROUTE-INVOKE).
- **ROUTE-MESSAGE-UNCHANGED.** `Message<A, R>` preserves caller `A/R`.
  `A` plays no part in arm choice. A carried fixed `G` is an input to route
  instantiation, not an arm discriminator; when absent, Dynamic inference
  fixes `G` before selection.
- **ROUTE-RESPONDS-SELECTOR.** `respondsTo` and `understands` remain selector-level, and answer `true`
  even if no arm admits some later argument, but they honor guards (COND-RESPONDS).
  `MethodTable#resolve` answers the arm question.

## Declaring arms

- **ROUTE-SAME-BODY.** Several declarations of one selector in one declaration body are arms, with no
  marker.
- **ROUTE-KINDS.**

  | Member | Multi-arm |
  |---|---|
  | Method, class-side method | yes |
  | Subscript get and set | yes |
  | Explicit setter | yes; the assigned value is a discriminating slot |
  | Module function | yes, within one module |
  | Protocol and trait requirements | yes |
  | Getter, component accessor, component setter | no (ROUTE-NEEDS-SLOT, DSP-MUTABLE-INVARIANT) |
  | Primary constructor, variant constructor | no |
  | `doesNotUnderstand` | no (DNU-GENERIC-FORM) |
  | `is`, `===`, `Behavior#>>` | no (`final intrinsic` members) |

- **ROUTE-LABELS-FIRST.** A label creates a different selector. A lint suggests labels when arms'
  bodies or results suggest different operations, not one operation over different types.
- **ROUTE-NATIVE-SHARED.** Arms marked `native` may share one native implementation. The VM still
  treats the declared arms as the route set.

  ```telos
  const native primitive +(_ other: Int) -> Int
  const native primitive +(_ other: Float) -> Float
  const native primitive +(_ other: Number) -> Number
  ```

  A shared native implementation must return each arm's result type. As with any native, this is an
  implementation obligation. Source arms each have a body.

### Modifiers

- **ROUTE-ACCESS-UNIFORM.** All arms of a set have the same access, including inherited and impl arms.
  A surface never contains part of a set for access reasons.
- **ROUTE-FINAL-UNIFORM.** `final` marks every arm of a set or none, and the entry's `final` flag
  describes the whole set. A final set admits no new arm and no shadowing arm. A subclass may mark an
  inherited selector `final` only if its own arms shadow every inherited arm.
- **ROUTE-CONST-PER-ARM.** `const` is per arm. A send in a const context requires every candidate arm
  to be `const`.
- **ROUTE-METADATA-PER-ARM.** Attributes, implementation kind and holder are per arm.


### Inheritance

A subclass's effective set starts as the superclass's set. A declaration is
classified against the inherited selector **as a whole**, not independently
for purposes of the `overload` marker.

For declared arm `P -> R`, let `Shadow(P)` be every inherited arm
`Q -> S` for which `Q <: P`. The declaration replaces every arm in
`Shadow(P)`, requiring `R <: S` for each. It coexists with all inherited
arms not in `Shadow(P)`; the resulting set is checked again under
ROUTE-UNAMBIGUOUS and ROUTE-MONOTONE.

| Relation to one inherited arm `Q -> S` | Local effect |
|---|---|
| `Q <: P` | `P` shadows `Q`; require `R <: S` |
| `P <: Q` strictly | `P` coexists as a more-specific arm |
| Disjoint | both arms coexist |
| Overlapping, unordered | both coexist; require a meet arm |

```telos
class Base { f(_ x: Circle) -> Shape { … } }
class A is Base { f(_ x: Shape) -> Circle { … } }
class B is Base { overload f(_ x: Disc) -> Circle { … } }

class PairBase {
  f(_ x: Circle) -> Shape { … }
  f(_ x: Text) -> Shape { … }
}
class Mixed is PairBase {
  overload f(_ x: Shape) -> Circle { … } // shadows Circle, coexists with Text
}
```

- **ROUTE-OVERLOAD-MARK.** `overload` is required exactly when at least one
  inherited arm of that selector survives alongside the declaration. It is
  forbidden when the declaration shadows every inherited arm, and when there
  is no inherited selector. One declaration may therefore both shadow some
  arms and coexist with others; marker legality is decided once for the whole
  inherited entry, never once per pair.
- **ROUTE-SHADOW-RESOLVED.** Arms in `Shadow(P)` leave the effective set
  before ambiguity/monotonicity is rechecked. Result covariance is required
  against every removed arm.
- **ROUTE-SUPER.** `super.add(x)` selects from the superclass's effective
  set by reified argument types. There is no next-method form. A specific arm
  is reached with `Method#invokeOn`.
- **ROUTE-OVERRIDE-SUB.** These rules ensure the subclass set remains a subtype
  of the superclass set (ROUTE-SUB).

### Impls and coherence

- **ROUTE-IMPL-ARMS.** Each `impl` member contributes an arm to its selector's set, including separate
  applications of one generic trait. `Tr<A>` and `Tr<B>` remain separate conformances.
- **ROUTE-COHERENT.** Two explicit declarations of one arm pack on one class are a compile error,
  whether from a class body or impls. An explicit arm shadows a trait-provided arm it covers. Two
  trait-provided arms with one pack from unrelated traits are a compile error, unless the class
  declares that arm. Other member precedence applies per arm.
- **ROUTE-ORPHAN.** A module may add an arm only through a trait application in which it owns the
  trait, the receiver, or a type argument. An inherent `impl` of a foreign type is rejected.
- **ROUTE-LINK-CHECK.** The resolved world, or the loader in `telos dev` and the REPL, rechecks every
  merged set before publication. The candidate merged set is checked under the
  same deterministic admission budget as declaration-time validation
  (ROUTE-RELATION-BUDGET). A semantic violation or budget exhaustion rejects
  the candidate world and leaves the previous world unchanged. A violation
  between independent modules is a link/load error naming both.
- **ROUTE-GLOBAL-ARMS.** All arms linked in the send's captured world are candidates, subject to
  conditional applicability. Impl visibility narrows only what a viewer can prove
  (SURF-CONDITIONAL). ROUTE-MONOTONE and WORLD-STATIC-COMPAT keep an unseen arm sound.
- **ROUTE-MODULE-OWNED.** A module function's set lives in one module. Imports never merge sets, and
  name conflicts stay conflicts.

## Subtyping

- **ROUTE-SUB.** Set `P` is a subtype of set `Q` when every arm `D -> R` of `Q` holds this: split `D`
  into atoms as in ROUTE-COVER, and for each atom, the least covering arm of `P` has a result that is a
  subtype of `R`.
  - Generic sets need equal arity and compare under alpha-renamed binders, with equivalent bounds
    (ROUTE-EQUAL-BOUNDS).
  - This is the only callable-intersection rule, shared by the checker and VM (REIFY-ONE-RELATION).
    For admitted route sets it is decidable under REIFY-DECIDABLE.
    Implementations may use the bounded, evictable cache of
    REIFY-RELATION-CACHE; cache lifetime is not semantic.
- **ROUTE-TAIL.** An open surface's known entry can have more arms in a subtype. The tail still lacks
  that key, so SURF-PICK-EXACT-CLOSED is unaffected.
- **ROUTE-OPTIONAL.** Presence applies to the whole entry. Optional arms don't exist individually.
- **ROUTE-MERGE.** `Protocol::Merge` remains a static error for non-equivalent sets. `Override` replaces
  the whole entry. `Pick` and `Omit` move whole entries.
- **ROUTE-PROTOCOL-EQ.** Equivalent sets are the same type regardless of source order
  (PROT-STRUCTURAL-EQ, ROUTE-CANONICAL). A protocol's entries must be well-formed.

## Complexity and admission

Route-set algebra is semantically finite and operationally bounded at the
points where a route set becomes executable. One declaration/link admission of
one effective route set uses these fixed semantic limits:

| Budget dimension | Limit |
|---|---:|
| semantic relation/admission steps | 10,000 |
| distinct relation pairs per constituent subtype query | 1,000 |
| SCC/fixed-point iterations per recursive relation round | 100 |
| reified type depth | 128 |

These values intentionally match the current canonical
`QueryBudget::default` dimensions in
`telos-semantic/src/types/outcome.rs`; route algebra does not invent a second
budget scale. They are proposal constants: changing an implementation default
does not silently amend them.

- **ROUTE-RELATION-BUDGET.** Well-formedness, overlap/meet checks, coverage,
  ROUTE-SUB, arm comparisons, atom/region expansion and nested type-relation
  work consume the deterministic budget above. Wall time and host allocation
  counts are never semantic inputs.
- **ROUTE-ADMISSION-LIMIT.** If declaration, link/load or behavioral
  publication cannot prove a candidate effective set within the limits, the
  set is rejected with a deterministic complexity diagnostic. It is never
  admitted with an unknown relation.
- **ROUTE-LINK-BOUNDED.** Candidate-world merging uses the same limits before
  WORLD-ATOMIC-PUBLISH. Exhaustion leaves the previous world active.
- **ROUTE-RUNTIME-ADMITTED.** Ordinary runtime arm selection sees only route
  sets that have passed semantic well-formedness/admission. Selection itself
  has no “unknown because the checker budget ran out” branch.
- **ROUTE-BUDGET-NO-GUESS.** Budget exhaustion is neither subtype success nor
  subtype failure. Static/link admission reports complexity; it never invents
  a Boolean relation answer.
The existing ROUTE-SPLIT-LIMIT of 64 materialized atoms for one static call
remains a separate ceiling. Implementations may represent equivalent coverage
regions symbolically rather than eagerly constructing a Cartesian product.

## Type level

```telos
/// Compiler-derived: S's route set for Sel at G covers pack A (ROUTE-COVER). Route has
/// Arguments == A and Result == the ROUTE-RESULT type.
intrinsic trait Applies<Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>> {
  type Route |= CallShape
}

type RouteFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = <S as Applies<Sel, G, A>>::Route
type ResultFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = RouteFor<S, Sel, G, A>::Result
```

- **ROUTE-ACCEPTS.** `Accepts<Sel, G>` still instantiates a selector. Its `Route` is now callable, with
  the bound `|= CallShape` only when one arm exists. So `RouteAt`, `ArgsAt`, `ResultAt`, `ArgsOf` and
  `ResultOf` are defined only for one-arm sets. On a multi-arm set, they don't reduce, and the checker
  directs the author to `RouteFor` and `ResultFor`.
- **ROUTE-P2.** `Applies` joins the intrinsic list. No other trait can state a shape for one call of an
  intersection, since `CallShape` requires one monomorphic shape.
- **ROUTE-CALL-KEY.** Keys gain the pack: `CallKey<S, Sel, G, A>`, well-formed when
  `S |= Applies<Sel, G, A>`. `Call<S>` gains `type Pack`, with `Arguments == Pack`, and its `Result` is
  that of `RouteFor`. On a one-arm route, `A` is that route's pack, and `CALL-KEY-UNIQUE` holds per
  `(S, Sel, G, A)`.
- **ROUTE-PERFORM.** Typed `perform` infers `A` from the static argument pack, so it's typed like the
  static send, including splits.
- **ROUTE-KEY-MATCH.** `match C::Sel` refines only `Sel`. `match C::Arguments { Pack<Expr> => … }` adds
  `C == CallKey<S, C::Sel, C::Generics, Pack<Expr>>`, which reduces `C::Result` to that route's result.
  CALL-MATCH-REFINES's `C::Generics == ()` equation requires a monomorphic set.

```telos
// OP-MIXED-GENERIC, restated.
scale<S>(_ k: S) -> Vector<ResultFor<T, #*(_), (), Pack<S>>>
  where T |= Applies<#*(_), (), Pack<S>>
```

## Families and methods

Families are sets of selectors, each with its route set. A `Method` is one arm.

- **ROUTE-FAM-SEND.** Activating a virtual family is the send, selection included. FAM-VIRTUAL and
  FAM-NO-SEARCH stand: a typed family still searches no patterns.
- **ROUTE-FAM-ACTIVATION.** `f(args)` is typed by `P |= Applies<sel, G, A>`, replacing `Accepts` in the
  activation table. Other activation kinds change in the same way.
- **ROUTE-SNAPSHOT.** A `MethodFamily` captures the owner's effective arms, per FAM-SNAPSHOT-EFFECTIVE.
  FAM-SNAPSHOT-FROZEN now means: activation never dispatches on the receiver's class, but it does select
  among frozen arms.
- **ROUTE-UNBOUND-FUNCTION.** A multi-arm single-entry `UnboundFamily` can be called directly,
  `f(x, args)`. It converts to a function type only where an expected callable type is a supertype of
  its route set, with the receiver first. With no expected type it stays an `UnboundFamily`.

  ```telos
  const all = Builder >> #add(_)               // MethodFamily, every arm
  xs.map(&Builder#add(_))                      // fine when map's expected function is covered
  let f = &Builder#add(_)                      // UnboundFamily; not a function value
  ```

- **ROUTE-METHOD-ARM.** A `Method` always denotes one implementation, typed by that arm's route
  `F` (MTH-ROUTE, [methods.md](methods.md)):

  ```telos
  native primitive class Method<H, Sel: Selector, F> where H |= Responds<Sel> { … }

  impl<C> Meta<C> {
    const method<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel)
      -> Method<C, Sel, ArmRoute<C, Sel, A>>
  }

  const one = Builder.method<Pack<Expr>>(#add(_))
  const area = Circle.method(#area)            // one arm: A is inferred
  ```

  - `A` selects the arm and must be exactly one arm's pack, or the reference is a compile error.
    It is a pack only at acquisition and is not a type parameter of `Method`.
  - On a one-arm selector `A` and `F` may be omitted, everywhere: `Method<Circle, #area>`
    elaborates to that arm's route (MTH-ELIDE).
  - MTH-EXACT-ENTRY and MTH-HOLDER-BOUND stand per arm. `holder` is the class declaring this arm, so
    arms of one set can have different holders.
  - `invokeOn` never selects, since its arguments are typed by `F`.
  - `MethodFamily#methodFor` and `DynamicMethod#typed` take `F` from the arm under the same rules.
- **ROUTE-BOUND-METHOD.** A `BoundMethodFamily` may select among its frozen arms. An exact `BoundMethod` retains one selected Method and never route-selects.

## Reflection

```telos
/// One arm of a surface entry.
intrinsic data RouteDescriptor(
  signature: CallableSignature,
  /// The declaration the arm comes from. `None` for protocol forms.
  origin: Option<TypeConstructor>,
)

intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  /// Non-empty, in canonical order. Replaces `signature` and `origin`.
  routes: PositionalPack<RouteDescriptor>,
  routable: Bool,
  isFinal: Bool,
)

intrinsic data TypeDescriptor {
  // Existing cases stand.
  /// A route set of two or more arms. One arm is always `Callable`.
  Routes(_ arms: PositionalPack<CallableSignature>)
  /// A meet, such as a meet arm's parameter `Expr & Stmt`. Two or more members, normalized.
  Intersection(_ members: PositionalPack<TypeDescriptor>)
}

impl MethodTable {
  /// All arms for a selector, in canonical order; empty when absent. Replaces Option<DynamicMethod>.
  native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>
  /// Selects after the route's generic type arguments are fixed.
  native resolve(_ selector: Selector, typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>)
    -> Option<DynamicMethod>
  /// Uses Dynamic-send generic inference, then performs fixed-G resolution.
  native resolveDynamic(_ selector: Selector, for arguments: PositionalPack<TypeDescriptor>)
    -> Option<MethodResolution>
}
```

- **ROUTE-CANONICAL.** Arms have one order: a linear extension of ROUTE-SPECIFIC, most specific first,
  with ties broken by the canonical semantic descriptor fingerprint of the normalized arm pack
  (DESC-FINGERPRINT-ORDERING, [descriptor-canonicalization.md](descriptor-canonicalization.md)).
  Source binder spelling, declaration order, display formatting and process-local IDs never matter
  (ROUTE-CANONICAL-NO-SOURCE).
- **ROUTE-DESC-ONE.** A one-arm route is never `Routes`, so REIFY-INTERNED has one form per type. A
  closure is always `Callable`.
- **ROUTE-DESC-ADMITTED.** A canonical `TypeDescriptor::Routes` or reflected
  multi-arm `SurfaceEntry.routes` is published only after the represented
  effective set passes ROUTE-ADMISSION-LIMIT. Reflection never manufactures an
  unadmitted executable set merely to answer a query (REIFY-ROUTES-ADMITTED).
- **ROUTE-DYNAMIC-METHOD.** A `DynamicMethod` is one arm. `MethodFamily#methods`, `MethodTable#entries`
  and `count` are per arm, and `effectiveMethods` omits shadowed arms.
- **ROUTE-HEAD-HIDDEN.** A head has no `Method`, `ImplementationKind`, attribute or reflective identity.
  `ImplementationKind` describes arms only.
- **ROUTE-INVOKE.** `DynamicMethod#invoke` runs its own arm, after its checks. It never selects.
- **ROUTE-VIEWER.** A protocol-typed arm is tested with the arm's declaring module as viewer. Its
  reflective signature is unaffected by the querying viewer.

Reflective resolution follows dispatch's phase order:

```text
fixed G:      table's effective arms → substitute G → test argument descriptors → select least admitting arm
Dynamic:      table's effective arms → DSP-DYNAMIC-GENERIC-INFER → fixed-G resolution
```

- **ROUTE-REFLECT-FIXED-G.** Fixed-G resolution substitutes the supplied route arguments before
  testing runtime argument descriptors.
- **ROUTE-REFLECT-DYNAMIC.** Dynamic reflective resolution uses the generic inference operation
  shared with Dynamic sends and returns the inferred `G` with the selected arm.
- **ROUTE-REFLECT-SAME-KERNEL.** Reflection does not implement an independent selection algorithm.
- **ROUTE-REFLECT-TABLE-SCOPE.** Resolution searches only the table's represented effective arms.

### Route-set miss diagnostics

- **ROUTE-DIAG-FIRST-SLOT.** If no arm admits a call, report the first argument slot where the
  viable arm frontier becomes empty.
- **ROUTE-DIAG-FRONTIER.** Start with all arms in the instantiated set. For each slot, retain only
  arms that admitted every preceding slot, then test the current slot. The first slot with no
  remaining arm is the failure site.
- **ROUTE-DIAG-EXPECTED-UNION.** At that slot, `expected` is the normalized union of substituted
  parameter types from arms viable before testing the slot. For `f(Int)` and `f(String)` called
  with `Bool`, the conceptual diagnostic is `expected: Int | String`, `actual: Bool`.
- **ROUTE-DIAG-SUBSTITUTED.** Expected types include receiver and route generic substitutions.
- **ROUTE-DIAG-ASSIGNED.** A failed setter or subscript assigned-value slot lowers to
  `TypeCheckSite::Assigned(selector)`, not an ordinary positional argument site.
- **ROUTE-DIAG-BOUNDED.** Explanations and candidate presentation are deterministic and bounded.
  Truncating candidate details does not change the exact semantic `expected`, `actual`, or site.

An internal value such as `RouteSelectionFailure { selector, failingSlot, actualType,
expectedTypes, viableArms }` may carry this information. It is diagnostic implementation data,
not a new public error hierarchy. Runtime lowering remains `TypeError` (see
[errors.md](errors.md)).

Future tests should verify that `f(Int)` and `f(String)` called with `Bool`
report `Int | String`, that a later slot is reported only after earlier slots
retain a viable arm, and that assigned-value misses use `Assigned`. They should
also compare `resolveDynamic` with Dynamic dispatch for generic and
non-generic sets, and confirm that omitted table arms are never discovered.


## Interception and forwarding

- **ROUTE-STUB-ENTRY.** A proxy has one stub per routable entry, not per arm.
  The stub preserves `Site = CallKey<S, sel, G, A>` from the initiating
  caller and forms `Arm = CallKey<S, sel, G, P>` from the exact selected
  declared arm pack `P`. They share selector and `G`, and
  `Arm::Result <: Site::Result`. A Dynamic arm miss raises `TypeError`
  before handler invocation.
- **ROUTE-CALLER-KEY-PRESERVED.** Arm selection never rewrites caller `Site`.
  Message reflection uses `Site`; interception arguments/proceed use `Arm`.
- **ROUTE-TARGET-RESELECTS.** `proceed` and `forward(to)` are ordinary
  target sends, so target dispatch selects again and may choose a more-specific
  arm; ROUTE-MONOTONE preserves the `Arm::Result` bound.
- **ROUTE-FINAL-STUB.** Target-effective final behavior bypasses handlers even
  when the exposed protocol view omits finality.
- **ROUTE-MAP.** `MapResults` and `MapArguments` map each interceptable arm
  while preserving origin correspondence; mapped entries must remain
  ROUTE-UNAMBIGUOUS and ROUTE-MONOTONE.
- **ROUTE-REKEY.** `Rekey<Arm, T>` maps the selected source arm to its
  corresponding arm in `T`; it never replaces caller `Site`. For an
  unrelated compatible `T`, it is
  `CallKey<T, Arm::Sel, Arm::Generics, Arm::Pack>`.
- **ROUTE-TRANSFORM-KEYS.** `T` has one corresponding arm per source arm; a
  stub passes selected `Arm` and caller `Site` to the handler.
- **ROUTE-FORWARD.** `forward T to m` covers per arm. Declared arms replace
  their forwarded counterparts; remaining arms are proven sends to `m` and
  reselect on the target.

## Operators

- **OP-ROUTE-DECLINE.** In a bilateral probe frame, no admitting arm is a decline. This generalizes
  OP-PROBE-ENTRY.
- **OP-ROUTE-NO-FALLTHROUGH.** `unsupported()` in a chosen arm declines the whole direct route. Bilateral
  dispatch moves on to the reflected candidate, never to a less specific arm.
- **OP-ROUTE-REFLECTED.** Reflected selectors stay, because `Float` can't know a downstream `Complex`.
  They may be multi-arm, and OP-REFLECTED-SUB and OP-REFLECTED-CHECKED apply per arm.
- **OP-ROUTE-STATIC.** Static target selection refutes a direct route when no arm can admit the operand
  type. OP-STATIC-BOUND stands.
- **OP-CLOSED stands,** on one rationale: `T |= Add<T, Output = T>` burdens ordinary generic code. Core
  operator traits stay closed over `Self`.

```telos
data Complex<T>(re: T, im: T) {
  +(_ other: Complex<T>) -> Complex<T> { … }
  +(_ other: Quaternion<T>) -> Quaternion<T> { … }
  +(from other: T) -> Complex<T> { … }
}
```

### `Number`

```telos
native primitive class Number is Value {
  const native primitive +(_ other: Number) -> Number
}
native primitive class Int is Number {
  const native primitive +(_ other: Int) -> Int
  const native primitive +(_ other: Float) -> Float
  const native primitive +(_ other: Number) -> Number
}
native primitive class Float is Number {
  const native primitive +(_ other: Number) -> Float
}
impl Add for Int {}      // ROUTE-SUB: covered by the Int arm
impl Add for Float {}    // contravariance: Float <: Number
```

`-` and `*` take the same shape. `/`, `~/` and `**` keep the routes in
[core-traits.md](core-traits.md).

- **ROUTE-NUMBER-NO-ERASED.** With this shape, `erased` has no remaining use. WIT-INSTANCE, WIT-ERASED,
  WIT-SURFACE, WIT-ERASED-NO-SITE and FAM-ERASED-INSTANTIATE are withdrawn, and `erased` is removed.

### Equality

- **ROUTE-EQ.** `==(_: Point)` is a legal arm below the inherited `==(_: Any)`, added with `overload`.
  `==` is derived or root only if its effective set is exactly the root arm. Any other set counts as
  overriding `==` for DERIVE-EQ, DERIVE-HASH, DERIVE-IDENTITY and HASH-OVERRIDE-PAIR.

## Conversions

[conversions.md](conversions.md) owns `as` and `From<S>`.

```telos
impl From<Degrees> for Angle { Self.from(_ v: Degrees) -> Self { … } }
impl From<Radians> for Angle { Self.from(_ v: Radians) -> Self { … } }

let a = d as Angle         // uses ordinary route-set selection after static admission
let b = Angle.from(d)      // the same selection in the same dispatch world
```

- **CONV-SEND.** Each `From` application contributes one arm of `Self.from(_)` on the target's class side
  (ROUTE-IMPL-ARMS). `X.from(a)` is an ordinary multi-arm send to `Meta<X>`. This closes the "direct
  `X.from(a)`" item in conversions.md.
- **CONV-AS-STATIC-ADMISSION.** For static source type `S`, `T |= From<S>` proves that the conversion
  route set covers `S`.
- **CONV-AS-SEND.** After `as` selects user conversion under AS-ORDER, it uses ordinary route-set
  selection for `T.from(e)`.
- **CONV-AS-AGREE.** For the same value, target, and dispatch world, `e as T` and `T.from(e)` select
  the same arm. A runtime subtype may select a more-specific arm when static `From<S>` evidence proves
  coverage for `S` (CONV-RUNTIME-SPECIALIZE).
- **CONV-ORPHAN.** ROUTE-ORPHAN is the ownership rule for `impl From<S>`, at module level. This closes the
  package-ownership item in conversions.md.

## Cost

| Case | Behavior |
|---|---|
| One-arm selector | Unchanged, with no head or site change |
| Exact receiver and exact argument, or final set | Direct bind to the unique arm (compare FAM-DEVIRT) |
| Resolved-world build, no arm below the static argument type on any possible receiver class | Direct or per-class bind, with no arm test |
| `telos dev`, the REPL | Same optimized binding under WORLD-CACHE; a newly published world invalidates/deoptimizes an old-world binding |
| Other multi-arm send | Receiver inline cache, then a per-head decision tree on discriminating slots |
| Generic argument | Recover exact specialization metadata (REIFY-EXACT-RECOVERABLE); representation is category-specific |
| Dynamic send | World-guarded verdict records the arm only when exact receiver identity, fixed/inferred `G`, and the discriminating argument TypeIds fix it |

- **ROUTE-WORLD.** One route selection uses the effective set from the send's
  captured DispatchWorld.
- **ROUTE-CACHE-WORLD.** Cached route heads, decision trees and selected-arm
  verdicts are world-owned, world-keyed or world-guarded.
- **ROUTE-CACHE-ARG-TYPES.** A cached selected-arm verdict guards every
  runtime argument-type distinction on which that verdict depends; Dynamic
  generic inference also guards the observations that fixed `G`.
- **ROUTE-OPT-DISCRIMINATING.** A slot on which all candidate arms agree is never tested.
- **ROUTE-OPT-NO-ALLOC.** Selection allocates nothing on a hit. Decision trees are built lazily, and arm
  metadata is shared across classes.
- **ROUTE-BENCH.** Gate on `scripts/bench.sh vm` and the Wren comparisons, specifically `Int + Int`,
  `Int + Float`, megamorphic receivers and multi-arm sends.

## Amendments

Applied to the owning documents on 2026-11-06.

| Target | Change |
|---|---|
| [core-traits.md](core-traits.md) | "Numeric routes and generic witnesses" is replaced by [`Number`](#number). WIT rules and FAM-ERASED-INSTANTIATE are withdrawn. OP-CLOSED's rationale, OP-MIXED-GENERIC and the erased-route note change as above. |
| [surfaces.md](surfaces.md) | ROUTE-ENTRY, ROUTE-SUB and ROUTE-ACCEPTS. `Applies`, `RouteFor`, `ResultFor`. `CallKey` gains `A`; `Call` gains `Pack`. SURF-CONDITIONAL's coherence statement applies per arm. WIT-SURFACE leaves SURF-ROUTE-VARIANCE. |
| [typed-dispatch.md](typed-dispatch.md) | The "Selecting" send kind. DSP-OVERRIDE-VARIANCE applies through ROUTE-OVERRIDE-SUB, and its erased exception is removed. `G` is no longer empty because of erasure. `perform` per ROUTE-PERFORM. DSP-NEVER-CLASS-SIDE records COND-NEVER-CLASS. |
| [families.md](families.md) | ROUTE-FAM-ACTIVATION, ROUTE-SNAPSHOT, ROUTE-UNBOUND-FUNCTION. FAM-ERASED-INSTANTIATE removed. |
| [methods.md](methods.md) | ROUTE-METHOD-ARM, `lookup`, fixed-G `resolve`, Dynamic `resolveDynamic`, ROUTE-DYNAMIC-METHOD. Revised: MTH-ROUTE types a `Method` by its arm's route `F`, replacing the arm pack `A`. |
| [reflection.md](reflection.md) | `RouteDescriptor`, `SurfaceEntry.routes`. |
| [reified-types.md](reified-types.md) | `TypeDescriptor::Routes` and `Intersection`. REIFY-CALLABLE includes route sets for families. |
| [typed-interception.md](typed-interception.md) | `Invocation` uses the extended key. ROUTE-STUB-ENTRY replaces INT-STUB-PER-ROUTE. ROUTE-TRANSFORM-KEYS, ROUTE-REKEY and ROUTE-MAP. |
| [final-members.md](final-members.md) | ROUTE-FINAL-UNIFORM. |
| [conversions.md](conversions.md) | CONV-SEND and CONV-ORPHAN close two Open items. |
| README principles | `Applies` joins P2's list, and `erased` leaves the language. |
| `docs/specs` | None until adopted, as for all of buildwork. |

## Implementation

Land with step 7, typed dispatch, because route typing needs surfaces, reified types and override variance.

| Order | Work |
|---|---|
| 1 | Parse `overload` and accept arms. Add route sets to surface rows, with ROUTE-UNAMBIGUOUS, ROUTE-MONOTONE, ROUTE-SUB and disjointness in the shared subtype relation. |
| 2 | Send typing: ROUTE-COVER, ROUTE-RESULT, ROUTE-INFER-SYNTH, `Applies`. |
| 3 | Heads as real methods, with the plain type match as the first implementation. Add arm records to the artifact format and regenerate `artifacts/universe.telosc`. |
| 4 | Inheritance, impl arms, ROUTE-LINK-CHECK. |
| 5 | Move `Number` to route sets, adjust bilateral dispatch, and remove `erased` in the same change. |
| 6 | `From` arms on `Self.from(_)`, with static admission and route selection shared by `as` and direct sends. |
| 7 | With steps 8 and 9 of the proposal order: `Method` arm packs, reflection, stubs and surface maps. |
| 8 | Decision trees, caches and direct binding, each gated by ROUTE-BENCH. |

## To confirm

These come from static reading of the buildwork documents, and neither source nor tests were consulted. The
rules above stand either way. Each result affects only the implementation.

| Item | Why it matters |
|---|---|
| How duplicate selector declarations are rejected today | The rejection site becomes arm collection |
| Whether `overload` conflicts with an existing identifier or keyword | Contextual-keyword handling |
| How `impl` members enter runtime method tables today | ROUTE-GLOBAL-ARMS and head construction |
| Whether `Int` and `Float` primitive fast paths can honor shared native arms unchanged | ROUTE-NATIVE-SHARED and benchmarks |
| Which declared parameter types of `==` overrides exist in `packages/` | ROUTE-EQ migration |
| Declared variance of `List` and the other collections | Which applied arms are disjoint (ROUTE-APPLIED-MEET) |

## Invariants

| ID | Statement |
|---|---|
| WORLD-IMMUTABLE | published behavior snapshots are immutable |
| WORLD-ATOMIC-PUBLISH | validate a candidate before atomic publication; failure preserves the old world |
| WORLD-SEND-LATEST | each live send captures the latest world at its boundary |
| WORLD-ONE-SEND | one send uses one captured world for behavior-sensitive steps |
| WORLD-STATIC-COMPAT | reject updates that cannot preserve loaded static contracts |
| WORLD-GLOBAL-ARM | linked arms belong to the captured world |
| WORLD-METHOD-FROZEN | exact method handles retain their acquired implementations |
| WORLD-FAMILY-SNAPSHOT | exact family arms and implementations remain frozen |
| WORLD-FAMILY-LIVE | virtual family activation captures the latest world |
| WORLD-PROCEED-LIVE | each continuation or forward starts a live target send |
| WORLD-PROXY-SHAPE | proxy shape is fixed while target sends remain live |
| WORLD-CACHE | behavior-sensitive cache entries are world-safe |
| ROUTE-CONCEPTUAL | an arm is never a selector |
| ROUTE-ENTRY | one selector has one entry, whose route is an intersection of arms |
| ROUTE-RECEIVER-FIRST | exact receiver specialization and world fix the set before arguments matter |
| ROUTE-RUNTIME-SELECT | every send kind runs the least admitting arm by reified types |
| ROUTE-NO-USER-CODE | selection runs only membership tests |
| ROUTE-ARGUMENT-ORDER | arguments are evaluated once, left to right, before selection |
| ROUTE-NO-RESULT-SELECT | results and expected types never select |
| ROUTE-NO-CONVERSION | implicit conversions never take part in selection |
| ROUTE-SINGLE-UNCHANGED | one-arm selectors have no head and don't change |
| ROUTE-HEAD-LOWERING | a multi-arm entry is one real method with a compiler-owned type match |
| ROUTE-ARM-CODE | arms have no dictionary entries |
| ROUTE-HEAD-PER-CLASS | a class has a head only if its set differs from its superclass's |
| ROUTE-OPT-NOT-SEMANTICS | optimizations choose the arm the match would |
| ROUTE-LEAST | admitted arms always have one least element |
| ROUTE-SPECIFIC | specificity is pointwise pack subtyping |
| ROUTE-CONDITIONAL-GUARD | conditional arms need their `where` clause at the receiver's arguments |
| ROUTE-MISS-TYPEERROR | candidates that don't admit raise `TypeError` and never reach dNU; no candidate left is a selector miss |
| COND-ENTRY | a conditional member's entry holds `(guard, target)`; a single-arm one has a guard but no head |
| COND-DYNAMIC | a dynamic lookup evaluates the guard at the receiver's `TypeId`, and a false guard means absent |
| COND-PROVEN | proven sends carry a uniform contract and select the same exact-receiver entry as Dynamic sends |
| COND-MEMO | caches guard world, exact receiver and selector, plus argument types where needed |
| COND-RESPONDS | `respondsTo`, `understands` and `invoke` honor guards; reflection shows them |
| COND-NEVER-CLASS | a class-side send on a `Never`-reified parameter raises `TypeError` |
| ROUTE-UNAMBIGUOUS | arms are ordered, disjoint, or have a meet arm |
| ROUTE-MONOTONE | a more specific arm returns a subtype |
| ROUTE-TESTABLE | multi-arm parameter types are runtime-testable |
| ROUTE-NEEDS-SLOT | zero-slot selectors have one arm |
| ROUTE-REST-FIXED | rest slots never discriminate |
| ROUTE-NO-DEFAULTS | multi-arm parameters have no defaults |
| ROUTE-APPLIED-MEET | applied-type overlap follows declared variance |
| ROUTE-GENERIC-UNIFORM | arms share generic arity and bounds |
| ROUTE-RIGID | well-formedness holds at every instantiation |
| ROUTE-INSTANTIATE-FIRST | `G` is fixed before selection |
| ROUTE-G-NO-RESULT-INFER | expected result types never participate in multi-arm G inference |
| ROUTE-NO-G-SELECT | type arguments never discriminate |
| ROUTE-COVER | static arguments must be covered, with unions and sealed sums split |
| ROUTE-RESULT | the send's type is the union of least covering results |
| ROUTE-SPLIT-LIMIT | at most 64 atoms |
| ROUTE-DYNAMIC-ARGUMENT | a `Dynamic` argument takes all candidates and is checked by selection |
| ROUTE-INFER-SYNTH | arguments synthesize unless all arms agree; no backtracking |
| ROUTE-DYNAMIC | Dynamic entry uses fixed carried G when present, otherwise shared G inference, then least-arm selection |
| ROUTE-MESSAGE-UNCHANGED | Message preserves caller A/R; carried G fixes instantiation, while A never selects an arm |
| ROUTE-RESPONDS-SELECTOR | `respondsTo` and `understands` stay selector-level |
| ROUTE-SAME-BODY | same-body declarations are arms, unmarked |
| ROUTE-KINDS | only the listed member kinds may be multi-arm |
| ROUTE-LABELS-FIRST | a lint prefers labels for different operations |
| ROUTE-NATIVE-SHARED | native arms may share an implementation |
| ROUTE-ACCESS-UNIFORM | access is uniform across a set |
| ROUTE-FINAL-UNIFORM | `final` is uniform across a set |
| ROUTE-CONST-PER-ARM | `const` is per arm |
| ROUTE-METADATA-PER-ARM | attributes, kind and holder are per arm |
| ROUTE-OVERLOAD-MARK | `overload` is required exactly when at least one inherited arm survives alongside the declaration |
| ROUTE-SHADOW-RESOLVED | shadowed arms leave the set, and the rest is rechecked |
| ROUTE-SUPER | `super` selects from the superclass's set |
| ROUTE-OVERRIDE-SUB | a subclass set is a subtype of its superclass's set |
| ROUTE-IMPL-ARMS | each impl member contributes an arm |
| ROUTE-COHERENT | one pack has one explicit declaration per class |
| ROUTE-ORPHAN | adding an arm requires owning the trait, receiver or a type argument |
| ROUTE-LINK-CHECK | merged sets are rechecked at link or load |
| ROUTE-GLOBAL-ARMS | arms linked in the captured world are candidates subject to applicability; visibility narrows only proofs |
| ROUTE-MODULE-OWNED | module function sets never merge across modules |
| ROUTE-SUB | admitted set subtyping is per-arm coverage with atom splitting |
| ROUTE-TAIL | a subtype may have more arms in a known entry |
| ROUTE-OPTIONAL | presence applies to a whole entry |
| ROUTE-MERGE | `Merge` rejects non-equivalent sets |
| ROUTE-PROTOCOL-EQ | equivalent sets are one type |
| ROUTE-RELATION-BUDGET | route admission uses fixed deterministic semantic relation limits |
| ROUTE-ADMISSION-LIMIT | exhaustion rejects the candidate set rather than admitting an unknown relation |
| ROUTE-LINK-BOUNDED | link/load candidate worlds are budget-checked before publication |
| ROUTE-RUNTIME-ADMITTED | ordinary runtime selection sees only admitted route sets |
| ROUTE-BUDGET-NO-GUESS | budget exhaustion is neither true nor false for subtype/coherence |
| ROUTE-WORLD | one route selection uses one captured world's effective set |
| ROUTE-CACHE-WORLD | behavior-dependent route caches are world-safe |
| ROUTE-CACHE-ARG-TYPES | arm verdict caches guard all discriminating runtime argument types |
| ROUTE-ACCEPTS | `CallShape` projections exist only for one-arm sets |
| ROUTE-P2 | `Applies` is justified as a new intrinsic |
| ROUTE-CALL-KEY | keys are unique per `(S, Sel, G, A)` |
| ROUTE-PERFORM | `perform` types like the static send |
| ROUTE-KEY-MATCH | matching `C::Arguments` refines the key |
| ROUTE-FAM-SEND | activation is the send, selection included |
| ROUTE-FAM-ACTIVATION | activation is typed by `Applies` |
| ROUTE-SNAPSHOT | snapshots freeze arms and select among them |
| ROUTE-UNBOUND-FUNCTION | a multi-arm family becomes a function only at an expected supertype |
| ROUTE-METHOD-ARM | a `Method` is one arm, typed by that arm's route |
| ROUTE-BOUND-METHOD | only a bound family selects among frozen arms; an exact bound method never selects |
| ROUTE-CANONICAL | arm order is canonical and ignores source order |
| ROUTE-DESC-ONE | one arm is always `Callable` |
| ROUTE-DESC-ADMITTED | runtime/reflected route-set descriptors exist only for admitted effective sets |
| ROUTE-DYNAMIC-METHOD | a `DynamicMethod` is one arm |
| ROUTE-HEAD-HIDDEN | heads have no reflective identity |
| ROUTE-INVOKE | `DynamicMethod#invoke` never selects |
| ROUTE-VIEWER | protocol arms test with the declaring module as viewer |
| ROUTE-STUB-ENTRY | a proxy has one stub per entry and keys by arm |
| ROUTE-TARGET-RESELECTS | `proceed` and `forward` let the target select again |
| ROUTE-FINAL-STUB | a final set's stub bypasses the handler |
| ROUTE-MAP | a mapped entry must remain well-formed |
| ROUTE-REKEY | `Rekey` follows arm correspondence |
| ROUTE-TRANSFORM-KEYS | `T` has one corresponding arm per `S` arm |
| ROUTE-FORWARD | `forward` covers per arm |
| OP-ROUTE-DECLINE | no admitting arm in a probe frame declines |
| OP-ROUTE-NO-FALLTHROUGH | a decline never tries a less specific arm |
| OP-ROUTE-REFLECTED | reflected selectors stay, with per-arm rules |
| OP-ROUTE-STATIC | static target selection reads arms |
| ROUTE-NUMBER-NO-ERASED | `Number` uses route sets, and `erased` is removed |
| ROUTE-EQ | any non-root `==` set counts as overriding |
| CONV-SEND | each `From` application is an arm, and `X.from(a)` is a multi-arm send |
| CONV-AS-STATIC-ADMISSION | static `From<S>` proves route-set coverage for `S` |
| CONV-AS-SEND | `as` uses ordinary `Self.from(_)` route selection |
| CONV-AS-AGREE | `as` and direct `T.from(e)` select the same arm in one dispatch world |
| CONV-RUNTIME-SPECIALIZE | runtime subtypes may select a more-specific covered arm |
| CONV-ORPHAN | ROUTE-ORPHAN governs `impl From<S>` |
| ROUTE-CANONICAL-NO-SOURCE | route ordering ignores source spelling, source order, formatting, and local IDs |
| ROUTE-REFLECT-FIXED-G | reflective fixed-G selection substitutes G before testing arguments |
| ROUTE-REFLECT-DYNAMIC | reflective Dynamic resolution shares Dynamic generic inference |
| ROUTE-REFLECT-SAME-KERNEL | reflective resolution reuses the dispatch kernel |
| ROUTE-REFLECT-TABLE-SCOPE | resolution searches only represented table arms |
| ROUTE-DIAG-FIRST-SLOT | route misses identify the first slot where the viable frontier empties |
| ROUTE-DIAG-EXPECTED-UNION | runtime expected type is the normalized viable-arm union |
| ROUTE-DIAG-ASSIGNED | assigned-value misses use the Assigned error site |
| ROUTE-OPT-DISCRIMINATING | non-discriminating slots are never tested |
| ROUTE-OPT-NO-ALLOC | selection allocates nothing on a hit |
| ROUTE-BENCH | optimizations are gated on benchmarks |

---

## selectors.md

# Selectors as data

Status: ratified within the future proposal on 2026-11-04 (G2, layer L1), literal forms
revised 2026-11-06 and rest-route reflection revised 2026-11-07. Proposes replacing the native
`Selector` and `SelectorPattern` classes in
`packages/universe/src/reflection/selector.telos`.

## Selector

```telos
/// Base of a selector: a named member or the subscript base.
intrinsic data SelectorBase {
  Named(_ name: Symbol)
  Subscript
}

/// The five exact selector kinds.
intrinsic data SelectorKind {
  Getter
  Setter
  Method
  SubscriptGet
  SubscriptSet
}

/// One structural slot. Positional slots precede labeled ones (SEL-SLOT-ORDER).
intrinsic data SelectorSlot {
  Positional
  Label(_ name: Symbol)
}

/// Exact selector identity: base + kind + ordered slots (SEL-STRUCTURAL-IDENTITY).
/// A setter's assigned value is not a slot (SEL-SETTER-VALUE-EXTERNAL).
/// The constructor is internal: values come from literals, `parse` or `make`,
/// which enforce slot order and that the kind fits the base.
intrinsic data Selector internal(
  base: SelectorBase,
  kind: SelectorKind,
  slots: PositionalPack<SelectorSlot>,
)

impl Selector {
  /// Canonical text: `render(_,debug)`, `name=(_)`, `[_]=(_)`. Inverse of `parse`.
  native toString -> String
  native Self.parse(_ text: String) -> Result<Selector, SelectorSyntaxError>
  native Self.make(
    base: SelectorBase,
    kind: SelectorKind,
    slots: PositionalPack<SelectorSlot>,
  ) -> Result<Selector, SelectorFormationError>
  /// Canonical interned dictionary symbol for this exact selector.
  native symbol -> Symbol
  /// Named base, or None for subscript selectors.
  const baseName -> Option<Symbol> {
    match base { SelectorBase::Named(name) => Some(name); SelectorBase::Subscript => None }
  }
  const arity -> Int { slots.count }
  /// Number of positional slots in this exact selector.
  const native positionalCount -> Int
  /// Ordered labels in this exact selector.
  const native labels -> PositionalPack<Symbol>
}
```

## Declaration routes and rest acceptance

A `Selector` remains the identity of one exact operation sent by a caller.
Rest markers describe what a declaration can accept; they are not selector
slots and never appear in `Selector.slots`.

```telos
intrinsic data LaneTail { Closed, Open }

/// Structural argument shapes accepted by one declaration. Types and local
/// bindings are deliberately absent: this is dispatch shape only.
intrinsic data ParameterShape(
  positionalCount: Int,
  positionalTail: LaneTail,
  labels: PositionalPack<Symbol>,
  labeledTail: LaneTail,
)

/// Declaration-level dispatch route. Exact declarations have one Selector;
/// a rest Method accepts a symbolic set of exact Method selectors.
intrinsic data DispatchRoute {
  Exact(_ selector: Selector)
  RestMethod(_ base: Symbol, _ shape: ParameterShape)
}

impl ParameterShape {
  /// Structural acceptance only: values and value types are not inspected.
  const accepts(_ selector: Selector) -> Bool { … }
}

impl DispatchRoute {
  const exact -> Option<Selector> {
    match self {
      DispatchRoute::Exact(selector) => Some(selector)
      DispatchRoute::RestMethod(_, _) => None
    }
  }

  const accepts(_ selector: Selector) -> Bool {
    match self {
      DispatchRoute::Exact(exact) => exact == selector
      DispatchRoute::RestMethod(base, shape) =>
        selector.kind == SelectorKind::Method &&
        selector.baseName == Some(base) &&
        shape.accepts(selector)
    }
  }
}
```

For example, `sum(*numbers: Int)` has a rest declaration route whose shape
accepts `#sum()`, `#sum(_)`, `#sum(_,_)`, and wider positional forms.
The call `sum(1, 2)` still has the exact selector `#sum(_,_)`. Split
`*positionals, **labeled` and complete `***arguments` may have the same
`ParameterShape`; their different binding semantics remain in
`CallableSignature` reflection.

## SelectorPattern

```telos
intrinsic data BasePattern {
  Exact(_ base: SelectorBase)
  Any
}

/// Exact slots, or a fixed prefix followed by the `...` gap.
intrinsic data SlotPattern {
  Exact(_ slots: PositionalPack<SelectorSlot>)
  Prefix(_ slots: PositionalPack<SelectorSlot>)    // `render(_, ...)`
  Any                                              // `render(...)`
}

/// Predicate over exact selectors. Source forms: `render(...)`, `render...`,
/// `value=`, `[...]=`.
intrinsic data SelectorPattern internal(
  base: BasePattern,
  kinds: PositionalPack<SelectorKind>,    // non-empty
  slots: SlotPattern,
)

impl BasePattern {
  const admits(_ base: SelectorBase) -> Bool {
    match self { BasePattern::Exact(b) => b == base; BasePattern::Any => true }
  }
}

impl SlotPattern {
  const admits(_ slots: PositionalPack<SelectorSlot>) -> Bool {
    match self {
      SlotPattern::Exact(s) => s == slots
      SlotPattern::Prefix(s) => slots.startsWith(s)
      SlotPattern::Any => true
    }
  }
}

impl SelectorPattern {
  const matches(_ selector: Selector) -> Bool {
    base.admits(selector.base) && kinds.contains(selector.kind) && slots.admits(selector.slots)
  }
  native Self.parse(_ text: String) -> Result<SelectorPattern, SelectorSyntaxError>

  const Self.exactly(_ selector: Selector) -> SelectorPattern {
    SelectorPattern(BasePattern::Exact(selector.base), kinds: (selector.kind,),
                    slots: SlotPattern::Exact(selector.slots))
  }
  const Self.setters -> SelectorPattern {
    SelectorPattern(BasePattern::Any, kinds: (SelectorKind::Setter,), slots: SlotPattern::Any)
  }
  const Self.subscriptSetters -> SelectorPattern {
    SelectorPattern(BasePattern::Any, kinds: (SelectorKind::SubscriptSet,), slots: SlotPattern::Any)
  }
  const Self.everything -> SelectorPattern {
    SelectorPattern(BasePattern::Any,
      kinds: (SelectorKind::Getter, SelectorKind::Setter, SelectorKind::Method,
              SelectorKind::SubscriptGet, SelectorKind::SubscriptSet),
      slots: SlotPattern::Any)
  }
}
```

## Rules

- **SEL-EXACT-NO-REST.** A `Selector` always denotes one exact operation.
  `*`, `**` and `***` never occur in `Selector.slots`; they belong to
  declaration parameter shape and `DispatchRoute::RestMethod`.
- **SEL-PATTERN-EXACT-DOMAIN.** `SelectorPattern` is a predicate over exact
  selectors. Its `...` gap does not mean that the matched declaration has a
  rest parameter, and rest declarations are matched only through the exact
  selectors they accept.
- **SEL-REST-DECL-ROUTE.** A rest-capable named Method has one symbolic
  declaration route rather than an unbounded set of installed exact selectors.
  `DispatchRoute.accepts` is structural and never inspects runtime value types.
- **SEL-RUNTIME-UNCHANGED.** Method dictionaries and inline caches still key
  on interned symbols. A `Selector` value is decoded only when reflected.
  `telos-common::Selector` stays the single encoder, and
  `encode ∘ decode = id`.
- **SEL-SYMBOL-CANONICAL.** `selector.symbol` is exactly that canonical
  encoded dictionary symbol; decoding it yields the same exact selector.
- **SEL-BASE-NAME.** `baseName` returns the named base without conflating
  subscript selectors with a fabricated Symbol.
- **SEL-DERIVED-EQ.** Equality and hashing are derived from `data`. The native
  `==(_ other: Dynamic)` and `hash` are removed.
- **SEL-STATIC.** `Selector` and `SelectorPattern` are structural static data.
  They can be static parameters (`<Sel: Selector>`, `<P: SelectorPattern>`),
  and `const` members such as `matches` can run at the type level.
- **SEL-SINGLETON.** A selector literal in type position, as in
  `Responds<#render(_, debug)>`, elaborates to the singleton type of that
  static value. Inside a body, a static parameter `Sel` is a value of type
  `Selector`. In a type, it is the singleton.
- **SEL-BASE-EXACT.** A pattern matches a base name exactly or not at all:
  `render...` covers every kind of the base `render`. There are no name-prefix
  patterns, so `test...` doesn't match `testParser`. Selecting members by
  naming convention uses an attribute instead ([methods.md](methods.md)).
- **SEL-LITERAL-LIFT.** An exact selector literal used where a
  `SelectorPattern` is expected elaborates to `SelectorPattern.exactly(sel)`.
  This happens statically, as a type-level singleton, as well as for values.
  So `Shape >> #render(_)` and `Pick<S, #render(_)>` need no explicit
  conversion. A literal's type at other sites follows the Symbol rules in
  [conversions.md](conversions.md).
- **SEL-MATCH-REFINES.** `match Sel { #render(_, debug) => … }` adds the
  equation `Sel == #render(_, debug)` in that arm. Projections that mention
  `Sel` reduce under it.
- **SEL-GETTER-LITERAL.** `#move` denotes the getter `move`. It doesn't identify a
  family. `#move...` is the whole family for the base.
- **SEL-ACCESSOR-LITERAL.** `#name=` is a pattern admitting the getter and the setter of
  `name`, matching `&object.name=`. `#[...]=` is likewise a subscript accessor pattern.
- **SEL-SETTER-FORMS.** After `name=`, the only legal continuation is `(_)`, which gives
  the exact setter. Anything else ends the accessor pattern, so `#name=...` is not a form.
- **SEL-ACCESSOR-SPLIT.** In a type-argument list, `=>` and `=>>` after a selector split
  into `=` and the closing brackets, so `Pick<S, #name=>` parses. Elsewhere the token stays
  whole, so a match arm `#name=> x` is the getter pattern and an arrow. An accessor pattern
  in an arm needs a space.

## Implementation

These land with step 4.

| Location | Work |
|---|---|
| `telos-ast/src/parser.rs:10965-10980` | Remove `#name=...`, and accept `#name=` as `NamedAccessors`, sharing the `&object.name=` path. |
| `telos-ast/src/parser.rs:10876` | Accept `#[...]=`, as the reference path does. |
| `telos-ast/src/parser.rs:630` | SEL-ACCESSOR-SPLIT, next to the existing `>>` and `>=` splits. |
| `telos-common/src/selector.rs:340-345` | Remove the `{name}=...` encoding. |
| `telos-ast/tests/lexer.rs:462`, `telos-ast/tests/family_selector_syntax.rs:380`, lexer snapshot | Drop `#name=...`. |
| `telos-ast/src/ast.rs:3362` | Correct the stale comment that says `#move` identifies a family. |

## Proposed amendments if adopted

| Target | Change |
|---|---|
| `docs/specs/callables/selectors.md:747-790` | State SEL-GETTER-LITERAL and SEL-ACCESSOR-LITERAL for `#` literals, which the parser rejects today. |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| The lexer emits one token for `=>` and one for `=>>` in type lists, as SEL-ACCESSOR-SPLIT assumes. | `telos-ast/src/lexer.rs`, `telos-ast/src/parser.rs:630` |
| `text.strip_suffix('=')` also matches operator text such as `<=` in `SelectorPattern.parse`. | `telos-common/src/selector.rs:510` |

---

## sums-and-variants.md

# Sums and variants

Status: ratified within the future proposal, revised 2026-11-07. Extends
[class-tower.md](class-tower.md). Proposes related changes to
[reified-types.md](reified-types.md), [selectors.md](selectors.md),
[surfaces.md](surfaces.md) and TDR-0080 §13 if adopted.

Product and Sum classify structural shape. `SumData` supplies the
universal instance-side operation shared by sum values, the `Sum` conformance
supplies family reflection, and `Variant` carries exact-variant metadata.
Nothing reflective is generated on a sum or variant class.

## Traits

```telos
trait Product {
  type Kind: ProductKind
}

/// A declaration-defined closed family of variants.
///
/// Compiler-derived for sum roots only. The provided class-side member reads
/// canonical sum metadata and remains viewer-relative.
trait Sum {
  final const native Self.variants(
    viewedFrom viewer: Module
  ) -> VariantSetDescriptor
}
```

- **SUM-SEALED.** `Product` and `Sum` are both compiler-derived sealed
  classification traits. They do not unconditionally expose structural payload
  shape (AUTH-STRUCTURAL-CLASSIFICATION, AUTH-STATIC-SHAPE-PUBLIC,
  [reflection-authority.md](reflection-authority.md)).
- **SUM-DISJOINT.** `Sum` holds for sum roots only. `Product` holds for product
  declarations and every exact variant. No type has both, and conformance doesn't
  flow between a variant and its root: `Option<Int>::Some |= Product` and
  `Option<Int> |= Sum`, but neither opposite pair.
- **SUM-ROOT-CLASS.** `S |= Sum` holds exactly when the direct superclass of `S`'s
  class is `SumData`. Both facts come from one declaration, so they can't drift apart.
- **SUM-CONFORMANCE-EXACT.** Trait conformance does not follow nominal inheritance.
  A variant is a subclass of its sum root but does not thereby conform to `Sum`.
  Root membership and trait evidence remain separate facts.
- **SUM-VARIANTS.** `Self.variants(viewedFrom:)` is provided by the sealed
  `Sum` trait and is available only through conformance of the sum root. It is not
  an inherent class-side member copied into the root, and variant metaclasses do not
  acquire it merely by inheriting from the root's metaclass.
- **PRODUCT-STATIC.** `Product` gains no runtime members, so a variant's
  conformance costs nothing at runtime.
- **SUM-GLOBAL-CONFORMANCE.** `Product` and `Sum` conformance is global and
  compiler-derived. Visibility affects shape observation, not conformance.
- **VARIANT-PRIVACY.** A caller may know a value belongs to a sum without
  authority to enumerate private variants or inspect private payload fields.
  Reflection cannot bypass source visibility or exhaustiveness rules.

## `SumData`

```telos
native primitive class SumData is Data {
  /// This value's exact variant. Total.
  final const native variant -> Variant
}
```

- **SUMDATA-ENTRY.** `variant` is the one sum-specific instance member supplied
  by the common base class. `x: SumData` is the runtime type for "some sum
  value", and `x.variant` is total.
- **SUMDATA-NOT-SUM.** `SumData !|= Sum`. The base class ranges over unrelated
  sum families and has no single closed variant set of its own.
- **SUMDATA-RESERVED.** By FIN-NO-REDEFINE, a sum can't declare a variant component
  or member named `variant`. The sealed `Sum` default supplies the class-side
  `variants` selector for sum roots. Products aren't affected.
- **VARIANT-NO-GEN.** The compiler generates no reflective method per sum or per
  variant. `SumData#variant` and the `Sum` default read the variant tables the VM
  already registers.

## `Variant`

```telos
/// One variant of one exact sum type. Interned (REFL-INTERNED).
intrinsic data Variant private(
  owner: TypeDescriptor,
  selector: Selector,
)

impl Variant {
  /// Authority-filtered metadata, including selector, owner, index and payload shape.
  const native metadata(viewedFrom viewer: Module) -> VariantDescriptor
}
```

For `Shape::Rect(width: 2.0, height: 3.0)` in
`data Shape { Circle(radius: Float)  Rect(width: Float, height: Float) }`:

| Expression | Result |
|---|---|
| `x.variant.metadata(viewedFrom: here).selector` | `#Rect(width, height)` |
| `x.variant.metadata(viewedFrom: here).index` | `1` |
| `x.variant.metadata(viewedFrom: here).shape` | the visible payload shape |
| `Shape.variants(viewedFrom: here)` | variants visible to this viewer, in declaration order |

- **VARIANT-ID.** A `Variant`'s identity is `(owner, selector)`, matching
  `VariantId`. Selectors are unique within an owner, while base names are not.
  Every other member is derived from this pair.
- **VARIANT-INDEX.** `index` is the zero-based declaration position. It isn't a
  discriminant, ABI value, or wire id. Reordering declarations changes it
  without changing identity, so persisted data stores the selector.
- **VARIANT-OWNER.** Variant identity records the exact root, so
  `Some(1).variant != Some("a").variant`. Identity remains stable while its
  metadata is projected for a viewer.
- **SUM-COHERENT.** A viewer's variant and shape metadata agree with its
  descriptor projection. A private variant may be absent from a weaker
  viewer's projected set without changing global `S |= Sum` conformance.

## Variant classes

- **VARIANT-CLASS.** Each variant has one class: a leaf, directly under its root,
  named like `Option::Some`, and shared by all applications (TDR-0080 §9).
- **VARIANT-METACLASS.** Each variant class has an ordinary metaclass, so the
  parallel rule holds without exception and `x.class` reaches the root's class-side
  methods.

## What isn't derived

| Candidate | Ruling |
|---|---|
| Flat `name`, `index`, `selector` on values | Rejected: they collide with payload components |
| `isCircle`-style predicates per variant | Rejected: `is` and `match` already do this |
| `copy`, `clone` | Rejected: VALUE-NO-COPY |
| `Self.values` for all-nullary sums | Deferred: likely a library operation over `Enum + Bounded`, not a `Sum` member |
| `Enum` for all-nullary sums | Explicit only: write `deriving Enum`; automatic conformance is never inferred from sum shape |
| Ordering | Not derived from sum declaration order; `Ord` remains independent |
| `successor`, `predecessor` | Owned by `Enum`, not `Sum` |
| Unfiltered runtime payload access | Rejected: structural observation is authority-sensitive |

## Vocabulary

- **VARIANT-WORD.** The surface and specs say `variant`, never `case`. Declaration
  syntax doesn't change.

| Earlier wording | Current proposal wording |
|---|---|
| exact case type | exact variant type |
| case-only behavior | variant-only behavior |
| case behavior class | variant class |
| closed-case contract | closed-variant contract |

This table records legacy vocabulary only; active proposal rules use the right
column.

Rust internals such as `ExactCase`, `AdtCaseObject`, `CaseDiscriminant` and
`AlgebraicCasePayloadKind` follow in a separate mechanical commit.

## Proposed amendments if adopted

- **`reified-types.md`.** The descriptor uses
  `Variant(_ sum: TypeDescriptor, _ selector: Selector)`, since a base name
  can't distinguish `Rect(_)` from `Rect(_, _)` (already ratified by BW-094).
- **`reflection-authority.md`.** Product/sum classification stays global;
  private shape and variant metadata are viewer-filtered.
- **`selectors.md`.** `Selector` gains `const symbol -> Symbol` and
  `const baseName -> Symbol`.
- **`surfaces.md`.** Use `exact variant D::V` for exact variant types.
- **`docs/specs/structural-sums.md`.**
  - §2 adopts the `Variant` above.
  - §3's family example uses distinct selectors, `Number(_)` and `Number(_, _)`,
    because parameter types don't create overloads.
  - §6 reads `variant.name` instead of matching positional components.
- **`docs/specs/objects/enums.md`.** Closed-sum runtime semantics adopt the
  `SumData` base and `variant` vocabulary. `Enum` remains an ordinary core trait
  name, not a declaration keyword or a second algebraic declaration category.
  A nullary sum opts into enumeration with trailing `deriving Enum`; the derived
  coordinate uses applicable variants in declaration order.
- **TDR-0080 §13.** Adopts the vocabulary above.

## Implementation

- `telos-core/src/vm/adt.rs:103-104`: sum roots take `SumData` as their parent.
- `telos-core/src/vm/adt.rs:85`: variant classes get an ordinary metaclass.
- `packages/universe/src/reflection/structural.telos`: declare `SumData`, move family enumeration to the sealed `Sum` default, and update `Variant`.
- `telos-semantic/src/structural_reflection.rs:432`: build `(owner, selector)`, and
  add member projections for the derived attributes.
- Confirm that `EnumVariantDuplicate`
  (`telos-semantic/src/checker/algebraic_declaration.rs:345`) rejects equal
  selectors.
- Add `deriving Enum` validation/lowering for sum declarations: reject any declared
  payload variant; for each exact application, map applicable nullary variants densely
  in declaration order without reusing `Variant.index`.

## Open

- **`owner`'s type.** `TypeDescriptor` at runtime and `Type` statically must be
  one thing, or convert totally. Probe 06 decides.
- **Record-shaped variant selectors.** VARIANT-ID needs each to be well-defined and
  unique, including under label reordering.
- **Public structural capability spelling.** The exact API for statically
  exposing globally public product/sum shape remains open; it cannot expose
  private structure through an unconditional associated type.
- **ENUM-DERIVING-EXPLICIT.** A sum receives `Enum` conformance only when its
  declaration explicitly writes `deriving Enum`; nullary shape alone never implies it.
- **ENUM-DERIVING-NULLARY.** `deriving Enum` is well-formed on a sum only when every
  declared variant is nullary. A payload-bearing variant rejects the derivation even if
  it is impossible for some particular type application.
- **ENUM-DERIVING-APPLICABLE.** For an exact applied sum, the derived enumeration
  consists of that application's applicable variants in source declaration order,
  densely reindexed from zero. GADT-inapplicable variants are skipped.
- **ENUM-DERIVING-INDEX.** `Enum.ordinal` is the dense coordinate above and is never
  defined to be `Variant.index`. The latter remains the source-definition position,
  so gaps caused by inapplicable variants do not leak into the enumeration.
- **ENUM-DERIVING-AUTHORITY.** Writing `deriving Enum` intentionally exports the
  ability to construct/enumerate values through the `Enum` API, including values of
  otherwise non-public nullary variants. It does not expose their selectors, names,
  `Variant` metadata or payload reflection; those remain viewer-relative.

Future tests should verify that `Rational |= Product` remains true outside its
owner while private `ProductShape` is unavailable there, and that public
variant enumeration and payload shape vary by viewer without changing global
`Sum` conformance.

---

## surfaces.md

# Surfaces and protocols

Status: ratified within the future proposal, revised 2026-11-07 (G2, layers L0,
L2 and L3). Adapts `considering/proposal-4.md` §3 and §5, with these changes:
- generic routes and `Accepts<Sel, G>`;
- sound subtyping for optional entries;
- conditional members;
- agreement between runtime and static surfaces, given
  [reified-types.md](reified-types.md).

A type's behavior is called its **surface**. A surface contains a finite
exact-selector row plus symbolic rest-capable Method clauses. The exact row
uses the same row machinery as records; rest clauses are kept symbolically and
are never expanded into an unbounded set of selectors. A send is typed from
its exact selector in the same exact-before-rest phase order dispatch uses.

## L0: kind and type form

```telos
intrinsic data Kind {
  Type
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
  Row(_ field: Type)                // FieldKey-keyed rows (records)
  SelectorRow(_ route: Type)        // Selector-keyed rows (surfaces); entries are callable types
  Bound(_ level: Int)
}
```

- **SURF-KIND.** `SelectorRow` is a separate kind, not a sub-kind of `Row`
  (`DOM-NO-SUBKIND`). The row algebra is shared:
  - the implementation makes the row generic over its key (`RowData<K>`);
  - the record-row laws hold for any key domain;
  - one extra law applies to selector rows: every entry is a callable type.
- Protocol forms are represented as `TypeData::Surface(SurfaceRowId)`.
  The interned surface representation includes both the exact row and its
  normalized symbolic rest clauses.

### Symbolic rest clauses

- **SURF-REST-SYMBOLIC.** A rest-capable Method contributes one symbolic
  `DispatchRoute::RestMethod(base, shape)` clause, not one entry per accepted
  arity/label sequence.
- **SURF-REST-EXACT-DOMAIN.** Call sites, selector patterns, messages and call
  keys still range over exact `Selector` values. Resolving a rest clause for
  exact `Sel` synthesizes the callable route at `Sel`'s exact argument
  shape before generic/arm selection continues.
- **SURF-REST-OPERATORS.** `Pick`, `Omit`, `Merge`, `Override`,
  `Optional`, `Exact`, `MapResults` and `MapArguments` preserve symbolic
  rest acceptance exactly. Implementations may normalize a clause together
  with a selector-pattern filter; they must not enumerate accepted selectors.
- **SURF-REST-ORDER.** Runtime/reflection descriptors retain effective rest
  clauses in dispatch precedence order. Exact selector lookup across the full
  eligible hierarchy completes before any rest clause is considered.

## L2: call shapes

```telos
/// Compiler-derived for every monomorphic callable type, rest-capable ones included.
intrinsic trait CallShape {
  type Arguments: CompletePack<Type>     // both lanes; the setter value is the last positional
  type Result
}
```

| Selector kind | Route | `Arguments` |
|---|---|---|
| Getter `name` | `() -> String` | `Pack<>` |
| Setter `name=(_)` | `(String) -> Unit` | `Pack<String>` |
| Method `render(_, debug)` | `(Document, debug: Bool) -> Image` | `Pack<Document, debug: Bool>` |
| SubscriptGet `[_]` | `(Int) -> T` | `Pack<Int>` |
| SubscriptSet `[_]=(_)` | `(Int, T) -> Unit` | `Pack<Int, T>` |
| Rest-capable `sum(*)` | `(*Int) -> Int` | `Pack<*: Int>` |
| Generic `map<U>(_)` | `<U>((T) -> U) -> List<U>` | polymorphic, so it doesn't conform to `CallShape`. Instantiate it with `Accepts`. |

- **PACK-SUB.** Packs are immutable, so pack subtyping is covariant:
  - `P <: Q` when both have the same slots and labels in the same order, and
    each component of `P` is a subtype of the matching component of `Q`;
  - every complete pack is a subtype of `Pack<***: Any>`.

  `AnyMessage` depends on this rule ([typed-dispatch.md](typed-dispatch.md)).

## Protocols

```telos
protocol Renderer {
  render(_ doc: Document, debug: Bool) -> Image
  const name -> String
}

protocol MaybeFlush { flush()? -> Unit }                 // optional entry

let sink: protocol { flush() -> Unit } = …               // anonymous protocol type

logged<**R>(_ x: protocol { name -> String, **R })       // captured surface row variable
  -> protocol { name -> String, **R }

exact protocol Pair { first -> Int; second -> Int }      // closed tail

protocol Mapper<T> { map<U>(_ f: (T) -> U) -> List<U> }  // generic routes allowed
```

- **PROT-OPEN.** Protocols are open by default: a lower bound on behavior.
  `exact protocol` and `Exact<_>` close the tail.
- **PROT-STRUCTURAL-EQ.** `protocol P { … }` is a transparent alias of a
  surface row. Equal rows are the same type.
- **PROT-REGULAR.** A recursive protocol must have finitely many distinct unfoldings, checked at
  declaration. `protocol Tree { children -> List<Tree> }` is regular.
  `protocol P<T> { wrap -> P<List<T>> }` is rejected, since its expansion is an infinite set
  of distinct types.
- **PROT-COINDUCTIVE.** Recursive surfaces compare coinductively: a pair reached again while
  being compared is assumed to hold, not refuted. Recursive rows intern as a minimized cyclic
  graph, so equal rows stay one type (PROT-STRUCTURAL-EQ, REIFY-INTERNED).
- **PROT-NOT-CONFORMANCE.** A protocol relates to other types only through
  `<:`, never through `|=`. Trait conformance stays nominal and explicit.
- **PROT-NO-FINAL.** Protocols can't mark entries `final`.
- **PROT-ANY-BASE.** Every protocol surface has the same implicit routed
  universal base declared by `Any`. Source protocol syntax omits these entries;
  `exact protocol` closes only the extension tail beyond the base. Structural
  row equality/subtyping and row operators preserve the base automatically.
  Bodyless `is` and `===` remain outside rows (FIN-INTRINSIC-ABSENT).
  Attenuation cannot remove the universal base, but universal operations cannot
  manufacture call keys for omitted extension entries.

## L3: surfaces

```telos
/// Compiler-derived for every behavior-bearing type. No user conformances.
intrinsic trait Behavioral {
  /// Selector-keyed row of this type's members, as seen from the evaluating module.
  type Surface |= Protocol
  /// Associated (`::`) callable surface: constructors, cases and associated
  /// singleton getters. It is not dot-dispatch on the owner object.
  type Associated |= Protocol
}

/// Compiler-derived for protocol forms. These type members are the row
/// primitives; every other surface operator is an alias over them.
intrinsic trait Protocol {
  /// Exact lookup (mirrors `respondsTo`).
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  /// Exact lookup first, then rest-compatible lookup (mirrors `understands`).
  intrinsic type Resolve<Sel: Selector>: FieldLookup
  intrinsic type Pick<P: SelectorPattern>: Type
  intrinsic type Omit<P: SelectorPattern>: Type
  /// Union; an entry present in both with non-equivalent routes is a static error.
  intrinsic type Merge<Other>: Type where Other |= Protocol
  /// Union; `Other` wins on shared keys.
  intrinsic type Override<Other>: Type where Other |= Protocol
  intrinsic type Optional<P: SelectorPattern>: Type
  intrinsic type AllOptional: Type
  intrinsic type Exact: Type
  /// Rebuild each interceptable extension route with F applied to its result or arguments,
  /// under any generic binder. The implicit Any base, final and sacred entries keep their
  /// routes (SURF-MAP-SKIPS).
  intrinsic type MapResults<F: Type -> Type>: Type
  intrinsic type MapArguments<F: Type -> Type>: Type
}
```

- **SURF-NEVER-NOT-BEHAVIORAL.** `Never` does not derive `Behavioral` and has
  no `Surface`/`Associated` projection. Bottom subtyping is decided by
  NEVER-BOTTOM-FIRST before surface decomposition; it never fabricates members.

What `T::Surface` projects for each kind of type:

| Subject | `T::Surface` | Tail |
|---|---|---|
| `data D<A…>` | component getters, plus `impl` members whose `where` clauses hold at `A…` | closed |
| non-inheritable `class C<A…>` | instance methods through the hierarchy, conditional members as for `data`, plus `forward` stubs | closed |
| inheritable `class C<A…>` | same | open |
| exact variant `D::V` | as for `D` | closed |
| `trait Tr`, `any Tr` | requirements plus provided members, including elaborated supertraits | open |
| `Meta<C>` | class-side methods, through the metaclass hierarchy | open; closed if `C` is non-inheritable |
| module | its export table | closed |
| protocol form | itself | as declared |

- **SURF-CONDITIONAL.** For an applied type, the surface includes exactly
  conditional entries whose advertised contracts are certified for every admissible exact receiver subtype (COND-UNIFORM-CONTRACT).
  `List<Int>::Surface` has `sum` when `Int |= Add + Zero`; `List<String>::Surface`
  doesn't have it.
  - Only impls visible to the viewing module contribute to a *static* surface. That narrows
    what a viewer can prove and nothing else (VIEW-ACCESS-ONLY).
  - Coherence guarantees at most one contributing impl per arm pack
    (ROUTE-COHERENT, [route-sets.md](route-sets.md)), so the surface has a
    single answer.
- **SURF-ACCESS-RELATIVE.** A surface is computed relative to the viewing
  module. Inaccessible members are absent, never present-but-failing.
- **SURF-REIFIED-AGREES.** For the same semantic/world snapshot, ground `T` and authorized viewer `m`, static `T::Surface` and runtime surface reflection for `m` return the same certified accessible entries. A ground type need not denote one exact runtime specialization.
- **COND-UNIFORM-CONTRACT.** Static availability of a conditional route contract requires canonical proof that every admissible exact receiver `S <: T` has an effective entry satisfying that contract in the relevant world, including argument coverage, results, access and generic bounds. A uniform fallback may establish coverage. Unknown is not proof: omit the uncertified entry or reject the call. The proof must cover future admissible specializations, not only loaded ones. An inhabited `Option<Never>` participates; it is not the class-side `Never` exception.
- **COND-EXACT-RECEIVER / COND-VIEW-NOT-SELECTION.** The exact receiver specialization and captured world determine executable behavior. Viewer-relative proof and reflection do not select runtime arms. Class identity locates candidates; it does not establish conditional applicability.
- **COND-ONE-AUTHORITY / COND-PROVEN-CARRIES-EVIDENCE.** Static proof, lowering, runtime guard recipes and reflection derive from canonical conditional-domain and conformance products. A proven send carries its certified contract and dependencies, not an instruction to call a fixed impl. The runtime does not rerun source proof search.
- **COND-DYNAMIC-GUARD / COND-GUARD-BEFORE-ROUTE.** Runtime-safe, deterministic guard recipes execute no arbitrary user code and filter candidates for the exact ground receiver before generic inference and arm selection. Reject forms whose required guard cannot be represented safely.
- **COND-ABSENT-IS-MISS / COND-CACHE-EXACT.** An absent contribution allows inherited or unconditional fallback; if none remains, the result is a terminal selector miss. An existing entry with no admitting arm yields `TypeError`. Cache applicability by world, exact receiver type and selector.

### Viewers

The subtype relation reads a surface, and a surface is relative to a viewer. This section
fixes which viewer each use takes, so that one question has one answer.

- **VIEW-ACCESS-ONLY.** The viewer decides *access* and nothing else. Impl visibility narrows
  static proof only. Runtime tests (`is`, entry checks, arm selection) see the linked world,
  as ROUTE-GLOBAL-ARMS says of arms. So the viewer affects the answer only through
  non-public entries.
- **VIEW-EVALUATED.** A `Surface(…)` descriptor is an already-evaluated row. Comparing two of
  them reads only their entries, and takes no viewer.
- **VIEW-KEY.** The viewer is a semantic input to `<:` only when the
  comparison may observe non-public entries. It collapses to `Public` when
  every reached type is public-only. An implementation may memoize
  `(A, B, V)` under REIFY-RELATION-CACHE; if effective behavior is consulted,
  the cache is additionally scoped/guarded by the captured DispatchWorld
  (REIFY-RELATION-WORLD). Do not shortcut with "true under `Public` implies
  true under every viewer": optional and exact entries are not monotone as
  more entries become visible.
- **VIEW-FLUSH.** Loading/reloading does not require a semantic global cache
  flush. Publication of a new DispatchWorld makes prior behavior-sensitive
  entries ineligible unless their key/guard proves them world-independent.
  Eviction or retention changes only cost.
- **VIEW-SITES.** Each use of the relation names its viewer:

  | Site | Viewer |
  |---|---|
  | `x is P`, `match`, `on(…)` | the module containing the expression |
  | Dynamic entry check, arm selection | the route's or arm's declaring module (ROUTE-VIEWER) |
  | Result check against `R` | the sending module |
  | `T::Surface` in generic code | the module whose text spells it, so instantiating elsewhere reveals nothing new |
  | `Proxy.of`, `Proxy.transforming` | the call site's module, passed by the compiler |
  | `TypeDescriptor#<:(_ other)` | `Public` |
  | `isSubtype(of:, viewedFrom:)` | the named viewer, under REFL-VIEWER authority |
- **SURF-OPS-CLOSED.** Every row operator returns a protocol form, so
  operators chain: `S::Surface::Pick<P>::Omit<Q>`.
- **SURF-PICK-EXACT-CLOSED.** If `S::Surface::Resolve<sel>` is known
  `Required(route)`, then `Pick<S, SelectorPattern.exactly(sel)>` is the
  closed one-entry fragment `{ sel: route }`, even when `S::Surface` is
  open and even when the route is supplied by a rest declaration.
  - The fragment contains the route resolved at `sel`'s exact shape, not the
    symbolic rest clause.
  - If resolution of `sel` is not known, the term stays stuck
    (SURF-ASSUMED).
  - FAM-UNBOUND-AS-FUNCTION and equality with exact protocols depend on this
    law.
- **SURF-ENTRY-FINAL.** A surface entry projected from a final member carries
  a `final` flag, which is part of the row.
  - A final entry is a subtype of the same entry without the flag, so a
    nominal surface is still a subtype of a protocol that requires that entry.
  - `Pick` and `Omit` preserve the flag.
  - Protocol forms can't declare the flag (PROT-NO-FINAL).
  - Bodyless `final intrinsic` members project no entry (FIN-INTRINSIC-ABSENT,
    [final-members.md](final-members.md)). `Behavior#>>` has a runtime route, so it projects
    an ordinary final entry (FIN-INTRINSIC-NATIVE).
- **SURF-SACRED.** Whether an entry is sacred (non-routable) is decided by its
  selector alone, so sacred entries need no flag.
- **SURF-MAP-SKIPS.** `MapResults` and `MapArguments` rebuild only extension
  entries that are neither final nor sacred. The implicit `Any` base and all
  final/sacred entries keep their routes.

## Subtyping

- **SURF-WIDTH-SUB.** `P <: Q` when all of these hold:
  - every required exact entry `sel` of `Q` resolves in `P`, with a
    route that is a subtype of `Q`'s route;
  - every symbolic rest requirement of `Q` is covered by `P` over its
    accepted exact-selector set, with compatible routes at every covered
    selector shape;
  - if `Q` is exact, `P` admits no selectors beyond `Q` and is exact
    itself.
  Rest coverage is structural; runtime argument values/types never choose it.
- **SURF-ROUTE-VARIANCE.** Routes compare by callable subtyping: parameters
  contravariant, results covariant. Generic routes compare under alpha-renamed
  binders with *equivalent* bounds (ROUTE-EQUAL-BOUNDS). Route sets compare by ROUTE-SUB
  ([route-sets.md](route-sets.md)).
- **ROUTE-EQUAL-BOUNDS.** Two generic routes are comparable only when their binders have
  equal arity and equivalent bounds, position by position, after alpha-renaming. Contravariant
  bounds would be the full F<: rule for bounded quantifiers, which is undecidable. This is the
  kernel rule, and the checker already takes it (`telos-semantic/src/checker/declaration.rs`
  aligns binders and requires the same normalized constraints). The cost is that an override
  can't widen a generic bound.
- **SURF-OPTIONAL-SOUND.** An optional entry `sel?` in `Q` is satisfied when
  either:
  - `P` has `sel`, required or optional, with a route that is a subtype; or
  - `P` is exact and lacks `sel`.

  An open `P` that lacks `sel` does *not* satisfy it, because its hidden tail
  might provide `sel` at an incompatible route.

## Membership as conformance

```telos
/// Compiler-derived: holds when `S::Surface::Lookup<Sel>` is `Required(R)`; then Route == R.
/// R may be polymorphic.
intrinsic trait Responds<Sel: Selector> { type Route }

/// Compiler-derived: holds when `S::Surface::Resolve<Sel>` is `Required(R)`, rest-capable
/// entries included; Route is R at Sel's shape.
intrinsic trait Understands<Sel: Selector> { type Route }

/// Compiler-derived: S |= Understands<Sel>, and G instantiates that route
/// (G's arity matches the route's generic parameters and each argument meets its bound).
/// Route is the instantiated callable type: monomorphic for one arm, an intersection
/// for a route set, and it conforms to CallShape only for one arm (ROUTE-ACCEPTS).
/// For a monomorphic route, G is the empty pack.
intrinsic trait Accepts<Sel: Selector, G: PositionalPack<Type>> {
  type Route
}

/// Compiler-derived: S's route set for Sel at G covers pack A (ROUTE-COVER). Route has
/// Arguments == A and Result == the ROUTE-RESULT type.
intrinsic trait Applies<Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>> {
  type Route |= CallShape
}
```

- `()` is the empty type pack. `S |= Accepts<Sel, ()>` holds exactly when
  `S |= Understands<Sel>` and the route is monomorphic.
- **SURF-DERIVED-ONLY.** Derivation is the only evidence for these traits. No
  user `impl`s exist.
- **SURF-ASSUMED.** When `S` is a type parameter, the conformance must be
  assumed in a `where` clause. When a protocol's open row variable leaves the
  lookup undetermined, the conformance is stuck until that variable is
  resolved.

## Call keys

A *call key* bundles one instantiated route of `S` (an **exact** selector
together with its type arguments) into a single type. A rest-backed call key
still carries the exact selector the caller sent; declaration rest shape is
not encoded in `Sel`. Handlers that range over every route
of a surface then need one type parameter instead of two.

```telos
/// Opaque key type: the route of `S` for selector `Sel` at type arguments `G` and pack `A`.
/// Well-formed only when S |= Applies<Sel, G, A>.
intrinsic type CallKey<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>

/// Compiler-derived: C |= Call<S> holds exactly for the key types CallKey<S, Sel, G, A>.
intrinsic trait Call<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Pack: CompletePack<Type>          // A
  type Arguments: CompletePack<Type>     // == Pack
  type Result                            // = ResultFor<S, Sel, Generics, Pack>
}

/// Compiler-derived refinement: keys that may reach the handler; exact target finality can bypass it.
/// These are the only keys a proxy stub passes to a handler.
intrinsic trait Intercepted<S> |= Call<S> {}

/// The corresponding route, keyed against another surface (used by transformers).
/// Follows arm correspondence on mapped surfaces (ROUTE-REKEY); otherwise it is
/// CallKey<T, C::Sel, C::Generics, C::Pack>.
intrinsic type Rekey<C, T>
```

- **SURF-MAP-REKEY.** For `C |= Intercepted<S>`, these equations hold:

  ```text
  Rekey<C, MapResults<S, F>>::Result      == F<C::Result>
  Rekey<C, MapResults<S, F>>::Arguments   == C::Arguments
  Rekey<C, MapArguments<S, F>>::Result    == C::Result
  Rekey<C, MapArguments<S, F>>::Arguments == C::Arguments with F applied to each slot
  ```

  They are what let a transformer's body type-check while `C` is still
  abstract. They hold only for `Intercepted` keys, because SURF-MAP-SKIPS
  leaves every other entry unmapped.

- **CALL-SELECTOR-EXACT.** `CallKey::Sel` is always the exact operation
  selector. Rest resolution may choose a rest declaration, but never rewrites
  `Sel` to a declaration marker.
- **CALL-KEY-UNIQUE.** Each `(S, Sel, G, A)` with `S |= Applies<Sel, G, A>` has
  exactly one key type, and every key type comes from such a tuple.
- **CALL-MATCH-REFINES.** In an arm of `match C::Sel { #render(_, debug) => … }`
  the checker adds the equation `C::Sel == #render(_, debug)`.
  If that selector has one arm, it also fixes `C::Pack`, and if that arm is
  monomorphic, `C::Generics == ()`. Then `C::Arguments` and `C::Result` reduce to
  the route's types. A multi-arm selector refines further with `match C::Arguments`
  (ROUTE-KEY-MATCH).
- Users rarely name keys. They're inferred at typed `perform` sites and
  supplied by proxy stubs.

## Alias library

All of these are transparent aliases.

```telos
type SurfaceOf<T> = T::Surface

type RouteOf<S, Sel: Selector>  = <S as Responds<Sel>>::Route
type ArgsOf<S, Sel: Selector>   = <S as Accepts<Sel, ()>>::Route::Arguments   // monomorphic routes
type ResultOf<S, Sel: Selector> = <S as Accepts<Sel, ()>>::Route::Result

type RouteAt<S, Sel: Selector, G: PositionalPack<Type>>  = <S as Accepts<Sel, G>>::Route
type ArgsAt<S, Sel: Selector, G: PositionalPack<Type>>   = RouteAt<S, Sel, G>::Arguments
type ResultAt<S, Sel: Selector, G: PositionalPack<Type>> = RouteAt<S, Sel, G>::Result

type RouteFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = <S as Applies<Sel, G, A>>::Route
type ResultFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = RouteFor<S, Sel, G, A>::Result

type Pick<S, P: SelectorPattern>     = S::Surface::Pick<P>
type Omit<S, P: SelectorPattern>     = S::Surface::Omit<P>
type Remove<S, Sel: Selector>        = S::Surface::Omit<SelectorPattern.exactly(Sel)>
type Merge<A, B>                     = A::Surface::Merge<B::Surface>
type Override<A, B>                  = A::Surface::Override<B::Surface>
type Optional<S, P: SelectorPattern> = S::Surface::Optional<P>
type Exact<S>                        = S::Surface::Exact

type Readonly<S> =
  S::Surface::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>

type MapResults<S, F: Type -> Type>   = S::Surface::MapResults<F>
type MapArguments<S, F: Type -> Type> = S::Surface::MapArguments<F>
type Async<S>                         = MapResults<S, Task>

type FamilyOf<S, P: SelectorPattern> = Family<Pick<S, P>>
```

## Typing a send

For `x.m(args)` with `x: T`:

1. Form selector `sel` from the call shape.
2. Find the effective entry:
   - if `T |= Responds<sel>`, use that entry;
   - otherwise, if `T |= Understands<sel>`, use the compatible rest entry;
   - otherwise the send is a compile error (DSP-UNPROVEN-REJECTED).
3. If the instantiated entry has **one arm**:
   - infer/fix `G` by the ordinary generic-call rules;
   - require `T |= Accepts<sel, G>`;
   - type the call by `RouteAt<T, sel, G>` / `ResultAt<T, sel, G>`.
4. If the entry has **two or more arms**:
   - synthesize the static argument pack `A` under ROUTE-INFER-SYNTH;
   - fix `G` from explicit type arguments or argument-side constraints and
     declared bounds only (ROUTE-G-NO-RESULT-INFER);
   - substitute that one `G` into every arm;
   - require `T |= Applies<sel, G, A>` (ROUTE-COVER);
   - type the call by `RouteFor<T, sel, G, A>`, with result
     `ResultFor<T, sel, G, A>`.
5. Check/subsume that completed result against any contextual expected type.
   The expected result never participates in multi-arm `G` inference or arm
   selection.
6. Record the fixed `G`, caller pack `A`, selector and static result bound
   in the send-site constant.

- **SURF-MULTIARM-TYPING.** `RouteAt`, `ArgsAt`, `ResultAt`, `ArgsOf`
  and `ResultOf` apply only to one-arm instantiated entries. A multi-arm
  call is typed exclusively through `Applies`, `RouteFor` and
  `ResultFor`.
- **SURF-TYPING-MATCHES-DISPATCH.** These phases match runtime dispatch:
  receiver/effective entry first, one `G` fixed, then arm selection for a
  multi-arm entry. Static context may reject a completed result but cannot
  change which arm would run.

For `f(_ x: Int) -> Int` and `f(_ x: String) -> String`, a call with an
`Int` uses the matching arm and result. A call with a statically broad
`Any` argument is accepted only when `Applies<sel, G, A>` proves route
coverage; its result is `ResultFor<T, sel, G, A>`.

Narrowing for optional entries:

```telos
if x.respondsTo(#flush()) { x.flush() }   // branch assumes T |= Responds<#flush()>
x.flush?()                                 // Option<ResultOf<…>>; ResultOf is one-arm only
```

## Invariants

| ID | Statement |
|---|---|
| PROT-ANY-BASE | every protocol row carries the same implicit routed Any base; exactness closes only the extension tail |
| SURF-NEVER-NOT-BEHAVIORAL | Never has no behavioral surface; bottom subtyping is primitive |
| SURF-KIND | selector rows are their own kind; record-row laws hold for any key domain |
| SURF-REST-SYMBOLIC | rest-capable Methods are symbolic surface clauses, never infinitely expanded exact entries |
| SURF-REST-EXACT-DOMAIN | rest resolution consumes an exact Selector and produces the route at that exact shape |
| SURF-REST-OPERATORS | surface operators preserve symbolic rest acceptance without enumeration |
| SURF-REST-ORDER | exact lookup completes before ordered rest resolution |
| CALL-SELECTOR-EXACT | call keys retain the caller's exact selector even when a rest declaration handles it |
| PACK-SUB | pack subtyping is covariant per slot; every complete pack is a subtype of `Pack<***: Any>` |
| PROT-OPEN | protocols are open unless `exact` |
| PROT-STRUCTURAL-EQ | equal rows are the same type |
| PROT-NOT-CONFORMANCE | protocols relate only through `<:` |
| SURF-CONDITIONAL | conditional surfaces contain contracts certified over admissible exact receiver subtypes |
| SURF-ACCESS-RELATIVE | surfaces are relative to the viewing module |
| SURF-REIFIED-AGREES | static and reflected surfaces agree for the same viewer and snapshot |
| VIEW-ACCESS-ONLY | a viewer decides access only; impl visibility narrows static proof |
| VIEW-EVALUATED | a `Surface(…)` descriptor compares with no viewer |
| VIEW-KEY | viewer is a semantic relation input only when non-public entries are observable; any cache is bounded and world-scoped when behavior-sensitive |
| VIEW-FLUSH | new-world publication invalidates/guards behavior-sensitive cache reuse; global flushing is not semantic |
| VIEW-SITES | every use of `<:` names its viewer |
| SURF-OPS-CLOSED | row operators return protocol forms |
| SURF-PICK-EXACT-CLOSED | `Pick` with an exact pattern over a known entry is a closed one-entry fragment |
| SURF-WIDTH-SUB | width subtyping over required entries |
| SURF-ROUTE-VARIANCE | routes compare by callable subtyping, with equivalent bounds on generic routes |
| SURF-MULTIARM-TYPING | multi-arm sends use `Applies`/`RouteFor`/`ResultFor`; `RouteAt` is for one arm |
| ROUTE-EQUAL-BOUNDS | generic routes compare under alpha-renaming with equivalent bounds, never contravariant ones |
| PROT-REGULAR | a recursive protocol has finitely many unfoldings |
| PROT-COINDUCTIVE | recursive surfaces compare coinductively and intern as minimized cyclic graphs |
| SURF-OPTIONAL-SOUND | an open subtype must have an entry to satisfy an optional one |
| SURF-ENTRY-FINAL | final entries carry a flag in the row; a final entry is a subtype of the unflagged entry |
| SURF-SACRED | sacredness is decided by the selector |
| SURF-MAP-SKIPS | `MapResults` and `MapArguments` leave final and sacred entries unchanged |
| SURF-MAP-REKEY | for `Intercepted` keys, a mapped surface's route reduces to `F` applied to the original |
| SURF-DERIVED-ONLY | `Responds`, `Understands`, `Accepts`, `Call`, `Intercepted`, `CallShape`, `Behavioral` and `Protocol` have no user impls |
| CALL-KEY-UNIQUE | one key type per `(S, Sel, G, A)` |
| CALL-MATCH-REFINES | matching on `C::Sel` refines the selector, and fixes `Pack` and `Generics` when the selector has one monomorphic arm |
| SURF-TYPING-MATCHES-DISPATCH | send typing follows dispatch phase order |

---

## type-forms.md

# Type forms

Status: ratified within the future proposal on 2026-11-06. Builds on
[class-tower.md](class-tower.md), [core-traits.md](core-traits.md) and
[reified-types.md](reified-types.md). Proposes replacing the declarations and names in
`docs/specs/typing/type-values.md` if adopted by that specification's owners.

Type forms classify type values. They are neither `data` nor classes.

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type TestOf<B: Type>
intrinsic type Meta<C: Type>
intrinsic type Never
```

`Any` is not in this list. It becomes `native primitive class Any` (TOWER-ROOT,
[class-tower.md](class-tower.md)).

## Forms

- **FORM-INTRINSIC-TYPE.** A bodyless top-level `intrinsic type` declares a nominal
  classifier. It has a declaration identity, and no components, constructor or class.
  `type X` with no body stays a compile error.
- **FORM-NOT-DATA.** A form is never declared `data`. `Object ⊓ Value = Never`, so a `data`
  declaration of `Meta<C>`, whose inhabitants are `Object`s, would have no inhabitants.
- **FORM-NOT-TOWER.** Forms are compiler-derived refinements, not tower nodes. They may cut
  across strata: `Int` as a type value is a class object, and `Int | String` is a descriptor.
  They have no superclass edges, so TOWER-NO-CROSS is unaffected.
- **FORM-TYPE-ALIAS.** `Type` is the alias above. Until `Kind` values are statically
  buildable, it is `intrinsic type Type`.
- **FORM-DATA-STAYS.** `Kind`, `Parameter`, `BinderMode` and `Boundary` stay `intrinsic data`,
  since they have real cases or components. `BoundType<L>` becomes `intrinsic type`.

The compiler derives and seals the lattice:

```text
exact(reify(C)) <: Meta<C> <: TestOf<C> <: SubtypeOf<C> <: Type <: AnyForm <: Any
Meta<C> <: Behavior
```

- **META-REFINEMENT.** `Meta<C>` holds the class objects `k` where `instances(k) <: C`. `C`
  may be any proper type, so `Meta<Error>` covers every class whose instances are `Error`. A
  metaclass covers only the case where `C` is a class.
- **META-BEHAVIOR.** `Meta<C> <: Behavior`. This states that class objects are `Object`s, and
  it supplies the class-side surface in [surfaces.md](surfaces.md).

## `Never`

```telos
intrinsic type Never
```

- **NEVER-INTRINSIC.** `Never` is a primitive of the type system. It has no class, instances
  or members, and `Never <: T` holds for every `T`.
- **NEVER-NOT-ALIAS.** `Never` isn't defined through another term.
  - `TypeDescriptor::Bottom` is a value that describes `Never`, and it arrives after `Never`
    is needed. As a singleton type it would have one inhabitant, not none.
  - An empty union has no source spelling.
  - `Object & Value` needs bottom in order to normalize.
- **NEVER-NO-IMPL.** `impl Never` and `impl Tr for Never` are compile errors.
- **NEVER-TYPE-VALUE.** In value position, `Never` is an intrinsic type value of static type
  `exact(Never) <: TestOf<Never>`, whose `admits` is always `false`.
- **NEVER-BOTTOM-FIRST.** `Never <: T` is decided by the primitive bottom law
  before nominal, protocol, surface or route decomposition. Thus
  `Never <: P` holds for every well-formed protocol `P` without constructing
  a surface for `Never`.
- **NEVER-NO-SURFACE.** `Never` is not behavior-bearing and does not derive
  `Behavioral`; `Never::Surface` and `Never::Associated` are not ordinary
  projections.
- **NEVER-NO-MEMBERS.** Bottom subtyping never derives `Responds`,
  `Understands`, `Accepts`, `Applies`, a route or a runtime member for
  `Never`.

### Vacuous trait conformance

`Never` remains illegal as a user `impl` target. The compiler may derive
vacuous conformance only when the complete elaborated trait contract needs no
type-level/class-side witness.

- **NEVER-VACUOUS-TRAIT.** `Never |= Tr` is compiler-derived exactly when
  `Tr` and every elaborated supertrait have no class-side requirement, no
  associated type requiring a binding, and no associated/static value witness.
  Instance-side requirements do not block derivation because no runtime
  `Never` value exists.
- **NEVER-VACUOUS-EVIDENCE.** This is compiler evidence, not a user impl or
  fabricated runtime method table.
- **NEVER-VACUOUS-NO-MEMBERS.** Vacuous conformance never adds entries to a
  surface or makes a runtime receiver possible.

For example, an instance-only `Hash` contract is eligible; `Zero` and
`Default` are not because they require class-side values, and a trait with an
associated `Output` binding is not eligible.

The link to reflection is a law, not a definition (REIFY-BOTTOM,
[reified-types.md](reified-types.md)).

## `TestOf` and `Narrow`

`TestOf<B>` is a type: a type value with complete runtime membership evidence, bounded by `B`.
`Narrow<B>` is a capability trait. The old names `Testable` and `TypeTest` hid that difference,
and `Testable` breaks NAME-NO-ABLE.

```telos
trait Narrow<B> {
  narrow(_ value: Any) -> Option<B>
  admits(_ value: Any) -> Bool = self.narrow(value).isSome
}

impl<B: Type> SubtypeOf<B> {
  const native asTest -> Option<TestOf<B>>
}

impl<B: Type> TestOf<B> {
  const native admits(_ value: Any) -> Bool
  const native narrow(_ value: Any) -> Option<B>
}

impl<B> Narrow<B> for TestOf<B> {}
```

| Current | Proposed |
|---|---|
| `Testable<B>` | `TestOf<B>` |
| `TypeTest<B>` | `Narrow<B>` |
| `.testable` | `.asTest` |
| TYPETEST-CAPABILITY, TYPETEST-NO-EXISTENTIAL | NARROW-TYPE-VALUE, NARROW-EXISTENTIAL |

- **TESTOF-SELECTOR.** The getter is `asTest`, not `test`. Sealed type-value selectors are
  reserved on the class side of every class, so `test` would forbid `Self.test`.
- **NARROW-EXISTENTIAL.** `any Narrow<B>` is an ordinary existential type. The trait is
  dispatchable: no `Self` in argument position, no associated types and no class-side
  requirements.

  ```telos
  collect<B>(_ test: any Narrow<B>) -> List<B>
  ```

- **NARROW-LAW.** `admits(v)` holds exactly when `narrow(v)` is `Some`. This is a documented
  obligation (CORE-BOUND-ONLY). `narrow`'s result is typed like any method return, so a broken
  `admits` can't produce an ill-typed value.
- **NARROW-TYPE-VALUE.** Every inhabitant of `TestOf<B>` conforms to `Narrow<B>`, by compiler
  derivation. Class objects need this, since they aren't instances of a `TestOf` class. Their
  `admits` and `narrow` are the sealed selectors on `Behavior`.
- **NARROW-NOT-AUTHORITY.** `Narrow` never decides membership for the language.

  | Use | Accepts | Why |
  |---|---|---|
  | `v is t`, `match` type patterns | `TestOf<B>` | They refine the subject in place, so they need compiler-trusted evidence. |
  | `catch` and `on` handlers | A type form or `TestOf<B>` | TDR-0097 requires the membership kernel, and handler selection runs no user code. |
  | `n.narrow(v)`, library APIs | `any Narrow<B>` | It's an ordinary send with a typed result. |

## Proposed amendments if adopted

| Target | Change |
|---|---|
| `docs/specs/typing/type-values.md:40-47`, `docs/specs/universe.md:876-883` | `Testable` becomes `TestOf`. `Any` becomes a class. `Never` and the other forms already read `intrinsic type`. |
| `docs/specs/typing/type-values.md:61-93`, `:203-208`, `:352-353`, `:359` | The new names, and META-BEHAVIOR in the lattice. |
| `docs/specs/typing/type-values.md:246-249` | `testable` becomes `asTest` in the sealed list. |
| `docs/specs/typing/type-values.md:81-83`, `:321-337`, `:360-361`, TDR-0103 §3 | NARROW-EXISTENTIAL replaces the ban on existentials. `is` stays on `TestOf<B>` by NARROW-NOT-AUTHORITY. |
| TDR-0103 §2, `docs/specs/typing/type-tests.md` | The new names. |
| `docs/specs/source-declarations.md:269-278` | Bodyless `intrinsic type` also applies at top level. |
| [class-tower.md](class-tower.md) | DATA-MEMBERSHIP no longer needs to exclude forms by name, and probe 06 doesn't place them. |
| [errors.md](errors.md) | `Block#on(_)(_)` matches through the membership kernel. |

## Implementation

| Stage | Work |
|---|---|
| Before step 1 | Accept bodyless `intrinsic type` at `telos-ast/src/parser.rs:1792`. Redeclare the forms in `packages/universe/src/typing/types.telos` and `BoundType` in `typing/domain.telos`. Review the `is_intrinsic_facade` sites in `telos-semantic/src/session.rs`. Apply the renames, including `telos-semantic/src/typing_builtins.rs:127` and `telos-semantic/src/types/classifier.rs:233`. Regenerate `artifacts/universe.telosc`. |
| Step 1, errors | NARROW-EXISTENTIAL, once `any` lands. |
| Step 2, class tower | `Any` becomes a class. META-BEHAVIOR. |
| After static `Kind` values | FORM-TYPE-ALIAS: `Type` becomes the alias, and `TypeForm` takes its `K: Kind` bound. |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| `intrinsic data` was a parser workaround. No decision records it, and specs have always said `intrinsic type`. Only `intrinsic data` parses as a bodyless top-level form. | `telos-ast/src/parser.rs:1792-1799`, `:5246`, commit `34271d9db` |
| `TypingBuiltins` keeps working after the change, since it matches `(module, name)`, if the catalog registers type definitions the same way. | `telos-semantic/src/typing_builtins.rs:107-118` |
| `let t = Never` still produces the type value once the `data` declaration is gone. How it materializes today wasn't traced. | `telos-semantic/src/session.rs` |
| `impl` can target an intrinsic type. The spec writes this, but no such `impl` exists in `packages/universe/src`, so `impl<B> TypeTest<B> for Testable<B> {}` may have no witnesses today. | `packages/universe/src/typing/types.telos:28` |
| P2 phase 2b, which unblocks FORM-TYPE-ALIAS, hasn't landed. Only the source comment says so. | `packages/universe/src/typing/types.telos:12` |

## Open

- **Variance on trait parameters.** `any Narrow<Circle> <: any Narrow<Shape>` needs it.
  `TestOf<B>` is already covariant.
- **`TestOf` and probe 06.** If REFL-TOTAL and REIFY-TYPETEST land, every ground type is testable,
  and `TestOf<B>` may collapse into `SubtypeOf<B>`. The rename doesn't prevent that.

## Invariants

| ID | Statement |
|---|---|
| FORM-INTRINSIC-TYPE | a bodyless top-level `intrinsic type` is a nominal classifier |
| FORM-NOT-DATA | a form is never `data` |
| FORM-NOT-TOWER | forms are refinements with no superclass edges |
| FORM-TYPE-ALIAS | `Type` is an alias of `TypeForm<Kind::Type>` |
| FORM-DATA-STAYS | declarations with real cases or components stay `intrinsic data` |
| META-REFINEMENT | `Meta<C>` holds class objects `k` with `instances(k) <: C` |
| META-BEHAVIOR | `Meta<C> <: Behavior` |
| NEVER-BOTTOM-FIRST | bottom subtyping is decided before surface/route decomposition |
| NEVER-NO-SURFACE | Never is not Behavioral and has no Surface/Associated projection |
| NEVER-NO-MEMBERS | bottom subtyping/conformance never fabricates runtime members |
| NEVER-VACUOUS-TRAIT | compiler derives only witness-free vacuous trait conformances |
| NEVER-VACUOUS-EVIDENCE | vacuous conformance is compiler evidence, not a user impl |
| NEVER-VACUOUS-NO-MEMBERS | vacuous evidence never creates surface entries |
| NEVER-INTRINSIC | `Never` is primitive, with no class, instances or members |
| NEVER-NOT-ALIAS | `Never` isn't defined through another term |
| NEVER-NO-IMPL | `Never` can't be an `impl` target |
| NEVER-TYPE-VALUE | `Never` in value position is an intrinsic type value that admits nothing |
| TESTOF-SELECTOR | the getter is `asTest` |
| NARROW-EXISTENTIAL | `any Narrow<B>` is an ordinary existential type |
| NARROW-LAW | `admits` agrees with `narrow` |
| NARROW-TYPE-VALUE | every `TestOf<B>` inhabitant conforms to `Narrow<B>` |
| NARROW-NOT-AUTHORITY | `is`, type patterns and handlers never go through `Narrow` |

---

## typed-dispatch.md

# Typed dispatch

Status: ratified within the future proposal, revised 2026-11-07.
Builds on [surfaces.md](surfaces.md), [selectors.md](selectors.md) and
[reified-types.md](reified-types.md).

Goal: every route is either proven at compile time or checked exactly at the
boundary. No path delivers a value of the wrong type.

An ordinary or other live send captures one latest published `DispatchWorld` at
its boundary. All behavior-sensitive steps use that world; a nested send is a
new operation ([WORLD-ONE-SEND](route-sets.md#dispatch-worlds)).

- **DSP-WORLD.** Lookup, conditional applicability, generic inference, route
  selection, access/finality checks and every behavior-dependent cache for one
  send use that same captured world.

## Send kinds

| Kind | Condition | Guarantee | Runtime cost |
|---|---|---|---|
| Proven | static receiver `S`, `S \|= Accepts<Sel, G>` | args and result checked statically | none |
| Unproven | static receiver `S`, selector not in `S::Surface` | compile error, even if dNU is overridden | — |
| Selecting | proven send to a multi-arm set ([route-sets.md](route-sets.md)) | arguments and result proven; arm chosen at runtime | none when directly bound, otherwise one arm selection |
| Dynamic | receiver `Dynamic`, or `Message#sendTo(_)` | exact entry check and result check | world-guarded entry cache plus argument-type decision/verdict cache when G or arm choice depends on arguments |

Send typing follows the dispatch phases (SURF-TYPING-MATCHES-DISPATCH).

## Override variance

- **DSP-OVERRIDE-VARIANCE.** Applies to a subclass override, and to an `impl`
  member checked against its trait requirement:
  - the selector is identical;
  - parameters are contravariant;
  - results are covariant;
  - a generic override has the same number of type parameters, with equivalent
    bounds (ROUTE-EQUAL-BOUNDS, [surfaces.md](surfaces.md)).

  Anything else is a compile error. Route sets apply this through
  ROUTE-OVERRIDE-SUB ([route-sets.md](route-sets.md)), where a marked `overload`
  arm may narrow a parameter.
- **DSP-MUTABLE-INVARIANT.** A mutable component's type is invariant across
  overrides, because its getter is covariant and its setter contravariant.
- Generic classes compose with declared constructor variance. A type
  parameter at a position its declared variance doesn't permit is rejected.

## The send site

Every send site has an interned constant recording what the caller's compiler
knows: the exact selector, caller argument pack type `A`, expected result
type `R`, and any route type arguments `G` already fixed by static typing.
A compatible rest declaration may handle that selector after exact lookup
misses, but the send-site selector itself is never rewritten.

- All statically recorded type information is ground (REIFY-FRAME). A generic
  sender has one constant per reified frame instantiation.
- `A` holds caller-static types in pack slot order. A `Dynamic` argument
  contributes `Any`.
- `R` is `Any` when the result is unused, used only as a Dynamic receiver,
  or otherwise unconstrained by a typed caller.
- A statically typed generic send records its fixed `G`. A monomorphic send
  records the empty pack.
- A Dynamic send site does **not** invent a static `G`. If runtime lookup finds
  a generic entry, the operation fixes one `G` under
  DSP-DYNAMIC-GENERIC-INFER before arm selection. That operation-local `G`
  becomes observable only if a later capability/message is materialized after
  successful entry resolution (MSG-G-STATE).
- The constant is a VM detail, not a Telos type. Telos code observes the
  caller contract through `Message<A, R>`.

## `Message<A, R>`

A message is indexed by the **caller's** types, not the receiver's surface. A
miss means the receiver has no route for the selector, so only the caller's
types exist to index by.

```telos
/// A send, typed by what the caller knows: A is its argument pack, R the result it
/// expects. Covariant in A and R. The data constructor stays internal.
intrinsic data Message<A: CompletePack<Type>, R> internal(
  selector: Selector,
  /// Route type arguments already fixed for this represented operation.
  /// Empty means "none fixed"; a future send may infer G if the destination entry is generic.
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)

/// The top of the family, for holding any message.
type AnyMessage = Message<Pack<***: Any>, Any>

impl<A: CompletePack<Type>, R> Message<A, R> {
  /// Builds a message from Telos code. See MSG-OF-CHECKED.
  native Self.of(_ selector: Selector, ***arguments: A) -> Result<Message<A, R>, ArgumentError>
  /// Caller-static argument types in value/slot order, read from reified A.
  /// Labels are not duplicated here: they remain in selector.slots.
  native argumentTypes -> PositionalPack<TypeDescriptor>
  /// The caller's expected result type, read from the reified R. Survives upcasting.
  native expects -> TypeDescriptor
  /// For Setter and SubscriptSet selectors, the assigned value; otherwise None.
  native assigned -> Option<Any>
  /// Exact checked view of the arguments as pack type `B`, using their reified types.
  /// The error is `TypeError(site: Argument(selector, slot))`.
  native decode<B: CompletePack<Type>>() -> Result<B, TypeError>
  /// Sends this message through the Dynamic boundary.
  /// A carried nonempty typeArguments pack is fixed G; otherwise a generic
  /// destination infers G with DSP-DYNAMIC-GENERIC-INFER.
  /// The result is checked against reified R (DSP-RESULT-EXPECTS).
  native sendTo(_ receiver: Any) -> R
}
```

- **MSG-SELECTOR-EXACT.** `Message.selector` is always the exact operation
  sent by the caller. Rest resolution changes only which declaration handles
  it; messages never carry `*`, `**` or `***` as selector slots.
- **MSG-CALLER-TYPED.** Every message built by the VM has the `A` and `R` of
  its initiating caller site. Upcasting to `AnyMessage` loses only static
  information because the instance retains its exact reified indices
  (REIFY-CONSTRUCTION).
- **MSG-ARGUMENT-TYPE-VECTOR.** `argumentTypes` is an ordered vector of the
  component types of `A`, not a second encoding of call shape. Positional/
  labeled identity comes from `selector.slots`; setter/subscript assigned
  value position follows MSG-ASSIGNED-IN-PACK. The reified `A` remains the
  authority for `decode<B>()`.
- **MSG-G-STATE.** `typeArguments` means “`G` already fixed for the represented
  operation,” not “`G` known statically at the original source site.”
  - statically typed generic send or successful intercepted generic send:
    carried fixed `G`;
  - monomorphic operation: empty;
  - terminal Dynamic selector miss: empty, because no effective entry existed
    from which to infer route generics;
  - `Message.of`: empty by construction.
  Runtime arm selection may narrow `Arm`, but never rewrites an already fixed
  `G`.
- **MSG-ASSIGNED-IN-PACK.** A setter's value is the final positional entry of
  `arguments`, as in `CallShape`. The selector still keeps it out of the slots
  (SEL-SETTER-VALUE-EXTERNAL). `assigned` is a derived view.
- **MSG-OF-CHECKED.** `Message.of` is the only way to build a message outside
  the VM.
  - It fails with `ArgumentError` when the arguments' shape doesn't match the
    selector's slots.
  - `R` comes from the expected type at the call, and is `Any` if nothing
    constrains it.
  - `typeArguments` is empty.

`AnyMessage` relies on pack subtyping (PACK-SUB in [surfaces.md](surfaces.md)).

## `perform`

```telos
impl Any {
  /// Typed reflective send, typed exactly as the static send of `C::Sel`.
  /// The call key `C` is inferred from the selector and the arguments, as for a direct call.
  perform<C>(_ selector: C::Sel, ***arguments: C::Arguments) -> C::Result
    where C |= Call<Self>
}
```

`perform` has only this typed form. A second `perform(_ message: Message)` would
shadow it: `x.perform(#area)` forms the selector `perform(_)`, and exact-first
lookup would select the `Message` entry. Erased sends use `Message#sendTo(_)`.

## dNU

```telos
impl Any {
  /// Default: raise MessageNotUnderstood(receiver: self, sent: message).
  native doesNotUnderstand<A: CompletePack<Type>, R>(_ message: Message<A, R>) -> R
}
```

- dNU runs only on a terminal miss (`DSP-DNU-ONLY-ON-MISS`). Overrides add
  nothing to `Surface`.
- **DNU-RESULT-TYPED.** An override must return `R`. Since `R` is abstract in
  the body, it can only get one through:
  - a reified test (`x is R`);
  - a checked decode into `R`;
  - `sendTo`, or a super call;
  - raising, since `Never <: R`.

  Returning an unchecked value is a compile error. Native overrides, which the
  checker can't see into, are still checked by the VM (DSP-RESULT-EXPECTS).
- **DNU-GENERIC-FORM.** Every override uses this generic form, as
  DSP-OVERRIDE-VARIANCE requires. The native `Tuple` and `Module` overrides
  migrate to it.
- An override can't know its argument types statically, since they are the
  caller's. It reads arguments through `message.decode<B>()`. Pattern sugar for
  `decode` is deferred.
- **DNU-LINT.** Overriding `doesNotUnderstand` in a module without `Dynamic`
  interop triggers a lint that points to `forward`, `Proxy.of` or
  `Interceptor`. dNU overrides remain legal, for `Dynamic` interop and module
  hooks.

```telos
class ConfigNode {
  private let value: Json

  doesNotUnderstand<A: CompletePack<Type>, R>(_ message: Message<A, R>) -> R {
    match message.selector.baseName {
      Some(name) => match value.field(name) {
        Some(child) => child.decode<R>().get()
        None => super.doesNotUnderstand(message)
      }
      None => super.doesNotUnderstand(message)
    }
  }
}

let config: Dynamic = ConfigNode(document)
let port: Int = config.server.port     // `.server` has R = Any; `.port` has R = Int
```

## Boundary checks

These are always on: they are part of the semantics, not a debug aid.

- **DSP-DYNAMIC-GENERIC-INFER.** A Dynamic generic send infers one `G` for
  the effective route set, after conditional filtering and before arm selection.
  The shared kernel uses the captured world and exact runtime argument types:
  1. Structurally match each surviving arm's uninstantiated parameter templates
     against the arguments. Collect exact observations for each parameter only
     through matching outer constructors: `List<T>` against `List<Int>` observes
     `T = Int`; `Set<T>` against `List<Int>` observes nothing. Bare `T` observes
     the whole argument type. Apply the same rule recursively to supported slot
     shapes, including labels and rest packs.
  2. Aggregate observations across the set. One unique observed type becomes the
     argument; no observation or conflicting observations use the parameter's
     bound. A dispatchable trait bound `T |= Tr` falls back to `any Tr`
     (GEN-INFER-ANY). Never synthesize a union.
  3. Validate the uniform bounds. Failure is an entry failure; do not try another
     `G`. Substitute the same `G` into every surviving arm, then use ordinary
     least-arm selection. No admitting arm is a route `TypeError`; no effective
     selector after conditional filtering is a terminal miss.

  **DYN-G-SET-LEVEL**, **DYN-G-BEFORE-SELECT**, **DYN-G-ORDER-INDEPENDENT**,
  **DYN-G-OBSERVE**, **DYN-G-AGGREGATE**, **DYN-G-ONE-SUBSTITUTION** and
  **DYN-G-NO-BACKTRACK** name these requirements. Source and canonical traversal
  order cannot change the result. Cache verdicts only under WORLD-CACHE with the
  exact receiver, argument types and any relevant send-site context.

  For example, across a hypothetical well-formed set, `List<T>` against `List<Int>` observes `Int`, while an incompatible `Set<T>` template contributes no observation. If distinct surviving observations for `T` are `Int` and `String`, use the bound once; do not try either observation as a fallback. A filtered-out conditional arm contributes nothing.
- **DSP-DYNAMIC-INFER-SHARED / DYN-G-SHARED-KERNEL.** Dynamic sends,
  `MethodTable.resolveDynamic`, Dynamic family activation, proxy generic
  stubs and reflective queries use the same inference kernel whenever no `G`
  is already fixed. `Message#sendTo` also uses it when
  `message.typeArguments` is empty; a nonempty carried `G` instead takes
  fixed-G resolution and is never silently re-inferred. Reflection does not
  reproduce either algorithm independently.
- **DSP-DYNAMIC-ENTRY-CHECKED.** A Dynamic send checks each argument and any
  assigned value against the declared parameter types, after substituting the
  receiver's reified type arguments and the route's `G` (REIFY-ENTRY-SUBST).
  The test is exact (REIFY-TYPETEST). Protocol-typed parameters are tested with the route's
  declaring module as viewer (VIEW-SITES, ROUTE-VIEWER).
- **DSP-ROUTE-MISS-TYPEERROR.** If the selector entry exists but no arm admits
  a Dynamic call, the route-set diagnostic frontier produces `TypeError` using
  ROUTE-DIAG-*. This is not dNU; dNU handles an absent selector entry.
- **DSP-RESULT-EXPECTS.** A result crossing from a dynamic route into typed
  code is checked exactly against the caller's `R`. A failure raises
  `TypeError(site: Result(…))`. This covers `Message#sendTo`,
  `DynamicMethod#invoke` and native dNU overrides. Protocol-typed results are tested with the
  sending module as viewer.

Because of VALUE-TYPE-STABLE, these checks are complete. Values need no
checking wrappers and no deferred re-checks.

## Cost model

- A proven send performs no runtime checks. One exception: DSP-NEVER-CLASS-SIDE.
- **DSP-NEVER-CLASS-SIDE.** A class-side send whose receiver is a type parameter reified as
  `Never` raises `TypeError`, since there is no class value to receive it (COND-NEVER-CLASS,
  [route-sets.md](route-sets.md)). It is the only way a proven send fails.
- For a Dynamic send, the world-guarded inline-cache entry keyed on (receiver `TypeId`,
  send site) stores a route-set head/effective entry. A selected arm is cached
  only when the key or a secondary guard includes the runtime argument-type
  information needed to distinguish arms. One permitted arrangement is a
  receiver cache followed by an argument-`TypeId` decision cache; cache
  representation is not semantic behavior.
  - `proven`, when the site's argument types are subtypes of the substituted
    parameter types and the route's result is a subtype of `R`;
  - otherwise, the inferred `G` and the slots that still need a check.
- Subtype/membership queries may use REIFY-RELATION-CACHE. The shared cache is
  bounded and evictable; a hot hit should allocate nothing, but retention is
  not semantic behavior.
- A `Message` is allocated only when one is needed, as on a miss or through
  `Invocation.message`. Its `A/R` come from the caller contract; its
  `typeArguments` follow MSG-G-STATE and may therefore come from the
  operation's runtime-fixed `G`, not only from the static send-site constant.

## Invariants

| ID | Statement |
|---|---|
| DSP-WORLD | one live send uses one captured DispatchWorld for every behavior-sensitive phase |
| DSP-CACHE-ENTRY | receiver/site caches may retain effective entry/head, not argument-dependent arm verdict alone |
| DSP-CACHE-ARG-TYPES | selected-arm verdicts include/guard on runtime argument type identities |
| DSP-CACHE-G | cached Dynamic generic inference includes the argument identities/observations determining G |
| DSP-CACHE-WORLD | behavior-dependent dispatch caches are world-owned, keyed or guarded |
| DSP-OVERRIDE-VARIANCE | overrides and impl members: parameters contravariant, results covariant, generic arity and bounds equal; route sets through ROUTE-OVERRIDE-SUB |
| DSP-MUTABLE-INVARIANT | mutable component types are invariant across overrides |
| DSP-NEVER-CLASS-SIDE | a class-side send on a `Never`-reified parameter raises `TypeError`; the one exception to proven sends not failing |
| DSP-UNPROVEN-REJECTED | a static send of a selector not in `S::Surface` is a compile error, regardless of dNU |
| MSG-CALLER-TYPED | VM-built messages carry their initiating caller site's A and R; upcasting loses only static information |
| MSG-ARGUMENT-TYPE-VECTOR | argumentTypes is the component-type vector; selector slots preserve labels and A remains decode authority |
| MSG-G-STATE | Message.typeArguments carries already-fixed G; empty means no G is fixed for a future generic send |
| MSG-ASSIGNED-IN-PACK | a setter's value is in `arguments`; `assigned` is a derived view |
| MSG-OF-CHECKED | `Message.of` is the only construction path outside the VM, and it checks the shape against the selector |
| DSP-DYNAMIC-GENERIC-INFER | Dynamic sends fix `G` by exact matching, otherwise by bounds; no synthesized unions |
| DSP-DYNAMIC-INFER-SHARED | every Dynamic/reflective path with no fixed G uses one generic inference service; carried fixed G is preserved |
| DSP-DYNAMIC-ENTRY-CHECKED | Dynamic sends check arguments exactly against substituted parameter types |
| DSP-ROUTE-MISS-TYPEERROR | a route-set arm miss uses ROUTE-DIAG-* and lowers to `TypeError`, not dNU |
| DSP-RESULT-EXPECTS | dynamic-to-typed results are checked exactly against the caller's `R` |
| DNU-RESULT-TYPED | a dNU override's result type is `R`, checked at compile time; native overrides are checked by the VM |
| DNU-GENERIC-FORM | every dNU override is generic in `A` and `R` |
| DNU-LINT | dNU overrides outside `Dynamic`-interop modules are linted |

---

## typed-interception.md

# Typed invocation and interception

Status: ratified within the future proposal, revised 2026-11-07. Builds on
[surfaces.md](surfaces.md) (including its call keys),
[typed-dispatch.md](typed-dispatch.md) and
[reified-types.md](reified-types.md).

Interception is fully typed, generic routes included. No interception path
builds an untyped `Message` or passes through dNU (INT-NO-ERASURE). There is
no interception syntax: interceptors are ordinary traits, and proxies are
ordinary classes.


## `Invocation` and `Proceed`

An intercepted call preserves two typed facts. `Site` is the initiating
caller's call key; `Arm` is the exact route arm selected by the proxy stub.
They share the selector and generic instantiation, but their argument packs may
differ because caller types do not become more precise merely because runtime
selection did. Their selector is always the caller's exact selector. If the
selected implementation came from a rest declaration, that fact belongs to
method/declaration metadata and never replaces `Site::Sel` or `Arm::Sel`.

```telos
/// VM-constructed typed interception capability.
/// Site is the initiating caller key; Arm is the exact selected route arm.
native primitive class Invocation<S, Site, Arm> is Object
  where Site |= Call<S>, Arm |= Call<S>
{
  /// Checked view of the already-evaluated arguments at the selected arm's pack.
  native arguments -> Arm::Arguments

  const selector -> Selector { Site::Sel }
  const typeArguments -> PositionalPack<TypeDescriptor> { … }

  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result

  /// Performs the ordinary target send directly. This does not semantically
  /// invoke the target's public `perform` member.
  native forward(to target: S) -> Arm::Result

  /// Caller-site message. Runtime arm narrowing never rewrites its A or R.
  native message -> Message<Site::Arguments, Site::Result>
}

/// Delivers the selected arm to the wrapped target. Captures are opaque.
native primitive class Proceed<S, Arm> is Function where Arm |= Call<S> {
  native callWith(_ arguments: Arm::Arguments) -> Arm::Result
}
```

- **INT-SELECTOR-EXACT.** `Site::Sel`, `Arm::Sel` and
  `Invocation.selector` always denote the concrete exact call selector.
  Rest-backed resolution changes the selected declaration, never the call key.
- **INT-SITE-ARM.** `Invocation<S, Site, Arm>` is VM-constructible only when
  `Site |= Call<S>`, `Arm |= Call<S>`, `Site::Sel == Arm::Sel`,
  `Site::Generics == Arm::Generics`, `Arm` is the declared arm actually
  selected for the evaluated arguments, and `Arm::Result <: Site::Result`.
  This is compiler/runtime construction evidence, not a user-extensible trait.
- **INT-INVOCATION-OPAQUE.** `Invocation` is an identity-bearing capability
  object. Target, interceptor, selected-route metadata and continuation captures
  are runtime-private state; only its declared typed accessors are reflectable.
- **INT-INVOCATION-INTERNAL-CONSTRUCTION.** User source cannot construct an
  `Invocation` or choose its `Site` or `Arm` indices.
- **INT-INVOCATION-NO-UNWRAP.** Reflection never exposes the continuation's
  captures, target or interceptor.
- **INT-MESSAGE-CALLER.** `Invocation.message` is indexed by the initiating
  caller's static argument and result types. Selecting a narrower runtime arm
  does not change `argumentTypes` or `expects` (MSG-CALLER-TYPED).
  Its `typeArguments` are the already-fixed `Site::Generics`
  (MSG-G-STATE), including a `G` inferred at a Dynamic/proxy boundary before
  interception.
- `selector` and `typeArguments` are derived from the keys, never stored as
  independently mutable state.
- `Invocation` is invariant in `S`, `Site` and `Arm`.
- `Proceed` may be called zero or more times and may escape. Each call starts
  an ordinary target send and captures the world current at that call
  (WORLD-PROCEED-LIVE). `forward(to)` does the same.
- **INT-REIFIED.** Inside a handler, `S`, `Site` and `Arm` are ground at
  runtime (REIFY-FRAME), so their type descriptors are total.


## Interceptors and transformers

```telos
trait Interceptor<S> {
  around<Site, Arm>(_ invocation: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= Call<S>, Arm |= Intercepted<S>
}

trait Transformer<S, T> {
  around<Site, Arm>(_ invocation: Invocation<S, Site, Arm>)
    -> Rekey<Arm, T>::Result
    where Site |= Call<S>, Arm |= Intercepted<S>, Rekey<Arm, T> |= Call<T>
}
```

- **INT-PARAMETRIC.** Genericity over `Arm` prevents an unchecked value from
  being fabricated as `Arm::Result`. A handler may obtain such a value from
  `proceed` or `forward(to)`, from selector/argument refinement, or from
  any ordinary checked construction, decode or reified type test that proves
  the value has `Arm::Result`. The invariant is type safety, not an exhaustive
  list of source expressions.
- **INT-TRANSFORM-KEYS.** For a `Transformer<S, T>`, `T` has exactly the
  selectors of `S`, with the same generic arity and one corresponding arm per
  source arm (ROUTE-TRANSFORM-KEYS). `Rekey<Arm, T>` is arm-specific; it
  never replaces caller `Site`.
  - Only potentially interceptable routes may differ. Surface-final and sacred
    entries remain unchanged. A hidden target-final entry also requires
    identical mapping, checked at construction and preserved across publication
    (FIN-TRANSFORM-PRESERVES).
  - A mapped entry must remain well-formed (ROUTE-MAP).
- `Interceptor<S>` is the special case where the exposed surface remains `S`.
- With `T = MapResults<S, F>`, SURF-MAP-REKEY reduces the selected transformed
  result to `F<Arm::Result>`:

  ```telos
  type Attempted<T> = Result<T, AnyError>

  data Catching()
  impl<S> Transformer<S, MapResults<S, Attempted>> for Catching {
    around<Site, Arm>(_ inv: Invocation<S, Site, Arm>) -> Attempted<Arm::Result>
      where Site |= Call<S>, Arm |= Intercepted<S>
    {
      { inv.proceed() }.attempt()
    }
  }
  ```

```telos
data Timing()
impl<S> Interceptor<S> for Timing {
  around<Site, Arm>(_ inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= Call<S>, Arm |= Intercepted<S>
  {
    let start = Clock.monotonic.now
    let result = inv.proceed()
    System.print("\(inv.selector) took \(Clock.monotonic.now - start)")
    result
  }
}

data RedactDebug()
impl Interceptor<Renderer> for RedactDebug {
  around<Site, Arm>(_ inv: Invocation<Renderer, Site, Arm>) -> Arm::Result
    where Site |= Call<Renderer>, Arm |= Intercepted<Renderer>
  {
    match Arm::Sel {
      #render(_, debug) => inv.proceed(with: (inv.arguments.0, debug: false))
      _ => inv.proceed()
    }
  }
}
```

## Proxies

A proxy retains its creation-time exposed stub shape. Its target sends use
the world current at invocation, without expanding that shape
(WORLD-PROXY-SHAPE). World-dependent proxy caches obey WORLD-CACHE.

```telos
native class Proxy {
  native Self.of<T, I>(_ target: T, via interceptor: I) -> T::Surface
    where I |= Interceptor<T::Surface>

  native Self.transforming<T, U, X>(_ target: T, via transformer: X) -> U
    where U |= Protocol, X |= Transformer<T::Surface, U>
}
```


- **INT-STUB-PER-ROUTE.** Proxy synthesis preserves both parts of a surface:
  one ordinary stub serves each routable exact entry (including its whole
  route set), and one rest-capable stub serves each routable symbolic rest
  clause. A rest stub preserves the incoming exact selector, resolves its
  declaration shape, performs ordinary generic/least-arm selection, and
  constructs exact `Site`/`Arm` keys; the handler never receives a
  `sum(*)`-style pseudo-selector. The proxy must not expand one rest
  declaration into infinitely many exact methods.
  The generated type cache includes requested surface, viewing authority,
  exact/rest stub shape, synthesis mode and every world-sensitive structural
  input. Target allocation identity is not part of that key. Generic stubs use
  the shared Dynamic-G kernel when the initiating send did not already fix
  `G`. `respondsTo` observes exact stubs only; `understands`, typed method
  acquisition and ordinary dispatch also observe rest stubs. Inline caches
  key by the incoming exact selector.

- **INT-RESULT-IS-SURFACE.** The result type is `T::Surface` (or `U`), never
  the nominal `T`. A proxy is not an instance of `T`'s class and conforms to
  none of `T`'s nominal traits solely because the target has them; it satisfies the promised protocol surface.
- **PROXY-EXACT-GENERATED / REFL-NO-UNWRAP.** `TypeDescriptor.of(proxy)` is the exact generated proxy type, not its static surface. Reflection exposes its opaque generated identity and safe stub surface, never target, interceptor or continuation captures. A miss reports the proxy as receiver.
- **FIN-NOT-INTERCEPTED / FIN-HANDLER-POTENTIAL.** Each stub checks exact target effective finality in the target-send world. A final entry bypasses the handler; a nonfinal entry may reach it. `Intercepted<S>` describes possible handler calls, not a delivery guarantee. A protocol view cannot erase finality.
- **FIN-TRANSFORM-PRESERVES.** Construction of a transforming proxy rejects any exact target-final entry whose mapped route is not semantically identical. World publication preserves this requirement for existing proxies or fails closed. Finality decisions and invocation of the resolved target entry use the same world.
- **Sacred selectors.** Identity selectors are never stubbed or intercepted.
- **`is` and `===`.** These have no surface entry (FIN-INTRINSIC-ABSENT), so no stub exists.
  They test the proxy itself: `p === p` holds, and `p is T` reaches nothing in the target.
- **Misses.** An unknown selector reaches the proxy's ordinary dNU and raises
  `MessageNotUnderstood`.
- **Stacking.** `Proxy.of(Proxy.of(x, via: a), via: b)` runs `b`, then `a`,
  then `x`.
- **PROXY-AUTHORITY.** A proxy's stubs carry the authority of the module that created it, as
  families do (FAM-AUTHORITY-CAPTURED). The compiler passes the call site's module to
  `Proxy.of` and `Proxy.transforming` as the viewer (VIEW-SITES). Cached privileged reflection
  is not permission, and attenuation follows the shared rules in
  [reflection-authority.md](reflection-authority.md). Delegation diagnostics follow
  FAM-ESCAPE-LINT.


## Enforcement: capabilities

```telos
native class Capability {
  /// Exact-surface proxy: only P's non-universal entries receive stubs.
  native Self.attenuate<P, T>(_ value: T) -> P::Surface::Exact where T::Surface <: P::Surface
}
```

- Static views such as `Readonly<Account>` are for API hygiene. `attenuate`
  is for authority.
- Universal `Any` operations remain operations on the proxy value itself
  (PROT-ANY-BASE); they do not restore omitted authority. Typed
  `perform<C>` is well-formed only for a call key in the attenuated surface,
  while an erased `Message#sendTo` for an omitted selector reaches the
  proxy's terminal miss.
- Authority holds even under total reflection, because of REFL-NO-UNWRAP.

## Runtime representation and allocation

`Invocation` and `Proceed` have logical Object semantics, but their physical
representation need not allocate on every intercepted send.

- **INT-ARGUMENT-VIEW.** A proxy stub may expose already-evaluated arguments
  through an allocation-free view of the active call window.
- **INT-MESSAGE-LAZY.** `Invocation.message` materializes a `Message` only
  when evaluated.
- **INT-NONESCAPE-VIRTUAL.** Proven-nonescaping invocation capabilities may
  remain virtual/frame-local.
- **INT-ESCAPE-PROMOTE.** Escape or observable identity promotes required state
  to GC-traced storage; no dead stack pointer/index survives.
- **INT-PROCEED-REPEATABLE.** Representation choices never make `Proceed`
  one-shot.
- **INT-TARGET-RESELECTS.** Each `proceed` or `forward` performs an ordinary
  target send; target dispatch may select a more-specific arm and
  ROUTE-MONOTONE keeps `Arm::Result` sound.
- **INT-GC-REENTRY-ROOT.** Runtime-native capability state is temporarily rooted
  across guest re-entry until reachable from ordinary GC roots.

A no-op nonescaping interceptor may therefore execute with zero heap
allocations for Pack, Message, Invocation and Proceed. Observable `===`
identity forces materialization.

## Compile-time delegation: `forward`

```telos
class LoggingRenderer {
  private let target: Renderer
  forward Renderer to target
}
```

1. **Target.** In `forward T to m`, `m` is a field or getter of type `U` with
   `U::Surface <: T::Surface`.
2. **Stubs.** For each routable, required entry of `T::Surface` that is
   accessible and that the class doesn't declare itself, the compiler emits a
   real method whose body is the proven send `m.sel(***arguments)`. A generic
   route gets a generic stub.
3. **Optional entries** are forwarded only if `U` has them required.
4. **Conflicts.** Two `forward` clauses that provide the same selector are an
   error unless the class declares that selector itself.
5. **Sacred selectors** are never stubbed.
6. **Surface.** The class's surface is its declared members plus the
   forwarded ones.
7. **Patterns** combine: `forward Pick<Renderer, #render...> to target`.


## Invariants

| ID | Statement |
|---|---|
| INT-NO-ERASURE | interception never builds an untyped Message and never uses dNU |
| INT-SITE-ARM | every invocation preserves caller Site and exact selected Arm with one selector/G and Arm::Result <: Site::Result |
| INT-PARAMETRIC | generic Arm typing prevents unchecked fabrication of Arm::Result |
| INT-REIFIED | S, Site and Arm are ground and reflectable inside handlers |
| INT-MESSAGE-TYPED | Invocation.message retains caller Site argument/result types |
| INT-MESSAGE-CALLER | selected-arm narrowing never rewrites Message argumentTypes or expects |
| INT-TRANSFORM-KEYS | transformers map selected Arm through Rekey without replacing Site |
| INT-STUB-PER-ROUTE | proxies have one typed stub per routable entry and preserve Site plus Arm |
| INT-RESULT-IS-SURFACE | proxy constructors return a surface type, never nominal target type |
| INT-INVOCATION-OPAQUE | Invocation is an identity-bearing VM capability object |
| INT-INVOCATION-INTERNAL-CONSTRUCTION | user code cannot forge Invocation state |
| INT-INVOCATION-NO-UNWRAP | reflection cannot expose invocation/continuation captures |
| INT-ARGUMENT-VIEW | selected arguments need not materialize a Pack |
| INT-MESSAGE-LAZY | Message allocation occurs only if Invocation.message is evaluated |
| INT-NONESCAPE-VIRTUAL | nonescaping invocation capabilities may be virtualized |
| INT-ESCAPE-PROMOTE | escaping or identity-observed capabilities promote to traced storage |
| INT-PROCEED-REPEATABLE | Proceed remains zero-or-more-call |
| INT-TARGET-RESELECTS | proceed/forward are ordinary live target sends |
| INT-GC-REENTRY-ROOT | runtime-native capability state is rooted across guest re-entry |
| REFL-NO-UNWRAP | no reflective path reaches proxy target/interceptor/continuation captures |
| FIN-NOT-INTERCEPTED | target-effective final members bypass handlers |
| PROXY-AUTHORITY | stubs carry creator authority and creating module is viewer |

