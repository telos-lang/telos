# 2026-11-30 — implementation-detail continuation

## Scope

Extended the Universe collections plan from architectural intent into executable design artifacts while keeping all changes inside `docs/workflow/plans/`.

## Added

- recursive BTreeMap invariant validation in the source draft;
- independent sorted-list model and deterministic structural/differential fixtures;
- C05 fully mutable node experiment with exact-capacity top-down splitting;
- generalized frozen bilateral dispatch architecture;
- exact trace of Ord/PartialOrd conformance evidence through semantic lowering and runtime conformance slots;
- rustfmt-valid `FrozenBilateralCapability` data-shape draft;
- deterministic benchmark workload source;
- four C05 performance probe definitions;
- generated 2,592-case performance matrix;
- refined sorted-input right-spine bulk-builder specification.

## Important architectural correction

Stable BTree ordering is not equivalent to retaining one Ord method.

`Ord` inherits comparison through `PartialOrd`, while `<=>` is a bilateral operator whose reflected `<=>(from:)` candidate can arise through ordinary behavior dispatch.

The retained capability therefore has to preserve:

1. compiler-proven trait/conformance evidence for evidence-bearing orientations;
2. a captured immutable DispatchWorld for residual orientations and runtime preference;
3. existing bilateral private-decline/call-boundary semantics.

The lower-level reusable abstraction is now specified as frozen bilateral dispatch; `FrozenOrder<K>` is the ordering-specific wrapper enforcing Ordering/Ord laws.

## Mutable representation decision refinement

The C04 correctness implementation remains a mutable identity/version wrapper around persistent BTreeMap.

The C05 optimized candidate is a fully mutable tree with:

- 31-key key/value stores;
- 32-child stores;
- top-down split-before-descent;
- top-down deletion repair;
- copy-freeze for ordinary non-consuming freeze;
- no mutable-node sharing between map identities.

This keeps the reference implementation available for differential testing.

## Verification state

All newly added Telos drafts are required to parse through `scripts/validate-source-drafts.sh`.

All Rust architecture drafts are rustfmt-checked.

The workspace still does not claim semantic compilation/execution of BTreeMap because C01/C02 capabilities have not been promoted into canonical implementation and the active worktree retains its unrelated loose-source blocker.

## Next implementation planning focus

Highest-value remaining detail work:

1. exact C01 semantic capture-product placement and artifact serialization shape;
2. exact C02 choice: extend BufferObject/Vector payload reuse versus distinct FrozenStorage Object variant;
3. property/Hypothesis operation generator and shrink model for BTree mutation traces;
4. compact-node C05 memory-layout experiment specification;
5. small-map inline representation experiment.
