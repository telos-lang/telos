# Type-system stabilization

> [T0232 — Qualify type operations and reflection across source and artifacts](../../../tasks/open/lang.type-operations-and-reflection.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Status: repository-grounded planning workspace; not a second normative specification or implementation lifecycle.

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/const-data`  
Branch at baseline: `feat/const-data`  
Baseline HEAD: `d7cde8d1c`

The checkout is intentionally treated as shared and dirty. Concurrent work is active in callable/dispatch/reflection, matching, collections, data/exact cases, AST syntax, artifacts, CLI, Universe source, and generated artifacts. This plan must preserve those boundaries.

## Mission

Bring Telos's canonical type system to a functional, portable, internally coherent, and stable state across:

- semantic type identity and subtype/equivalence;
- union/intersection algebra and normalization;
- kinded static computation and first-class reified type values;
- rigid/local proof types;
- runtime type metadata and membership;
- `TypeDescriptor` reflection and canonicalization;
- semantic and executable artifacts;
- compiler-owned TypeForm operations and exact callable authority;
- `SubtypeOf<B>`, `TestOf<B>`, and runtime-selected membership;
- source-denied execution;
- performance/resource governance;
- integration through substantial Telos packages.

The target is not "the current failing test passes." The target is one type system whose semantic facts survive every representation boundary without changing meaning.

> **Core rule:** canonical semantic identity and the canonical membership relation are the authority. Static evaluation, reflection, runtime metadata, artifacts, and VM instructions project that authority; none may create a parallel type algebra.

## Normative authority

This workspace is subordinate to `docs/spec/`. In particular:

- `docs/spec/lang/typing/type/type.intersection.md` owns T0500–T0515.
- `docs/spec/lang/typing/type/type.normalization.md` owns normalization laws including T0961–T0966 and T0970–T0975.
- `docs/spec/lang/typing/type-values.md` owns the public TypeForm/SubtypeOf/TestOf/Narrow vocabulary.
- `docs/spec/lang/typing/type/type.type-value.md` owns runtime type-value coherence and the membership-kernel laws.
- `docs/spec/lang/typing/type-tests.md` owns executable membership behavior.
- `docs/spec/lang/reflection/descriptor-canonicalization.md` owns descriptor representation/canonicalization requirements.

Do not edit a specification merely to make the current implementation pass.

## Repository facts driving the plan

The current implementation already contains substantial machinery:

- `TypeData::Intersection`, `LocalType::Intersection`, `TypeNode::Intersection`, and `RuntimeOverlayTypeNode::Intersection`;
- bounded semantic intersection, equality, and hashing in `telos-semantic/src/types/type_form_identity.rs`;
- runtime intersection in `telos-core/src/typing/membership.rs`;
- `RuntimeTypeIntersection` executable bytecode and V27 / ABI17 compatibility guards;
- V26 TypeForm equality/hash portable execution;
- V27 source-denied runtime intersection integration coverage;
- `TypeDescriptor.Intersection` source and runtime projection/materialization paths;
- `TestOf<B>` carrier operations and runtime membership infrastructure.

But the tree is not currently buildable in the focused verification path. The first live test attempt fails compilation because `LocalType::Intersection` was added without complete consumer coverage. Confirmed missing exhaustiveness exists in:

- `telos-semantic/src/artifact/export/proof.rs`;
- `telos-semantic/src/artifact/roots.rs`;
- `telos-semantic/src/checker/context.rs`;
- `telos-semantic/src/conformance_identity.rs`;
- `telos-semantic/src/types/proof.rs`.

This is the first implementation checkpoint.

The static evaluator also exposes an architectural asymmetry: `OperationalNode::ReifyKindedResult` explicitly adapts a kinded result to a first-class TypeForm value, while `StaticBinaryOp::TypeIntersection` currently converts a value-level result back to the evaluator's kinded-result register implicitly via `source_eval_lane`. This plan treats that as transitional plumbing to be generalized, not as the final lane model.

## Program architecture

```text
source/type-level expression
        |
        v
semantic type formation + relation/proof authority
        |
        +--> LocalType / proof-local representations
        |
        +--> canonical TypeData
        |
        +--> static operational IR
        |       |
        |       +--> kinded term
        |       +--> first-class TypeForm value
        |       +--> residual/symbolic result
        |
        +--> semantic artifact TypeV1
        |
        +--> runtime metadata TypeNode / overlay
        |       |
        |       +--> reflection TypeDescriptor
        |       +--> membership / relation kernels
        |
        +--> executable bytecode / portable image
                |
                v
               VM
```

Every arrow above is a semantic preservation boundary and therefore a verification boundary.

## Checkpoint sequence

| Checkpoint | Purpose | Exit condition |
|---|---|---|
| [C0](checkpoints/C0-representation-closure.md) | restore exhaustive representation support and buildability | focused crates compile; all new intersection variants classified |
| [C1](checkpoints/C1-static-kinded-execution.md) | make kinded/value/residual execution compositional | static TypeForm algebra works without operator-specific result-lane hacks |
| [C2](checkpoints/C2-type-algebra-identity.md) | complete identity, normalization, proof and solver coherence | intersection laws + equality/hash invariants pass |
| [C3](checkpoints/C3-reflection-artifacts.md) | close metadata, reflection, import/export, relocation | canonical round trips and malformed-artifact rejection pass |
| [C4](checkpoints/C4-membership-narrowing.md) | complete runtime testability and narrowing | one membership kernel; admission matrix closed for supported forms |
| [C5](checkpoints/C5-portable-execution.md) | certify source-denied executable behavior | V24–V27 compatibility + V26/V27 execution proofs green |
| [C6](checkpoints/C6-performance-integration.md) | stabilize performance and real packages | budgets/benchmarks and integration packages pass |

C0 is intentionally first because the current semantic crate cannot reach focused runtime/static verification until representation consumers compile.

## Reading order

1. [STATUS](STATUS.md)
2. [DECISIONS](DECISIONS.md)
3. [QUESTIONS](QUESTIONS.md)
4. [Current implementation state](analysis/current-state.md)
5. [Gap ledger](analysis/gap-ledger.md)
6. [Requirements traceability](analysis/requirements-traceability.md)
7. [Invariants](architecture/invariants.md)
8. [Pipeline](architecture/pipeline.md)
9. [Implementation map](architecture/implementation-map.md)
10. [Checkpoint sequence](checkpoints/README.md)
11. [Verification matrix](verification/matrix.md)
12. [Implementation execution map](implementation/README.md)
13. [Baseline evidence](../../../logs/planning/language/typing/evidence/baseline.txt)

## Completion definition

This program is complete only when:

- all supported type representations have complete consumer coverage;
- intersection satisfies T0500–T0515 semantically, independent of representation;
- normalization obeys deterministic, terminating, non-explosive canonicalization requirements;
- TypeForm equality and hash are lawful across proper and higher-kinded forms;
- kinded static computations compose through explicit, checked representation boundaries;
- runtime reflection and artifacts preserve canonical semantic identity rather than local IDs;
- executable membership uses one certified kernel;
- unsupported runtime-test targets fail closed;
- source-denied V26/V27 artifacts execute without source consultation;
- resource exhaustion never manufactures semantic facts;
- Universe/native/generated artifacts are regenerated only after source/schema stabilization;
- focused and full relevant crate suites are green;
- `packages/http`, `packages/telos-parser`, and `examples/ecom` compile and execute their intended verification workloads;
- temporary diagnostics and investigation-only instrumentation are removed or intentionally productized.

When implementation is accepted, promote/link the accepted execution record into `docs/implementation/` under its lifecycle conventions.
