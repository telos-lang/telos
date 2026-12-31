# Making Telos checks and edits fast

Research and proposed work order · 29–30 December 2026 UTC · [checkout and observations](evidence.md) · [implementation owners](delivery.md)

Optimize the second `archon check` first. A new CLI process should be able to ask a compatible local compiler to validate the current inputs, print the ordinary result and exit without rebuilding the semantic world. On a private edit, keep the same compiler and run only the changed body and the work its result invalidates. Keep a fast, independent one-shot path for the first check, CI and machines without a resident compiler.

**First, reproduce two failures in the existing in-process checker on a matched build.** In the available debug example, Ecom took 105.85 ms for one unchanged request, then failed to find the canonical signature of `FiscalAmount.plus(_)` on an edit in another module. Measure returned `Initialized` twice on unchanged inputs. Qualify both sequences before investing in a worker. The public CLI still uses the ordinary builder.

**Treat bare [`archon check` at the repository root](workspace.md#make-bare-archon-check-fast) as a separate target.** The selection controls confirmed all 26 members at the root and only CLI inside its source directory. The retained prototype rejects workspace sources. Even after a worker decision, 26 independent requests would repeat much of the same work. Share preparation and validate the selected set in one request. [Warm input comparisons](workspace-evidence.md#cost-of-rereading-the-inputs) took 27.01 ms for 936 source files in Python, before any compiler work. Measure that cost in the actual implementation.

The [selected-member experiments](workspace-evidence.md) add four profiles, a [26-member inventory](workspace-inventory.csv) and [CLI prerequisite snapshots](workspace-probes.json). They used a 25-member copy because the copied Universe correctly failed the builtin-path check. Full workspace selection was verified separately. No successful whole-workspace check is claimed.

## Where to invest

Profiles of two successful checks explain why a single optimization will miss much of the goal. Of 831 samples from checking `packages/cli`, 576 were in semantic update. Of 231 samples from rechecking `printing-demo` after a run, 214 were in the Universe loader. The first workload calls for cheaper analysis of bodies and their proofs. The second needs a way to avoid repeating compiler startup. These are sampled debug stacks from different workloads. The [measurements](evidence.md) give the exact boundaries and limitations.

| Order | Investment | What the user should notice | Evidence and effort |
|---|---|---|---|
| 1 | [Keep a successful check alive](check.md) across invocations, with exact input validation and a [workspace adapter](workspace.md) | Unchanged checks avoid Universe reconstruction, dependency freezes and root providers. A failed edit preserves the previous success. | High potential on every repeat. Existing implementation and two observed failures. Medium for in-process repair, large for client and service. |
| 2 | [Avoid redundant body checks](semantics.md#schedule-a-body-when-its-inputs-are-ready) during initial analysis and convergence | First checks, real edits and test builds run fewer expensive body analyses | In the CLI member, 1,497 of 3,206 samples include both revalidation and body analysis. [Identify required passes](semantic-patches.md#reduce-analyzer-executions-first) before changing order. Large. |
| 3 | [Reuse closed iteration proofs and reduce loop replay](semantics.md#make-iteration-proofs-cheaper) | Faster source-heavy checks even on a cold machine | In the member profile, [two projection callers](workspace-evidence.md#two-projection-callers) account for 390/3,206 samples. Try scoped reuse first. Replacing loop transfer is large. |
| 4 | [Keep edits local](edit-propagation.md) through source discovery, transactions and publication | A private edit rechecks the changed body and only the readers affected by its new result | Existing deltas and pre-provider gates help. First real edit and edit history need separate measurement. Large. |
| 5 | [Lower cold admission and package costs](packages.md) without weakening validation | Faster first checks, dependency changes, explicit `telos check` and artifact startup | Three stages occupy [790/953 Measure loader samples](workspace-evidence.md#inside-the-universe-loader). Start with [repeat checks, key copies and import](packages.md#reduce-work-inside-one-admission). Indexed materialization and package pipelining are larger bets. |
| 6 | [Shorten test, run and dev startup](commands.md) | Selected tests and programs start sooner. Loose source can use a compatible compiler base. | Clear execution paths, incomplete timings. Start with one target, one VM and one inline input. Medium to large. |
| 7 | [Reuse work across compiler restarts](packages.md#reuse-after-a-restart) and across dependency implementation edits | Better performance on CI, worker eviction and branch switching | High upside on large dependency graphs. Prior import has already lost time on a smaller experiment. Very large, gated on cost and proof authority. |
| 8 | [Schedule independent work](packages.md#schedule-the-remaining-work) under a memory budget | Shorter cold critical paths on wide graphs | Width is measurable. Shared state, deterministic publication and memory can erase the gain. Defer body parallelism until redundant work is gone. |

Begin with [the first investigation](delivery.md#first-investigation). Use [T5–T21](delivery.md#implementation-sequence-after-attribution) for patch dependencies and acceptance. Begin T10 and T17 as soon as their traces are available, alongside the smaller changes. The order ranks likely user benefit. No estimates in this plan are measured speedups.

* Find the first rejected predicate on the second Measure call. Compare the library's discovered inputs to the full directory inventory. On Ecom, measure the [four artifact lengths read per dependency](check.md#fit-validation-into-the-client-budget) on a successful resume.
* On `packages/cli`, count exact conformance goals repeated by the two projections of a single `for` and by later passes. [Reuse one completed selection](semantic-patches.md#use-one-selected-iterate-witness) if duplicates dominate.
* On a private edit and a range shift, [compute each body fingerprint once](semantic-patches.md#compute-one-body-fingerprint-per-distinct-input). A provisional relocation currently computes six for two distinct inputs. On Measure, count [repeated immutable surface derivations](semantic-patches.md#memoize-immutable-aggregate-reads) before adding any cache.
* On `archon check -p semver`, [suppress unchanged source index writes](publication.md#avoid-the-index-rewrite) while still reading every source. On a cold build, [reuse the staged candidate](publication.md#publish-the-staged-candidate-once) if validation and crash recovery hold.
* On the tiny post-build check, count how many times Archon reads, admits and materializes the same bytes. The Universe path currently reaches the same [structural query validator](packages.md#validate-a-decoded-query-image-once) three times. Preserve the separate cross-section checks. On recording builds, count mutex acquisitions per event.

## Latency targets

These are proposed release targets for a local SSD, an idle eight-core Apple Silicon reference host, offline paths, the same compiler and a valid toolchain. Report package size and dependency count. Publish a second host separately. A fresh CLI can have a warm server. Always label both. Checks include client startup, output and exit. For execution, report both startup and full elapsed time.

| Operation | Proposed median | Proposed p95 | Boundary |
|---|---:|---:|---|
| Unchanged `archon check` or explicit `telos check`, compatible resident compiler | ≤50 ms | ≤100 ms | New client through exit, including input validation. Score member, bare workspace and explicit input separately |
| First and later private edits, Measure / CLI | ≤100 ms | ≤200 ms | Separate populations, no hidden warm-up |
| First and later private edits, Ecom | ≤200 ms | ≤350 ms | Include transitive freshness checks |
| Post-build check, fresh process without a server, small package | ≤250 ms | ≤500 ms | Fully validated one-shot result |
| First small source check without a server or package state | ≤500 ms | ≤1 s | Include Universe admission, exclude building the toolchain |
| First large cold graph, Ecom and façade | ≥2× faster than matched control | No regression | Full process, measure each graph independently |
| Unchanged run, one selected test, or dev run with a warm compatible base | ≤150 ms | ≤300 ms | To first guest instruction or test entry, then report full exit independently |
| Dev check of a small valid snippet with a warm compatible base | ≤75 ms | ≤150 ms | Full request through exit |

Use [the measurement protocol](measurement.md) to decide whether a candidate ships. Include ineligible requests and cold fallback in a separate all-requests distribution. A feature that only accelerates a hand-picked hit cannot satisfy the command goal.

## Reading order

1. [What ran and where time went](evidence.md) separates successful checks, failed controls, sampled stacks and older releases. [Workspace profiles](workspace-evidence.md) split root and prerequisite work.
2. [Exact and edited checks](check.md) covers the retained owner, validation, service boundaries and workspace expansion. [Member checks](workspace.md) give the selection, resolution and root-prior steps.
3. [Semantic compilation](semantics.md) covers provider scheduling, proof reuse, flow, incremental source updates and publication. [Provider changes](semantic-patches.md) and [edit propagation](edit-propagation.md) give implementation boundaries and differential tests.
4. [Package and artifact work](packages.md) covers admission, durable reuse, lowering and parallelism. [Publication](publication.md) covers the filesystem and admission changes.
5. [The four command families](commands.md) maps dispatch and preserves the distinct command contracts. [Command experiments](command-patches.md) cover the next implementation steps for each driver and the instrumentation shared by both.
6. [Instrumentation and acceptance](measurement.md) defines the workloads, clocks, counters, comparisons and stop rules.
7. [Execution order and tickets](delivery.md) gives the work units, dependencies, tests and conditions for wider changes. [Research notes](research.md) explain which techniques transfer from other compilers.

This directory is a proposal under [optimization](../README.md). It changes no command, default, artifact format or ticket status. The [specification index](../../../../spec/README.md) governs behavior. The [existing incremental audit](../compiler/incremental/ACCEPTANCE-AUDIT.md) and [ARTF003](../../../../implementation/ARTF003-incremental-compilation/STATUS.md) retain their own history and acceptance criteria.
