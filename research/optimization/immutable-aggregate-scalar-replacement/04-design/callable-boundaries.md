# Callable boundaries — provisional IASR design

Status: SOURCE-GROUNDED. Current ABI remains universal Value.

## Current physical ABI

Source calls use one receiver Value plus Value arguments in the caller/callee stack window.

Bytecode Return surfaces exactly one Value after frame/upvalue cleanup and return-integrity checks.

Native methods likewise receive Value arguments and return one Value.

Exact target selection does not change this representation.

## Boundary hierarchy

Treat three optimizations separately:

1. exact target selection / devirtualization;
2. body inlining with virtual product propagation;
3. out-of-line multi-leaf ABI specialization.

Do not implement (3) merely because (1) exists.

## Inlined calls

T0022/T0026 should allow a caller-provided virtual result destination.

For an exact inlined product-returning method:
- parameters can initially remain ordinary Values unless independently scalarized;
- product result constructors write leaves to the caller destination;
- multiple normal return paths become structured predecessor transfers;
- exceptional/non-local paths do not publish the destination.

## Bound callable/family calls

Ecom priceBatch intentionally routes DiscountPolicy.apply through a first-class bound family.

Residual product materialization at that boundary may be better solved by callable devirtualization/closure elimination than by a general product ABI.

M3 must identify the dynamic boundary before elevating T0031.

## Source closure capture

General virtual product capture is T0152.

First slice stays canonical unless explicitly qualified.

## Compiler-synthesized fallback closure

Semantic while is a special case because the compiler creates fallback blocks that do not exist as source captures in ProductPlanner.

The narrow synthetic leaf-upvalue bridge may be implemented independently of general source-closure profitability.

## Out-of-line unboxed ABI

T0031 must specify more than argument lane order:
- receiver/argument leaf mapping;
- result arity and destination convention;
- exact semantic type/evidence transport;
- CheckedReturnBoundary and CalleeReturnIntegrityBoundary behavior;
- existential result packing;
- exception/non-local return cleanup;
- recursion/mutual recursion specialization policy;
- native/generic Value bridge;
- GC maps for typed/reference lanes;
- artifact compatibility and versioning.

## Specialization policy

Do not create unboxed entries for every generic instantiation by default.

Candidate boundary should be:
- exact closed callable or proven specialization;
- hot after the inline/devirtualization wave;
- stable product shape;
- enough call frequency/allocation savings to amortize code growth.

## Materialization direction

Value caller -> unboxed callee requires decomposition at entry.

Unboxed caller -> Value callee requires canonical materialization before call.

Unboxed result -> Value consumer requires materialization at result boundary.

These bridges must be included in the profitability model.

## Recommendation

Keep the initial IASR architecture ABI-neutral. Make VirtualProductValue/Storage independent of the current one-Value call ABI so T0031 can consume the same facts later if profiling justifies it.