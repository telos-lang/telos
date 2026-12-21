> Historical proposal retained from the 2026-12-12 planning snapshot. The [current disposition](../../../../../../plans/optimization/compiler/incremental/03-share-native-dispatch-in-impl-and-trait-passes.md) governs remaining work. Relative Markdown links have been adjusted for this location.

# 03 · Build native dispatch once per compatible semantic pass

**Priority P0. Start here for cold semantic CPU.** Reuse the existing scoped native constructor in trait and implementation processing. The measured signature optimization leaves most remaining registrations outside its lifetime.

## New attribution

I grouped each `checker.context.native_dispatch` span into the shortest enclosing `semantic.update.*` interval using start and end offsets in the pinned [cold](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) and [warm](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) Ecom release checks. Several direct parents are only `semantic.update.total`, so a parent-ID grouping alone misses the conformance concentration.

| Enclosing stage | Cold count | Cold ms | Warm count | Warm ms |
|---|---:|---:|---:|---:|
| Declaration surfaces | 16 | 23.80 | 2 | 3.26 |
| Callable signatures | 4 | 7.09 | 1 | 1.79 |
| Conformances | 318 | 461.64 | 66 | 92.41 |
| Initial body first pass | 75 | 122.22 | 42 | 65.87 |

Cold conformance setup alone covers about 68% of the 680.21 ms conformance interval. Outside signatures, 409 constructions sum to 607.66 ms, about 15% of historical cold semantic time. This includes required first constructions. The [ACQ-039 edited debug build](../../archon/evidence/acq-039-20261208/ecom-e1-root-body-edit-build.perf.json) independently shows counts 2, 1, 66, 42 in table order. Temporal containment locates the stages. Tag direct call sites before claiming their individual shares. These traces predate the working tree.

Three historical warm debug checks also concentrate constructions outside the signature phase. The same interval grouping finds 20 in conformance processing for [cli](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/cli/perf/state-warm-01.json), 106 for [weave-composable-api](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/weave-composable-api/perf/state-warm-01.json) and 170 for [measure](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/measure/perf/state-warm-01.json), with one signature construction each. Use Measure to isolate conformance work and CLI as a smaller control. Compare counts across these traces, keeping their debug timings separate from release.

## Live mechanism

In `telos-semantic/src/session.rs`, find the four direct `CheckingContext::new` calls by their consumers.

* Around 6637 each source trait builds a surface.
* Around 8591 a rebuilt conformance resolves its heads. Around 9084 an inherent impl resolves its target and computed keys.
* Around 10999 the initial pass resolves inherent targets before visiting members. Ordinary body checking in `checker/body.rs` already borrows dispatch.

`checker/context.rs::CheckingContext::new` tests availability, registers the catalog and adds Object tests. `types/native.rs::register_native_surfaces_with_fingerprint` sorts records, resolves forms and decodes selectors during each complete registration. The [ACQ-009 cache](../../../../../../tasks/closed/opt.compile.archon.scoped-native-signature-dispatch-reuse.md) lives from the signature setup to `drop(native_signature_cache)` around 8471. Reapplying the signature patch would miss the three other stages.

## Implementation

1. Add feature-gated origin tags, complete/incomplete counts, rebuild reasons, binder replay cost and detach counts. Reproduce using independent impls and traits at 1, 32 and 256 declarations under one module. Record full registration count separately from availability checks.
2. Generalize the existing private constructor and cache name if helpful. Give conformance processing a fresh cache over one immutable declaration table, linked resolver and append-only working store. Use it for both branches. Keep per-context diagnostics, field attachments, enum/data facts and scope local. Keep dispatch borrowed until local mutation detaches it.
3. Introduce independent caches in the first body pass and trait surface pass. Narrow lifetimes where resolver, store or declarations can change. Never bridge divergent clones, rollback, truncation, revisions or immutable-base replacement using store ID or size alone. If stable prefix ownership cannot be established, reconstruct. Verify binder mapping and ordered source attachment effects on every hit. Preserve complete and incomplete entries, static-definition invalidation, shadowed names, fallback for overlays and core Object tests.
4. Keep ordinary workspace dispatch separate. Keep the existing fresh constructor as the differential oracle. Do not also cache inherent target results in this change.

## Acceptance and rejection

Extend the native cache tests in `checker/context.rs` with full-to-incomplete transitions, changed static roots, replaced generic owner mapping, nested registration and divergent stores. Compare fresh and shared paths through real traits, guarded and rejected conformances, computed keys and generic inherent members. Require identical diagnostics, resolved heads, trait closures, witness plans, signatures, body attachments and canonical products, including failed edit then revert. Exercise source-denied imports.

For a stable complete fixture require one full registration per participating phase per package update regardless of declaration count. Account for every additional rebuild. Measure cold and repeated one-shot Ecom and a trait-heavy package in matched observer-off release runs, then collect detailed attribution separately. Verify reduced registration time survives binder replay and copy-on-write costs in total semantic and check wall time. Keep only the scopes that pass both parity and net cost gates.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.

## Current-tree implementation blueprint (2026-12-12)

This blueprint pins the implementation to the live tree at `2419e4ca65bb`. Preserve `CheckingContext::new` as the fresh semantic oracle; this ticket adds scoped reuse only.

### Files and symbols

Primary implementation:

- `telos-semantic/src/checker/context.rs`
  - `NativeSignatureDispatch`
  - `NativeSignatureContextCache`
  - `CheckingContext::new`
  - `CheckingContext::new_for_signature`
  - `CheckingContext::new_with_dispatch_ref`
- `telos-semantic/src/session.rs`
  - trait-surface construction around the current direct constructor near line 6637
  - conformance-head resolution around line 8591
  - inherent-impl target resolution around line 9084
  - initial body-pass inherent-target resolution around line 10999

Focused cache tests stay in `checker/context.rs`. Semantic differential tests belong in the existing session/incremental suites.

### 1. Generalize the existing signature cache

Rename the private cache so it describes reuse outside signature formation:

```rust
pub(crate) struct NativeCheckingContextCache<'d> {
    declarations: &'d DeclarationTypeTable,
    complete: Option<NativeDispatchSnapshot>,
    incomplete: Option<NativeDispatchSnapshot>,
    name_resolver: Option<&'d LinkedTypeResolver>,
    availability_definitions: Option<Arc<StaticDefinitionTable>>,
    availability: HashMap<ModuleId, bool>,
}

struct NativeDispatchSnapshot {
    dispatch: SurfaceDispatchResolver,
    binders: Vec<(TypeParameterId, TypeParameterData)>,
    store_id: TypeStoreId,
    types: usize,
    kinds: usize,
    parameters: usize,
}
```

Keep the current store-prefix validity contract. A hit remains legal only when:

```rust
cached.store_id == store.id()
    && cached.types <= store.type_count()
    && cached.kinds <= store.kind_count()
    && cached.parameters <= store.parameter_count()
    && cached.binders.iter().all(|(id, data)| {
        store.intern_type_parameter(data.clone()) == *id
    })
```

Rollback, truncation, a divergent store clone, replaced declarations or changed availability authority must reconstruct instead of guessing compatibility.

### 2. Add one cache-aware context constructor

Keep `CheckingContext::new` unchanged. Add:

```rust
pub(crate) fn new_with_native_cache(
    store: &'a mut TypeStore,
    hierarchy: &'a dyn TypeHierarchy,
    resolver: &'a dyn TypeResolver,
    name_resolver: &dyn TypeResolver,
    declarations: &'a DeclarationTypeTable,
    current_module: ModuleId,
    cache: Option<&'a mut NativeCheckingContextCache<'_>>,
) -> Self
```

The hit branch borrows the cached `SurfaceDispatchResolver` through `new_with_dispatch_ref`. The miss branch delegates to the existing fresh constructor behavior. Do not clone the dispatch on the ordinary hit path.

Make `new_for_signature` a thin compatibility wrapper over this constructor while existing callers migrate.

### 3. Create one cache per compatibility phase

In `SemanticWorkspaceSession::update_candidate_with_budget_and_cancel_and_delta`, introduce separate cache instances rather than one cache spanning the whole update:

```rust
let mut trait_surface_native_cache =
    NativeCheckingContextCache::with_linked_resolver(&declarations, &resolver);

let mut conformance_native_cache =
    NativeCheckingContextCache::with_linked_resolver(&declarations, &resolver);

let mut first_body_native_cache =
    NativeCheckingContextCache::with_linked_resolver(&declarations, &resolver);
```

Use them as follows:

- trait-surface cache: context used by `build_trait_surface`;
- conformance cache: both `resolve_conformance_head` and `resolve_inherent_impl_target` during impl/conformance admission;
- first-body cache: inherent-target resolution before first-pass member analysis.

Do not bridge caches across phase boundaries. The surrounding TypeStore and semantic tables can grow between those phases, and phase-local ownership makes invalidation auditable.

### 4. Preserve per-context mutation

The cached dispatch is read-only authority. Diagnostics, scopes, source attachments, data/enum/field facts, observations, flow state and control remain on the individual `CheckingContext`.

If a checker registers a nested/local declaration, detach via the existing `DispatchAccess` copy-on-write mechanism. A cached dispatch must never be mutated in place.

### 5. Instrument exact reuse and rebuild causes

Add bounded perf tags/counters for:

```rust
enum NativeDispatchOrigin {
    Signature,
    TraitSurface,
    Conformance,
    InitialBody,
}

enum NativeDispatchReuseMiss {
    Empty,
    StoreIdentityChanged,
    TypePrefixShrank,
    KindPrefixShrank,
    ParameterPrefixShrank,
    BinderReplayChanged,
    AvailabilityAuthorityChanged,
}
```

Record separately:

- availability checks and hits;
- full native registrations;
- complete versus incomplete entries;
- binder replay count/time;
- dispatch detach count;
- cache hits/misses by origin.

Do not use formatted module/source strings as unbounded perf labels.

### 6. Differential tests

Extend the existing native-cache tests in `checker/context.rs` with:

1. complete authority;
2. incomplete authority;
3. complete/incomplete availability transition;
4. replaced static-definition authority;
5. append-only TypeStore growth;
6. store rollback/truncation;
7. divergent TypeStore clone;
8. binder replay after unrelated interning;
9. local dispatch copy-on-write detachment.

Add semantic fixtures with 1, 32 and 256 independent conformances, generic trait members, computed record keys, guarded/rejected conformances and failed-edit → revert. Compare fresh and cached paths for diagnostics, conformance heads, witness plans, callable signatures, source attachments and canonical products.

### 7. Implementation order

1. Rename/generalize the existing signature cache without changing behavior.
2. Add `new_with_native_cache` and route signature construction through it.
3. Add conformance-phase reuse first; it is the largest historically measured cohort.
4. Add initial-body reuse.
5. Add trait-surface reuse.
6. Differentially test each phase independently.
7. Keep only scopes that reduce total semantic-update and command wall time.

### Completion discriminator

For a stable fixture with N conformances, require:

```text
full native registrations in conformance phase = 1
checker contexts                                = O(N)
semantic products / diagnostics                 = identical to fresh path
```

The optimization changes registration frequency, not semantic context count or observable authority.
