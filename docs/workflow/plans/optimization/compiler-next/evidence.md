# Where the time went

[Priorities](README.md) · [Process observations](observations.json) · [Stack counts](stack-counts.csv) · [How to reproduce and qualify](measurement.md) · [Additional member observations](workspace-evidence.md)

The most useful control was a check of a tiny package **after** a successful run. Only 7 of 231 main-thread samples included the prior probe. Fully 214 included the Universe loader. Making the prior lookup free would leave most of this path intact. On a first check of the CLI library, semantic update occupied 576 of 831 samples. The fastest route to the desired experience has to address both.

These observations rank experiments. They cannot measure an improvement over a control. They come from available debug executables, with small sample populations, concurrent development, changing disk pressure and no guarantee that the binaries match the source checkout. Repeat with pinned release builds before setting a baseline or changing a default.

## Fresh processes

Each table entry is an individual wall duration in milliseconds. Each invocation spawned a process and drained its output through exit. Copies, hashing and toolchain preparation were outside the clock. The cases below ended successfully. The package directories were independent of the checkout's workspace. A repeat kept the preceding invocation's state.

| Successful command | First | Repeat | Another observation |
|---|---:|---:|---:|
| `archon check` Measure library | 6,771.17 | 6,387.50 | 6,455.85 on a second repeat |
| `archon check` printing-demo | 2,847.22 | — | 5,586.96 after the two runs |
| Explicit `telos check` printing-demo | 2,851.08 | — | Same entry, explicit package and Universe |
| `archon run` printing-demo | 6,061.24 | 9,057.24 | Includes build, launch, guest and output |
| `telos run` on that artifact | 5,100.87 | — | Same printed program |
| `archon test --lane runtime --lib --jobs 1 --filter alpha` | 4,957.96 | 3,981.98 | One of two passed, one filtered |
| Same test target with both selected | 5,309.00 | — | Two passed |
| `telos dev run --source 'print(42)'` with embedded sources | 44,359.22 | — | Printed `42` |

After the three successful library checks, the Measure copy had no package-root `.telos` state directory. Its `src/.telos` marker remained. Check-after-check and check-after-build have different opportunities for reuse. The spread on printing-demo makes the risk of inferring stage costs by subtracting wall times particularly visible.

## Launch and byte costs

The [separate controls](controls.json) use the same two debug binaries and the same Universe, hashed before and after. They quantify the scale of individual operations on this host. They do not measure the implementation of `check`.

| Control | Median of 12, ms | Timed operation |
|---|---:|---|
| `archon --version` | 11.51 | Direct process launch to captured exit |
| `telos --version` | 10.52 | Direct process launch to captured exit |
| Read 48,769,315 bytes | 5.60 | Open, repeatedly read into a 32 KiB buffer, check count, close |
| Read and compare all bytes | 9.16 | Python `Path.read_bytes()` and equality against a pinned copy |
| Stream and compare | 9.67 | Read 32 KiB blocks, compare each slice to a pinned view, check length |

The first two columns in each JSON record come from alternating the order of the executable pair. Both reported version 0.1.0. The I/O controls ran separately after loading the file into memory, rotating the order of the three Python operations on each iteration. All data was warm. The read-only control performs no content validation. Neither comparison includes decoding, BLAKE3, dependency checks or VM construction. Differences between Python strategies do not select a Rust implementation.

The launch cost is small next to the observed multi-second commands. It matters for a 50 ms target. Processing one mutable Universe twice could also consume a material share of that budget. Measure [the retained path's actual bytes and lock time](check.md#fit-validation-into-the-client-budget) before choosing transport, moving work to the background or changing how installed toolchains are represented.

## Inside one process

[The example](../../../../../archon/examples/retained_check.rs) copies a fresh fixture and toolchain before its setup timer. It measures each check separately from file writes, setup, teardown and client overhead. The ordinary arm reopens the project for each call. The retained arm constructs a resident toolchain and one owner. The names of steps on the ordinary arm identify input states only.

| Example arm, ms | Setup | First | Unchanged | Edit | Same edited input | Revert | Process exit |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ecom ordinary, 1 round | <0.01 | 25,177.80 | 19,448.19 | 11,479.70 | 9,899.68 | 9,542.62 | 0 |
| Ecom retained, 1 round | 2,440.23 | 21,252.57 | **105.85** | Failed | — | — | 101 |
| Measure retained, 2 requested | 2,989.68 | 3,660.99 | Wrong disposition | — | — | — | 101 |

Ecom produced one `Exact`. On replacing the first occurrence of `units.units <= 0` with `units.units < 1` in `manufacturing.telos`, semantic update reported that the current callable body of `fiscal.FiscalAmount.plus(_)` had no canonical signature. The example unwrapped the error. The ordinary arm completed that edit. Measure returned `Initialized` where the example asserted `Exact` at line 89, before its `if a < 0` to `if a <= 0` change. The [raw assertion and callable identities](observations.json) identify the two failures. Neither run establishes an end-to-end latency or an acceptable retained implementation. [Investigate each separately](check.md#first-repair-the-local-owner).

## Main-thread profiles

The four successful Archon probes were additional invocations, sampled outside the wall-time table. The dev probe covers only part of a failing workload. Each count is the number of sampled main-thread stacks containing the specified frame. A stack can contain several of these frames. No counts here measure invocation frequency, total CPU utilization, provider executions or the time removable by an optimization.

| Probe | Main-thread samples | Universe load | Semantic update | VM bootstrap | Other observation |
|---|---:|---:|---:|---:|---|
| `cli`, first library check | 831 | 204 | 576 | 0 | 507 in inner body query |
| `pafter`, demo check after run | 231 | 214 | 0 | 0 | 7 probing prior |
| `trial`, repeat selected test | 339 | 232 | 0 | 80 | 28 linkage, 21 class base-name finalization |
| `rerun`, repeat demo run | 332 | 221 | 0 | 81 | 29 linkage, 20 class base-name finalization |
| `devsource`, inline source check, first 60 s | 1,633 | 0 | 1,549 | 0 | 814 inner body query |

Zero indicates absence in that sample. A short phase, a different call path or work on another thread can escape detection.

* **CLI semantic work.** Of 351 samples through downstream body revalidation, 322 also included body analysis. Among 181 samples in iteration resolution, 179 included conformance proof and 158 included exact-head instantiation. The 146 flow-probe samples overlap iteration resolution in 27 places. The union is 300/831. That overlap is one reason to measure proof reuse before replacing the loop solver.
* **Universe admission.** Within the 204 CLI loader samples, 86 included semantic-world validation and import, 40 of those included callable-analysis import, and 60 loader samples included executable validation. The corresponding counts for the post-run check were 89, 43 and 60 of 214. Measure repeated decoding, validation and materialization as separate costs. Optimizing file reads alone could leave all three.
* **Execution.** Loading and bootstrap together occurred on 312/339 test samples and 302/332 run samples. This supports investigating both parts of startup on trivial programs. It cannot predict execution costs for a long-running guest.

### Which body pass to investigate

Three return offsets in the sampled `update_candidate_with_budget_and_cancel_and_delta` account for 501 of the 576 update stacks. The offsets are specific to this executable. The [grouped data](stack-counts.csv) retains them in `cli_update_offset`. Blank means outside those three groups or a different probe.

| Caller offset in bytes | Direct callee | Samples | Body analysis | Iteration | Flow probe |
|---:|---|---:|---:|---:|---:|
| 178776 | `revalidate_downstream_callable_body` | 193 | 176 | 88 | 62 |
| 461668 | `revalidate_downstream_callable_body` | 158 | 146 | 43 | 43 |
| 470904 | `query_callable_body_with_formal_inputs` | 150 | 131 | 50 | 41 |

The last three columns overlap. Both iteration and flow occur under all three callers. A local reduction in proof or flow cost can help even if none of the bodies is redundant. The sampled executable did not yield source lines for these call sites. Instrument each live caller by pass and callable identity on the matched build. Do not equate a helper's name with a late retry.

### How to audit these counts

macOS `sample` attached to the spawned process at a requested interval of 10 ms for up to 30 seconds for Archon and 35 ms for 60 seconds for dev. Attachment misses the earliest instructions. Use the main-thread tree only. At each frame subtract immediate child counts from its inclusive count. Attribute the remainder to the stack ending there. Check nonnegative remainders and reconcile totals with the thread root. Record each selected symbol substring at most once per stack, including recursive frames. Group by the three selected CLI caller offsets where present and combine equal sets within each group into [stack-counts.csv](stack-counts.csv). `other` means no tracked frame. The grouped data supports intersections of the selected frames only. Full machine-specific dumps are omitted.

From this directory, the following reproduces the CLI overlap.

```python
import csv

with open("stack-counts.csv", newline="") as data:
    rows = [(int(r["samples"]), set(r["frames_present"].split()))
            for r in csv.DictReader(data) if r["probe"] == "cli"]
loops = {"resolve_for_iteration_lane", "run_flow_probe"}
print(sum(n for n, _ in rows), sum(n for n, s in rows if loops <= s),
      sum(n for n, s in rows if loops & s))  # 831 27 300
```

## Failures to keep as controls

| Invocation | Observed outcome | Why keep it |
|---|---|---|
| Summary report with available Archon | Exit 2, `--perf-report` requires `--features perf-observability` | No event counts were available from that binary |
| Measure `archon check --bin measure` and explicit `telos check --entry main` | Exit 65 and 3, `type.generic.constraint_unsatisfied` at `main.telos:14:7`, `Rational` lacks `Display` | Successful library check cannot stand in for a different entry |
| Measure runtime tests filtered to `testMilliScale` | Exit 65, `type.call.argument_mismatch` at `rational_test.telos:47:27`, required `Int` | Filter does not waive target checking |
| CLI runtime target filtered to `testRequiredPositionalReportsAbsence` | Exit 65, `class.stateful_without_constructor` for `SampleCommands` at `registration_contract_test.telos:17:7` | Preserve diagnostics outside a selected test |
| Strict artifact, `telos dev run --source 'print(42)'` | Exit 101. Universe source digest `ddf6c248…` differed from binary `1169b88b…`. Strict dev check timed out at 60 s. | These are embedded-source identities, distinct from the file digest. A timeout establishes no result. |
| Embedded source, `telos dev check --source 'print(42)'` | 78,098.98 ms, exit 65. Separate JSON run had 18 `lint.deprecated` warnings and one `name.unresolved` error for `print` at 1:1. | Compare check and run semantics on a matched toolchain before sharing their base. Do not assume either outcome is the language rule. |

The [23 completed timed calls](observations.json) include failures and example step output in nanoseconds. The timed-out check, the follow-up diagnostic-only JSON call and sampled runs are separate. Exclude failed processes from success latency. Count them in the failure denominator of their respective scenarios.

## Provenance and reproduction limits

29–30 December 2026 UTC, Darwin 25.5.0 arm64, MacBookPro18,3, eight logical CPUs, 16 GiB RAM. Checkout `candidate/foundational-consolidation-20261216` at `201284b75064508405a0c8715d63218a615f0d39` with substantial concurrent uncommitted work. The pinned toolchain was `nightly-2026-07-10`, local `rustc 1.99.0-nightly (af3d95584 2026-07-09)`. No ordinary release pair was present in the checkout's release directory. The direct debug executables were used. Disk headroom fell below 0.5 GB during part of the investigation and later recovered. The retained example disappeared from the shared target after its runs. Match by digest if available. Rebuild all arms together for the next experiment.

| Observed input | SHA-256 |
|---|---|
| `target/debug/archon` | `a9042c01dd891b2ba1a6987a0c2a508f28cbcbc4a12057f76b383cc9b0341dca` |
| `target/debug/telos` | `0346764fc2923c47b9ba68b3e9075c2f34a27da3cdd302f99110aaf1207b4480` |
| `target/debug/examples/retained_check` | `2fd9fa1848302623c0d4596b7c1bbfc3664e93fd3ec23343bcf8d38d12f36a7f` |
| `artifacts/universe.telosc`, 48,769,315 bytes | `1c7bd6be60f31ad0c0c97a3a30762059b016b2ad1b78c4843e5421237aad071b` |
| CLI copy, 36 files | `be46c9cedc317ef56277aca2bac3729f15713fdf00bfbc039ca1b91662f8ac13` |
| Measure copy, 78 files | `57c39060670b84a5ed46ab81719a9b59e7f8ebac0a4db75304ef7ee80b6bcbc9` |
| printing-demo copy, 3 files | `547215c4c9cd78f0d65f4831a724d5d4e77239ec7afdc96d4b2413432c453689` |
| Trial, 3 files | `112794d268fc1bfe51cf42af9d42e8f273e14665a885473279845c4ecc193297` |

For a fixture digest, hash the concatenation of each package-relative UTF-8 path, a NUL byte and its raw 32-byte SHA-256 digest. Use `Archon.toml` first, then sorted paths ending in `.telos` under `src` and `tests` including markers. These digests describe the named package copies only. They do not cover the resolved graph or the example's private copies.

In the JSON, substitute the checkout for `$ROOT` and a new private directory for `$SCRATCH`. Use [copy_package_closure](../../../../../scripts/archon_check_benchmark.py) with `include_state=False` for the standalone cases. Start with no Telos or Archon overrides and apply the listed per-call environment changes. Use `$SCRATCH` as the working directory. Run each argv directly with a monotonic clock around Python `subprocess.run` including capture of both streams in text mode. Preserve order and target directories. A fresh reconstruction today may have different inputs. Record the new digests.

The synthetic library used this `Archon.toml` and a single `expose .checks` line in `src/.telos`.

```toml
[package]
name = "trial"
namespace = "trial"
version = "0.1.0"

[lib]
```

Its `src/checks.telos` contained two independently discoverable tests.

```telos
from universe.testing import test

@test
fn alpha() -> Unit { () }

@test
fn beta() -> Unit { () }
```

## Earlier experiments worth repeating

* [Archived release at 99051514a](../../../logs/planning/optimization/compiler/archon/evidence/v76-baseline-2026-12-20/RESULTS.md) recorded one cold observation and three warm ones. Cold observations and warm medians in ms were CLI 1,973.28 and 1,755.46, Measure 1,662.22 and 1,599.09, Semver 1,306.02 and 1,270.10, Telos 16,456.19 and 3,447.33. Separate small roots with a high floor from a graph with substantial reusable dependencies.
* [The Ecom changed-source experiment](../compiler/archon/analysis/selected-importer-and-prior-acquisition.md) reduced body recomputations from 362 to 329. Admission rose from 1,834 to 3,450 ms. Total debug wall time rose from 10,318 to 11,672 ms. This single comparison explains why typed reuse needs a cost gate.
* The [downstream retention record](../../../logs/opt/2026-12-25-semantic-downstream-body-retention-and-static-main-gating.md) recorded a 767.78 ms first real edit after deferred work. [A later semantic session profile](../../../logs/opt/2026-12-26-semantic-reuse-source-index-on-trailing-trivia.md) reported roughly 50 ms for trailing trivia, 80 ms for a later body edit and 273 ms for a span shift. These are inner workloads with different revisions and products. Check both first and subsequent edits through the actual CLI.

Keep these records as independent observations. None supplies a matched release comparison for this proposal.
