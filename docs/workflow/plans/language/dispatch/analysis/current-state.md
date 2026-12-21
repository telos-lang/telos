# Repository evidence and migration gaps

Inspected on shared feat/const-data worktree at 2a52ffec1c2d569e4a735f4a3c895e47ae472137; exact later snapshot in evidence. These are source observations, not assertions about test results.

| Gap | Concrete seam | Consequence / remedy |
|---|---|---|
| G01 | packages/universe/src/callable/family.telos: get/set/value use Dynamic; associated_family.telos does likewise | replace public erased getters with compiler-derived selector operation types; enforce fragment even for accessors and setters |
| G02 | callable/unbound_family.telos has typed bind, legacy_family.telos exports MethodFamily and BoundMethodFamily | retain live bind semantics, migrate consumers away from legacy snapshot API; implement dedicated frozen capabilities |
| G03 | callable/method.telos selector returns Selector, no invokeOn, exposes descriptor convenience | exact Sel return, exact generic instantiation, holder and scope validation; reconcile extra metadata conveniences |
| G04 | reflect/dynamic_route.telos MethodTable entries/lookup/resolve expose DynamicMethod, MethodResolution contains executable method; DynamicRoute exposes executable view | critical authority gap; convert to MethodDescriptor / MethodSelectionDescriptor / MethodResolution; acquire separately |
| G05 | behavior.telos methods/effectiveMethods exist, >> returns Option<Object>, no surface/frozenFamily/acquire in inspected file | implement descriptive queries and bounded exact/frozen acquisition; retire legacy entry |
| G06 | callable/dispatch.telos Behavioral has unbounded projections, Protocol empty, CallSite includes Pack, MappedArmOf::Source constrained as Intercepted | implement canonical projections and operator surface; correct Source to declared ArmOf, eliminate conflation |
| G07 | proxy.telos Self<T,I>(of:via:) returns T::Surface and requires Intercept<T::Surface> | explicit promised S, T <: S, independent destination viewer; propagate in synthesis and return metadata |
| G08 | Invocation and Transformation message typed Message<Selector,...>, rather than Site::Sel; Transformation is source wrapper over two Invocation values | correct typed selector/fixed G/source evidence and construction opacity; representation free only if semantics preserved |
| G09 | selector.telos SelectorPattern is opaque native data, dynamic from/call/matches | align structural BasePattern/SlotPattern, kind/slot constraints and canonical matching; audit source/native layout and static equality |
| G10 | Function offers erased native call and attempt(); Closure has dynamic helper members | preserve erased boundary only for erased activations; typed application and lexical execution independent |
| G11 | reflect/structural.telos has Product/OrderedProduct/UnorderedProduct/Sum and shape types; compare StructuralObservation and requirements | add missing viewer-scoped public projections; no raw private shape leak |
| G12 | telos-core/src/chunk.rs has CheckedCallSiteSpec and ProvenCallSiteSpec; semantic static_bound_family and DetachedMethodSource structures exist | assess current proof flow, static materialization and detached source; historical handoff is stale, not a basis for reverting |
| G13 | docs/spec/arch/typed-dispatch/implementation-map.md identifies route_kernel, dispatch_world, query negative facts and session-only persistence | prove consumer parity, world compatibility, descriptor/view lifetime, portable mediation and incremental invalidation; no certification by type names |
| G15 | any.telos primitive send uses Dynamic and methodFor takes Symbol -> Option<Object>; MethodAcquisitionError has no source declaration name match | migrate root signatures and add structured recoverable acquisition failures. |
| G16 | callables/functions.md §29 vs reflection/metadata.md on Module.exports | reconcile authoritative overlap before replacing metadata API; see architecture/module-export-reconciliation.md. |
| G14 | packages/universe/src/reflect/routes.telos includes DynamicMethodView, RouteMethodSelection, DynamicRouteResolution, descriptor views | classify as internal implementation aids or remove from public surface; migrate callers without leaking executable authority |

Locate new APIs with evidence/type-register.tsv (name match only), evidence/spec-api-excerpts.md and evidence/source-declarations.tsv. Audit exports (.telos manifests), native declarations and generated surface registries for each match. No test failure counts imported from older worktrees.
