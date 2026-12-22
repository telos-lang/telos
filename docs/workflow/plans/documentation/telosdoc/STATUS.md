## Current boundary

> [T0237 — Qualify and promote TelosDoc source documentation](../../../tasks/open/docs.telosdoc-source-promotion.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


The [December 21 checkpoint](../../../integration/checkpoints/2026-12-21-consolidation-closure.md)
records the TelosDoc parser and expectation engine changes. The first-wave
source documentation has separate promotion prerequisites. Reconcile the
[production handoff](implementation/HANDOFF.md) with the current Universe
sources and run its resolver and rendering gates before promoting comments.
The plan-only status below describes the earlier drafting phase.

# Status

GUIDE_WRITTEN / FIRST_WAVE_WIP_AUTHORED / WAVES_A_B_C_D_E_REVIEWED / SHADOW_SOURCE_A_E_STAGED / BLOCKERS_CLASSIFIED / IMPLEMENTATION_PACKAGES_READY / PROMOTION_RUNBOOK_READY / PRODUCTION_NOT_MODIFIED.

The Telosdoc content/style guide and first-wave migration plan are complete. Production-shaped documentation for all first-wave areas is staged under `work/`: language foundations, everyday semantic contracts, dispatch/callable/reflection, structural products/collections, and concurrency.

## Current working mode

**Plan-folder only.** Active work must not modify `packages/universe`, Rust crates, compiler source, specifications, or generated production artifacts. Reading those sources/specifications/runtime implementations for semantic verification is allowed; all authored changes are recorded under `docs/workflow/plans/documentation/telosdoc/`.

See:

- `work/README.md` — staged artifact index;
- `work/PROGRESS.md` — per-target authoring/validation state;
- `work/reviews/blocker-audit.md` — evidence-based blocker dispositions;
- `work/reviews/first-wave.md` — consolidated promotion-readiness review;
- `implementation/README.md` — production implementation package index;
- `implementation/change-register.md` — compact execution inventory;
- `implementation/HANDOFF.md` — exact next production slice (A1 canonical `Any`);
- `implementation/promotion-validation.md` — wave-by-wave execution and certification gate.

## Current result

First-wave documentation content is authored and semantically reviewed. The remaining work is no longer broad documentation design; it is:

1. production source/spec reconciliation for confirmed mismatches;
2. a small set of API/tooling decisions that can remain conservatively undocumented meanwhile;
3. mechanical Telosdoc resolver/example/render validation immediately before promotion.

## Required production prerequisites recorded

- remove the duplicate `intrinsic type Any` and stale inventories;
- reconcile `Object.hash` with accepted `Object.identityHash` / capability-gated `Hash` semantics;
- widen the shared `Behavior.superclass` result to represent metaclass superclasses;
- type Bool branch helpers according to their callable/Option semantics;
- correct Family exact/pattern reflection optionality;
- preserve `Site::Sel` in `Invocation.message`;
- restore `MappedArmOf.Source` to declared-arm provenance;
- expose/reconcile the canonical SelectorPattern parsing/helper API;
- implement or otherwise represent the sealed/compiler-derived dispatch-trait source model.

## Intentionally conservative open API choices

- List mutation visibility during an active iterator;
- direct Future settlement versus CompletionSource ownership;
- public FutureSubscription construction/delivery.

These do not require invented Telosdoc. The staged comments simply avoid promising the undecided behavior.

## Separate non-blocking follow-up

The broader inherent/conditional `Hash` evidence cleanup remains a real type-system/API
consistency issue, but it is not a prerequisite for transferring the reviewed
Wave B comments. It has been deliberately separated from the Bool/Telosdoc patch
so hashing can be repaired coherently across all affected generic/value types.

## Next boundary

The first-wave WIP, source-shaped A–E migration artifacts, prerequisite packages,
and production validation runbook are implementation-ready.

Until production implementation is explicitly authorized, keep additional authored
work inside this plan folder. A production pass should begin with
`implementation/README.md`, implement one prerequisite slice at a time, refresh
the corresponding shadow against current source, and promote one wave only after
its focused and cross-wave gates pass.

The production Telosdoc parser still does not recognize `@since`, and no canonical
`@deprecated` declaration attribute has been implemented. Their complete v1
implementation design is staged independently in `implementation/lifecycle-metadata.md`.