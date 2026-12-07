# Ecom runtime benchmark baseline

## Purpose

This document records the provisional evidence that created the runtime-opt plan and derives the workload-specific hypotheses the tickets must test.

## Reported measurements

The supplied benchmark lane ran three registrations through release Archon with three warmups and five measured iterations:

| Registration | Body | Release average |
|---|---|---:|
| `pricingEnterpriseBatch` | `priceBatch(10_000)` | 292.564 ms |
| `pricingStressBatch` | `priceBatch(100_000)` | 3.134 s |
| `signedFiscalRoundingBatch` | 10,000 `Rate.apply` calls | 177.750 ms |

The benchmark timer starts after selection, incremental build/cache validation, artifact loading and VM setup. It includes the VM call/dispatch and complete benchmark function body.

## Derived throughput

`pricingEnterpriseBatch`:

```text
10,000 / 0.292564 s = ~34,181 orders/s
~29.256 µs/order
```

`pricingStressBatch`:

```text
100,000 / 3.134 s = ~31,908 orders/s
~31.340 µs/order
```

`signedFiscalRoundingBatch`:

```text
10,000 / 0.177750 s = ~56,259 applications/s
~17.775 µs/application
```

The 100k pricing run takes about 10.71x as long as the 10k run for 10x the work. This is compatible with approximately linear steady-state execution plus modest allocation/GC/cache pressure. It is not an asymptotic proof.

## Workload anatomy

### Pricing

`priceBatch` creates one `DiscountPolicy`, binds `&policy.apply(_)` once, then loops. A representative iteration performs:

```telos
total = total.plus(apply(Money(1000 + index % 10 * 10)))
```

The hot path therefore includes:

- immediate integer modulo/multiply/add;
- `Money` construction;
- exact/bound callable invocation;
- `DiscountPolicy.apply` method entry;
- multiple `Money.minorUnits` reads;
- comparisons and integer arithmetic;
- another `Money` construction;
- `Money.plus` invocation;
- final `Money` construction for the accumulator;
- loop comparison/increment.

Under the current general data representation this is plausibly at least three payload-bearing `Money` materializations per iteration. opt.runtime.ecom-attribution must count the actual object kinds/allocations rather than relying on this estimate.

### Fiscal

The fiscal loop repeatedly executes:

```telos
total = total + rate.apply(i, rounding: Rounding::HalfEven)
```

`Rate.apply` performs integer multiply, sign comparison, conditional negation, floor division, remainder, additional multiply/compare/equality tests, a `match` over `Rounding`, and integer addition.

This workload has much less domain-object churn than pricing. Its high per-application cost therefore argues that operator/call/frame/interpreter overhead is independently material.

## What the debug/release gap does and does not mean

The reported debug averages were 10–20x slower, but the comparison is uncontrolled:

- debug host revision differed from release host revision;
- the debug stress case initially timed out;
- concurrent Rust test compilation was visible during debug execution.

Therefore do not infer a specific Rust-profile speedup.

If a same-revision comparison reproduces a large gap, the correct interpretation is that hot VM execution still relies heavily on Rust abstractions whose cost is reduced by inlining, branch simplification, bounds-check elimination and allocation optimization in release mode. It does not mean Telos itself has an additional equal-sized optimization available.

## Initial hypotheses, in priority order

1. **Call-site structure is reconstructed too often.** `invoke_at` and related helpers decode selectors and derive invocation layouts at runtime.
2. **Immediate arithmetic uses too much generic operator machinery.** Fiscal should be the discriminator.
3. **Known selected calls re-enter general dispatch.** Static evidence should permit direct activation under guards.
4. **Bound exact invocation remains too generic.** Pricing binds once and calls repeatedly.
5. **Method-entry/frame cost is material.** Previous runtime profiles already showed call machinery after dispatch lookup was improved.
6. **Field/component access has a general object/registry tax.**
7. **Per-opcode polling contributes a whole-loop floor.**
8. **Pricing allocates many small immutable domain objects.**
9. **Warm IC guards still pay `Value::class(vm)`.**
10. **GC pressure explains part, but not all, of pricing slowdown.**

opt.runtime.ecom-attribution is responsible for promoting, reordering or falsifying these hypotheses.

## Required controlled rerun

Before any speedup percentage is published:

- build debug and release hosts from the same commit;
- use one byte-identical Ecom artifact, dependencies and Universe;
- avoid overlapping Rust compilation;
- record executable hashes and feature flags;
- keep warmups outside timing;
- collect at least five successful release samples;
- record median, range and per-registration counters;
- keep compile/semantic/build duration in a separate record.


## Concrete source operations behind the benchmarks

The benchmark interpretation is grounded in the Ecom source rather than treating the registrations as opaque loops.

### `priceBatch`

The hot expression:

```telos
total = total.plus(apply(Money(1000 + index % 10 * 10)))
```

contains at least the following semantic operations:

1. read loop local `index`;
2. remainder;
3. multiply;
4. add;
5. construct `Money`;
6. call an acquired/bound `DiscountPolicy.apply`;
7. read policy/data components;
8. compare amount/minimum and basis-point bounds;
9. multiply and floor-divide;
10. construct discounted `Money`;
11. invoke `Money.plus`;
12. read two `minorUnits` components;
13. integer add;
14. construct accumulator `Money`;
15. assign local;
16. increment loop index and branch.

The benchmark therefore deliberately composes many language features. It should not be used to infer that any one of them dominates without counters.

### `signedFiscalRoundingBatch`

The hot call:

```telos
rate.apply(i, rounding: Rounding::HalfEven)
```

performs a denser sequence of integer operations and branches with less guest object creation.

This makes it a useful control. If a change targets allocation/GC and fiscal moves by the same amount, the result is probably coming from a shared call/interpreter side effect rather than allocation.

## Working hypotheses by expected discriminator

| Hypothesis | Pricing | Fiscal | Best proof |
|---|---:|---:|---|
| selector/layout reconstruction | high | medium | opt.runtime.ecom-attribution decode/layout counts |
| exact bound callable overhead | high | low | Family activation counters |
| generic bilateral arithmetic | medium | very high | bilateral/native counters |
| component access | high | high | component descriptor counters |
| frame/activation | high | high | frame pushes + profiler |
| safepoint polling | proportional to bytecodes | proportional to bytecodes | poll counters |
| small immutable data allocation | very high | low | object category counts |
| GC | possibly high at stress size | low | GC time/cycles |
| DispatchKey class derivation | send-dependent | send-dependent | cache-hit class count |

## Controlled baseline matrix

The first opt.runtime.ecom-attribution evidence batch should include:

| Build | Revision | Instrumentation | Purpose |
|---|---|---|---|
| release | one pinned revision | off | throughput baseline |
| release | same revision | on | counters/profile |
| debug | same revision | off | correctness/developer comparison only |

For each release build:

- same toolchain;
- same Ecom artifact bytes;
- same Universe/dependency bytes;
- same benchmark IDs;
- no concurrent Rust build;
- same machine/power mode;
- same warmup protocol.

The debug lane may demonstrate optimizer sensitivity but is not part of the performance acceptance ratio.

## Scaling extensions

After the first controlled baseline, add input sizes around the existing points when easy to expose without changing benchmark semantics:

```text
pricing: 1k, 10k, 100k, optionally 1M
fiscal: 1k, 10k, 100k
```

The purpose is to estimate:

- fixed benchmark-call overhead;
- steady per-iteration cost;
- GC threshold steps;
- cache warmup effects.

Do not add sizes by editing the canonical benchmark bodies if the testkit can parameterize or add separate registrations. Preserve the original 10k/100k registrations for continuity.

## Profile interpretation discipline

Sampling profiles should be interpreted alongside counters.

Examples:

- `invoke_at` high samples + high selector-decode count -> opt.call.predecoded-call-sites strengthened;
- `invoke_at` high samples + zero decode/layout after opt.call.predecoded-call-sites -> inspect class/world/activation;
- `Heap::collect` high samples + many short-lived Money objects -> opt.data.compact-immutable-values/opt.heap.ecom-allocation-gc-pressure;
- `number_add` low samples but bilateral machinery high -> opt.runtime.numeric-operator-specialization;
- `run_until_inner` branch/control high with low call overhead -> opt.bytecode.interpreter-frame-registerization/opt.runtime.safepoint-polling-fast-path.

A profile label alone is not a root cause; source trace and counters determine the mechanism.

## Baseline preservation

Never overwrite this provisional evidence with later results. Add dated evidence under the plan or parent optimization logs and update status with the new authoritative baseline.

This preserves the history of why the optimization program was prioritized while preventing stale numbers from being mistaken for current performance.
