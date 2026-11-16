# Bottom-producing intrinsics

Status: **authoritative index for Telos NEXT**.

Compiler-owned bottom-producing call forms share static result type `Never`
and terminate the current source continuation, but they have distinct execution
semantics. Their normative owners are:

| Intrinsic | Semantic contract |
|---|---|
| [`unimplemented()`](unimplemented.md) | Declared implementation is missing; structured `Unimplemented` error |
| [`unsupported()`](unsupported.md) | Ordinary member refusal, or private decline of the exact owning bilateral probe |
| [`unreachable()`](unreachable.md) | Fatal invariant trap, never ordinary catchable error |

The bilateral candidate ordering and result contract are separately owned by
[bilateral operator orchestration](../dispatch/bilateral-operators.md).
This index introduces no new intrinsic behavior.
