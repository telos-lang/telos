# Ticket contract and lifecycle

## Atomicity

A ticket has a single outcome, a defined scope and a falsifiable acceptance
condition. Split independently fixable defects, design choices and probes.
A failing test is an observation, not automatically a distinct root cause.
It may have its own investigation ticket until attribution permits merging.
Do not bundle unrelated cleanup with a correctness fix.

## Files

- ticket.json: canonical machine-readable identity and lifecycle state.
- README.md: problem, scope, acceptance, evidence links, reproduction and
  analysis. Keep scope consistent with the metadata.
- LOG.md: append-only chronology. Include dated changes of status, decisions,
  commands and outcomes, including failed experiments and partial runs.
- evidence/: exact outputs, small JSON/CSV, screenshots or supporting notes.
- repro/: minimal source/fixture or script where necessary. Prefer permanent
  regression tests in the owning crate/package, linking them from the ticket.

For each new observation, record revision and dirty state, branch, host/toolchain
if relevant, exact command, exit status, selected test count, expected and actual
behavior, baseline if compared, and the saved output location. Explain what is
not yet known. Preserve negative results. An interrupted run does not establish
a complete failure set or prove unobserved tests passed.

## Metadata

| Field | Meaning |
|---|---|
| id, path, area, title | Stable identity and single outcome |
| kind | bug, failure, investigation, design, feature, probe, maintenance |
| status | Workflow state, independent of severity and evidence strength |
| severity | Explicit impact classification; unrated if not established |
| priority | p0–p3 or unranked; order of work, not severity |
| owner | Named owner or null; no inferred assignment |
| created, updated | ISO dates for this ticket registry |
| legacy_ids | Old audit/failure IDs; may resolve to multiple split tickets |
| observations | Retained source path relative to docs/tasks, section, note and optional original path |
| test | Optional crate, target, exact test name and historical reproduction command |
| depends_on, related | Ticket IDs; dependency is a prerequisite, related is not |
| acceptance | Single clear outcome or discriminator |
| verification | historical-only, unverified, or evidence-recorded; not a blanket pass claim |
| blocked_reason | Explicit blocker when blocked |
| resolution | null until closed; historical receipt, evidence path, or superseding ticket |

Severity reflects impact, not a panic message or an auditor's certainty.
Priority is set after triage; historical severity may not apply to current
source. Review the current accepted spec before promoting a historical
implementation idea to ready work. An original report may contain conflicting
older and newer status statements; retain both and prefer the later scoped
receipt. Preserve uncertainty about whether a fix survives later changes.

## Status

| Status | Meaning |
|---|---|
| needs-triage | Historical observation or new report; reproduce and attribute |
| ready | Scope, current evidence, dependencies and acceptance established |
| in-progress | Someone is actively executing the scoped action |
| blocked | Cannot proceed; name the blocker and next discriminator |
| deferred | Intentionally parked; record re-entry condition in the ticket |
| done | Single outcome completed with retained evidence, including historical closure |
| rejected | Hypothesis disproved, intentional behavior, or explicitly declined |
| superseded | Canonical replacement ticket identified |

A closed ticket is not a current suite certification. To reopen, record new
evidence or changed assumptions. New done/rejected transitions require a
retained repository evidence file; the CLI checks existence, not truth.
Superseded transitions require a specific existing ticket. A current successful
run must select the intended test; zero tests is not verification.

## Logging example

    2026-11-30 — Reproduced on <SHA>, dirty state <description>.
    Command: <exact command>
    Result: exit <n>, selected <n> test(s), observed <output>.
    Expected: <contract>
    Evidence: evidence/<run-id>.txt
    Decision: <status, reason and next action>

Append this to LOG.md or use a separate dated entry linked from it. Update
ticket.json and regenerate INDEX.md. The status command appends a transition
entry automatically. Do not rewrite prior entries to fit a new diagnosis.

## Concurrent work

The CLI uses a short-lived workspace mutation lock to serialize ticket creation,
status transitions and index writes. It is not a cross-worktree or distributed
lock. Do not edit a ticket while another agent owns it. If a CLI process is
interrupted, verify that it is no longer active before removing the lock.
Review and reconcile metadata and event log after any interrupted mutation.
