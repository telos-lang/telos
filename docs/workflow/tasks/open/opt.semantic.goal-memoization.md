---
ticket_code: T0140
---

# opt.semantic.goal-memoization — Reduce relation hit cost and share certified canonical goals

State: **OPEN / PARTIAL — relation-cache hit-cost changes are structurally verified; canonical cross-context goal reuse and release qualification remain.** See [structural slice record](../../logs/opt/2026-12-07-semantic-relation-cache-hit-path.md).
Priority rank: **5 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **L–XL**  
Expected benefit: **Very high potential for repeated proofs; duplication unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline; candidate authority before open-world or persistent goals; environment identity before wider sharing.

## Existing ownership

- [opt.semantic.relation-context-memoization](../closed/opt.semantic.relation-context-memoization.md)
- [opt.semantic.definitive-relation-scope](../closed/opt.semantic.definitive-relation-scope.md)
- [opt.semantic.probe-local-exact-reuse](../closed/opt.semantic.probe-local-exact-reuse.md)
- [opt.semantic.inference-relation-projection-proof-work](opt.semantic.inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

The 2026-12-07 slice reduced relation-cache hit lookup and cloning costs and precomputed generic-evidence constraint hashes. Canonical goal sharing across contexts, broader authority and dependency replay, and release benefit remain unimplemented or unmeasured.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/types/relation.rs#L449-L560`](../../../../telos-semantic/src/types/relation.rs#L449-L560)
- [`telos-semantic/src/checker/context.rs#L1765-L1808`](../../../../telos-semantic/src/checker/context.rs#L1765-L1808)
- [`telos-semantic/src/checker/context.rs#L3415-L3460`](../../../../telos-semantic/src/checker/context.rs#L3415-L3460)
- [`telos-semantic/src/generic_evidence.rs#L1941`](../../../../telos-semantic/src/generic_evidence.rs#L1941)

## Required target

Optimize existing hit path, define collision-resolved immutable authority, then share definitive closed goals across contexts. Canonical inference-variable goals and portable constraint responses are later gated slices, not a replacement solver.

## Implementation sequence

1. Baseline duplicate goals by authority, hit overhead, evidence clones, dependency merge costs, cache capacity and eviction. Reduce duplicate hash lookup and unnecessary environment reconstruction while preserving exact dependency replay and budget checks.
2. Define revision/lifetime-qualified hierarchy, variance, store and generic environment identity. Use structural equality/interning rather than ordinary hash as sole authority; review shared probe lifetimes and type-store overlay identities.
3. Start a bounded revision-scoped cache for closed context-independent relations. Reuse existing definitive outcome eligibility, replay all observed dependencies, exclude unresolved projections, cycles, ambiguity, budget/cancel/internal results. Validate depth/resource eligibility and no stale local proof use.
4. Extend to certified receiver projection/conformance goals only after complete positive/negative candidate authority. Distinguish pure structural substitution cache from authority-dependent normalization.
5. Measure canonicalization profitability before introducing canonical binders. First subset: ordinary inference variables under a closed environment; return certainty, constraints/substitutions, evidence and dependencies, instantiate into caller with escape checks. Keep rows/packs/kinds/static domains/rigids/existentials/GADT out until individually certified.
6. Bound memory across revisions, avoid cache poisoning by recursive provisional results; use existing query graph/persistence policy for durable products, not a parallel persistent cache authority.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No process-global pair-only cache, no storing operational terminals as false, no broad canonical solver rewrite before evidence.

## Detailed implementation contract

### Existing cache and authority risks

The current bounded cache is intentionally more conservative than a general process-wide relation table. Preserve its cycle eligibility and dependency capture. The context constructs authority from store ID, variance epoch, wrapper address and a hash of assumptions; the generic-evidence path may own/copy evidence before lookup. These are opportunities to reduce preparation cost, not evidence of an existing observed wrong answer. A pointer can be reused after a wrapper's lifetime, and a hash is not proof of structural equality; neither may become the sole widened-cache authority.

### Patch A — quantify and optimize the existing hit path

Instrument relation requests by kind, exact authority and outcome, recursive memo hits versus scoped hits, key preparation time, dependency replay, cache admission/eviction, assumption materialization and memory. A cheap identity relation should not pay for expensive cache preparation unnecessarily, provided control and dependency semantics permit the bypass. Replace contains_key/get with a single lookup where the actual code and borrow contract permit it. Avoid copying dependency payload repeatedly; use immutable shared handles or interned sets where measured, with exact replay into the caller.

### Patch B — exact environment identity

```rust
struct GoalAuthority {
    store: TypeStoreIdentity,
    hierarchy: HierarchyRevision,
    variance: VarianceEpoch,
    environment: GenericEnvironmentId,
}
struct ClosedRelationKey {
    authority: GoalAuthority,
    relation: RelationKind,
    left: TypeId,
    right: TypeId,
}
```

Intern immutable environment data under exact equality, potentially with parent-plus-delta composition. Include all assumptions, rigid scopes, branch proof sets and local constraints that the relation can observe. A closed goal must be certified free of local/rigid/projection dependence, or have a narrower correct authority. Identity of a frozen parent and local overlay must prevent confusing different TypeId namespaces. In-process IDs are not stable artifact keys.

### Patch C — revision-scoped certified reuse

| Result | Initial disposition |
|---|---|
| Definitive cycle-free proof | Admit with dependency set |
| Definitive refutation | Admit only with complete negative authority |
| Unresolved/blocked/dynamic | Recompute or defer; not false |
| Ambiguous | Defer unless completeness and result payload separately certified |
| Provisional recursive result | Do not independently admit |
| Cancelled/budget/internal | Never cache as semantic conclusion |

Every cache hit checks current authority, cancellation and resource rules, replays observed dependencies, and returns the correct proof/refutation payload. A recursion depth or remaining grant can influence eligibility; preserve hard limits and existing operational control rather than manufacture a terminal from cached logical false. Bound cache entries and retained bytes; use an eviction policy with measured hit benefit. Revision retirement must release obsolete entries unless they are safely shared immutable products.

Start with assumption-independent closed nominal relations and pure structural cases. Extend to receiver projection and conformance only after candidate-index authority includes empty, blanket, fallback and derived buckets. Do not share inference-local variable IDs between callables.

### Patch D — canonical generic goals (conditional milestone)

Only after duplicate-goal measurements justify it, canonicalize ordinary inference variables by first occurrence in a structurally canonical predicate plus environment. A response contains certainty, canonical substitutions, residual constraints, evidence and observed dependencies. Instantiate the response into the current caller's solver under a transaction; check kinds, scope/universe/escape restrictions, and existing obligations. Two equivalent variable-numberings must share a key without sharing actual local IDs.

```text
goal(?v17, ?v21) -> canonical goal(^0, ^1)
cached response: ^0 <: Bound, ^1 = Concrete
instantiate -> constraints on caller-local variables only
```

Rows, packs, static values, higher-kinded forms, rigid/existential variables and GADT branch refinements require separately certified encodings. Leave them on existing paths until their response and scope semantics are complete. Do not equate canonicalization with normalization of every projection.

### Verification and cost model

| Mutation / condition | Required cache behavior |
|---|---|
| Same closed goal in two callables | Reuse within exact revision |
| Different assumptions with equal hash | No conflation |
| Reused wrapper address | No stale authority hit |
| Variance, hierarchy or header edit | Invalidated appropriately |
| New matching or blanket conformance | Invalidate negative proof |
| Recursive provisional proof | No independent definitive hit |
| Same goal with different local variable IDs | Correct caller-local constraint relocation |
| Cancellation at hit | Operational terminal honored |

Report key preparation plus lookup plus dependency replay versus recomputation; retained cache bytes and hit distributions by relation kind; cold, repeated-callable and revision edit cases. If canonicalization costs exceed savings for a family, retain simpler closed reuse. Closure may be staged by certified family, but the ledger must name unsupported canonical forms and outstanding authority gates.

## Verification and acceptance

- [ ] Cold/cache parity with hierarchy/variance/assumption/visibility changes, identical-looking local variables, collision tests, depth limits, cycles and cancellation.
- [ ] Cache hits replay exact dependency reads including negative candidate sets where applicable; no local inference identity leaks.
- [ ] Repeated identical closed goals across independent callables compute once per certified authority; measure hit overhead and memory growth.
- [ ] For canonical variable slice, distinct inference contexts receive equivalent but correctly relocated constraints; unsupported forms fall back.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/types/relation.rs::ScopedRelationCache admits definitive outcomes; checker/context.rs holds the scoped cache and replays exact observations. The relation cache hit-path slice has recorded structural evidence.

Cross-context sharing still requires collision-resolved immutable authority, bounded retention and dependency replay. No release gain follows from hit-path source changes alone. No tests or builds were run for this review.
