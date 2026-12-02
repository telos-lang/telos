# TASK-0457 event log

- 2026-12-01 — Created as needs-triage.

## Reproduction — 2026-12-01

Observed during the first source-denied portable static membership integration
run (119.45s). Provider artifact built, but consumer analysis rejected both
value-domain static type applications in annotations with
`type.annotation.unsupported: symbolic static type applications currently require fixed Type parameters`.

See [portable membership receipt](../../../../plans/matching-completion/journal/2026-12-01-portable-static-membership.md)
for the exact provider and consumer source forms. The annotation resolver and
checker static type application evaluator currently restrict the lane to kinded
arguments. The later passing test uses value-producing static applications and
does not resolve this limitation.

## 2026-12-02 — Checkpoint C regression follow-up

Static definition bodies (21), checked static body products (3) and
incremental DB (14) pass. This is not closure evidence for the original
value-domain annotation reproducer; TASK-0457 remains open.
See docs/plans/matching-completion/journal/2026-12-02-checkpoint-c-runtime-reification-verification.md.
