# ACQ-003 — Restore dependency-sensitive module-value body staging

Status: **IMPLEMENTED — MEASURED_VERIFIED** (see [opt log](../../../logs/opt/2026-12-07-semantic-module-value-body-staging.md))

Priority: **P0 semantic**

Scope: temporary plan-local implementation ticket under `archon-check-performance-qualification`. Do not promote into the global workflow task lifecycle until the qualification plan completes target ratification. If promoted globally, fold long-lived ownership into `opt.compile.incremental-query-locality` / the existing semantic incremental program rather than creating a competing subsystem.

Analysis: [../analysis/semantic-critical-path-optimization-requirements.md](../analysis/semantic-critical-path-optimization-requirements.md)

Primary attribution: [../analysis/module-body-downstream-attribution.md](../analysis/module-body-downstream-attribution.md)

## Objective

Eliminate the systematic late second callable-body analysis caused by making the exact module-value environment available only after ordinary callable bodies have already been checked.

Restore the previously implemented dependency-sensitive invariant:

> Ordinary callable bodies see the appropriate module-value environment on their first semantic analysis. Later module-binding refinement may revalidate only bodies that actually observed a changed module-value product.

This ticket is not a generic body-checker optimization. It is a regression recovery and phase-ordering/locality correction.

## Measured basis

The final module-body release attribution uses:

```text
/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.q2-semantic-module-body-49a3d8097a6d
SHA-256 49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278
```

Warm release ownership:

| Package | `semantic.update.module_bodies` | `semantic.update.callable_bodies.downstream` | Downstream share |
|---|---:|---:|---:|
| `cli` | 1,279.016 ms | 1,277.107 ms | 99.85% |
| `measure` | 1,904.940 ms | 1,878.926 ms | 98.63% |
| `weave-composable-api` | 6,263.731 ms | 6,254.025 ms | 99.85% |
| `ecom` | 3,619.101 ms | 3,603.918 ms | 99.58% |

Warm `ecom`:

```text
semantic.update.total                   5,050.392 ms
semantic.update.module_bodies           3,619.101 ms
semantic.update.callable_bodies.downstream
                                        3,603.918 ms
```

The late downstream body phase is therefore **71.36% of total semantic update** on the focused warm `ecom` sample.

The module-body remainder is negligible:

| Module-body child | Warm `ecom` |
|---|---:|
| module bindings | 0.650 ms |
| module initializers | 8.440 ms |
| diagnostics | 3.882 ms |
| publication preparation | 2.207 ms |
| downstream callable bodies | **3,603.918 ms** |

The hot bucket is not module binding construction. It is the body revalidation architecture around it.

## Provider-vs-driver evidence

Detailed `CallableBody` query recomputation timing is aggregated across the entire semantic update, including the initial pass.

Therefore the following provider shares are **upper bounds** for the late downstream span:

| Package | Downstream phase | All-phase CallableBody recompute | Minimum outside provider recomputation | Maximum provider share |
|---|---:|---:|---:|---:|
| `cli` | 1,277.107 ms | 656.701 ms | 620.406 ms | 51.4% |
| `measure` | 1,878.926 ms | 212.138 ms | 1,666.788 ms | 11.3% |
| WCA | 6,254.025 ms | 1,645.076 ms | 4,608.949 ms | 26.3% |
| `ecom` | 3,603.918 ms | 667.638 ms | 2,936.280 ms | 18.5% |

For warm `ecom`, **at least 81.5%** of the late downstream phase is outside measured CallableBody provider recomputation.

Therefore reducing checker/inference cost alone cannot remove most of this phase. The first target is eliminating the unnecessary global second-pass control flow.

## Current source architecture

Current `SemanticWorkspaceSession::update...` performs roughly:

```text
structural/declaration/signature/conformance setup
    |
    v
initial callable body analysis
    FormalQueryInputs.module_values = None
    |
    v
body/conformance convergence
    |
    v
module <main> checking
    |
    v
derive ModuleStaticBindingIndex from module analysis
    |
    v
publish ModuleStaticBindings
    |
    v
semantic.update.module_bodies
    |
    +-> module initializers
    +-> late declaration-body revalidation
          FormalQueryInputs.module_values = Some(...)
    +-> final convergence/publication
```

Current source explicitly describes the two-stage behavior:

> “The first ordinary pass establishes local module binding facts. Seed a second pass from those canonical facts…”

and later:

> “Revalidate declaration bodies against that same value environment…”

That architecture forces a broad provisional-body → module-value-body transition.

## Regression provenance

This exact problem was previously identified and implemented under PERF003.C2.P3/T12.

Historical implementation requirement:

> “Eliminate the systematic second callable-body analysis caused by checking bodies before establishing the module-value environment.”

The intended phase order was:

```text
1. declarations / signatures
2. module binding and value environment
3. callable body analysis
```

The historical plan explicitly forbade:

```text
has_module_value_environment: bool
```

as a blanket `CallableBody` input.

Historical acceptance:

```text
For callables without module-value dependencies:
callable_body_analyses_per_callable == 1
```

Commit:

```text
c34f9c3fe
perf: partition conformance index, settle callable results via SCC,
and refine module dependencies
```

removed the blanket environment field from `CallableBodyFormalInputFingerprint` and made module-value dependencies read-sensitive.

That commit is an ancestor of the current branch.

The first descendant on the current ancestry path where `has_module_value_environment` is present again is:

```text
f1d2b6dc7b70fd0bab7c3f4abe5f2fe4def3645a
merge(perf): integrate certified P7 universe artifact branch
```

The merge joined:

```text
cf6de4bfff06b81994c66592cd3da8756e961e6c  # older behavior
077d93d3bfcd5d3bca0127c4aac18abb55c2ed94  # P3 line
```

The merge result reintroduced:

- `has_module_value_environment` in `CallableBodyFormalInputFingerprint`;
- hashing of that mode bit into body input identity;
- initial body requests with `module_values: None`;
- the late module-value body refinement architecture.

This ticket is therefore a regression recovery with modernized correctness requirements.

## Existing precision foundation

The precise dependency mechanism required by this ticket still exists.

Current body analysis records module-value authority only when it is consumed, including:

```rust
SemanticDependency::ModuleStaticBindings(module)
```

and, for qualified/imported access, exact name/export products as appropriate.

Current regression coverage includes:

```text
qualified_module_value_dependencies_follow_reads_not_import_seeding_or_shadowed_names
```

which proves the intended distinction:

```text
body reads math.value
    -> depends on ModuleStaticBindings(math)

body imports math but does not read it
    -> no ModuleStaticBindings(math) edge

body shadows math locally
    -> no ModuleStaticBindings(math) edge
```

The implementation must preserve and rely on this exact dependency graph rather than reintroduce a global environment-mode dependency.

## Modern semantic complication

Do not restore the historical implementation mechanically.

Current Telos has semantic features added after P3, notably module functions and richer static/attribute/conformance semantics.

`module_function_products_pending(...)` can make module `<main>` analysis `Partial` until required module-function products are complete.

Therefore the required architecture is not:

```text
delete has_module_value_environment
and assume pre-body module bindings are final
```

It is a two-tier product/fixed-point design:

```text
pre-body module binding authority
    |
    v
body analysis with module values available
    |
    v
body/signature/conformance/module-function convergence
    |
    v
refine affected module binding products
    |
    v
did observed ModuleStaticBindings fingerprint change?
    |
    +-- no --> stop
    |
    +-- yes --> wake only exact dependent bodies
                    |
                    v
                 converge
```

## Required implementation architecture

### A. Establish pre-body module-value authority

Before ordinary callable-body queries, construct the best valid preliminary module binding product for every current module.

Existing foundations include:

- `ModuleStaticBindingCatalog`;
- `ModuleStaticBindingIndex::from_catalog(...)`;
- ordinary module `<main>` analysis;
- import-order/linker information;
- `query_module_static_bindings(...)`;
- existing exact module-value dependency recording.

`ModuleStaticBindingIndex::from_catalog(...)` is explicitly documented as:

> “Constructs a preliminary module binding index from a catalog before ordinary body analysis.”

Investigate whether that constructor can be used directly for unresolved facts or whether a pre-body module `<main>` pass can publish stronger checked facts.

Prefer the strongest sound preliminary product available without requiring ordinary callable body results.

### B. Permit partial module authority

A module binding product may be preliminary when module-function-derived facts are unresolved.

A preliminary product must:

- be typed as preliminary/partial only through existing semantic state, not a second cache authority;
- have deterministic input/product fingerprints;
- preserve unknown/partial evidence exactly;
- be publishable through the canonical DB query owner;
- be eligible for later product transition when more precise facts become available.

Do not lie by publishing a final type/denotation before its dependencies settle.

### C. Publish through existing query authority

Module values consumed by bodies must come from the canonical query-owned product:

```rust
QueryKey::ModuleStaticBindings(module)
```

not an ambient side table.

Bodies should record dependencies against that exact product so normal reverse dependency closure drives later locality.

### D. Initial callable bodies receive module values

Ordinary body `FormalQueryInputs` should receive:

```rust
module_values: Some(ModuleValueEnvironment { ... })
```

on their first analysis whenever module-value access is legal.

Audit all body families:

- class behavior bodies;
- inherent implementation bodies;
- conformance witness bodies;
- module functions;
- trait/default bodies;
- constructors/initializers;
- callable/expression-body variants;
- executable attribute argument bodies.

Do not assume all families can read module values; preserve language restrictions.

### E. Remove blanket environment-presence identity

Once the appropriate environment is part of ordinary body analysis, the boolean:

```rust
has_module_value_environment
```

must not invalidate every body merely because a module environment exists.

Remove it from ordinary `CallableBodyFormalInputFingerprint` identity.

Exact observed products remain dependencies.

Audit any attribute-body fingerprint that currently reuses this field. Attribute analysis should likewise depend on exact module-value products actually read rather than a global environment-present bit.

### F. Refine module bindings after body settlement

After body/signature/conformance/module-function convergence has produced stronger facts:

1. determine which module `<main>` analyses actually need refresh;
2. revalidate/recompute only those module initializers;
3. derive refreshed `ModuleStaticBindingIndex`;
4. publish through `query_module_static_bindings`;
5. compare product fingerprint;
6. propagate only real product transitions.

An executed module binding provider whose product fingerprint is unchanged must not wake readers.

### G. Exact-reader wakeup

Do not enumerate every callable for a final “module-value environment” pass.

Desired behavior:

```text
ModuleStaticBindings(M) product changed
    |
    v
DB reverse dependency closure
    |
    v
only bodies that observed M
    |
    v
refresh/recompute as required
```

Bodies without a `ModuleStaticBindings(M)` edge must remain untouched.

For qualified/selective reads, retain exact `LinkedName` / `PublicExport` / binding-catalog edges already required by the resolver.

### H. Fixed-point convergence

If body result → module binding → body forms a real semantic cycle, use the existing bounded convergence model.

Do not replace the global second pass with an unbounded bespoke loop.

Preserve:

- cancellation;
- shared `QueryBudget`;
- SCC iteration accounting;
- Blocked versus Missing versus BudgetExceeded distinctions;
- rollback/transaction publication semantics;
- exact diagnostics.

## Pass accounting and observability

The existing perf counter enum already contains body-pass classifications such as:

- `SemanticCallableBodyInitialPassQueries`;
- `SemanticCallableBodyDownstreamPassQueries`;
- `SemanticCallableBodyCyclePassQueries`;
- `SemanticCallableBodyConformancePassQueries`;
- `SemanticCallableBodyModulePassQueries`;
- `SemanticCallableBodyFinalReanalysis`.

Wire these at the exact call sites before or as part of the implementation.

Add or expose counters for:

- distinct CallableBody keys requested;
- distinct CallableBody providers recomputed;
- module-value reader bodies;
- module-value nonreader bodies;
- module binding products published;
- module binding products whose fingerprint changed;
- post-refinement reader wakeups;
- bodies retried because a module product changed;
- bodies revisited despite no module-value dependency — target zero.

Do not introduce a parallel metrics subsystem.

## Correctness matrix

### No-read locality

1. module import unused by a body → body analyzed once;
2. imported name shadowed locally → body analyzed once;
3. unrelated module binding changes → nonreader remains green;
4. new unrelated export → nonreader remains green.

### Positive local module reads

5. local top-level runtime value read → dependency recorded;
6. local static value read → exact static/module authority preserved;
7. local module binding type/denotation changes → reader updates;
8. local binding changes but product is semantically identical → propagation stops.

### Imported reads

9. qualified module value read → exact `ModuleStaticBindings` and name/export authority;
10. selective imported binding read → exact remote symbol/import slot authority;
11. import target/rebinding change → reader invalidates;
12. export removal/addition affects only applicable readers.

### Module functions

13. module-function inferred return refines a top-level binding → reader converges;
14. module-function body changes without module-binding product change → unrelated readers stay green;
15. native/intrinsic/foreign pending-product behavior remains exact.

### Body families

16. class method reading module value;
17. inherent impl body reading module value;
18. conformance witness reading module value;
19. constructor/field lifecycle body reading module value;
20. module function reading module value;
21. trait/default body where module-value access is legal;
22. executable attribute argument where module-value access is legal.

### Cycles/failures

23. direct module-value/body cycle;
24. imported module-value cycle;
25. conformance/proof blockage while module binding is preliminary;
26. cancellation during refinement;
27. budget exhaustion during convergence;
28. transaction rollback does not publish partial module binding authority.

### Incremental parity

29. private body edit;
30. public signature edit;
31. import edit;
32. conformance edit;
33. dependency interface/body edit;
34. edit → revert;
35. warm result/diagnostics equal a clean cold analysis at every terminal success.

## Structural acceptance

For a module-value-independent callable on a fresh semantic update:

```text
module-value-staging-induced body reanalysis = 0
```

For a stable retained update:

```text
module-value-independent CallableBody provider execution = 0
```

unless another independently documented dependency genuinely changed.

A changed `ModuleStaticBindings(M)` product should wake only the reverse dependency closure of readers of `M`.

No full current-module body sweep is permitted solely because module-value authority advanced from preliminary to refined.

## Performance acceptance

### Detailed attribution

After correctness stabilizes, use the preserved release target once and collect detailed reports for:

```text
measure
ecom
weave-composable-api
```

Required before/after metrics:

- `semantic.update.callable_bodies.initial`;
- `semantic.update.module_bodies`;
- `semantic.update.callable_bodies.downstream`;
- body queries by pass;
- body recomputations;
- module-value reader count;
- module binding product transitions;
- signature-table clone count/time if instrumented;
- formal-dependency replay count/edges if instrumented;
- semantic total wall.

The prior global late module-value body phase should collapse to work proportional to actual changed readers/refinements.

For `ecom`, the pre-optimization warm reference is:

```text
semantic.update.callable_bodies.downstream = 3,603.918 ms
```

Do not require it to become literally zero; legitimate dependency-driven convergence may remain.

### Observer-off qualification

After detailed structural acceptance:

1. run matched observer-off release repetitions;
2. preserve the same state protocol;
3. report median/MAD;
4. separate ACQ-003 gain from ACQ-001 product-elision gain;
5. do not attribute environmental variance to the patch without repeated evidence.

## Interaction with ACQ-001

ACQ-001 removes products that `CheckOnly` should never retain.

ACQ-003 removes redundant semantic execution inside a real check.

They compose:

```text
real check miss
  -> ACQ-001: minimal retained products
  -> ACQ-003: dependency-sensitive body staging
```

Do not merge them into one patch unless implementation dependencies make separation impossible; their correctness and performance claims should remain independently measurable.

## Interaction with ACQ-002

ACQ-002 sits above ACQ-003:

```text
exact validated semantic freshness
  -> ACQ-002 skips root semantic update entirely

freshness miss / changed source
  -> ACQ-003 makes required semantic update local
```

Do not use ACQ-002 exact-hit measurements to claim ACQ-003 gains.

## Interaction with existing global tickets

If ACQ-003 is promoted from this qualification plan:

- primary semantic locality ownership should fold into `opt.compile.incremental-query-locality`;
- cross-process body evidence remains owned by `opt.semantic.callable-body-evidence`;
- body value persistence remains owned by `opt.semantic.body-value-reuse`;
- open-world candidate completeness remains owned by `opt.semantic.open-world-candidate-buckets`;
- inference/proof algorithm work remains owned by `opt.compile.inference-and-proof-work`.

Do not create parallel caches or competing dependency authority.

## Deferred follow-ups — not part of ACQ-003 implementation

The source audit identified two strong residual hypotheses:

1. repeated deep `CallableSignatureTable::clone()` snapshots per body;
2. duplicate formal semantic dependency replay at the session/query boundary.

These are candidates for ACQ-004/ACQ-005 **only after ACQ-003 is implemented and reprofiled**.

Do not optimize them preemptively; the current global late body pass may be multiplying most of their apparent cost.

## Non-goals

- optimizing expression/type checking algorithms before duplicate body execution is removed;
- broad conformance candidate redesign;
- cross-process CallableBody value persistence;
- exact no-op root freshness;
- check-only graph/source-product elision;
- a second module-value cache;
- weakening module-value dependency completeness;
- replacing bounded convergence with an ad hoc global loop;
- activation of ACQ-004/005 without post-ACQ-003 measurement.

## Implementation sequence

1. wire body-pass and module-product transition counters;
2. add focused regression fixtures for reader/nonreader behavior;
3. establish pre-body module binding authority using the strongest safe existing product;
4. publish it through `QueryKey::ModuleStaticBindings`;
5. pass module values into ordinary first body analysis;
6. remove the blanket environment-presence fingerprint bit;
7. refine module bindings after dependent semantic products settle;
8. route changed products through existing reverse dependency closure;
9. remove the unconditional late module-value body sweep;
10. run focused debug correctness and edit-locality matrix;
11. collect detailed release attribution;
12. only then decide whether clone/replay residuals deserve separate tickets.

## Exit criteria

ACQ-003 is complete when:

1. ordinary bodies receive valid module-value authority on their first semantic analysis;
2. `has_module_value_environment` no longer globally differentiates ordinary body input identity;
3. exact module-value reads remain dependency-tracked;
4. module binding refinement invalidates only actual readers of changed products;
5. bodies without module-value dependencies are not revisited solely because the module environment becomes refined;
6. module-function/body/module-binding cycles preserve bounded convergence and exact terminal outcomes;
7. incremental/cold semantic results and diagnostics are equal across the required matrix;
8. detailed perf evidence shows the prior wholesale late body pass has collapsed to exact dependency-driven work;
9. observer-off release qualification records the wall-time effect;
10. residual clone/replay/provider hotspots are re-ranked from post-fix measurements rather than pre-fix assumptions.
