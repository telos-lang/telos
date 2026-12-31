# Achieved optimization logs

One Markdown file per independently achieved improvement, named after the optimized subsystem and mechanism, for example:

- `2026-12-02-runtime-typing-eliminate-specialization-hierarchy-rebuild.md`
- `2026-12-02-semantic-coverage-incremental-finite-enum-residual.md`

These are naming examples, **not completed entries**. Do not create placeholder achievement records. Use a suffix when multiple independent improvements share a date/system. Do not use vague names such as `optimization-progress-01.md`.

Create a record only after an implementation and its relevant correctness and performance/structural checks have completed. Use [the template](../../plans/optimization/program/log-template.md). If only structural evidence exists, label it STRUCTURAL_VERIFIED and state which timing/memory measurements are pending; if matched workload measurements exist, label MEASURED_VERIFIED and give units, build configuration and variation. A partial package pass is not a full package certification.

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

## 2026-12-07 — archon check structural optimization

- [2026-12-07-archon-check-skip-discarded-compiler-image.md](2026-12-07-archon-check-skip-discarded-compiler-image.md)
- [2026-12-07-semantic-module-value-body-staging.md](2026-12-07-semantic-module-value-body-staging.md)
- [2026-12-07-archon-check-exact-noop-freshness.md](2026-12-07-archon-check-exact-noop-freshness.md)

## 2026-12-08 — artifact runtime authority validation

- [2026-12-08-artifact-index-runtime-execution-authority.md](2026-12-08-artifact-index-runtime-execution-authority.md)

## 2026-12-08 — native signature context reuse

- [2026-12-08-semantic-reuse-native-signature-context.md](2026-12-08-semantic-reuse-native-signature-context.md)

## 2026-12-08 — wrapper bootstrap, provenance and native availability

- [2026-12-08-check-wrapper-bootstrap-provenance-availability.md](2026-12-08-check-wrapper-bootstrap-provenance-availability.md)

## 2026-12-08 — incremental graph source revision reuse

- [2026-12-08-incremental-graph-source-revision-reuse.md](2026-12-08-incremental-graph-source-revision-reuse.md)

## 2026-12-08 — incremental artifact reversion parity

- [2026-12-08-incremental-artifact-reversion-parity.md](2026-12-08-incremental-artifact-reversion-parity.md)

## 2026-12-08 — exact historical generation restoration

- [2026-12-08-historical-generation-restoration.md](2026-12-08-historical-generation-restoration.md)

## 2026-12-08 — canonical runtime intrinsic registry projection

- [2026-12-08-runtime-intrinsic-registry-projection.md](2026-12-08-runtime-intrinsic-registry-projection.md)

## 2026-12-08 — executable provenance indexes and storage reclamation

- [2026-12-08-executable-provenance-indexes.md](2026-12-08-executable-provenance-indexes.md)

## 2026-12-08 — retrospective ACQ result reconciliation

- [2026-12-07-semantic-borrow-current-callable-signatures.md](2026-12-07-semantic-borrow-current-callable-signatures.md) — ACQ-004
- [2026-12-08-universe-single-authenticated-container-load.md](2026-12-08-universe-single-authenticated-container-load.md) — ACQ-006
- [2026-12-08-semantic-single-source-callable-identity-resolution.md](2026-12-08-semantic-single-source-callable-identity-resolution.md) — ACQ-007
- [2026-12-08-artifact-index-wrapper-body-provenance.md](2026-12-08-artifact-index-wrapper-body-provenance.md) — ACQ-010
- [2026-12-08-runtime-wrapper-narrow-catalog-authority.md](2026-12-08-runtime-wrapper-narrow-catalog-authority.md) — ACQ-011
- [2026-12-08-executable-provenance-in-place-transfer.md](2026-12-08-executable-provenance-in-place-transfer.md) — ACQ-012
- [2026-12-08-semantic-native-owner-availability-receipts.md](2026-12-08-semantic-native-owner-availability-receipts.md) — ACQ-013
- [2026-12-08-executable-forwarded-conformance-caller-index.md](2026-12-08-executable-forwarded-conformance-caller-index.md) — ACQ-018
- [2026-12-08-executable-nested-prototype-capture-adjacency.md](2026-12-08-executable-nested-prototype-capture-adjacency.md) — ACQ-019

Existing dedicated results remain indexed above. Combined records link to standalone slices; structural-only records do not assert isolated timing gains. See [complete ACQ register](../../plans/optimization/compiler/archon/tickets/README.md).

## 2026-12-08 — artifact admission attribution and transport reuse

- [2026-12-08-artifact-reuse-authenticated-package-transport.md](2026-12-08-artifact-reuse-authenticated-package-transport.md) — ACQ-021; ACQ-020 analysis linked in the ticket register.


## 2026-12-08 — callable-analysis importer

- [2026-12-08-artifact-elide-duplicate-binding-denotation-import.md](2026-12-08-artifact-elide-duplicate-binding-denotation-import.md)

The negative changed-source acquisition experiment and dependency separation gate are recorded in the qualification analysis, not as achieved speedups.


## 2026-12-08 — generic conformance candidate matching

- [2026-12-08-semantic-share-conformance-exact-match-slice.md](2026-12-08-semantic-share-conformance-exact-match-slice.md)

## 2026-12-08 — guarded dispatch candidate authority

- [2026-12-08-semantic-guarded-dispatch-candidate-authority.md](2026-12-08-semantic-guarded-dispatch-candidate-authority.md)


## 2026-12-08 — prepared guarded discovery authority

- [2026-12-08-semantic-prepare-guarded-discovery-authority.md](2026-12-08-semantic-prepare-guarded-discovery-authority.md)


- [2026-12-08-semantic-contextual-dispatch-proof-read-frontier.md](2026-12-08-semantic-contextual-dispatch-proof-read-frontier.md)


- [2026-12-08-semantic-live-conformance-discovery-partitions.md](2026-12-08-semantic-live-conformance-discovery-partitions.md)


- [2026-12-08-semantic-contextual-rejected-supertrait-contract-authority.md](2026-12-08-semantic-contextual-rejected-supertrait-contract-authority.md)


- [2026-12-08-semantic-contextual-rejected-witness-plan-authority.md](2026-12-08-semantic-contextual-rejected-witness-plan-authority.md)


- [2026-12-08-semantic-prior-body-value-acquisition-and-exact-prefix-reuse.md](2026-12-08-semantic-prior-body-value-acquisition-and-exact-prefix-reuse.md)


- [2026-12-08-semantic-callable-body-acquisition-eligibility-census.md](2026-12-08-semantic-callable-body-acquisition-eligibility-census.md)


- [2026-12-08-semantic-checked-body-send-facts-roundtrip.md](2026-12-08-semantic-checked-body-send-facts-roundtrip.md)


- [2026-12-08-semantic-checked-body-ecom-roundtrip-and-authority-blockers.md](2026-12-08-semantic-checked-body-ecom-roundtrip-and-authority-blockers.md)


- [2026-12-08-semantic-source-native-binding-relocation.md](2026-12-08-semantic-source-native-binding-relocation.md)


- [2026-12-08-semantic-checked-body-source-attachment-receipt.md](2026-12-08-semantic-checked-body-source-attachment-receipt.md)


- [2026-12-08-semantic-portable-data-declaration-fingerprints.md](2026-12-08-semantic-portable-data-declaration-fingerprints.md)


- [2026-12-08-semantic-portable-observed-dependency-frontier.md](2026-12-08-semantic-portable-observed-dependency-frontier.md) — ACQ-037 B.1/B.2 typed 15-family frontier and receiving currentness.
- [2026-12-08-semantic-portable-enum-declaration-fingerprints.md](2026-12-08-semantic-portable-enum-declaration-fingerprints.md) — ACQ-037 C enum portability/completeness.


## 2026-12-12 — compiler optimization focused debug slices

Implementation remains in the sibling optimization worktree; the evidence is now also archived in [results](results/README.md). These are focused qualification records, not merged or release-certified changes. Ticket 24 was initially blocked on missing Universe numbers source authority; the follow-up passed source-free runtime and two-VM/GC identity qualification. See the newer matched qualification section below.

- [2026-12-12-semantic-scoped-native-dispatch.md](2026-12-12-semantic-scoped-native-dispatch.md)
- [2026-12-12-semantic-index-callable-source-bodies.md](2026-12-12-semantic-index-callable-source-bodies.md)
- [2026-12-12-artifact-index-portable-structural-evidence.md](2026-12-12-artifact-index-portable-structural-evidence.md)
- [2026-12-12-semantic-limit-structural-diffs-to-mutated-modules.md](2026-12-12-semantic-limit-structural-diffs-to-mutated-modules.md)
- [2026-12-12-artifact-reuse-compiler-section-digests.md](2026-12-12-artifact-reuse-compiler-section-digests.md)
- [2026-12-12-artifact-move-converged-compiled-program.md](2026-12-12-artifact-move-converged-compiled-program.md)
- [2026-12-12-artifact-binary-search-invocation-signatures.md](2026-12-12-artifact-binary-search-invocation-signatures.md)
- [2026-12-12-artifact-binary-search-declaration-shells.md](2026-12-12-artifact-binary-search-declaration-shells.md)
- [2026-12-12-package-compiler-only-dependency-product.md](2026-12-12-package-compiler-only-dependency-product.md)
- [2026-12-12-archon-gated-compiler-only-leaf-checks.md](2026-12-12-archon-gated-compiler-only-leaf-checks.md)
- [2026-12-12-runtime-index-metadata-callables-by-pool.md](2026-12-12-runtime-index-metadata-callables-by-pool.md)
- [2026-12-12-lowering-skip-empty-formal-binding-attachments.md](2026-12-12-lowering-skip-empty-formal-binding-attachments.md)
- [2026-12-12-lowering-index-binding-occurrences-by-source-site.md](2026-12-12-lowering-index-binding-occurrences-by-source-site.md)
- [2026-12-12-semantic-register-type-roots-entry.md](2026-12-12-semantic-register-type-roots-entry.md)
- [2026-12-12-semantic-collect-source-type-targets-once.md](2026-12-12-semantic-collect-source-type-targets-once.md)
- [2026-12-12-semantic-borrow-source-identities-during-sort.md](2026-12-12-semantic-borrow-source-identities-during-sort.md)

## 2026-12-12 — matched dependency workload qualification

Eight cold debug checks succeeded on the real Testkit/Hypothesis/Measure dependency closure. Two recorder-disabled pairs: median 26.973 s → 22.610 s (16.17% lower). Full-container determinism is still open for Testkit/Hypothesis METADATA; executable and other compared compiler sections match. The implementation remains in the sibling optimization worktree. See the [results archive](results/README.md).

- [2026-12-12-compiler-matched-dependency-qualification.md](2026-12-12-compiler-matched-dependency-qualification.md)
- [2026-12-12-runtime-resolve-universe-bindings-once.md](2026-12-12-runtime-resolve-universe-bindings-once.md)

## 2026-12-25 — incremental semantic warm-edit optimizations

- [2026-12-25-semantic-session-persistent-native-dispatch-cache.md](2026-12-25-semantic-session-persistent-native-dispatch-cache.md)
- [2026-12-25-semantic-publication-recompute-gating-and-cow-static-values.md](2026-12-25-semantic-publication-recompute-gating-and-cow-static-values.md)
- [2026-12-25-semantic-source-index-range-lookup-indexing.md](2026-12-25-semantic-source-index-range-lookup-indexing.md)
- [2026-12-25-semantic-span-shift-interface-fingerprints-and-provenance-relocation.md](2026-12-25-semantic-span-shift-interface-fingerprints-and-provenance-relocation.md)
- [2026-12-25-semantic-downstream-body-retention-and-static-main-gating.md](2026-12-25-semantic-downstream-body-retention-and-static-main-gating.md)
- [2026-12-25-semantic-advisory-incremental-reuse-span-shifts.md](2026-12-25-semantic-advisory-incremental-reuse-span-shifts.md)
- [2026-12-26-semantic-gate-static-ineligibility-on-const-callables.md](2026-12-26-semantic-gate-static-ineligibility-on-const-callables.md)
- [2026-12-26-semantic-reuse-source-index-on-trailing-trivia.md](2026-12-26-semantic-reuse-source-index-on-trailing-trivia.md)
- [2026-12-26-semantic-gate-route-and-def-fast-paths-on-delta.md](2026-12-26-semantic-gate-route-and-def-fast-paths-on-delta.md)
- [2026-12-29-runtime-opcode-histogram-labels.md](2026-12-29-runtime-opcode-histogram-labels.md)
- [2026-12-29-runtime-counter-writers-and-coverage.md](2026-12-29-runtime-counter-writers-and-coverage.md)
- [2026-12-29-runtime-ecom-policy-benchmarks.md](2026-12-29-runtime-ecom-policy-benchmarks.md)
- [2026-12-29-runtime-package-execution-probes.md](2026-12-29-runtime-package-execution-probes.md)
- [2026-12-29-runtime-callable-identity-reuse.md](2026-12-29-runtime-callable-identity-reuse.md)
