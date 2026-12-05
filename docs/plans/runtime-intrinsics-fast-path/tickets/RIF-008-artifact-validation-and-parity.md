# RIF-008 — Artifact validation and source-free parity

Priority: **P0 cross-cutting**  
State: **OPEN**

## Goal

Make runtime intrinsic execution a first-class executable/artifact feature, never a source-only compiler shortcut.

## Portable state

Persist only stable facts needed to reconstruct the site:

- RuntimeIntrinsicId or stable portable equivalent;
- canonical callable identity;
- authority category;
- stable operand/result-shape descriptor;
- fallback relationship required by the instruction stream.

Do not persist:

- ObjRef;
- ClassId;
- world generation;
- host function pointer;
- inline cache;
- profile/quickening history.

## Validation

Reject:

- unknown intrinsic ID;
- ID/arity mismatch;
- callable/intrinsic mismatch;
- forged authority category;
- malformed fallback control flow;
- operand/result stack mismatch;
- portable target that cannot resolve in the admitted executable world.

## Source-free parity

For every implemented intrinsic family:

1. compile source;
2. inspect intrinsic disassembly;
3. persist executable artifact;
4. load without dependency source;
5. inspect equivalent intrinsic disassembly/executable metadata;
6. execute correctness differentials.

## Files

- portable instruction DTOs in `telos-compiler-artifact`;
- `telos-core/src/artifact/instruction.rs`;
- `telos-core/src/artifact/validate.rs`;
- `telos-core/src/modules/materialize.rs`;
- module parity tests.

## Schema policy

A schema bump is justified only for durable new facts. VM-local resolved guards/caches are reconstructed and do not belong in portable state.
