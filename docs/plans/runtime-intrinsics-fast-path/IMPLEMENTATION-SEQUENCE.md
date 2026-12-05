# Implementation sequence and source map

## Checkpoint 0 — measurement

Complete the relevant RTO-001 counters first.

For numeric sites record:

- semantic operator executions by operator;
- single-candidate versus two-candidate bilateral plans;
- exact canonical selected target frequency;
- TryInvokeExact count;
- method/native activation count;
- primitive kernel count;
- bytecodes/operator.

Do not time counter-enabled builds as the performance result.

## Patch 1 — RIF-001 identity and semantic projection

Primary files to inspect/change:

- `telos-native-meta/src/primitive.rs`;
- `telos-native-surface/src/lib.rs`;
- native surface generator/macros if metadata is generated;
- semantic checker/lowering structures that currently publish bilateral plans and selected callables;
- `telos-core/src/modules/semantic_lowering.rs`;
- `telos-core/src/chunk.rs` executable semantic pool.

Deliver:

- stable RuntimeIntrinsicId/descriptor model;
- separate optional native runtime-intrinsic mapping;
- one semantic lowering spec for eligible sites;
- first Int operator registration.

No new fast bytecode is required until the projection is inspectable/tested.

## Patch 2 — RIF-002 bytecode + VM seam

Primary files:

- `telos-core/src/bytecode.rs`;
- `telos-core/src/vm/dispatch.rs`;
- `telos-core/src/disasm.rs`;
- `telos-core/src/chunk.rs`;
- bytecode validation/tests.

Add:

- GuardRuntimeIntrinsic;
- RuntimeIntrinsicUnary/Binary/Ternary as needed by the first slice;
- runtime kernel dispatch table/helper;
- structural counters.

For the first patch only Binary may be implemented if that keeps review scope small.

## Patch 3 — RIF-003 one Int operator

Primary files:

- `telos-core/src/compiler/lib/expr.rs`;
- bilateral lowering helpers;
- `telos-core/src/primitive/number.rs` / `int.rs`;
- semantic lowering projection.

Compiler shape:

```text
evaluate lhs/rhs once
guard intrinsic
intrinsic binary
jump over
existing bilateral slow sequence
```

Reuse the canonical integer kernel. Preserve BigInt promotion.

Run operator microbenchmark + Ecom fiscal benchmark.

## Patch 4 — Float and mixed numeric shapes

Add only after the Int slice proves structural/timing value.

Primary files:

- `telos-core/src/primitive/number.rs`;
- `telos-core/src/primitive/float.rs`;
- semantic type/callable mapping for Number typed arms;
- intrinsic descriptor registry.

Recommended order:

1. Float+Float add/mul;
2. comparisons;
3. unary Float predicates;
4. Int/Float and Float/Int mixed shapes;
5. floor/div/rem/pow only after correctness matrix is complete.

## Patch 5 — RIF-008 artifact parity

Do not leave this until the catalog is large.

Primary files:

- `telos-core/src/artifact/instruction.rs`;
- portable instruction DTO definitions in `telos-compiler-artifact`;
- `telos-core/src/artifact/validate.rs`;
- `telos-core/src/modules/materialize.rs`;
- parity/source-free tests.

Portable artifacts carry stable intrinsic identity + stable callable/authority facts. They never carry VM-local generation, ObjRef, class IDs or function pointers.

## Patch 6 — immediate-value intrinsics

Implement RIF-004 after numeric infrastructure is stable.

Start with Option tag tests and Char/Bool trivial operations where the representation helper is already canonical.

## Patch 7 — structural stdlib kernels

Implement RIF-005:

- String byte count/equality/access;
- List/Array/Slice/Vector/Tuple/Bytes size/index.

Measure before adding mutation.

## Patch 8 — source-wrapper elimination

Implement RIF-006 only after a checker-owned wrapper-equivalence certificate exists.

No AST pattern matching in `telos-core`.

## Patch 9 — protocol kernel specialization

RIF-007: iterator/hash/equality witness specialization.

This should reuse exact conformance/target evidence rather than introduce protocol-specific lookup systems.

## Interaction with runtime-opt ordering

Recommended combined campaign:

```text
RTO-001
 -> RTO-002 prepared invoke sites
 -> RIF-001 / RIF-002 substrate
 -> RTO-003 == RIF-003 first Int slice
 -> RTO-005 / RTO-006 where Ecom counters justify
 -> RTO-004 selected activation
 -> expand RIF catalog from evidence
 -> reprofile before RTO-010/RTO-011/JIT work
```
