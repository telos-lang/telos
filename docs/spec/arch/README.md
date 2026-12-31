# Current implementation architecture

Status: **current implemented architecture**, source baseline `fdd3ccfce`
plus the local const-data worktree, reviewed 2026-11-30.

This tree describes established implementation, not target architecture.
Promote completed slices only after checking their source ownership,
cross-layer consumers and available verification receipts. State the exact
scope of evidence and do not extrapolate a focused test to entire subsystem
completion. Ratified language contracts remain independently owned by
[language specifications](../README.md).

| Subsystem | Current architecture |
|---|---|
| Attributes | [attributes](attributes/README.md) |
| Dispatch | [typed dispatch](typed-dispatch/README.md) |
| Semantic engine | [semantic](semantic/README.md) |
| Testing | [testing](testing/README.md) |
| CLI application platform | [CLI platform](cli-platform.md) |
| Virtual machine | [VM](vm/README.md) |
| Runtime data representation | [data representation](data-representation/README.md) |

Historical designs, requirements, handoffs and prospective verification
matrices are preserved in [architecture planning history](../../implementation-spec/architecture-history/README.md)
and [buildwork](../../work/history/buildwork/README.md). Incomplete slices belong there or
in implementation tracking; they are not current architecture by virtue of
a ratification or planned acceptance gate.
