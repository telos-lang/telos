# Evidence index and scope

[Priority 1](priority-1/README.md) changes production conformance resolution. The [scoped patch](priority-1/implementation.patch) starts with the pre-existing worktree file. The [seven unit tests](priority-1/focused-lib.txt), [three source-denied tests](priority-1/focused-core.txt), [differential comparison](priority-1/differential-summary.txt) and [replay instructions](priority-1/replay.md) cover the new change.

[Priority 1 replay](priority-1/replay-scoped.txt) used the [recorded scope](priority-1/replay.md#read-the-saved-results) because other documentation plans added 17 untracked source examples. All original frozen build files still matched. No unrelated changes were removed.

## Priority 0 and package baseline

[Final verification output](verification.txt) · [Checks](verify.py) · [Scoped code changes](priority-0/implementation.patch.gz) · [Release commands](priority-0/measurement-record.md#reproduction) · [Additional packages](packages/record.md#replay)

Priority 0 changed instrumentation and provided a nondefault policy comparison driver. This section records the baseline before the first execution change. The original compiler, authority checks and package sources remain in place. The checkout had extensive pre-existing work. No changes were staged, committed or pushed. The [starting tree](priority-0/before.txt) had 1,242 short-status entries. The final review observed 1,251. Only the [18 implementation files](priority-0/edits.csv) and this documentation directory are in scope. The isolated diff uses saved file contents from before this work.

| Evidence | Result and scope |
|---|---|
| [Numeric index audit](priority-0/labels.csv) and [source writers](priority-0/writers.csv) | 185 index assignments preserved, 28 labels corrected and 30 missing writers added. The combined [witness table](packages/coverage.csv) has 27 positive observations. |
| [Rust tests](priority-0/focused.txt) | Eleven counter tests and one histogram test passed. [Initial strict result](priority-0/focused-strict.txt) and [private Universe setup](priority-0/focused.sh) explain the two earlier failures. No workspace-wide certification. |
| [Ecom package check](priority-0/investigation.md) | 81 retained library tests, one dispatch control and separate pricing and fiscal oracles. Full Ecom failed admission. [Counter cache attempt](priority-0/count-warm-failure.jsonl) failed before the repeated fresh-root campaign. |
| [Other package checks](packages/record.md#correctness-checks) | Three checked clients, a selected Parse kernel test and two isolated original examples passed. The State root and Slotmap property discovery limitations are retained. [URI and Numerics](packages/record.md#what-failed-before-execution) supplied diagnostics only. |
| [First timings](priority-0/times.csv) and [additional timings](packages/times.csv) | 28 repeat windows and 140 paired windows, all successful. The seven rows had ten balanced A/B pairs each. Separate observers add 28 more windows. |
| [Ecom reconciliation](priority-0/reconciliation.csv) and [package reconciliation](packages/reconciliation.csv) | All 14 row and policy combinations balance. The Slotmap wrapper changes the histogram itself. |
| [Profiles](packages/profile-summary.csv) | Eight retained diagnostic captures, two earlier captures outside the conservative window excluded. These are sampled main-thread stacks, with no direct host allocation volume measurement. |

The [replay instructions](priority-1/replay.md#read-the-saved-results) check edited files and guest hashes as well as saved data. With the three original executables still in `CARGO_TARGET_DIR`, add `--executables` to check their bytes. The audit uses current source. On later revisions expect drift. The individual [Ecom analysis](priority-0/measurement-record.md#recheck-the-existing-data-without-cargo) and [package analysis](packages/record.md#replay) can run against copies of the saved evidence without a build.

Only observed records carry result status. The [cross-runtime review](runtime-research.md) and [implementation targets](implementation.md) are design inputs. A second timing session, complete library admission, a host allocation profile, latency, stress and source-denied differential testing remain outstanding.
