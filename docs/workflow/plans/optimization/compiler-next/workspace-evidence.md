# Selected member checks in a fresh process

[Plan](README.md) · [Workspace changes](workspace.md) · [Stack counts](workspace-profiles.csv) · [Commands and file changes](workspace-probes.json) · [Package inventory](workspace-inventory.csv)

The repository root and package subdirectories exercise workspace selection. The [standalone experiments](evidence.md) isolate the compiler, but they miss that entry point. This second investigation used the same existing debug Archon and installed Universe. It separates three questions.

* Where does the main thread spend time when a member has no dependencies?
* What remains on a second check when a prerequisite has already been built?
* When a prerequisite must compile, which part of a combined profile belongs to the root?

## Scope and reproduction

The [selection controls](workspace-probes.json) ran `archon metadata --no-deps` in the checkout and in the reduced copy. Metadata [uses the same selection helper](../../../../../archon/src/cli.rs#L3204) as a workspace check. From the real root, it selected all 26 members. From `packages/cli/src` it selected only CLI. An explicit Measure manifest selected Measure, `-p semver` selected Semver and `--workspace --exclude cli` selected 25. The copy yielded 25, 1, 1, 1 and 24. These commands report selection only. They neither compile the members nor establish that the complete graph succeeds. The available binary emits JSON directly for metadata and rejects an additional `--json` flag.

The [root manifest](../../../../../Archon.toml) and [lock](../../../../../Archon.lock) captured 26 members. Running `-p cli` in a state-free copy with the original lock returned exit 1, `ARCHON-WORKSPACE-MEMBER-NOT-PACKAGE`. The copied Universe used a reserved namespace. [Manifest authority](../../../../../telos-modules/src/manifest.rs#L1158) depends on the compiler's canonical builtin location. [Workspace validation](../../../../../archon/src/workspace.rs#L655) precedes member selection. This is a useful negative control. A faster discovery path must still reject that copy.

For the following measurements only, move the copied Universe package outside the scratch workspace, retain the installed artifact and root manifest, set the scratch lock aside and resolve the 25 ordinary members offline once. The setup check of CLI succeeded without creating CLI package state. Then run the following from the copied workspace. `$PROBE` denotes an absolute scratch directory. Set the process environment from the host with `TELOS_*` and `ARCHON_*` removed. All writes stay in disposable project state. For an exact 26-member control, build the matching compiler and Universe in the disposable checkout so the canonical root agrees, then keep the original lock. Never special-case the reserved namespace.

```sh
"$PROBE/archon" check --toolchain "$PROBE/workspace" --offline --jobs 1 --plain -p cli
# Use these arguments for every subsequent selection.
set -- check --toolchain "$PROBE/workspace" --offline --locked --jobs 1 --plain
"$PROBE/archon" "$@" -p cli
"$PROBE/archon" "$@" --manifest-path packages/measure/Archon.toml
"$PROBE/archon" "$@" -p semver
"$PROBE/archon" "$@" -p semver
"$PROBE/archon" "$@" -p semver
"$PROBE/archon" "$@" -p telos-semantic
```

With [the benchmark copier](../../../../../scripts/archon_check_benchmark.py), use `copy_package_closure` for every locked member with `include_state=False` and a shared visited set. Also copy the root manifest, lock, `toolchain.toml` and `artifacts/universe.telosc`. The [command record](workspace-probes.json) gives the executable, image and both lock SHA-256 values, normalized paths, sample intervals, status and output excerpts. The first rejected command is recorded separately from the 25-member sample series. The setup command above regenerates only the disposable lock.

These observations establish paths and work candidates. They do not establish release cost or parity with HEAD. Other builds were possible on the host. The four attached profiles use different sampling intervals and exclude startup before attachment. Each row represents one process, with only its main thread counted. Do not compare sample counts across processes as durations. A new command process can still have warm files and package state.

## Cost of rereading the inputs

[Raw controls](workspace-reads.json) compare already enumerated paths with pinned bytes. They test how much of the proposed 50 ms budget a straightforward validation strategy might consume. The combined row was timed directly. The experiment uses Python and warm files on a development host. It establishes neither a Rust performance bound nor a command duration.

| Input | File reads | Logical bytes | Median of 24 trials |
|---|---:|---:|---:|
| CLI source directory | 19 | 111,806 | 0.55 ms |
| Ordinary source directories in the reduced workspace | 664 | 2,350,016 | 19.45 ms |
| All source directories in the original copy | 936 | 3,535,782 | 27.01 ms |
| Installed Universe file | 1 | 48,769,315 | 9.85 ms |
| CLI object and projection, twice each | 4 | 50,587,436 | 10.60 ms |
| Universe file, all 26 source directories and both pairs of CLI reads in sequence | 941 | 102,892,533 | 50.67 ms |

Prepare one immutable reference byte string per path and confirm equality before timing. Use [inventory](workspace-inventory.csv) order and sorted source paths per member. The moved Universe directory supplied the original source files. For each case, time a serial loop with `perf_counter_ns`. For each path open in binary mode, read the entire file, compare to the pinned reference and close. Rotate the six cases by one place each round, reversing order on alternate groups of six, for 24 rounds after one untimed pass. The record retains nanoseconds in execution order. Discard the measurement on a failed comparison.

The two main variables are file count and total bytes. Hundreds of small source reads took longer here than one much larger image read. Profile directory enumeration, opens, metadata, allocation, hashing, synchronization and validation in the actual compiler. The combined case includes only one modeled dependency and a broad source inventory. It excludes discovery, manifest resolution, locks, client startup, rendering and compilation. It is a stress case for a proposed design. [Whole-workspace planning](workspace.md#make-bare-archon-check-fast) should measure the actual distinct input set before choosing an optimization.

## Main thread by workload

| Selection | Exit | Interval | Total | Universe load | Semantic update | Body query | Downstream revalidation | Flow probe | Implicit iteration |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| CLI, named member | 0 | 5 ms | 3,206 | 415 | 2,473 | 2,121 | 1,613 | 746 | 665 |
| Measure, explicit member manifest | 0 | 5 ms | 2,210 | 953 | 1,102 | 459 | 48 | 5 | 0 |
| Semver, third check | 0 | 10 ms | 607 | 268 | 158 | 125 | 61 | 13 | 0 |
| Telos Semantic with a cold parser dependency | 65 | 15 ms | 3,787 | 176 | 2,771 | 2,333 | 1,739 | 860 | 727 |

**CLI.** The high revalidation count from the earlier standalone study persists. Of the 665 iteration samples, 527 occur in revalidation. Of 746 flow samples, 589 occur there. Flow and iteration overlap in 132, giving a union of 1,279. Removing a redundant body pass can save both kinds of work. Remeasure the remaining opportunities after changing the scheduler.

**Measure.** Loop optimization alone has little leverage here. In the update, 124 samples contain `aggregate_structural_fingerprint` and 67 of those include `declaration_surface_product_fingerprint_with_routes`. The corresponding CLI counts are 98 and 70. First determine which requests repeat for a single admitted immutable owner. The profiles cannot distinguish unique keys or the share actually cacheable. Measure also has 127 samples containing `publish_validated_product` across the whole command. Attribute allocations and retained bytes separately before changing ownership.

**Semver.** Both preceding checks succeeded. On the third check 89 samples include `build_single_library`, of which the prior loader accounts for 77. A further question is how much of the same artifact the root independently admits. All 158 semantic update samples are under the root check. The ordinary output still says `compiled cli`. It cannot distinguish a reused prerequisite from a source rebuild. Count those outcomes inside the builder.

**Telos Semantic.** The first diagnostic was `error[match.coverage-blocked]: match analysis could not establish executable coverage` at [context.telos, line 153](../../../../../packages/telos-semantic/src/checking/context.telos#L153). Of 2,771 update samples, 739 were in the prerequisite build and 2,032 in the root check. All 727 iteration samples belong to the root. Retain the failing case to compare diagnostic spans, order and exit code on matched controls. Investigate any changed baseline separately. A shortened path to an error cannot qualify a faster successful check.

## Inside the Universe loader

[Loader samples](universe-profiles.csv) filter the same main-thread profiles to `load_universe_telosc_with_input` and record selected frame substrings **below** that call. Empty flag sets remain in the denominator. The last column counts the union of semantic import, query reconstruction and executable validation. Callable import and provenance are nested examples and must not be added again.

| Probe | Loader | Semantic import | Callable record import | Query reconstruction | Executable validation | Executable provenance collection | Union of the three stages |
|---|---:|---:|---:|---:|---:|---:|---:|
| CLI | 415 | 179 | 86 | 37 | 125 | 64 | 341 |
| Measure | 953 | 401 | 167 | 164 | 225 | 116 | 790 |
| Semver repeat | 268 | 103 | 45 | 26 | 80 | 39 | 209 |
| Telos Semantic, failed | 176 | 65 | 30 | 14 | 62 | 36 | 141 |

Within Measure's 164 reconstruction samples, 76 include `product_and_fingerprints`, 41 include `sort_unstable` and 21 include `clone_loaded_query_key_with_allocation_budget`. The sort count is only two of 37 on CLI. Measure has 87 loader samples including `run_provenance`, with 36 also including `to_vec_in`. A vector copy frame does not identify the exact item copied. Confirm the sites using allocation counts. These observations motivate [four changes to admission](packages.md#reduce-work-inside-one-admission) and cannot show how much time each will save.

## Two projection callers

The [implicit iteration resolver](../../../../../telos-semantic/src/checker/iteration.rs#L340) proves a conformance, normalizes two associated types and proves a second conformance. The debug binary distinguishes those direct calls by the return offset on the parent frame. The two normalization callers have the same direct child symbol. These offsets are specific to this binary.

| Return offset | Observed child | CLI | Telos Semantic, failing |
|---:|---|---:|---:|
| 2168 | `iteration::prove` | 219 | 226 |
| 2824 | `iteration::normalize_projection` | 183 | 225 |
| 3040 | `iteration::normalize_projection` | 207 | 203 |
| 3512 | `iteration::prove` | 56 | 73 |

Of the 390 CLI samples under the two normalization callers, 387 include selected conformance normalization, 378 include a proof with context, 322 include exact head instantiation, 150 include exact requirement normalization and 67 include a flow probe. These counts overlap. Even deleting both callers entirely could remove only 390/3,206 or 12.2% of these main-thread samples. The proposed [reuse of a completed witness](semantic-patches.md#use-one-selected-iterate-witness) can remove only some of that work. The bigger opportunity is to avoid the second body traversal when the input it awaited has stabilized.

## Package state on a repeated dependency check

Inspect the CLI prerequisite before Semver's first invocation and after each of the first two. Limit the snapshot to the index, generation manifests, current pointers, objects and `.telosc` files. Read every selected file for its length and SHA-256. Compare inode and modification time. The [record](workspace-probes.json) stores the first snapshot and differences on the second, with `null` for disappearance.

| CLI file | After first check | After second check |
|---|---|---|
| Staged candidate | 12,646,859 bytes | Gone |
| Immutable object | 12,646,859 bytes | Same content, inode and mtime |
| Debug projection | 12,646,859 bytes | Same content, inode and mtime |
| Current pointer and manifest | 65 and 1,533 bytes | Same content, inode and mtime |
| `sources.idx` | 1,403 bytes | Different file hash, inode and mtime. Same SHA-256 for all bytes after the 16-byte header |

The first three payloads have identical hashes and distinct inodes. Their combined logical size is 37,940,577 bytes. This does not measure physical storage, bytes written by the OS or time spent waiting for durability. The index observation shows that the saved rows did not change. The [publication plan](publication.md) distinguishes eliminating a redundant write from weakening any current input check.

## How to audit the data

For the stack CSV, run macOS `sample PID duration interval_ms -file output` during the process. Use the first main-thread call tree above the totals. At each frame subtract its immediate child counts, emit any positive remainder with the frames on its path, and check that no remainder is negative and their sum equals the thread total. Keep a frame once per stack even under recursion. The CSV groups identical flags and resolver offsets, preserving multiplicity in `samples`. Split fields on `|`. Frame flags are symbol substrings except `dependency_fingerprint`, which matches a symbol suffix. To reproduce the two-caller subset, select offsets 2824 or 3040, then intersect with each named flag. Re-identify child symbols on every new build.

For the [inventory](workspace-inventory.csv), resolve path dependencies by canonical member path and actual package name. For example, `prolog` lives in `packages/telogue`. Use the 26-member lock before exclusion. The root manifest SHA-256 is `140cd0d073f782199525c9470898e197975f11df58bc22b7288d21764259bf7d`. Each member digest hashes the manifest first, followed by sorted files under `src` whose basename ends in `.telos`. For each, append the UTF-8 package-relative path, a zero byte and the raw SHA-256 of the bytes. Counts include hidden `.telos` markers and exclude tests outside `src`. This inventory describes the input shape. Only the compiler's declared source discovery can identify live source inputs. All 26 package digests reproduced against the isolated inputs. A later comparison found changes in the live Universe source tree during planning. The original inventory remains tied to the captured files. The 25 ordinary members still matched at that comparison. Refresh the digests before a new baseline.
