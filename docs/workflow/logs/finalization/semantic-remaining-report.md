# Semantic integration failure follow-up

## Result

The [case ledger](semantic-remaining-ledger.tsv) accounts for all 161 historical
failures. The combined focused results are **112 passed, 46 failed and 3
retired**. The 112 includes the 82 cases that passed in the earlier
[correction pass](semantic-fixture-corrections.md). The ledger identifies the
current test, observed failure, disposition and next investigation for each row.

The 46 failures include 22 semantic candidates, 13 unresolved cases, 6 possible
oracle mismatches, 2 catalog discrepancies, 1 constructor producer mismatch,
1 untracked read and 1 source/image parity candidate. A candidate still needs
an owning-layer investigation. The available evidence does not establish that
all 46 are compiler defects.

## Corrections

- Analyze Universe clients using the symbolic linker and canonical import
  products. Future and structural client tests now reach their assertions.
  The same helper clears the three algebraic realization tests that previously
  stopped at unresolved Universe imports.
- Give open record-row binders their `RecordFields` constraint. The six
  historical incremental row tests and both row diagnostic tests pass.
- Mark the recursive static-evaluation fixture's data declarations `const`.
  Ordinary data has a runtime-only construction contract. Five historical
  recursive-evaluation cases pass after this change.
- Compare equality operands by parameter identity within each store. Check
  generated enum contracts and data component getter provenance against their
  published products. Count backing-name collisions separately from duplicate
  label diagnostics.
- Supply the structural classifier to the conformance matrix query. Check
  exported variant values through their exact-case type and its nominal enum
  type. Give the const product fixture a static-eligible constructor.

The three retired imported static-domain tests required ordinary data to
publish a type-only domain catalog or reject a case as a runtime value. The
current algebraic model publishes ordinary data as proper types, with
compile-time construction available through `const data`. The replacement
coverage is in the existing static callable, metadata and imported nominal
tests. The retired row numbers are 125, 127 and 128.

## Open findings

The [earlier identity analysis](semantic-remaining-failures.md) traces
row 1 to a mismatch between public `call(_)` and authored `init call(_)`
parameter identities. The test remains failing. Preserve the factory/body
distinction when correcting the producer.

Row 95 still finds an untracked declaration-signature read in
`checker/expression.rs`. The resolver itself now tracks reads, so the guard
was updated to recognize that API and to check the documented proof-predicate
probe. The remaining direct declaration read bypasses the context helper.

Row 113 reports `Tuple::Entries` in the evaluator catalog with no matching
source declaration. Row 131 reports native surface disagreements including
generic arity, declaration kind, superclass and selector type parameters.
These require decisions at the catalog or semantic authority boundary.

Row 118 shows source/image parity divergence in `math.complex`. The source
analysis blocks on imported names such as `floatCos` and `floatSinh`, while
the image publishes a satisfied return contract. The symbolic client helper
fixes the client tests, but the canonical source/image parity gate remains open.

Row 144 still reports `UnsupportedExpression` for an exact-case owned slot
read even with const getters. The static evaluator needs investigation.
The ledger retains the remaining assertions and gives a focused next check
for each. No compiler, semantic implementation, native catalog or Universe
source was changed in this follow-up.

## Verification

The integration test target compiled successfully using the handoff's serial
Cargo lock and cleared `RUSTFLAGS` and `RUSTC_WRAPPER`. The 158 extant historical
tests ran with `RUST_MIN_STACK=33554432` and two test threads. That run
returned 109 passed and 49 failed. Focused reruns cleared rows 42, 130 and
138, giving the combined result above. The three retired cases were absent
from the test listing. The final targeted probes also checked the corrected
data-component collision and associated equality tests.

A full unfiltered run was started and stopped after roughly 120 tests to
concentrate on the requested historical selection. The combined result is
focused evidence, not a completed full-suite result. The checkout contains
other ongoing changes, so the result applies to the build used for these runs.
