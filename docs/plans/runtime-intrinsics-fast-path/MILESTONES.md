# Milestones and exit criteria

## M0 — Attribution complete

Deliverable:

- measured candidate frequency;
- exact/virtual/single/two-candidate breakdown;
- chosen first operation.

Exit:

- no selection based only on intuition.

## M1 — Canonical intrinsic identity exists

Deliverable:

- common operation vocabulary;
- native metadata mapping;
- catalog validation/fingerprint coverage.

Exit:

- one exact `PrimitiveKey` maps to one operation;
- wrong arm/arity mapping fails validation.

## M2 — Semantic proof published

Deliverable:

- semantic registry;
- lowering spec;
- one positive and multiple negative sites.

Exit:

- compiler can consume a proof without re-running semantic resolution.

## M3 — In-memory fast execution works

Deliverable:

- executable site;
- `TryRuntimeIntrinsic`;
- canonical kernel factorization;
- VM hit/miss tests.

Exit:

- hit performs zero method lookup/activation;
- miss preserves operands and generic behavior.

## M4 — Compiler emits fast path

Deliverable:

- insertion into single-orientation bilateral path.

Exit:

- immediate Int path disassembles to `TryRuntimeIntrinsic`;
- LargeInt/custom/reflected paths retain generic semantics.

## M5 — Portable execution parity

Deliverable:

- V33/V19 artifact support;
- admission validation;
- source-free execution.

Exit:

- source and artifact executions produce the same intrinsic site and semantics;
- forged rows are rejected.

## M6 — First performance decision

Deliverable:

- microbenchmark;
- Ecom fiscal;
- counters;
- release timing.

Exit:

- decision to keep/alter/revert first operation is documented.

## M7 — Float numeric expansion

Deliverable:

- Float×Float arithmetic and at least one unary predicate if measured.

Exit:

- complete IEEE edge differential suite;
- structural activation elimination.

## M8 — Standard library structural expansion

Deliverable:

- measured String/collection/immediate-value operations.

Exit:

- no ad hoc selector recognition;
- every operation uses the shared site/bytecode/kernel infrastructure.

## M9 — Source wrapper certification

Deliverable:

- one canonical source wrapper compiled directly to an existing runtime intrinsic.

Exit:

- body change invalidates certificate;
- no AST-text peephole in `telos-core`.

## M10 — Protocol specialization review

Only start if profiling after M8 shows iterator/hash/equality dispatch remains material.
