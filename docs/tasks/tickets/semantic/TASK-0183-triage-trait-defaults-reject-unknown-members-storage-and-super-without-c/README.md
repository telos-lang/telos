# TASK-0183 — Triage trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities

## Scope

Triage trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities` | `tests/semantic/capabilities/traits.rs:2376:9` | assertion `left == right` failed: unknown must depend only on its trait contract surface | pre-existing (fails at cb6f3bf6b, partial run) |
- [capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.
- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
