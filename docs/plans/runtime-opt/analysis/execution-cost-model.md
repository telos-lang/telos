# Runtime execution cost model

## Purpose

This document gives implementers a concrete way to reason about where Ecom time can go. It is intentionally qualitative until RTO-001 supplies counters and profiles.

The objective is not to assign percentages prematurely. It is to decompose one guest operation into costs that correspond to specific source seams and tickets.

## Ordinary method call

A current ordinary call can be modeled as:

```text
C_call =
  C_stack_window
+ C_receiver_class
+ C_selector_shape
+ C_world_capture
+ C_family_classification
+ C_environment
+ C_cache_probe
+ C_resolution_if_miss
+ C_activation
+ C_callee
+ C_return_boundary
```

For a warmed monomorphic site, `C_resolution_if_miss` should approach zero, but several other terms remain.

Ticket mapping:

| Cost term | Ticket |
|---|---|
| receiver class | RTO-010 |
| selector shape | RTO-002 |
| world capture | RTO-002 measurement; possibly later refinement |
| Family classification | RTO-002/RTO-005 |
| environment | RTO-004/005 if selected/empty |
| cache probe | RTO-010 |
| activation | RTO-004/005/007 |
| callee bytecodes | RTO-003/006/007/008 |
| return boundary | preserve if semantically required |

This model helps prevent misattribution. For example, a faster cache guard cannot remove selector parsing if parsing happens before the probe.

## Integer operator

A generic bilateral integer operation is roughly:

```text
C_op_generic =
  C_operator_site
+ C_candidate_preference
+ C_dispatch
+ C_activation
+ C_native_boundary
+ C_numeric_kernel
```

For immediate Int addition/multiplication, `C_numeric_kernel` is tiny in the common case. Therefore the surrounding machinery can dominate.

RTO-003 aims for:

```text
C_op_fast =
  C_operand_guards
+ C_authority_guard
+ C_checked_machine_op
+ C_overflow_fallback_if_needed
```

The fast path is justified only if its guard cost is materially smaller than the generic operator machinery.

## Immutable data construction

Current conceptual cost:

```text
C_data_construct =
  C_descriptor_resolution/cache
+ C_heap_object_allocation
+ C_payload_storage
+ C_gc_pressure_accounting
```

RTO-009 may reduce it to:

```text
C_data_construct_compact =
  C_descriptor/representation selection
+ C_inline_value_pack
```

but only for eligible shapes.

Future scalar replacement can reduce construction to zero when the value never materializes.

## Component read

Current possible cost:

```text
C_component =
  C_value_classification
+ C_descriptor/registry lookup
+ C_layout_guard
+ C_slot_read
```

Target:

```text
C_component_fast =
  C_descriptor_guard
+ C_payload_extract
```

RTO-006 should measure which terms actually exist for each data category.

## Interpreter iteration

A bytecode iteration can be modeled as:

```text
C_dispatch =
  C_frame_state
+ C_opcode_fetch
+ C_match_branch
+ C_opcode_body
+ C_execution_control
+ C_safepoint_poll
```

Existing callable hoisting already reduced part of `C_frame_state`.

RTO-007 targets remaining frame/IP bookkeeping.  
RTO-008 targets the idle control/poll tail.

The model also clarifies why superinstructions can help: they amortize `C_dispatch` over more semantic work, but they should be chosen only after opcode-pair measurement.

## Pricing per order

A rough source-derived expansion is:

```text
loop control
+ arithmetic to construct input
+ Money construction
+ exact bound DiscountPolicy.apply call
    + component reads
    + comparisons/arithmetic
    + Money construction
+ Money.plus call
    + two component reads
    + arithmetic
    + Money construction
+ loop increment
```

Therefore pricing can improve from call, data, field, numeric, frame, polling and GC work simultaneously.

## Fiscal per application

A rough expansion is:

```text
Rate.apply call
  + Rate component reads
  + multiply
  + comparisons
  + abs/sign path
  + floor division
  + remainder
  + rounding match
  + multiply/compare/equality
  + final sign
outer total addition
loop increment/compare
```

This makes fiscal the best initial workload for determining whether generic operator and interpreter mechanics are still dominant after current native immediate lanes.

## Scaling interpretation

The pricing 10k/100k ratio should be decomposed as:

```text
T(N) = N * C_steady
     + GC(N)
     + cache/warm effects
     + fixed benchmark-call overhead
```

The observed ~10.71x time for 10x work suggests `C_steady` is dominant and GC/cache overhead grows modestly, but only allocation/GC counters can confirm that.

## Optimization accounting rule

After each ticket, recompute the cost model qualitatively:

- which term disappeared?
- which term became dominant?
- did a former cold path become frequent?
- did memory behavior shift enough to reprioritize GC?

This prevents the plan from following its original ranking after the runtime has materially changed.
