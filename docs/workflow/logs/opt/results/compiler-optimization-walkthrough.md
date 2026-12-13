# Compiler optimization walkthrough · 13 December 2026

The [checkpoint](CHECKPOINT.md) distinguishes the changes delivered in this
worktree from the conditions still open in each plan. All commands used the
pinned nightly and local full Universe. The [debug record](debug-2026-12-12/continuation/README.md)
includes failed attempts and comparisons. The [release record](release-2026-12-12/README.md)
covers command outcomes separately.

## Ecom and artifact identity

The original executable and the first candidate both reported
`semantic update blocked: SuppressedDependency` while lowering Ecom.
The trace ended at `logistics_measure.referenceHours` waiting on
`packaging_units.caseDimension`. The first dependency walk lacked a receiver
type. Final checking resolved a getter and discovered a transitive constant
read after the original component ordering had been chosen.

The constant evaluator now adds late local reads to the remaining graph
before evaluation. It reruns the existing strongly connected component
ordering when an edge appears and removes settled components. It keeps the
cycle rule, including computed key causes. A regression infers the receiver,
checks the dependency and edits and restores the producer. Ecom then passed
with the original package sources and pinned Universe.

In the metadata JSON, only runtime root rows differed in the initial
comparison. Testkit had 12 differences among 876 rows and Hypothesis had
31 among 2,375. Reflection assigned ordinals while traversing unordered
fields. Module-local iteration now uses the field signature table's ordered
index or its frozen entries. The matched scan and index runs now agree on
every section and full artifact hash.

## Admission and publication

Archon installs an artifact decode transaction around plan execution.
A hit needs matching limits and equal bytes. A failed debit invokes the
ordinary decoder so the first error and rollback remain observable.
A producer guard clears the pending digest and wakes waiting threads on
return or unwind. The cache caps entries at 128 and the estimated charge
at 256 MiB. It excludes test catalogs with a separate ledger.

The semantic and query readers can borrow the portable wire. Each receiving
graph still validates its native identities. Composition extends the vectors
of witness fingerprints, callable signatures, dispatch and hierarchy one
admitted generation at a time. It still constructs the receiving project
and world indexes and clones candidate type and static stores. The work
counts cover the saved decoding, with seven warm Ecom native generations
still visible.

The intrinsic projection qualification compared both registry maps with a
fresh source projection before updating the receipt. The optimization
checkout's source digest starts with `ce22cd4c`. The sibling plan's digest
does not identify this checkout.

## Incremental work

A source scan now hashes the current bytes even if size, modification time
and inode match. A same-stat regression changes a source, checks and builds,
then reverts. The in-process owner reuses one admitted base with matching
plan, dependency bytes and framework decisions. It still opens dependency
files and discovers package sources. A changed source batch passes through
the module session, with discovery as the comparison for interfaces and
imports. Failed work cannot replace the last successful source state.

The flow worklist retracts missing edges and distinguishes cancellation
and budget exhaustion from convergence. The body attempt log records the
first eight stale observations, their total count and the recompute cause.
The first stale observation alone does not establish a safe new schedule.
The workspace scheduler now passes the relevant production closure into
each task. Standalone dependency publication remains serial.

## Verification limits

The adjacent source-free inherent method, override and incremental
reconstruction tests passed. The older and current core executables both
failed the other three controls with matching diagnostics. The linking
fixture requests a missing `universe:numbers` module. Two source-based
fixtures encounter Tuple projection diagnostics in `collection.indexed_dict`
before they can test GC identity and Bool/Char intrinsics. This comparison
establishes that the failures predate the continuation. It does not establish
a clean upstream baseline.

The earlier debug records also retain two source-index failures, two
legacy schema fixture failures and a module-function projection failure.
No assertion or expected language behavior changed to accommodate them.
Workspace certification and release-wide linting were outside these focused
runs.

## Qualification through 13 December

A semantic fingerprint can stay equal when an import moves. The module
session now compares the ranges consumed during linking and removes the
last reverse row when its importer disappears. The 37 module tests passed.
Growing a body kept the import and linked roots. The retained recovery and
admission cases passed, and an independent method ran only on initialization.

At depth five the decoder handled 30 cold and 20 warm admissions with
five physical decodes in each command. All chain inventories matched the
reference. The matched scan and index rerun preserved 4,447 writes and
all three artifacts. The [debug record](debug-2026-12-12/continuation/README.md)
links the underlying logs.

The [release review](release-2026-12-12/README.md) compares 82 commands
per binary. The second build includes the module fixes. Both passed nine
workloads and reproduced the same three reference failures. The second
also recorded stable root outputs across edits and recovery.

## Standalone in-process checks

Archon selects the target and resolves the graph on every request.
A resident toolchain keeps the exact definition and Universe bytes from
the budgeted loader. Each request has a fresh portable decode transaction.
On the first success, core associates the ordered full freezes with the
actual admitted bytes. It compares the raw object digest separately from
the authenticated container and interface digests.

For a possible hit, core takes each package lock, computes the ordinary
build key from fresh sources and producer inputs, checks the current
manifest and compares object and projection bytes with the pinned input.
It repeats these checks after root work. The root uses the normal source
provider and a second discovery verifies the successful inputs. Archon
rechecks graph and toolchain selection before returning. A changed
dependency goes through ordinary freeze. An unstable outer view gets
one retry before ordinary execution. Root build state, canonical framework
builds and source trees containing symlinks take the ordinary path.

The [transitive test](debug-2026-12-12/continuation/standalone-alias.txt)
recovered from a semantic failure by checking a different module. Missing
and truncated projections were repaired. The pointer and object corruption
cases rebuilt valid state. In the [decoder stress test](debug-2026-12-12/continuation/portable-stress.txt)
the four waiting callers resumed after the producer guard dropped. One
decoded and three shared the result.

A [third release build](release-2026-12-12/continuation-13/build.txt)
exercised the ordinary CLI through the shared loader and build code.
All 82 commands matched the second matrix on actions, exit codes and
root and dependency bytes. Nine workloads passed. CLI, Weave and Weave
Composable API retained the same diagnostics as the reference.

## Replay and concurrent edits

The first real retained Ecom edit failed while replaying a cached read of
Offering.id. Its contract belongs to EnumRequirements. The provider module
had no structural work in that revision, so replay tried to find an
executable definition for a bodyless requirement. The semantic session now
prunes removed and rebuilding owners, validates surviving local owners and
uses the existing generated-signature publisher. The [focused regression](debug-2026-12-12/continuation/enum-replay.txt)
compares the owner, contract and signature edges against cold analysis.

The retained check now keeps the attempted discovery local until a second
scan agrees, including when analysis fails. A changed view discards the
working session. The cooperative cancellation token reaches the package
scan boundaries and the semantic update. It cannot interrupt a blocked
file lock or an ordinary freeze. The [Archon rerun](debug-2026-12-12/continuation/standalone-stability.txt)
passed the rollback, cancellation, failed-edit revert, receipt and file
metadata cases. The [core tests](debug-2026-12-12/continuation/retained-observed.txt)
passed both the isolated sibling and byte-revalidation cases.

The [Ecom counts](debug-2026-12-12/continuation/retained-providers.txt)
show where work remains. The unchanged request ran no checkers. The
manufacturing edit ran 272 across 39 modules and reverting ran 44 across
five. Both revisions skipped dependency admission. The independent
sibling result therefore covers a narrower case than the real package.

## Release verification of the continuation

The [fourth CLI comparison](release-2026-12-12/retained-13/compare.txt)
matched the second executable across all 82 outcomes and artifacts.
Nine workloads completed the successful path. The other three retained
the existing diagnostics. The [release record](release-2026-12-12/README.md)
also separates the in-process example from the CLI. All 136 example
checks passed. On Ecom, setup plus first check cost more with the owner
in both sessions. Repeated requests cost less, though the first edit still
took 1211 ms and later edits took 695 ms at the median. Measure's later
edits took 624 ms. The read comparison measured 9.21 ms for two full
toolchain comparisons in isolation. The next experiment should separate
discovery, dependency validation and semantic replay on the edit path.
