---
ticket_code: T0236
---

# tooling.cli-application-platform — Complete CLI application platform integration

State: **OPEN**

## Scope and evidence

The typed CLI package, host transport, derivation, registration and static
tooling are implemented. The [current verification record](../../plans/tooling/cli/STATUS.md)
reports the consolidation candidate's focused passes and remaining gates.
The [CLI platform architecture](../../../spec/arch/cli-platform.md) links the
authoritative language, process and artifact contracts.

## Remaining work

- Resolve the shared semantic publication failure blocking project-backed LSP
  hover, definition and edit verification. The plan retains a reproducer patch.
- Resolve or formally revise the workspace Clippy gate. The latest run exited
  101, and a clean-parent comparison has not classified every error.
- Retain the failing example gates. The `uuid` suite still fails on `Set::add`
  and the `toml` suite aborts with a stack overflow.
- Recheck the agreed acceptance gates, then retire the historical plans and
  close this ticket if the evidence supports closure.

## Planning and implementation records

- [Plan workspace](../../plans/tooling/cli/README.md)
- [Recorded status](../../plans/tooling/cli/STATUS.md)
- [Local work sequence](../../plans/tooling/cli/checkpoints/README.md)

## Source and program anchors

- [telos-cli/src/cli.rs](../../../../telos-cli/src/cli.rs)
- [telos-cli/src/input.rs](../../../../telos-cli/src/input.rs)
- [packages/universe/src/system.telos](../../../../packages/universe/src/system.telos)

The linked records retain their original verification scope. This registration did not run builds or tests. Local checkpoint IDs continue to identify steps within the plan.
