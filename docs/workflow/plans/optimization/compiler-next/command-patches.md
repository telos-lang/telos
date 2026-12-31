# Changes to test discovery, launch, dev and instrumentation

[Command contracts](commands.md) · [Workspace checks](workspace.md) · [Acceptance](measurement.md#how-to-decide)

Use the same compiler optimizations across all applicable commands. For short tests and runs the [earlier profiles](evidence.md#main-thread-profiles) put Universe load and VM construction first. For larger test sets the next opportunity is to stop paying for the same test world at every target. Keep command selection and test identity visible in every trial.

## Discover a test world once

[The workspace runtime filter](../../../../../archon/src/cli.rs#L6819) calls [`has_runtime_targets`](../../../../../archon/src/cli.rs#L5714). [Collection](../../../../../archon/src/cli.rs#L5978) calls it again, enumerates the topology, then resolves each integration name with [`select_named_target_at`](../../../../../archon/src/target.rs#L123). That helper can rediscover the topology, collect the names and search again. For a default runtime selection with `N` integration targets and no explicit lib, bin or named test selector, the shown workspace path can call `test_topology` `N + 3` times for a member that reaches every step. This count excludes other callers and earlier exits.

[Topology construction](../../../../../telos-modules/src/testing.rs#L56) builds unit variants, decides whether a tests world is needed, checks collisions and sorts targets. With autodiscovery it can probe for roots and then enumerate the directory. The [target inventory](test-worlds.csv) uses the same files as the [workspace profiles](workspace-evidence.md). The table models directory scans. It records no test executions.

| Member | Integration candidates | Topology calls in that path | Source files in the world | File visits if each integration target scans once | Logical source bytes across those scans |
|---|---:|---:|---:|---:|---:|
| `telos-semantic` | 25 | 28 | 26 | 650 | 5,176,450 |
| `weave-composable-api` | 23 | 26 | 30 | 690 | 3,795,690 |
| `telos-parser` | 7 | 10 | 8 | 56 | 605,633 |
| `state` | 7 | 10 | 8 | 56 | 142,373 |
| `cli` | 1 explicit | 4 | 16 | 16 | 33,891 |

Reproduce with each manifest's effective tests directory. For the first four members count top-level `*.telos` files and directories containing a `.telos` marker, excluding the world marker, `source` and `source.telos`. Confirm actual inferred names and collisions with Archon. For [CLI](../../../../../packages/cli/Archon.toml), `autotests = false` leaves one explicit target despite many files. Count the scanner's recursive [source names](../../../../../telos-common/src/source_layout.rs#L33) under the world, skipping hidden and `target` directories. Multiply files and bytes by target count. A directory such as State's `support` can be a target candidate regardless of its name. The CSV records candidate filenames before eligibility checks. Its digest uses the [same per-path encoding](workspace-evidence.md#how-to-audit-the-data) with the manifest first, then the sorted test-world files.

1. Instrument topology calls, directory enumerations, entries, allocations and selected targets. Compare one named integration test, all integration targets, explicit lib, explicit bin, source-only, no-run and mixed lanes. Confirm which early returns deliberately avoid topology work.
2. Return the existing `PackageTestTopology` with the default runtime selection and pass it from workspace filtering into catalog collection. Use the owning [target constructor](../../../../../archon/src/target.rs#L74) on each already selected target. Preserve declared versus inferred provenance, normalized collision detection, ordering, paths, entry namespace, unit variants and explicit target errors.
3. Keep a single command-scoped discovery view with an explicit policy for changed directory observations between selection and build. Fall back to ordinary discovery on inconsistency before execution. Never use a previous invocation's unverified list. Retain the lazy avoidance of an unused default test namespace. Test physical-name collision, an added marker, `autotests = false`, a custom tests world and a malformed source fixture.
4. Verify identical target order and case IDs. Require at most one successful default topology construction per stable member view on the new path. If elapsed time is small, ship only with a clear maintenance or scaling justification. Do not present this as the main explanation for a slow one-test command.

## Reuse common compilation across test targets

[Overlay plans](../../../../../archon/src/build.rs#L305) share a source directory but carry distinct entries. [The builder](../../../../../archon/src/build.rs#L728) assembles the production library and dependency artifacts for the overlay. [The engine request](../../../../../telos-core/src/toolchain/execute.rs#L111) scans the source root. [Profile construction](../../../../../telos-core/src/toolchain/execute.rs#L398) includes target and entry. Consequently, a single file edit can affect the whole-directory input to multiple independent target profiles. Distinguish the conservative build key from the semantic closure of any one entry.

1. Record each target's directory, profile, ordered dependency identities, files read and parsed, imports reached, sources shared with the preceding target, package admissions, analyzed callables, emitted modules, catalog rows and first execution time. Compare a private edit in one entry to an edit in common support. Include another target containing a compile error even when the case filter excludes its tests.
2. First share one validated immutable dependency base between targets in the same request. Key it by ordered aliases and origins, test framework and capability, Universe, compile options and validation limits. Keep unit variants and integration worlds separate. Compare the existing builder's path/digest reuse with actual decoder and materializer counts before changing anything.
3. Prototype a coherent source snapshot per effective world. Record exact bytes for each source and marker. Include its kind and path in the inventory. Derive the same ordinary per-target fingerprints from it. Preserve the current per-package lock and state checks and revalidate mutable authority before publication. If independent lock windows allow target inputs to change, reuse only independently verified immutable content and perform the normal scan. A single early directory scan alone is insufficient.
4. Share parsed units under matching source identity and grammar settings. For common imported modules, compare their resolved edges, owner, test-world visibility, entry dependence, mode, static inputs and framework availability before sharing any semantic product. Begin with a common support module consumed by two integration roots. Each entry still selects its own reachable graph, validates its own errors and produces its own catalog and executable. No merged test program or shared mutable inference store.
5. A more ambitious change is to replace whole-directory invalidation for a target with verified reachability and complete negative lookup evidence. Require a separate build-key and compatibility decision before changing that frontier. Recreate a previously absent module, change a marker, add a target with a colliding name and edit unreferenced versus shared support. Compare current and revised selection, diagnostics, exact bytes where deterministic, future history selection and cold results.
6. Keep [source fixtures](../../../../../archon/src/source_test/extract.rs#L20) on distinct synthetic roots. Reuse immutable toolchain and verified prefixes only. Preserve remapped source offsets, expectations and negative diagnostics. Keep unknown-ID validation across all selected catalogs before the first guest or any history mutation. Use [unknown ID](../../../../../archon/tests/vertical.rs#L1314), [cross-lane sharding](../../../../../archon/tests/vertical.rs#L1417) and [isolation](../../../../../archon/tests/vertical.rs#L798) as controls.

For a two-target case, demonstrate two entry checks and two independently correct catalogs while eliminating at least one measured duplicate preparation. Then increase the number of targets at fixed common support size and increase support size at fixed target count. Count work per shared input and per selected case. Verify `--no-run` still stops before the runtime catalog load on its current path.

## Load explicit artifacts and launch once

### Explicit check

[`parse_artifact_spec`](../../../../../telos-cli/src/input.rs#L55) can read and parse a dependency to derive its digest when omitted. [Graph realization](../../../../../telos-core/src/toolchain/execute.rs#L680) reads and parses the named dependency again. Instrument implicit versus explicit digests with direct and transitive inputs. Carry an optional checked buffer from preparation only after an authority review, or reuse the validated parse once the bytes are independently confirmed equal. Keep validation order for malformed specs, wrong supplied digests, absent files and incorrect namespaces. [`prepare`](../../../../../telos-cli/src/input.rs#L103) already passes the loaded Universe onward. Do not count another Universe load without observing one.

### Archon run

The first control needs an existing executable whose guest produces no output. Compare [publication handoff](publication.md#carry-one-verified-input-to-the-next-consumer) to the [ordinary supervised load](../../../../../archon/src/cli.rs#L4227). Keep a verified executable and compatible prefix only until launch. Reject a changed destination, dependency replacement, compiler-only artifact or missing capability. Preserve setup of launch context, output, host variables, events and cancellation before installation. Never retry after execution may have begun.

### Telos run

[The explicit runner](../../../../../telos-cli/src/input.rs#L250) checks executable capability and snapshots launch inputs. Test the same portable bytes with source access denied. Compare the same arguments, stdout, stderr, exit, thrown error, module initialization count and time to first guest instruction. A change that only avoids Archon's build work cannot explain a change here.

### Fresh VMs

In [bootstrap](../../../../../telos-core/src/artifact/materialize.rs#L95), time topology, native origins, metadata, stable declaration identities, constants, module linkage, executable installation, routes and final verification separately. First move decoding of selector spelling into an immutable per-image description. [Class finalization](../../../../../telos-core/src/vm/api.rs#L368) currently gathers method selectors, copies inherited buckets and decodes names. Intern names in each VM, preserve superclass order and rebuild on reopen. Compare distinct selector spellings to total decodes. If inherited bucket copies dominate instead, investigate sharing immutable bucket prefixes with local overlays under the owning VM contract.

### Test isolation

Compare one, two and sixteen VM-isolated entries with explicit shared execution. [Direct V2 execution](../../../../../archon/src/cli.rs#L5062) already holds a loaded target. Reuse only prepared immutable data across VM construction. Preserve fresh roots, heap, globals, output, host variables, deadlines, launch arguments and per-test reporting. Keep subprocess isolation and child verification. Test opposing environment values, a failed initializer, cancellation and a mutation in the first test that must be invisible to the second.

## Make dev analysis pay for one compatible base

1. Use one inline `dev check` as the first comparison. Separate [selection and diagnostic rendering](../../../../../telos-cli/src/dev.rs#L357) from parsing, Universe seeding, semantic analysis and teardown. Compare ordinary analysis and the [availability-aware analyzer](../../../../../telos-core/src/modules/compile.rs#L3234) on identical input and authority. This helper is crate-private. Expose any qualified path through the owning core API. Do not duplicate compiler setup in the driver.
2. Compare a literal, an implicit iterable, a generic call, an unknown selector, invalid syntax and a disallowed inline import. Vary a native availability fact. Confirm diagnostic order, cause, span, JSON lines on stdout and text on stderr. Preserve source mode and strict stale-image failure. If the image lacks equivalent authority, measure reuse within source mode independently.
3. For a compatible base, measure first snippet, same snippet, one changed byte, a failed snippet, repair and an unrelated snippet. Retain only compiler-owned immutable inputs first. Reset local declarations, inference state, control and diagnostics for each synthetic entry. For files, repeat ownership classification after an ancestor manifest or package marker changes.
4. [`dev run`](../../../../../telos-cli/src/dev.rs#L195) and check select directories and inline input differently. Preserve those entry contracts. Measure Debug, Release and Unchecked separately where supported. Keep lowering and execution in the requested mode. Count exactly one guest entry per requested successful execution, even for identical source. Syntax-only commands continue to avoid semantic bootstrap.

## Account for two independent instrumentation costs

**Ordinary semantic metrics.** The [body query](../../../../../telos-semantic/src/db/query.rs#L7887) takes a start timestamp without a recorder feature guard. [Timed reuse](../../../../../telos-semantic/src/db/query.rs#L488) records elapsed time. [QueryMetrics](../../../../../telos-semantic/src/db/metrics.rs#L140) updates mutex-protected maps for timing and invocation counts. [Canonical source build metrics](../../../../../telos-semantic/src/canonical_image.rs#L1888) consume snapshots of these values. Compiling out the optional recorder does not remove these costs.

1. Count calls, lock contention, clock reads and snapshot requests by query kind in a diagnostic build. Measure the unmodified release separately. The member samples show few direct timing frames. Require evidence before redesigning an interface for a small fixed cost.
2. First preserve all metrics and replace one hot map with per-kind numeric slots if measurement supports it. [`QueryKind::ALL`](../../../../../telos-semantic/src/db/key.rs#L359) enumerates the kinds. Define a checked total mapping and preserve names, absent versus zero entries, overflow behavior, concurrency and snapshot consistency. Construct ordered maps on snapshot. Compare atomics with request-owned aggregation where readers can tolerate deferred visibility.
3. Make clocks optional only after auditing all compatibility callers and defining an explicit disabled result. Never represent missing data as a measured zero. Test observers reading during an update, failed and cancelled queries, and counter continuity across revisions. Verify counts against actual provider entries.

**Optional recorder.** [Context propagation](../../../../../telos-observability/src/context.rs#L40) can clone thread-local context and [the recorder](../../../../../telos-observability/src/recorder.rs#L84) locks shared state and owns string keys. Inactive, summary and detailed execution need different checks.

1. Gate formatting, attribution, environment lookups and timestamps at the caller. For a long-lived process snapshot explicitly request-scoped tracing choices at entry. Audit process-global switches separately. Never leak one request's tracing or budget configuration into another.
2. Aggregate a single high-frequency summary counter per worker, then one query-kind metric. Preserve arbitrary query names through a fallback path. Merge each worker once before the parent snapshot, including early return and unwind. Preserve saturating totals and chronological span relationships. Keep detail optional and bounded.
3. Compare report schema, known event counts, parent/child placement, nested requests, multiple workers and a cancelled request followed by a successful one. Include serialization and output time. Use the [overhead budgets](measurement.md#make-the-recorder-cheaper). If disabled release time is flat but trace time falls, report a trace-only improvement.
