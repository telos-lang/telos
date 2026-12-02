# Planned Universe Telosdoc source drafts

This directory contains the proposed documentation comments for the highest-priority Universe declarations. They are **planning artifacts**, not production source copies.

## Files

- [Type system](foundations/type-system.md) — `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `TestOf`, `Narrow`, `Meta`, `Never`, `Kind`, and `Dynamic`; it also records removal of the duplicate `intrinsic type Any`.
- [Class and behavior model](foundations/class-model.md) — `Class`, `Metaclass`, and `Behavior`.
- [Value model](foundations/value-model.md) — the canonical `Any` declaration as both root class and top proper type, plus `Object`, `Value`, `Data`, and `SumData`.
- [Option and Result](core/option-result.md) — absence and recoverable failure.
- [Iteration](core/iteration.md) — `Iter` and `Iterate`.
- [Core relation traits](core/relations.md) — `Eq`, `Hash`, `KeyEq`, `PartialOrd`, and `Ord`.
- [Foundational control/scalars](core/foundational-control.md) — `Error`, `Ordering`, `Unit`, and `Bool`.
- [Callables and dispatch](dispatch/callables-dispatch.md) — selectors, messages, callables, methods, families, protocols, and interception context.
- [Runtime type reflection](reflection/type-reflection.md) — `TypeDescriptor`, `TypeShape`, and `DeclarationRef`.
- [Structural products](structural/products.md) — `Tuple`, `Record`, `Pack`, and type-pack projections.
- [Core collections](collections/core-collections.md) — primary mutable/persistent sequence and keyed collection choices.
- [Futures and fibers](concurrency/futures-fibers.md) — `Future`, `CompletionSource`, `Fiber`, and readiness subscriptions.

See [the migration map](../analysis/migration-map.md) for the exact production files and execution order.

## Drafting rule

Each block is written as intended public Telosdoc, not as prose about what the future comment should say. Explanatory notes outside a block justify unusual editorial choices but should not be copied into production source.

The comments intentionally overlap at category boundaries. For example, both `Meta<C>` and `Metaclass` explain their difference because either one may be the developer's entry point.

## Transfer rule

Before moving a draft into production:

1. compare it against the current declaration and accepted language semantics;
2. update references/signatures if the declaration has changed;
3. replace or classify any illustrative syntax that is not accepted checked source syntax;
4. add `@since` only after Telosdoc support lands and only when release provenance is known;
5. do not add a Telosdoc `@deprecated`; deprecation is declaration metadata;
6. run Telosdoc parsing/reference/example checks;
7. inspect generated documentation and IDE-summary rendering for density and readability.

The first-wave drafting scope is closed. Specialized/domain-specific APIs belong to P3 unless production migration exposes a missing foundational dependency.