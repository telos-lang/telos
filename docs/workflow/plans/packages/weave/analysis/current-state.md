# Current-state audit

Evidence from inspection of packages/weave source, README, DESIGN/HANDOFF, examples, selected tests and scripts; no runtime claim. Re-read live tree at C0.

| Area | Current evidence | Ergonomic / correctness implication |
|---|---|---|
| Composition | src/intercept/weaver.telos: Weave.of, Weaver.with, transforming<F,X>, build getter, homogeneous stack | Eager layers, last added runs first, caller repeats type map and construction ceremony. |
| Attributes | src/attributes/{cached,lru,retry,metered,circuit_breaker,rate_limit}.telos | Strong receiver-local hidden slots; inconsistent spellings, raw cooldownMs. Preserve ATTR001 semantics. |
| Memoization | src/intercept/memoize.telos: MemoKey(selector,typeArguments,epoch,arguments), store getter, _epochs, fresh/keep | Shared instance risks cross-target results of correct type; mutable Lru exposure; epochs outside bound; expired counters and clear semantics unclear. |
| Retry | src/intercept/retry.telos and attributes/retry.telos | Default retries every non-WeaveError; Retry.attempts already exists but examples verbose; no structured original cause after exhaustion; duplicate loops. |
| Admission | src/intercept/breaker.telos, limiter.telos | Per-selector maps, Whole/PerSelector breaker; Metered quota naming; state getter advances cooldown; need scope/bounds and numeric validation. |
| Contracts | src/intercept/contracts.telos | Mismatched subject type returns true, checked count includes non-applicable checks; silent misconfiguration. |
| Testing | src/testing/{doubles,expect,tape}.telos | Manual logs/stubs/tape wiring; stubs keyed by Selector and Any; replay comparisons/failure strings need review; testkit dependency. |
| Multimethod | src/dispatch/multimethod.telos | on0..3, call0..3; child() creates trie nodes before successful select; failed/ambiguous paths not counted; public ArmNode. |
| Registry | src/dispatch/registry.telos | @Handles; independent C,R; exact DynamicMethod binding; mutable bindings/choices exposed; wrong shapes as NoHandlerError; ambiguous message reports count only; publication order needs stable partial-order semantics. |
| Send/delegation | src/dispatch/{reflective,delegation}.telos | typed/erased/exact/resolve distinct guarantees; dNU Composite/Broadcast/Failover dynamic boundary; failover may repeat side effects. |
| Mirror | src/mirror/{mirror,method_index,surface_compat,conformance,type_text}.telos | viewer-relative metadata strong; convenience reflect<T> lacks explicit viewer counterpart. |
| Inspector | src/mirror/snapshot.telos | getters actively invoked; Unit exclusion insufficient; non-Unit side effects/redaction/budget; leaf comparisons rendered text. |
| Support | src/support/{packs,lru,attempt,viewer}.telos | Pack traversal duplicated, List<Dynamic> iteration workaround, cache depends on MutMap order; foundational utilities may generalize. |
| Packaging | Archon.toml, tests/src, src/fixtures, src/bench | testkit normal dependency; examples and benches import fixture library; root exports aggregate internal machinery. |

## Defect candidates and hazards

W-R01 cross-target cache reuse (P0): wrap two distinct targets with a shared Memoize, same selector/args/result type; assert no leakage. Separate fresh policy attachments from existing live instance sharing. Do not rely on result reification as a semantic isolation proof.

W-R02 contract silent non-applicability (P0): deliberately wrong predicate type vs overloaded family; distinguish strict mismatch from intentional non-applicability. Do not label intentional family filtering a defect without contract context.

W-R03 broad retries (P0 safety): mutation can succeed then raise; document replay, require deliberate policy scope, preserve cause. No automatic idempotency guarantee.

W-R04 trie retention (P1): repeated unique failed and ambiguous signatures must not allocate retained nodes beyond bound. Probe cache capacity zero/negative and unbounded arity prefixes. Count nodes or use bounded structural keys.

W-R05 mutable state authority (P1): callers cannot inject cache values, corrupt registry index or mutate backing lists behind invalidation. Test snapshots with new collection semantics.

W-R06 active inspection (P1): getters may mutate, perform I/O, reveal data; separate metadata vs evaluation. Check cyclic, wide and sensitive objects.

W-R07 resource retention and arithmetic (P1): epoch maps, per-selector buckets/circuits, traces, tapes, caches; establish explicit bounds or declared growth policy. Validate negative delays/factors, overflow and token bucket fractional refill; do not claim bugs until tested.

W-R08 stale docs (P2): README historical spec paths, DESIGN historical blockers, typed-interception compatibility index; update to normative owners. Existing HANDOFF documents ATTR001 release closure, setter-target gap and time-domain ergonomics. Preserve historical evidence.

## External consumers

Initial git grep found packages/attribute-lab/examples/http/src/main.telos imports MethodIndex, Tracer, Tracing, Weave, and weave.support.Packs. Inventory all symbol references, imports, generated consumers and untracked examples before migration; grep results are not exhaustive.
