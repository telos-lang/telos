# Kind-aware static conditional results

Status: implemented / focused-tested for checked static definition result
and return positions. C1 and TASK-0458 remain open.

## Implementation

- TypedExpression has a checker-local joined_static_kind fact. This is not
  an exact denotation, a runtime value, or a synthesized union of branch terms.
- In static kinded-definition checking, joins retain a kind when every
  reachable normal branch has the same checked result kind. Abrupt
  branches contribute no normal result. Ordinary proper-value expectations
  and runtime checking are not changed by this fact.
- Common static_result_kind helper checks exact forms/terms, static
  application result domains and joined result kinds. Implicit and explicit
  returns use the same helper. One-armed if clears the joined kind.
- Existing canonical position-sensitive If lowering selects the actual
  branch term; no new artifact schema or operational instruction.
- Extended source-denied descriptor fixture with distinct implicit and
  nested explicit conditional results. Verified Bool/String specializations.
- Added negative regression for mixed ordinary value/type branches,
  missing alternative, mixed explicit return, and accepted abrupt branch.

## Evidence

- Expanded portable descriptor package chain: 1 PASS
  (/tmp/telos-c1-kinded-join.log).
- Existing static-definition body suite: 15 PASS
  (/tmp/telos-c1-kinded-join-regressions.log).
- New result-category regression: 1 PASS
  (/tmp/telos-c1-kinded-join-negative.log).
- Existing branch-local proof escape regression: 1 PASS
  (/tmp/telos-c1-kinded-join-proof-escape.log).
- git diff --check PASS; 17 staged entries preserved.

## Boundaries

The result-kind fact is checker-local, not a durable general computed
kinded-expression denotation. Does not establish general kinded argument
formation, arbitrary static application arguments, or pattern-match joins.
Higher-kinded cases, source-only evaluator fallbacks, scope-specific
reachability and fresh full-Universe generation need separate coverage.
Next major tasks: portable static-definition pattern ownership and matching;
general computed static applications and TASK-0457.
