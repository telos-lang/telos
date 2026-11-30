# TASK-0162 — Triage formal_projection_preserves_causal_invalidity_and_binding_contracts

## Scope

Triage formal_projection_preserves_causal_invalidity_and_binding_contracts. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts` | `tests/semantic/integration/advisory_analysis.rs:230:5` | assertion failed: matches!(y_site.causal_invalidity, | unreached (baseline run stopped) |
- [integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
