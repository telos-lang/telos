# Telos semantic package

Status: repository-grounded planning and source-draft workspace for the future self-hosted semantic frontend.

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/const-data`  
Branch at baseline: `feat/const-data`  
Baseline HEAD: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`  
Baseline dirty entries: 124

The implementation has been promoted to `packages/telos-semantic`. This plan remains the design, implementation and verification record for that package; the unified parser and semantic entry point is `packages/telos`.

## Mission

Design and implement `packages/telos-semantic`, namespace `telos_semantic`: a substantial pure-Telos semantic analysis library consuming `telos-parser` syntax and incrementally growing into the semantic frontend of the self-hosted compiler.

The package has three simultaneous purposes:

1. **Compiler architecture** - establish a Telos-owned semantic IR, declaration model, type kernel, relation engine, constraint solver, diagnostics and query boundary.
2. **Language stress test** - exercise Telos with recursive ADTs, generic collections, typed IDs, structural types, inference, graph algorithms and package-scale analysis.
3. **Self-hosting path** - compare against the Rust `telos-semantic` authority until the Telos implementation can replace subsystems deliberately.

> Core rule: this package models compiler semantics. It is not a second reflective runtime typing library and is not a mechanical Rust transliteration.

## Authority boundary

- `docs/spec/` remains normative language authority.
- root `telos-semantic/` remains current compiler-authoritative Rust implementation.
- `packages/telos-parser/` owns source syntax and parsing.
- future `packages/telos-semantic/` owns self-hosted semantic analysis.
- reflective typing owns first-class type metadata, not compiler semantic IR.
- this plan owns implementation research, staged source and verification requirements only.

## Compiler boundary

```text
source files
    |
    v
packages/telos-parser
    |
    v
packages/telos-semantic
    |
    +-- package/module graph
    +-- declarations/scopes/references
    +-- type elaboration
    +-- canonical semantic type store
    +-- relations/conformance
    +-- constraints/inference
    +-- expression/call/pattern checking
    +-- diagnostics/explanations
    +-- query products/dependencies
    |
    v
future compiler IR / lowering / artifacts
```

Parser nodes remain syntax. Semantic products retain source provenance but never rewrite parser syntax in place.

## First useful product

The first useful version is a whole-package semantic index. It loads parsed modules, assigns semantic identities, builds lexical scopes, resolves imports and type names, elaborates source type syntax into canonical semantic types, answers basic type relations and emits deterministic source-ranged diagnostics.

## Checkpoint sequence

| Checkpoint | Purpose | Exit condition |
|---|---|---|
| C0 | skeleton + invariants | candidate layout and source exist; syntax-audited; core model reviewed |
| C1 | semantic indexing | parser package indexed deterministically without body typing |
| C2 | type elaboration | supported TypeSyntax forms elaborate to canonical types |
| C3 | relation kernel | equivalence/subtype/normalization laws pass |
| C4 | constraints + inference | generic inference subset works with solver-local variables |
| C5 | body checking | representative expressions/calls/patterns produce typed products |
| C6 | incremental queries | reuse and invalidation are correct and measurable |
| C7 | differential parity | supported summaries compare against Rust authority |
| C8 | self-analysis | parser, HTTP, ecom and telos-semantic analyze within budgets |

## Reading order

1. [STATUS](STATUS.md)
2. [DECISIONS](DECISIONS.md)
3. [QUESTIONS](QUESTIONS.md)
4. [Current state](analysis/current-state.md)
5. [Implementation requirements](analysis/implementation-requirements.md)
6. [Architecture](architecture/overview.md)
7. [Semantic model](architecture/semantic-model.md)
8. [Query model](architecture/query-model.md)
9. [Package layout](architecture/package-layout.md)
10. [Style and patterns](architecture/style-and-patterns.md)
11. [Execution plan](implementation/README.md)
12. [Checkpoints](checkpoints/README.md)
13. [Verification](verification/README.md)
14. [Verification matrix](verification/matrix.md)
15. [Candidate source](source/README.md)

## Source modernization

Follow [the modernization workstream](modernization/README.md) alongside the semantic checkpoints. New feature work must use idiomatic, typed Telos rather than propagate mechanical indexed traversal. Package source changes now land in `packages/telos-semantic`; this plan records the remaining gates and evidence.

## Completion definition

The promoted package must build deterministic semantic products from parser input, elaborate the supported type surface, perform canonical relations and inference without representation leaks, check the selected executable subset, emit stable diagnostics, update incrementally with bounded invalidation, and analyze itself plus representative large packages. Unsupported semantics, blocked queries and genuine disagreements must remain distinguishable. Resource exhaustion may block a fact but never manufacture one.
