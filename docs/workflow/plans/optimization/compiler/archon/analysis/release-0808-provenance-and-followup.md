# 08:08 release provenance and qualification follow-up

2026-12-08, feat/const-data, dirty HEAD 89fa9338f45d5be29527602568db8453853e3abb. [Original matrix](../../../../../logs/opt/results/release-2026-12-08/2026-12-08-archon-check-release-0808.md) · [selected slices](selected-importer-and-prior-acquisition.md) · [raw follow-up evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-release-0808-followup/).

## Provenance resolution

The release executable and pre-selected-opt snapshot both hash to ae80c42ecc5638d06e541a8ac5b25e75796861dbc0617116ee09ceed3d431bb2. Cargo's release bin-archon fingerprint was completed at 08:08:14 and declares ["default","perf-observability"]. The selected-slices pre-edit release receipt records the same digest at 08:09; the candidate debug build finished at 08:17. The independent implementation evidence explicitly identifies this release as pre-slice and records about 20 seconds of overlapping initial debug compilation during the original 08:11–08:13 matrix. Thus the 29.49% cold and 4.37% warm aggregate reductions are historical directional observations, not selected-slice release certification. Worktree diff at benchmark time is not proof of exact build-time source. Cargo release profile uses fat LTO, one CGU, incremental=false.

## Selected slice state

- ACQ-022 removes duplicate binding-denotation import, preserving mandatory binding validation and transaction. Focused test passes; isolated release gain not established.
- ACQ-023 experimental changed-source acquisition: Ecom edited-root detailed debug wall 10317.75 -> 11672.07 ms (+13.13%); body recomputes 362 -> 329; package capture 5910.66 -> 5536.38 ms; callable import 803.46 -> 1199.02 ms (8 -> 12 calls); admission-set total 1834.12 -> 3450.25 ms. Additional acquisition exceeds semantic savings. Default check is exact-only, experimental API opt-in. All three Archon build.rs normal call sites remain exact-only. 17/17 incremental tests and focused parity passed. Final gated debug binary differs from experimental candidate and was not benchmarked.
- ACQ-024 dependency classification distinguishes Exact, SameModuleWorld and InterfaceOrTopologyChanged, but only Exact permits reuse. Module-world digest is not complete semantic authority; no cross-generation private-edit reuse yet.

## Universe isolation defect

The original harness copies package closures but passes the live repository root as --toolchain, allowing concurrent tests to mutate the Universe and testing-framework receipt store. UIC-01 regenerated the live artifact from SHA 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8 to b4ac1edd4aacae63369882b44de919f1018c6d1c16a7d48ac106b3a2d534566a at 08:21, then the implementation agent restored the original from the retained object. See restoration log (unavailable in this checkout, `../../../../../logs/planning/optimization/compiler/archon/evidence/acq-022-024-selected-20261208/universe-restoration.log`). First follow-up dataset (wca-repeat, ecom-attribution) is excluded from direct comparisons: before and after artifact hashes differ, and per-command loaded bytes are not guaranteed. No restoration or mutation of developer artifacts was performed by this investigation.

An isolated toolchain was copied to /Users/altunhasanli/telos-perf-targets/qualification-toolchain-1821b335-20261208 with original toolchain.toml, Universe and receipt directory snapshot. Evidence-local pinned-harness.py uses that root for all sample commands and hashes that copy. Executable, toolchain definition and original Universe digests match before/after. Original benchmark harness remains unchanged. Periodic process monitoring records an observed rustc entry at 4.8% CPU near end of pinned run; attribution remains diagnostic, not strict machine-exclusive qualification.

## WCA repetition

| Run | Cold ms | Warm ms |
|---|---:|---:|
| Previous expanded release (1/3) | 3178.40 | 3109.04 |
| Original 08:08 (1/3) | 3298.54 | 3221.79 |
| Pinned repeat (3/5) | 2996.11 | 3064.22 |

All 8 passed. Cold raw [3356.26,2996.11,2949.05]; warm [3149.32,3009.58,3353.05,3053.17,3064.22]. MAD 47.05/54.64 ms. Apparent regression not reproduced; neither statistically significant gain nor regression established. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-release-0808-followup/wca-pinned/).

## Ecom pinned detailed attribution

[Raw reports and overview](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/). Both commands succeeded; wall 9169.05/3378.37 ms; recorder 9124.99/3350.01 ms. Single detailed samples are attribution, not observer-off timing certification. Inclusive phases overlap and must not be added to parents.

| Phase | Cold ms | Warm ms |
|---|---:|---:|
| Toolchain load | 978.88 | 943.61 |
| Universe section validation | 619.20 | 607.28 |
| Package capture total | 4397.52 | 1383.75 |
| Semantic update | 4014.62 | 1223.84 |
| Initial callable bodies | 1941.29 | 655.40 |
| Conformance | 680.21 | 165.19 |
| Source index | 359.25 | 0.44 |
| Static | 307.81 | 122.66 |
| Module bodies | 222.80 | 125.44 |
| Callable signatures | 123.35 | 40.05 |
| Incremental graph | 23.61 | 0.00 |
| Callable-analysis import | 184.12 | 179.82 |
| Runtime intrinsic registry initialization | 29.60 | 27.66 |

Earlier Ecom release attribution graph capture 9128 ms; current 23.61 ms (~386.6x reduction), 5232 node samples and 3909 dependency edges. Cumulative changes and differing recorder generations limit isolated causal interpretation, but the previously dominant phase is no longer dominant. Warm still recomputes 362 bodies and has one root capture, so warm check-only is not exact build-backed no-op. Next focus fixed Universe load/section validation and package admission plus root checked-value acquisition economics; cold semantic update is largest measured package-capture child. Do not conflate cold/warm check-only with build-backed no-op.

## Qualification gates and recommendations

1. Pin exact final gated source snapshot and build command/environment; build release with and without perf-observability under exclusive build ownership. Use preserved binaries and immutable toolchain snapshots with separate receipt roots. Avoid any release build overlap with benchmark. No new release build initiated in this investigation; another agent's work was active and available disk was ~7 GiB. Feature-off build and final selected-slice release remain open.
2. Extend canonical harness to snapshot or explicitly accept immutable toolchain, record source and toolchain manifests, verify digests before/after, isolate receipt authority, record host load, fail closed if inputs change. Preserve package marker files. Record per-sample effective command and raw diagnostics.
3. Run 3 cold/5 warm per package against matched observer-off baseline/candidate; distinguish cold, check-only warm and build-backed exact no-op; run Q3 edits separately. For ACQ-023 use opt-in test driver, not normal Archon check; compare costs separately, and require no unrelated eligible body providers plus currentness/relocation authority. ACQ-024 remains classification only until actual semantic interface authority and relocation are proved.
4. Separate the feature-off absolute latency gate from detailed attribution. No task closure, compiler source changes, commit or push.

