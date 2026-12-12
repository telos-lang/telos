# 03 · Build native dispatch once per compatible semantic pass

**Priority P0. Start here for cold semantic CPU.** Reuse the existing scoped native constructor in trait and implementation processing. The measured signature optimization leaves most remaining registrations outside its lifetime.

## New attribution

I grouped each `checker.context.native_dispatch` span into the shortest enclosing `semantic.update.*` interval using start and end offsets in the pinned [cold](../archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) and [warm](../archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) Ecom release checks. Several direct parents are only `semantic.update.total`, so a parent-ID grouping alone misses the conformance concentration.

| Enclosing stage | Cold count | Cold ms | Warm count | Warm ms |
|---|---:|---:|---:|---:|
| Declaration surfaces | 16 | 23.80 | 2 | 3.26 |
| Callable signatures | 4 | 7.09 | 1 | 1.79 |
| Conformances | 318 | 461.64 | 66 | 92.41 |
| Initial body first pass | 75 | 122.22 | 42 | 65.87 |

Cold conformance setup alone covers about 68% of the 680.21 ms conformance interval. Outside signatures, 409 constructions sum to 607.66 ms, about 15% of historical cold semantic time. This includes required first constructions. The [ACQ-039 edited debug build](../archon-check-performance-qualification/evidence/acq-039-20261208/ecom-e1-root-body-edit-build.perf.json) independently shows counts 2, 1, 66, 42 in table order. Temporal containment locates the stages. Tag direct call sites before claiming their individual shares. These traces predate the working tree.

Three historical warm debug checks also concentrate constructions outside the signature phase. The same interval grouping finds 20 in conformance processing for [cli](../archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/cli/perf/state-warm-01.json), 106 for [weave-composable-api](../archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/weave-composable-api/perf/state-warm-01.json) and 170 for [measure](../archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/measure/perf/state-warm-01.json), with one signature construction each. Use Measure to isolate conformance work and CLI as a smaller control. Compare counts across these traces, keeping their debug timings separate from release.

## Live mechanism

In `telos-semantic/src/session.rs`, find the four direct `CheckingContext::new` calls by their consumers.

* Around 6637 each source trait builds a surface.
* Around 8591 a rebuilt conformance resolves its heads. Around 9084 an inherent impl resolves its target and computed keys.
* Around 10999 the initial pass resolves inherent targets before visiting members. Ordinary body checking in `checker/body.rs` already borrows dispatch.

`checker/context.rs::CheckingContext::new` tests availability, registers the catalog and adds Object tests. `types/native.rs::register_native_surfaces_with_fingerprint` sorts records, resolves forms and decodes selectors during each complete registration. The [ACQ-009 cache](../archon-check-performance-qualification/tickets/ACQ-009-scoped-native-signature-dispatch-reuse.md) lives from the signature setup to `drop(native_signature_cache)` around 8471. Reapplying the signature patch would miss the three other stages.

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
