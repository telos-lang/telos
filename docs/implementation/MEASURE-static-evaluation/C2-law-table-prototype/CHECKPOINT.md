---
id: MEASURE.C2
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# Compile the Measure law-table prototype

The checkpoint objective is to compile the existing data-driven law-table
prototype and its canonical and phantom representation models on the
proof-refinement Measure integration branch.

The checkpoint owns tuple-type iteration and indexing in static definitions,
open applications of Type-returning static definitions in generic signatures,
and the compiler support needed by the prototype's class-side canonical
lookups. It does not change production Measure laws, proof-witness policy,
dimension validation, or the static-evaluation budget design.

The user approved the compiler-support route on 2026-11-03, with the existing
data-driven law-table design retained.

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| MEASURE.C2.P1 | Static tuple iteration/indexing, open type-function signatures, and prototype acceptance | IN_PROGRESS | PARTIAL | UNVERIFIED | Active |

## Established constraints

- Reuse the checker-owned static iteration products and canonical tuple
  projections. Do not create a second loop evaluator.
- Preserve each exact table row during static evaluation; never bind a loop
  variable to the first row as a stand-in for the table.
- Any symbolic type-function application must retain the canonical static
  definition identity, arguments, Type result domain, and semantic
  dependencies. It must reduce only when specialization supplies sufficient
  facts.
- Static type-function applications use a distinct canonical representation;
  they are not nominal applications and must not broaden the meaning of
  `TypeData::Applied`.
- Preserve existing production `ProductKind` and `QuotientKind` semantics and
  runtime dimension checks.

## Architecture decision

**INC-06 — open static type applications.** The architecture review compared a
dedicated static-application node, a generalized `Applied` node, and a
closed-arguments-only restriction. Use a dedicated scoped/canonical form for
Type-returning static definitions. Generic signatures and constraints need to
retain open `Product<K, R>` applications; `Applied` currently names a
type-constructor origin and should keep that contract. The new form must retain
the declaration identity and arguments through substitution, normalization,
dependency tracking, and specialization. Artifact support is part of the gate
only where the package/provider acceptance tests exercise it.

## Verification state

The plan remains `IN_PROGRESS / PARTIAL / UNVERIFIED`. Its working diff
contains a dedicated static-application form and class-side lookup work. The
following results are focused evidence, not acceptance of the full plan:

- The earlier `static_type_tuple_iteration` run selected and passed both
  per-row indexing/equivalence and invalid-index cases.
- On 2026-11-04, `RUSTFLAGS='' cargo test -p telos-semantic --test semantic
  static_type_application -- --nocapture` selected and passed five tests.
  These cover a symbolic receiver and assumed class-side evidence, concrete
  specialization, a computed constant guard, an imported constant and type
  function, and one same-type constant change compared with cold analysis.
- The catalog verifier passed: 27 rows and 106 directed conformances match,
  with matching dimensions and its negative checks. It now discovers the
  consolidated `kinds.telos` module and the current associated-type-only laws.
- The focused parser test for `Self.` class-side declarations and rejection of
  `@class` passed. A maintained-source audit found no positive uses of that
  retired declaration marker; historical and negative examples remain.
- A fresh Archon package check using `--toolchain .` and the pinned Universe
  artifact failed with nine unreduced concrete `Product`/`Quotient` binding
  mismatches and two generic-inference conflicts. The prior loop-name and
  class-side lookup diagnostics did not appear in that run.

The package failure is downstream of `validation.standardKeysValid`, whose
static outcome is `Invalid(UnsupportedExpression)` and whose value is absent.
`nested_static_tuple_iteration_compares_indices_and_rows` now checks both
source and canonical execution: source execution reduces, while direct
canonical execution fails with `Invalid(UnsupportedExpression)`. The separate
27-row `nested_static_tuple_iteration_scales_past_single_digit_indices` test
fails on the source fallback with `UnsupportedOperation` at `i < j`; its
checked expression was observed as dynamic without a callable. Both tests are
intentionally left failing as discriminators. They do not prove the complete
package root cause by themselves.

In the canonical path, lowering currently emits exact static loop-index terms
as `OperationalNode::TypeForm`; evaluation produces a kinded result, whereas
the binary comparison consumes value-stack operands. This mismatch is a
concrete suspect for canonical validation. The dynamic 27-row comparison is
a separate unresolved checker/fallback concern. Do not authorize operators
from syntax alone or weaken the evidence and identity invariants.

The earlier C1 production Measure runtime acceptance is separate evidence;
the current source-denied runtime acceptance test and P10 package gates were
not run in this continuation. The local artifact was not refreshed.

## Continuation decision

The expression checker now retains a checked value-domain application's
signature type during ordinary module checking even when there is no
static-body owner. It does not fabricate an application ID or denotation;
static-body applications still retain their checked evaluator row. The scoped
constant-change regression passed, but it does not certify all transitive
constant dependency or incremental invalidation cases.

Continue with the two failing nested-loop regressions. Establish canonical
value versus kinded-term handling and exact operator authority before changing
lowering or fallback execution; preserve source/canonical parity and
incremental dependencies. Then rebuild Archon and rerun the pinned package
check. Run the plan's package/build and P10 gates only after the focused
blockers are resolved. Create the P1 walkthrough and handoff on plan
completion, not at this partial stop.
