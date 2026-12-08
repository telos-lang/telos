# Optimization gap analysis — M2 checkpoint

| Desired capability | Existing implementation | Current gap | Existing owner / evidence |
|---|---|---|---|
| Local constructor then scalar projection | LANG005 virtual products and ephemeral projection | Residual Value/scratch traffic; nested coordinate defect | live product_opt.rs; E001/E003 |
| Nested virtual product | Recursive VirtualShapePlan | Offset convention is inconsistent for nonzero-start nested constructors; subshape projection can materialize | source-confirmed M2 defect; T0150 addresses materialized flattening, not this bug |
| Immutable aliases | Root binding owns one active virtual product | Alias initializer is not a construction shape | T0024 |
| Repeated/conditional whole use | One whole-use policy and immediate rematerialization | No path-valid cached materialization | T0025 |
| Mutable product local / accumulator | Mutable/reassigned candidates rejected | No value-version/stable leaf destination model | T0145 |
| CFG product join | Body-local structured lowering | No per-edge constituent transfer plan | T0147 |
| Exact inline calls | General exact inliner not yet implemented | No caller/callee virtual environment propagation | T0022 then T0026 |
| Exact non-inlined calls | Exact target selection exists, Value ABI remains | No leaf argument/result ABI | T0031, explicitly deferred |
| Native physical leaves | Materialized ProductSlotRepr exists; virtual leaves are Value | Need proof-authorized physical lanes/typed locals | T0148 plus proof/typed-local tickets |
| Captured product | Captured candidates rejected | No leaf capture/upvalue representation | T0152, profiling-gated |
| Type/sameness observations | Whole-value use can force materialization | Some representation-independent answers could use facts directly | T0153, profiling-gated |
| Materialization attribution | Reasons exist but no qualified dynamic baseline in IASR | Cannot rank actual residual boundaries | T0019 |
| Root/lifetime proof | Materialized storage tracing inspected | Complete virtual leaf/cache/control-state root audit pending | M2 runtime-materialization audit |

## Smallest coherent architecture still supported

The live source supports extending LANG005 with a shared virtual-value identity and representation plan rather than adding a second optimizer. Near-term work should repair/qualify the current recursive shape invariant, establish materialization attribution, then extend aliases, value versions, edge transfers and selective materialization only where measurements justify them.

A full SSA IR remains unproven as necessary. Existing structured lowering already has explicit branch/loop emission and locals; E004/E006 should determine whether per-edge transfers and stable destinations are sufficient.

## Biggest unresolved performance question

The research still lacks dynamic attribution. We do not know whether Ecom or representative runtime workloads are dominated by:
- planner rejection;
- whole-value rematerialization;
- nested materialization;
- call boundaries;
- Value slot copies;
- generic dispatch;
- represented-component adapters;
- or unrelated runtime work.

Architecture should not be ratified before T0019-class telemetry and representative runtime baselines answer that question.

## Correctness blocker discovered during M2/M3 audit

| Capability / boundary | Existing behavior | Gap | Disposition |
|---|---|---|---|
| Represented Data virtualization | LANG005 treats logical constructor arguments as virtual leaves and direct projections as GetLocal | StorageRepresentation.initialize/read may be skipped or delayed even though their effects/errors are observable | Correctness blocker: conservatively exclude represented Data or preserve equivalent adapter execution before broader IASR work |
| Represented Data lazy materialization | T0025 plans initialization at eventual canonical materialization | Source construction-time initialize effects can move to a later path/time; direct projections can bypass read effects | Reconcile T0025 semantics before authorization |
| Data defaults/body initializers | Authoritative spec defines ordered default/body initialization | Live AST/semantic constructor model does not yet carry these expressions | Re-qualify IASR when feature becomes executable |
