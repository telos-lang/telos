# Achieved optimization logs

One Markdown file per independently achieved improvement, named after the optimized subsystem and mechanism, for example:

- `2026-12-02-runtime-typing-eliminate-specialization-hierarchy-rebuild.md`
- `2026-12-02-semantic-coverage-incremental-finite-enum-residual.md`

These are naming examples, **not completed entries**. Do not create placeholder achievement records. Use a suffix when multiple independent improvements share a date/system. Do not use vague names such as `optimization-progress-01.md`.

Create a record only after an implementation and its relevant correctness and performance/structural checks have completed. Use [the template](../log-template.md). If only structural evidence exists, label it STRUCTURAL_VERIFIED and state which timing/memory measurements are pending; if matched workload measurements exist, label MEASURED_VERIFIED and give units, build configuration and variation. A partial package pass is not a full package certification.

Update the applicable task and subplan status with a relative link to its log. Retain raw evidence in the subplan evidence area, with reproducible commands and source/artifact fingerprints. Later corrections append an erratum or link a superseding log, rather than silently rewriting earlier numbers. Include all relevant regressions, negative findings and trade-offs.

## Index

Workspace setup itself claims no achieved improvements. Verified records are indexed below in chronological order.

## 2026-12-02 — initial typing follow-up

- [2026-12-02-runtime-specialization-reuse-environment-identifiers.md](2026-12-02-runtime-specialization-reuse-environment-identifiers.md)
- [2026-12-02-runtime-type-environment-share-interned-payloads.md](2026-12-02-runtime-type-environment-share-interned-payloads.md)
- [2026-12-02-runtime-type-overlay-transactional-publication.md](2026-12-02-runtime-type-overlay-transactional-publication.md)
- [2026-12-02-semantic-coverage-incremental-finite-enum-residual.md](2026-12-02-semantic-coverage-incremental-finite-enum-residual.md)
- [2026-12-02-runtime-dispatch-reuse-closed-call-entry-recipes.md](2026-12-02-runtime-dispatch-reuse-closed-call-entry-recipes.md)
- [2026-12-02-runtime-dispatch-borrow-parent-environment.md](2026-12-02-runtime-dispatch-borrow-parent-environment.md)
- [2026-12-02-runtime-specialization-reuse-metadata-hierarchy.md](2026-12-02-runtime-specialization-reuse-metadata-hierarchy.md)
- [2026-12-02-runtime-conformance-borrow-evidence-slots.md](2026-12-02-runtime-conformance-borrow-evidence-slots.md)
- [2026-12-02-runtime-evidence-share-interned-payloads.md](2026-12-02-runtime-evidence-share-interned-payloads.md)
- [2026-12-02-runtime-conformance-skip-empty-layout-adapters.md](2026-12-02-runtime-conformance-skip-empty-layout-adapters.md)

## 2026-12-05 — compiler inference

- [2026-12-05-semantic-inference-linear-constructor-position-selection.md](2026-12-05-semantic-inference-linear-constructor-position-selection.md)

## 2026-12-06 — Post-Weave focused closures

- [2026-12-06-runtime-borrowed-string-primitives.md](2026-12-06-runtime-borrowed-string-primitives.md)
- [2026-12-06-frontend-parser-cursor-consumption.md](2026-12-06-frontend-parser-cursor-consumption.md)
- [2026-12-06-runtime-prepared-invoke-sites.md](2026-12-06-runtime-prepared-invoke-sites.md)
- [2026-12-06-runtime-prevalidated-route-plans.md](2026-12-06-runtime-prevalidated-route-plans.md)

## 2026-12-07 — RIF / opt.runtime.safepoint-polling-fast-path

- [2026-12-07-runtime-intrinsics-certified-wrappers-and-indexing.md](2026-12-07-runtime-intrinsics-certified-wrappers-and-indexing.md)
- [2026-12-07-runtime-intrinsics-entry-domain-soundness-and-safepoint-cadence.md](2026-12-07-runtime-intrinsics-entry-domain-soundness-and-safepoint-cadence.md)

## 2026-12-07 — Runtime Intrinsics Fast-Path (opt.runtime.immediate-value-fast-paths / opt.data.structural-stdlib-fast-paths / opt.runtime.source-wrapper-intrinsics)

- [2026-12-07-runtime-intrinsics-certified-wrappers-and-indexing.md](2026-12-07-runtime-intrinsics-certified-wrappers-and-indexing.md)

## 2026-12-07 — Semantic Execution Optimization Wave A

- [2026-12-07-semantic-inference-edge-worklist.md](2026-12-07-semantic-inference-edge-worklist.md)
- [2026-12-07-semantic-candidate-index-and-selector-buckets.md](2026-12-07-semantic-candidate-index-and-selector-buckets.md)
- [2026-12-07-semantic-relation-cache-hit-path.md](2026-12-07-semantic-relation-cache-hit-path.md)
- [2026-12-07-semantic-substitution-closed-disjoint-deps.md](2026-12-07-semantic-substitution-closed-disjoint-deps.md)
