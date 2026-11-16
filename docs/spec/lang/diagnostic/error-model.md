# Error model and guest raises

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the current class-rooted exception hierarchy, the ordinary
guest raise/unwind plane, and the distinction between guest raises and fatal VM
faults.

## Current Error root

The current Universe declares:

```telos
native base class Error is Object {
  native message -> String
  native raise() -> Dynamic
  ...
}
```

The nominal catchable exception hierarchy is therefore class-rooted today.
There is no current public `Error` trait.

Class-based exceptions include identities such as
`MessageNotUnderstood`, `CannotYieldAcrossNativeFrame`,
`UseAfterCloseError`, `UnwrapError`, and `TimeoutError`.

## Guest raise plane

The VM's ordinary guest raise outcome carries a Telos value together with
diagnostic rendering/trace information. Most traditional exceptions are
`Error` instances, but the raise plane itself is not defined exclusively by
class inheritance.

That distinction is required by the structured `Unimplemented`,
`Unsupported`, and `TypeError` data values, which may be delivered through
the ordinary guest raise/unwind machinery without inheriting from class
`Error`.

**ERR-RAISE-VALUE.** The guest raise plane can carry structured Telos values;
class inheritance is not the transport representation.

## Fatal faults

A fatal VM invariant fault is not a guest raise. It bypasses ordinary guest
catching/unwinding and cannot be converted into a recoverable error merely by
wrapping it in `Error`.

The canonical example is
[`unreachable()`](../intrinsics/unreachable.md).

## Rendering

Diagnostic message text is presentation, not semantic identity. The VM may
render a structured failure natively to avoid running user-overridable guest
code while constructing or reporting a fault.

Program-visible matching is determined by the actual error value/type and
payload, not by the rendered string.

## Migration boundary

The former buildwork design for replacing class `Error` with `trait Error`
is preserved in [Migration status](migration-status.md). It is not current
language semantics until the source/runtime migration is complete and that
contract is separately promoted.
