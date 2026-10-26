---
id: ARTF002
category: ARTF
kind: architecture
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF002 — incremental artifact compilation

Owns incremental compilation for every `.telosc` producer, package-local
`.telos/` build state, and the Universe development loop used while working on
the language itself.

Specifications:

- normative: [docs/specs/toolchain/incremental-compilation.md](../../specs/toolchain/incremental-compilation.md)
- implementation: [docs/implementation-spec/incremental-artifacts/](../../implementation-spec/incremental-artifacts/README.md)

Inputs: the 2026-10-25 architecture audit (findings INC-01…INC-08, disposed in
[02-decisions.md](../../implementation-spec/incremental-artifacts/02-decisions.md#audit-findings-disposition)),
the toolchain specs, and ARTF001 / PERF003.C2 artifact work.

## Checkpoints

| Slice | Title | Depends on | Status |
|---|---|---|---|
| ARTF002.S0 | Census and baseline measurement | — | SKIPPED (per instruction) |
| ARTF002.S1 | Live Universe source mode | — | COMPLETE (`b1ed9993d`) |
| ARTF002.S2 | Package `.telos/` state and producer fingerprints | — | COMPLETE (`647f90493`) |
| ARTF002.S3 | Universe development loop on the engine | S2 | COMPLETE (`098aada2e`) |
| ARTF002.S4 | Semantic warm start | S3 | IN_PROGRESS; implementation and focused verification recorded in STATUS.md |
| ARTF002.S5 | Executable module products | S4 | DEFERRED under the plan's measured-cost rule |
| ARTF002.S6 | Package artifacts through Archon | S4 | IN_PROGRESS; package state and CLI integration implemented |
| ARTF002.S7 | CI lanes and hardening | S3–S6 | PROPOSED |

Gates per slice: [05-implementation-plan.md](../../implementation-spec/incremental-artifacts/05-implementation-plan.md).

## Ownership boundaries

- Does not change the `.telosc` encoding (telosc.md) except where S4 needs
  export to be reachability-rooted.
- Does not create a second semantic engine or product encoding (D2).
- Does not change toolchain promotion of the Universe; development refresh is
  a separate path.
- Repository policy for committing `artifacts/universe.telosc` is out of scope
  (open question Q7).

Latest source delivery is `69df3ee46` on `main`.
Current execution state belongs to [STATUS.md](STATUS.md). Continue from
[S4-S6-handoff.md](S4-S6-handoff.md); the walkthrough records the implemented
boundaries and focused verification. S4 and S6 have remaining acceptance work;
the program is not release-certified.
