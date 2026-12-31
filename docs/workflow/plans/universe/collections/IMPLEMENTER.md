# Executing the collections plan

Check the active branch, scoped diff and untracked files. The original
const-data snapshot is historical. Work from the requested checkout.
[COLL007](../../../../implementation/COLL007-universe-collections/PROGRAM.md)
owns implementation records. The [decision table](QUESTIONS.md) and
[API guide](collections/api.md) describe what each family must preserve.

## Independent implementation order

| Work | Owner | Acceptance |
| --- | --- | --- |
| Endpoint roles | Queue, Stack, Deque | FIFO, LIFO, persistence across splits, single-pass collect, strict indexing, no-op and terminal cursor cases |
| Bounded histories | RingBuffer, SnapshotIter | Wrap both ways, full and zero capacity, explicit overwrite, release vacated values, preserve capacity and nested Option |
| Packed sets | BitSet | Compare mixed operations and traversal with Set<Int> across word boundaries, including empty high words |
| Persistent storage | PersistentVector, dense_storage | Trie growth and collapse, exact applied types, hidden state, GC and alias-safe copy-freeze |
| Grouping and connectivity | MultiMap, DisjointSet | First representative, duplicates, missing keys, saved groups, rollback on throws, callback reentry and retained key evidence |
| Prefix index | StringPrefixMap | Compare histories with a plain Map, check Unicode splits, snapshots and longest matches |
| Streaming and bulk edits | Iter, algorithms, Map, MutMap | Pull counts, output independence, overlap, bounds, version changes and callback failure |
| Persistent text | Rope, RopeBuilder | Check byte boundaries, branch heights, cached metrics, carries and saved roots |
| Sorted families | FrozenOrder, BTreeMap, BTreeSet, HeapCore, BinaryHeap, PriorityQueue | C01 first. Then model comparisons, extremes, structural invariants, FIFO ties, publication, callback failures and GC |
| Integration | Facade, tests, examples, compiler and VM | Source and fresh artifact agree, then qualify resource cost and optimized/fallback equivalence |

New family code belongs in `source/universe/collection`. Keep its selected
modules byte-identical to the [staged package](source/universe-modernized/src/collection/).
Map and Set edits to existing modules live in the staged package. The
[consumer](probes/contracts/src/main.telos) imports public names, without
private hooks. Ordinary behavioral tests belong in the package test world
at promotion. Internal invariants need a test with owner access.

## Check the installed sources

Run `docs/workflow/plans/universe/collections/scripts/check-installed.sh`
from the repository root. It runs the contract, longest-pair and ordered probes
from source, builds the Universe incrementally and compiles and runs all
three consumers with source bootstrap denied. It also runs the collection
package tests as a consumer of the resulting builtin image. Use
`COLLECTIONS_CACHE` to choose the state directory. The
[handoff](../../../../implementation/COLL007-universe-collections/COLL007.C3-persistent-sequence-and-utilities/COLL007.C3.P1-handoff.md)
lists the toolchain commands and the direct package link issue.

## Run a draft consumer

Use a live-source Telos binary. Set `TELOS` to its absolute path to override
`target/debug/telos`. From the repository root run

```sh
plan=docs/workflow/plans/universe/collections
"$plan/scripts/capture-current-state.sh"
"$plan/scripts/validate-plan.sh"
"$plan/scripts/check-collections.sh" check
"$plan/scripts/check-collections.sh" release
"$plan/scripts/check-collections.sh" artifact
```

| Mode | Action |
| --- | --- |
| `check` | Check the [public consumer](probes/contracts/src/main.telos) against the live-source overlay. |
| `run` | Compile and execute with normal debug contracts from source. |
| `release` | Execute from source with Telos release contract settings. The binary itself may be a debug build. |
| `artifact` | Build a fresh Universe, then run in a new process with strict artifact selection. |
| `heap` | Run the [internal mechanics checks](source/tests/heap_checks.telos) in a temporary owner module. This does not exercise retained order. |
| `rope` | Run the [text consumer](probes/rope/src/main.telos) and [tree validator](source/tests/rope_checks.telos) from source in a separate text overlay. |
| `rope-artifact` | Run the same text and structural checks with strict fresh artifact selection. |
| `sort` | Run the [ordering engine checks](source/tests/ordering_checks.telos) with a counted comparison callback. This exercises no public order capture. |
| `sort-artifact` | Execute the same ordering checks in a second process against a fresh artifact. |
| `longest` | Add the [longest-pair adapter](source/universe/iteration/adapters/zip_longest.telos) and execute its [dedicated consumer](probes/longest/src/main.telos). The [current checkpoint](STATUS.md) records the fix for the original compiler diagnostic. |
| `ordered` | Check the [ordered consumer](probes/ordered/src/main.telos) against the full facade. |
| `ordered-model` | Run the installed sources with private tree checks, the sorted-list model, interval checks and counted sort tests in an isolated copy. |
| `ordered-artifact` | Build and execute the ordered consumer with the same strict artifact settings. |

The ordinary collection modes include the prefix map, sequence algorithms,
map views and five streaming adapters. Only `longest` includes the sixth
adapter and its selector. The ordered modes add the retained-order families and public ordering functions.
The two Rope modes overlay only text and its owner test module.

Pass a project path as the second argument to try another client. For
example, `"$plan/scripts/check-collections.sh" release ./my-project` uses
the same modules. The runner removes its temporary files at exit. It never
changes the installed Universe or a checked-in artifact. The ordered checks use the
builtin retained comparison factory and its checked operator prototype.

## Promotion gates

- Keep `List`, `Array`, `Vector`, literals, mutable bag iteration and the Text
  contract unchanged. Exact indexing rules come from the family specs.
- Do not replace the canonical storage module with a second set of native
  declarations. Check slot visibility and artifact type identity before
  publishing dense-storage consumers.
- Keep stable ordering and hash proofs separate. R001 retains bilateral
  order for topology. R006 owns key-equivalence lifetime. Neither a captured
  source lambda nor equality on display strings can supply that proof.
- Make the source path correct first. Use the [performance matrix](architecture/implementation/performance-assistance-matrix.md)
  for compiler experiments. Preserve call order, observable allocation
  failures, mutation checks, dynamic dispatch and fallback behavior.
- [C00 through C06](checkpoints/README.md) are historical design labels.
  Record promotion and validation in the owning COLL007 checkpoint. A
  successful overlay check does not change a production checkpoint.
