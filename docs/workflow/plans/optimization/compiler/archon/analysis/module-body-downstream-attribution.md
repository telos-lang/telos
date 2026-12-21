# Module-body downstream callable-body attribution

Status: **SOURCE + RELEASE EVIDENCE COMPLETE TO NEXT INSTRUMENTATION BOUNDARY**

Date: 2026-12-07

No Rust implementation change is authorized by this document. It identifies the next instrumentation slice required to rank the concrete optimization mechanisms inside the dominant semantic phase.

## Executive result

`semantic.update.module_bodies` is no longer an opaque optimization target.

The nested release attribution shows that essentially the entire phase is:

```text
semantic.update.module_bodies
  -> semantic.update.callable_bodies.downstream
```

Across the focused release matrix, downstream callable-body convergence owns **98.6–99.9%** of module-body wall time.

A new `ecom` run using the exact same preserved module-body instrumentation binary confirms the result:

```text
binary SHA-256
49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278
```

Evidence:

```text
../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-ecom-module-body-attribution-release/
```

Warm `ecom`:

| Measurement | Time |
|---|---:|
| semantic.update.total | 5,050.392 ms |
| semantic.update.module_bodies | 3,619.101 ms |
| semantic.update.callable_bodies.downstream | 3,603.918 ms |
| semantic.update.module_initializers | 8.440 ms |
| semantic.update.diagnostics | 3.882 ms |
| semantic.update.module_publication_prep | 2.207 ms |
| semantic.update.module_bindings | 0.650 ms |

Downstream callable bodies therefore consume **99.58% of module-bodies** and **71.36% of total semantic update** on warm `ecom`.

## Provider time does not explain downstream wall time

Detailed query timing starts when a query fails reuse validation and the DB records recomputation start. It therefore measures provider recomputation, but not all work performed before the reuse gate.

Warm release evidence:

| Package | Downstream phase | All-phase CallableBody recompute time | Minimum time outside measured recomputation | Maximum provider share |
|---|---:|---:|---:|---:|
| cli | 1,277.107 ms | 656.701 ms | 620.406 ms | 51.4% |
| measure | 1,878.926 ms | 212.138 ms | 1,666.788 ms | 11.3% |
| weave-composable-api | 6,254.025 ms | 1,645.076 ms | 4,608.949 ms | 26.3% |
| ecom | 3,603.918 ms | 667.638 ms | 2,936.280 ms | 18.5% |

The CallableBody query metric is aggregated across the entire semantic update, including the initial body phase, so it is only an **upper bound** on provider time inside the downstream span. Consequently, on `ecom` **at least 81.5%** of the dominant downstream phase is outside measured CallableBody recomputation; the true downstream provider share is lower than or equal to 18.5%. Optimizing the body checker alone would not address most of this phase.

## Hot-path source structure

The module-body convergence loop in `telos-semantic/src/session.rs`:

1. absorbs the DB convergence frontier;
2. settles dirty witness routes/conformance heads;
3. constructs the current callable work set;
4. for every callable:
   - removes deferred ownership state;
   - constructs the body query key/currentness state;
   - clones the current callable-signature table;
   - creates a conformance semantic view;
   - creates `FormalQueryInputs`;
   - optionally replays cached body dependencies;
   - invokes either witness-body or downstream-body revalidation;
   - republishes effective callable state when body validation changes it;
   - updates participation/disposition/work-module sets;
5. absorbs the new frontier;
6. settles conformance state again;
7. tests deferred bodies for progress and repeats.

This surrounding work is inside `semantic.update.callable_bodies.downstream` but much of it is outside the query recomputation timer.

## Candidate 1 — repeated deep CallableSignatureTable snapshots

Every ordinary downstream callable currently executes:

```rust
let module_body_signature_snapshot = callable_signatures.clone();
```

Equivalent clones also exist in earlier convergence/reanalysis regions.

`CallableSignatureTable` is:

```rust
type CallableSignatureTable =
    CallableIndexedTable<CallableSemanticSignature>;
```

and `CallableIndexedTable<T>` derives `Clone` over:

- `HashMap<CallableId, T> by_id`;
- `HashMap<ModuleId, BTreeSet<CallableId>> module_callables`;
- `HashMap<CallableOwnerId, BTreeSet<CallableId>> owner_callables`;
- optional frozen/parent Arcs.

Local entries therefore clone deeply. `CallableSemanticSignature` itself owns/clones identifiers, selectors, optional generic signatures, boxed parameter arrays, declared type facts, inferred knowledge and source metadata.

The clone exists because body publication may mutate `callable_signatures`, while each provider is intended to observe one consistent signature view.

This is a credible scaling cost, but source inspection alone does not prove it owns the measured multi-second gap.

## Candidate 2 — repeated formal dependency replay

The session driver calls:

```rust
refresh_cached_body_dependencies(...)
```

before invoking the body query.

That helper calls:

```rust
try_revalidate_cached_formal_semantic_dependencies(...)
```

which:

- clones the recorded dependency edge list with `.to_vec()`;
- scans retirement/conformance conditions;
- replays every typed dependency through `ensure_formal_semantic_dependency_current_with_policy`.

Then `query_callable_body_with_requirement(...)` itself begins by calling:

```rust
ensure_cached_formal_semantic_dependencies_current(...)
```

which delegates to the same replay function again.

The first replay can make dependencies current, making the second replay cheaper, but the second still obtains and walks the retained dependency list. This is intentional correctness layering today; whether the driver can pass a typed “preflight already replayed” token into the query without weakening authority is a concrete optimization question.

This work occurs before `validate_reuse_timed` and therefore before recomputation timing starts.

## Candidate 3 — forced provisional -> refined body identity

The direct CallableBody input fingerprint contains:

```rust
has_module_value_environment: bool
```

and hashes that bit.

The initial body analysis is performed before the final checked module-value environment is installed. The module-body downstream phase later runs with:

```rust
module_values: Some(...)
```

Therefore a fresh provisional body and its refined downstream body have different direct input fingerprints even when the body never consumes any module value.

The query layer contains a special reverse optimization: a provisional request can reuse an already-existing refined product from a previous generation. But on a fresh compilation there is no refined product yet, so the downstream phase must currently refine/recompute the newly provisional analysis.

This is particularly important because exact module-value consumption is already represented in body dependencies:

```rust
SemanticDependency::ModuleStaticBindings(module)
```

The checker seeds module values into scope, but records their dependency only when the binding is actually looked up. Selective/imported module-value reads additionally record exact linked-name/module-binding authority.

This establishes the architectural possibility of distinguishing:

- bodies whose semantics actually consume module-value facts;
- bodies merely checked while a module-value environment happens to exist.

A safe optimization could potentially promote/revalidate a provisional analysis that proves it did not depend on module values instead of re-running its provider solely because the environment-presence bit changed.

This is a hypothesis, not yet an implementation decision. Source ranges, binding origin publication, declaration-contract/effective-signature state, imports and other refined-context differences must be audited before the fingerprint contract can be narrowed.

## Candidate 4 — other pre-provider/session work

Additional downstream cost outside provider recomputation includes:

- source-body lookup and declaration-definition refresh;
- generic type-parameter environment construction;
- canonical signature lookup/materialization;
- CallableBody direct-input fingerprint construction;
- relocation/reuse probing before the recomputation gate;
- `validate_ready` dependency walks;
- effective-signature publication;
- conformance-head/route settlement;
- BTreeSet worklist construction, deferred-body tracking and frontier absorption.

These should not be optimized by guesswork while candidates 1–3 are unmeasured.

## Why the existing query timing cannot rank these candidates

`SemanticDb::record_query_recompute_start` begins only after reuse validation fails.

For CallableBody, substantial work occurs before that boundary:

- session-level signature-table clone;
- session-level dependency replay;
- query-level dependency replay;
- declaration-contract acquisition;
- source/input fingerprint construction;
- relocation/reuse probes.

The perf report therefore correctly reports provider recomputation, but it cannot explain the several-second downstream-minus-provider residual.

## Required next instrumentation slice

Before changing semantic algorithms, add a **debug-first** narrow detailed-only instrumentation slice.

Required non-overlapping downstream timers/counters:

1. **signature snapshot**
   - accumulated ns;
   - clone count;
   - table `local_len()` and `len()` samples.

2. **driver dependency preflight**
   - accumulated ns around `refresh_cached_body_dependencies`;
   - call count;
   - dependency edges replayed.

3. **query pre-reuse work**
   - accumulated `time_before_reuse_ns` for CallableBody exposed into the perf report;
   - separate direct reuse / miss counts.

4. **query body/provider**
   - existing recomputation timing remains authoritative.

5. **effective-signature publication**
   - accumulated ns around `publish_callable_body_validation`.

6. **convergence settlement/worklist**
   - head/route settlement ns;
   - pass count;
   - pass-callable count;
   - deferred/retried body count.

7. **module-value refinement classification**
   - provisional bodies entering downstream;
   - downstream bodies whose final analysis records `ModuleStaticBindings`;
   - bodies with no module-value dependency;
   - number recomputed solely across the provisional/refined environment mode boundary, where detectable.

The already-declared observability metrics
`SemanticCallableBodyInitialPassQueries`,
`SemanticCallableBodyDownstreamPassQueries`,
`SemanticCallableBodyCyclePassQueries`,
`SemanticCallableBodyConformancePassQueries`,
`SemanticCallableBodyModulePassQueries`, and
`SemanticCallableBodyFinalReanalysis`
currently have no live usage in the inspected tree. Wiring the relevant pass counters is appropriate instead of inventing a parallel counting vocabulary.

## Experiment

Instrumentation should first be compiled in the reusable debug target and structurally checked.

Only after the counters/timers balance should one incremental release build be made.

The first release measurement set can remain small:

- `measure` — extreme low provider-share case;
- `ecom` — primary target, 81.5% residual;
- `weave-composable-api` — largest absolute downstream residual.

One cold + one warm detailed sample is sufficient for attribution. Observer-off repetitions remain required only after an optimization is implemented.

## Expected decision after the instrumentation

The next optimization ticket should be selected by measured ownership:

- if signature snapshots dominate: replace per-callable deep clones with an immutable/persistent snapshot or versioned view;
- if dependency preflight dominates: eliminate duplicate replay using a typed replay/preflight authority or narrow replay to dirty edges;
- if module-value refinement dominates: allow exact provisional body promotion/reuse when no module-value dependency was observed, preserving refined replay for actual readers;
- if provider time dominates after correction: optimize body checker/inference/flow instead;
- if convergence settlement dominates: deduplicate/wake exact dirty consumers through the existing convergence worklist.

Do not combine all of these into one optimization patch.

## Existing global ownership

This evidence primarily updates:

- `opt.compile.incremental-query-locality` — exact replay/convergence ownership;
- `opt.compile.pre-provider-query-gates` — pre-provider work must be counted, not hidden by query reuse/recompute metrics.

Cross-process body persistence/value reuse remains owned by:

- `opt.semantic.callable-body-evidence`;
- `opt.semantic.body-value-reuse`.

The current fresh-process downstream residual is not by itself evidence that a new cross-process body-value format is required.
