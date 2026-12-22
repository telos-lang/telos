# Telosdoc WIP staging area

> [T0237 — Qualify and promote TelosDoc source documentation](../../../../tasks/open/docs.telosdoc-source-promotion.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


This directory contains the active documentation work. Nothing here is production Universe source.

## Rules

- Work is staged here first, even when the target is a Telos source declaration.
- Production targets are recorded explicitly in each WIP file.
- A WIP block should be close to paste-ready Telosdoc, but may carry review notes outside the code block.
- Implementation details may appear in review notes, not in the planned public `///` or `//!` text.
- Examples remain `CHECK` until compiled by the Telosdoc example pipeline.
- `@since` is not written into WIP source comments until parser/tooling support exists and release provenance is known.
- Deprecation is not written as Telosdoc; it belongs to declaration metadata.

## Current work

### Wave A — language model foundations

1. `wave-a/any.md` — canonical root `Any` and high-value universal members.
2. `wave-a/object-value-data.md` — `Object`, `Value`, `Data`, `SumData`.
3. `wave-a/type-values.md` — reified type values, membership, `Meta`, `Never`.
4. `wave-a/kinds.md` — `Kind`, `Parameter`, `BinderMode`, `BoundType`.
5. `wave-a/dynamic.md` — `Boundary` and `Dynamic`.
6. `wave-a/class-model.md` — `Class`, `Metaclass`, `Behavior`.
7. `reviews/wave-a.md` — semantic/editorial review and blockers.

### Wave B — everyday semantic contracts

1. `wave-b/option-result.md` — absence, recoverable failure, extraction, propagation.
2. `wave-b/iteration.md` — `Iter`, `Iterate`, laziness, consumption, freshness.
3. `wave-b/relations.md` — `Eq`, `Hash`, `KeyEq`, `PartialOrd`, `Ord`, `Ordering`.
4. `wave-b/control-scalars.md` — `Error`, `Unit`, `Bool`.
5. `reviews/wave-b.md` — semantic/editorial review and blockers.

### Wave C — dispatch, callable capabilities, interception, reflection

1. `wave-c/selectors-messages.md` — exact selectors, selector patterns, typed messages.
2. `wave-c/callables-methods.md` — `Function`, `Closure`, `Method`, `BoundMethod`, compact `Proceed`.
3. `wave-c/families-interception.md` — `Protocol`, dispatch evidence, Family variants, Invocation, interception/transform contexts.
4. `wave-c/type-reflection.md` — `TypeDescriptor`, `TypeShape`, declaration identity and callable descriptors.
5. `reviews/wave-c.md` — semantic/editorial review and source/spec blockers.

### Wave D — structural products and core collections

1. `wave-d/structural-products.md` — `Tuple`, `Record`, `Pack`, type-pack/field projections.
2. `wave-d/sequences.md` — `List`, `Array`, `Vector`, `Buffer` and iterator-policy differences.
3. `wave-d/keyed-collections.md` — persistent/mutable Map/Set pairs, key equivalence, encounter order.
4. `reviews/wave-d.md` — semantic/editorial review and collection/product blockers.

### Wave E — concurrency

1. `wave-e/futures-fibers.md` — `Future`, `CompletionSource`, `FutureSubscription`, `Fiber`.
2. `reviews/wave-e.md` — semantic/editorial review and concurrency API questions.

### First-wave consolidation

- `reviews/blocker-audit.md` — evidence-based disposition of every Wave A–E blocker.
- `reviews/first-wave.md` — promotion-readiness review and required production prerequisites.

## Source-shaped migration artifacts

`shadow-universe/` mirrors the reviewed first-wave source targets without touching production files:

- `shadow-universe/wave-a/` through `wave-e/` — source-shaped proposed files;
- `shadow-universe/wave-a.patch` through `wave-e.patch` — normalized production-path diffs;
- `shadow-universe/all-waves.patch` — combined A–E review patch;
- `shadow-universe/MANIFEST.md` — audited patch/source-change summary and promotion order;
- `shadow-universe/wave-*-review.md` — per-wave source-diff audits.

See `PROGRESS.md` for per-target status and `shadow-universe/MANIFEST.md` for the migration handoff.