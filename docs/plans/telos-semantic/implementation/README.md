# Implementation execution plan

## P0 - Skeleton and invariant probes

Create package facade, typed IDs, declaration/scope/type/query shapes and nominal-separation probes. Syntax-audit all files. Resolve language/compiler blockers exposed by the skeleton. Do not implement body checking.

## P1 - Package graph and declaration index

Implement package inputs, deterministic graph traversal, declaration-head formation, scope allocation, imports and declaration/type-name lookup.

Deliverable: deterministic declaration inventory for `packages/telos-parser`.

## P2 - Type elaboration

Translate the first supported `TypeSyntax` subset into canonical types under an explicit environment. Add rich row handling only after nominal/application/tuple/union/intersection/callable construction is stable.

## P3 - Canonicalization and relation kernel

Implement normalized constructors and budgeted relation algorithms. Establish law and adversarial tests before generic variance/conformance expansion.

## P4 - Constraints and inference

Add solver-local terms, fresh variables, equality/subtype constraints, occurs checks, rigidification and canonical materialization, then generic call inference.

## P5 - Body/call/pattern checking

Analyze expressions construct by construct. Calls use canonical callable/family authority rather than a new overload mechanism.

## P6 - Diagnostics and explanations

Stabilize codes, related locations, rendering and bounded explanation slices.

## P7 - Incremental query engine

Add dependency recording, fingerprints, green reuse and invalidation. Measure cold, no-change and one-edit runs.

## P8 - Differential migration and self-analysis

Compare supported products against Rust authority. Expand by disagreement category. Analyze parser, HTTP, ecom and finally `telos-semantic` itself.

## Promotion rule

Promote staged source into `packages/telos-semantic` only after P0/C0 acceptance. Production changes then carry verification evidence and status updates.
