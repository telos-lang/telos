# Initial typing performance — status

2026-12-02 — Plan and workspace ready. No fresh runtime or compiler tests executed in the planning batch. Baseline source is changing concurrently.

| Milestone | State |
|---|---|
| OPT-T00 — Reconcile and instrument | READY |
| OPT-T10 — Persistent typing authority | PLANNED; partial candidate implementation already present |
| OPT-T20 — Specialization and call-entry reuse | PLANNED |
| OPT-T30 — Overlay, environment and cache lifetimes | PLANNED |
| OPT-T40 — Semantic analysis and static computation | PLANNED |
| OPT-T50 — Relations, membership, artifact install | PLANNED |
| OPT-T60 — Initial performance qualification | BLOCKED on implementation and package correctness |

Last observed package results are historical, not fresh certification: parser consumer passed, full suite incomplete; HTTP 3/6 passed; Ecom missing structural reflection export. See [current state](analysis/current-state.md). The later source now shows persistent indexes and snapshot hierarchy reuse in specialization; these must be revalidated before implementing overlapping work.

Next: pin source/configuration and rerun small workloads, verify current candidate optimizations and record achieved improvements in [umbrella logs](../logs/README.md). Assign production work only after tracing its implementation-program ownership.

## Implementation follow-up — 2026-12-02

Current concurrent source includes persistent registry indexes, lazy owner parameter interning, snapshot hierarchy reuse, a bounded owner-specialization cache and overlay delta publication. This batch advanced T20/T30 by caching IDs rather than payloads and moving successful lookups before record clones, sharing environment payload ownership, extending transaction consumers and adding feature-gated specialization/adapter/hierarchy/commit counters. The focused registry/environment/overlay tests all passed. Default-feature Archon build passed.

T00 partial (source provenance and new counters; release and allocation baseline open). T10 partial (metadata-only hierarchy still rebuilt). T20 partial (call-entry recipe/witness caching, broader authority tests pending). T30 partial (remaining structural reflection copies and dynamic storage lifetime unresolved). T40 partial (adopted historical finite-enum regression; broader compiler profiling and optimization pending). T50/T60 open.

Historical reports now show parser 102/102 and HTTP 6/6. Ecom remains blocked by static constant reduction on commercial_units::referenceCharge, InvalidOperationOperands. These are not fresh package results after this patch.

See [verified optimization logs](../logs/README.md) and [current evidence](evidence/2026-12-02-typing-followup/README.md).

### Fresh package execution and regression results

- Instrumented typing unit matrix: 84/84.
- Default-feature Archon builds.
- Parser: 102/102; cold debug test invocation 125.53 s, 1.11 GiB maximum RSS.
- HTTP: 6/6; cold debug test invocation 49.90 s, 0.89 GiB maximum RSS.

See [raw evidence and provenance](evidence/2026-12-02-typing-followup/README.md). These are single debug runs combining build and runtime; no release-mode targets, before/after timing, memory plateau, or independent guest-phase budget certified. Existing PERF003 and PERF007 implementation records are related; do not declare their canonical checkpoint state from this subplan.

### Final checkpoint for this batch

Ecom fresh isolated invocation fails at artifact validation: fiscal::staticQuote Invalid(InvalidOperationOperands), exit 65 after 106.90 s (0.99 GiB maximum RSS). No guest cases executed. Resolve static evaluation correctness independently, preserving currency-indexed constant semantics. Historical commercial_units::referenceCharge error is not a fresh result. Counter regression confirms 101 requests, 100 hits, one miss and one intern/new entry, zero adapter/hierarchy constructions for the synthetic receiverless generic callable.

Remaining highest priority: T10 metadata-only hierarchy projection; T20 caller-relative recipe and witness reuse; T30 lifetime and accounting; T40 measured compiler replay/inference/static evaluation; T50 relation and reflection projection; T60 Ecom correctness and matched release scaling. The subplan remains IN_PROGRESS; no release performance or complete memory gate is certified. See [evidence](evidence/2026-12-02-typing-followup/README.md).

### Closed call-entry recipes

T20.3 is partial: [closed-recipe reuse](../logs/2026-12-02-runtime-dispatch-reuse-closed-call-entry-recipes.md) passed its focused counter and correctness regression. Empty bindings avoid allocation and interning after parent validation. Templates remain uncached because the ordinary instantiator can return incomplete results without a completion signal. A fresh isolated Universe and state resolved the previous strict-startup failures: the instrumented runtime typing matrix passed 84/84 against the compiler snapshot before later semantic edits. T10 hierarchy reuse also requires a sound response to live superclass mutations; metadata registration alone is not an adequate invalidation boundary.

Static execution follow-up: value-classified generic parameters now reify their specialized values through an iterative, metered, transactional import; ordinary type parameters remain descriptors. Reflected binary calls in static callable bodies retain source operand order and the checker-selected receiver. The semantic static-callable suite passed 44/44; focused importer, identity, descriptor and residual checks also passed. The Ecom-like generic enum reproducer now passes, but Ecom itself has not been rerun. The reflected-callable source-denied package test passed 1/1: provider source was removed before consumer compilation and consumer source before artifact execution. This does not verify inherited generic hierarchy specialization. See the [continuation record](evidence/2026-12-02-closed-recipe-reuse/continuation.md).

T10 is partial: [metadata-only receiver specialization](../logs/2026-12-02-runtime-specialization-reuse-metadata-hierarchy.md) now reuses its hierarchy baseline in the focused fixtures, with guarded reuse after live edge reads. The source-denied inherited generic case, static-value-bearing templates, publication invalidation matrix and general relation paths remain open.

### Hierarchy publication and value ownership follow-up

Focused metadata hierarchy tests passed 3/3, including new coverage for pool and module publication invalidation of both hierarchy and specialization caches, and static-value-bearing superclass templates across independent query forks. The [raw log](evidence/2026-12-02-closed-recipe-reuse/hierarchy-publication-values.log) is a unit-test result, not source-denied inherited callable execution or complete T10 certification.

### Fresh Ecom attempt — 2026-12-02

A current debug compiler built a fresh isolated Universe (211 modules; artifact SHA-256 `f8dce9c873370929128c313824d6366173531dfeebeb559334bbda915627ee03`). Ecom was run offline from a verified scratch copy, with an isolated toolchain and package output. It exited 1 after 111.67 s during Ecom publication: `error[artifact.canonical_image.invalid]: canonical publication is incomplete: validation error: referential integrity error: canonical callable analysis cannot contain internal incidents`. No guest tests ran; the error does not identify the incident or establish the status of either previously failing constant. [Command and provenance](evidence/2026-12-02-closed-recipe-reuse/ecom-current-commands.txt); [raw result](evidence/2026-12-02-closed-recipe-reuse/ecom-current-failure.log). The isolated and shared Universe hashes were unchanged. An earlier scratch-copy attempt failed before compilation because its copy filter omitted source `.telos` files; [that setup failure](evidence/2026-12-02-closed-recipe-reuse/ecom-setup-failure.log) is retained.

The cross-package inherited generic method fixture passed 1/1 with provider source removed before consumer compilation and consumer source removed before execution ([log](evidence/2026-12-02-closed-recipe-reuse/inherited-source-denied.log)). It establishes the observed call result, not that this path exercised metadata-only callable-specialization caching. The fixture's earlier setup failed because it removed the provider manifest; [that result](evidence/2026-12-02-closed-recipe-reuse/inherited-source-denied-setup-failure.log) is retained.
