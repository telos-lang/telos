# Runtime intrinsic fast-path decisions

## RIF-D001 — Intrinsic eligibility is based on exact semantic identity

Selector spelling is never sufficient. The compiler consumes checker/lowering proof of exact canonical callable/operation identity.

## RIF-D002 — RuntimeIntrinsicId is distinct from NativeIntrinsicId

Existing `NativeIntrinsicId` semantics remain unchanged. RuntimeIntrinsicId names an executable optimization kernel and can cover native and validated source-wrapper operations.

## RIF-D003 — Intrinsic bytecode is stack execution, not callable activation

Use arity-class runtime-intrinsic bytecodes for scalar operations. Do not model them as an `Invoke` variant that reintroduces call-frame/native-ABI overhead.

## RIF-D004 — Guard and intrinsic are separate in the first design

`GuardRuntimeIntrinsic` peeks and branches without stack mutation. `RuntimeIntrinsicUnary/Binary/Ternary` executes only after proof succeeds.

This keeps fallback stack semantics simple and allows closed intrinsics to omit the guard entirely.

A future fused guarded-intrinsic superinstruction is allowed only after profiling.

## RIF-D005 — Existing canonical kernels are reused

No bytecode handler may implement a second arithmetic, Unicode, bounds, equality, or collection algorithm.

## RIF-D006 — LANG003 remains the operator semantic floor

Single-candidate numeric fast paths fall back to the unchanged bilateral sequence. Two-candidate quickening is later work.

## RIF-D007 — Static evaluation beats runtime intrinsic execution

If the result is compile-time known, emit/load the constant. Runtime intrinsics exist for runtime operands whose operation identity is statically proven.

## RIF-D008 — Source wrappers require an explicit semantic certificate

No `telos-core` AST peephole recognizes `size = rawLength` or similar source text. Wrapper elimination is keyed by canonical callable identity and a checker/compiler-owned equivalence proof.

## RIF-D009 — Portable artifacts carry semantic identity, not VM state

No ObjRef, ClassId, world generation, host function pointer, or adaptive profile state is serialized as intrinsic authority.

## RIF-D010 — Expansion is evidence-driven

Implement one measured Int operator first, then Float/mixed Number, then immediate/structural stdlib operations as counters justify them.
