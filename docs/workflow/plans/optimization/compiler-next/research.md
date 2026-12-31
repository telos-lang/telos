# What to borrow from other compilers

[Priority order](README.md) · [Telos measurements](evidence.md) · [Qualification](measurement.md)

These precedents explain why particular experiments are worth running. Their results do not predict a Telos speedup. Each proposal below names a Telos case that can disprove its usefulness.

## Keep the dependency model precise

**Choose what must run before deciding how to schedule it.** Mokhov, Mitchell and Peyton Jones separate the scheduler from the mechanism that determines whether rebuilding is necessary. Their treatment of dependency traces and early cutoff makes a useful distinction between a changed input and a changed result. [Build Systems à la Carte](https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf)

Apply that distinction to [body convergence](semantics.md#schedule-a-body-when-its-inputs-are-ready). Count why each body executes on the first check. If the same callable runs twice because its inferred result genuinely changed, optimizing the queue cannot remove both executions. If a stable declaration triggers hundreds of readers before the compiler checks whether the result changed, move that comparison earlier. Repeat with a static reader where the body itself is an input.

**Record reads at the point of use.** Skyframe documents how filesystem access outside its dependency mechanism bypasses incremental invalidation. It also describes how a recomputation producing an equal value can stop propagation. [Bazel Skyframe](https://bazel.build/reference/skyframe)

At the Archon boundary this includes directory entries, ancestor manifests, package markers, framework receipts and previous absences. At the semantic boundary it includes candidate searches with no result. Compare [replayed discovery](check.md#put-validation-before-parsing) with the ordinary resolver under same-length replacements, new files and a newly visible conformance. Include the read cost of proving equality. A fast watcher can prioritize checks, but a lost event cannot authorize a hit.

**Follow control flow when validating dynamic reads.** The Rust compiler replays dependency checks in their original order. A changed controlling result can make the remainder of a previous path obsolete. [rustc incremental compilation](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html)

For a Telos query that first selects an overload and then asks for its witness, change the overload set and delete the former witness. The new check must observe the new choice without demanding the old witness. Test this with both a successful and a failed replacement. Where existing observations are an unordered set, restrict them to side-effect-free equality checks or invalidate conservatively. Require a separate decision before changing the persistence contract.

**Distinguish a confirmed result from an available typed value.** Rust's persistent query implementation uses stable key fingerprints across processes, stores selected results, and accounts for entries that were valid but never loaded during the last build. It discusses avoiding redundant hashing of large collections when smaller projections carry the useful fingerprints. [rustc incremental compilation in detail](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html)

For [checked-body acquisition](packages.md#pay-only-for-recoverable-work), report validated evidence, available values and actual provider entries separately. Run build A, edit unrelated B, evict, restart and read A. Count the cost of keeping A, including relocation, memory, validation and rewriting. Avoid eagerly loading every green body just to keep it available. For large maps, compare fingerprints of changed projections with the cost of scanning the parent, while preserving every contract that reads the parent.

## Draw useful boundaries around change

**Summarize declarations separately from bodies.** rust-analyzer uses an `ItemTree` that captures declarations and remains stable under body edits. [rust-analyzer architecture](https://rust-analyzer.github.io/book/contributing/architecture.html)

Apply the idea first to a private Telos body with a stated result type. Measure how many hierarchy and signature providers still run. Then change a public declaration whose return is inferred or a helper used by a static definition. A textually unchanged header no longer suffices. Record those body-dependent facts in the [existing semantic products](semantics.md#source-and-declaration-boundaries). Keep location changes available for diagnostics even when declaration meaning stays equal.

**Track sets as well as individual selections.** Swift's dependency design distinguishes named members, broader member-set changes and nominal dependencies. Its driver considers which additional files become necessary as dependency information arrives. [Swift dependency analysis](https://github.com/swiftlang/swift/blob/main/docs/DependencyAnalysis.md), [Swift driver](https://github.com/swiftlang/swift/blob/main/docs/Driver.md)

For an unchanged Telos call, adding a visible method, changing an inherited member, or introducing a stronger witness can alter selection even when the former winner remains. Compare a selector bucket with exhaustive lookup before changing invalidation. Include missing, ambiguous, rejected and dynamically routed cases. Measure widening when a dependency is uncertain. Overly broad invalidation can be a safe starting point if the reason is recorded.

**Give dependent packages the smallest sufficient interface.** TypeScript project references allow a project to consume declarations emitted by its dependencies. Cargo can start dependent compilation as soon as sufficient Rust metadata is available. [TypeScript project references](https://www.typescriptlang.org/docs/handbook/project-references.html), [Rust 1.38 build pipelining](https://blog.rust-lang.org/2019/09/26/Rust-1.38.0/)

Two different Telos experiments follow. First, measure reuse across a dependency edit under current, independently admitted [semantic observations](packages.md#separate-implementation-edits-from-interface-changes). Second, on a chain, try [starting an eligible consumer](packages.md#schedule-the-remaining-work) while its dependency finishes executable work. A Telos consumer may need static definitions, generated members, open-world proof, attributes, framework bindings or runtime availability. Keep the full dependency path whenever those needs remain unresolved. Inject a late producer error and prove that no dependent result escapes.

**Prove when a group of reads cannot have changed.** Salsa tracks verification and change across revisions. Zinc narrows recompilation by the names a consumer used while retaining broader inheritance dependencies. Roslyn lets intermediate results use their own equality comparisons. [Salsa validation](https://salsa-rs.github.io/salsa/plumbing/maybe_changed_after.html), [Zinc recompilation](https://www.scala-sbt.org/1.x/docs/Understanding-Recompilation.html), [Roslyn incremental generators](https://github.com/dotnet/roslyn/blob/main/docs/features/incremental-generators.md)

The [edit propagation experiments](edit-propagation.md) apply these ideas separately. Use a stable admitted base to test cheaper verification. Change a losing candidate's guard to probe lookup completeness. Recompute an intermediate product whose value stays equal while its read set changes. Revoke authority within one revision to test whether a version summary is too coarse.

## Cut startup and observation costs

**Retain the compiler with bounded state.** Bazel's worker documentation describes reuse across invocations, worker identity, repeated initialization, independence of requests and the memory trade-off of running several workers. [Bazel persistent workers](https://bazel.build/remote/persistent)

Try one serialized compatible project owner first. Interleave edits across two projects and switch options and limits. Compare those answers with isolated processes. Evict one owner and measure the next command. A [private worker](check.md#a-private-worker-after-the-gate) that warms quickly but exhausts memory after a few projects needs a different retention policy. A fast inner hit must still survive real client startup, input validation and queueing.

**Materialize on demand only after validation.** Clang's serialized AST uses indexes to reach selected declarations and other data without reconstructing the entire AST when opening a file. It reports how much was actually read. [Clang PCH internals](https://clang.llvm.org/docs/PCHInternals.html)

Record fractions validated, decoded, allocated and used per [Universe table](packages.md#admit-once-and-measure-what-is-actually-consumed). Prototype a single high-cost table whose readers touch a small fraction. An unused corrupt row must still produce its required load error. Reject the design if proving validity, pinning backing data and serving first accesses costs more than the eager implementation.

**Bound parallelism by useful work.** The Rust compiler's parallel design addresses synchronization around shared data, concurrent requests for the same query and cycle detection. [Parallel rustc](https://rustc-dev-guide.rust-lang.org/parallel-rustc.html)

Compare a chain to a diamond before adding more threads. Use isolated package nodes before mutually dependent bodies. Record the time spent waiting on locks and duplicate dependencies. Choose the smallest worker count that delivers the improvement within the memory limit. Preserve deterministic identities and failure order through retries and cancellation.

**Treat the observer as a workload.** Perfetto describes batching trace packets in memory, moving them into central buffers, flushing and the circumstances under which events can be lost. [Perfetto buffers and data flow](https://perfetto.dev/docs/concepts/buffers)

For the [Telos recorder](measurement.md#make-the-recorder-cheaper), try local summary counters before batching detailed traces. Stress a short request after a long one, nested workers, tiny buffers and forced cancellation. A missing event must be distinguishable from zero executions. Compare command times with tracing disabled independently of improvements to report generation.

**Replicate the right unit.** Kalibera and Jones show how variation at different levels of an experiment changes where repetitions are useful and how to report uncertainty about a performance difference. [Rigorous Benchmarking in Reasonable Time](https://kar.kent.ac.uk/33611/45/p63-kaliber.pdf)

A hundred calls to a single already-warm owner cannot characterize a hundred first edits. Repeat whole sequences under independent lifetimes. Pair the same fixtures and edit histories across variants. Publish [the distributions](measurement.md#how-to-decide) for first request, unchanged request, first real edit, later edits, eviction and failure recovery separately.
