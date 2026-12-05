# Expected structural counter deltas by ticket

## Purpose

Wall-clock timing alone does not prove that an optimization removed the intended work. This document defines the expected direction of structural counters.

Exact values come from RTO-001; the arrows define the mechanism.

## RTO-002 — predecoded invocation sites

For repeated warm fixed ordinary calls:

| Counter | Before | After target |
|---|---:|---:|
| hot selector decode | >0/call if current path reached | **0/call** |
| invocation layout construction | >0/call | **0/call** |
| label Vec allocation/copy | >0 for labeled/rest cases | **0 on fixed hot path** |
| ordinary IC hit | unchanged or higher | unchanged semantic rate |
| generic lookup on cache hit | 0 already | 0 |
| artifact invocation metadata bytes | baseline | may increase, quantify |

If wall time improves but decode/layout counters do not fall, the change is not RTO-002.

## RTO-003 — numeric specialization

For specialized immediate Int sites:

| Counter | Target |
|---|---:|
| BilateralPreferReflected executed | decrease for specialized site |
| TryInvokeExact | decrease for specialized site |
| Arm/Disarm bilateral candidate | decrease where eliminated |
| method/native activation | decrease if primitive boundary bypassed |
| generic bilateral fallback | only guard misses |
| immediate numeric result count | same semantic operation count |
| BigInt promotion | unchanged for same inputs |

Bytecodes/operator should decrease.

## RTO-004 — selected direct invocation

For a direct selected target:

```text
ordinary hierarchy lookup -> 0
ordinary IC probe -> 0
selector decode -> 0
selected activation -> unchanged semantic count
environment materialization -> unchanged when required, 0 when proven empty
checked boundary -> unchanged when required
```

## RTO-005 — live exact Family

On valid live-world cache hit:

```text
exact Family selector decode -> 0
label Vec build -> 0
hierarchy/world method lookup -> 0
target-cache hit -> 1
world generation guard -> 1
selected activation -> 1
```

After method publication:

```text
old cache hit -> 0
cache miss/refresh -> 1
new target activation -> 1
```

For `BoundMethod`, method lookup should already be zero before the ticket.

## RTO-006 — Data component projection

For fixed materialized Data:

```text
GetDataComponent semantic count -> same
Object::Data classification -> ideally once/access
descriptor lookup -> decrease
component_slots mapping lookup -> decrease/0 for prepared exact accessor
ProductLayout lookup -> decrease if accessor stores needed layout facts
ProductStorage load -> same
represented Rep.read path -> semantically unchanged
```

For virtualized product:

```text
GetDataComponent -> 0
ProductStorage load -> 0
local/scalar slot load -> replaces it
```

## RTO-007 — frame/IP registerization

Tight loop:

```text
dispatch iterations -> same
canonical frame.ip stores -> decrease
top-frame structural reloads -> decrease
frame transition synchronizations -> proportional to calls/returns/fibers/safepoints
```

If compiler-generated assembly already eliminates loads/stores, source counters may not reflect useful work; profiler/assembly is authoritative.

## RTO-008 — safepoint/polling

Idle execution:

```text
logical safepoints -> may remain same
reactor channel probes -> sharply decrease
OS readiness polls -> 0 unless active/deadline due
full heap refresh -> 0
slow runtime-work service -> only pending work
```

Active event workloads must preserve event count and bounded latency.

## RTO-009 — product scalar replacement / residual materialization

After LANG005 P2 on eligible sites:

```text
source Data constructions -> same
virtualized product decisions -> increase
ConstructData executed -> decrease
DataObject allocations -> decrease
ProductStorage materializations -> decrease
component scalar slot reads -> increase
```

Only remaining materialized constructions are candidates for compact representation.

## RTO-010 — DispatchKey

Warm ordinary IC hit:

```text
Value::class(vm) for cache guard -> 0
DispatchKey read -> 1
IC hit/miss semantic outcome -> same
heap lookup solely for receiver class guard -> 0
```

Generic miss still derives ClassId for lookup.

## RTO-011 — allocation/GC

Desired direction depends on upstream optimizations.

After product/call cleanup:

```text
Data allocations/order -> decrease
host selector/layout temporary allocation -> decrease after RTO-002
GC cycles -> may decrease
GC time/order -> decrease or stay negligible
survivor ratio -> semantic workload dependent
```

OPT-013 accounting work separately targets:

```text
full-heap byte refresh during execution control -> 0
byte gauge update -> O(1) mutation/allocation work
```

## Use during implementation

For each patch:

1. select the relevant rows;
2. capture before values;
3. implement;
4. capture after values;
5. explain any counter that did not move as predicted;
6. only then interpret wall time.

A timing win with the wrong counter movement may be unrelated noise or an accidental secondary optimization.
