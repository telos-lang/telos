# Runtime optimization priority model

## Rule

Rank from measured frequency × removable work × dependency value, discounted by semantic/implementation risk.

opt.runtime.ecom-attribution may change every ranking below.

## Current source-grounded ranking

| Rank | Ticket | Leverage / confidence | Risk | Current rationale |
|---:|---|---|---|---|
| 1 | opt.runtime.ecom-attribution | foundational / confirmed need | low | every later decision needs structural attribution |
| 2 | opt.call.predecoded-call-sites | very high / source-confirmed | medium | selector/layout/boundary work precedes warm IC; sparse sites also remove dense IC memory |
| 3 | opt.runtime.numeric-operator-specialization / RIF first numeric slice | very high for fiscal / frequency unmeasured | high | exact single-candidate operations can replace lookup/activation with one guarded intrinsic dispatch |
| 4 | opt.call.bound-exact-call-fast-path | very high for pricing if Ecom uses exact live Family | high | one acquired callable executes 10k/100k times |
| 5 | opt.data.component-field-access-specialization | high if component reads dominate | low-medium first slice | direct bytecode exists, but source shows duplicate descriptor work |
| 6 | opt.call.statically-selected-direct-invoke | high strategic leverage | high | exact trait-selected Callable projection already exists |
| 7 | opt.runtime.safepoint-polling-fast-path | potentially whole-loop / source-confirmed | high concurrency risk | reactor channel/OS ingress is polled at opcode safepoints |
| 8 | opt.bytecode.interpreter-frame-registerization | possible whole-loop / compiler may already optimize | low first slice | whole CallFrame source copy exists; assembly decides |
| 9 | opt.runtime.dispatch-key-inline-cache-guard | medium/enabling | high representation reach | class derivation remains on keyed warm-send path, but live SPEC field requires design correction |
| 10 | opt.heap.ecom-allocation-gc-pressure | evidence dependent | medium attribution / high collector | host Data Vec temporaries and guest Data pressure are concrete candidates |
| 11 | opt.data.compact-immutable-values residual compact Data | residual only | very high | LANG005 virtualization is already complete; compact tag is justified only by remaining materialization |
| 12 | opt.runtime.interpreter-tiering-and-jit-readiness | highest ultimate ceiling / deferred | very high | native tier is premature until Tier-1 metadata/guards stabilize |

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

Therefore opt.data.compact-immutable-values no longer occupies a high implementation rank merely to build scalar replacement.

### opt.call.predecoded-call-sites gained memory leverage

The preferred design moves the monomorphic IC out of the dense per-instruction `Chunk::caches` array and into a sparse per-invoke record.

It therefore attacks both:

- repeated call-shape work;
- code-side memory paid by every non-invoke instruction.

### opt.runtime.safepoint-polling-fast-path moves ahead of aggressive IP registerization

The reactor currently probes channel/OS ingress from every legal safepoint.

opt.bytecode.interpreter-frame-registerization's risky local-IP stage becomes easier only after slow safepoint service is conditional.

The safe opt.bytecode.interpreter-frame-registerization Stage A full-frame-copy removal can still be tried independently.

### opt.runtime.dispatch-key-inline-cache-guard remains after opt.call.predecoded-call-sites

DispatchKey is valid, but its old bit-layout plan is stale and opt.call.predecoded-call-sites removes larger work first.

After opt.call.predecoded-call-sites, remeasure whether receiver class derivation is still worth a broad Value-construction migration.

## Recommended first campaign

```text
opt.runtime.ecom-attribution
 -> opt.call.predecoded-call-sites (slice A) sparse invoke sites
 -> opt.call.predecoded-call-sites (slice B) prepared shape
 -> opt.runtime.numeric-operator-specialization / RIF one exact numeric intrinsic
 -> opt.call.bound-exact-call-fast-path Ecom exact-Family trace/cache
 -> opt.data.component-field-access-specialization (slice A) one-pass Data projection
 -> opt.call.statically-selected-direct-invoke one trait-selected Callable
 -> full reprofile
```

Then choose opt.runtime.safepoint-polling-fast-path, opt.bytecode.interpreter-frame-registerization, opt.runtime.dispatch-key-inline-cache-guard or allocation work from evidence.

## Re-ranking trigger

After any patch that materially changes:

- bytecodes/iteration;
- sends/iteration;
- activations/iteration;
- Data allocations/iteration;
- reactor probes/iteration;

rerun the structural baseline.

Do not follow this ranking as a fixed waterfall.
