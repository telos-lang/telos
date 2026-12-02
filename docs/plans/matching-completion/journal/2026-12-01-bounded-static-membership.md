# 2026-12-01 — Bounded static membership and nominal getter authority (H13)

## Status

Implemented and focused tested. H13 terminal propagation advanced; C1 remains
open. No change to the V36 wire format.

## Implementation

- StaticMembership distinguishes proven membership and refutation from
  Unknown, Blocked(reason), Dynamic(obligation), Cancelled,
  BudgetExceeded(report), and InternalFailure(message). A blocked budget
  report is preserved as BudgetExceeded. Internal failures become a distinct
  StaticEvalError::MembershipInternalFailure with a dedicated fingerprint tag.
- static_value_in_type_bounded consumes the caller's QueryBudget and
  CancellationToken; target traversal charges steps and deduplicates visited
  type identities. Source expression, operational membership, and type-pattern
  execution use this entry point through checked_static_membership. The public
  convenience wrapper retains a fresh default context for standalone callers.
- Union membership treats alternatives as a disjunction, not an all-or-nothing
  closedness check. Known membership can resolve a union containing an open
  alternative. Blocked/dynamic/unknown evidence is retained if no alternative
  proves membership; operational failures stop the query when encountered.
- Pattern checker-blocked authority no longer becomes an ordinary symbolic
  match. The source match, iteration-pattern and operational match consumers
  propagate blocked/dynamic outcomes. Operational pattern uncertainty reports
  Unknown rather than UnsupportedExpression.
- Adjacent Family fix: static getter certification had retained a structural
  TypeData::Family-only requirement. Validate the canonical nominal Family<P>
  selector fragment via bound_family_fragment, with exactly one selector entry
  and callable arm, no parameters and exact checked result. Existing
  validate_shape, receiver, visibility, allocation producer and alias checks
  remain intact. Legacy structural validation stays compatible.

## Observed verification

- cargo test -q -p telos-semantic --lib membership: 20 passed, 0 failed,
  3.56s. Includes budget/cancellation, union openness, and blocked-pattern tests.
- cargo test -q -p telos-semantic --test semantic static_membership: 3 passed,
  0 failed, 3.60s. Generic target matrix: six cases, source + canonical.
  Also verifies operational relation-pair exhaustion.
- static_type_ filter: 13 passed, 0 failed, 13.02s.
- static_callable_execution filter: initial 37 passed, 1 failed (9.53s),
  static_bound_family_getter_authority_checks_producer_and_alias_bindings
  rejected nominal acquisitions with "missing structural Family type".
  After the nominal getter validator fix: 38 passed, 0 failed, 8.29s.
  No assertion removed; the existing negative producer/alias cases pass.
- Combined cargo check -p telos-semantic -p telos-core
  -p telos-compiler-artifact: exit 0 both before and after getter repair
  (40.54s and 7.54s respectively).
- Test filter totals overlap: do not count as distinct tests without dedup.
- Scoped git diff --check passed; 14 pre-existing staged renames preserved.
- type_pattern filter: 13 passed, 0 failed, 11.05s.
- Source-free core package reruns: 2 passed, 0 failed, 130.78s.
  static_family_public_getter_survives_source_free_loading and
  portable_static_membership_executes_from_source_denied_provider passed
  together against a freshly built V36 Universe at
  /tmp/telos-h13-v36-universe-20261201.telosc. The latter was reused
  within the same test process. No repository Universe artifact touched.

## Remaining boundaries

No closure claim for H13 or C1. Substitution and static-value classifier
construction are still synchronous and not internally budget/cancellation
aware; open-structure traversal is not exhaustive over every nested row,
Family, projection and callable type. Unresolved residual identity and
specialization still need a dedicated audit. Runtime TestOf<B> RHS is not
yet implemented: the AST carries TypeAnnotation only, parser calls
parse_type_form, and core compiles only the subject. Need a checked target
identity/representation that distinguishes static type forms from lexical
runtime TestOf bindings, positive-only bound refinement, exactly-once RHS
evaluation, canonical VM membership, and artifact validation/relocation.
Static-definition match portability, source-free broad parity,
membership-specific allocation rollback and TASK-0457 remain open.

No commits or staging. No canonical repository Universe artifact regeneration.
