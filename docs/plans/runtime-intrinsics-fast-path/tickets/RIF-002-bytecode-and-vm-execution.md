# RIF-002 — Bytecode and VM execution seam

Priority: **P0**  
State: **OPEN**  
Depends on: RIF-001.

## Goal

Execute an already-proven runtime intrinsic without method lookup, callable activation, or native primitive ABI setup.

## Bytecodes

First implementation:

```rust
GuardRuntimeIntrinsic { site: u16, miss_offset: i32 }
RuntimeIntrinsicBinary { intrinsic: RuntimeIntrinsicId }
```

Add Unary/Ternary when a measured operation requires them; do not inflate the first patch.

## VM behavior

`GuardRuntimeIntrinsic`:

- obtains the executable intrinsic site;
- checks operand representation;
- checks target/world authority;
- leaves stack untouched;
- branches on miss.

`RuntimeIntrinsicBinary`:

- consumes two operands;
- invokes the canonical kernel helper;
- pushes one result.

No selector decoding, hierarchy lookup, MethodObject lookup, Family creation, frame push, or primitive argument-array setup occurs on a hit.

## Kernel factoring

If the primitive currently mixes validation/ABI with arithmetic:

```text
primitive function
  -> factor exact kernel helper
primitive function -> helper
intrinsic handler  -> helper
```

The helper owns semantic arithmetic/results/errors.

## Files

- `telos-core/src/bytecode.rs`;
- `telos-core/src/vm/dispatch.rs`;
- `telos-core/src/disasm.rs`;
- bytecode validation;
- runtime intrinsic registry/dispatcher module;
- primitive helper module(s).

## Counters

Add feature-gated VM-local counters consistent with RTO-001:

- guard hit/miss;
- intrinsic executions by ID;
- fallback count.

## Acceptance

Disassembly and counters prove one chosen numeric site reaches the kernel with zero ordinary dispatch/activation work.
