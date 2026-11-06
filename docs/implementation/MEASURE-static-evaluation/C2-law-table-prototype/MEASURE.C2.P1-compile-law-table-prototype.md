---
id: MEASURE.C2.P1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# MEASURE.C2.P1: compile the law-table prototype

## Objective

Make the current `packages/measure/prototypes/law-table` package and its
canonical and phantom representation models pass semantic package checking
and compilation. Preserve the prototype's generated, data-driven law table.

## Fixed decisions

- Static loop checking and evaluation continue to use the published
  `StaticIterationLaneResolution` products.
- Tuple indexing preserves exact tuple identity, index rules, and element
  types; invalid indices remain errors.
- Open static type-function applications retain their declaration identity,
  checked arguments, and `Type` result domain in a dedicated canonical form.
  Do not broaden `TypeData::Applied`. They stay symbolic until the arguments
  and required branch facts make reduction valid.
- Generic signatures and `where` constraints consume the same canonical
  application semantics. No inference-local variable is published.
- Existing Measure laws and runtime dimension checks remain the semantic
  authority.

## Verify first

- The `main` worktree has unrelated changes; edit only this integration
  worktree and preserve those files.
- `artifacts/universe.telosc` is the existing artifact with SHA-256
  `0b5600383dba69963f2756d2387d23e196657b33fe658cb6b6699ecfcc34150c`.
  Do not refresh or replace it as part of this plan.
- `./target/debug/archon` is the working local tool in this checkout.
- A source-bootstrap build previously stopped in Universe before Measure; do
  not attribute that failure to this plan without a focused repro.

## Tasks

### T1 — type-valued static tuple iteration

Connect closed ordered products of types to the existing static loop binding
and type-form checker. Preserve exact per-row values through checking and
evaluation, including nested tuple types in `StandardLaws`.

**Gate G1:** semantic coverage accepts a closed tuple-of-tuples loop and
rejects an invalid type-level index. Open iteration remains symbolic or reports
the existing finite-iteration limitation; it must not invent an item.

### T2 — tuple type-level indexing

Route `law[i]` through the existing Tuple `At<I>` normalization and retain the
selected canonical element type for `Equivalent` proof predicates and static
type returns.

**Gate G2:** focused cases cover a valid literal index, an out-of-range index,
and use of the selected element in both a type return and an `Equivalent`
condition.

### T3 — generic signatures over static type functions

Publish a stable symbolic application for a Type-returning static definition
when generic arguments are open. Carry that application through callable
results and `where` constraints, and specialize through the existing static
definition evaluator when its arguments become concrete. Preserve dependency
tracking and canonical identity. Use separate scoped and canonical
static-application forms rather than broadening ordinary type-constructor
`Applied` nodes.

**Gate G3:** focused cases cover a generic result annotation, a generic
constraint, concrete reduction, and identity across an open-to-exact
specialization. Include the `Product<K, R>` and `Quotient<K, R>` forms used by
the package.

### T4 — class-side canonical lookup

Resolve `Product<K, R>.canonical` and `Quotient<K, R>.canonical` in the
canonical representation model after T3. Keep the call static and preserve
assumed conformance evidence until specialization.

**Gate G4:** check both canonical and phantom representation modules, including
their generic operators.

### T5 — package acceptance

Run focused package checks for the law-table package and the P10 provider and
consumer manifests. Repair a P5 throw-path diagnostic only if it blocks these
acceptance targets. Do not add Dimension const validation (P7) or widen the
static-evaluation budget (P9) in this plan.

**Gate G5:** Archon check and build pass for the package and provider/consumer
probes, and the catalog verifier still reports the current complete law set.

## Focused verification

Add semantic regressions at the owning semantic layer. Run the exact affected
semantic tests, then the package check/build and P10 checks. Run Cargo commands
serially. Do not run workspace-wide tests or refresh the Universe artifact for
this plan.

## Completion records

On completion, update MEASURE.C2.CHECKPOINT.md, then create
`MEASURE.C2.P1-walkthrough.md` and `MEASURE.C2.P1-handoff.md`. Report any
artifact/bootstrap failures separately from prototype acceptance.
