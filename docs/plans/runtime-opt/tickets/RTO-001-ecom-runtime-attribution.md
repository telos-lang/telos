# RTO-001 — Attribute Ecom guest runtime before changing execution architecture

Priority: **P0 / first**  
State: **OPEN**  
Existing owner: [OPT-010](../../optimization/tickets/OPT-010-observability-and-performance-qualification.md)  
Primary workloads: all three Ecom `@bench` registrations.

## Problem

The preliminary Ecom release results are strong enough to rank broad runtime hypotheses, but not strong enough to assign cost to VM mechanisms. The current benchmark timer correctly excludes semantic/build preparation, yet it reports only aggregate guest duration. We do not know how many bytecodes, sends, operator probes, frame activations, object allocations, GC cycles, selector decodes, layout constructions, type-environment materializations, or reactor polls occur per iteration.

Without that attribution, later tickets risk optimizing mechanisms that are already cheap or absent from these exact workloads.

## Required source work

Extend the existing observability/performance infrastructure rather than adding a second metrics system.

Primary seams:

- `telos-observability/src/metric.rs` and existing runtime recorder APIs;
- `telos-core/src/vm/dispatch.rs::run_until_inner`;
- `telos-core/src/vm/dispatch.rs::invoke_at`;
- `telos-core/src/vm/send.rs` method/Family activation;
- `telos-core/src/vm/gc.rs`;
- `telos-core/src/heap/mod.rs`;
- numeric bilateral/primitive dispatch paths;
- Archon/testkit benchmark reporting only for extracting the already-collected counters outside the timer.

Instrumentation must be feature-gated or recorder-gated. Do not put string formatting, allocation, timestamp reads, or unbounded maps into the normal hot path.

## Minimum counter set

### Interpreter

- total executed bytecodes;
- count by opcode;
- adjacent opcode-pair counts for fusion candidates;
- dispatch-loop iterations;
- frame changes observed by the callable-hoist guard.

### Calls

- ordinary `Invoke` count;
- inline-cache hit, miss, invalidation and route-head fallback;
- `Value::class` calls attributable to send guards;
- `decode_selector` calls attributable to guest execution;
- `invocation_layout_for_selector` calls;
- `InvocationLayout` constructions/clones and label elements copied;
- dispatch-world capture/clone counts;
- exact selected call activations;
- checked-return-boundary preparation;
- runtime type environment and conformance environment materialization.

### Families/callable capabilities

- exact bound Family/function activations;
- pattern/wildcard Family activations;
- candidate enumeration counts;
- selector encode/decode in Family activation;
- acquired-callable world captures/leases.

### Operators

- bilateral operator candidate probes;
- exact-left vs reflected-right selection;
- native immediate integer primitive entries;
- BigInt promotion/fallback;
- Unsupported/decline fallbacks.

### Fields/data

- `GetField` / component reads;
- data/ADT registry lookups from value classification;
- representation guard checks.

### Memory

- allocation count by `Object` variant or stable category;
- logical bytes allocated by category;
- peak live guest objects/bytes;
- GC cycle count;
- roots/edges traced;
- objects/bytes swept;
- GC wall duration distribution;
- object kinds surviving/reclaimed where cheap enough to collect.

### Safepoints/control

- `check_execution_control` calls and slow entries;
- `service_gc_safepoint` calls;
- reactor ingress channel probes;
- OS readiness polls;
- GC pending branches taken.

## Benchmark protocol

Produce a **same-source** release baseline. Hold fixed:

- host commit;
- Ecom artifact bytes;
- dependency artifacts;
- Universe artifact;
- benchmark registration/Test ID;
- release features;
- CPU governor/power state as far as practical.

Do not run Cargo compilation concurrently.

Use at least three warmups and five measured iterations. Report median and range; the existing averages may be retained only as provisional historical evidence.

Also produce a normal release build without instrumentation to measure observer overhead.

## Derived per-unit report

For each registration report counters both total and normalized:

```text
bytecodes / order
ordinary sends / order
IC hit rate
selector decodes / order
layout builds / order
operator probes / order
frame pushes / order
Money/Data allocations / order
allocated bytes / order
GC ns / order
safepoint polls / bytecode
```

For fiscal normalize per `Rate.apply`.

## Decision gates

RTO-001 is not complete until it can answer:

1. What percentage/order of runtime is plausibly dispatch preparation versus interpreter loop versus arithmetic versus allocation/GC?
2. Does pricing actually allocate approximately three `Money` objects per iteration?
3. Are ordinary call sites predominantly monomorphic and cache-hit?
4. How many selector/layout reconstructions occur on cache-hit calls?
5. How many bilateral operator probes occur inside one fiscal application?
6. Is GC time significant enough to prioritize RTO-011?
7. Are per-opcode reactor/control checks visible enough to prioritize RTO-008 before representation work?

## Acceptance

- Counters are deterministic for a deterministic benchmark modulo GC timing.
- Instrumented and uninstrumented runs return identical benchmark results.
- Observer overhead is measured.
- No benchmark timer includes compilation or metric rendering.
- A report updates the RTO ticket ranking with confirmed/falsified hypotheses.
