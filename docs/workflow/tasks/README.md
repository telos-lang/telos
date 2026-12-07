# Plan tickets

Plan ticket documents are grouped by current lifecycle state, then by their originating plan:

- `open/` contains tickets that remain open, including partial and evidence-pending work.
- `closed/` contains tickets marked closed.
- `planned/` contains deferred tickets and work explicitly gated from starting.

The structured ticket system in `docs/tasks/` remains separate and retains its own lifecycle and tooling.

| Plan | Open | Closed | Planned | Existing ticket register |
|---|---:|---:|---:|---|
| `evaluate-data-opt` | — | — | [17](planned/evaluate-data-opt/) | [register](../../plans/evaluate-data-opt/tickets/README.md) |
| `optimization` | [25](open/optimization/) | [8](closed/optimization/) | — | [register](../../plans/optimization/tickets/README.md) |
| `runtime-intrinsics-fast-path` | [7](open/runtime-intrinsics-fast-path/) | [9](closed/runtime-intrinsics-fast-path/) | — | [register](../../plans/runtime-intrinsics-fast-path/tickets/README.md) |
| `runtime-opt` | [10](open/runtime-opt/) | [1](closed/runtime-opt/) | [1](planned/runtime-opt/) | [register](../../plans/runtime-opt/tickets/README.md) |
| `semantic-analysis-budget-optimization` | [7](open/semantic-analysis-budget-optimization/) | [5](closed/semantic-analysis-budget-optimization/) | — | [register](../../plans/semantic-analysis-budget-optimization/tickets/README.md) |
| `semantic-compilation-next-wave` | [17](open/semantic-compilation-next-wave/) | [9](closed/semantic-compilation-next-wave/) | — | [register](../../plans/semantic-compilation-next-wave/tickets/README.md) |
| `semantic-compilation-optimization` | [6](open/semantic-compilation-optimization/) | [12](closed/semantic-compilation-optimization/) | — | [register](../../plans/semantic-compilation-optimization/tickets/README.md) |
| `semantic-execution-optimization` | — | — | [10](planned/semantic-execution-optimization/) | [plan and register](../plans/semantic-execution-optimization/README.md) |

Total: **144 plan tickets**.
