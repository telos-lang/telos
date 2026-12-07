# Runtime execution cost model

## Purpose

This document gives implementers a concrete way to reason about where Ecom time can go. It is intentionally qualitative until opt.runtime.ecom-attribution supplies counters and profiles.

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
| receiver class | opt.runtime.dispatch-key-inline-cache-guard |
| selector shape | opt.call.predecoded-call-sites |
| world capture | opt.call.predecoded-call-sites measurement; possibly later refinement |
| Family classification | opt.call.predecoded-call-sites/opt.call.bound-exact-call-fast-path |
| environment | opt.call.statically-selected-direct-invoke/005 if selected/empty |
| cache probe | opt.runtime.dispatch-key-inline-cache-guard |
| activation | opt.call.statically-selected-direct-invoke/005/007 |
| callee bytecodes | opt.runtime.numeric-operator-specialization/006/007/008 |
| return boundary | preserve if semantically required |

This model helps prevent misattribution. For example, a faster cache guard cannot remove selector parsing if parsing happens before the probe.

## Integer operator

The current compiler already lowers bilateral operators into explicit candidate-control bytecodes. A useful cost model is:

```text
C_op_bilateral =
  C_operand_scratch/load
+ C_preference_bytecodes
+ C_candidate_probe_or_selected_invoke
+ C_unsupported_control
+ C_activation
+ C_native_boundary
+ C_numeric_kernel
```

Semantic bilateral plans can remove one orientation, so not every operator pays every term.

For immediate Int addition/multiplication, `C_numeric_kernel` is tiny in the common case. The emitted bilateral/activation machinery can therefore dominate.

opt.runtime.numeric-operator-specialization aims for:

```text
C_op_fast =
  C_operand_guards
+ C_authority_guard
+ C_shared_exact_numeric_kernel
+ C_generic_bilateral_fallback_only_on_guard_miss
```

The fast path is justified only if its guard cost is materially smaller than the generic operator machinery.

## Immutable Data construction

Current materialized cost:

```text
C_data_materialized =
  C_descriptor_cache_or_binding
+ C_argument_collection/mapping
+ C_ProductStorage_build
+ C_DataObject/Heap allocation
+ C_gc_pressure_accounting
```

The existing production LANG005 optimizer already provides the preferred no-materialization lane:

```text
C_data_virtual =
  C_scalar component computation/storage
```

with no aggregate construction until an escape/materialization boundary.

Only residual materializations are candidates for a compact materialized representation.

## Data component read

Current materialized Data path is already specialized:

```text
C_component_materialized =
  C_Data classification
+ C_descriptor lookup
+ C_component slot mapping
+ C_represented-slot check
+ C_ProductLayout/ProductStorage load
```

Some paths can repeat classification/descriptor work between the opcode handler and helper.

Target for exact materialized Data:

```text
C_component_prepared =
  C_descriptor guard
+ C_prepared physical slot
+ C_ProductStorage/Rep.read
```

Target for LANG005 virtual product:

```text
C_component_virtual = scalar local load
```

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

opt.bytecode.interpreter-frame-registerization targets remaining frame/IP bookkeeping.  
opt.runtime.safepoint-polling-fast-path targets the idle control/poll tail.

The model also clarifies why superinstructions can help: they amortize `C_dispatch` over more semantic work, but they should be chosen only after opcode-pair measurement.

## Pricing per order

A rough source-derived expansion is:

```text
loop control
+ arithmetic to construct input
+ Money construction
+ exact callable DiscountPolicy.apply call (likely live Family; trace required)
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


## Live Family call

For an exact live Family:

```text
C_family_live =
  C_Function/Family classification
+ C_exact selector shape validation
+ C_current world capture/read
+ C_method resolution
+ C_activation
```

opt.call.predecoded-call-sites removes repeated shape reconstruction.

opt.call.bound-exact-call-fast-path aims for:

```text
C_family_live_fast =
  C_shape check against prepared layout
+ C_world/key guard
+ C_target cache hit
+ C_activation
```

On publication/world mismatch, the existing live resolver remains the slow path.

This differs from BoundMethod:

```text
C_bound_method =
  C_frozen binding reconstruction/view
+ C_activation
```

There should be no current-world lookup.

## Product materialization cost after LANG005 P2

The relevant performance quantity becomes:

```text
materialization_rate =
  remaining runtime aggregate constructions
  / source-level Data constructions
```

A high source construction count with a low materialization rate is a success even before wall time moves substantially.

For Ecom, record `Money` materialization reasons to decide whether future work belongs in:

- call specialization;
- interprocedural inlining;
- compact residual representation;
- GC.
