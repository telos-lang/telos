---
ticket_code: T0220
---

# weave.composable-api-migration — Qualify the composable Weave package

State: **OPEN — source implementation is partial; package qualification remains unverified for the current candidate.**

## Ownership

[WEAV001](../../../implementation/WEAV001-composable-behavior-api/WEAV001-PROGRAM.md) owns the package implementation and its checkpoint lifecycle. The [local task ledger](../../plans/packages/weave/checkpoints/tasks.md) retains W00–W42 as execution steps. [WEAV001.C1.P1](../../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1.P1-direct-result-transformations.md) records the initial direct-transform slice.

The isolated candidate is `packages/weave-composable-api`. Preserve `packages/weave` until a separately approved migration. Language, attribute and testkit contracts remain with their respective implementation programs. This ticket tracks package delivery and qualification.

## Source and evidence

The candidate contains direct transformations and composition in `src/transform.telos` and `src/composition.telos`, stateful policies under `src/intercept/`, declaration adapters under `src/attributes/`, and testing, dispatch and mirror modules. The [package handoff](../../../../packages/weave-composable-api/docs/HANDOFF.md) records the source-level hardening and the static-catalog test migration. The [planning status](../../plans/packages/weave/STATUS.md) records historical primitive Proxy and interception checks.

Those results cover their recorded revisions and scopes. They do not establish execution certification of the current candidate or its migrated static test catalog.

## Remaining delivery

- Reconcile the W00–W02 inventory and normative contracts with the current candidate and record a clean baseline.
- Qualify state isolation, bounded memo and dispatch caches, in-flight invalidation, retry causes, contract applicability and typed policy configuration. Preserve explicit resource sharing and detached observations.
- Verify direct and layered composition, result transforms, explicit source surfaces, order laws and unsupported generic cases. Preserve compatibility paths until a migration decision.
- Verify attributes, typed test doubles, multimethods, buses, reflection and delegation against their owning language contracts. Keep unsupported authority cases explicit.
- Finish the export and downstream migration matrix, including root/domain imports, compatibility selectors and the static `@test`, `@example`, `@bench` catalog. Keep testkit and fixtures out of production exports.
- Execute the case-level source, incremental and source-denied artifact matrix and matched resource benchmarks. Record commands, selected case counts, failures and compatibility decisions. Block closure on unresolved required cases.
