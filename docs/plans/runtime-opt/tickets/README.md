# Runtime optimization ticket register

## Dependency graph

```text
RTO-001 attribution
   |
   +--> RTO-002 predecoded call sites
   |       +--> RTO-004 selected direct invoke
   |       +--> RTO-005 bound exact calls
   |       +--> RTO-006 component access (shared executable metadata style)
   |
   +--> RTO-003 numeric specialization
   |
   +--> RTO-007 frame/registerization
   +--> RTO-008 safepoint polling
   +--> RTO-011 allocation/GC attribution

LANG005.C1.P2 product virtualization
   +--> RTO-006 component projection integration
   +--> RTO-009 residual compact materialization (only if still needed)

RTO-002 + RTO-003 + RTO-004 + RTO-007
   +--> RTO-012 tiering/JIT readiness

RTO-010 DispatchKey is independent implementation-wise but should be re-ranked by RTO-001.
```

## Tickets

| ID | Title | Priority | State | Main benchmark |
|---|---|---:|---|---|
| [RTO-001](RTO-001-ecom-runtime-attribution.md) | Attribute Ecom guest runtime | P0 | Open | all |
| [RTO-002](RTO-002-predecoded-call-sites.md) | Predecode call-site shape | P0–P1 | Open | pricing + call micro |
| [RTO-003](RTO-003-numeric-operator-specialization.md) | Guarded numeric specialization | P0–P1 | Open | fiscal |
| [RTO-004](RTO-004-statically-selected-direct-invoke.md) | Direct selected invocation | P0–P1 | Open | selected-call micro + Ecom |
| [RTO-005](RTO-005-bound-exact-call-fast-path.md) | Exact bound call fast path | P1 | Open | pricing |
| [RTO-006](RTO-006-component-field-access-specialization.md) | Component/field specialization | P1 | Open | pricing/fiscal |
| [RTO-007](RTO-007-interpreter-frame-registerization.md) | Frame/IP registerization | P1 | Open | fiscal + tight loop |
| [RTO-008](RTO-008-safepoint-polling-fast-path.md) | Safepoint/poll fast path | P1 | Open | all + latency |
| [RTO-009](RTO-009-compact-immutable-data-values.md) | Compact immutable nominal data | P1–P2 | Open / evidence-gated | pricing |
| [RTO-010](RTO-010-dispatch-key-inline-cache-guard.md) | DispatchKey IC guard | P1–P2 | Open / existing design | send-heavy |
| [RTO-011](RTO-011-ecom-allocation-gc-pressure.md) | Ecom allocation/GC pressure | P1–P2 | Open | pricing stress |
| [RTO-012](RTO-012-tiering-and-jit-readiness.md) | Tiering/JIT readiness | P2 | Deferred | future suite |

## Ticket discipline

Each ticket must close with:

- source changes mapped to named symbols/files;
- semantic invariants preserved;
- structural evidence that intended hot work disappeared;
- focused correctness tests;
- controlled release measurement;
- documentation update stating whether the hypothesis was confirmed, disproved or superseded.

Do not keep an optimization solely because it sounds conventional. If the measured mechanism is absent or neutral and the change adds complexity, close/defer the ticket with evidence.


## Implementation complexity and risk

| Ticket | Expected implementation breadth | Semantic risk | Recommended first slice |
|---|---|---|---|
| RTO-001 | medium, cross-cutting instrumentation | low if recorder-only | opcode + Invoke counters |
| RTO-002 | high, compiler/artifact/VM | medium | fixed ordinary call-site shape |
| RTO-003 | medium | high around bilateral semantics | one Int operator |
| RTO-004 | high | high around authority/worlds | existing trait-selected target |
| RTO-005 | medium-high | high around captured world semantics | Ecom exact bound apply |
| RTO-006 | medium | medium | direct Data component |
| RTO-007 | medium-high | high control-flow risk | IP local state only |
| RTO-008 | medium | high concurrency/latency risk | idle reactor notification |
| RTO-009 | very high representation reach | very high | descriptor abstraction before compact value |
| RTO-010 | high representation reach | medium-high | metadata/key allocator + one cache |
| RTO-011 | medium instrumentation/accounting; collector work varies | high GC safety | Ecom allocation profile |
| RTO-012 | very high | very high | design/spike only after readiness |

## Parallelism guidance

Safe parallel work is limited by shared VM seams.

Can often proceed independently:

- RTO-001 instrumentation with documentation/audit;
- RTO-003 numeric authority analysis;
- RTO-011 allocation profiling.

Should not be implemented concurrently without coordination:

- RTO-002 and RTO-004 both modify executable invocation metadata;
- RTO-004 and RTO-005 both modify selected activation;
- RTO-007 and RTO-008 both modify `run_until_inner`;
- RTO-009 and RTO-010 both modify `Value` representation.

Prefer sequential patches at those shared seams so performance and correctness attribution remains clear.

## Canonical implementation promotion

When an RTO ticket is accepted for implementation:

1. identify the owning PERF/MEMM/other canonical program;
2. link the RTO analysis/ticket;
3. copy only the accepted implementation tasks/invariants into the canonical program as required;
4. leave RTO as the research/ranking context;
5. record achieved result under optimization logs after verification.

This prevents `docs/plans/runtime-opt` from becoming a competing lifecycle system.
