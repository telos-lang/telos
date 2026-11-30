# TASK-0185 — Triage trait_contract_edit_invalidates_derived_evidence

## Scope

Triage trait_contract_edit_invalidates_derived_evidence. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence` | `tests/semantic/incremental/derived_conformance.rs:834:5` | editing Stream trait contract to require Bound on Element should invalidate derived conformance when Int does not conform to Bound; diags: { | pre-existing (fails at cb6f3bf6b, partial run) |
- [incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.
- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
