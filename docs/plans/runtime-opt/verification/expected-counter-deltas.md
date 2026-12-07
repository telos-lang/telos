# Expected structural counter deltas by ticket

Wall-clock timing is interpreted only after the mechanism-specific counters move as expected.

## opt.call.predecoded-call-sites

Warm fixed ordinary send:

| Counter/storage | Target |
|---|---:|
| selector decode / call | 0 |
| invocation-layout construction / call | 0 |
| label allocation / call | 0 |
| send-site HashMap lookup / call | 0 |
| IC semantic hit/miss | unchanged |
| dense IC bytes for non-invoke instructions | removed |
| invoke-site index bytes | compact per instruction |

## opt.runtime.numeric-operator-specialization

Specialized exact single-candidate numeric intrinsic hit:

```text
TryRuntimeIntrinsic attempts         -> 1 per eligible execution
TryRuntimeIntrinsic hits             -> common immediate lane
bilateral preference/probe bytecodes -> 0 for that hit
TryInvokeExact / method lookup       -> 0 on hit
method/native activation             -> 0 on hit
numeric kernel count                 -> same semantic operation count
generic bilateral path               -> representation/authority misses only
LargeInt input                       -> fast-shape miss in first Int lane
immediate overflow -> LargeInt       -> remains an intrinsic hit
BigInt promotion/errors              -> same semantic results/errors
```

The first exact-callable authority does not target a per-hit world-generation compare. Such a guard is introduced only for later virtual/current-world authority classes.

## opt.call.statically-selected-direct-invoke

Selected direct Callable:

```text
selector decode             -> 0
ordinary IC probe           -> 0
hierarchy lookup            -> 0
Family creation             -> 0
selected activation         -> 1
required checked/env work   -> unchanged
```

## opt.call.bound-exact-call-fast-path

Exact live Family cache hit:

```text
selector decode             -> 0
label allocation            -> 0
hierarchy lookup            -> 0
world-generation guard      -> 1
Family target cache hit     -> 1
selected activation         -> 1
```

After publication, stale cache must miss and refresh.

BoundMethod current-world lookup remains 0.

## opt.data.component-field-access-specialization

Slice A materialized Data:

```text
Data classification/access  -> <=1
descriptor lookup            -> <=1
component mapping            -> <=1
ProductStorage/Rep read      -> 1
```

Slice B exact prepared hit, if authorized:

```text
registry component lookup    -> 0
component mapping            -> 0
descriptor guard             -> 1
storage/Rep read             -> 1
```

Existing virtualized product:

```text
GetDataComponent             -> 0
ProductStorage read          -> 0
scalar frame-slot read       -> 1
```

## opt.bytecode.interpreter-frame-registerization

Stage A:

```text
source-level full CallFrame copy / opcode -> 0
canonical frame.ip update                 -> unchanged
```

Do not claim fewer IP writes unless Stage B is separately implemented.

## opt.runtime.safepoint-polling-fast-path

First reactor patch, pure compute:

```text
worker-channel try_recv / opcode -> 0
OS zero-timeout poll / opcode    -> 0
slow reactor service             -> 0
GC legal safepoint               -> unchanged
execution-control semantics      -> unchanged
```

Full-heap allocation-budget refresh does **not** target zero until opt.heap.guest-allocation-and-collection accounting lands.

## opt.data.compact-immutable-values

Phase A only observes existing LANG005 behavior; it does not expect virtualization to increase.

If residual `CompactDataI32` lands for eligible in-range values:

```text
DataObject allocations           -> 0 for those values
ProductStorage construction      -> 0
heap GC edge                     -> 0
semantic descriptor identity     -> unchanged
```

## opt.runtime.dispatch-key-inline-cache-guard

For **keyed** warm receiver:

```text
Value::class(vm) for IC guard    -> 0
heap lookup for IC guard         -> 0
DispatchKey extraction           -> 1
world generation compare         -> 1
```

For UNKNOWN-key receiver, slow `Value::class` remains correct.

Wrapper specialization and guest equality/sameness must not change.

## opt.heap.ecom-allocation-gc-pressure

If small-arity Data host-buffer optimization lands:

```text
Rust Vec allocations for ConstructData arity<=8 -> 0
guest DataObject count                           -> unchanged by this slice
```

Collector metrics are evidence, not an automatic target to reduce.

## opt.runtime.ecom-attribution / measurement rule

Counts come from feature-enabled builds. Timing comes from default builds.

A timing win whose intended structural counter does not move is not attributed to the ticket without a separate explanation.
