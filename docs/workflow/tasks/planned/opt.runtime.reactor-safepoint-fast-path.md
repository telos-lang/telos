---
ticket_code: T0027
---

# opt.runtime.reactor-safepoint-fast-path — Make reactor ingress event/cadence-driven without weakening control or GC semantics

State: **PLANNED / NOT AUTHORIZED**  
Rank: **19 of 26**  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High global**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Separate reactor ingress from exact execution-control and GC legality, using producer pending signals and bounded polling cadence to avoid slow work on ordinary compute opcodes.

## Problem

Per-opcode reactor service can impose fixed overhead in pure compute even with no pending external work.

## Dependencies

Independent of Data; coordinate with interpreter-loop changes.

## Planned implementation slices

1. Measure worker/channel/OS polling cost.
2. Add a producer-set pending signal consumed by the VM.
3. Introduce bounded nonblocking poll cadence only where registrations/timers require it.
4. Preserve cancellation, step limits, deadlines, and GC safepoint legality initially.
5. Add compute-throughput and ingress-latency acceptance tests.

## Acceptance evidence

- Pure compute performs zero reactor OS polls/channel probes per opcode.
- Ingress latency stays within explicit cadence.
- Control/GC semantics are unchanged.
- The design does not claim safepoints can simply move to loops/calls.

## Start gate

Can proceed independently once shared interpreter-loop edits settle.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
