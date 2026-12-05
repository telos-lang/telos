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

Under the current general data representation this is plausibly at least three payload-bearing `Money` materializations per iteration. RTO-001 must count the actual object kinds/allocations rather than relying on this estimate.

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

RTO-001 is responsible for promoting, reordering or falsifying these hypotheses.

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
