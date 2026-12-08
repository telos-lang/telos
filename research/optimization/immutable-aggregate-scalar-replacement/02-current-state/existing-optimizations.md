# Existing optimization substrate — M2 checkpoint

## LANG005 virtual products

The production-enabled product optimizer already provides:
- semantic-recipe-backed shape discovery for Data, anonymous tuple/record and selected exact variants;
- recursive logical flattening with an eight-leaf budget;
- local candidate/use classification;
- direct scalar projection from Value locals;
- ephemeral constructor-to-projection virtualization;
- whole-value rematerialization through canonical construction;
- allocation sinking to one permitted whole-value use;
- exact variant payload virtualization for constrained match use.

It is not general escape analysis and is not a global representation pass.

## Runtime product representation

Materialized products already use ProductLayout/ProductStorage rather than unconditional Box<[Value]> payloads. Product slots can have physical representations, ProductStorage can keep small payload words inline, and Data descriptors preserve exact type/layout authority. Nullary Data is immediate.

These reduce residual materialization cost but do not eliminate the positive-arity DataObject heap allocation. They also do not remove Value-local traffic in the current virtual path.

## Representation attributes

Runtime Data descriptors can override component physical storage through StorageRepresentation. The VM composes represented layouts, executes initialize/read adapters through callable activation and tracks represented-slot metadata separately from semantic Data identity.

This is a canonical boundary IASR must reuse, not duplicate.

## Call selection

Semantic lowering can publish ResolvedInvocationSpec and other selected/trait/associated call evidence. InvokeResolvedAssociated consumes exact target authority, but current transport remains universal Value-based. Sacred-call inlining is specialized control-flow machinery, not the planned general exact inliner.

## Adjacent compiler/runtime optimization infrastructure

The live task inventory already contains owners for alias propagation, lazy materialization, mutable locals, CFG product joins, inline propagation, proven native slots, nested materialized flattening, capture and structural observations. IASR research should reconcile and qualify these rather than opening parallel tasks.

## Known correctness limitation

Recursive virtual shape offsets currently mix root-relative child offsets with parent-relative consumption. See compiler-lowering.md and E003. Deeper nested-product coverage must not be interpreted as trustworthy until that coordinate invariant is repaired and qualified.

## Planner restriction classification

The live planner's restrictions are not one category.

| Restriction | Current classification | Why |
|---|---|---|
| Missing canonical construction/shape | Correctness/evidence boundary | Virtual lowering needs a canonical construction/anonymous-product recipe |
| Module/global binding | Current representation boundary | Module/global storage is a universal Value boundary; no semantic law requires permanent boxing |
| Mutable/reassigned binding | Current analysis/lowering limitation | Immutable value may be rebound; T0145 owns stable versioned leaves |
| Captured binding | Current closure ABI limitation | Capture currently transports a Value/upvalue; T0152 owns leaf capture if measured |
| Dynamic pack/record expansion | Shape-evidence limitation | Static constituent mapping unavailable in current shape builder |
| >8 leaves | Profitability/resource budget | No semantic reason for eight; current fixed limit controls frame/compile cost |
| Nested depth >4 | Analysis budget / partial flattening | Deep child is treated as a scalar component rather than recursively flattened |
| Repeated deeper-loop whole use | Profitability/materialization policy | Avoids turning one construction into repeated rematerialization; T0025 cache/sinking can relax |
| Multiple whole-value uses | Profitability/materialization policy | Same: no persistent materialization cache today |
| Projection-free transparent product | Profitability policy | Virtualization would add leaf traffic without a known eliminated consumer |
| Variant whole-value use | Current representation/case-identity boundary | Payload leaves alone do not transport the exact variant value/discriminant |
| Variant construction with conformance slots | Correctness/current ABI boundary | Source explicitly requires allocated value for case-witness dispatch |

The current system is therefore already a conservative cost/representation planner, not only a legality pass.

## Rejection taxonomy fidelity problem

MaterializationReason is richer than the paths that actually produce it. In the live source:
- NotSimpleLocalBinding, DynamicOrUnprovenConstruction, NullaryAlreadyImmediate and NativeOptionAlreadySpecialized have no producer;
- ProductUseSummary.opaque_expansion is read but never set;
- LeafBudgetExceeded is checked after a VirtualShapePlan exists, but root shape construction already returns None when leaf_count exceeds MAX_VIRTUAL_PRODUCT_LEAVES, so the candidate is generally recorded as NoResolvedConstruction instead;
- nullary Data/variant construction deliberately returns None from shape discovery and is likewise liable to become NoResolvedConstruction rather than NullaryAlreadyImmediate;
- expanded literals/arguments often return None during shape discovery rather than setting ExpandedArguments.

Therefore current MaterializationReason values cannot be logged verbatim and treated as an accurate attribution taxonomy. T0019 must preserve failure cause inside shape discovery (for example a typed ShapeBuildOutcome) and separately record sites skipped before CandidateBinding creation.

Ephemeral constructor-to-projection virtualization also bypasses binding decision/counter paths and must have its own planner record.
