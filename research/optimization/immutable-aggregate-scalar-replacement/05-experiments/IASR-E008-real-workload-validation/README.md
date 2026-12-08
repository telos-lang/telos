# IASR-E008 — real workload validation

## Objective

Validate IASR decisions on existing Telos code after the micro experiments establish mechanism correctness.

Primary workload: examples/ecom.

## Workload A — reporting.summarize

This is the cleaner mutable-product/inlining workload:
- mutable gross: Money;
- mutable refunded: Money;
- direct gross.plus(...) and refunded.plus(...) calls;
- loop + conditional match;
- final SalesSummary materialization.

It primarily exercises T0145 + T0022/T0026 + final materialization, without the deliberate first-class bound apply family used by priceBatch.

## Workload B — stress.priceBatch

This adds a first-class callable boundary:
- DiscountPolicy(1000, Money(0));
- let apply = &policy.apply(_);
- mutable total = Money(0);
- loop input Money construction;
- discount result Money;
- total.plus result Money.

Source-derived Money construction count on the written positive-input path:

    3*N + 2

so:
- N=10,000 -> 30,002 semantic Money constructions;
- N=100,000 -> 300,002 semantic Money constructions.

This is not a measured allocation count.

## Required phases

1. correctness containment C0-C4;
2. attribution build, no timing claims;
3. timing build with high-cardinality attribution disabled;
4. enabled/disabled product optimization comparison;
5. later per-ticket comparisons after T0145/T0026/etc are independently authorized.

## Structural metrics

At minimum collect:
- Money construction sites/executions;
- Money DataObject allocations;
- ProductWords secondary allocations where relevant;
- materialization sites by Return/CallReceiver/CallArgument/etc;
- mutable leaf commits;
- call/frame counts;
- bound callable/family invocations;
- GC;
- peak/total scratch operations.

## Interpretation

If summarize remains dominated by direct Money call boundaries after T0145, prioritize exact inline/T0026.

If priceBatch retains additional materialization specifically at apply, investigate callable devirtualization before T0031.

If residual exact non-inline product calls remain hot after both waves, then profile T0031.

## Status

DESIGNED / NOT RUN.
