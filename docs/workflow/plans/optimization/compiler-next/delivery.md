# Implementation order and decision gates

[Ranked opportunities](README.md) · [Observed failures](evidence.md) · [Measurement protocol](measurement.md)

This is a proposed work order. Existing tickets own the acceptance criteria. [T0157](../../../tasks/closed/opt.compile.archon.exact-noop-root-check.md) covers the exact build-backed check. [T0238](../../../tasks/planned/opt.compile.retained-check-worker.md) remains gated. [T0177](../../../tasks/open/opt.compile.archon.typed-check-prior-acquisition.md) owns changed-source acquisition. None of those statuses changes here.

Begin by making two actual package sequences reliable, while measuring the first-check bottleneck independently. A client and server can wait. The cold semantic and admission experiments remain worthwhile if the worker decision is negative.

## First investigation

**Objective.** Know the first cause of both retained failures on a matched build, the cost of an eligible repeat, and the largest avoidable work on a first check. This investigation can finish with a rejection of a hypothesis. A passing exact hit alone cannot finish it.

### T1 · Pin and reproduce

Use [the release procedure](measurement.md#establish-comparable-binaries-and-inputs). Build one ordinary and one recording configuration of the same source, including the retained example. Verify roles and producer compatibility. Pin the Universe before copying fixtures. Use one simple successful library, one library with an unexposed sibling binary, Measure, CLI, printing-demo and Ecom. Keep a standalone copy and a workspace control. Include `archon check -p cli` and `-p semver` immediately. [The copied-Universe control](workspace-evidence.md#scope-and-reproduction) explains why a portable artifact in an arbitrary workspace copy cannot reproduce repository manifest authority.

Run the exact ordinary and retained sequences before adding instrumentation. Start with Measure, then Ecom. Record the first differing disposition, exit, error, source and owner. Repeat a successful sequence under a fresh owner. If the matched binary already passes, keep that sequence as a regression and retire the old failure as a historical binary observation. Do not patch a hypothesis that does not reproduce.

**G1.** A saved manifest, full command, fixture edit, expected oracle and result identify each remaining difference. If a fixture also fails cold, isolate that failure under [T0042](../../../tasks/open/opt.semantic.package-correctness-blockers.md). Continue timing a valid control. The original case stays in the comparison.

### T2 · Identify the rejection on unchanged Measure

Instrument [StandaloneCheck::check_cancellable](../../../../../archon/src/build/retained.rs#L226), [resume_if_current](../../../../../telos-core/src/toolchain/execute/retained.rs), [CheckClosure::resume](../../../../../telos-core/src/modules/package_executable.rs#L233) and [same_raw_sources](../../../../../telos-core/src/modules/package_image.rs#L165). Give each guard a distinct reason in the existing recording path. Include the attempt number and whether expensive work already ran. Aggregate exact hits and misses even when no recording detail is requested in a diagnostic experiment. Keep ordinary timing free of new logging.

Compare the first failure on library-only, library-plus-bin, marker addition, target switch and a reachable new file. Correct the guard at the layer that owns the decision. If discovery is the cause, first use ordinary discovery as the equivalence control and then prove the [input transcript](check.md#put-validation-before-parsing). Preserve changed authority, damaged projection, retry and error behavior. Include same-stat byte replacements in the toolchain, root and dependency.

**G2.** The unchanged production target reaches `Exact`. A real edit reaches `Updated` when supported. The following unchanged call is exact. Each changed target or unsupported input follows its documented ordinary or reinitialization path. The original invalid executable still fails. No extra output or state appears for a successful root check.

### T3 · Isolate the first changed Ecom producer

Reproduce the example edit in the [ignored vertical test](../../../../../archon/tests/vertical.rs#L1840). Compare the admission prefix, module contribution changes, signature table and body queue for `fiscal.FiscalAmount.plus(_)` as described in [the investigation](check.md#ecom-loses-a-signature-on-the-first-edit). Reduce the first divergence to the smallest semantic fixture preserving project, owner and signature identity. Keep the full Ecom check as the integration test. A missing canonical signature is a semantic failure. Never satisfy the test by discarding the method or rerunning the edit cold behind an `Updated` label.

**G3.** Require the complete five-step sequence, invalid edit followed by repair, deletion, cancellation, one dependency change and generation rollover. Compare with fresh diagnostics and products at each step. If an architectural contract needs to change, record the first divergence and decision required in the owning checkpoint before further work on it.

### T4 · Decide which work can disappear

Use [T0090](../../../tasks/open/opt.compile.qualification-baseline.md) and [T0043](../../../tasks/open/opt.runtime.observability-and-performance-qualification.md) to add only the missing counters. Use one known-work control for each counter. Capture per-body entries and their causes on CLI, proof duplication at one iteration site, and per-table admission and installation on a tiny build-backed check, test and run. Record a mixed session too. Compare instrumentation off, available but inactive, and enabled. Rank by absolute time on the request's critical path multiplied by observed frequency. Record the input mix alongside the ranking.

**G4.** The report separates necessary work, repeat work with identical inputs, work repeated after a real dependency change and unknown work. Give each high-cost unknown a discriminator. Use current timings to reorder the next experiments. The default first choices below follow [the exploratory evidence](evidence.md).

## What can proceed independently

| Order within each area | Smallest useful change or experiment | Continue when | Stop or redirect when |
|---|---|---|---|
| Repeated checks 1 | Replay exact validated discovery before parsing. Keep the semantic owner alive and compare the first edit too. | Exact requests avoid root capture, parser and all providers, including work deferred to the next request | Discovery cannot prove previously negative reads, or first edit pays a hidden cold restart |
| Cold semantics 1 | Count distinct closed goals at one `for`. Share one proven result between proof and associated projections if sound. | Positive and negative observations match, proof work and CLI wall time fall | Goals are distinct or budget behavior differs. Measure requirement instantiation or flow next. |
| Cold semantics 2 | Shadow the current body scheduler with a queue driven by actual producer changes | Every necessary execution and convergence result agrees, duplicate analyzer entries fall after accounting for maintenance | Executions are largely unique. Optimize those providers instead. |
| Cold admission 1 | Remove one demonstrated repeated validation or repeated relocation within a single admitted input | Malformed cases still fail at load, fewer rows or bytes are processed, and both short and large commands benefit | Composition context differs or most cost is first-use construction. Try one indexed table. |
| Orchestration 1 | Pass the engine's validated digest and pinned bytes through one freeze and one consumer | Fewer opens or decodes on a diamond, identical projection repair and no longer locks | Data is already shared or file authority cannot transfer. Keep normal validation. |
| Recorder 1 | Gate inactive work, then aggregate only a high-frequency counter locally | Exact totals, cancellation and attribution survive. Enabled and disabled overhead meet the proposed budgets. | Event loss or cross-request attribution occurs. Keep the current recorder for that mode. |
| Runtime startup 1 | Precompute immutable selector information for one bootstrap table | A fresh VM installs fewer repeated structures, ordered initialization and isolation agree | Closures, heap IDs or caller state would escape. Retain ordinary fresh construction. |
| Dev 1 | Compare the existing availability-aware image analyzer to matched source analysis | Diagnostics and entry semantics agree, including negative controls. The measured source startup falls. | Availability or source identity differs. Keep the source-backed path and investigate the owner. |

Treat each row as an independent change with its own performance comparison. The worker depends on T2 and T3. The semantic, artifact and recorder investigations can begin with T1 and their own T4 attribution. Use the results of small experiments before committing to the larger designs.

## Implementation sequence after attribution

T5–T21 describe proposed work inside this plan. They do not assign ticket codes. Use the dependencies in the second column to choose a first patch. Keep each comparison independent, then repeat on the combined build. The default priorities are end-to-end repeat latency, provider work on a first check and locality of a real edit. Work on cheap experiments while the larger authority decisions are pending.

### Make a repeat cheap

| Task | Start after | First change and owner | Evidence required before expansion |
|---|---|---|---|
| T5 | T1, index trace from T4 | Core [skips a healthy identical index save](publication.md#avoid-the-index-rewrite). Start with the CLI dependency of Semver. | Zero unchanged index writes and syncs. Same-stat changes still invalidate. Corrupt and truncated indexes still recover. |
| T6 | G2 and G3, verified discovery observations | Core [validates before parsing](edit-propagation.md#first-change-the-cost-of-discovery). Start with a library and an unreachable sibling. | Zero parser, linker and provider entries on the second successful exact call. Keep changed lookup, cancellation and failure cases. |
| T7 | T1 for measurement, T6 for retention | Archon [keeps workspace authority](workspace.md#preserve-the-ordinary-request-boundary) while testing one member in process, then one prerequisite. Expand to [one validated workspace request](workspace.md#make-bare-archon-check-fast). | Match selections and ordered output. Verify a leaf edit and a change to a shared prerequisite. A stale lock or invalid sibling still fails. A root build prior still gets its ordinary probe. |
| T8 | T4, separately from T5 | Core [publishes from staging](publication.md#publish-the-staged-candidate-once), then [hands verified input to one consumer](publication.md#carry-one-verified-input-to-the-next-consumer) in a second patch. | Independent crash and concurrent-writer evidence for the first change. Actual reads or decodes removed for the second. No weaker input validation. |
| T9 | T6 and the T0238 decision | Archon runs an opt-in [private check worker](check.md#a-private-worker-after-the-gate) for the qualified standalone case. Qualify the workspace separately after T7 under its own authority contract. | Fresh client through exit, valid recovery on eviction and transport failure, no re-execution of a semantic failure, bounded memory and measured ineligible population. |

**First decision.** Compare T5, T6 and T8 against direct ordinary commands and report their separate reach. Only T6 changes the cost of a check-only repeat within a live owner. T9 would make that saving accessible to a new client. A negative worker decision leaves T5, T8 and all cold compilation work useful.

### Reduce semantic cost on both sides of an edit

| Task | Start after | First change and owner | Evidence required before expansion |
|---|---|---|---|
| T10 | T4 provider counts | Semantic [traces repeated analyzer entries](semantic-patches.md#reduce-analyzer-executions-first), shadows one queue decision and suppresses a proven duplicate. | Count eliminated analyzer executions per callable. No changed convergence, missing waiters or shifted diagnostics. If most executions are required, prioritize T13. |
| T11 | T1 and fingerprint counters | Semantic [computes each distinct formal input once](semantic-patches.md#compute-one-body-fingerprint-per-distinct-input). Add owner-local iteration only when visits justify it. | At most one current calculation plus one retained calculation for the covered branch. Identical fingerprints, dependency observations and source relocation. |
| T12 | T4 immutable read attribution | Semantic [reuses successful aggregate derivations](semantic-patches.md#memoize-immutable-aggregate-reads) in a single admitted owner. | Fewer repeated same-key derivations with no new query roots. Dirty shadows, rollback and owner replacement remain correct. |
| T13 | T4 exact-goal comparison | Checker [reuses a completed selection](semantic-patches.md#use-one-selected-iterate-witness) between the two projections at one site. | Equal read sets, selected evidence, slots, resource outcomes and diagnostics. Stop if hit cost exceeds search cost. |
| T14 | T10 and T13 reprofile, or evidence neither applies | Checker [reduces nested flow probes](semantic-patches.md#avoid-checking-nested-loop-bodies-repeatedly) through cheaper context setup or one reusable transfer. | Fewer repeated statement checks or copies. Identical exits, weakening, terminal propagation and final publication. |
| T15 | T6 for package changes, T1 for isolated semantic fixtures | Modules stage one changed source. Semantic [limits propagation](edit-propagation.md#stop-propagation-at-the-product-a-reader-consumed) and [narrows reader searches](edit-propagation.md#spend-less-on-invalidation-itself). | One changed file parsed on a stable graph, zero unrelated providers on a private edit. Force a later change to a newly read dependency. |
| T16 | T12, T15 and evidence of expensive reuse checks | Semantic [verifies immutable groups](edit-propagation.md#skip-repeated-verification-of-an-unchanged-dependency-group) and measures transaction work as history grows. | No skipped invalidation in shadow. No history-dependent full copy. Conservatively discard summaries on uncertain mutation. |

**Second decision.** Compare the no-op, first private edit, tenth edit, signature change and cold check on CLI, Measure and Ecom. Report whether time moved into initial population, subsequent validation or teardown. T11 and T12 can proceed before queue policy changes. Do not sum individual speedups or overlapping stack shares.

### Remove costs shared by commands

| Task | Start after | First change and owner | Evidence required before expansion |
|---|---|---|---|
| T17 | T4 loader breakdown | Artifact and semantic owners [eliminate duplicate structural validation, redundant relocation and identity work](packages.md#reduce-work-inside-one-admission) in separate changes. Then try one indexed table. | Fewer materialized rows and lower full launch cost with unchanged rejection of malformed unused data. No service required. |
| T18 | T1 for topology, T8 for wider input transfer | Archon [discovers topology once](command-patches.md#discover-a-test-world-once), then core [reuses common test inputs](command-patches.md#reuse-common-compilation-across-test-targets). | Same selected IDs, errors, history, ordering and isolation. Two targets still build independently. Verify per-target and total time. |
| T19 | T4 guest boundary, T8 for handoff | Drivers [avoid repeated artifact parsing and optimize bootstrap](command-patches.md#load-explicit-artifacts-and-launch-once). Core compares [dev analysis bases](command-patches.md#make-dev-analysis-pay-for-one-compatible-base) separately. | One launch per requested entry, fresh VM state and equivalent diagnostics. Retain strict stale-artifact refusal and source-backed development. |
| T20 | T1 and a known event census | Semantic and observability owners [measure and optimize their separate counters](command-patches.md#account-for-two-independent-instrumentation-costs). | Same metrics where exposed, accurate totals on cancellation, no regression with recording off. Keep changes independent of compiler comparisons. |
| T21 | Current identity and capability decisions, measured remaining bottleneck | Compare [typed restart reuse](packages.md#pay-only-for-recoverable-work), [dependency interface changes](packages.md#separate-implementation-edits-from-interface-changes) and [bounded scheduling](packages.md#schedule-the-remaining-work) as separate investments. | Qualify only a design with net savings including admission and persistence. Report serial depth, peak memory and any deferred executable work. |

Use G5 for each proposed promotion. Keep ordinary first-request and ineligible traffic in the comparison even if the retained path meets its goal.

## Larger decisions

| Decision | Prerequisite and evidence | Owning work |
|---|---|---|
| Expose a retained check to new clients | G1–G4, independent admission review, capability rules, measured cost of no publication versus compiler-only publication, compatibility, race and eviction trials. Start with the narrow [private worker](check.md#a-private-worker-after-the-gate). | [T0238](../../../tasks/planned/opt.compile.retained-check-worker.md), [T0050](../../../tasks/open/opt.artifact.io-and-validation-reuse.md) |
| Eliminate avoidable analysis on first check | Cause counts and shadow comparison. Preserve deterministic settlement, iteration evidence, exhaustion and diagnostics. | [T0091](../../../tasks/open/opt.compile.pre-provider-query-gates.md), [T0039](../../../tasks/open/opt.compile.inference-and-proof-work.md), [T0140](../../../tasks/open/opt.semantic.goal-memoization.md), [T0081](../../../tasks/open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md), [T0082](../../../tasks/open/opt.semantic.probe-local-semantic-reuse.md) |
| Scale private edits by their actual reader set | First edit and later edit with unrelated modules multiplied. Compare changed syntax, absence, open-world lookup and static readers. | [T0092](../../../tasks/open/opt.compile.source-syntax-summaries.md), [T0093](../../../tasks/open/opt.semantic.open-world-candidate-buckets.md), [T0040](../../../tasks/open/opt.compile.static-evaluation-reuse-and-cost.md), [T0113](../../../tasks/open/opt.semantic.retained-session-delta-floor.md) |
| Remove transaction cost that grows with history | Isolate actual payload copies from shared handles. Prove rollback with held snapshots. Change the scheduler only if its copy dominates. | [T0131](../../../tasks/open/opt.semantic.semantic-db-transaction-delta-journal.md), [T0102](../../../tasks/planned/opt.compile.scheduler-delta-journal.md) |
| Reduce cold Universe and execution startup | Per-table cost and use, hostile inputs, capability decisions, VM isolation, separate installed and live-source modes | [T0050](../../../tasks/open/opt.artifact.io-and-validation-reuse.md), [T0134](../../../tasks/planned/opt.compile.lazy-semantic-import.md), [T0041](../../../tasks/open/opt.artifact.installation-and-runtime-projection.md), [T0114](../../../tasks/open/opt.semantic.live-universe-revisions.md) |
| Reuse typed work after a restart | Independent receiving authority, complete value relocation and positive economics at the [ACQ-040 through ACQ-044 gates](packages.md#pay-only-for-recoverable-work) | [T0177](../../../tasks/open/opt.compile.archon.typed-check-prior-acquisition.md), [T0094](../../../tasks/open/opt.semantic.callable-body-evidence.md), [T0095](../../../tasks/open/opt.semantic.body-value-reuse.md) |
| Handle dependency edits and wide graphs | Full current identity mapping and separate executable evidence. Measure critical path before increasing concurrency. | [T0178](../../../tasks/open/opt.compile.archon.dependency-change-classification.md), [T0049](../../../tasks/open/opt.compile.package-build-scheduling-and-incrementality.md), [T0106](../../../tasks/open/opt.compile.package-dag-locality.md), [T0051](../../../tasks/open/opt.bytecode.lowering-and-executable-footprint.md), [T0130](../../../tasks/planned/opt.semantic.parallelism-prerequisites.md) |

If the worker is declined or evicted frequently, put cold validation, dependency reuse and semantic execution ahead of transport. Continue to measure normal fresh processes. If the worker is accepted, qualify one standalone project before an additional project, workspace selection, explicit Telos input or dev input. A check-only service never gains the power to run tests or programs by implication.

## Focused verification for future patches

These are starting selectors for implementation, not results of this research. From a pinned checkout, execute only the selector that discriminates the current change. Use the pinned toolchain with `RUSTFLAGS=''` and `RUSTC_WRAPPER=''`. Keep Cargo jobs serial and confirm actual selection. The Ecom test is ignored and feature-gated. Its explicit invocation matters.

```sh
export RUSTFLAGS='' RUSTC_WRAPPER=''
cargo test -p archon --features perf-observability --test vertical standalone_check_revalidates_before_skipping_dependency_freezes -- --exact
cargo test -p archon --features perf-observability --test vertical standalone_check_ecom_retains_the_admitted_prefix_across_body_edits -- --ignored --exact
cargo test -p archon --test vertical standalone_check_rechecks_framework_receipt_presence -- --exact
cargo test -p telos-core --test incremental same_stat_overwrite_invalidates_check_and_build -- --exact
cargo test -p telos-semantic --test semantic s6_body_only_edit_runs_no_hierarchy_or_signature_providers
cargo test -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --exact --nocapture
```

For specific follow-ups, these existing tests provide narrow starting points.

* [Semantic stability](../../../../../telos-semantic/tests/semantic/incremental/product_stability.rs) covers absent names, signature edits, stable intermediate products and diagnostic retirement. Add the reduced Ecom failure and observation-parity cases in the owning module.
* [Incremental core](../../../../../telos-core/tests/incremental.rs) includes `historical_generation_restore_is_exact_validated_and_transactional` and `dependency_change_classification_is_not_semantic_authority`. Extend the same-stat control to the resident toolchain and dependency replacement.
* [Workspace selection](../../../../../archon/tests/workspace.rs#L132) includes `workspace_discovery_from_root_and_subdirectories`, `workspace_selection_flags`, `workspace_check_and_build_compile_shared_library_once` and `test_lane_matrix_matches_standalone_and_workspace`. Include the 26-member control only with matching builtin authority.
* [Dependency index](../../../../../telos-semantic/src/db/dependency.rs#L360) includes immutable leaves and reverse journal recovery. [Projection tests](../../../../../telos-semantic/src/types/projection.rs#L2783) cover lexical precedence and proof consumption. These are library tests. Select the library target when exercising them.
* [Vertical commands](../../../../../archon/tests/vertical.rs) include `unknown_explicit_id_fails_before_any_test_executes_or_mutates_state` and `workspace_sharding_partitions_across_v2_and_source_lanes_deterministically`. Add filtered target failures and a no-op guest with verified entry and output.
* [Explicit driver](../../../../../telos-cli/tests/driver.rs) includes `compile_check_inspect_verify_and_run_from_explicit_inputs`. [Dev diagnostics](../../../../../telos-cli/tests/dev/diagnostic_cli.rs) includes `test_json_structure`. Add paired source and compatible-image cases with the same requested authority. Keep strict stale-artifact failures distinct.

**G5 · Promotion.** Require [whole-command comparisons](measurement.md#how-to-decide), cold semantic agreement after every edit, deterministic output, bounded memory and an explicit fallback before enabling an optimization. Report unchanged, edited, cold and ineligible traffic separately. Preserve raw failures. Rerun the mixed command sequence on the final combined candidate to catch costs shifted between commands. Track coverage under [T0087](../../../tasks/open/opt.semantic.scaling-regression-and-qualification.md) and [T0112](../../../tasks/open/opt.compile.final-qualification.md).

Before authorizing numbered implementation, use the [lifecycle convention](../../../../agents/implementation-record-lifecycle-convention.md) and [plan schema](../../../../agents/luna-patch-grade-plan-schema.md) at the owning checkpoint. Record decisions, acceptance evidence and unresolved cases there. Keep [compiler coordination](../compiler/coordination/STATUS.md) and the actual tickets authoritative. This directory contains no activation, milestone closure or release certification.
