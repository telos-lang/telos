# Telos tasks

This is the working registry for defects, observed failures, investigations,
design questions, maintenance and deferred enhancements. One ticket owns one
independently verifiable outcome. This is not the language spec, an implementation
plan, or a measurement store.

Start with [INDEX.md](INDEX.md) (generated, grouped by subsystem). See
[LIFECYCLE.md](LIFECYCLE.md) for the ticket contract,
[evidence/README.md](evidence/README.md) for imported records, and
[MIGRATION.md](MIGRATION.md) for the consolidation receipt.

## Layout

    docs/tasks/
      README.md
      INDEX.md
      LIFECYCLE.md
      MIGRATION.md
      migration.json
      tickets/
        <subsystem>/
          TASK-<number>-<slug>/
            README.md
            ticket.json
            LOG.md
            evidence/       optional, as needed
            repro/          optional, as needed
      evidence/
        imported/          original audit, failure, deferred and error bundles
      tools/
        tasks.py
        test_tasks.py

A ticket keeps its ID and folder when its status changes. Do not move tickets
between status directories. Use the subsystem that owns the next action, not
every subsystem touched. Shared evidence is referenced, not copied into hundreds
of tickets. The imported archives are historical records, not parallel backlogs.

| Area | Ownership |
|---|---|
| artifact | Artifact format, publication, portability, loading and identity |
| compiler | Lowering, bytecode, compiler-runtime boundary |
| concurrency | Fibers, scheduling, Futures, suspension and wake ownership |
| docs | Documentation and citation integrity |
| editor | LSP, completion, editor integration |
| perf | Performance investigations; measured evidence belongs in [docs/perf](../perf/README.md) |
| runtime | VM, heap, object model, dispatch and native execution |
| semantic | Type checking, inference, flow, generics, conformance and queries |
| static-eval | Static execution, specialization and static values |
| stdlib | Library and native-surface behavior |
| syntax | Lexer, parser and AST |
| toolchain | CLI, Archon, REPL tooling and package orchestration |
| verification | Test infrastructure and cross-subsystem verification |

## Common commands

From repository root:

    python3 docs/tasks/tools/tasks.py list --area semantic
    python3 docs/tasks/tools/tasks.py list --status needs-triage
    python3 docs/tasks/tools/tasks.py show INC-005
    python3 docs/tasks/tools/tasks.py show TASK-0001

Create an independently verifiable ticket:

    python3 docs/tasks/tools/tasks.py new --area semantic --kind investigation --title "Check generic result specialization" --acceptance "Record a minimal positive and negative fixture with current semantic results"

Then record an explicit status decision (replace the example ID):

    python3 docs/tasks/tools/tasks.py status TASK-0453 ready --note "Current revision and minimal reproducer established"
    python3 docs/tasks/tools/tasks.py status TASK-0453 in-progress --note "Implementing the isolated repair"

A completion or rejection requires a retained evidence or decision file:

    python3 docs/tasks/tools/tasks.py status TASK-0453 done --note "Focused regression passed at recorded revision" --evidence docs/tasks/tickets/semantic/<ticket-folder>/LOG.md

Regenerate and validate after editing metadata:

    python3 docs/tasks/tools/tasks.py index
    python3 docs/tasks/tools/tasks.py validate
    python3 docs/tasks/tools/tasks.py index --check
    python3 docs/tasks/tools/tasks.py verify-migration
    python3 docs/tasks/tools/test_tasks.py

The tool serializes CLI mutations within this worktree. Coordinate manual edits
and concurrent branches; merge conflicts in IDs are not resolved automatically.
The next ID is allocated from the largest existing number. Never recycle IDs
or delete a closed ticket merely to reduce the visible backlog.

## Where to put work

- Existing ticket: append new reproduction, logs, source revisions and conclusions.
- New symptom: search INDEX and exact test identity first. If the same issue,
  attach another observation; otherwise file a new atomic ticket.
- One cause with many failing tests: retain each historical test observation,
  link them to the canonical repair ticket, and supersede only after the
  common cause is demonstrated.
- A performance ticket tracks the question or work; link measurements under
  docs/perf. Specs remain under docs/spec; implementation checkpoint plans
  remain under docs/implementation. Do not use a ticket to ratify a design.
