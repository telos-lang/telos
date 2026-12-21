# Semantic critical-path optimization requirements

Status: **ANALYSIS COMPLETE — IMPLEMENTATION TARGETS RATIFIED WHERE MARKED**

Date: 2026-12-07

Source branch: `feat/const-data`

Source revision used by release evidence: `7c6897a4d76fb8c6d765ec2818030253e88fd699`

Primary release instrumentation binary:

```text
/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.q2-semantic-module-body-49a3d8097a6d
SHA-256 49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278
```

This report does not claim statistical speed qualification. Detailed observer-on samples establish ownership and source-backed requirements. Matched observer-off release repetitions remain the acceptance mechanism after implementation.

---

## 1. Executive conclusion

The semantic critical path is now sufficiently understood to distinguish structural waste from unavoidable semantic work.

For warm `ecom`, `semantic.update.total` is **5,050.392 ms**. Of that:

| Phase | Warm ecom | Share of semantic total |
|---|---:|---:|
| `semantic.update.module_bodies` | 3,619.101 ms | 71.66% |
| `semantic.update.callable_bodies.downstream` | 3,603.918 ms | 71.36% |
| `semantic.update.callable_signatures` | 485.370 ms | 9.61% |
| `semantic.update.callable_bodies.initial` | 332.703 ms | 6.59% |
| `semantic.update.conformances` | 183.369 ms | 3.63% |
| `semantic.update.source_index` | 180.059 ms | 3.57% |
| `semantic.update.static_definitions` | 111.821 ms | 2.21% |
| `semantic.update.snapshot_publication` | 51.510 ms | 1.02% |
| `semantic.update.declaration_surfaces` | 28.614 ms | 0.57% |
| `semantic.update.formal_projection` | 23.558 ms | 0.47% |

The dominant `module_bodies` bucket is not an intrinsic cost of module semantics. **99.58%** of it is the late downstream body pass.

That pass is a source-confirmed reintroduction of the systematic module-value second-body-analysis problem that PERF003.C2.P3/T12 had already removed.

The priority semantic fix is therefore:

> **Restore dependency-sensitive module-value staging so ordinary callable bodies are analyzed with a module-value environment on their first semantic pass, and only bodies that observe changed module-value products are later revisited.**

This is not a speculative micro-optimization. It is a regression recovery with existing design precedent, existing exact dependency edges, existing correctness tests, and multi-workload release evidence.

After that fix, the next likely semantic optimization is to remove deep per-callable `CallableSignatureTable` snapshots and duplicate formal dependency replay. Those are source-proven repeated work but must be remeasured after the wholesale module-value second pass disappears.

Separately, root `archon check` still requests artifact/compiler-image projections that are irrelevant to a check result. ACQ-001 should be broadened from incremental-graph elision to a proper **check-only capture-product specialization**, while retaining graph capture as its largest measured component.

---

## 2. Optimization hierarchy

The current end-to-end priority is:

```text
ACQ-002: exact no-op root check
    |
    | miss / changed input
    v
ACQ-001: check-only product specialization
    - no incremental graph
    - no documentation/presentation
    - no source semantic index when not required
    - no formal projection when not required
    - no canonical static program publication
    |
    | unavoidable semantic validation
    v
ACQ-003 candidate: restore dependency-sensitive module-value body staging
    |
    v
remaining callable-body convergence overhead
    - deep signature-table snapshots
    - duplicate formal-dependency replay
    - exact convergence/frontier scheduling
    |
    v
real provider/algorithm work
    - declaration contracts/signatures
    - body flow/type/inference
    - conformance/proof search
    - static semantic analysis
```

This order is deliberate: eliminate whole regions before optimizing their internals.

---

# Part I — Dominant semantic regression

## 3. Module bodies are actually late callable-body refinement

The final nested module-body release dataset already resolves the phase:

| Package | State | Module bodies | Downstream callable bodies | Share |
|---|---|---:|---:|---:|
| cli | warm | 1,279.016 ms | 1,277.107 ms | 99.85% |
| measure | warm | 1,904.940 ms | 1,878.926 ms | 98.63% |
| weave-composable-api | warm | 6,263.731 ms | 6,254.025 ms | 99.85% |
| ecom | warm | 3,619.101 ms | 3,603.918 ms | 99.58% |

The other module-body work is negligible:

```text
ecom warm

module bindings          0.650 ms
module initializers      8.440 ms
diagnostics              3.882 ms
publication prep         2.207 ms
downstream bodies     3603.918 ms
```

The implementation explains this shape directly.

Current `session.rs` runs ordinary callable-body/conformance convergence first. Only after that phase finishes does it create `module_static_bindings` from the module `<main>` analysis:

```text
ordinary callable-body phase
    -> module <main> pass
    -> finish SemanticUpdateCallableBodiesInitial

SemanticUpdateModuleBodies
    -> build/publish ModuleStaticBindings
    -> second module initializer pass
    -> revalidate declaration bodies with module_values = Some(...)
```

The source comment is explicit:

> “The first ordinary pass establishes local module binding facts. Seed a second pass from those canonical facts…”

Then the downstream phase comments:

> “Revalidate declaration bodies against that same value environment…”

This is a systematic second-body-check architecture, not merely incidental convergence.

---

## 4. The second-pass problem was previously fixed

Historical PERF003 design and implementation records explicitly targeted this exact issue.

The detailed implementation plan defined T12:

> “Eliminate the systematic second callable-body analysis caused by checking bodies before establishing the module-value environment.”

Its required shape was:

```text
1. declarations / signatures
2. module binding and value environment
3. callable body analysis
```

and explicitly forbade:

```text
blanket has_module_value_environment: bool
```

in callable-body fingerprints.

The acceptance condition was:

```text
For callables without module-value dependencies:
callable_body_analyses_per_callable == 1
```

The PERF003.C2.P3 walkthrough at commit `c34f9c3f` records that implementation:

- module-value reads were dependency-tracked only when actually consumed;
- the blanket `has_module_value_environment` field was removed;
- regressions for used, unused, shadowed and qualified module values passed.

Commit `c34f9c3f` is an ancestor of the current branch.

---

## 5. The old behavior returned in a merge

The first descendant on the current ancestry path where `has_module_value_environment` reappears is:

```text
f1d2b6dc7b70fd0bab7c3f4abe5f2fe4def3645a
merge(perf): integrate certified P7 universe artifact branch
```

That merge has parents:

```text
cf6de4bfff06b81994c66592cd3da8756e961e6c
077d93d3bfcd5d3bca0127c4aac18abb55c2ed94
```

The first parent contains the blanket environment bit. The second parent—the P3 line—does not.

Comparing the merge result against the P3 parent shows that the merge:

1. re-added `has_module_value_environment` to `CallableBodyFormalInputFingerprint`;
2. hashed that boolean into every formal body input;
3. changed initial body `FormalQueryInputs` from `module_values: Some(...)` back to `module_values: None`;
4. restored the later body-refinement architecture.

This is therefore correctly classified as a **regressed optimization/correctness-locality invariant**, not a brand-new performance idea.

Later work added sophisticated relocation, declaration-contract and conformance semantics on top of this regressed baseline without restoring T12.

---

## 6. Exact module-value dependency precision still exists

The important semantic foundation survived.

The current checker records exact module-value dependencies only when a value is consumed.

Examples:

```rust
SemanticDependency::ModuleStaticBindings(module)
```

and qualified/imported reads additionally record exact name/export authority.

The current regression test:

```text
qualified_module_value_dependencies_follow_reads_not_import_seeding_or_shadowed_names
```

proves:

- a body that reads `math.value` records `ModuleStaticBindings(math)`;
- an unused import does not;
- a shadowed imported name does not;
- exact qualified lookup does not depend on the unrelated full catalog.

That is exactly the dependency precision needed to avoid blanket second-pass reanalysis.

---

## 7. Why simply deleting the boolean is not sufficient

The old implementation plan was correct to forbid a blanket mode bit, but current Telos has additional semantics that must be respected.

Since P3, module functions and richer static/attribute/conformance semantics have expanded. A top-level module binding may depend on a module function whose body-derived state is not yet settled.

Current `module_function_products_pending` explicitly marks module `<main>` analysis partial when required module-function body products are not complete.

Therefore the safe current design is not:

```text
delete has_module_value_environment
and hope the first analysis is final
```

It is:

```text
pre-body module binding seed/publication
    -> bodies see module values from first analysis
    -> exact ModuleStaticBindings reads are recorded
    -> body/conformance/inferred-result convergence
    -> refresh module <main>/binding products whose inputs changed
    -> changed ModuleStaticBindings fingerprint wakes only actual readers
    -> converge exact affected bodies
```

This is a dependency-sensitive fixed-point design.

---

## 8. Required implementation: two-tier module-binding authority

### 8.1 Pre-body seed

Before ordinary callable-body analysis, construct module-value authority for every current module.

Available foundations already include:

- `ModuleStaticBindingCatalog`;
- `ModuleStaticBindingIndex::from_catalog`, explicitly documented as:
  > “Constructs a preliminary module binding index from a catalog before ordinary body analysis.”
- module `<main>` checking;
- import-order machinery;
- `query_module_static_bindings`;
- exact dependency tracking.

Prefer a useful checked preliminary `<main>` pass where possible, because it supplies more exact types/denotations than an all-Unknown catalog seed.

When module-function products are pending, a `Partial` module analysis is still a usable source of binding facts; `ModuleStaticBindingIndex::from_module_analysis` does not require Complete status.

Where a binding genuinely cannot settle before a body result, publish the conservative preliminary fact and allow the later exact product transition to invalidate readers.

### 8.2 Publish before body queries

The preliminary binding index must be published through the existing DB query owner:

```rust
QueryKey::ModuleStaticBindings(module)
```

before ordinary bodies run.

This is critical: bodies must observe a typed product/fingerprint, not an ambient untracked table.

### 8.3 Initial body checks receive the environment

All ordinary body `FormalQueryInputs` should use:

```rust
module_values: Some(ModuleValueEnvironment { ... })
```

from their first request.

That includes:

- source class/inherent bodies;
- module functions;
- relevant conformance witnesses;
- trait/default bodies only where module-value access is semantically legal;
- attribute/body variants where the language permits module-value reads.

### 8.4 Remove the blanket environment-mode input

Once body analysis always receives the appropriate current module environment, the existence of that environment must not itself be a direct body input.

Remove the blanket environment-presence bit from the ordinary CallableBody fingerprint.

Actual module-value facts remain dependency edges.

Attribute-argument fingerprints require separate review: if attribute bodies semantically read module values, they should likewise depend on the exact module products they consume rather than a global presence bit.

### 8.5 Refine module bindings after body settlement

After body/conformance/inferred-return state stabilizes enough to refine module `<main>`:

1. identify only modules whose `<main>` dependencies changed;
2. rerun/revalidate those module initializers;
3. derive refreshed `ModuleStaticBindingIndex`;
4. publish through `query_module_static_bindings`;
5. use the product fingerprint transition as the invalidation root.

A module whose binding product fingerprint remains identical must not wake its body consumers.

### 8.6 Wake exact readers only

Body invalidation must flow from existing dependency edges.

Do not enumerate every callable and run a global “module value environment is now ready” pass.

Desired behavior:

```text
ModuleStaticBindings(M) changed
    -> reverse dependency closure
    -> only bodies that observed M
    -> revalidate/recompute as required
```

Bodies with no `ModuleStaticBindings` dependency must remain untouched.

### 8.7 Import ordering and cycles

Imported module binding facts currently use value-import order.

Preserve deterministic import ordering, but model actual cycles through the existing convergence/budget mechanism rather than restoring a global second pass.

A value-import cycle that cannot establish a stable product must retain the existing Blocked/BudgetExceeded semantics.

---

## 9. Acceptance for module-value staging

### Structural counters

Add/wire existing pass counters before optimizing:

- `SemanticCallableBodyInitialPassQueries`;
- `SemanticCallableBodyDownstreamPassQueries`;
- `SemanticCallableBodyCyclePassQueries`;
- `SemanticCallableBodyConformancePassQueries`;
- `SemanticCallableBodyModulePassQueries`;
- `SemanticCallableBodyFinalReanalysis`.

These metric variants already exist but are not wired in the inspected current tree.

Add:

- number of distinct bodies checked;
- bodies with a `ModuleStaticBindings` dependency;
- bodies without a module-value dependency;
- number of post-binding-refinement body retries;
- changed vs unchanged module-binding products.

### Correctness matrix

Required tests:

1. unused module import: body checked once;
2. shadowed import: body checked once;
3. exact local module-value read: dependency recorded;
4. selective imported value read: exact remote binding dependency recorded;
5. qualified module value read: exact name/export/binding authority recorded;
6. module binding type changes: exact readers update;
7. unrelated module binding changes: nonreaders do not update;
8. module-function inferred return refines a top-level binding: actual readers converge;
9. body return changes without binding-product change: unrelated readers remain green;
10. import addition/removal/rebinding;
11. module-value cycle;
12. conformance witness reading a module value;
13. constructor/lifecycle body reading a module value;
14. attribute body reading a module value where legal;
15. edit -> revert;
16. incremental result/diagnostics equal clean cold result.

### Quantitative gate

For bodies with no module-value dependency:

```text
body provider executions per semantic update == 1
```

except separately documented required convergence such as a genuine inferred-result/cycle transition.

For exact no-change retained updates:

```text
module-value-independent body recomputation == 0
```

For release `ecom`, the old global late body phase must collapse from **3.604 s** to work proportional to actual module-value readers/refinements.

---

# Part II — Remaining callable-body orchestration

## 10. Provider time is an upper bound, not the dominant downstream owner

Detailed query metrics aggregate `CallableBody` recomputation across the whole semantic update.

For warm workloads:

| Package | Late downstream phase | All-phase CallableBody recompute | Minimum non-provider residual | Max possible provider share |
|---|---:|---:|---:|---:|
| cli | 1,277.107 ms | 656.701 ms | 620.406 ms | 51.4% |
| measure | 1,878.926 ms | 212.138 ms | 1,666.788 ms | 11.3% |
| WCA | 6,254.025 ms | 1,645.076 ms | 4,608.949 ms | 26.3% |
| ecom | 3,603.918 ms | 667.638 ms | 2,936.280 ms | 18.5% |

Because some recomputation time belongs to the initial phase, these provider shares are upper bounds.

Thus the module-value pass is overwhelmingly orchestration/revalidation overhead even before separating its internal mechanics.

After the staging regression is fixed, reprofile before touching body-check algorithms.

---

## 11. Deep per-callable signature-table clones

Three convergence sites currently perform variants of:

```rust
let callable_signature_snapshot = callable_signatures.clone();
```

including the hot late module-body loop.

`CallableSignatureTable` is a `CallableIndexedTable<CallableSemanticSignature>` containing owned:

- `HashMap<CallableId, T>`;
- `HashMap<ModuleId, BTreeSet<CallableId>>`;
- `HashMap<CallableOwnerId, BTreeSet<CallableId>>`.

The table derives `Clone`, so local maps and signature values are copied.

`CallableSemanticSignature` itself owns IDs, selectors, generic signatures, boxed parameters, type facts and source metadata.

This is not an `Arc`-only snapshot.

### Why it exists

A body query needs an immutable signature view while successful body validation can publish a newer effective signature.

The current helper takes both:

- immutable signature input through `FormalQueryInputs`;
- mutable `callable_signatures` for post-query publication.

The deep clone resolves that ownership/snapshot tension.

### Preferred optimization

First attempt a borrow-boundary refactor:

```text
immutable live signature view
    -> execute query
    -> drop FormalQueryInputs / immutable borrow
    -> publish body validation mutably
```

If no signature-table mutation can occur through the query itself, this removes the need for an owned snapshot while preserving exact per-provider visibility.

If the query can indirectly require a session-table mutation, introduce a cheap immutable versioned/persistent signature view rather than copying all indexes per callable.

Do not share a stale pass-wide snapshot if an earlier body publication must be visible to a later body in the same convergence round.

### Gate

Measure clone count/time and table sizes first after the module-value fix. Do not open a large persistent-table rewrite if this cost collapses because the global late pass was eliminated.

---

## 12. Duplicate formal-dependency replay

`revalidate_downstream_callable_body` performs:

```rust
refresh_cached_body_dependencies(...)
```

which calls:

```rust
try_revalidate_cached_formal_semantic_dependencies(...)
```

Then the body query begins with:

```rust
ensure_cached_formal_semantic_dependencies_current(...)
```

which calls the same replay mechanism again.

The replay operation:

- clones the dependency edge list with `.to_vec()`;
- walks each semantic dependency;
- checks/replays query currentness;
- handles conformance/dispatch retirement and blockers.

The first replay usually makes the second cheaper, but the second still traverses the frontier.

### Required optimization shape

Do not simply delete validation.

Use one of:

1. a combined query API that owns preflight and provider execution once; or
2. a typed, short-lived `ValidatedBodyDependencies` token produced immediately before the query and consumed by it.

The token must be valid only for:

- the exact body key;
- current DB revision/frontier;
- exact formal input authority.

No durable or user-forgeable token is required; this is process-local control-flow proof.

Any publication that can change a relevant dependency between preflight and provider entry invalidates the token.

### Acceptance

- one dependency-edge traversal per body request on the ordinary path;
- replay blocker/cancellation/budget behavior unchanged;
- conformance dispatch retirement tests unchanged;
- no missed invalidation when a prior body changes a signature between two body requests.

---

# Part III — Other semantic phases

## 13. Callable signatures: real work, not the first target

Warm phase and query ownership:

### ecom

```text
callable_signatures phase          485.370 ms
callable_declaration_contract      391.974 ms recompute
callable_signature                   5.020 ms recompute
```

### WCA

```text
callable_signatures phase         1695.000 ms
callable_declaration_contract     1183.784 ms
field_signature                    296.576 ms
callable_signature                   8.698 ms
```

### cli

```text
callable_signatures phase          446.781 ms
callable_declaration_contract      299.786 ms
field_signature                     86.202 ms
callable_signature                   2.031 ms
```

For source-heavy workloads, most of this phase is genuine declaration-contract/field-signature provider work rather than unexplained session overhead.

The current root check starts a fresh root semantic session, so a large number of source contracts legitimately have no process-local value to reuse.

Therefore:

- exact no-op ACQ-002 removes this phase on a freshness hit;
- cross-process semantic value reuse belongs to existing body/evidence programs;
- retained/edit locality belongs to `opt.compile.pre-provider-query-gates` and `opt.compile.source-syntax-summaries`.

Do not create a new generic “optimize callable signatures” ticket yet.

After module-value staging, remeasure. If signature work becomes dominant, rank individual contract/field providers by per-entity timing before algorithm changes.

---

## 14. Conformance/proof work: material but already owned

Warm conformance phase:

| Package | Conformance phase |
|---|---:|
| cli | 47.243 ms |
| measure | 392.397 ms |
| WCA | 248.900 ms |
| ecom | 183.369 ms |

Relevant detailed counters:

| Counter | measure | WCA | ecom |
|---|---:|---:|---:|
| conformance bucket reads | 8,576 | 9,448 | 10,236 |
| contributions examined | 40,912 | 276,836 | 16,201 |
| generic proof queries | 1,174 | 1,453 | 858 |
| generic proof attempts | 1,306 | 1,574 | 1,022 |

WCA's very high contribution examination count confirms that candidate-set shape can amplify proof work, but its wall time is still subordinate to the module-value pass.

Existing ownership is correct:

- `opt.semantic.open-world-candidate-buckets`;
- `opt.compile.inference-and-proof-work`.

Do not fork a plan-local conformance-index ticket.

After body staging, use the existing counters to decide whether candidate partitioning or proof work rises in priority.

---

## 15. Flow/type/inference work: defer until structural duplication is removed

Warm counters demonstrate real checker work:

### ecom

- 15,155 type-relation pairs;
- 27,342 normalizations;
- 110,678 TypeStore intern requests;
- 921 generic inference sessions;
- 3,363 inference constraints visited;
- 82 loop probes;
- 5,504 flow bindings visited.

### WCA

- 29,863 type-relation pairs;
- 31,120 normalizations;
- 189,580 TypeStore intern requests;
- 926 inference sessions;
- 37,810 flow bindings visited;
- 28,176 fixpoint entries visited.

These are credible later optimization areas.

But current body analyses can be executed more than once because of staging/replay. Reducing relation or flow cost before eliminating duplicated body execution risks optimizing work that should not have happened.

Reprofile after ACQ-003.

Then:

- inference/substitution/proof work maps to `opt.compile.inference-and-proof-work`;
- flow-specific work should be split only if phase/provider attribution proves it dominates.

---

## 16. Static definitions: semantic work is required; artifact projection is not

Warm static-definition phase:

| Package | Time |
|---|---:|
| cli | 3.908 ms |
| measure | 201.929 ms |
| WCA | 17.551 ms |
| ecom | 111.821 ms |

The DB `checked_static_body` recompute timer is much smaller because static analysis is performed outside that query timer.

However, the current code does have a proper pre-analysis reuse gate:

```rust
cached_checked_static_body(...)
```

is checked before `analyze_static_body_with_module_bindings(...)`.

Therefore the phase/query timing gap is **not** proof of an absent cache gate.

For `check`, semantic static checking remains necessary because it produces diagnostics and semantic facts.

But `canonical_static_programs` is artifact/compiler-image output. A check-minimal product request should disable it.

Further static evaluator reuse remains owned by:

`opt.compile.static-evaluation-reuse-and-cost`.

---

# Part IV — Check-only product specialization

## 17. Root check currently asks for canonical compiler-image products

`PackageCompilerImage::capture...` creates its semantic session with:

```rust
SemanticProductRequest::canonical_compiler_image()
```

for both cold and resumed paths.

That request means:

```text
source_semantics          CompilerRequired
presentation              None
advisory                  None
canonical_static_programs true
```

This is appropriate for an artifact-producing compiler image.

It is broader than `OutputRequest::CheckOnly`.

---

## 18. Source index/formal projection are post-validation products

Warm `ecom` spends:

```text
semantic.update.source_index       180.059 ms
semantic.update.formal_projection   23.558 ms
```

After `build_source_semantic_index`, the index is consumed by:

- advisory generation;
- formal semantic projection;
- documentation/presentation;
- snapshot publication.

It is not consumed by later static or diagnostic semantic checking.

`formal_projection` itself is only built/replaced/retired and attached to the snapshot.

For the canonical compiler-image request advisory/presentation are already disabled, but compiler-required source semantics and formal projection are still produced.

For root `check`, the returned compiler image/snapshot is ultimately discarded after semantic error acceptance.

Therefore these are valid check-only product-elision candidates.

---

## 19. ACQ-001 should become check-only capture specialization

ACQ-001 was initially scoped around the largest proven dead product:

```text
package.incremental_graph
```

The architecture should now explicitly cover all artifact-only products.

Conceptual request:

```rust
SemanticProductRequest::check_minimal()
```

with roughly:

```text
source_semantics          None
presentation              None
advisory                  None
canonical_static_programs false
```

plus a capture-product policy that does not request:

- package incremental graph;
- documentation index;
- retained full compiler image products not needed for diagnostics.

The exact snapshot shape may require empty/default fields for compatibility, or a dedicated check result may be cleaner.

### Must remain

Check minimal still needs every semantic operation required to decide correctness:

- declarations/signatures;
- hierarchy;
- conformances/witnesses;
- body checking;
- module-value semantics;
- static definition/constant semantic validation;
- diagnostics;
- exact dependency admission/authentication.

Do not remove semantic work merely because its result is not serialized.

### Structural gate

For root `CheckOnly`:

```text
package.incremental_graph count == 0
incremental_graph.canonicalization count == 0
source index build == 0 unless a diagnostic requirement proves otherwise
formal projection build == 0
canonical static program projection == 0
package documentation build == 0
```

---

# Part V — Exact no-op check interaction

## 20. ACQ-002 remains the highest-level fast path

If a prior package artifact provides validated semantic freshness, ACQ-002 should return before semantic capture.

Therefore:

```text
exact fresh:
    ACQ-002 wins
    no semantic update

not exact fresh:
    check-minimal semantic capture
    ACQ-003 body staging/locality
```

Do not optimize the exact-hit path by accelerating semantic phases; skip them.

Phase B check->check persistence remains authority-gated as documented separately.

---

# Part VI — Recommended tickets and ownership

## 21. Plan-local ticket candidates

### ACQ-003 — restore dependency-sensitive module-value body staging

**Priority: P0 semantic**

Classification: regression recovery + measured dominant semantic win.

Scope:

- restore pre-body module binding/value availability;
- remove blanket environment-presence body fingerprint;
- refine module bindings after body/inferred-result settlement;
- wake only exact `ModuleStaticBindings` readers;
- wire pass counters and prove one-analysis behavior for nonreaders.

This should be a focused ticket because its architecture and acceptance are now sufficiently proven.

When promoted globally, coordinate/fold into `opt.compile.incremental-query-locality` rather than duplicate ownership.

### ACQ-004 — eliminate per-callable deep signature snapshots

**Priority: P1 pending ACQ-003 measurement**

Do not activate until clone timing is measured after ACQ-003.

Preferred implementation is borrow-scope separation before a new persistent collection design.

### ACQ-005 — single formal-dependency replay boundary

**Priority: P1 pending ACQ-003 measurement**

Consolidate session/query replay via a typed immediate preflight or one combined query entry.

Do not weaken dependency validation.

### ACQ-001 amendment — check-minimal capture products

Keep existing P0 graph-elision objective, but broaden the product-request architecture to include:

- source index/formal projection;
- canonical static programs;
- documentation/presentation;
- any other image-only projection proven unused by `CheckOnly`.

---

## 22. Existing global tickets that should not be duplicated

| Area | Existing owner |
|---|---|
| semantic replay/convergence locality | `opt.compile.incremental-query-locality` |
| pre-provider structural gates | `opt.compile.pre-provider-query-gates` |
| source syntax summaries | `opt.compile.source-syntax-summaries` |
| candidate/open-world authority | `opt.semantic.open-world-candidate-buckets` |
| callable-body cross-process evidence | `opt.semantic.callable-body-evidence` |
| callable-body value persistence | `opt.semantic.body-value-reuse` |
| inference/substitution/proof algorithms | `opt.compile.inference-and-proof-work` |
| static evaluation reuse/cost | `opt.compile.static-evaluation-reuse-and-cost` |
| scheduler transactional snapshots | `opt.compile.scheduler-delta-journal` |

The qualification plan should produce evidence and a focused integration sequence, not parallel replacements for these programs.

---

# Part VII — Implementation sequence

## 23. Recommended order

### Step 1 — ACQ-001 check-only product specialization

Why first:

- correctness surface is relatively narrow;
- graph dead work is already proven;
- warm `ecom` graph cost is **5.359 s** in the same module-body release generation;
- source index/formal/documentation/static-program outputs can be skipped on checks.

Do this with debug correctness tests, then one release build.

### Step 2 — ACQ-003 module-value staging regression recovery

Why second:

- largest unavoidable semantic bucket;
- historical correct design exists;
- exact dependency infrastructure exists;
- current tests already prove read precision;
- broad expected benefit across all measured packages.

Do not first optimize the late pass; eliminate the reason it exists globally.

### Step 3 — reprofile

Use detailed release attribution for:

- `measure`;
- `ecom`;
- WCA.

Record:

- body executions by pass;
- module-value-reader/nonreader counts;
- signature clone time/count;
- dependency replay time/edges;
- convergence passes/retries;
- body provider time.

### Step 4 — choose ACQ-004 or ACQ-005 from measured residual

If signature snapshots dominate, eliminate deep clones.

If dependency replay dominates, consolidate preflight.

If actual body provider becomes dominant, hand off to inference/flow/proof work instead.

### Step 5 — ACQ-002 exact no-op integration/qualification

Architecturally ACQ-002 is highest-level and can be implemented independently. In performance qualification, test it after the ordinary check path is also sane so both exact-hit and miss behavior have useful baselines.

---

# Part VIII — Expected performance envelope

## 24. Direct measured removable regions

Warm `ecom` from the module-body release generation:

```text
command wall                    13.719 s
incremental graph                5.359 s
late module-value body pass      3.604 s
source index                     0.180 s
formal projection                0.024 s
documentation                    ~0.001 s package-level
semantic remainder               ~1.43 s after removing late pass
toolchain/universe               ~1.98 s
other orchestration/admission    remainder
```

These are ownership buckets, not an additive speedup promise. Removing a phase can alter later work and cache behavior.

Still, the important strategic fact is:

> The two largest warm `ecom` costs are both structurally avoidable on `check`: artifact graph construction and wholesale late module-value body reanalysis.

ACQ-001 + ACQ-003 therefore attack roughly **9 seconds of directly observed warm command ownership** before lower-level algorithm tuning.

ACQ-002 can eliminate even the remaining root semantic capture on an exact freshness hit.

---

# Part IX — Verification protocol

## 25. Debug-first development

For Rust implementation iterations, use:

```text
/Users/altunhasanli/telos-perf-targets/archon-perf-observability-debug
```

Validate:

- span/counter balance;
- focused semantic fixtures;
- edit/revert parity;
- no malformed cancellation/failure state.

Do not use debug timing as performance evidence.

## 26. Release qualification

Only after implementation correctness:

1. incremental release build in the preserved target;
2. hash/preserve the binary;
3. detailed attribution sample;
4. observer-off repeated matched runs for speed claims.

For ACQ-003, first detailed matrix:

```text
measure
ecom
weave-composable-api
```

Then observer-off `ecom` repetitions for the main wall-time claim.

## 27. Required before/after counters

At minimum:

- root capture count;
- graph capture count;
- body queries by pass;
- distinct CallableBody keys;
- body recomputations;
- module-value reader count;
- changed ModuleStaticBindings products;
- signature snapshot clones;
- formal dependency replay calls/edges;
- conformance settle passes;
- query provider time;
- semantic phase wall.

---

# 28. Final recommendation

The next semantic implementation should **not** be “optimize module-body checking.”

The correct target is:

> **Restore dependency-sensitive module-value staging and remove the regressed wholesale second body pass.**

That target has the strongest combination of:

- measured benefit;
- source proof;
- historical implementation precedent;
- exact dependency infrastructure;
- regression tests;
- low conceptual ambiguity.

After that, remeasure before choosing between signature snapshots, formal dependency replay, or body-check algorithms.

At the root-check level, broaden ACQ-001 into true check-only product specialization; do not spend engineering effort making discarded compiler-image products faster.

