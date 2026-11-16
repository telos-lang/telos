# Runtime errors and guest raises

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the current guest error/raise model, the `Error` class
boundary, structured non-class guest failures, `Result<T,E>`, and the
separation between guest raises and fatal VM faults.

The future proposal that replaces `Error` with a trait and renames
`Result::Error` to `Result::Err` is not current semantics.

## 1. Error class

The primordial catchable exception hierarchy is rooted at:

```telos
native base class Error is Object {
  native message -> String
  native raise() -> Dynamic
  ...
}
```

Class-based runtime exceptions such as `MessageNotUnderstood`,
`CannotYieldAcrossNativeFrame`, `UseAfterCloseError`, `UnwrapError`, and
`TimeoutError` derive from this root where declared.

There is currently no nominal `Error` trait.

## 2. Guest raise plane

A guest raise is a VM control outcome carrying a Telos value plus diagnostic
rendering/trace information. Most ordinary errors are `Error` instances, but
the raise plane itself is not defined as “only subclasses of Error”.

This distinction is required for the structured bottom-intrinsic failures.

## 3. Structured bottom-intrinsic failures

`Unimplemented` is data:

```telos
data Unimplemented(
  holder: TypeDescriptor,
  selector: Selector,
)
```

`Unsupported` is a data sum:

```telos
data Unsupported {
  Member(receiver: TypeDescriptor, selector: Selector)
  Operands(operator: Selector, left: TypeDescriptor, right: TypeDescriptor)
}
```

Neither currently conforms to an `Error` trait because no such trait exists.
Their `message` members are inherent behavior.

The VM may still deliver these structured values through the ordinary guest
raise/unwind plane. Catchability of these exact structured values therefore
does not imply class inheritance from `Error`.

Their production/control semantics are owned by
[`unimplemented()`](../intrinsics/unimplemented.md) and
[`unsupported()`](../intrinsics/unsupported.md).

## 4. Fatal faults are separate

[`unreachable()`](../intrinsics/unreachable.md) does not raise a guest error
value. It enters the fatal VM control plane and terminalizes the VM.

A fatal VM fault is not converted into `Error`, `Unimplemented`,
`Unsupported`, or a `Result` value merely to pass through guest handlers.

## 5. Result

The current outcome data family is:

```telos
native data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}
```

`E` is generic and is not constrained to the `Error` class. Result therefore
models typed failure values more generally than the guest exception hierarchy.

The canonical current variant name is `Result::Error`, not `Result::Err`.

Operations such as `map`, `mapErr`, `andThen`, `orElse`, `match`,
`unwrap`, and `expect` preserve the two-case model.

## 6. Rendering versus semantics

The VM may render structured failures natively to avoid re-entering guest code
while constructing an error. Diagnostic text is not the semantic identity of
the raised value.

Exact data/class identity and payload determine program-visible matching;
rendered messages remain diagnostic presentation.

## 7. Normative invariants

| ID | Rule |
|---|---|
| ERR-CLASS-ROOT | the current nominal exception hierarchy is rooted at class `Error` |
| ERR-NO-TRAIT-CURRENT | no public `Error` trait exists in current Telos |
| ERR-RAISE-VALUE | the guest raise plane can carry structured Telos values and is not defined solely by Error inheritance |
| ERR-BOTTOM-STRUCTURED | Unimplemented and Unsupported are data values raised through the guest plane |
| ERR-FATAL-SEPARATE | fatal VM faults are not guest errors |
| RESULT-ERROR-NAME | the current Result failure variant is `Error`, not `Err` |
| RESULT-E-UNCONSTRAINED | Result's error type parameter is not constrained to class Error |
