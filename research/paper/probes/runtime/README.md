# Shared runtime-oracle workspace

Runtime files in this directory are offline research oracles. They consume instrumented traces or histories; they do not implement Telos dispatch and do not make runtime claims true by construction.

The existing trace and linearizability oracles were developed for behavior-world refinement but their infrastructure is reusable. P3 adapters should extend the event vocabulary rather than duplicate the serialization layer.

## P3 event vocabulary

A typed-interception trace should be able to record, at minimum:

- caller static `Site` key;
- runtime selected `Arm` key;
- exact selector and ground generic descriptor;
- proxy/generated-stub identity;
- handler entry/exit;
- `Rekey<Arm,T>` target key for transformers;
- `Proceed` invocation and target reselection;
- final-route bypass;
- rest declaration identity plus exact incoming selector;
- materialization/promotion of virtual invocation objects;
- allocation and GC-root events when measuring the zero-allocation path.

Expected Site/Arm relationships must come from an independent model/manifest, not from a second rendering of the runtime's own selected-arm field.

`interception_trace_oracle.py` is the authored P3 offline checker. Schema v2 validates Site/Arm/exact-call identity, the independently expected entry target Arm used for finality classification, ordinary versus mapped handler contracts, independent Rekey correspondence, Proceed target refinement and paired target returns, stack parentage, `parent_proceed_id` identity, nested child completion -> parent resume ordering/result equality, transformed child-caller containment within the parent source Arm, final-route bypass/direct return, semantic caller-result bounds, the concrete `caller_result_type`, optional safe-versus-exact representation claims, and explicit untyped-dispatch/cast/forgery events. `test_interception_trace_oracle.py` contains synthetic controls only; neither file has been run in this workstream. See `../../typed-interception/trace-contract.md` for the event contract.

## Correspondence rule

A runtime trace proves only the observed execution. The paper still needs a compiler/runtime construction argument showing that all generated stubs and all machine-created invocation capabilities satisfy the same invariants for all well-formed calls in scope.

## Status

No runtime oracle or Telos binary was run for this reorganization.


Nested stack unwind ordering is now an authored v2 oracle claim: a nested invocation names the exact parent `proceed_id`, its lifecycle must occur between that `proceed_select` and the matching parent `target_return`, and the child's caller-visible dynamic result type must equal the result type used to resume the parent. The oracle source and synthetic controls remain unrun, and production instrumentation/VM correspondence is still required before TI-P6/TI-P6T are promoted as runtime-observed composition.
