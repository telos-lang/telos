# Runtime optimization priority model

## Rule

Rank from measured frequency × removable work × dependency value, discounted by semantic/implementation risk.

RTO-001 may change every ranking below.

## Current source-grounded ranking

| Rank | Ticket | Leverage / confidence | Risk | Current rationale |
|---:|---|---|---|---|
| 1 | RTO-001 | foundational / confirmed need | low | every later decision needs structural attribution |
| 2 | RTO-002 | very high / source-confirmed | medium | selector/layout/boundary work precedes warm IC; sparse sites also remove dense IC memory |
| 3 | RTO-003 / RIF first numeric slice | very high for fiscal / frequency unmeasured | high | exact single-candidate operations can replace lookup/activation with one guarded intrinsic dispatch |
| 4 | RTO-005 | very high for pricing if Ecom uses exact live Family | high | one acquired callable executes 10k/100k times |
| 5 | RTO-006 | high if component reads dominate | low-medium first slice | direct bytecode exists, but source shows duplicate descriptor work |
| 6 | RTO-004 | high strategic leverage | high | exact trait-selected Callable projection already exists |
| 7 | RTO-008 | potentially whole-loop / source-confirmed | high concurrency risk | reactor channel/OS ingress is polled at opcode safepoints |
| 8 | RTO-007 | possible whole-loop / compiler may already optimize | low first slice | whole CallFrame source copy exists; assembly decides |
| 9 | RTO-010 | medium/enabling | high representation reach | class derivation remains on keyed warm-send path, but live SPEC field requires design correction |
| 10 | RTO-011 | evidence dependent | medium attribution / high collector | host Data Vec temporaries and guest Data pressure are concrete candidates |
| 11 | RTO-009 residual compact Data | residual only | very high | LANG005 virtualization is already complete; compact tag is justified only by remaining materialization |
| 12 | RTO-012 | highest ultimate ceiling / deferred | very high | native tier is premature until Tier-1 metadata/guards stabilize |

## Corrections versus the initial ranking

### LANG005 is not an implementation dependency anymore

Product scalar replacement/allocation sinking is already complete and production-enabled.

The optimization question is now:

```text
why did a hot Ecom Data construction materialize?
```

not:

```text
can Telos scalar-replace Data?
```

Therefore RTO-009 no longer occupies a high implementation rank merely to build scalar replacement.

### RTO-002 gained memory leverage

The preferred design moves the monomorphic IC out of the dense per-instruction `Chunk::caches` array and into a sparse per-invoke record.

It therefore attacks both:

- repeated call-shape work;
- code-side memory paid by every non-invoke instruction.

### RTO-008 moves ahead of aggressive IP registerization

The reactor currently probes channel/OS ingress from every legal safepoint.

RTO-007's risky local-IP stage becomes easier only after slow safepoint service is conditional.

The safe RTO-007 Stage A full-frame-copy removal can still be tried independently.

### RTO-010 remains after RTO-002

DispatchKey is valid, but its old bit-layout plan is stale and RTO-002 removes larger work first.

After RTO-002, remeasure whether receiver class derivation is still worth a broad Value-construction migration.

## Recommended first campaign

```text
RTO-001
 -> RTO-002A sparse invoke sites
 -> RTO-002B prepared shape
 -> RTO-003 / RIF one exact numeric intrinsic
 -> RTO-005 Ecom exact-Family trace/cache
 -> RTO-006A one-pass Data projection
 -> RTO-004 one trait-selected Callable
 -> full reprofile
```

Then choose RTO-008, RTO-007, RTO-010 or allocation work from evidence.

## Re-ranking trigger

After any patch that materially changes:

- bytecodes/iteration;
- sends/iteration;
- activations/iteration;
- Data allocations/iteration;
- reactor probes/iteration;

rerun the structural baseline.

Do not follow this ranking as a fixed waterfall.
