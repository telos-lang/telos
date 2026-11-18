# Shared runtime-oracle workspace

Runtime files in this directory are offline research oracles. They consume instrumented traces or histories; they do not implement Telos dispatch and do not make runtime claims true by construction.

The existing trace and linearizability oracles were developed for behavior-world refinement but their infrastructure is reusable. P3 adapters should extend the event vocabulary rather than duplicate the serialization layer.

## P3 event vocabulary

A typed-interception trace should be able to record, at minimum:

- caller static `Site` key and site mode (proven `Call<S>` or checked `CallSite<S>`);
- runtime selected `Arm` key; for transformers, the selected exposed arm and its `MappedArmOf` source arm;
- exact selector and ground generic descriptor;
- proxy/generated-stub identity;
- handler entry/exit, including entry for final target routes (there is no bypass);
- `Proceed` invocation and target reselection;
- delivery outcome: unchecked proven delivery, checked delivery, or boundary rejection;
- rest declaration identity plus exact incoming selector;
- materialization/promotion of virtual invocation objects;
- allocation and GC-root events when measuring the zero-allocation path.

Expected Site/Arm relationships must come from an independent model/manifest, not from a second rendering of the runtime's own selected-arm field.

`interception_trace_oracle.py` is the P3 offline checker, schema v3 (ratified dispatch suite). It validates Site/exposed-arm/source-arm/exact-call identity against an independent manifest, `MappedArmOf` shape (exposed arguments = MapPack(source, FA), exposed result = FR(source result)), proven versus checked site mode, the lifecycle `interception_enter (proceed_select target_return)* handler_return (deliver | boundary_reject)`, handler returns bounded by the selected exposed arm, Proceed targets and results bounded by the source arm, unchecked proven delivery and checked-site boundary outcomes, stack parentage with inner Site = parent source arm, runtime continuation-token equality across parent Proceed/child entry/parent resume, nested completion ordering/result equality, and safe-versus-exact caller-Result claims. `final_bypass`, `rekey`, `source_preselect`, direct target returns to the caller, schema-2 manifest fields, and untyped-dispatch/cast/forgery events are rejected; `target_final` is accepted as metadata and has no effect. `test_interception_trace_oracle.py` contains synthetic controls plus model-to-oracle differential controls (ratified model runs validate, mutant runs are rejected); executed on 2026-11-18, see `../evidence/runs/2026-11-18-p3-model/`. No production trace exists. See `../../typed-interception/trace-contract.md` for the event contract.

## Correspondence rule

A runtime trace proves only the observed execution. The paper still needs a compiler/runtime construction argument showing that all generated stubs and all machine-created invocation capabilities satisfy the same invariants for all well-formed calls in scope.

## Status

No runtime oracle or Telos binary was run for this reorganization.


Nested stack unwind ordering is now an authored v2 oracle claim: a nested invocation names the exact parent `proceed_id`; the runtime additionally emits a continuation token `(fiber_seq, frame_index, generation, ordinal)` that must match across the parent `proceed_select`, child entry, and parent resume `target_return`; the child's lifecycle must occur inside that target-drive window; and its caller-visible dynamic result type must equal the type used to resume the parent. The VM already has generation-stamped `FrameToken`, but per-Proceed disambiguation/propagation is not implemented. The oracle source and synthetic controls remain unrun, so TI-P6/TI-P6T are not runtime-observed composition.
