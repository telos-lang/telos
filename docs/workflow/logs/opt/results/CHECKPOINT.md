# Compiler optimization checkpoint · 13 December 2026

PARTIALLY IMPLEMENTED · FOCUSED_TESTED on `perf/compiler-optimization` at
`2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus local changes. This record covers
the 28 plans under `docs/workflow/plans/compiler-optimization-next` in the
`const-data` checkout. The optimization checkout has only the first 17 plans.
The numbers below refer to those plans. The evidence combines work inherited
in this checkout and the [continuation](debug-2026-12-12/continuation/).
Earlier results describe the binaries in their own records.

## Acceptance review

| Plan | Evidence available | Remaining condition |
|---|---|---|
| 01 | An in-process Archon owner rechecks the selected toolchain bytes and graph. Exact requests skipped analysis and freezes. [Release medians](release-2026-12-12/retained-13/in-process/review.txt) were 110 ms on Ecom and 23 ms on Measure. | Measure two clients after Archon has validated outputs and a coherent file view. No worker or IPC yet. |
| 02 | Resolved package sources enter a module batch with canonical project identity. Discovery cross-checks interfaces and imports. Failed work drops its session. | The independent sibling ran only on initialization. Ecom ran 272 checkers on edit and 44 on revert. Trace the extra calls and check inferred results, budgets and diagnostic parity. |
| 03 | Shared dispatch reduced 65 native registrations to 3 with equal signature products in the debug fixture. | Measure the initial inherent pass, full conformance and failure cases on matched release binaries. |
| 04 | Compiler-only products have separate profiles. Full consumers still force full demand. [Experimental Ecom](debug-2026-12-12/continuation/experimental/samples.json) created two VMs cold and zero warm. | Keep the flag off by default until emission diagnostics, initializer effects, framework and concurrent publication agree. |
| 05 | One authenticated portable decode per eligible byte string, exact debit replay, concurrent waiters, stricter policy rejection and independent native composition. Warm Ecom has 3 misses in 7 occurrences. | Entry saturation, guard cancellation, digest collision and child debits passed. Measure peak residency, byte saturation and remaining owner-index copies against a matched release control. |
| 06 | A changed module hashes once and compares one shard pair in the [production delta test](debug-2026-12-12/ticket-06.md). | Measure whole retained updates, recovery and allocations before considering a persistent map. |
| 07 | [Attempt records](debug-2026-12-12/continuation/attribution.txt) identify stale inputs before replacement. Warm Ecom has 36 first stale signatures and 28 first stale module static binding products. | Establish which producers are already known and dirty. Prove wake coalescing preserves allocation order, retries, observations and first errors. No reordering shipped. |
| 08 | A source index selects canonical callable locations. Debug comparisons cover duplicate ordinals and generations. | Check the wider member and recovery corpus, construction cost and budget fallback. |
| 09 | Bounded portable evidence indexing retains the scan fallback. The real Universe regenerated identical query bytes. | Stress overflow and hostile ownership across locality families, separate digest work from selection. |
| 10 | Repeat attribution is available. | Plan 07 has no residual critical path measurement. Prove complete read tracking and deterministic type relocation before parallel providers. |
| 11 | The solver reports convergence, exhaustion or cancellation. Retraction handles unreachable successors. Stable backedges borrow existing state. | Prove production nested region reuse, lexical and proof input keys, diagnostic order and static lane behavior. |
| 12 | Workspace tasks receive the transitive production prerequisites they use. Shared library scheduling passed. | Standalone checks still publish during freeze. Stage writes and replay failures in serial order before running independent nodes concurrently. |
| 13 | [Assembly tests](debug-2026-12-12/ticket-13.md) cover digest reuse, ownership transfer and class documentation modes. | Preserve identity retry and first errors while removing the intermediate container. Test full executable and catalog assembly. The earlier module-function fixture remains unresolved. |
| 14 | The [signature index](debug-2026-12-12/ticket-14.md) has 45 artifact regressions. | Measure fallback families and prove mixed-project scoped validation before any validation replay. |
| 15 | Sharing preserves the 6,154,408-byte copy debit for 8,742 frozen rows. Prefix vectors grow after successful import. | Quantify endpoint costs, relocated collisions, cycles and stale witnesses. A loaded key arena requires evidence that copies dominate. |
| 16 | Full selected Universe validation remains authoritative. | Instrument first executable demand, including the prior probe, wrappers and empty sets. An additional installed product requires an explicit selection contract. |
| 17 | The owned reader supplies the comparison oracle. | Prototype a bounded byte-backed family, compare first rejection, order, allocation and first-use cost. Durable offsets and installed attestations need their own decisions. |
| 18 | The [Archon run](debug-2026-12-12/continuation/standalone-stability.txt) skipped freezes across exact and compatible edits. Repair, receipt drift, aliases, symlinks, pointer rollback, a mid-request revert, scan cancellation, unchanged stat hints and restart passed. | Measure hashing, lock waits and retained memory. Qualify cancellation during admission and late publication. Preserve ordinary prior and framework handling. |
| 19 | Body edits retain interface, linked and reverse roots. Shifted import ranges and empty reverse rows now match fresh discovery. All 37 module tests and the growing-body case passed. | Compare forced rebuild and retained products over moves, shifted spans and late failures at scale. |
| 20 | Ordered publication and membership journaling passed rollback and commit comparisons. At 16,384 dependents one consumer edit saves one membership. | Attribute normalization and journaling separately in retained real edits and cover cancellation after replacement. |
| 21 | Both maps of the host projection matched a fresh local baseline before the receipt changed. The pinned artifact takes the qualified path. | Run separate live, embedded and source-denied mutation controls and count whole-process baseline builds. |
| 22 | Pool selection matched 2,436 ordered rows. Source-denied inherent method and subclass override tests passed. | Compare complete side tables for overlapping, malformed, aliased and duplicate metadata. |
| 23 | A source-site index matched ordered writes on 4,096 synthetic occurrences. | All 4,447 matched writes agree with 28 enabled. Check first projection error and full lowering parity. |
| 24 | Universe lookups resolve once at three sites. Source-free runtime controls passed. | Two-VM, hidden singleton and GC parity remain open. Three related tests fail before those assertions. |
| 25 | Entry registration preserved error precedence, map equality and graph bytes on the focused stream. | Count searches, closure work and projection time on real packages. |
| 26 | One collector preserved three target maps and reduced 768 synthetic lookups to 256. | Verify 97 real traversals and full edit/revert parity. Two broader source-index failures reproduced with 26 and 27 removed. |
| 27 | Borrowed keys preserve order for 8,192 synthetic occurrences including ties. | Compare expression selection, diagnostics and interval boundaries with identical timing boundaries. |
| 28 | The empty binding guard skips empty attachments. The joint 23/28 test preserves ordered writes. | Reproduce the separate 407-scan and 286,839-lookup control before crediting independent savings. |

## Qualification

The [debug continuation](debug-2026-12-12/continuation/README.md) records
retained recovery, independent providers, depth scaling and the matched
scan rerun. All four [CLI matrices](release-2026-12-12/README.md) completed
82 commands. Ecom checked and built. Nine workloads passed the full
sequence. CLI, Weave and Weave Composable API reproduced reference errors.
The latest CLI binary starts with `47bec8feb55e`. Its root and dependency hashes
match the second matrix at every step. The separate observer-disabled
example passed 136 in-process checks. Later edits took 695 ms on Ecom
and 624 ms on Measure at the median. Both exceed the proposed budgets.
Workspace certification is open.

## Decisions and next gate

Plan 18 is active, followed by 01 and 02.
The in-process path handles standalone offline checks with path dependencies.
Investigate the first retained Ecom edit and measure file validation before IPC.
Leave the public command on its current full validation path. See the
[handoff](compiler-optimization-handoff.md) for the order of work and the
[walkthrough](compiler-optimization-walkthrough.md) for verification limits.
No architectural amendment or external consultation took place.
