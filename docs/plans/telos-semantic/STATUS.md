# Status

## Phase

**C1 substantially implemented; C2 substantially implemented; first C3 relation slice implemented in staged source.**

Baseline planning checkout: `feat/const-data` at `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, shared dirty worktree.

Production `packages/telos-semantic` has still not been created. All candidate source remains under `source/packages/telos-semantic/`.

## Verified state

The complete staged source currently passes the repository parser-level source audit:

```text
30 files, 0 syntax diagnostics
```

This is a source-syntax result, not a semantic compilation result.

A staged `archon check` reaches the toolchain bootstrap but is blocked before checking this package because the checkout's `artifacts/universe.telosc` has:

```text
semantic_model_version: found 1, expected 2
```

No shared Universe artifact has been regenerated in this dirty worktree. Runtime tests therefore remain unexecuted.

## C1 — semantic indexing

Implemented in staged source:

- parsed-module input boundary using `ParseOutput<List<ItemId>>`;
- project-relative semantic module paths and package/module source roles;
- canonical relative-import rule matching current `telos-modules`;
- deterministic module processing order;
- generation-wide declaration/scope/type-parameter identity allocation;
- declaration heads before bodies;
- anonymous implementation declarations without fabricated names;
- declaration source provenance retaining both inner declaration and outer attributed item;
- declaration-owned generic parameter identities, variance, pack mode and classifier category;
- root lexical scopes with distinct Value / Type / Member / Module namespaces;
- module dependency edges;
- directly exported declarations;
- local selective imports;
- whole-module aliases as module-valued bindings;
- `export (...)`, reexport and expose propagation through a bounded monotone module-surface fixpoint;
- package-wide declaration table separate from module-local lexical visibility;
- workspace-wide shared allocator across multiple package indexes.

Still open in C1:

- external dependency-package resolution;
- selector-qualified module selections;
- exported top-level bindings and full callable-family publication;
- visibility/access-control policy beyond direct export publication;
- stable cross-generation declaration keys.

## C2 — canonical type model and elaboration

Implemented in staged source:

- canonical `TypeStore` plus canonical record-row storage;
- allocation-independent structural keys;
- interning instrumentation;
- structural union/intersection flattening, ordering, idempotence and top/bottom identities;
- declaration-owned type parameters;
- proper-Type generic applications with exact arity;
- explicit blocking of static-domain, pack and higher-kinded applications;
- labeled closed tuples;
- labeled closed callables;
- closed identifier-keyed records;
- explicit typed-key record tails;
- duplicate-field rejection;
- local and selectively imported nominal type lookup;
- explicit blocked/invalid outcomes rather than fallthrough.

Intentionally blocked until authority exists:

- zero-tuple / canonical `Unit`;
- default open-row `FieldKey`;
- computed/static record keys;
- tuple/callable pack remainders;
- type aliases as recursive semantic definitions;
- trait/protocol existentials and conformance;
- associated/type-member projections;
- static type arguments and higher-kinded applications.

## C3 — first relation kernel

Implemented in staged source:

- bounded relation budget;
- `Proven / Refuted / Blocked`;
- canonical identity;
- `Never` bottom and `Any` top rules;
- sound partial union/intersection proof rules;
- closed tuple covariance;
- closed callable parameter contravariance and result covariance;
- declaration-site generic variance for same-origin applications;
- explicit local superclass hierarchy derivation;
- transitive local class subtyping;
- refutation of unrelated classes only when local hierarchy authority is complete;
- generic superclass templates explicitly blocked pending substitution;
- missing hierarchy/conformance/bounds remain blocked rather than refuted.

## Current next boundary

The next major requirement is **workspace dependency and core-surface authority**.

Real packages cannot be analyzed correctly by inventing semantic identities from spellings such as `Int`, `String`, `List` or `Option`. The workspace must index dependency packages in the same identity generation and inject canonical prelude/core bindings from actual declarations.

After that boundary is designed and implemented, continue with:

1. external dependency-module linking and prelude/core bindings;
2. type-alias elaboration and substitution;
3. generic superclass templates;
4. record/pack relation completion;
5. C4 solver-local inference.
