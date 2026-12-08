# IASR M4 provisional design

Status: PROVISIONAL / PRE-M3 RATIFICATION.

This directory translates the external implementation survey and live Telos source audit into one candidate architecture. It is deliberately not an implementation authorization.

## Core model

- candidate-representation-model.md — separates semantic virtual value, binding, physical storage, version and cache.
- alias-value-versioning.md — BindingId-based virtual aliases, mutable snapshots and cache sharing.
- pattern-decomposition.md — direct product-producer to irrefutable destructuring destinations.
- virtual-aggregate-model.md — logical virtual aggregate behavior.
- transformation-algorithm.md — first-slice end-to-end lowering algorithm.

## Correctness

- semantic-contract.md — non-negotiable language/operational invariants.
- eligibility-analysis.md — legality/evidence gates before profitability.
- represented-component-soundness.md — represented Data effect gate.
- memory-management-invariants.md — roots, upvalues, fibers and future native-lane requirements.

## Control flow and calls

- control-flow-analysis.md — structured join/rebinding design without mandatory SSA.
- synthetic-deopt-virtual-capture.md — semantic-while cold fallback leaf capture.
- callable-boundaries.md — inline/capture/out-of-line ABI separation.
- exact-inline-product-integration.md — T0070/T0022/T0026 body, guard, BindingId transport and source-free constraints.
- virtual-callable-capability-integration.md — T0023 live exact Family acquisition/invocation and Ecom priceBatch composition.
- typed-scalar-local-lanes.md — later T0151 side-lane architecture; intentionally layered after Value-leaf IASR.
- pack-virtualization.md — separates first-class Pack IASR from argument-window and rest-capture optimization.
- separate-compilation-authority.md — source-free proof authority and incremental fingerprint requirements.
- anonymous-product-operations.md — exact authority path for Tuple/Record virtual observations and reads.

## Backend and economics

- pass-placement.md — semantic projection -> product plan -> destination-aware codegen.
- backend-integration.md — FunctionState, slots, bytecodes and artifact seams.
- compiler-cost-model.md — compile/frame/code-size costs.
- profitability-model.md — dynamic allocation versus frame/copy tradeoffs.
- materialization-frontiers.md — where canonical Values become necessary.
- materialization-cache.md — value/version-owned reuse strategy for repeated whole-value boundaries.
- use-classification.md — use taxonomy for legality and attribution.

## Current qualification gates

Before broad performance claims:
1. E003 — correct nested leaf coordinates;
2. E011 — private-before-publication virtual let;
3. E009 — represented Data effect-safe eligibility;
4. E013 — generic variant retained constructor environment;
5. E010 — semantic-while fallback capture/bridge;
6. T0019-class attribution;
7. E001–E013/Ecom measurements.

## Architecture decisions currently supported

- No full SSA IR is justified for the first T0145/T0147 slice.
- Semantic value/version identity must be separate from reusable physical leaf storage.
- Current Value-leaf storage is GC-safe through ordinary VM roots.
- Represented Data requires effect preservation, not only logical-value preservation.
- Exact inlining should share the same virtual destination/join primitives.
- Out-of-line unboxed ABI remains profile-gated.
- MAX_VIRTUAL_PRODUCT_LEAVES=8 remains a hard temporary ceiling, not a proven optimum.
- Tuple/Record shape/rematerialization support exists, but top-level virtual-safe access recognition is incomplete.

## Evidence status

All M4 documents distinguish source/normative findings from derived design. Runtime performance measurements have not yet ratified this architecture.