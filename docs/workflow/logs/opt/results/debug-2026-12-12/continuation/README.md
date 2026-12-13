# Debug qualification after the handoff

All captures use the optimization checkout at `2419e4ca65` with local edits.
The first 84 files one level up preserve the earlier debug archive. The
historical notes about temporary fixture changes describe those older tests.
The current round-trip test passes the source data authority on export and
uses no data authority in the detached receiving store.

## Comparing the command runs

Run `python3 attribution.py` from this directory. It checks the common input
hashes, matches every checker span to a request, tests the warm decode counts
and compares the four independent and repeated dependency inventories after
the field-order correction. Each run records its own executable hash. The
reference executable was supplied with the handoff. Its local changes were
never identified as a clean upstream release.

| Directory | Question |
|---|---|
| [reference-debug](reference-debug/samples.json) | How many decodes and native generations did the original dependency control perform? |
| [candidate-debug](candidate-debug/samples.json) | Did portable reuse change the original Ecom failure? |
| [post-fix](post-fix/samples.json) | Did correcting late static reads and field order stabilize the two closures? |
| [attempts](attempts/samples.json) | Which checker invocations repeated on Ecom, Measure, CLI and Weave Composable API? |
| [reference-packages](reference-packages/samples.json) | Which diagnoses also occurred with the earlier binary? |
| [experimental](experimental/samples.json) | What remained of VM creation with compiler-only dependencies enabled? |

The first two controls used the original harness. The current
[runner](../../release-2026-12-12/qualify.py) also records body attempts and
can exercise builds and edits. The runner writes samples before evaluating
unexpected statuses. CLI and both Weave packages return 65 in the reference
run. The detailed run includes CLI and Weave Composable API. Their failed
cold checks did not produce warm debug checks.

The initial debug control's warm decode spans decreased from 294.900 to
163.322 ms. Peak RSS increased from 944,734,208 to 996,933,632 bytes in
that pair. In the later warm Ecom run the transaction hashed 45,707,373
bytes and compared 24,842,977 equal bytes. Its estimated retention charge
was 99,590,463 bytes. This charge combines wire allocation debits, input
bytes and inline storage. It does not measure live heap size. Timings include
instrumentation and concurrent host activity.

## Regression records

- [Portable debit replay](portable-recheck.txt) covers four callers, an exact
  allocation limit, one byte less, a changed section limit and nested scope
  handling. [Admission](admission-recheck.txt) covers the separate native
  authority and frozen Universe copy debit.
- [Earlier trace](ecom-trace.txt), [metadata comparison](metadata-before.txt)
  and [late dependency regression](static-recheck.txt) document the Ecom
  corrections. The earlier static run had a fixture declaration-order error.
- [Journal before](journal-before.txt), [journal after](journal-after.txt)
  and [publication](publication-test.txt) separate reverse membership costs
  from validation and invalidation.
- [Module reuse](module-reuse.txt), [flow](flow.txt), [source freshness](incremental.txt),
  [workspace](workspace.txt) and [scheduler](scheduler.txt) cover separate
  boundaries. [Registry parity](registry-parity.txt) reached the stale receipt
  assertion after both maps agreed. [Requalification](registry-after.txt)
  checks the corrected digest.
- [Adjacent core](adjacent-core.txt) and [earlier binary](adjacent-earlier.txt)
  retain the three failed tests and their original diagnostics. The earlier
  binary predates this continuation but may contain other optimizations.
  Both were run directly from the debug target with the pinned full Universe.
  The fixture that requests Universe source still compiles that source.

## Matched scan and index controls

The [matched rerun](matched/samples.json) used the earlier
[control harness](../qualification/matched.py) with `--skip-isolated --pairs 0`.
Both arms ran in the same temporary path with generated state reset. All
three artifact digests and all recorded section digests agree. For 3,294
bind requests, metadata candidate visits fell from 9,727,182 to 22,014.
Occurrence lookups fell from 541,502 to 23,878. Both arms wrote 4,447
occurrences. Both used the same release-independent debug executable with
instrumentation enabled. The three scan switches changed together.

## Retained checks and module products

The [retained and admission tests](retained-final.txt) passed all three
cases. In the [two-method test](retained-sibling.txt), initialization ran
both providers. An exact request ran neither. The body edit and revert
each ran only Main.edited. Each revision also passed an ordinary check.

The [shifted import](module-recheck.txt) exposed stale interface ranges.
The [missing target](module-final.txt) left an empty reverse row.
After correcting both, [37 module tests](module-provenance.txt) passed
across import reuse, component linking and workspace sessions. The
[growing body](module-growth.txt) retained the linked and import roots
without recomputing a component.

## Chain depth

The [candidate](chain/samples.json) and [reference](chain-reference/samples.json)
produced equal artifact inventories at every depth. Each dependency artifact
occupied 4,368 bytes. Native generations still equal admission occurrences.

| Depth | Cold occurrences | Cold decodes | Warm occurrences | Warm decodes |
|---|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 |
| 1 | 2 | 1 | 2 | 1 |
| 3 | 12 | 3 | 9 | 3 |
| 5 | 30 | 5 | 20 | 5 |

## Archon continuation

The [first comparison](standalone-initial.txt) rejected an empty state
directory that an ordinary check creates. The revised test requires the
root pointer, object, generation and build directories to remain absent or
empty. It also checks an actual method edit and records the semantic
update span. The [single dependency](standalone-recheck.txt) passed.
An [invalid path alias](standalone-transitive.txt) specified both path
and package. The [corrected transitive fixture](standalone-alias.txt)
changes only the alias.

| Two dependencies | Wall ms | Freeze calls | Admissions | Updates | Providers |
|---|---:|---:|---:|---:|---:|
| First request | 2821.60 | 2 | 5 | 3 | 6 |
| Unchanged | 47.27 | 0 | 0 | 0 | 0 |
| Method edit | 150.79 | 0 | 0 | 1 | 1 |

These instrumented samples start immediately before StandaloneCheck::check
and end on return. The toolchain was already loaded. The test uses graph
realization spans to count dependency freezes on this route. Ordinary
fallback can also realize the root graph. The invalid edit produced the
same diagnostic as the ordinary checker. The next request edited the
sibling and reinitialized its working session on the retained base.

[Portable stress](portable-stress.txt) filled 128 entries with distinct
validation limits. It compared child budgets with cold decoding, simulated
a digest collision with unequal damaged bytes and dropped the producer
guard with four callers waiting. This exercises cleanup without injecting
a process failure or exhausting the full 256 MiB byte allowance.

## Retained Ecom and stability checks

The [first combined run](standalone-final.txt) passed the transitive case.
The receipt fixture needed its own Universe directory. After that correction
the [receipt test](standalone-trace.txt) passed. Ecom still failed on a
manufacturing edit. The [owner trace](standalone-owner.txt) shows the
signature, contract and enum requirements for Offering.id ready at the
preceding revision. The existing publisher now validates the two callable
rows after their unchanged owner. The [semantic regression](enum-replay.txt)
checks all three edges and the absence of a root definition in fresh and
retained analysis. [Ecom passed](standalone-after.txt) after that fix.

The [final Archon run](standalone-stability.txt) passed three tests.
It covers cancellation while scanning dependencies, pointer rollback by
a competing writer, a failed edit reverted during the second scan and an
in-place edit preserving file size, modification time and inode. After
cancellation, the next request reused the successful generation. The
[core rerun](retained-observed.txt) passed both retained cases.

| Ecom request | Wall ms | Discovery ms | Semantic update ms | Checker calls |
|---|---:|---:|---:|---:|
| Initial | 23769.54 | 135.25 | 14514.22 | 1186 |
| Exact | 171.17 | 76.21 | 0 | 0 |
| Body edit | 4745.34 | 73.73 | 4272.13 | 272 |
| Edited exact | 159.09 | 72.30 | 0 | 0 |
| Revert | 2454.92 | 73.83 | 1965.84 | 44 |

The instrumented process spent another 2103.46 ms loading its toolchain
before the first request. After initialization, every request recorded
zero dependency graph realizations, admissions, decodes, semantic
generations, executable validations and Universe imports. Each changed
revision needed one semantic update. Discovery includes the stability
pass. The initial totals include dependency work.

Run [retained-providers.py](retained-providers.py) to reproduce the
[checker breakdown](retained-providers.txt). Both runs show 250 distinct
callables on the edit and 22 on revert. Each revision has 22 additional
calls. The first edit reaches 39 modules and 262 calls outside manufacturing.
Module functions account for 172 of the 272 calls and 1342.08 summed
checker ms in the last run. A module count alone cannot establish which
dependencies changed. The spans identify the next consumers to inspect.
