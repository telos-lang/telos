# Implementation sequence

The sequence deliberately separates metadata/proof, execution, portability and expansion.

## Patch 0 — counters and site census

Owner: RTO-001.

Add/confirm counters for:

- operator by kind;
- single-candidate vs two-candidate plan;
- `CandidateBinding::Exact` vs `Virtual`;
- entry/result/decline evidence;
- native typed-arm identity;
- immediate Int/Float representation frequency;
- TryInvokeExact executions;
- method/native activations.

Exit gate: choose one exact operation from evidence.

## Patch 1 — common operation vocabulary

Files:

- `telos-common/src/runtime_intrinsic.rs`;
- `telos-common/src/lib.rs`.

Implement:

- `RuntimeIntrinsicOperation`;
- `RuntimeIntrinsicFastShape`;
- documentation/tests for stable operation/shape mapping.

Only include operations needed by near-term patches; do not predeclare hundreds of unused IDs.

## Patch 2 — native metadata and catalog binding

Files:

- `telos-native-meta/src/primitive.rs`;
- `telos-native-macros/src/lib.rs`;
- `telos-native-surface-gen/src/main.rs`;
- `telos-native-surface/src/lib.rs`;
- chosen primitive in `telos-core/src/primitive/number.rs`.

Implement:

- `runtime_intrinsic` field;
- macro/generator support;
- catalog accessor;
- fingerprint participation;
- validation;
- annotate exact typed arm(s) of chosen operation.

Exit gate: exact `PrimitiveKey` deterministically maps to operation.

## Patch 3 — semantic registry and lowering proof

Files:

- new `telos-semantic/src/runtime_intrinsic.rs`;
- bilateral analysis/checker publication code;
- `telos-core/src/modules/semantic_lowering.rs`.

Implement:

- registry from native surface;
- first eligibility function;
- `RuntimeIntrinsicLoweringSpec`;
- `ModuleLoweringSemantics.runtime_intrinsics`.

First eligibility is exact/single-orientation only.

Exit gate: focused semantic test shows one canonical numeric site gets a row and negative sites do not.

## Patch 4 — executable site and kernel factorization

Files:

- `telos-core/src/chunk.rs`;
- chosen numeric primitive module.

Implement:

- `ExecutableRuntimeIntrinsicSite`;
- semantic-pool vector/add/get;
- extract exact immediate Int helper from chosen primitive;
- ordinary primitive calls same helper.

No new bytecode yet if review scope benefits from splitting.

## Patch 5 — bytecode and VM execution

Files:

- `telos-core/src/bytecode.rs`;
- `telos-core/src/vm/dispatch.rs`;
- recommended runtime intrinsic helper module;
- `telos-core/src/disasm.rs`.

Implement:

- `TryRuntimeIntrinsic`;
- `RuntimeIntrinsic`;
- representation guard;
- chosen operation kernel dispatch;
- counters.

Exit gate: unit-constructed chunk can execute hit/miss semantics without artifact persistence.

## Patch 6 — compiler integration

File:

- `telos-core/src/compiler/lib/expr.rs`.

Modify only the one-orientation branch.

Emit:

```text
GetLocal receiver
GetLocal argument
TryRuntimeIntrinsic
Jump success
generic:
  existing emit_bilateral_candidate
...
```

Exit gate:

- source operands evaluated once;
- immediate Int hit uses intrinsic;
- LargeInt miss uses generic candidate;
- custom/reflected sites remain unchanged.

## Patch 7 — executable persistence V33/V19

Files:

- `telos-compiler-artifact/src/executable/{mod,instruction,semantic,image,compatibility}.rs`;
- `telos-core/src/artifact/{instruction,semantic,validate,semantic_materialize}.rs`;
- helper literals/tests.

Implement all requirements in [ARTIFACT-CONTRACT.md](ARTIFACT-CONTRACT.md).

Do not merge source-only optimization before this patch is complete if normal package execution is artifact-centered.

## Patch 8 — first performance decision

Run:

- exact operation microbenchmark;
- Ecom fiscal;
- pricing regression controls;
- structural counter comparison.

Decision:

```text
semantic correct + structural removal + measurable speedup
    -> keep and expand

semantic correct + structural removal + timing neutral
    -> retain only if shared substrate cost is negligible and next measured
       family depends on it

no structural removal / regression
    -> fix or revert before catalog expansion
```

## Patch 9 — Float/Float

Add:

- `FloatFloat` fast shape;
- Number operation kernels for add/mul first;
- Float predicate unary sites after generic call-site integration exists.

Test NaN, signed zero, infinities, subnormals.

## Patch 10 — mixed Number

Add only after deciding LargeInt policy.

First mixed lane may be:

```text
ImmediateInt × Float
Float × ImmediateInt
```

LargeInt mixed inputs miss to generic semantics.

## Patch 11 — immediate/structural stdlib

Implement RIF-004 and RIF-005 according to counters.

## Patch 12 — certified source wrappers

Implement RIF-006 only with a durable body/equivalence certificate.

## Patch 13 — protocol specialization

RIF-007 after RTO-004 target/conformance architecture is stable.

## Review discipline

Each patch should include:

- source map touched;
- semantic invariant;
- portable impact;
- negative tests;
- structural counter expectation;
- explicit non-goals.

Avoid one mega-patch that changes semantic proof, bytecode ABI, numeric kernels, artifact schema, and a large intrinsic catalog simultaneously.
