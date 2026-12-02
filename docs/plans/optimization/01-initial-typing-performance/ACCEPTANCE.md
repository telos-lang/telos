# Initial acceptance: usable typing performance

## Required structural gates

These are deterministic regression requirements, not competitive benchmarks.

| Gate | Required result |
|---|---|
| Warm direct/closed generic calls | Zero full-world metadata scans, hierarchy builds, overlay clones and general inference after warmup. |
| Warm repeated specialization | Zero recomputation of owner projection/proof/recipe for equivalent cache inputs under fixed authority; no new canonical type/environment entries. |
| Cold local specialization | No full-world preparation for unrelated declarations; bounded relevant traversal. |
| Dynamic typing | Correct budgeted outcome; incomplete/blocked/cancelled never converted to false or cached as definitive. |
| Overlay transaction | No full-overlay copy; failed operations publish no invalid handles or unaccounted allocations. |
| Retention | Identical workloads plateau in live metadata counts/bytes; novel dynamic types have reclaim or explicit bounded failure policy. |
| Compiler | No excessive enum coverage or replay budget failure in representative workloads; unrelated body-only edits do not replay unrelated bodies. |
| Artifact | Source and source-denied execution agree; canonical identity, relocation, determinism, hostile validation preserved. |

## Correctness matrix

Test generic direct/inherited/class-side invocation, exact cases, unsaturated and dynamic Self, caller-relative/closed recipe, traits/defaults/conditional/derived witnesses, overload/route selection, intercepted and captured-world calls, closure capture, cache invalidation and eviction, cross-pool identities, failed transaction rollback, type equality/hash/union/intersection, nominal/structural membership and TestOf, viewer-scoped reflection and resource exhaustion. Include positive/negative and cold/warm cases. Compare observable output and error category. Do not loosen existing tests.

## Initial latency and memory envelope (proposed engineering targets)

These targets establish tolerable developer feedback on the current development Mac, not a language performance claim. No baseline timing or hardware capacity has yet been measured in this batch. Ratify/revise numerical budgets after T00; keep the structural gates fixed. Report both successful completion and phase timing. Targets exclude host Rust rebuild and first-time toolchain/Universe construction, which are measured separately. No network dependency.

| Workload | Initial target on normal release build |
|---|---|
| Parser / HTTP / Ecom cold package build with prebuilt Universe | ≤ 120 s each, including dependency graph as applicable |
| Unchanged warm package check/build | ≤ 10 s each |
| Private-body incremental analysis in retained session | ≤ 3 s representative edit, no unrelated reanalysis |
| Parser full runtime suite guest phase | ≤ 30 s, all registered cases pass |
| HTTP full runtime suite guest phase | ≤ 30 s, all cases pass |
| Ecom representative application test workload guest phase | ≤ 60 s, full registered suite recorded separately if larger |
| Heavy-package peak process RSS | Provisional ≤ 2 GiB per process, subject to baseline/hardware review; record compiler and runtime separately |
| Repeated identical warm workload | No growth in canonical type/environment population after warmup; live metadata retained bytes plateau, excluding intentionally growing guest input/output |

A timeout or missing semantic feature is a failure/blocker, not a fast result. Do not choose a smaller input or disable reflection to satisfy a budget. If a gate needs adjustment, record measured reason, exact input and accepted replacement in the subplan before certification.

## Scaling protocol

Use fixed call/operation count with unrelated installed declaration sizes 100, 1,000, 10,000 (100,000 optional stress). Warm call scans/builds remain zero, unique environment count fixed; wall time should remain approximately flat (provisional ≤ 1.25× median from smallest to largest, once timer noise controlled). Separately scale relevant type graph and distinct specializations, verify budgets and allocation accounting; not all type relations are constant-time.

For compiler, vary finite enum size and arm count (32, 128, 512), then real parser; distinguish number of variants opened, candidate decompositions and proof steps from elapsed time. Test no-change and private-body edit against public-interface edit. For retention, repeat identical workload over 10 batches after warmup, then bounded novel-type and failed-operation stress. Collect live metadata and RSS separately; RSS can remain high because of allocator caching.

## Package gates and current blockers

- Parser: recount registrations (historically 102); run full suite plus external consumer; no extracted/suppressed assertions. Prior CPU-heavy run is not evidence against current release candidate.
- HTTP: retest all six historical smoke cases using fresh Universe; Split dispatch blocker tracked with Universe/compiler stabilization.
- Ecom: link and compile all intended modules/dependencies; missing StructuralObservation is a feature/implementation blocker, not merely runtime performance. Coordinate fix, preserve reflection/default/component/composition semantics or explicitly disclose migration gaps. Use full suite when registered; if absent add meaningful verified consumer and document coverage; zero tests is not success.
- Controls: SlotMap source-denied artifact acceptance, parse-kernel runtime, focused type-form and membership suites.

Definition of initial done: correctness gates + structural gates + release latency/memory envelope on pinned reproducible workloads; complete evidence and one log per achieved improvement; all unresolved issues listed. External competitive benchmarks remain deferred until this gate.
