> Supporting historical investigation. Current requirements and acceptance belong to the [canonical tickets](ACCEPTANCE-AUDIT.md).

# Incremental proposal disposition

See the [individual acceptance audit](ACCEPTANCE-AUDIT.md) for all 28 proposals.

The numbered documents are proposals. Their December 8 timings and December 12
budgets below do not establish current savings. The [Archon register](../archon/tickets/README.md)
and [completion evidence](../../../../logs/planning/optimization/compiler/archon/closed.md)
own accepted scopes. Use [T0094](../../../../tasks/open/opt.semantic.callable-body-evidence.md)
and [T0095](../../../../tasks/open/opt.semantic.body-value-reuse.md) for the
remaining cross-process proof and value gates.

| Proposals | Evidence and remaining decision |
|---|---|
| 01–02 | [ACQ-002](../../../../tasks/closed/opt.compile.archon.exact-noop-root-check.md) covers validated exact checks; [ACQ-023](../../../../tasks/open/opt.compile.archon.typed-check-prior-acquisition.md) keeps changed-source acquisition gated by measured net benefit. A retained process owner and a fresh-process transport need separate qualification. |
| 03–04 | [ACQ-009](../../../../tasks/closed/opt.compile.archon.scoped-native-signature-dispatch-reuse.md) covers scoped native signature reuse; [ACQ-001](../../../../tasks/closed/opt.compile.archon.check-only-incremental-graph-elision.md) covers discarded check-only products. Broader dependency scheduling remains under the package DAG ticket. |
| 05, 13–18 | [ACQ-020](../../../../tasks/closed/opt.compile.archon.artifact-admission-import-attribution.md) and [ACQ-021](../../../../tasks/closed/opt.compile.archon.reuse-authenticated-package-transport.md) cover attribution and same-admission transport. [ACQ-006](../../../../tasks/closed/opt.compile.archon.universe-single-authenticated-load.md) covers the authenticated Universe load. Cross-admission reuse and full projection/validation still require T0050 authority and release evidence. |
| 06–07, 19–20 | [ACQ-014](../../../../tasks/closed/opt.compile.archon.capture-local-source-revision-identity.md), [ACQ-033](../../../../tasks/closed/opt.compile.archon.prior-body-value-acquisition-and-exact-prefix-reuse.md) and [ACQ-039](../../../../tasks/closed/opt.compile.archon.provider-avoidance-and-acquisition-stabilization.md) cover specific capture and acquisition boundaries. Retained edit locality and receiving authority remain open. |
| 08–12 | Source indexes, portable query indexes, parallel checking and loop worklists have separate owners. [Incremental query locality](../../../../tasks/open/opt.compile.incremental-query-locality.md), [parallelism prerequisites](../../../../tasks/planned/opt.semantic.parallelism-prerequisites.md) and [package DAG scheduling](../../../../tasks/closed/opt.compile.package-dag-bounded-parallel-scheduler.md) govern the remaining gates. Do not infer that all five proposals shipped from a scheduler result. |
| 21–24 | [ACQ-017](../../../../tasks/closed/opt.compile.archon.verified-runtime-intrinsic-registry-projection.md) covers exact registry projection. The [discovery record](discovery-21-28.md) retains the scoped metadata and lowering measurements. Check the current owner and counter before applying any remaining proposal. |
| 25–28 | [Discovery](discovery-21-28.md) records source traversal and sorting evidence; 28 isolates empty formal attachments from 23. Keep remaining scans and source-site identity checks until the full map and edit/revert parity are measured. These proposals do not establish a release speedup. |

## Historical measurements and budgets

# Where the time goes and what the targets require

Planning evidence, 2026-12-12. I reprocessed the [cold](../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) and [warm](../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) Ecom reports. Both are single December 8 samples with detailed recording. [Provenance](../archon/analysis/release-0808-provenance-and-followup.md) puts this executable before ACQ-022–024. Timings below describe that executable. The planning checkout has since changed substantially.

## Reconstruct the serial critical path

All values are milliseconds. Use the recorder clock. Take the start of `archon.root_action` through the start of `package.check` as the dependency interval, including preparations and inter-node gaps. Partition each interval by the union of the named spans wholly inside it. Use `artifact.admission.set` once, even when wrapped by `package.dependency_admission`. Do not include semantic updates a second time inside captures.

| Disjoint interval | State cold | State warm |
|---|---:|---:|
| Toolchain load | 978.88 | 943.61 |
| Dependency captures | 3,065.41 | 0 |
| Admission sets before root | 513.22 | 434.44 |
| Other time before root inside action | 2,788.44 | 160.27 |
| Root graph realization | 26.22 | 26.28 |
| Root dependency admission | 317.90 | 320.47 |
| Root capture | 1,332.11 | 1,383.75 |
| Other root check | 47.62 | 37.74 |
| Recorder outside toolchain and root action | 55.19 | 43.46 |
| **Recorder total** | **9,124.99** | **3,350.01** |

External wall for these runs was 9,169.05 and 3,378.37 ms. The [08:08 matrix](../../../../logs/opt/results/release-2026-12-08/2026-12-08-archon-check-release-0808.md) measured **9,702.16 / 3,572.76** for Ecom and **2,154.57 / 2,112.07** for Measure with no report requested, one cold sample and three warm samples per package. The binary still included observability. Use separate runs for totals and attribution. The [older state matrix](../../../../logs/opt/results/release-2026-12-08/2026-12-08-ecom-release-state-matrix.md) is useful for scenario design. Its 11.81 s build belongs to another binary.

### The most important missing timer

For each non-root capture, subtract its end offset from the start of the next admission set directly under the root action. Here the plan runs serially. The three gaps account for **2,400.80 ms**, 86.1% of the 2,788.44 ms residual and 26.3% of the entire cold recorder. These gaps include small recorded children. The remaining 387.64 ms outside capture, admission and these gaps also needs attribution.

| Production order | Capture span ID | Capture ms | Next set ID | Gap ms | Capture start through set end ms |
|---|---:|---:|---:|---:|---:|
| testkit | 70 | 550.09 | 3956 | 626.90 | 1,251.93 |
| hypothesis | 4001 | 1,424.45 | 10958 | 1,051.81 | 2,701.21 |
| measure | 11003 | 1,090.87 | 16657 | 722.09 | 1,921.31 |

Treat these endpoints as proxies until node start and finish are recorded. They omit prerequisites, locks and trailing publication. In this restricted model the serialized windows total 5,874.45 ms. With two workers their lower bound is max(1,251.93 + 2,701.21, 1,921.31) = **3,953.14 ms**. Even perfect overlap of Measure saves at most its window here. A speedup on Measure alone then saves CPU but may save no cold Ecom wall. Target the testkit → hypothesis branch first and measure the new critical path after each change.

The distinction matters for [04](04-check-dependencies-without-executable-freeze.md). In [framework_for_source](../../../../../../telos-core/src/modules/testing_framework_authority.rs) the name, namespace **and canonical source root** must match. Record the actual result in both a copied closure and a canonical local graph. Where both framework nodes require full freeze, their **1,678.71 ms** of combined gaps remain in scope for [13](13-project-and-assemble-packages-once.md). Never assume that all three nodes can skip the VM, or that a sandbox exercises receipt issuance.

### Inside the captures

Sum spans contained in each capture by phase. Rows overlap. The last column uses the root in the cold command, which differs from the warm root in the attachment.

| Phase | testkit | hypothesis | measure | Ecom root |
|---|---:|---:|---:|---:|
| Semantic update | 494.24 | 1,329.63 | 1,016.06 | 1,174.69 |
| Native dispatch | 67.38 | 101.96 | 280.09 | 165.32 |
| Body checker | 166.15 | 544.39 | 89.04 | 368.63 |
| After checker | 52.95 | 117.83 | 72.76 | 163.98 |
| Static definitions | 4.42 | 9.06 | 186.30 | 108.04 |
| Source index | 60.50 | 211.91 | 86.43 | 0.41 |

Measure here is a dependency producing an image. Its standalone check requests fewer products. Hypothesis has the largest checker and source-index costs on the serial branch. The root already skips most indexing. For the warm root the checker is 388.10 ms, post-checker 170.56 ms and update 1,223.84 ms. Eliminating every checker call alone would still leave 835.73 ms in that update. A useful retained edit must avoid owner setup, traversal, publication and admission too.

## Turn the forecast into falsifiable budgets

The user-supplied forecast for 01–12 proposes Ecom 5.8 s cold, 2.8 s warm and 250 ms retained body edit, and Measure 1.7 s, 1.65 s and 110 ms. Use these as first review points. The following **illustrative allocations** test whether the more ambitious endpoints fit. They are neither measured times nor expected savings. Budget in client wall ms. Attribute each wait once.

| Stretch scenario | Startup including client | Dependency path | Root semantic | Remaining discovery, verification, finalization and output | Total |
|---|---:|---:|---:|---:|---:|
| Ecom cold | 300 | 2,650 | 700 | 350 | 4,000 |
| Ecom warm fresh compiler | 300 | 300 | 650 | 250 | 1,500 |
| Measure cold, no normal dependencies | 300 | 0 | 450 | 150 | 900 |
| Measure warm fresh compiler | 200 | 0 | 400 | 100 | 700 |
| Ecom retained body edit | 15 | 25 | 120 | 40 | 200 |
| Measure retained body edit | 10 | 5 | 45 | 20 | 80 |

Here the dependency column includes admission by the root. Startup includes Universe, IPC where applicable and process launch. Count the first worker invocation separately. On unchanged requests aim for at most 50 / 25 ms including validation of mutable inputs. If hashing the required bytes alone exceeds that, record the measured floor at the observed input size. A watcher cannot certify equality.

* Warm Ecom toolchain plus admission sets alone were **1,698.52 ms**. Even a zero-time root cannot reach 1,500 ms with both unchanged. Plan 05 addresses roughly 128 ms of repeated decode in that sample. It leaves native composition, the first decode and currentness.
* A 300 ms startup allocation needs more than 643 ms off the warm load before paying launch. Eliminating the entire 114.07 ms structural timer and the entire 144.19 ms executable decode/validation pair would still leave **685.35 ms**. A file mapping alone competes initially with a 10.15 ms read. Measure decoding, validation and pointer-rich reconstruction separately.
* For 2,500 ms cold Ecom with 300 + 700 + 350 ms reserved, the complete dependency path would have to fit in **1,150 ms**. Historical testkit and hypothesis semantic updates alone total 1,823.87 ms. For 600 ms Measure with 300 ms startup and 150 ms remaining, only 150 ms remains for semantics. Treat the low endpoints as research questions until these constraints change.
* A production build must also lower, capture, validate and publish. Track build separately, including check → build. Zero work on a check-only path gives no evidence of build acceleration.

## Qualification protocol for the continuation

Extend the [existing protocol](../archon/MEASUREMENT-PROTOCOL.md) and [harness](../../../../../../scripts/archon_check_benchmark.py). Use separately copied, digest-pinned executable, toolchain definition, Universe and framework receipts per arm. Capture the source diff and untracked inputs for each binary, host, available cores, memory, jobs, flags, product level, source inventory, hashes before and after, raw timings, stderr and disposition. A cold sample resets only copied package state and output for the closure. Keep marker files. Label OS file-cache conditions separately. Do not compare different validation policies as the same workload.

1. Start with an observer-off matched release pair and a separate detailed run to confirm ownership. Alternate A/B then B/A on equivalent, isolated starting states. Use at least seven successful pairs for an adoption decision and two independent sessions. Report paired median delta, MAD, range, CPU, peak RSS and work counts. Obtain at least 30 samples before interpreting p95. Account for failures and retries separately. Never substitute an error return for a fast success.
2. Run cold, dependencies ready with root absent, check after check, check after build, full build and exact build. Then run retained initial, unchanged, one edit, bad edit, revert and broad change. Add changed dependency and restarted compiler arms. Warm each arm from its own matching producer. Time from client launch through final output and exit. Time semantic update, provider execution, IPC, lock wait, validation, hashing and serialization separately. Record teardown and subsequent build cost.
3. Select promotion by exact parity, the promised reduction in physical work and reproducible command gain. Proposed noise rule for headline wins is a paired median saving above twice paired MAD in both sessions. Investigate any material regression on a leaf, unchanged control, memory or failure path. Keep smaller asymptotic wins explicitly scale-qualified. Use a monotonic interval union per thread and a prerequisite timeline for parallel runs. Summed CPU is a separate metric.
4. Compare every revision to a fresh analysis of the same bytes. Compare build artifacts byte-for-byte and reload with dependency source denied. Track actual provider calls at dispatch, including retries, separately from queries requested, validated and recomputed. Publish raw data and limits before revising any target.
