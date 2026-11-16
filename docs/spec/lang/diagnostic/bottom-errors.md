# Bottom-intrinsic structured failures

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the structured values raised by `unimplemented()` and
ordinary/exhausted `unsupported()` execution.

The compiler-owned source forms and control-flow semantics are owned by the
individual intrinsic specifications.

## Unimplemented

```telos
data Unimplemented(
  holder: TypeDescriptor,
  selector: Selector,
)
```

`holder` is the exact declaring holder of the executing authored behavior and
`selector` is its selector.

See [`unimplemented()`](../intrinsics/unimplemented.md).

## Unsupported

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

Ordinary member refusal raises `Member`. Bilateral exhaustion raises
`Operands`. Candidate decline while an owning bilateral probe is active is
private VM control state and is not itself an `Unsupported` value.

See [`unsupported()`](../intrinsics/unsupported.md).

## Error-class relationship

These values are currently data and therefore do not inherit class `Error`.
They nevertheless participate in the ordinary guest raise plane as specified by
[Error model](error-model.md).

The future trait-`Error` conformance proposed for these data types remains a
migration item.
