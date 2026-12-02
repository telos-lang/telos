# Verification contract

No implementation claim without focused executable evidence. Before each checkpoint record exact HEAD, git status scoped and global summary, compiler binary/toolchain/artifact provenance, command, exit status, diagnostic, expected vs actual, blockers and paths. Re-run on active branch; preserve negative evidence. Use docs/tasks for atomic confirmed compiler blockers, cross-link callable-dispatch-reflection/universe-collections/etc; do not hide blockers as broad Weave changes.

## Required gates

Baseline from repository root:
```sh
git status --short
packages/weave/scripts/verify.sh
```
Existing verify runs archon check, test runtime, cache_attributes example, service_stack check, cache benchmark check, negative attribute diagnostic probes. Extend to actually run service example when supported, check/run new examples, targeted suites and probes. Use ARCHON_BIN override only with recorded provenance. No destructive cache cleanup on active branch. Test downstream packages/attribute-lab HTTP example and discovered consumers.

| Gate | Positive evidence | Negative / differential evidence |
|---|---|---|
| Direct composition | each function returns correct S or mapped S, defaults/injection, no builder | wrong S/handler rejected, no nominal widening/private selector leakage |
| Reusable decorators | same config across unrelated targets, fresh state, shared sinks intentional | cross-target memo pollution, shared circuit/budget only deliberate |
| Order | outer-first entry, reverse exit; nested functions equal weave; cache skips inner | retry/catching order, audit/security above cache, compatibility builder last-first |
| Transform | catching/deferring/quieting/measuring map generics/rest/getters, repeatable thunk | incompatible map rejected, reserved root untouched, no selective runtime type erasure |
| Attributes | lowercase names, exact target, static Duration, receiver/generic isolation, overloads | negative configs, setters, class-side hidden state, invalid const, legacy metadata and no double application |
| Memo | TTL, invalidation/reset, cache keys egal incl NaN/+0/-0, no Hash evidence, errors uncached | shared receiver result leak, arbitrary mutation prevented, epoch map/resource bounds |
| Resilience | fake clock/sleeper, total attempts, terminal policies, cause, half-open probe | side-effect replay documented/tested, invalid schedule, neutral failure, overflow |
| Contracts | exact typed pre/post, family applicability | invalid predicate mismatch rejected/reported, non-applicable not counted as executed |
| Multimethod | 0/1/2/3/4+ args, specificity, generics, labels if supported, cache flush | failed/ambiguous unique types retained nodes, duplicate, wrong argument types |
| Registry | typed result association, discovery, exact bound method, ordered events | bad shape, result mismatch before execution, duplicate, ambiguity candidates, partial registration |
| Reflection | explicit viewers, descriptor/live world, compatibility oracle | private leaks, getter side effects, cycles, depth/node budgets, redaction |
| Testing | spy/stub/mock/record/replay ergonomic constructor, immutable queries | invalid stub type at registration, strict unexpected calls, divergence types, tape growth |
| Packaging | root/domain imports, tests root, downstream clean build | internal implementation inaccessible, legacy compatibility where promised |

## Artifact matrix

Representative attributes, proxy composition and transforms must agree across (1) source runtime, (2) incremental rebuild, (3) semantic-artifact downstream compile, (4) fresh executable-artifact load and runtime. Compare reflection metadata, declaration identity, proof/evidence, target isolation, fresh runtime slots, diagnostics and result/exception behavior. ATTR001.C1.P7 release closure remains external gate; no Weave serializer.

## Performance and resource evidence

Run existing cache_attributes, intercept_overhead, dispatch_paths, reflection_cost, memory_churn benchmarks and measure-memory.sh; record baseline vs new comparable toolchain/workload. Include direct vs function wrapper vs old builder; depth 1/2/4/8/16/32; typed composition allocation; repeated cross-target attachment; cache hit/miss/expired/invalidated; failed dispatch retention; registry discovery, reflection and capture bounds. Record ns/op best/median/worst and drift, peak RSS and retained counters/nodes. Do not invent thresholds or claim regression from incomparable artifacts; agree budgets from baseline. No accidental proxy layer added merely for facade; no extra erasure/retyping beyond required boundary.

## Ergonomic acceptance

Canonical examples demonstrate direct construction, functional wrapping, composition, clear explicit mutation, typed durations, selector convenience, typed registration and reports without unnecessary generic parameters or manual Options. Track actual supported forms vs blocked sketches. Negative compile probes must assert diagnostic class/message, not just nonzero exit. No production workaround silently changes semantics. All exports TelosDoc and behavior/order/error/ownership documented.

Use [case-matrix.md](case-matrix.md) for stable executable case IDs and checkpoint-specific closure.
