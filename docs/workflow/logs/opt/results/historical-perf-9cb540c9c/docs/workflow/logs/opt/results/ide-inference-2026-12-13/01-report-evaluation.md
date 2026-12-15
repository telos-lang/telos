# What the package reports establish for IDE latency

13 December 2026 · `perf/compiler-optimization` · `2419e4ca65` with local changes

The two reports cover nine packages. I compared `telos_compiler_performance_report.md`
and `telos_compiler_speedup_blockers.md` against their linked nine-package
sample file and the [earlier release matrix](../release-2026-12-12/retained-13/review.txt).
The [comparison](check_report.py) records the [input hashes and outcomes](evidence/report-check.txt).
It accepts the attachment directory and the release Archon path as arguments.

The binary, Universe and toolchain definition hashes match. Of 52 commands,
35 succeeded, five deliberately rejected syntax errors and twelve ended
in semantic errors. HTTP, Hypothesis, Telos Parser, State and Slotmap
completed all eight steps. All six overlapping packages agree with the
older matrix on source inventories, actions, exit codes, output hashes and
normalized failure diagnostics. The HTTP result adds a passing control.
The Parse inference conflict and the Telos Semantic package's tuple projection
error have no predecessor in that matrix. Treat both as failed runs until a
separate comparison establishes their history.

The additional successful edits appended comments. They measure check
behavior after a source change. They cannot tell us how fast an inferred
binding changes from Int to String. The rough startup estimate is useful
for planning CLI work. Subtracting the Slotmap syntax failure from every
process combines unrelated startup, recovery and shutdown costs. I would
avoid using those adjusted lines per second or the peer timing ranges as
a decision criterion for the IDE.

## Which work can delay a hint?

| Claim from the reports | Finding in this checkout | Consequence |
|---|---|---|
| CLI startup and Universe materialization dominate small commands | The LSP already owns a persistent semantic session. Its crate has no telos-core dependency. | Measure initial open separately. A new Archon daemon would address a different path. |
| Repeated discovery and executable finalization affect retained checks | The standalone owner confirms a filesystem view. The editor submits a parsed overlay to the module session. | Keep package stability checks. The editor can operate on the current document revision directly. |
| Transaction entry copies the entire type store | The store and static values are Arc handles. The shard map copies keys and shared handles. A later mutable access can trigger copy-on-write. | Measure the first write and retained allocations before changing rollback. |
| Module maps and reverse edges copy on every edit | Some interface and reverse maps still clone. Body edits already share the import root. The query journal records individual reverse memberships. | Count copies at the surviving sites. Preserve rollback and cold equivalence. |
| A body edit checks 39 modules | The [debug breakdown](../debug-2026-12-12/continuation/retained-providers.txt) counts 272 calls on the first Ecom edit and 44 on revert. | Trace observed producer versions. Those counts do not establish how many LSP providers run on a later edit. |
| A parallel scheduler or faster VM would help | Package builds include work absent from the front-end server. | Prioritize changed binding latency, then investigate the remaining semantic work. |

## First interactive experiment

The existing LSP performance test times notification submission on its
leaf edit. The server can still be waiting when that timer ends. In
`telos-lsp/src/analysis_service.rs`, the worker waits up to 150 ms on a
condition variable after the initial publication. A notification can end
the wait early. The worker then applies the overlay with epoch cancellation.
The backend sends a hint refresh after semantic publication and diagnostics.
The hint renderer returns an empty list for a mismatched source snapshot.

Measure from sending the edit to receiving the correct label at its new
position over stdio. Keep the exact-source guard. An empty response or
a label from the previous revision cannot count as a fast answer.
Separate publication, refresh and rendering where the protocol permits.
