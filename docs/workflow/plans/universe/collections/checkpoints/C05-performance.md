# C05 — Performance assistance

## Acceptance objective

Use evidence from the correct source implementation to remove the largest reusable abstraction costs while preserving semantics.

## Baseline first

Capture:

- point lookup/update/remove;
- iteration/range scan;
- build/freeze;
- tree shape counters;
- allocations;
- opcode/dispatch counts;
- wall time under `docs/perf/METHODOLOGY.md`.

Comparators:

1. source reference BTreeMap;
2. current Telos hash Map where workload comparison is meaningful;
3. Rust std BTreeMap or equivalent native reference in a controlled harness.

Do not treat #2 and #3 as the same baseline.

## Optimization experiments

Run independently where possible:

1. node capacity sweep;
2. linear vs binary/hybrid node search;
3. sealed contiguous storage;
4. generic range shift/copy;
5. stable comparison specialization;
6. bounds/property access elimination;
7. transient product scalar replacement;
8. mutable freeze transfer;
9. BTreeSet payload erasure;
10. small-map inline representation.

For each experiment:

- pre-register workload;
- retain raw samples;
- record correctness gate;
- record code/representation change;
- accept negative results;
- avoid stacking percentages from separate runs.

## Exit criteria

A documented optimized configuration exists with clear attribution of gains. Every lower-layer addition is reusable and has focused tests.

There is no requirement to “beat Rust”; the goal is to make Telos-source collections competitive enough that native collection policy is unnecessary.
