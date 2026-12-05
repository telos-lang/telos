# Runtime intrinsic bytecode contract

## 1. Final first-phase shape

Use two generic instructions:

```rust
Bytecode::TryRuntimeIntrinsic {
    site: u16,
    operands: u8,
    miss_offset: i32,
}

Bytecode::RuntimeIntrinsic {
    site: u16,
    operands: u8,
}
```

Do not use separate Guard + Intrinsic instructions in the first implementation. The successful scalar path should cost one interpreter dispatch.

## 2. TryRuntimeIntrinsic semantics

Input:

```text
[..., operand_0, ..., operand_n-1]
```

### Hit edge

- validate the site's fast representation shape;
- validate any cheap authority guard required by the site;
- consume exactly `operands`;
- execute canonical kernel;
- push exactly one Telos result value;
- fall through to the next instruction.

Stack transfer:

```text
pop operands, push 1
```

### Miss edge

- perform no kernel side effect;
- leave all operands untouched;
- branch by `miss_offset`.

Stack transfer:

```text
pop 0, push 0
```

This asymmetry is supported by the existing validator's `StackTransfer::Conditional`, exactly as `TryInvokeExact` and `ArmBilateralCandidate` already use edge-specific deltas.

## 3. RuntimeIntrinsic semantics

For a proof that needs no miss path:

```text
[..., operands] -> [..., result]
```

It consumes `operands`, executes the site kernel, pushes one result, and falls through.

A representation mismatch is an internal invariant failure because the compiler/admission authority promised the shape. Use this only when the representation fact itself is guaranteed.

## 4. Portable instruction tags

At current branch HEAD:

- highest portable opcode tag: 156;
- portable bytecode ABI: V18.

Reserve for this feature:

```text
157 => TryRuntimeIntrinsic
158 => RuntimeIntrinsic
```

and portable bytecode ABI V19.

If another concurrent patch consumes tag 157/158 or ABI V19 before implementation lands, use the next free tags/ABI; do not renumber already-published tags.

Recommended manifest rows:

```rust
157 => TryRuntimeIntrinsic => ConditionalBranch {
    site: u16 => RuntimeIntrinsicSite,
    operands: u8 => Count,
    miss_offset: i32 => RelativeJump
},

158 => RuntimeIntrinsic => Fallthrough {
    site: u16 => RuntimeIntrinsicSite,
    operands: u8 => Count
},
```

## 5. In-memory Bytecode index/name table

Update together:

- `BYTECODE_NAMES`;
- `Bytecode::VARIANTS`;
- `Bytecode::index()`;
- disassembler;
- artifact instruction conversion both directions;
- any exhaustive VM/validator matches.

Append; do not disturb historical indices.

## 6. Artifact stack validation

Add to `instruction_stack_transfer`:

```rust
I::TryRuntimeIntrinsic { operands, .. } => {
    let operands = usize::from(operands);
    require_stack_values(..., operands)?;
    Ok(StackTransfer::Conditional {
        taken: StackDelta { pop: 0, push: 0 },      // miss branch
        fallthrough: StackDelta { pop: operands, push: 1 }, // hit
    })
}

I::RuntimeIntrinsic { operands, .. } => {
    let operands = usize::from(operands);
    require_stack_values(..., operands)?;
    Ok(linear(operands, 1))
}
```

The site validator separately verifies the instruction `operands` matches the site's operation/shape descriptor.

## 7. Branch handling

Add `TryRuntimeIntrinsic` to:

- `ControlFlowKindV1::ConditionalBranch`;
- `relative_jump_offset`;
- branch-target structural validation;
- CFG/provenance traversal code that switches on control-flow kind.

No special fallthrough width is required.

## 8. VM handler contract

Conceptual handler:

```rust
Bytecode::TryRuntimeIntrinsic { site, operands, miss_offset } => {
    let site = callable.chunk.executable_semantics
        .runtime_intrinsic_site(site)
        .ok_or_else(...)?;

    if !self.runtime_intrinsic_guard(site, stack_window)? {
        self.frames.last_mut().unwrap().ip =
            branch_target_from_advanced_ip(...);
        continue;
    }

    let result = self.execute_runtime_intrinsic(site, stack_window)?;
    self.stack.truncate(receiver_index);
    self.stack.push(result);
}
```

Requirements:

- no selector decoding;
- no `Value::class(vm)` unless a later authority explicitly requires it;
- no method lookup;
- no MethodObject allocation/activation;
- no Family creation;
- no native argument Vec;
- no call-frame push.

## 9. Error behavior

A kernel error is a real Telos runtime error and does not fall back.

Examples:

- integer resource limit;
- divide-by-zero for operations whose canonical semantics throw;
- conversion error.

Only **guard/representation mismatch** takes the miss edge.

## 10. Source span

The intrinsic instruction carries the same source range as the original operation. Kernel errors therefore report the same call/operator site.

Do not use a synthetic source range.

## 11. Disassembly

Required form:

```text
TryRuntimeIntrinsic(site=3, op=NumberMul, shape=ImmediateIntImmediateInt, operands=2, miss=+2)
RuntimeIntrinsic(site=7, op=FloatIsFinite, shape=Float, operands=1)
```

Disassembly may read the semantic pool for descriptive operation/shape text.

## 12. Future fusion

Do not introduce a second "guarded intrinsic" superinstruction because `TryRuntimeIntrinsic` already fuses guard + kernel.

Future superinstructions may fuse producer + intrinsic, e.g. `GetLocal + TryRuntimeIntrinsic`, only after profiling and only with the same site identity.
