# Evidence archive

Original documents and raw observations were consolidated under imported/.
These bundles retain their old structure so reports, appendices and test logs
stay navigable. They are not a second task index.

| Bundle | Original owner |
|---|---|
| [audit](imported/audit/) | Audit campaigns, incident reports, type probes, fingerprint ledger |
| [failures](imported/failures/README.md) | Historical test runs, panic appendices and failure issues |
| [deferred](imported/deferred/) | Deferred design and implementation follow-ups |
| [errors](imported/errors/README.md) | Historical runtime and bootstrap error records |

Historical test-run groups are attribution hypotheses, not root-cause findings.
Ticket status is owned by the corresponding ticket.json, not by an imported
README, which may describe obsolete source or contradict a later record.

## Replay

The November type-probe suite remains executable in its relocated bundle:

    docs/tasks/evidence/imported/audit/type-system-2026-11-14/run.sh <probe-id>

Its expected.tsv records observed behavior, not correct behavior. Do not use
--accept before reviewing drift and recording a separate new observation.
The runner builds/ensures matching Universe state in ignored scratch space.
Review the current CLI before running.

The concurrency replay runner is at
[run-probes.py](imported/audit/concurrency-control-2026-09-09/evidence/run-probes.py).
It references existing fixtures under
[telos-core/tests/fixtures/audit/concurrency](../../../telos-core/tests/fixtures/audit/concurrency/).
The historical Rust state-inspection source is unavailable; the runner
explicitly refuses --state when it is missing. Other historical probe sources
and certain logs had also already been removed or relocated; missing paths
are recorded in the migration manifest rather than synthesized.

Raw log, TSV and Telos probe contents are unchanged. Documentation links and
runner path discovery were adjusted. The original and migrated SHA-256 hashes
are recorded in [migration.json](../migration.json). New evidence belongs
inside the corresponding ticket folder, or in a new shared run folder when
many tickets reference one command. Do not overwrite imported observations.
