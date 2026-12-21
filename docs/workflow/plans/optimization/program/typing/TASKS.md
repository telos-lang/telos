# Execution sequence and task ledger

Local OPT-T identifiers organize this subplan; they are not canonical implementation-program IDs. Before production work, link tasks to existing programs/checkpoints or register them using the implementation workspace conventions. Mark a task VERIFIED only with a correctness result and a structural or measured evidence record; link each achieved improvement to its own umbrella log. Never close a task merely because code is present.

Dependencies: T00 precedes all measurement claims. T10 → T20; T30 transaction work may proceed alongside T10/T20 where ownership is agreed. T40 compiler work may run in parallel after T00; T50 consumes T10/T30/T40 results. T60 consumes all qualification-critical outputs. Run package probes after each coherent change; do not wait until the end to discover regressions.

## OPT-T00 — Reconcile baseline and instrument (READY)

| Task | Scope and completion evidence |
|---|---|
| T00.1 | Record exact HEAD, dirty source fingerprints, toolchain/Universe/schema identity, hardware, build features. Inventory existing candidate changes and test them rather than reimplementing. |
| T00.2 | Extend existing telos-observability/perf-observability; phase timings for semantic check, artifact export/import, VM install, guest execution; counters for scans, adapters, hierarchy, overlay clone bytes, specializations, recipe instantiation, proof queries and intern requests/unique nodes. |
| T00.3 | Native allocation/RSS and retained metadata accounting by category; distinguish temporary churn and live/retained bytes; profiler samples for heavy packages. |
| T00.4 | Establish reproducible small and large fixtures, negative correctness blockers, controlled baseline release/diagnostic builds. Record censored runs with elapsed limit; do not report completion time for timeout. |

Sources: telos-observability, telos-core/examples/perf_*, telos-semantic/src/db/metrics.rs, existing CLI timing and perf harness. Check Cargo feature propagation to Archon rather than assume a CLI switch exists.

Gate: baseline provenance, exact reproduction instructions, per-phase counters and matched workload definitions available. Start with instrumentation and bounded runs; no requirement to wait for an unbounded failing parser suite.

## OPT-T10 — Persistent runtime typing authority (PLANNED)

| Task | Scope and completion evidence |
|---|---|
| T10.1 | Audit registry indexes already present; verify first/duplicate pool policy, stable identity, order, cross-project relocation and lifetime. |
| T10.2 | IN_PROGRESS: nominal digest identity correction verified in source-denied measure; owner-routed nominal hierarchy and inherited reflection now verified; composed trait proof authority still open. Verify lazy specialization adapter and snapshot hierarchy path against direct/inherited generic, trait, exact case and unsaturated class receiver fixtures. Compare scan counts. |
| T10.3 | PARTIAL: [metadata-only specialization reuses a hierarchy baseline](../../../../logs/opt/2026-12-02-runtime-specialization-reuse-metadata-hierarchy.md) in focused fixtures. Pool/module invalidation and static-value templates passed focused tests; inherited direct source-denied execution passed, but inherited reflective specialization and the full authority matrix remain open. |
| T10.4 | Split world-owned immutable graph/indexes from per-operation scratch and Self replacement. Reuse semantic store prefixes or compact runtime graph; measure adapter imports/forks and avoid full-world work even for cold local specialization. |
| T10.5 | Index owner parameter/supertype and conformance candidate lookup; only visit relevant reachable nodes. Recheck general relation/membership/reflective adapter call sites. |

Sources: typing/registry.rs, loader.rs, relation.rs, context.rs, runtime_conformance.rs; vm/dispatch_world.rs; telos-type-meta. Gate: no repeated full-world index/hierarchy construction on stable authority; metadata-only and snapshot-backed semantic results agree; unrelated installed declarations do not increase warm operation work.

## OPT-T20 — Specialization and call preparation (PLANNED)

| Task | Scope and completion evidence |
|---|---|
| T20.1 | Inventory call entry across ordinary sends, typed sends, constructors, route refs, traits, defaults, interception/proxy and closures. Document authority and existing recipes for each. |
| T20.2 | Memoize exact owner projection / specialization before building adapter or overlay. Keys include binding mode, owner/callable, receiver, explicit args and correct authority. Verify dynamic Self and exact variants. |
| T20.3 | PARTIAL: [closed recipes and empty bindings](../../../../logs/opt/2026-12-02-runtime-dispatch-reuse-closed-call-entry-recipes.md) have focused structural coverage. Caller-relative templates still need a completeness signal, bounded memoization and authority tests. |
| T20.4 | PARTIAL: [borrow existing witness slot slices](../../../../logs/opt/2026-12-02-runtime-conformance-borrow-evidence-slots.md), [skip adapters for empty evidence layouts](../../../../logs/opt/2026-12-02-runtime-conformance-skip-empty-layout-adapters.md); reuse conformance proofs, witness slots and conditional implementation evidence; index candidates. Never infer from selector spelling or suppress guard checks. |
| T20.5 | Integrate prepared call products with existing inline cache and captured dispatch generation; verify mutations, stale worlds, eviction and route equivalence. |
| T20.6 | Audit compact environment/parameter slots and compiler runtime-use summaries. Introduce only where profiling justifies or needed for gates; preserve externally observable reification. |

Sources: typing/environment.rs, runtime_conformance.rs, reify.rs; vm/dispatch.rs, send.rs, attribute.rs, interception.rs, proxy.rs, data.rs; semantic lowering. Gate: warmed identical calls avoid specialization solver, type recipe recomputation and duplicate environment allocation; closed calls need no general inference. Cache miss path stays bounded and correct.

## OPT-T30 — Runtime memory and bounded lifetime (PLANNED)

| Task | Scope and completion evidence |
|---|---|
| T30.1 | Inventory all overlay clone sites and allocation ownership. Implement delta/transaction API with atomic canonical commit and rollback. |
| T30.2 | Account for overlay nodes/bytes and type/conformance environments; checked IDs and bounded resource exhaustion. Stress novel dynamic forms and repeated failures. |
| T30.3 | Bound caches, prune stale weak descriptor/type-constructor entries, ensure evictions preserve live handles and re-resolution correctness. |
| T30.4 | PARTIAL: [shared conformance and existential evidence payloads](../../../../logs/opt/2026-12-02-runtime-evidence-share-interned-payloads.md); measure interner duplicate ownership; eliminate large duplicate payload where material; avoid retention regression. |
| T30.5 | Specify root and lifetime model for dynamic metadata. Implement reclamation if needed for initial gates; otherwise explicitly bounded arenas with tested typed failure and follow-up reclamation task. |
| T30.6 | Validate memory plateau for identical warm operations and after discarding guest objects. Compare native and guest retention; separate host allocator high-water mark from live bytes. |

Sources: typing/overlay.rs, environment.rs, context.rs, registry.rs, reify.rs; vm/gc.rs and heap roots. Gate: no whole-overlay clone in normal warm/cold specialization, failure atomicity, tested limits and no unbounded silent metadata growth.

## OPT-T40 — Compile-time typing and const evaluation (PLANNED)

| Task | Scope and completion evidence |
|---|---|
| T40.1 | Profile semantic query phases and budget reports on parser/ecom dependency closures. Attribute high-cost callables and queries; record repeat counts and retained types. |
| T40.2 | Audit invalidation/convergence/replay: no unrelated body recomputation, constructor lifecycle and import evidence remain current; test body edit vs public signature edit. |
| T40.3 | Preserve finite-enum coverage optimization; test scaling by variants, arms, alternatives, nested payload and GADT fallbacks. Optimize general matrix only on measured cases. |
| T40.4 | Audit inference/substitution and candidate search; deduplicate obligations, reuse canonical subgraphs, isolate rejected candidate scratch, index candidates before solver. |
| T40.5 | Audit type relations, associated reduction, conformance proof reuse and static value/type-function evaluation; use authority-correct keys, preserve allocation/identity semantics. |
| T40.6 | Audit budget accounting, depth, cancellation, recursion/cycle and repeated edges; shared nested work/allocation limits. No blanket limit increases. |
| T40.7 | Snapshot/semantic-store memory: measure frozen prefix sharing, retained generations, query product sizes and transient intern churn. Reduce hot allocations while preserving editor/compiler products. |

Sources: telos-semantic/src/session.rs, db/, checker/inference.rs, checker/coverage/, generic_evidence.rs, types/, static_eval/, static_value/, snapshot.rs. Gate: heavy packages reach compile/link without typing-budget collapse; scaling counters reflect relevant work; no loss of diagnostics or proof completeness; static/source-free parity.

## OPT-T50 — Type operations and artifact install (PLANNED)

| Task | Scope and completion evidence |
|---|---|
| T50.1 | Identity/nominal/variant fast paths, bounded subtype/equivalence/hash/algebra caches, DAG-preserving normalization; verify equal implies equal hash, base/overlay parity. |
| T50.2 | Reuse certified membership plans where relevant; no per-test metadata reconstruction; verify runtime-selected TestOf, narrow and incomplete outcome semantics. |
| T50.3 | Lazy reflection materialization and viewer-scoped authority; coordinate required StructuralObservation with reflection implementation owner. |
| T50.4 | Profile decode/validation/relocation/installation and dispatch-world recapture. Batch safe publication; avoid redundant stable identity translation and retained decoded buffers. |
| T50.5 | Identify exact runtime snapshot consumers, project execution facts and reduce unnecessary snapshot retention if material to initial gates. Preserve metadata-only and source-denied authority. |

Gate: common relation kernel stays coherent across artifacts and runtime; artifact load scales with installed graph; ordinary execution pays no reflection cost. Full storage-independent kernel rewrite only if residual cost prevents initial qualification.

## OPT-T60 — Initial qualification (PLANNED)

| Task | Scope and completion evidence |
|---|---|
| T60.1 | Fresh isolated compatible Universe and release toolchain; rerun source/portable/hostile-artifact regressions. |
| T60.2 | Parser complete registered runtime suite and standalone precedence consumer; measure compilation, install and execution independently. |
| T60.3 | IN_PROGRESS: [upstream invocation authority and family specialization](../../../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/t60.3-authority-and-specialization.md); [value-classified data, selected Family, qualified nominal identity corrections](../../../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/t60.3-value-product-and-selected-family.md) verified in focused regressions; specialized static getter and Family gateway verified in focused source-denied regression; Ecom complete dependency compile and real registered tests or checked consumer using public application behavior; preserve structural reflection assertions. |
| T60.4 | HTTP full smoke suite; control SlotMap portable acceptance and parse-kernel runtime. Coordinate semantic blockers rather than hide them. |
| T60.5 | Execute scaling/retention gates and package latency targets; publish measured evidence and explicit residual bottlenecks. |
| T60.6 | Update logs/status, hand off next optimization subplan with remaining profiling data. |

Gate: all required [acceptance conditions](ACCEPTANCE.md) met or specifically reported as blocked. A performance-improved but semantically blocked workload is not a full green qualification.
