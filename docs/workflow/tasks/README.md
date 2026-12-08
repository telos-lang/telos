# Workflow tasks

Each optimization ticket lives directly in `planned/`, `open/`, or `closed/`. Names use `opt.<subspace>.<slug>.md`. A unique code lives in each ticket's YAML frontmatter; filenames omit it.

| Lifecycle | Tickets | Meaning |
|---|---:|---|
| [Planned](planned/) | 27 | Deferred or not yet authorized to start. |
| [Open](open/) | 72 | Work or acceptance evidence remains. Partly implemented tickets stay open until their stated completion criteria are met. |
| [Closed](closed/) | 44 | Ticket completion criteria are met and recorded as closed. |

The structured task system at `docs/tasks/` keeps its own lifecycle and tooling.
