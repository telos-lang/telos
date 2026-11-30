# TASK-0148 — Triage test_native_surface_conformance

## Scope

Triage test_native_surface_conformance. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::native_conformance::test_native_surface_conformance -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::native_conformance::test_native_surface_conformance` | `tests/semantic/integration/native_conformance.rs:24:5` | assertion `left == right` failed: Native surface conformance failed: ["Pack: canonical source declaration is not marked native", "Pack: sour | unreached (baseline run stopped) |
- [integration::native_conformance::test_native_surface_conformance](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
