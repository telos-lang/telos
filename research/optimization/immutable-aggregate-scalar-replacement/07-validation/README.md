# IASR validation

Validation is split into semantic equivalence, structural differential testing, regressions, compiler overhead and final acceptance.

The current research checkpoint has no production IASR implementation authorization and no runtime qualification for E001-E013.

## Order

1. contain source-confirmed correctness defects;
2. run focused enabled/disabled semantic differentials;
3. verify static bytecode/plan structure;
4. verify runtime structural counters;
5. verify GC/capture/deopt controls;
6. measure compiler overhead;
7. measure runtime separately;
8. qualify real workloads.

A timing improvement never compensates for semantic divergence.
