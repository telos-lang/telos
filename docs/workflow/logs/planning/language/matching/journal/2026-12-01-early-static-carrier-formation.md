# Early static carrier formation

Status: implemented and focused-tested for canonical session-owned evaluation.
C1 / TASK-0458 remain open.

## Implementation

- StaticEvaluator exposes declaration authority independently of conformance
  indexes via with_declarations. Existing with_conformance callers retain
  the declaration table and nested evaluators inherit it.
- Early StaticConstantDemandDriver evaluation receives hierarchy, declaration
  authority and mutable canonical TypeStore/semantic tables. It does not
  manufacture a conformance index or synthesize additional runtime
  membership certification.
- Both session computed-Record-key projection paths use an authority-aware
  evaluator (project_checked_static_key_with_authority); the public immutable
  projection entry point remains source-compatible, sharing the dependency
  validation and result-projection helper.
- Extended the full-Universe static carrier integration: a cold field
  annotation forces transitive dependencies (union construction, asTest,
  match, admits, conditional Symbol selection); another field computes
  its key directly with Int.admits; a later constant annotation computes
  a key using the same authority. Assert the actual canonical field keys
  and successful late constant reduction.

## Verification

- Previous incremental trait-rejection and recovery regression: PASS
  (/tmp/telos-c1-trait-owner-regression.log).
- cargo check -p telos-semantic: PASS
  (/tmp/telos-c1-early-carrier-check.log).
- Expanded full-Universe carrier integration: PASS, original ten reductions
  plus new field/late constant assertions
  (/tmp/telos-c1-early-carrier-integration.log).
- Existing cold and imported computed-key regressions: 2 PASS
  (/tmp/telos-c1-early-key-regressions.log).
- Existing constant annotation projection and cycle diagnostics: 2 PASS
  (/tmp/telos-c1-early-constant-key-regressions.log).
- Field-key incremental edit and exact invalidation: 1 PASS
  (/tmp/telos-c1-early-key-edit.log).

## Boundaries

Early formation still does not supply arbitrary const callable execution
programs or full conformance proof indexes. Immutable standalone projection
does not gain mutable canonical-store authority. Generic total membership
certification remains conservative. Next: portable static-callable type
values and matching, structural executable type-value reification, broader
value-position classification, and TASK-0457.
