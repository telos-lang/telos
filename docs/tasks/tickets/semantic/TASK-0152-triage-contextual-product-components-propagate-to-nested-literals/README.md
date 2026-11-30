# TASK-0152 — Triage contextual_product_components_propagate_to_nested_literals

## Scope

Triage contextual_product_components_propagate_to_nested_literals. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::capabilities::structural::contextual_product_components_propagate_to_nested_literals -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `capabilities::structural::contextual_product_components_propagate_to_nested_literals` | `tests/semantic/capabilities/structural.rs:175:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
- [capabilities::structural::contextual_product_components_propagate_to_nested_literals](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [capabilities::structural::contextual_product_components_propagate_to_nested_literals](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
