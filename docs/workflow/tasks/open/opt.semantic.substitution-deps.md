---
ticket_code: T0143
---

# opt.semantic.substitution-deps — Skip unaffected type subtrees and reuse certified specialization

State: **OPEN / PARTIAL — closed and disjoint dependency summaries are structurally verified for certified forms; broader type coverage and release qualification remain.** See [structural slice record](../../logs/opt/2026-12-07-semantic-substitution-closed-disjoint-deps.md).
Priority rank: **6 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High potential on generic-heavy compilation**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline; coordinate opt.semantic.goal-memoization authority identities.

## Existing ownership

- [opt.semantic.substitution-and-projection-rewrite-memoization](../closed/opt.semantic.substitution-and-projection-rewrite-memoization.md)
- [opt.semantic.inference-relation-projection-proof-work](opt.semantic.inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

The 2026-12-07 slice added free-dependency summaries and an early exit for certified closed or disjoint subtrees. Unsupported forms conservatively return Unknown; checked-path parity, receiver-specialization reuse, and release benefit remain outstanding.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/types/substitution.rs#L165-L221`](../../../../telos-semantic/src/types/substitution.rs#L165-L221)
- [`telos-semantic/src/types/substitution.rs#L582-L655`](../../../../telos-semantic/src/types/substitution.rs#L582-L655)
- [`telos-semantic/src/types/specialization.rs#L157-L245`](../../../../telos-semantic/src/types/specialization.rs#L157-L245)
- [`telos-semantic/src/types/store.rs#L1596`](../../../../telos-semantic/src/types/store.rs#L1596)

## Required target

Conservative free-binder summaries enable zero traversal for unaffected canonical subtrees. Reuse pure rewrite memos and authority-qualified owner specialization without weakening checked failure behavior.

## Implementation sequence

1. Inventory all TypeData and scoped forms, row/pack/static arguments, lambda binders, projections and checked/unchecked substitution paths. Define which dependencies are free and which depend on external authority. Count nodes visited, structural allocations, repeated environments and receiver-owner queries.
2. Introduce a compact immutable summary (closed, small set, general set, unknown). Unknown never proves disjointness. Store only if retention cost is justified; avoid scanning entire store to initialize every summary.
3. Expose substitution domain and return original TypeId before clone/traversal when exact disjointness establishes unchanged denotation. Respect checked validation obligations; a skip cannot bypass validation that would otherwise fail. Include static value binding, row tails, pack mapping and binder shadowing or conservatively fall back.
4. Reuse compatible memo across multiple top-level roots under the same immutable substitution, separating checked and unchecked results and arena/authority identity. Avoid persisting arena-local IDs.
5. Add bounded receiver-to-owner specialization reuse keyed by receiver, owner, store/hierarchy and generic-header authority. Retain original Self identity, unsaturated symbolic parameters, row-kinded forms, implicit canonical Any and invalid-template handling; cache only eligible outcomes and replay observed dependencies.
6. Measure summary build cost, cache hit cost, retained bytes and reduction in rewrite/allocation before expanding.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

Do not replace TypeStore, introduce eager global summary scans, or merge checked/unchecked cache semantics.

## Detailed implementation contract

### Existing rewrite behavior and opportunity

The current checked and unchecked substitution paths memoize within an application; they already have a leaf fast path and preserve identity when a reconstructed form is unchanged. This avoids some interning but does not avoid entering an unaffected nonleaf subtree or cloning its payload. A generic signature can contain many closed nested types even when only one type parameter is replaced. The target is a zero-traversal identity decision before the structural clone, not a second type normalization pass.

Receiver specialization is a related repeated computation but has a different authority boundary: it walks the nominal hierarchy, binds owner parameters, builds a path and retains original receiver for Self. A pure rewrite summary alone cannot justify caching hierarchy-dependent specialization.

### Patch A — free-dependency classification

Build an exhaustive match against the live canonical type algebra. For every variant document free parameter domain, whether a binder shadows identities, and whether a checked operation can fail even without substitution overlap.

| Form family | Required analysis |
|---|---|
| Closed primitives/nominals | Confirm no rewrite-sensitive payload |
| Parameter/static argument | Distinguish type and value bindings |
| Applied form | Union origin and argument dependencies |
| Record row | Field types and tail parameter; row binder/lacks semantics |
| Tuple/pack/mapped pack | All lanes, expansion source, mapped binder scope |
| Callable/type lambda | Free dependencies excluding bound parameters; scoped terms |
| Projection/static application | Subject, arguments and any external normalization authority |
| Unknown/new form | Conservative Unknown until certified |

A summary can be a compact tagged closed/single/small-set/general/unknown representation. Use immutable canonical identities and lazily compute or maintain summaries at interning where cost justifies it. A Bloom-style approximate summary is acceptable only as a negative test with no false negatives; positive overlap can fall back. Do not infer closed from an incomplete visitor.

### Patch B — early exit and reusable sessions

```rust
fn apply_certified(ty: TypeId, subst: &Substitution, cx: &mut RewriteContext)
    -> Result<TypeId, RewriteError>
{
    if cx.can_skip_checked_work(ty)
        && cx.dependencies(ty).proven_disjoint(subst.domain())
    {
        return Ok(ty);
    }
    cx.rewrite_existing(ty, subst)
}
```

The checked-path predicate is essential: empty overlap does not necessarily imply that validation/normalization obligations can be skipped. Verify checked and unchecked semantics independently and preserve exact errors. A summary lookup must be cheaper than the traversal it avoids. Start with closed/disjoint applied subtrees, then extend by type family. Reuse memo across signature parameter/result roots with the same immutable substitution and arena, not across unrelated binder contexts. Store checked failures only if their identity and authority are complete; initially prefer successful pure rewrites.

### Patch C — receiver specialization reuse

Use an exact key over receiver TypeId, target owner, hierarchy/store and generic-header authority. Preserve full ReceiverSpecialization environment and path if consumers require it; a compact memo may store a shared immutable environment/path and avoid reconstructing the same result. Track hierarchy reads for dependency replay; no unqualified cache for TargetNotReachable in mutable worlds.

Verify these current behaviors explicitly:

- Unsaturated nominal/class-object forms synthesize symbolic owner parameters, including row-kind parameters.
- Original receiver identity binds Self, even when owner is inherited.
- Only the canonical Universe Any implicit-root case is permitted; same-spelling declarations do not acquire root behavior.
- Invalid explicit generic superclass template and inheritance cycles are not recovered as implicit Any.
- Resource terminal/cancellation never become a cached specialization failure.

### Patch D — ownership and instrumentation

Coordinate the environment identity with goal-memoization. A pure substitution memo can be narrow and revision-local; projection normalization and specialization require additional observed authority. Do not create a second canonical TypeStore or persist local TypeId cache keys.

Measure summary computations and bytes, closed/disjoint fast hits, overlap/unknown fallbacks, visited nodes and cloned TypeData payloads, rewrite allocations, memo hit rate and receiver path length. Include construction and lookup cost on small simple types.

| Scaling / parity fixture | Required observation |
|---|---|
| Deep closed subtree beside T | No traversal of closed subtree after summary |
| Nonempty unrelated substitution | Identity and no affected node visits |
| Scoped shadowed parameter | No accidental substitution into binder |
| Row/static/pack/projection | Equivalent checked/unchecked results or fallback |
| Invalid checked input | Same error; fast path cannot hide validation |
| Repeated inherited generic receiver | Certified reuse, correct Self/path |
| Header/hierarchy edit | Recompute under new authority |

Record which forms are certified rather than marking the entire type algebra optimized based on an ordinary nominal test.

## Verification and acceptance

- [ ] Differential substitution across all type forms including scoped binders, static arguments, rows/packs and checked errors; unknown summaries use reference path.
- [ ] Growing closed/unaffected subtrees at fixed changed binder path does not increase visited nodes after summary availability; prove no clone on certified disjoint hit.
- [ ] Receiver projection tests for canonical Any, unrelated same-name declaration, generic superclass, unsaturated class-side receiver and invalid/cyclic hierarchy; cancellation preserved.
- [ ] Matched release generic workloads show net benefit including summary retention/build costs.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/types/store.rs::free_type_deps and types/substitution.rs::apply_with_arena_memo implement closed/disjoint skipping. Metered control deliberately uses Unknown to preserve traversal accounting. types/specialization.rs::specialize_receiver_to_owner is the owner-relative seam.

Keep unsupported summaries conservative and preserve checked validation. Qualify compatible rewrite sessions and authority-qualified receiver specialization separately. No tests or builds were run for this review.
