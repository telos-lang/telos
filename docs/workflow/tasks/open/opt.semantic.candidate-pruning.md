---
ticket_code: T0137
---

# opt.semantic.candidate-pruning — Filter candidates by definitive cheap contradictions before solving

State: **OPEN / PARTIAL**
Priority rank: **4 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High for search-heavy applications; frequency unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline; opt.semantic.candidate-index for discovery; transaction work desirable but not required for structural filtering.

## Existing ownership

- [opt.semantic.inference-relation-projection-proof-work](../open/opt.semantic.inference-relation-projection-proof-work.md)
- [opt.semantic.open-world-candidate-buckets](../open/opt.semantic.open-world-candidate-buckets.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Contextual variant resolution probes multiple candidates and checks diagnostics/status to reject only established contradictions. Trait candidate discovery can lead to expensive head matching and proof search. Inherited-conformance discovery already skips eligible leaf traits whose recorded surfaces have no supertraits and whose argument counts match. It observes the surface when a dependency recorder is present. Audit the remaining application paths before adding filters.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/expression.rs#L6166-L6225`](../../../../telos-semantic/src/checker/expression.rs#L6166-L6225)
- [`telos-semantic/src/checker/context.rs#L2538-L2556`](../../../../telos-semantic/src/checker/context.rs#L2538-L2556)
- [`telos-semantic/src/checker/call.rs`](../../../../telos-semantic/src/checker/call.rs)
- [`telos-semantic/src/trait_dispatch.rs#L523`](../../../../telos-semantic/src/trait_dispatch.rs#L523)

## Required target

Use cheap, sound eligibility filters before constructing inference frames or elaborating context-dependent arguments. Separate candidate discovery, definitive rejection, scheduling and normative selection.

## Implementation sequence

1. Trace production candidate discovery and selection, distinguishing contextual variant, inherent/conditional, trait and callable-route semantics. Inventory existing selector/shape/visibility/kind checks and record candidates before/after each stage.
2. Reuse canonical callable/signature and selector products to derive a descriptor for receiver family, dispatch side, labels/rest lanes, arity, required kinds and fixed contracts. Do not build a competing signature store; update descriptor with owning product.
3. First apply only definitive structural contradictions before candidate-local inference. Then apply established contract or bound contradictions using current semantic authority and exact dependencies; unresolved/blocked/dynamic/terminal is not a mismatch.
4. Preserve access checking stage, ambiguity, precedence, specificity, coherence and diagnostics. Candidate ordering can improve search but cannot change normative selection or bypass required completeness/terminal observations.
5. Share candidate-independent facts only with evidence that expected type, flow, scope and inference context do not affect them. Untyped literals, lambda and shorthand contextual elaboration remain candidate-sensitive unless certified.
6. Integrate transactional probes when available. Instrument rejects by reason, solver attempts, repeated argument visits, selected/ambiguous results and operational terminals.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No heuristic rejection, first-success selection, changed overload semantics, or blanket assumption that every generic call forks.

## Detailed implementation contract

### Context: applicability is not selection

The production contextual-variant probe is explicit about incomplete analysis: Blocked, Suppressed, DynamicBoundary, Cancelled, BudgetExceeded and InternalFailure are not established contradiction. Preserve that rule through the new prefilter. The [call application target](../../../../telos-semantic/src/checker/call.rs#L61-L84) carries signature, selected callable/target, authority, specialization, fixed generics, declaration generics, data-constructor shape and access-denied state. These existing products distinguish different application lanes; derive descriptors from them rather than introducing an alternate dispatch model.

An index decides which declarations must be considered. A prefilter proves which discovered candidates cannot work. A scheduler chooses when to explore remaining candidates. A selector applies the language's normative rules. These four steps must not collapse into a heuristic first-success mechanism.

### Patch A — caller classification

Create a census for contextual variants, inherent/conditional lookup, trait-evidenced selection, data constructors, callable values, union arms, route heads and bilateral applications. For each record the existing selector/shape checks, when context is synthesized, whether a candidate probe or inference frame is created, what authority is available, what distinguishes rejection from terminal, and when diagnostics are published. Do not invent overload behavior for a call family that has already selected a target.

### Patch B — cheap filter ladder

| Stage | Safe reject only if | Defer when |
|---|---|---|
| Selector / side | Required identity cannot match | Existing alternative lookup lane may apply |
| Pack/argument shape | Arity/label/lane incompatibility proven by authoritative matcher | Rest/spread/default or structural mapping unknown |
| Receiver family | Conservative head classifier excludes match | Generic or projection head unresolved |
| Kind | Actual known kind incompatible with required kind | Context-dependent expression not elaborated |
| Fixed contract | Definitive relation refutation under exact authority | Inference variables or conversions may affect result |
| Guard | Exact proof establishes impossibility | Guard blocked, ambiguous or dynamic |
| Visibility | Existing normative access policy excludes candidate at this stage | Access error must remain for diagnostic or selection semantics |

Use a triage result such as:

```rust
enum Precheck {
    Reject(DefinitiveRefutation),
    Defer(ObligationSet),
    Ready(EstablishedPremises),
    Terminal(OperationalTerminal),
}
```

The refutation records reason and authority, so an optimized no-match diagnostic still has correct causal origin. A terminal short-circuits under the same control policy as reference checking. Existing pack/argument binding helpers in call.rs should supply shape semantics; do not reimplement their rules with a simplistic arity check.

### Patch C — candidate-independent arguments and scheduling

An argument can be reused between candidates only if synthesis is independent of expected type, flow, inference variables, contextual variant ownership and local proofs. For instance, a known canonical local value may offer a reusable semantic fact, while shorthand enum cases, lambdas, numeric literal elaboration and dependent constructor fields may not. Preserve source evaluation semantics and exactly-once publication. Cache a reusable fact, not an already-published checked expression in a speculative context.

Prefer stable ordering by explicit existing specificity or deterministic cheap restrictiveness only if all required candidates are still considered. A proven candidate is not an excuse to skip a competitor needed for ambiguity/coherence. Resource terminal precedence must remain stable under any reordering; first version should preserve reference ordering.

### Patch D — integration and acceptance

1. Start with a prefilter in the contextual-variant discovery path, with a debug/reference comparison of candidate sets and diagnostics.
2. Reuse the canonical index for explicit/derived trait search; only filter after all required buckets have been observed.
3. Add cheap filters to other production families individually after caller-specific parity, retaining authoritative fallbacks for context-dependent lanes.
4. Record discovery count, rejection by reason, full inference/probe count, context-sensitive argument elaboration count, solver terminal, selected/ambiguous/no-match and any reused facts.

| Test | Expected |
|---|---|
| Multiple variants with same selector | Only proven mismatch removed |
| Expected type changes candidate | No unsafe shared argument synthesis |
| Labeled/rest/spread packs | Existing shape matching preserved |
| Inaccessible but otherwise best candidate | Existing selection/diagnostic policy unchanged |
| Ambiguous derived and explicit witnesses | No first-success shortcut |
| New matching impl or guard edit | Negative observations invalidate |
| Finite grant / cancellation | Not reported as ordinary inapplicable |

Benchmark with many definitely incompatible candidates and fixed viable set; require full probes to follow the viable set while counting index and filter cost. On realistic packages, report how many application families actually use this path before claiming broad checker acceleration.

## Verification and acceptance

- [ ] Differential candidate set and selection tests including labels, packs, rows, kinds, generic/conditional guards, inaccessible candidates, contextual literals, GADT, ambiguity and no-match diagnostics.
- [ ] A previously viable but unproven candidate remains viable; cancellation/budget exhaustion is not interpreted as inapplicability.
- [ ] For growing definitely incompatible candidates, full speculative solves stay bounded by viable alternatives; preserve dependency observations for absent/matching additions.
- [ ] Release measurements on confirmed candidate-heavy workloads; defer additional heuristics if benefit is not material.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN / PARTIAL**. Production inherited-conformance discovery skips authenticated leaf traits that cannot supply the requested supertrait before directional matching. It retains unresolved candidates and records surface reads where requested. Broader application and contextual-variant filtering remain unimplemented. Reuse the canonical matcher and preserve terminal outcomes.

The source evidence comes from `telos-semantic/src/impls.rs::query_target_filtered_controlled`, `resolve_conformance_evidence_with_control` and the focused test `inherited_discovery_prunes_only_authenticated_leaf_contracts`. This review inspected source only. Earlier test and timing results retain their recorded scope.
