# C1 continuation — static carrier admission and checked type values (2026-12-01)

## Recovered baseline

The live `feat/const-data` checkout already contains compiler-owned runtime carrier
lowering, V37 semantic and V22 executable transport, runtime-selected pattern
work, and initial const-native evaluation/materialization. This continuation
does not claim those pre-existing changes as its own. Recovered earlier
32/32 semantic and 2/2 source-denied results; affected-crate check passed.

## Implemented

- Static `asTest` now separates an unsupported closed target (canonical
  `Option.None`) from unresolved denotation, cancellation, exhausted budget,
  and internal failure. `admits` and `narrow` preserve non-Boolean membership
  outcomes rather than collapsing them to invalid operands.
- `StaticTestability` uses the enclosing query budget and cancellation token,
  tracks completed type nodes, and reports depth exhaustion distinctly.
  Exact targets consult the type store's paired static-value arena rather than
  the unrelated evaluator value arena. The admitted fragment is not expanded.
- Checked source type-form values now enter the ordinary value operand stack
  instead of requiring a kinded root result. Bare checked type names without
  a lexical binding read use their canonical denotation; existing kinded root
  result and member-projection paths are preserved.
- Repaired the combined source-denied regression harness: package dependency
  names rather than a nonexistent manifest field, and valid inheritance
  syntax. Changed the full-Universe const-native fixture to the explicit
  synthetic-module overlay pattern used by canonical-image integration tests.
  No behavioral assertions were removed.

## Verification

- Baseline affected-crate check: passed.
- `static_testability_uses_paired_exact_values_and_shared_budget`: passed
  twice, including after the checked type-value evaluator change. Checks
  exact value identity, shared step budget, depth budget, and cancellation.
- Initial full-Universe const-native regression failed with
  `Blocked(SuppressedDependency)` at workspace publication.
- Initial combined source-denied regression compiled after harness repair,
  then failed in provider compilation on five unsupported static initializer
  expressions (`MIXED_SUB`, `MIXED_TEST_OPT`, `DYNAMIC_BOX_SUB`,
  `DYNAMIC_BOX_OPT`, `INT_TYPE`). These failures motivated the checked
  type-value evaluator change.
- Final full-Universe rerun still failed at publication with
  `Blocked(SuppressedDependency)` (90.37s); explicit module overlay did not
  resolve the failure.
- Final source-denied rerun progressed to artifact admission and failed with
  `MIXED_SUB: Invalid(UnsupportedOperation(...))` (4.50s). The value-level
  `Int | String` operation needs checked const-native type-union authority
  and normalization; do not substitute an AST-spelling-only special case.
  The earlier unsupported-expression failures are not evidence of a passing
  provider build.
- Final static membership unit suite: 17/17 passed. Terminal-outcome
  suite: 3/3 passed (includes the new admission regression).
- Scoped `git diff --check` passed; all 17 original staged entries preserved.

## Boundaries

Static const-native behavior and source-denied transport are not yet certified.
Static artifact import currently checks the carrier's proper kind, but needs
canonical semantic total-target evidence validation before an imported
`TestCarrier` can be trusted as a membership witness. Runtime recertification
does not by itself establish semantic import soundness. Const callable
operational lowering of first-class type forms also remains separate work.
Behavioral/applied/generic admission, static runtime-selected patterns,
static-definition operational match portability, TASK-0457, and broader
workspace/package certification remain open.

No staged changes or commits introduced. The tracked Universe artifact was
not regenerated; an isolated temporary Universe artifact was used for tests.
