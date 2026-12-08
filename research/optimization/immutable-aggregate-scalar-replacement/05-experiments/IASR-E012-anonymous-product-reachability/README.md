# IASR-E012 — anonymous product reachability

## Question

Which Tuple/Record scalar-replacement paths are actually reachable in current LANG005, as distinct from shape/rematerialization infrastructure that exists but is not selected by use analysis?

## Source-confirmed current behavior

ProductPlanner can construct VirtualProductKind::Tuple and VirtualProductKind::Record and can recursively flatten those shapes inside another virtual product.

However, its direct projection recognizer handles GetProperty chains only when semantic lowering supplies GetDataComponent.

Ordinary Tuple element access is the Tuple protocol path (at(_) / rawAt internally). Ordinary Record key lookup is get(_) / rawLookup. These method calls are visited as whole-value receiver uses, not DataProjection.

Therefore a top-level anonymous product such as:

    let t = (10, 20)
    t.at(0)

or:

    let r = { a: 30, b: 40 }
    r.get(#a)

does not currently gain a virtual-safe projection merely because its static construction shape is known.

## Existing test caveat

The test named test_tuple_and_record_scalar_replacement_and_sinking creates Tuple/Record locals, passes each whole value to an identity method, and checks only the final unrelated Int result. That use summary has zero projections and one whole-value use, which current planner policy rejects as NoProfitableVirtualUse.

It proves semantic parity of the enabled mode for that source, not that Tuple/Record were scalar-replaced.

## Reachable nested benefit

A Tuple/Record nested directly inside an eligible Data constructor can still be recursively represented as part of the Data virtual shape. If the source later projects the Data component as a whole subshape, LANG005 can materialize only that nested anonymous product and avoid the outer Data allocation.

This path depends on correct nested offsets (E003). A nested child at root-relative offset zero is a useful control; nonzero offset remains affected by the known defect.

## Future optimization authority

Do not optimize tuple.at(constant) or record.get(constant-key) from selector spelling alone. Those are public protocol operations and can participate in dispatch/override semantics.

A future direct anonymous-product projection needs semantic lowering that proves an exact canonical structural operation, or an explicitly guarded intrinsic/devirtualized path whose fallback preserves dispatch.

## Status

SOURCE-CONFIRMED reachability analysis; runtime allocation differential NOT RUN.