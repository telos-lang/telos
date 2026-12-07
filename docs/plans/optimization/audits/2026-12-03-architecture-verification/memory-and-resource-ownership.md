# Memory and resource ownership verification

## Verified runtime metadata domains

| Domain | Owner | Current retention | Current bound | Verified issue |
|---|---|---|---|---|
| Runtime type environments | VM `RuntimeTypeEnvironmentRegistry` | Append-only Vec + interner; Arc payload shared between both indexes | No arena node/byte limit | Novel canonical environments remain for VM lifetime. ID exhaustion panics through `u32::try_from(...).expect(...)`. |
| Runtime conformance environments | VM `RuntimeConformanceEnvironmentRegistry` | Append-only Vec + interner; Arc payload shared | No arena node/byte limit | Novel evidence layouts remain for VM lifetime. ID exhaustion panics. |
| Existential evidence | VM `RuntimeExistentialEvidenceRegistry` | Append-only Vec + interner; Arc payload shared | No arena node/byte limit | Novel existential views remain for VM lifetime. ID exhaustion panics. |
| Closed recipe cache | Type environment registry | Clear-on-epoch / clear-all at capacity | 4,096 entries; 64 bindings/key | Count bounded, but points into an unbounded environment arena. |
| Callable specialization cache | Runtime typing registry | Clear-all at capacity | 4,096 entries | Count bounded, but cached environment IDs remain valid because arena entries are retained. |
| Runtime type overlay | Typing context | Append-only types/kinds + interners | No enforced node/byte limit | Type/kind IDs are created with unchecked `as u32`. `bytes_used` is not maintained by the interning path. |
| Overlay type transaction | One typing operation | Staged type nodes; commit against base length | No reservation/byte policy | Correctly avoids full-overlay rollback copies, but base-length validation is not a full arena identity/resource contract. |
| Descriptor cache | Typing context | HashMap of semantic handle to ObjRef, documented weak with respect to GC tracing | No explicit cardinality bound in context | Requires stale-entry/pruning verification; not yet classified as a leak in this batch. |
| Dispatch worlds | VM Arc/Weak publication model | Historical worlds tracked weakly; live captures retain Arcs | Capture lifetime dependent | Existing design explicitly avoids rooting retired worlds through the registry; no defect claimed here. |

## What recent sharing work fixed

The type environment, conformance environment and existential evidence registries now store one `Arc` payload shared by the arena and interner key. This removes duplicate ownership of the immutable payload. It does not reduce the number of distinct canonical entries or provide reclamation.

The overlay transaction fixes a different problem: abandoned operations no longer require cloning and rolling back the full installed overlay. Staged nodes are discarded if the transaction is dropped.

opt.runtime.metadata-memory-and-resource-lifetime should keep those improvements separate from the remaining lifetime problem.

## Remaining resource contract

The first defensible milestone is bounded append-only storage with typed policy exhaustion, not immediate moving or reclaiming metadata GC.

A complete reservation contract needs:

1. exact arena identity plus generation/base position for staged deltas;
2. checked ID allocation before any `u32` conversion;
3. node and estimated retained-byte accounting;
4. per-operation and per-VM limits;
5. fallible reservation before publishing new handles;
6. atomic commit or complete discard of an operation-local delta;
7. explicit rules for canonical nodes that may intentionally survive a later semantic failure;
8. counters for current/peak entries and bytes per domain.

Reclamation can follow after root enumeration proves which environment, evidence and type handles can outlive frames, closures, objects, method captures and descriptors. Recycling raw `u32` IDs before that proof would be unsafe.

## Required growth experiment

Construct a VM-local workload that creates semantically distinct, valid runtime generic environments and evidence products while keeping ordinary guest object count stable. Record after each batch:

```text
type environment entries
conformance environment entries
existential evidence entries
overlay type/kind entries
estimated retained bytes by domain
RSS
guest heap live bytes
```

A repeated identical workload should plateau after warm-up. A novel workload must either remain within the documented budget or fail with a typed resource outcome; it must not panic, wrap IDs or partially publish a delta.


## Guest heap accounting

The guest heap has a separate accounting defect from runtime typing metadata.

`live_estimated_bytes` is updated when an object is inserted, when an explicit full refresh is requested, and after collection. General object mutation does not update it. This makes the gauge stale when a mutable object's retained capacity changes after allocation.

The current estimator already includes several useful cases: Buffer and BoundedStorage use capacity, persistent hash nodes include boxed child/collision payload, and mutable map/set objects receive an approximate payload charge. List and Array still use logical length rather than retained capacity. The remaining object variants and side tables need an explicit audit rather than assuming every payload is omitted.

Normal GC pressure is still latched by object count:

```text
if objects.len() >= next_gc {
    gc_pending = true
}
```

A few large mutable buffers can therefore have very different retained memory from many small objects while presenting lower object-count pressure. Collection also performs a full `objects.values().map(estimated_object_bytes).sum()` after sweeping.

The implementation direction is a mutation-aware logical retained-byte ledger with object-count and byte-pressure triggers. Keep the logical estimate distinct from allocator RSS. Any hard guest resource limit must be checked before publishing a growth operation and serviced only at legal VM safepoints.
