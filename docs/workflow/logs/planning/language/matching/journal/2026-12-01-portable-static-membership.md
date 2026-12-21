# 2026-12-01 — Portable static expression membership (H01–H05)

Status: implementation and focused verification; C1 remains open.

## Changes

- Added OperationalNode::Membership carrying subject, canonical proper target,
  and negation. Checked static-definition and const-callable lowering retain
  the operation; iteration-local missing authority does not fall back to
  a different iteration's product.
- The operational machine evaluates the subject once, specializes the target,
  and delegates to checked_static_membership. Unknown remains symbolic;
  it is not refuted. Source-backed and portable lanes share the membership
  kernel, rather than serializing a Boolean conclusion.
- Registered target type roots, included target/negation/subject in the
  operational fingerprint, and implemented export and both import paths.
  Relocation and boxed allocation use existing budgeted helpers.
- Semantic-world V36 reserves operational tag 29. Older schemas cannot
  decode this operation; existing preceding schemas remain supported.
  Validation requires an existing proper-type target and valid subject.

## Observed verification

- Baseline combined cargo check (semantic/core/compiler-artifact): passed,
  13.72s. Post-change combined check passed, 37.83s.
- canonical_static_membership_agrees_with_checked_source: 1/1, 3.42s,
  five positive/negative/value-domain/exactly-once cases.
- static_type_membership_inside_checked_callable_bodies: 1/1, 1.74s,
  five constant outcomes including a side-effectful subject.
- operational_membership_is_gated_at_v36 and
  operational_membership_validates_proper_target_and_subject: 2/2.
- portable_static_membership_executes_from_source_denied_provider:
  final run 1/1, 120.10s. Provider static definition and callable bodies
  contain membership; provider source removed before consumer analysis;
  consumer source removed before loading and guest execution; seven
  printed Boolean outcomes verified. Fresh V36 Universe built at
  /tmp/telos-h02-v36-universe-20261201.telosc, not in the repository.
- Scoped git diff --check passed; initial 14 staged CLI renames preserved.

## Independent limitation discovered

First source-denied test run (119.45s) built the provider successfully but
failed consumer analysis with type.annotation.unsupported:
"symbolic static type applications currently require fixed Type parameters".
Reproducer provider:
```telos
type Classify<V: Int | String>: Type {
    if V is Int { return Int }
    return String
}
```
Consumer annotations: `const first: Classify<41> = 41` and
`const second: Classify<"text"> = "text"`. Both produce diagnostics.
The existing annotation path restricts applications to fixed Type parameters
(types/annotation.rs); checker/context.rs evaluate_static_type_application
constructs kinded arguments. Tracked separately as TASK-0457. The passing
fixture uses a Bool-result definition with the same value domain in ordinary
checked expression applications; it does not certify value-domain annotation
applications.

## Remaining

Full generic/structural target specialization coverage, owner-bound authority
validation, membership-specific exact allocation rollback, terminal outcome
propagation (H13; existing symbolic fallback and relation budget behavior),
runtime-selected targets, full static pattern portability and cold/incremental
parity are not certified. No broad integrated suite run in this continuation.
Keep C1 open. No staging or commits.
