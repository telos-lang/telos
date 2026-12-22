---
ticket_code: T0151
---

# opt.runtime.typed-scalar-locals — Carry proven scalar values in narrow VM local lanes

State: **PLANNED / NOT AUTHORIZED**  
Rank: **25 of 26**  
Priority: **P2–P3**  
Estimated effort: **XL**  
Expected benefit: **Potentially enormous after aggregate allocation is removed**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Let compiler-proven scalar values live in physical VM local lanes such as `i64`, `f64`, Bool, or Symbol rather than occupying a universal 16-byte `Value` slot until a universal representation boundary is reached.

This is a runtime/bytecode optimization, not a Data-specific representation.

## Motivation

LANG005 scalar replacement can eliminate a product object but its virtual leaves still occupy ordinary frame `Value` slots.

Today the optimizer can achieve:

```text
Data object allocation       -> eliminated
component pointer chasing    -> eliminated
component descriptor lookup  -> eliminated
universal Value width/tagging -> still present
```

For numeric-heavy product kernels, the next locality win is to keep proven leaves physically narrow.

## Required proof

A semantic type is insufficient.

Examples:

- Telos `Int` does not imply `i64`;
- exact/range facts from `opt.proof.numeric-range` may prove a narrow integer lane;
- Float/Bool/Symbol can use their already-certified physical contracts where applicable.

Conceptual representation:

```rust
enum LocalRepr {
    Value,
    I64,
    F64,
    Bool,
    Symbol,
}
```

The implementation may use separate typed frame segments, side metadata, specialized opcodes, or another layout.

## Architecture constraints

Do not blindly widen `CallFrame` or attach large per-local metadata to every frame.

Audit:

- frame size;
- fiber stack storage;
- GC root scanning;
- local/upvalue capture;
- bytecode encoding;
- call argument/result transfer;
- exception/unwind paths;
- debug/profiling local visibility;
- source-free artifact representation.

Narrow locals must either be statically described by executable metadata or use an equally compact runtime-prepared plan.

## Conversion boundaries

A narrow local becomes a universal `Value` only when required by:

- opaque/dynamic call;
- generic universal ABI;
- reflection;
- heterogeneous storage;
- capture into a representation that only accepts Value;
- other explicitly identified semantic boundary.

Do not insert box/unbox churn around every ordinary arithmetic operation.

## GC

Only lanes capable of holding GC references are roots.

Scalar-only lanes must not be scanned as Values.

Any mixed local-layout design needs a precise and cheap frame root map.

## Interaction with product optimization

`opt.data.inlined-call-scalarization` and `opt.data.mutable-local-scalarization` should be able to map virtual leaves onto typed local lanes when physical proof exists.

The product optimizer remains representation-neutral: it requests a scalar source/destination; the runtime/compiler lane planner decides whether that scalar is narrow or universal.

## Interaction with unboxed call ABI

`opt.call.unboxed-product-abi` may later pass typed leaves directly across exact internal calls. Avoid inventing incompatible lane descriptors between the two tickets.

## Telemetry

Measure:

```text
typed_local.I64/F64/Bool/Symbol count
typed_local.Value count
typed_local.box_to_value
typed_local.unbox_from_value
typed_local.frame_bytes_saved
typed_local.gc_roots_avoided
typed_local.typed_opcode_count
```

## Acceptance

- no semantic type alone narrows an Int;
- LargeInt promotion and overflow remain exact;
- GC root maps are precise;
- fibers/reentry/unwind preserve values;
- debug/source behavior remains coherent;
- representative scalarized Data loops show lower frame bytes and reduced Value traffic;
- conversion boundaries do not erase the throughput win.

## Start gate

Do not begin before rank-13 product elimination and numeric proof work show that universal frame Value traffic is a material residual cost.

A JIT/tiered execution project may become a better owner if that infrastructure is active first.

## Non-goals

- global NaN boxing;
- changing public Value semantics;
- stable FFI ABI;
- arbitrary native-register allocation;
- JIT code generation itself.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::ActiveVirtualProduct uses virtual product planning with ordinary VM locals. heap/object.rs and value.rs retain universal Value boundaries.

Typed physical local lanes remain planned. Require numeric proof, frame/root-map design and conversion measurements before activation. No tests or builds were run for this review.
