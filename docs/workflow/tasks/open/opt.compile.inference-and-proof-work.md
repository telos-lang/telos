---
ticket_code: T0039
---

# opt.compile.inference-and-proof-work — Reduce redundant generic inference, substitution and proof work

Priority: P1 (promote based on measured compile hot paths) | State: OPEN | Classification: algorithmic risk/source review anchors; no current matched hot-path profile | Workstream: T40.4–T40.6 | Depends on: opt.runtime.observability-and-performance-qualification attribution; coordinate opt.compile.incremental-query-locality and opt.compile.static-evaluation-reuse-and-cost.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

Generic constraints, constructor candidate enumeration, substitution, normalization and conformance search are closely coupled. Expensive proof work can be amplified by repeated query replay; opt.compile.incremental-query-locality owns scheduling, this ticket owns work within one analysis.

- `checker/inference.rs::add_constraint_with_support`, `type_id_to_inference_with_rows`, `enumerate_constructor_positions` (~2374), `synthesize_constructor_candidate`, `solve` (~2722), `solve_with_control` are concrete investigation sites. Candidate enumeration may be combinatorial in ambiguous binder positions; prove actual input/candidate counts and early bounds before optimizing.
- `types/substitution.rs`, `types/specialization.rs`, `types/projection.rs`, `generic_evidence.rs::prove_constraint` (~1062), `checker/call.rs` repeatedly translate and specialize types in the general algorithm. Existing frozen substitutions and budgeted operations must be reused. The audit does not establish that every translation is redundant.
- `ConformanceProofContext` is authority-sensitive; associated and conditional evidence may vary with substitution, exact Self, trait bounds and loaded implementations. A universal global cache risks stale proof reuse or quadratic memory.
- Speculative failed overload/solver candidates can create intermediate canonical data. Quantify transient intern growth and physical COW before proposing scratch arenas.

## Implementation scope

1. Profile candidate counts, constraints generated/visited, solver rounds, repeated type/row traversal, substitution node allocations, conformance attempts and projection reductions using existing PerfCounter and QueryBudget infrastructure.
2. Choose measured high-impact cases. Index candidate selection by canonical selector/owner/head/arity before solving, prune impossible positions early with sound constraints, reuse canonical known bindings, deduplicate equivalent obligations while preserving origin/explanation roots.
3. Reuse unchanged substitution subgraphs, exact associated reductions and proof products within an authority-compatible scope. Separate temporary inference variables from committed canonical results; failed candidate work must not permanently retain scratch unnecessarily.
4. Bound recursive search, repeated/cyclic edges and intermediate allocations using shared parent budgets and cancellation. Respect semantic outcome categories, relation-invariant diagnostics and exact evidence. Do not turn failed/blocked proofs into negative cached decisions.
5. Coordinate runtime/shared proof algorithm changes with opt.call.preparation-and-conformance-reuse and opt.runtime.type-relations-and-membership; no duplicate kernel.

## Acceptance

- Demonstrate reduced relevant candidate/constraint/relation/allocation counts on pinned representative fixtures and a heavy-package compile; include negative/ambiguous/unsatisfied constraints, associated families, rows, higher-kinded/value parameters, exact variants and derived conformance.
- Preserve canonical specialization/evidence, expected diagnostics and source/artifact parity. Compare with previous algorithm on adversarial and normal inputs.
- Censored budget failures stay distinct from rejection. No blanket budget increases. Retained transient-node growth bounded or accounted for. Report measured gains separately from hypotheses.

## Recommended design — bounded local solving with exact evidence

### Establish cost before introducing new caches

The solver's cost is a function of relevant constraints, variables, candidate shapes, graph edges and proof alternatives, not just number of source declarations. Inference already tracks constraint origin, role and support; deduplicating obligations without carrying that attribution would alter diagnostics. Candidate enumeration in checker/inference.rs:2374 must be profiled with formal/actual binder counts, number of position combinations, early rejection reasons and allocation. Do not assert combinatorial explosion merely from a recursive function.

Use a per-call or per-query work ledger: candidate discovered/attempted/rejected, distinct obligation keys, visits, substitution input/output nodes, relation pairs, projection attempts, conformance heads examined, active cycles and scratch bytes. Record useful distributions by callable and input shape; aggregate counters alone may hide a single pathological expression.

### Proposed solver structure

```text
exact callable and relevant candidate index
  → binder/arity/kind/known-shape admission
  → candidate-local constraint graph
  → canonical substitutions and worklist
  → bounded proof / associated reduction
  → completed exact evidence + diagnostic provenance
```

Early candidate filtering must use facts that cannot exclude an otherwise valid overload. In particular do not reject open row/pack shapes, optional/default/rest lanes or higher-kinded constructor arguments based on naive fixed arity. Preserve left/right and direct/reflected operator selection. Index by existing canonical owner/selector/head products, not display names.

Within a candidate, canonicalize obligation keys using solver-local variable identity, direction, mode, scope and normalized operands; merge provenance/support edges on identical obligation rather than dropping origin. Requeue only when a relevant variable bound or evidence dependency changes. Use SCC handling for cyclic constraints and distinguish no progress, ambiguity, underconstraint, proof failure and resource exhaustion. Do not use global union-find to unify subtype/equivalence indiscriminately; variance, row remainder and directional bounds matter.

### Substitution and proof reuse

Existing types/substitution.rs frozen substitution API and TypeStore persistent prefixes are the anchors. Return the original type ID for unchanged subgraphs where lineage permits, memoize recursive substitution by exact input node + immutable substitution identity + binder scope/shift/renaming mode, and preserve capture avoidance. Include static value/type arguments, row tails, scoped lambda binders, Self, associated projections and exact case payload. A digest is only an accelerator unless collision-safe canonical comparison follows.

ConformanceProofContext is sensitive to trait headers, conformance index, witness plans, derived rules, hierarchy, substitution and assumed evidence. Prefer query-local memoization of definitive proof products first; shared caching only when dependency provenance is explicit. GenericConformanceProof distinguishes Missing, Ambiguous, Incomplete, CoherenceConflict, Unknown, Blocked, Dynamic, Cancelled, BudgetExceeded and InternalFailure. None may be silently collapsed to a successful or negative result. Caching a Missing outcome requires a complete, unchanged search authority; initially cache only proven complete products. opt.call.preparation-and-conformance-reuse owns executable witness reuse.

### Speculation and resources

Investigate whether failed overload candidates mutate canonical stores or only persistent local forks. If measurable retention exists, use candidate-local scratch/fork and import only selected canonical results with full stable remapping. Never publish provisional IDs from rejected forks. Preserve shared frozen prefix and paired static values; no full deep copy for every candidate. Shared parent budget charges actual candidate enumeration, edge visits, relation pairs, allocation and nested conformance/normalization. Distinguish logical proof work from physical memo reuse where semantics require cost replay. No recursion-depth-only policy for broad shallow graphs.

### Implementation and tests

1. Instrument and rank actual hot fixtures; choose the largest independently correct improvement rather than build a universal cache.
2. Implement admission/index filtering or obligation deduplication with reference/optimized differential fixtures, preserving exact selected callable and explanation roots.
3. Implement local substitution sharing and projection/proof reuse, including negative and budget cases; only then consider longer-lived memo products.
4. Add adversarial scaling for ambiguous binder positions, many irrelevant heads, diamond/shared type DAGs, recursive associated projection, wide union and row/pack shapes. Compare work vs relevant input, not just elapsed time.
5. Recheck source/portable canonical evidence and runtime consumers; add fixtures with explicit value parameters, exact ADT cases, conditional/derived witnesses, higher-kinded lambdas, self/class-side specialization and cross-module imports. Record selected candidate, substitutions, obligations, diagnostic class and budget result. If observed cost remains low relative to replay, leave this ticket's further speculative work deferred and document why.


## 2026-12-03 architecture verification

**Verdict: PARTIALLY CONFIRMED.**

Most of the broad inference/proof ticket still NEEDS MEASUREMENT. `ConformanceProofContext` already owns a recursive proof memo table, so repeated recursive conformance work cannot be inferred merely from multiple `prove_constraint` call sites. No current profile ranks substitution, projection or proof search as a dominant compiler cost.

One independent algorithmic defect is source-confirmed: `InferenceSession::select_constructor_positions` calls `enumerate_constructor_positions` to materialize every increasing choice of `formal_len` positions from `actual_len` slots, then filters the complete candidate vector. This has Θ(C(n,k)·k) candidate materialization in the unconstrained shape, with exponential central-binomial growth. The semantic result only distinguishes one viable embedding, multiple/ambiguous embeddings, and the established all-unknown trailing convention.

That defect is split into opt.semantic.constructor-position-uniqueness. The remainder of opt.compile.inference-and-proof-work stays measurement-driven; do not generalize opt.semantic.constructor-position-uniqueness into a global proof-cache project.

See `../audits/2026-12-03-architecture-verification/compiler-architecture.md`.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.semantic.definitive-relation-scope](../closed/opt.semantic.definitive-relation-scope.md), [opt.semantic.historical-binder-index](../closed/opt.semantic.historical-binder-index.md), [opt.semantic.row-streaming-diff](opt.semantic.row-streaming-diff.md), [opt.compile.remaining-hotspots-and-deferrals](opt.compile.remaining-hotspots-and-deferrals.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Worklist and local provenance mechanisms exist. Investigate remaining repeated relation/projection/proof work using matched counters; keep proof terminals and exact dependencies intact.

Source anchors: `telos-semantic/src/checker/inference.rs::unify_terms, edge_worklist_quiescence_oracle_and_differential_parity`; `telos-semantic/src/db/query.rs::refresh_generic_conformance_root`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
