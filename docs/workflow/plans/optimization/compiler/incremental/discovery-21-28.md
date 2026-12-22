> Supporting historical investigation. Current requirements and acceptance belong to the [canonical tickets](ACCEPTANCE-AUDIT.md).

# Compiler optimization discovery · plans 21–28

2026-12-12 · `feat/const-data` · planning and debug measurement only

**Start with [03, scoped native dispatch](03-share-native-dispatch-in-impl-and-trait-passes.md), first in conformance processing.** The signature cache ends before that pass. In the refreshed cold control, 253 conformance constructions took 2,064.04 ms. Keeping one construction per package leaves 2,038.41 ms in repeats to investigate. Standalone Measure reproduced 170 conformance constructions in 1,331.25 ms without a dependency freeze.

[21, intrinsic receipt](21-requalify-the-intrinsic-registry-receipt.md) would have come first. The live pin changed during the audit. The existing host projection matched both complete 51-entry maps for the new source. Rebuilding the isolated control with the updated pin eliminated all recorded canonical baseline builds in one cold and two warm processes. Count no remaining savings for that receipt.

These are dependency measurements with a minimal replacement root. The full Ecom check failed during lowering. The [previous evidence](evidence-and-latency-budgets.md) uses a different build profile and workload. Comparing the two sets of milliseconds would give a misleading trend.

## A · Most certain implementation order

A definite finding has a local proof that the work can be removed. A likely finding needs a compatibility or net-cost check. Times are inclusive serial intervals or the stated subset of them. They bound opportunities before replacement costs. No proposed speedup has been certified.

| Rank | Plan and work to remove | Debug evidence | Confidence and cost |
|---:|---|---|---|
| 1 | [03](03-share-native-dispatch-in-impl-and-trait-passes.md) · Repeat native registration within compatible passes | 293 later constructions took 2,389 ms across three dependencies | Likely, medium. Prove stable authority and binder replay |
| 2 | [28](28-skip-empty-formal-binding-attachments.md) · Skip empty binding attachments | 355 scans, 254,663 lookups and zero writes in 230 ms | Definite, very low. No index needed |
| 3 | [25](25-register-type-roots-with-one-tree-search.md) · Second ordered-map descent on new type roots | 133,267 vacancies, 322 ms in first searches | Definite, low. Keep conflict key and error order |
| 4 | [24](24-resolve-universe-bindings-once.md) · Second class resolution | 6,990 duplicate calls took 288 ms of 565 ms | Definite, low. Index only if still warranted |
| 5 | [23](23-join-lowering-bindings-by-source-site.md) · Reuse targets across nonempty attachments | 344 ms of scans remain after subtracting 28 | Likely, low to medium. Preserve write order |
| 6 | [22](22-index-metadata-callables-by-pool.md) · Scan every callable for each class | 9.73 million visits, 22,014 eligible, 2,300 ms in loops | Likely, medium. Pool order and demand under 04 matter |
| 7 | [27](27-borrow-source-identities-during-sort.md) · Clone identity on sort-key evaluation | 622,696 copies across 215–227 ms of sorting | Definite copies, low. Sorting remains |
| 8 | [26](26-collect-source-type-targets-once.md) · Repeat source type collection | 510 walks can become 97, 143 ms in repeat conformance walks | Definite on stable resolver inputs, low |

Limit 03 to [conformance heads](../../../../../../telos-semantic/src/session.rs#L8591) and [inherent targets](../../../../../../telos-semantic/src/session.rs#L9084) before expanding to [traits](../../../../../../telos-semantic/src/session.rs#L6637) or [first pass](../../../../../../telos-semantic/src/session.rs#L10999). The [signature cache](../../../../../../telos-semantic/src/session.rs#L7096) is [dropped](../../../../../../telos-semantic/src/session.rs#L8471) earlier. In `r1`, 253 conformance, 14 surface and 34 first-pass registrations plus four signature spans took 2,489.80 ms. Group by the smallest enclosing update stage per capture and retain the first in each of eight nonempty outside-signature groups. The independent `details` probe at [CheckingContext::new](../../../../../../telos-semantic/src/checker/context.rs#L2042) counted 301 complete registrations. Completeness alone cannot establish reusable store lineage.

Use the existing [dispatch path](../../../../../../telos-semantic/src/checker/context.rs#L141) only while declaration authority, resolver, static definitions and store prefix are compatible. Keep per-context observations and diagnostics fresh. Fall back on replacement, rollback or changed availability. Extend the [binder and incomplete-authority test](../../../../../../telos-semantic/src/checker/context.rs#L8525) and compare against fresh construction for valid, rejected and reverted impls. Compare witness plans, attachments and identities. Preserve diagnostic order, dependency observations and budget failures. Measure binder replay and detach costs. Start with Measure, then repeat the three-package control.

## B · Largest potential wall-time reduction

Ranked by the largest measured window each design could affect on its stated workload. Different rows overlap. An unchanged warm process and a cold dependency build answer different questions.

| Rank | Decision | Bound and remaining proof |
|---:|---|---|
| 1 | [12](12-parallelize-standalone-check-dependencies.md) · Overlap independent Measure with Testkit → Hypothesis | Plausible, high complexity. Up to 8,655 ms of cold overlap, zero direct CPU removal. Recompute after 03 and 04 |
| 2 | [04](04-check-dependencies-without-executable-freeze.md) · Request compiler-only dependencies | Plausible, high complexity. 5,881 ms in VM, prefix, capture and executable validation if all three qualify. Includes 22 and 24 |
| 3 | [02](02-drive-package-checks-by-source-delta.md) → [18](18-reuse-the-admitted-closure-before-freeze.md) → [01](01-retain-exact-check-generations.md) · Retain the session, dependency closure and exact generation | Research project. Warm `rw1` spent 4,401 ms on toolchain load and action setup before capture. Root edits add an unmeasured application-dependent opportunity |
| 4 | [03](03-share-native-dispatch-in-impl-and-trait-passes.md) · Share native dispatch | Likely. Up to 2,389 ms before compatibility misses and replay. Measure alone accounts for 1,541 ms |
| 5 | [22](22-index-metadata-callables-by-pool.md) · Restrict metadata candidates | Likely where full freeze survives. Its 2,300 ms loop includes required work |
| 6 | [07](07-schedule-bodies-by-observed-producers.md) · Settle producers before expensive consumers | Plausible. 159 later checker executions consumed 1,782 ms of 4,444 ms. Hypothesis alone contributed 1,416 ms |

[Standalone build_libraries](../../../../../../archon/src/build.rs#L430) serializes topological order and requests `BuildAction::Build`. The [workspace ready queue](../../../../../../archon/src/scheduler.rs#L129) is separate. In `r1`, capture start through the following direct admission end spanned 4,998.45, 11,082.47 and 8,654.96 ms. Ideal overlap saves the shorter branch, min(16,080.92, 8,654.96). Preserve first failure in serial order, output visibility and bounded memory. Moving registry initialization to another worker would have distorted this comparison before 21.

For retained checks, [package capture](../../../../../../telos-core/src/modules/package_image.rs#L352) creates a cold or seeded session. [Graph realization](../../../../../../telos-core/src/toolchain/execute.rs#L449) still precedes root reuse. In `rw1`, 2,236.83 ms load + 1,272.36 ms before root check + 891.95 ms before capture dwarfed the 239.79 ms root capture. Prove in-process edit, revert and failure equivalence first. Revalidate source inventory, dependency bytes, capabilities and generation under 18 before introducing a worker. These warm disk hits give no timing for a retained edit.


## What filled the cold gaps

In `c1`, the three capture-end to next direct admission-start gaps totaled 10,644.10 ms. They fell to 9,123.49 ms in `r1` after the receipt refresh. The table decomposes a separate instrumented run, `details`, with the original pin. Its first writer includes registry initialization. Each row measures disjoint calls in [freeze_full_package](../../../../../../telos-core/src/modules/package_executable.rs#L449). Figures are elapsed milliseconds rounded independently.

| `details` | Testkit | Hypothesis | Measure | Total |
|---|---:|---:|---:|---:|
| [Compiler writer](../../../../../../telos-core/src/modules/package_executable.rs#L463) | 1,596.51 | 1,807.51 | 1,165.63 | 4,569.64 |
| [Universe VM creation](../../../../../../telos-core/src/modules/package_executable.rs#L477) | 1,529.06 | 1,608.07 | 1,612.46 | 4,749.59 |
| Prefix installation | 0.02 | 80.92 | 0.00 | 80.94 |
| [Executable capture](../../../../../../telos-core/src/modules/package_executable.rs#L486) | 117.69 | 700.02 | 133.14 | 950.85 |
| Admitted owners | 1.20 | 1.50 | 1.80 | 4.50 |
| [Generated image decode and validation](../../../../../../telos-core/src/modules/package_executable.rs#L501) | 22.26 | 54.02 | 23.72 | 100.00 |
| [Merge and final container](../../../../../../telos-core/src/modules/package_executable.rs#L536) | 13.89 | 39.18 | 26.46 | 79.53 |
| Unattributed remainder | 53.67 | 132.12 | 89.36 | 275.16 |
| Full gap | 3,334.30 | 4,423.32 | 3,052.58 | 10,810.20 |

04 can remove VM creation only for eligible nodes. If both framework packages require executable products, Measure alone accounts for 1,769.32 ms of VM, prefix, capture and validation. Recheck [canonical source-root classification](../../../../../../telos-core/src/modules/testing_framework_authority.rs#L36), test receipts, wrappers, source-denied imports and dependency lowering failures. Compare compiler products and first failures against full freeze. Keep full demand wherever a caller needs executable authority. The remaining writer includes 23, 25 and 28. The VM includes 22 and 24.

## Reprioritization of the remaining tickets

- [07](07-schedule-bodies-by-observed-producers.md) and [20](20-publish-observations-once-and-journal-edge-deltas.md) need attribution before changes. For `r1`, follow each checker span up to its request. Group by `callable_key` in time order. There were 824 executions for 665 keys. [Revalidation](../../../../../../telos-semantic/src/session.rs#L20601) may see changed producers. Record input and observed producer fingerprints, retry cause and budget at each attempt. The 937 ms [post-checker interval](../../../../../../telos-semantic/src/db/query.rs#L7814) includes more than [observation publication](../../../../../../telos-semantic/src/db/query.rs#L8023) and [edge replacement](../../../../../../telos-semantic/src/db/dependency.rs#L164). Isolate sort, reverse-set snapshots and rollback before changing journaling. Defer [10](10-check-independent-bodies-in-parallel.md) and [11](11-solve-nested-loops-by-dirty-transfer.md) until serial retries and transfer counts are known.
- [06](06-limit-structural-diffs-to-mutated-modules.md) and [19](19-share-module-roots-on-body-edits.md) remain credible for retained edits. [Structural hashing](../../../../../../telos-semantic/src/session.rs#L2488) still [walks syntax](../../../../../../telos-semantic/src/semantic_shard.rs#L226) before accepting unchanged delta members. [Module roots](../../../../../../telos-modules/src/session.rs#L2062) are copied before the [body branch](../../../../../../telos-modules/src/session.rs#L2187). Measure touched modules, copies and retained identities after 02. These fresh processes provide no estimate for that saving.
- Lower [08](08-index-source-body-locations.md) and the clone portion of [13](13-project-and-assemble-packages-once.md). In `details`, 434 [body lookups](../../../../../../telos-semantic/src/session.rs#L20409) took 14.18 ms. [Package projection](../../../../../../telos-core/src/modules/package_artifact.rs#L120) ran once per dependency, with zero identity retries and 0.63 ms in the compiled clones combined. Keep the retry stress case.
- [05](05-decode-each-dependency-once-per-command.md) is the narrower admission candidate. [Decode](../../../../../../telos-core/src/modules/package_executable.rs#L861) ran eight times cold and seven warm for three distinct digests. After the first occurrence of each digest, later decodes took 194 ms cold and 168 ms warm. Only immutable identical bytes with equivalent validation limits qualify. Preserve per-graph composition. [09](09-index-portable-query-evidence.md) has a 119/115 ms cold/warm [structural check](../../../../../../telos-core/src/modules/canonical_artifact.rs#L1157) including hashing. [14](14-validate-semantic-wire-once.md) and [15](15-share-relocated-query-keys-and-prefixes.md) lack separate proven duplicate costs. [16](16-separate-compiler-and-executable-admission.md) and [17](17-read-validated-universe-tables-in-place.md) need a remaining load bottleneck after retention and proof of unchanged trust, limits and failure order.

## Measurement record

The checkout was dirty at `2419e4ca65bba68a88b657090739bd1ab9ddcf40`. Source links use current symbols. The original registry caller moved from line 5360 to 5406. The refreshed control isolates the source pin and excludes unrelated concurrent changes. An isolated copy used the pinned `nightly-2026-07-10`, macOS arm64, eight logical CPUs, 16 GiB and the repository dev profile including [two optimized workspace crates](../../../../../../Cargo.toml#L89). No release build. The unmodified feature build failed at [893](../../../../../../telos-semantic/src/artifact/export/checked_body_roundtrip.rs#L893) and [934](../../../../../../telos-semantic/src/artifact/export/checked_body_roundtrip.rs#L934) with `error[E0061]: this function takes 7 arguments but 6 arguments were supplied`. Only the isolated copy supplied argument six as `Some(&snapshot.data_semantics)` and `None` respectively. The [roundtrip probe](../../../../../../telos-semantic/src/artifact/export.rs#L6760) stayed off. These measurements cannot certify a stock checkout build.

The original and refreshed full Ecom attempts both built the dependencies and then failed. Their timings are excluded. The original failure trace independently shows the same dependency conformance counts of 30, 53 and 170, then 66 more in the unfinished root.

```text
error[compiler.program_compile.failed]: semantic update blocked: SuppressedDependency
  context: while building `ecom`; phase: lowering
```

Copy the package closure with [copy_package_closure](../../../../../../scripts/archon_check_benchmark.py) and `include_state=False`. Keep the original Ecom manifest, lock and all three dependency sources. For the successful control only, replace the copied root source tree with `src/.telos` containing `expose .main` and `src/main.telos` containing `export value` followed by `let value = 1` on the next line. Use a separate toolchain directory with `toolchain.toml` and `artifacts/universe.telosc`. Run cold on a fresh copy, then warm in new processes over that same copy. For standalone Measure, select `packages/measure/Archon.toml` in a fresh closure.

```sh
unset TELOS_CHECKED_BODY_ROUNDTRIP
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --offline --locked -p archon --bin archon --features perf-observability
export TELOS_UNIVERSE_ARTIFACT="$tool/artifacts/universe.telosc" TELOS_UNIVERSE_ARTIFACT_STRICT=1
export ARCHON_TOOLCHAIN="$tool" RUST_MIN_STACK=33554432
cd "$copy"
"$archon" --perf-report "$report" --perf-level detailed --perf-run-id "$id" check \
  --toolchain "$tool" --manifest-path "$copy/examples/ecom/Archon.toml" \
  --target-dir "$copy/target" --offline --plain
```

| Detailed successes | External ms | Recorder ms | Toolchain ms | Admission sets ms | Captures ms | Updates within captures ms |
|---|---:|---:|---:|---:|---:|---:|
| Original cold `c1` | 31,446 | 31,297 | 2,713 | 2,270 | 15,105 | 14,060 |
| Original warm `w1` | 5,757 | 5,735 | 2,190 | 2,967 | 243 | 102 |
| Original Measure `m1` | 7,407 | 7,357 | 2,296 | 35 | 4,906 | 4,624 |
| Refreshed cold `r1` | 29,079 | 28,960 | 2,367 | 2,214 | 14,736 | 13,765 |
| Refreshed warm `rw1` | 4,806 | 4,780 | 2,237 | 1,939 | 240 | 103 |
| Refreshed warm `rw2` | 4,853 | 4,831 | 2,261 | 1,956 | 241 | 105 |

External time covers process launch through exit, excluding build and copying. Refreshed cold used 27.75 s user and 0.65 s system CPU. Internal timers measure elapsed time. The separate original-pin `details`, `deeper`, `extra` and `authority` probes collected phase splits, candidate counts, lookup counts and equality respectively. Child intervals overlap parents. Probe overhead and machine load vary. Without requesting a report, the same feature builds took 29.56/7.01 s original and 35.47/11.38 s refreshed cold/warm. This variability rules out a reliable command speedup claim. Independent sandbox outputs also differed in raw bytes for Testkit and Hypothesis. Path and producer differences were uncontrolled. Require matched paths, producer and limits for any future parity gate.

| Captured input | SHA-256 |
|---|---|
| Original tracked Rust and Telos diff against HEAD | `6e0fae119458b68c524c2cc44418602281a77c55ffa295e5d2ea5ba79ce2388d` |
| Universe container | `d2b7692026173a2332407498d54627af2380404a4cc872d4f1e0406a9978966f` |
| Original debug binary | `d72f772fdcbc2fa8c337295449663b6b444358be084485492cd5a7898152e2f8` |
| Refreshed debug binary | `c145a410310f054f03ead3942616c2d7985b13c55409ae743e3dc8bfd168ab04` |
