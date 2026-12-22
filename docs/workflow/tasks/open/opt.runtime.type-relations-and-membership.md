---
ticket_code: T0037
---

# opt.runtime.type-relations-and-membership — Execute runtime type operations against shared local kernels

Priority: P1 (P0 for paths shown hot by profiling) | State: OPEN | Classification: source-confirmed repeated world work; cost not freshly measured | Workstream: T50.1–T50.3 | Depends on: opt.runtime.typing-authority; coordinate opt.runtime.metadata-memory-and-resource-lifetime.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Historical problem and grouped findings

The persistent hierarchy improvement currently covers one specialization path, not all runtime type operations.

- `typing/relation.rs::subtype`, `proper_type_union`, `proper_type_intersection`, `proper_type_relation`, `type_form_equal`, `type_form_hash` (~222–358) each construct RuntimeTypes and call build_hierarchy. build_hierarchy scans every pool and declaration. `runtime_type_kind_matches_base_kind` and `canonical_type_eq` still construct general adapters.
- Behavioral surface/route operations `value_satisfies_surface_row_spec`, `value_satisfies_runtime_surface`, `runtime_type_satisfies_surface_term`, `method_callable_satisfies_target` (~714–954) also rebuild the map and declaration/class index. `RuntimeBehavioralHierarchy::behavioral_surface_for_class` and arm lowering may create further adapters with query-specific Self. Reuse shared data, not mutable arm state.
- `typing/membership.rs` (~1582, 1641, 2340, 2470) creates additional adapters; `certify_total_target_with_steps`, `certify_runtime_descriptor_as_test` and `reflected_value_membership_with_viewer` distinguish certification and admission, but repeated proof cost needs measurement.
- Semantic identity/hashing and canonicalization are not equivalent to raw runtime handle equality. Different base pools and overlay nodes can denote equivalent forms; semantic absorption may require relation work. Preserve bounded/cancelled/unavailable outcomes.
- Reflection must only materialize requested metadata, not inflate normal calls. opt.runtime.metadata-memory-and-resource-lifetime owns context-copy/lifetime changes; this ticket owns proof and observation execution costs.

## Implementation scope

- Migrate general and behavioral relation entry points to the authority from opt.runtime.typing-authority. Borrow hierarchy/class indexes and use compatible forks for relevant types, keeping Self/recipe substitution and viewer-scoped state local. Do not change authority silently by replacing live behavioral semantics with a static snapshot.
- Add safe identity/top/bottom/nominal/exact-case fast paths and bounded memoization keyed by relevant graph, mode and authority. Only definitive decisions can be reused; no false on proof exhaustion. Keep one shared semantic kernel.
- Normalize unions/intersections via flattening, canonical deduplication and indexed nominal/shape checks before general comparisons; measure repeated pairs and avoid distributive blowup. Preserve equality implies equal hash across source, base and overlay.
- Compile or reuse certified membership plans where semantics permit; distinguish exact discriminator, nominal, structural, generic and runtime-selected test paths. Reuse certification only under its original viewer, type and authority. Never make a type carrier more permissive.
- Make behavioral surface discovery and observation proportional to requested class/route/shape. Cache only if actual method/visibility world is part of the dependency contract. Reuse existing reflection materialization, not a parallel descriptor model.

## Acceptance

- Instrument warmed subtype, type algebra/hash, structural/callable matching and TestOf operations; no full-world scans or hierarchy builds after authority setup. Test 100/1k/10k unrelated declarations and large participating union/record graphs separately.
- Existing type-form identity, membership, descriptor and route tests pass; new cross-pool equivalence, absorption, equal hash, exact-case, conditional/structural matching, viewer visibility, changed live edge, captured-world and budget-exhaustion cases pass.
- Demonstrate bounded cache behavior and no new identical type nodes after warmup; explicit reflection does not cause normal execution to materialize descriptors.
- No blanket constant-time claim: novel structural/trait proofs may scale with relevant graph complexity.

## Recommended design — common relation authority with cheap semantic decision lanes

Use the opt.runtime.typing-authority projection to construct an operation-local relation context borrowing persistent hierarchy/indexes and a compatible canonical type prefix. Existing RuntimeBehavioralHierarchy has dynamic viewer, heap and recipe dependencies; split immutable common graph from those query-local inputs. Avoid constructing a second independent semantic store for every behavioral arm if a scoped compatible fork suffices. Inspect relation.rs:393–650 and method_callable_satisfies_target before changing arm Self semantics.

### Proposed dispatch of relation work

| Stage | Operation | Constraint |
|---|---|---|
| 0 | Validate handles, context and authority | Foreign/invalid refs not equality or nonmatch |
| 1 | Identity, top/bottom, exact nominal/case | Only rules justified by semantic relation kernel |
| 2 | Canonical representation comparison, indexed nominal ancestry | Cross-pool same hash needs equality validation; variance and static args preserved |
| 3 | Bounded cached definitive relation | Key includes mode, semantic world and relevant viewer/live dispatch dependencies |
| 4 | Shared semantic proof with scoped scratch | Charge actual relevant graph, return rich outcomes |

Use RelationOutcome (types/outcome.rs:392) rather than compressing Blocked, DynamicBoundary, Cancelled, BudgetExceeded and InternalFailure into false. At existing Option/bool boundary preserve documented behavior, but internally cache only a proven/refuted terminal decision under its exact authority. Refutation is not absence of evidence. Directional subtype cache keys differ from symmetric equivalence keys; canonicalize only when algebraic symmetry is guaranteed.

### Type algebra and identity

Flatten nested same-operator nodes, deduplicate exact semantic identities with collision-safe keys, remove neutral/absorbing elements under normative laws, then consider pairwise absorption only among plausible candidates (nominal origin, structural shape, kind). Preserve canonical deterministic order, exact case distinction, row/pack labels and value arguments; use DAG sharing rather than distribute intersections over unions globally. Pairwise antichain work can still be quadratic in relevant members; meter and report it instead of promising constant time. If hashing needs normalization, equality and hash must use the same canonical equivalence law and authority. The digest index in registry.rs is a lookup accelerator, not proof of identity. Test intentional collision fixtures, reordered union/intersection, absorption, exact cases, base/overlay and unrelated pool IDs.

### Membership and reflection

Separate a certified target plan (type + authority + viewer + mode) from checking a particular value. A nominal/case plan can carry classifier/discriminator and necessary applied-argument proof; a record/pack plan contains field/lane obligations and remainder policy; a callable plan carries exact behavioral shape and access requirements. Compile only if the current totality/certification contract allows it. Reuse target certification, not arbitrary Boolean result for mutable guest values. Dynamic target checks, existential evidence, recursive structural values and method visibility still need runtime evaluation. Maintain tri-state or richer membership outcomes; no cached incomplete=false.

Structural and callable matching should consult actual captured or live dispatch authority specified for the operation. A surface cache keyed only by ClassId is insufficient when viewer, side, method mutation, receiver generic Self or open shape differ. Cache immutable observed shapes or signature plans, not guest mutable object values. opt.runtime.metadata-memory-and-resource-lifetime owns graph/context copies.

### Implementation sequence and tests

1. Migrate subtype and proper type algebra to persistent compatible authority, preserve shared kernel behavior. Introduce differential old/new test harness with exact outcomes.
2. Migrate equality/hash/kind and remove eager parameter import, instrument normalized node/edge counts; then migrate behavioral surface calls and local arm query state.
3. Add bounded canonical decision caches for measured common operations; ensure cache byte policy from opt.runtime.metadata-memory-and-resource-lifetime. Test publication invalidation and live edge changes; use proof-relevant authority rather than global dispatch epoch for purely nominal facts if proven safe.
4. Add certified membership plan reuse and exact case fast path. Test explicit Dynamic, erased generic argument, inaccessible member, incomplete proof, source-denied structural/callable target, mutable value and changed dispatch capture.
5. Scale unrelated world 100/1k/10k and relevant type graph separately. Assert zero warm hierarchy rebuild/parameter scan, bounded cache entries and new canonical nodes. Track actual participating relation pairs, normalization edges, target certification calls and descriptor materialization. Only compare equal semantic workload, not shortcut away guest assertions.


## Historical 2026-12-03 architecture verification

**Verdict: CONFIRMED.**

The current general relation entry points still construct `RuntimeTypes` and call `build_hierarchy`: subtype, proper union/intersection, general relation, type-form equality and hashing all follow this path. Behavioral-surface operations do the same with ordinary or recipe-aware adapters. `build_hierarchy` scans every loaded pool and every declaration, consults live class edges and translates superclass templates. General no-snapshot adapters also preintern all registered parameters.

This is source-confirmed whole-world work for a local query. It is not yet a measured release bottleneck. The existing `RuntimeMetadataHierarchy` proves that persistent immutable setup is possible, but direct replacement is blocked on opt.runtime.typing-authority because relation semantics must combine canonical semantic authority with the correct live/captured hierarchy dependencies.

Acceptance should include a world-size-independence experiment: fixed local relation input with increasing unrelated declarations, with hierarchy-build, adapter-construction and participating-relation counters.

See `../audits/2026-12-03-architecture-verification/runtime-architecture.md`.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. A reusable metadata hierarchy and prefix-aware subtype path exist, with source tests for live edges and publications. General relation callers still require a census of authority and hierarchy construction.

Source anchors: `telos-core/src/typing/relation.rs::build_hierarchy, RuntimeMetadataHierarchy, subtype_with_hierarchy_prefix`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
