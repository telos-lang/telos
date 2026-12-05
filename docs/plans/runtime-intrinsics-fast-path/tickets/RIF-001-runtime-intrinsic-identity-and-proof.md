# RIF-001 — Runtime intrinsic identity and semantic proof

Priority: **P0**  
State: **OPEN**

## Goal

Define one stable runtime-intrinsic identity/descriptor model and publish checker/lowering evidence that an exact canonical callable may execute through that intrinsic.

## Required changes

1. Introduce `RuntimeIntrinsicId` in a shared metadata layer.
2. Define descriptor metadata: arity, operand shape, result shape, kernel category.
3. Keep `NativeIntrinsicId` unchanged.
4. Add a separate native-surface runtime-intrinsic mapping for eligible native rows.
5. Extend semantic/lowering products with `RuntimeIntrinsicLoweringSpec`.
6. Project eligible sites into `ExecutableSemanticPool` records with stable callable identity and authority.
7. Implement only the first selected Int operation registration initially.

## Source map

Inspect/change:

- `telos-native-meta/src/primitive.rs`;
- `telos-native-surface/src/lib.rs`;
- `telos-native-macros/src/lib.rs` and surface generator if metadata is macro/generated;
- semantic native-surface projection;
- bilateral-plan/checker analysis structures;
- `telos-core/src/modules/semantic_lowering.rs`;
- `telos-core/src/chunk.rs`.

## Invariants

- no selector-only mapping;
- typed native arms map by exact PrimitiveKey/arm identity;
- one runtime intrinsic has one canonical descriptor contract;
- no VM handle appears in semantic or portable identity;
- generic sites remain unchanged when proof is absent.

## Tests

- duplicate/illegal mapping rejected;
- wrong arity/type shape rejected;
- canonical first numeric callable publishes intrinsic proof;
- user method with same selector does not;
- reflected/two-candidate site does not publish first-slice proof.
