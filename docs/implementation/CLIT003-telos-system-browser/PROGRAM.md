---
id: CLIT003
category: CLIT
kind: implementation-program
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# CLIT003 — Telos System Browser

## Objective

Build a standalone browser app for constructing explicit Telos sessions, browsing published package and semantic products, running code on explicit action, and inspecting live runtime values.

## Scope and ownership

The `apps/telos-system` frontend owns navigation, interaction, accessible presentation, and its versioned System API client. A future host owns environment validation, package composition, semantic queries, code evaluation, runtime reflection, and session lifetime. Canonical semantic facts remain owned by compiler-published products; runtime facts remain session-scoped.

This program does not change language semantics or the VM, and does not make the static `apps/telos-docs` browser depend on a live host.

## Checkpoints

| Checkpoint | Objective | Status | Completion | Verification |
|---|---|---|---|---|
| `CLIT003.C1` | Deliver the standalone frontend, validated API boundary, and honest unavailable-host behavior | COMPLETE | IMPLEMENTED | FOCUSED_TESTED |
| `CLIT003.C2` | Integrate a compatible local host and prove end-to-end session browsing and execution | DEFERRED | NOT_STARTED | UNVERIFIED |

## Current state

`CLIT003.C1` delivered the standalone frontend and its validated browser-side contract. `CLIT003.C2` is deferred because the compatible browser session API does not exist yet. The frontend must not fabricate responses to simulate it. `telos-core`, `telos-semantic`, and generated artifacts are read-only during the parallel runtime bring-up.
