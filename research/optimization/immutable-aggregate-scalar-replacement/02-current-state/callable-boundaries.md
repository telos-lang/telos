# Callable boundaries — M2 audit checkpoint

## Current canonical transport

The current VM calling convention remains Value-oriented. Ordinary Invoke-family bytecodes place receiver/arguments on the operand stack and activate a callable/frame. ResolvedInvocationSpec gives the compiler an exact ExecutableInvocationTarget, arity and optional RuntimeCallEnvironmentRecipe, but the emitted InvokeResolvedAssociated still transports ordinary Values.

emit_resolved_invocation publishes the exact target in executable semantics, emits InvokeResolvedAssociated and associates any call-environment recipe. VM dispatch binds that target in the captured dispatch world, inserts the resolved receiver into the argument stack region, validates specialization when required and activates the selected method. Exact target knowledge therefore removes some lookup ambiguity without changing product argument/result representation.

TryInvokeExact is a selected runtime send path, not a multi-leaf product ABI. It still computes a receiver index in the Value stack and activates a selected method under ordinary call machinery.

## Inlining state

The live compiler has an existing inliner for sacred control-flow selectors and deoptimization fallback handling. This is not the general exact-call inliner described by planned T0022 opt.call.exact-inline. T0022 explicitly requires a checked compiler-only callable body, binding namespace, effect summary, authority rules, source-free compiler-image policy and bounded recursion/code growth.

Therefore IASR must not assume exact arbitrary Telos methods can already be inlined merely because semantic lowering has an exact target.

## Consequence for product scalarization

Current LANG005 ProductFunctionPlan is body-local. A virtual product reaching an ordinary or resolved out-of-line call must be materialized unless the call consumer has a separate optimization path. Likewise a returned product is transported as a Value under the current ABI.

T0026 opt.data.inlined-call-scalarization is the first planned representation-propagation mechanism across exact inline regions once T0022 exists. It should reuse the caller/callee virtual-value domain rather than reconstructing products around the inline boundary.

T0031 opt.call.unboxed-product-abi is a distinct later mechanism. It proposes a specialized internal leaf ABI for exact non-inlined calls, with canonical Value bridges, precise GC maps and bounded specialization. Its start gate explicitly waits for post-inline-wave profiling.

## Architecture implications

Keep three mechanisms separate:
1. semantic target selection and call authorization;
2. body inlining / inline-region representation propagation;
3. physical out-of-line argument/result ABI.

Improving one does not imply the others. A representation summary for a callable must not duplicate target or type authority. Any specialized entry must retain exact callable identity, runtime type/conformance environment requirements, artifact compatibility and fallback to canonical invocation.

## Remaining audit

Trace frame slot layout, result placement, exceptional unwind, recursion, closure/upvalue calls, dynamic Family values and native/intrinsic calls. Measure the residual number and cost of exact non-inlined product boundaries after T0022/T0026 before elevating T0031.

## Exact current Value ABI

The VM call/return convention is concretely single-Value.

For synchronous exact invocation, invoke_captured_method_with_selector_as pushes one receiver Value followed by a &[Value] argument slice. Source closure activation creates CallFrame with stack_offset at that receiver index. The frame therefore sees receiver/arguments as ordinary Value stack slots.

Bytecode::Return pops exactly one Value from the callee stack, surfaces absence, closes upvalues, truncates the entire frame window to stack_offset, applies return-integrity/checked-boundary processing, then either returns that Value to the host/control continuation or pushes exactly one Value onto the caller stack.

Native methods likewise receive &[Value] and return one Value. Exact selected dispatch, resolved invocation and callable identity remove lookup uncertainty but do not alter this transport.

### Consequences for an unboxed product ABI

T0031 is a real calling-convention feature, not a small extension of exact dispatch. A multi-leaf entry/result convention must specify and preserve:

- receiver plus argument lane mapping;
- stack/frame ownership and max-slot accounting;
- result arity/location;
- CheckedReturnBoundary semantics;
- CalleeReturnIntegrityBoundary semantics;
- existential result evidence packing;
- exceptional/non-local return cleanup;
- GC maps for reference-bearing non-Value lanes;
- native/foreign/canonical Value bridges;
- recursive and mutually recursive specialization policy.

The initial implementation should therefore remain deferred until T0022/T0026 remove inlineable boundaries and M3 shows a hot residual exact non-inlined product boundary.
