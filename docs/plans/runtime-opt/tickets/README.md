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
             +--> RTO-009 compact immutable data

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
