---
ticket_code: T0236
---

# tooling.cli-application-platform — Complete CLI application platform integration

State: **OPEN**

## Scope and evidence

The CLI status matrix records a typed library core and partial host integration. The run argument and exit contracts have outstanding work.

## Remaining work

- Reconcile package manifest, decoder exports and runtime tests first. Preserve exact host argument bytes through the guest boundary where required.
- Complete the separately authorized argv, Archon run and guest exit gates using the owning VM control contract. Keep derivation and command registration behind their decisions.

## Planning and implementation records

- [Plan workspace](../../plans/tooling/cli/README.md)
- [Recorded status](../../plans/tooling/cli/STATUS.md)
- [Local work sequence](../../plans/tooling/cli/checkpoints/README.md)

## Source and program anchors

- [telos-cli/src/cli.rs](../../../../telos-cli/src/cli.rs)
- [telos-cli/src/input.rs](../../../../telos-cli/src/input.rs)
- [packages/universe/src/system.telos](../../../../packages/universe/src/system.telos)

The linked records retain their original verification scope. This registration did not run builds or tests. Local checkpoint IDs continue to identify steps within the plan.
