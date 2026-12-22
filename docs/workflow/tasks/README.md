# Workflow tasks

Keep one Markdown file per ticket directly in its lifecycle directory. Use a semantic name such as `opt.compile.archon.exact-noop-root-check.md` or `lang.variadic-generic-constructor-correctness.md`. Preserve the unique `ticket_code: TNNNN` in YAML frontmatter across moves. The optional `legacy_id` connects older measurements to the ticket.

| State | Tickets | Admission rule |
|---|---:|---|
| [Planned](planned/) | 37 | Implementation has not started; work may be gated by a prerequisite |
| [Open](open/) | 92 | Implementation has started; work or required verification remains |
| [Closed](closed/) | 76 | The recorded scope has evidence of completion |

See [active plans](../plans/README.md), [remaining Archon work](../plans/optimization/compiler/archon/tickets/README.md) and [completed Archon slices](../logs/planning/optimization/compiler/archon/closed.md). A scoped measurement can close its own ticket while the parent remains open. Update counts, registers and links on each move. The separate [structured task system](../../tasks/) retains its own identifiers and tooling.
