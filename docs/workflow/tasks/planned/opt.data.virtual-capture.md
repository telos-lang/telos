---
ticket_code: T0152
---

# opt.data.virtual-capture — Capture transparent product leaves without materializing the product

State: **PLANNED**
Rank: **24 of 26**  
Priority: **P2**  
Estimated effort: **L–XL**  
Expected benefit: **High in closure-heavy transparent-product code**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Allow a nonescaping or otherwise representation-safe closure/upvalue to capture the leaves of a transparent product instead of forcing the product into a materialized `Value`.

## Verified current boundary

The production product planner rejects:

```text
CapturedBinding
```

and LANG005 explicitly deferred a captured multi-leaf virtual-product upvalue ABI.

Example:

```telos
let money = Money(x)
let f = || money.minorUnits
```

does not semantically require a Money allocation if the closure needs only the logical leaf and no representation-observing operation.

## Scope

Initial candidate:

- immutable transparent product;
- capture shape statically known;
- closure capture semantics and lifetime known;
- captured uses are projections/other virtual-safe operations;
- no reflection/identity/opaque whole-value observation.

Materialize or decline when the closure escapes into a context whose capture representation cannot retain the required leaves safely.

## Capture representation

Conceptually:

```rust
VirtualCapturedProduct {
    shape: VirtualShapePlan,
    captures: Box<[CapturedLeafRef]>,
}
```

Each leaf follows ordinary upvalue lifetime rules.

Do not retain untraced ObjRefs in compiler side tables.

## Open/closed upvalues

Audit both:

- open capture pointing into a live frame;
- closed capture copied into heap-owned upvalue storage.

A multi-leaf product may require multiple closed upvalue cells or a compact aggregate capture descriptor. Choose based on measured closure density and existing upvalue architecture.

## Whole-value boundary

If the closure later needs the whole product:

```text
captured leaves
   -> canonical materialization at that use
```

with exact type/represented-storage behavior preserved.

Do not force eager materialization at closure creation solely because one rare whole-value path exists if lazy materialization can safely be scoped inside the closure.

## Mutable captures

Out of first scope.

A reassigned product captured by reference introduces versioning/aliasing semantics that should not be mixed into the first implementation.

## Interaction with callable capabilities

This ticket is distinct from `opt.call.virtual-callable-capability`.

A Family/callable capture has dispatch-world/evidence semantics beyond ordinary product leaves. Share low-level virtual-value references where useful, not semantic policy.

## Telemetry

Record:

```text
virtual_capture.candidates
virtual_capture.virtualized
virtual_capture.leaves
virtual_capture.closed_upvalue_cells
virtual_capture.materialized_boundary
virtual_capture.rejected.<reason>
```

## Acceptance

- projection-only closure capture creates no DataObject solely for capture;
- open/closed upvalue transitions preserve leaf values;
- nested reference leaves stay GC-rooted;
- whole-value observation rematerializes canonically;
- generic/phantom Data exact type survives;
- forced GC and closure escape fixtures are correct;
- source-free artifact execution preserves capture semantics.

## Start gate

Defer until rank-13 re-profile shows captured transparent products are a material residual materialization reason.

## Non-goals

- mutable captured virtual products;
- arbitrary closure escape analysis;
- identity-bearing object scalar replacement;
- callable-capability virtualization;
- typed scalar local lanes.

## Live source reconciliation — 2026-12-21

Lifecycle **PLANNED**. CapturedBinding is rejected by the planner. A virtual capture ABI remains proposed and must preserve escaping and mutable upvalue semantics.

Source anchors: `telos-core/src/compiler/lib/product_opt.rs::MaterializationReason, emit_virtual_projection`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.
