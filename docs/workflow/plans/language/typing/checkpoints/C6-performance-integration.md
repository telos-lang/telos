# C6 — Performance and integration

## Objective

Prove the completed type system is bounded, practical, and compatible with substantial Telos code.

## Resource governance

For subtype, equivalence, equality, hash, union, intersection, and membership:

- query-step budget;
- cancellation;
- recursion/depth limit;
- semantic/allocation byte limits;
- cycle/shared-graph handling;
- no conversion of exhaustion to false;
- bounded cache growth.

## Complexity workloads

Benchmark or instrument:

- repeated nominal equality/hash;
- large shared applied graphs;
- nested repeated unions;
- nested repeated intersections;
- antichain absorption with many inheritance edges;
- repeated descriptor materialization;
- runtime-generated overlay type forms;
- artifact load/relocation of large type graphs;
- `Map<Type, _>` / keyed collection behavior where supported.

Look specifically for repeated relation queries in semantic antichain formation and pathological descriptor reconstruction.

## Integration packages

### packages/http

Compile/test/run relevant package entry points. Exercise imported metadata, generics, traits/callables, collections and runtime execution.

### packages/telos-parser

Compile/test/run. Exercise recursive algebraic data, exact cases, pattern/match machinery, generic sequences and higher-order callables.

### examples/ecom

Compile and run expected workload. Exercise cross-module domain models, generics, dispatch, collections and artifacts.

Failures must be attributed to this plan or to parallel matching/callable/collection/data work. Do not patch unrelated subsystems merely to make a gate green.

## Final generation sequence

1. finish semantic/type metadata;
2. finish static operational schema;
3. finish executable compatibility;
4. regenerate native surface if required;
5. regenerate `artifacts/universe.telosc`;
6. validate generator/fingerprint coherence;
7. rerun source-denied tests;
8. rerun package gates.

## Cleanup

Remove or intentionally productize:

- `TELOS_DEBUG_TYPEFORM`;
- ad-hoc `eprintln!`;
- temporary investigation traces;
- weakened assertions;
- stale plan assumptions.

## Exit criteria

No known pathological resource behavior in supported workloads, all relevant full suites pass, representative packages execute, and final generated state matches source/schema fingerprints.
