# Implementation requirements

## R0 - Foundational invariants

- semantic identity domains are nominally distinct;
- parser IDs never masquerade as semantic IDs;
- source provenance is retained where diagnostics/tooling need it;
- canonical type identity follows validated formation/normalization;
- solver-local variables never enter the canonical type store;
- unsupported/resource-exhausted queries block rather than fabricate facts;
- published diagnostics and summaries are deterministic.

## R1 - Package and module ingestion

Accept a module graph with stable logical paths and parsed/source products. Detect duplicate modules, missing dependencies and invalid imports. Legal cycles require deterministic SCC processing.

## R2 - Declaration formation

Form declaration heads before bodies for nominal declarations, data/variants, module functions, implementations/conformances, type declarations and required members. Identity cannot be name-only.

## R3 - Scope and name resolution

Build lexical scopes with explicit parents, imports and bindings. Distinguish not-found, ambiguous, inaccessible and wrong-namespace outcomes.

## R4 - Type elaboration

Translate parser `TypeSyntax` under an explicit environment. Initial subset: nominal names/applications, type parameters, tuples, union/intersection, callable, records/rows, existentials and supported projections. Inference holes remain noncanonical terms. Unsupported forms are explicit.

## R5 - Canonical type store

Canonical construction normalizes required forms, rejects malformed shapes, preserves semantic domain distinctions and deterministically orders commutative members. Instrument allocations, interning hits/misses and normalization expansion.

## R6 - Type relations

Implement in layers: identity/equivalence; special types; nominal inheritance; union/intersection; tuple/callable; records/rows; generic applications/variance; existential/conformance/projections. Every recursive relation is budgeted/cancellable.

## R7 - Constraints and inference

Use query/session-local terms, fresh variables, constraints and solver state. Initial constraints: equality, subtype and conformance. Require occurs checks, rigid variables and deterministic solution ordering before advanced packs/families.

## R8 - Body checking

C5 adds literals, names, member access, calls, bindings, returns, branches, blocks, patterns and selected collection forms. Prefer sparse typed products to cloning syntax trees.

## R9 - Callable and dispatch integration

Call checking consumes canonical callable/family authority. Generic inference, labels, receiver type and result projection belong to one analysis path.

## R10 - Diagnostics and explanations

Diagnostics have stable code, severity, primary span, optional related spans and structured context. Identity must not depend on rendered English.

## R11 - Query and incremental model

Major products need explicit keys and dependencies. C6 adds memoization, fingerprints, green reuse and invalidation. Query cycles need declared policy.

## R12 - Correctness testing

Every semantic algorithm needs focused tests, law/property workloads where applicable, negative tests, malformed-input tests, deterministic-repeat tests and differential tests on a shared subset.

## R13 - Performance and resource governance

Measure canonical type count, relation count/cache hits, relation depth, constraint count/iterations, semantic allocations, package wall time and incremental recomputation after controlled edits.

## R14 - Stress and self-hosting

Progress from fixtures to parser, HTTP, ecom and finally semantic self-analysis. Self-analysis must be repeatable and deterministic.
