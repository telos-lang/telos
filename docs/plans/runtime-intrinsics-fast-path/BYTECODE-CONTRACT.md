# Proposed bytecode contract

## 1. First implementation shape

Prefer a small bytecode family instead of one enum variant for every operation.

Conceptually:

```rust
Bytecode::GuardRuntimeIntrinsic {
    site: u16,
    miss_offset: i32,
}

Bytecode::RuntimeIntrinsicUnary {
    intrinsic: RuntimeIntrinsicId,
}

Bytecode::RuntimeIntrinsicBinary {
    intrinsic: RuntimeIntrinsicId,
}

Bytecode::RuntimeIntrinsicTernary {
    intrinsic: RuntimeIntrinsicId,
}
```

If artifact constraints make a compact integer operand preferable, the portable instruction may store a validated runtime-intrinsic index/ID and materialization can map it to the in-memory ID. The semantic contract is unchanged.

Do not call these `InvokeIntrinsic` for scalar hot operations: they are stack operations, not callable activation.

## 2. Stack semantics

### GuardRuntimeIntrinsic

- peeks at the receiver/operands required by the referenced site;
- validates operand representation and runtime authority;
- on hit: falls through without changing the stack;
- on miss: branches by `miss_offset` without changing the stack.

This property makes the generic fallback easy to reason about and validate.

### RuntimeIntrinsicUnary

```text
[..., operand] -> [..., result]
```

### RuntimeIntrinsicBinary

```text
[..., lhs, rhs] -> [..., result]
```

### RuntimeIntrinsicTernary

```text
[..., a, b, c] -> [..., result]
```

Errors produced by the canonical kernel retain the source range of the intrinsic instruction.

## 3. Guarded bilateral example

```text
GetLocal lhs
GetLocal rhs
GuardRuntimeIntrinsic site=#12, miss_offset=+3
RuntimeIntrinsicBinary NumericMulIntInt
Jump +N
slow:
    <existing compiler-emitted LANG003 bilateral sequence>
done:
```

The compiler may need scratch locals when the existing slow sequence expects a different stack layout. The first implementation should favor explicit, verifiable stack shape over clever operand reuse.

## 4. Closed intrinsic example

If an operation is permanently language/runtime-owned and no publication guard is semantically required:

```text
GetLocal value
RuntimeIntrinsicUnary FloatIsFinite
```

Do not emit a redundant guard.

## 5. Constant-folded example

If static evaluation already computed the value:

```text
LoadStaticConstant ...
```

No runtime intrinsic is emitted.

## 6. Control intrinsics

Control/laziness operations should continue lowering to control bytecode where that better represents semantics.

Examples:

- `Bool.and` / `Bool.or` with lazy blocks;
- `ifTrue` / `ifFalse`;
- Option eliminators with visible callback/control structure.

Do not force all intrinsic concepts through Unary/Binary/Ternary.

## 7. Bytecode validation

Artifact/bytecode validation must reject:

- unknown RuntimeIntrinsicId;
- arity mismatch;
- operand/result-shape mismatch between instruction and descriptor;
- guard site whose descriptor names a different intrinsic;
- invalid fallback target or stack merge;
- a guarded site that lacks stable callable authority;
- intrinsic use forbidden by the executable's semantic contract.

## 8. Disassembly

Disassembly must print both operation and shape:

```text
GuardRuntimeIntrinsic(site=12, NumericMulIntInt, miss=+3)
RuntimeIntrinsicBinary(NumericMulIntInt)
RuntimeIntrinsicUnary(FloatIsFinite)
```

This is a structural performance/debugging requirement, not cosmetic output.

## 9. Why not per-operation bytecodes first

Avoid:

```text
IntAdd
IntSub
IntMul
FloatAdd
FloatSub
FloatMul
StringLength
ListLength
...
```

as the initial encoding.

A compact operation ID plus arity-class bytecode:

- keeps the bytecode enum stable as the catalog grows;
- centralizes artifact validation;
- allows generated descriptor tables;
- gives future baseline native/JIT tiers one operation registry to consume.

If profiling later proves the ID dispatch itself material, the hottest operations may gain superinstructions without changing semantic identity.
