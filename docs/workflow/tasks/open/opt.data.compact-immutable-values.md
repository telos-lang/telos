---
ticket_code: T0075
---

# opt.data.compact-immutable-values — Attribute residual product materialization; compact one-field Data only if still justified

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/product/storage.rs::ProductStorage::new uses two inline words and a heap buffer above that limit. compiler/lib/product_opt.rs handles virtual materialization.

**Remaining** Attribute Money, DiscountPolicy and Rate by construction and materialization reason. Compare residual word lengths and allocation counts before deciding on compact one-field Data.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P1 attribution / P2 residual representation**  
Primary workload: pricing.  
Depends on: opt.runtime.ecom-attribution/opt.heap.ecom-allocation-gc-pressure evidence.  
Canonical owners: LANG005 product optimizer; PERF004 only for any residual Value representation.

The inline `ProductStorage` slice is recorded in [rank 19](../../logs/planning/optimization/program/evidence/post-weave/rank-19-RIF-phaseG-ProductStorage.md); it does not meet the compact one-field Data acceptance criteria below.

## Critical current-state correction

LANG005.C1.P2 is not future work.

Current checkpoint/source establish:

- C0–C5 complete;
- positive-arity Data scalar replacement and allocation sinking complete;
- recursive nested product virtualization complete;
- exact enum virtualization complete;
- `ProductOptimizationMode::Enabled` is the production default;
- `ProductPlanner`, `ProductFunctionPlan`, `VirtualProductKind`, virtual leaf slots and `MaterializationReason` are implemented in `telos-core/src/compiler/lib/product_opt.rs`.

Therefore this ticket must not "implement scalar replacement."

Its first job is to explain **why Ecom's hot Money constructions still materialize**.

## Current optimizer boundary

The optimizer is intentionally conservative.

Existing materialization reasons include:

- mutable/reassigned/captured/global binding;
- dynamic/unproven construction;
- expanded arguments;
- no profitable virtual use;
- multiple whole-value uses;
- repeated-loop whole-value use;
- enum whole-value observation;
- leaf budget exceeded.

A particularly relevant existing rule is:

> if a whole-value use occurs in a deeper loop than the binding's creation loop, allocation sinking bails out to canonical eager materialization.

Ecom also passes/returns `Money` across method boundaries, which can force whole-value materialization in an intraprocedural optimizer.

## Recommended solution — phase 1: materialization attribution

Extend opt.runtime.ecom-attribution compiler counters to record, by hot constructor/declaration:

```text
source construction count
Virtualize count
Materialize reason counts
ephemeral projection count
rematerialization count
```

For Ecom, report separately:

- `Money`;
- `DiscountPolicy`;
- `Rate`.

Then correlate with runtime:

- `ConstructData`;
- `DataObject` allocation;
- `ProductStorage` construction.

The output should answer:

```text
Money source constructions/order
Money virtualized/order
Money materialized/order
top MaterializationReason
```

## Decision tree after attribution

### If most Money is virtualized

Do not implement a new representation. Close/narrow opt.data.compact-immutable-values and optimize other runtime costs.

### If materialization is primarily caused by call arguments/results

Prioritize opt.call.statically-selected-direct-invoke/opt.call.bound-exact-call-fast-path and later interprocedural inlining/escape analysis.

A compact representation can still help the interpreter, but it should not displace a more general call-boundary solution without evidence.

### If one-field Data materialization remains high and allocation/storage is material

Implement the residual compact representation below.

## Recommended residual representation — normative

Use a **dedicated immediate one-field signed-32 Data tag**, not the scarce `meta` specialization bits.

Conceptually:

```text
ValueTag::CompactDataI32

payload bits  0..31  RuntimeDataDescriptorId
payload bits 32..63  component i32 bits
meta bits             existing tag/wrapper fields
```

This preserves the current 16-byte `Value` and avoids conflict with opt.runtime.dispatch-key-inline-cache-guard.

The representation is generic over eligible descriptors; it must never special-case the source name `Money`.

## Eligibility

A runtime Data descriptor is eligible only when all are true:

1. exactly one logical component;
2. immutable `data` value semantics;
3. component's semantic/runtime representation is Int-compatible;
4. exact Data identity is recoverable from `RuntimeDataDescriptorId`;
5. no represented-storage contract requires `Rep.read`;
6. current component value fits signed 32 bits.

If the value does not fit i32, use the existing materialized `DataObject + ProductStorage` path.

This gives a representation choice per value without changing language semantics.

### Why i32 first

A 32/32 payload split is simple and reversible:

- descriptor remains full u32;
- common monetary/unit values fit;
- no meta-bit conflict;
- no side table;
- overflow/fallback is explicit.

Do not squeeze a wider payload by truncating descriptor identity.

If Ecom data frequently exceeds i32, reject this representation and choose another design from new evidence rather than silently narrowing semantics.

## Construction

`construct_data_value` becomes the single representation selection boundary:

```text
descriptor + one component
 -> descriptor eligible?
 -> component is immediate Int and fits i32?
      yes -> CompactDataI32
      no  -> existing ProductStorage + DataObject
```

All source/runtime construction routes must converge here or an equivalent canonical descriptor-owned boundary.

Do not let compiler source lowering choose the physical tag independently.

## Component access

`get_data_component` / opt.data.component-field-access-specialization's resolver supports:

```text
CompactDataI32
 -> verify descriptor/component index
 -> sign-extend payload i32
 -> Value::int

DataObject
 -> existing ProductStorage path
```

Trait-selected `DataComponent` uses the same representation-independent accessor.

## Behavior/type/reflection

For `CompactDataI32`:

- `Value::class` resolves `descriptor.behavior_class`;
- runtime exact type comes from descriptor;
- Data type tests/pattern matching see the same descriptor identity;
- reflection reports the same semantic Data/component identity;
- rendering is representation-independent.

The immediate tag is physical storage, not a new semantic type.

## Equality, hashing and `===`

LANG005 has already established representation-independent product semantics.

Mandatory differential tests:

```text
compact D(42)
heap-forced D(42)

semantic ==           identical
hash                  identical
=== / semantic_same   identical according to current transparent-Data law
type tests            identical
pattern matching      identical
reflection            identical
```

Do not rely on raw `Value` tag equality for Data semantics.

## Option/wrapper interaction

A compact base value may be wrapped by the current `Some` depth/specialization machinery exactly as another immediate base value is.

`without_some_wrappers` must recover the same compact tag/payload.

No DispatchKey bits are required for opt.data.compact-immutable-values.

## GC

Compact values contain no ObjRef and therefore add no GC edge.

The descriptor is a VM registry identity whose behavior class is already rooted by the Data registry.

Heap fallback remains traced as today.

## Source-free artifacts

Artifacts encode semantic Data construction, not `CompactDataI32`.

The loaded VM chooses the representation at runtime from the installed descriptor and component value.

No artifact schema change should be required merely for this representation.

## Implementation sequence

### opt.data.compact-immutable-values (slice A) — attribution only

Land counters and Ecom report. No representation changes.

### opt.data.compact-immutable-values (slice B) — descriptor eligibility

Add a tested derived eligibility query to Data descriptor/runtime representation logic.

### opt.data.compact-immutable-values (slice C) — compact construction/access

Add tag, constructors/extractors, canonical construction choice and opt.data.component-field-access-specialization access.

### opt.data.compact-immutable-values (slice D) — semantic surface parity

Update class/type/equality/hash/render/reflection/pattern paths and differential tests.

### opt.data.compact-immutable-values (slice E) — benchmark and retain/revert

Measure pricing and generic Data controls.

## Structural acceptance

For eligible residual one-field values within i32 range:

```text
DataObject allocation          -> 0
ProductStorage construction    -> 0
heap GC edge                   -> 0
component registry identity    -> preserved
```

For out-of-range values:

```text
existing heap path             -> unchanged
```

## Stop conditions

- If LANG005 already removes most hot Money materialization, do not implement compact Data.
- If residual Money does not fit i32 often enough, do not widen/truncate identities speculatively.
- Do not use `meta` bits reserved by current Some specialization/opt.runtime.dispatch-key-inline-cache-guard planning.
- Do not special-case Money.

## Plan ownership

[Plan](../../plans/optimization/data/evaluation/README.md) · [Ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
