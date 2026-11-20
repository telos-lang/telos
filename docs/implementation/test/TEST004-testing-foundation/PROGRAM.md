---
id: TEST004
category: TEST
program: TEST004
title: Telos Testing Foundation
kind: program-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# TEST004 — Telos Testing Foundation

## Purpose

Establish the P0 testing foundation across Telos packages and `archon`:
- Common test outcome, failure origin, and structural identity types in `packages/testkit`.
- Sound property-search accounting, `assume`/`Discard` handling, health classification, and core strategy combinators in `packages/hypothesis`.
- A structured compile-pass/compile-fail source fixture harness in `archon` (`--lane runtime|source|all`) consuming canonical semantic diagnostics without stderr parsing.
- Cross-package P0 certification fixtures and regression protection.

## Checkpoints

| Checkpoint | Objective | Status |
|---|---|---|
| [TEST004.C1](C1-p0-foundation/CHECKPOINT.md) | P0 testing foundation (outcomes, Hypothesis accounting & combinators, Archon source fixture lane, cross-package certification) | COMPLETE |
| [TEST004.C2](C2-structural-replay/CHECKPOINT.md) | Durable structural generation evidence and replay | IN_PROGRESS |
| [TEST004.C3](C3-common-runtime/CHECKPOINT.md) | Common run/test identity and typed event lifecycle in testkit | IN_PROGRESS |
