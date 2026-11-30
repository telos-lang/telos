# Dispatch and reflection implementation status

Scope: source status for the proposed packet in this directory, based on the audit snapshot in [`CURRENT-SOURCE-MAP.md`](CURRENT-SOURCE-MAP.md).

The status labels describe source coverage, not whether a proposed semantic decision is correct or adopted. `Partial` means related infrastructure exists but the packet's complete API or ownership contract does not.

## Implementation stages

| Stage | Status | Current evidence |
|---|---|---|
| I1 — call capability evidence | **Partial** | Semantic typed-route records and route identities exist. The compiler does not publish `CallKey`, `RouteArm<S>`, `Intercepted<S>`, or `Rekey` evidence, and call-key reification is absent. |
| I2 — route-resolution kernel | **Partial** | The checker has `apply_route`; the VM has `VM::select_route_arm`. The static application analysis and runtime value selection are layer-specific. No reflection entry point shares runtime selection, and no Dynamic generic-inference route API is present. |
| I3 — route-reflection descriptors | **Not implemented** | `TypeDescriptor::Routes` is an existing structural form. Proposed canonical route descriptors, origin views, and named immutable view types are absent. |
| I4 — executable route reflection | **Partial** | `Method` and `MethodFamily` reflection exist. There is no `DynamicRoute`, route-aware `MethodTable.resolve`, or arm-to-method snapshot mapping. |
| I5 — interception runtime | **Not implemented** | The ratified design is documented, but the proposed `Proxy`/`Invocation`/`Proceed` runtime and `Intercept`/`Transform` Universe API are absent from current source. Existing `InvocationLayout` and `InvocationAuthority` names refer to unrelated call mechanics. |
| I6 — artifacts and migration | **Partial** | Typed-route bytecode and runtime method metadata exist. Portable capture rejects runtime typed route heads, and validation rejects typed-route instructions without certified diagnostic metadata. No packet-specific descriptor or interception artifact migration exists. |
| I7 — certification | **Not performed** | This documentation review did not run semantic, VM, artifact, allocation, GC/escape, performance, or migration gates. The proposed I7 certification requirements remain outstanding. |

## Stage detail

### I1: semantic route evidence exists; call-key evidence does not

The semantic model in [`routes.rs`](../../../../../../telos-semantic/src/routes.rs) defines `RouteArmId` from a dispatch entry and canonical domain, while `DeclaredRouteSet` stores the canonical arms.

The checker forms sets in [`route_formation.rs`](../../../../../../telos-semantic/src/checker/route_formation.rs) and applies them in [`call.rs`](../../../../../../telos-semantic/src/checker/call.rs).

These are useful foundations for I1, but they are not the proposed `CallKey<S, Sel, G, A>` identity or a conformance witness. Current `RouteArmId` is also not the proposed pair `DeclaredRouteArmId` / `ResolvedRouteArmKey`.

### I2: two route operations, no shared reflection planner

[`telos-semantic/src/routes.rs`](../../../../../../telos-semantic/src/routes.rs) classifies static argument facts as a selected arm or residual candidate set. [`telos-core/src/vm/dispatch.rs`](../../../../../../telos-core/src/vm/dispatch.rs) selects an arm against actual runtime values. [`telos-core/src/vm/send.rs`](../../../../../../telos-core/src/vm/send.rs) invokes the selected arm through the ordinary send path.

The runtime selection code is the current owner for a live route head. The packet's shared reflection/runtime selection API, structured route-resolution phases, and Dynamic generic inference path remain unimplemented.

### I3 and I4: existing reflection has adjacent but different products

The Universe declaration in [`type_descriptor.telos`](../../../../packages/universe/src/typing/type_descriptor.telos) defines `TypeDescriptor::Callable`, `TypeDescriptor::Routes`, and `TypeDescriptor::Surface`.

Core type reification lives in [`reify.rs`](../../../../../../telos-core/src/typing/reify.rs), with runtime queries in [`typing.rs`](../../../../../../telos-core/src/primitive/typing.rs).

The [`Method`](../../../../../../packages/universe/src/callable/method.telos) and [`Family`](../../../../../../packages/universe/src/callable/family.telos) declarations expose executable method and method-family APIs.

These do not provide the proposed route-contract descriptors, provenance views, allocation-optional sequence handles, or a frozen one-selector `DynamicRoute`. In particular, the current `MethodFamily` groups selector matches and should not be used as a synonym for a typed route set.

### I5: proposal describes new behavior

Current source contains argument-layout and ordinary invocation-authority machinery, but no source definitions for the packet's typed interception context, sealed continuation capability, proxy stubs, or handler traits. The I5 objective should be read as implementation work, not a refactor of an existing typed-interception runtime.

### I6 and I7: runtime support is not portable certification

[`telos-core/src/artifact/capture.rs`](../../../../../../telos-core/src/artifact/capture.rs) rejects a runtime typed route head. [`telos-core/src/artifact/validate.rs`](../../../../../../telos-core/src/artifact/validate.rs) rejects typed-route instruction data that lacks its certified diagnostic product. Artifact work must inventory what can be reconstructed before introducing schema bytes.

No I7 checks were run for this documentation task. The `PASS` in the packet's earlier [`VERIFICATION.md`](VERIFICATION.md) concerns Markdown document checks only and is not implementation evidence.
