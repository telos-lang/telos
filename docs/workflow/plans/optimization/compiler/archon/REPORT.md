# `archon check` performance qualification and optimization target report

Date: 2026-12-07  
Branch: `feat/const-data`  
Status: **ACTIVE — Q2 phase/provider attribution complete; Q3 edited-source locality/reuse measurement pending**  
Primary task: [opt.compile.qualification-baseline](../../../../tasks/open/opt.compile.qualification-baseline.md)

## Executive conclusion

The current evidence supports one decisive architectural conclusion before any further semantic micro-optimization is promoted:

> **Fresh-process exact no-op `archon check` is presently shaped like a new root-package check, not like an incremental freshness operation.**

For ordinary packages, Archon builds dependency state and then routes the root `BuildAction::Check` directly through `check_package`. The root does not use the package-local incremental builder's exact-fresh `Disposition::Unchanged` branch. Package capture enters with `PackageSemanticSessionSeed::Cold`, runs link + semantic update, then constructs compiler-image products including query-image freeze, documentation and incremental graph capture before `check_package_from_resolved_graph` discards the image.

The optimization campaign therefore needs to distinguish four targets:

1. **Eliminate unnecessary work** on exact no-op checks.
2. **Reuse prior semantic values before provider entry** on edited checks.
3. **Reduce fixed fresh-process cost**, especially Universe artifact loading/admission.
4. **Only then optimize unavoidable cold semantic execution** using measured provider/flow/inference/proof attribution.

The legacy 2026-12-07 release baseline is useful directional evidence, but its “cold” label is not a fully state-cold protocol for local/workspace packages because only `--target-dir` was removed. This plan replaces that terminology with process-state and compiler-state dimensions and records a corrected isolated-state matrix.

---

# 1. Measurement defects found and corrected

## 1.1 Legacy “cold” did not isolate package-local compiler state

The prior protocol removed:

```text
/tmp/archon-bench-<pkg>
```

before each cold run.

However, `archon/src/build.rs:103` defines `package_state_dir` such that ordinary local/workspace packages use:

```text
<package-root>/.telos
```

while registry packages use `output_dir/build-state/...`.

Therefore deleting `--target-dir` is not sufficient to establish state-cold execution for local source packages. The old data remains valuable as **fresh-process / fresh-output-dir** evidence, but it must not be treated as proof that package compiler state was absent.

### Correction

The new harness copies selected package roots and path dependencies into a standalone sandbox. It removes package-root `.telos` state directories in that sandbox before each state-cold sample, leaving the developer worktree untouched.

## 1.2 `.telos` source markers are not compiler state

The repository also contains source-root/module marker files named `.telos`, for example:

```text
packages/cli/src/.telos
packages/measure/src/.telos
packages/measure/src/unit/.telos
packages/testkit/src/.telos
```

An over-broad cleanup that removes every path named `.telos` destroys source topology and causes the resolver to reject the package.

### Correction

Only package-root `.telos` **directories** belonging to the copied package closure are removed. Source marker files remain intact.

## 1.3 Whole-repository detached worktree changed invocation semantics

The first isolation implementation used a detached worktree containing the repository's root workspace manifest. Workspace discovery then validated `packages/universe` as an ordinary member and rejected its reserved namespace before the requested package check.

That was a harness-induced semantic difference, not a performance result.

### Correction

The benchmark sandbox contains the selected package closure only and intentionally does not contain the root workspace manifest. Path dependencies keep their original relative layout.

Invalid attempt evidence is retained in `evidence/2026-12-07-invalid-detached-worktree-attempt/`.

## 1.4 Cold/warm terminology was underspecified

Every existing Python timing sample launches a new process, so “warm” cannot mean process-warm.

This plan uses:

- **state-cold / fresh-process** — package compiler state and target output absent; new process;
- **state-warm / fresh-process** — package state and target output retained; new process;
- **retained-session** — same semantic/compiler session, measured separately later.

This prevents cross-process persistence and in-memory incremental reuse from being conflated.

---

# 2. Corrected benchmark tooling

The canonical harness is:

```text
scripts/archon_check_benchmark.py
```

It records:

- source HEAD;
- dirty-worktree status;
- exact release Archon SHA-256;
- exact Universe artifact SHA-256;
- host and architecture;
- Rust compiler version;
- command per sample;
- return code;
- stdout/stderr;
- raw wall times;
- median;
- median absolute deviation;
- min/max.

Package copying and cleanup are outside the timed region.

The corrected repeated release matrix is recorded in [evidence/2026-12-07-isolated-state-release/RESULTS.md](../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-isolated-state-release/RESULTS.md). All 24 package checks passed.

| Package | State-cold median (n=3) | Cold MAD | State-warm median (n=5) | Warm MAD | Warm / cold |
|---|---:|---:|---:|---:|---:|
| `cli` | **5,360.85 ms** | 38.24 ms | **5,393.70 ms** | 66.36 ms | **1.006×** |
| `measure` | **8,482.13 ms** | 340.76 ms | **8,708.57 ms** | 85.75 ms | **1.027×** |
| `weave-composable-api` | **27,180.17 ms** | 288.97 ms | **26,349.01 ms** | 367.56 ms | **0.969×** |

Raw samples:

```text
cli
  cold: [5399.09, 5360.85, 5213.49]
  warm: [5202.91, 5391.94, 5460.06, 5393.70, 5982.90]

measure
  cold: [8056.88, 8482.13, 8822.89]
  warm: [8794.32, 8870.85, 8708.57, 8584.67, 8645.28]

weave-composable-api
  cold: [27180.17, 27469.14, 25704.47]
  warm: [26018.41, 27222.28, 26773.05, 26349.01, 25981.45]
```

The Archon binary is the same SHA-256 as the earlier baseline (`4231d58e...`). The selected package trees (`cli`, `measure`, `weave-composable-api`, and copied path dependency `testkit`) were clean even though the wider developer worktree contained unrelated documentation/task edits and a test-only semantic edit.

### Result: state warmth has no material effect on root check latency

After correcting the protocol, the warm/cold ratios remain within ±3.1% of 1.0. There is no evidence that retaining package-root compiler state provides a meaningful fresh-process no-op fast path for these root checks.

This is stronger than the original baseline observation: the result now survives explicit isolation of package compiler state.

### Root source scaling remains extremely strong

For the default source trees checked by these three packages:

| Package | Telos source files | Source bytes | Cold median | ms/KiB |
|---|---:|---:|---:|---:|
| `cli` | 16 | 64,164 | 5,360.85 ms | 85.55 |
| `measure` | 30 | 89,443 | 8,482.13 ms | 97.11 |
| `weave-composable-api` | 45 | 257,953 | 27,180.17 ms | 107.90 |

The descriptive Pearson correlation between source bytes and state-cold wall time is **0.999923** across these three points. Three observations are far too few for statistical inference, and source bytes proxy declaration/expression/type complexity rather than causing time directly. Still, combined with the control-flow audit, the scaling is compelling evidence that root-program work—not package-state initialization—is the dominant variable across these dependency-light probes.

---

# 3. Root check control flow

## 3.1 Root `Check` bypasses the incremental artifact builder

At `archon/src/build.rs:657`, ordinary root execution handles `BuildAction::Check` separately from build/freeze:

```rust
BuildAction::Check => {
    let plan = ValidatedBuildPlan::new(
        self.plan(
            root,
            BuildAction::Check,
            &request.target,
            OutputRequest::CheckOnly,
            PackageOrigin::Workspace,
        )?
    )?;

    check_package(
        &plan,
        &self.toolchain.universe,
        &self.toolchain.limits,
    )?;

    None
}
```

The build/freeze path elsewhere uses `build_package_artifact_incremental`; root `check` does not.

This distinction is the highest-leverage source finding because the existing incremental engine already has exact-fresh classification and an unchanged early return.

## 3.2 `check_package` performs fresh graph realization and capture

At `telos-core/src/toolchain/execute.rs:413`:

```rust
pub fn check_package(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<(), PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    check_package_from_resolved_graph(graph, universe, limits)?;
    Ok(())
}
```

At `telos-core/src/modules/package_executable.rs:363`, check delegates to package capture and discards the result:

```rust
pub(crate) fn check_package_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<(), TeloscArtifactError> {
    capture_resolved_graph(&graph, universe, limits).map(|_| ())
}
```

## 3.3 Package capture starts the root semantic session cold

`capture_resolved_graph` reaches `PackageCompilerImage::capture_from_resolved_root` at `package_executable.rs:185`.

At `telos-core/src/modules/package_image.rs:214-227`, that entry point selects:

```rust
PackageSemanticSessionSeed::Cold
```

The same package-image implementation already has a `Resumed` seed and incremental query statistics. The reuse machinery exists, but the ordinary check entry point does not supply it.

## 3.4 Check-only capture constructs products that are later discarded

After semantic analysis, package capture continues through:

- `link_analyze_finalize_for_package_image` — `package_image.rs:346`;
- `CanonicalSemanticQueryImage::freeze_scoped` — line 414;
- dependency fingerprint aggregation;
- `DocumentationIndex::build_from_sources` — line 425;
- `capture_incremental_graph` — line 430.

Some of these products may be required to validate semantic completeness; others may be publication/tooling products. Their costs must be measured individually before removing or specializing them.

The defect is not “all of this work is unnecessary.” The defect is that **the current check boundary does not express which products are actually required by a check-only consumer**.

---

# 4. Existing incremental engine demonstrates the desired no-op shape

The package incremental engine already computes current source/module fingerprints and a build key before invoking the compiler.

At `telos-core/src/incremental/engine.rs:437-493`, an exact-fresh prior generation can return:

```rust
Disposition::Unchanged
```

without entering the compiler closure.

That is the architectural model the root check path should ultimately approach:

```text
current check authority/fingerprints
            |
            v
valid prior successful check generation?
       /             \
     yes              no
      |                |
authenticate        load reusable semantic state
required authority  and invalidate affected closure
      |                |
replay diagnostics  execute only required providers
      |
    return
```

Exact no-op optimization should be judged by **work not executed**, not by a slightly faster full semantic recomputation.

---

# 5. Fresh-process fixed floor

## 5.1 Toolchain loading reconstructs Universe every process

`archon/src/toolchain.rs:129` loads the selected toolchain on each process.

The current path performs:

```rust
let bytes = std::fs::read(&universe_path)?;
let digest = TeloscContainerView::parse(&bytes, &limits)?
    .header()
    .artifact_digest;

let universe = load_universe_telosc(&universe_path, &limits)?;
```

The second call opens/reads the artifact again and performs full semantic/module/query reconstruction.

The preliminary full read + container parse appears redundant because the resulting `LoadedUniverseArtifact` itself carries the authenticated artifact digest. This should be verified against authority-order invariants before removal.

More importantly, the full Universe artifact load is a fixed fresh-process cost and needs direct timing attribution.

## 5.2 Existing timings already expose the first decomposition

`LoadedUniverseArtifact` already stores `TeloscLoadTimings`:

```text
file_read
container_validation
section_validation
relocation
publication
```

Those loader timings are now exposed at the real Archon command boundary. The detailed matrices consistently show Universe section validation as the dominant fixed loader component, so no separate loader profiler is required for Q2.

---

# 6. Measured package-level attribution

The real CLI attribution matrix is now available. Five retained instrumented datasets document the observability progression, replication, and semantic drill-down:

- **Generation 1** — top-level Archon/toolchain/package spans plus query attribution; binary SHA-256 `ef0b2bc6991c438589d27812b58f073cb08b6dd813078a6ae391ece56caa82bc`; evidence under `evidence/2026-12-07-phase-attribution-release/`.
- **Generation 2 initial** — adds link/semantic/finalization decomposition and detailed incremental-graph timing distributions; binary SHA-256 `3b7e08968b2885c8b299519c1d02a39a8317579156aed907645ca40c2f522075`; evidence under `evidence/2026-12-07-phase-attribution-drilldown-release/`.
- **Generation 2 replication** — a fresh five-workload cold/warm matrix using the same `3b7e...` binary, with every JSON rendered through `summarize_archon_perf.py` and a cross-report `OVERVIEW.md`; evidence under `evidence/2026-12-07-phase-attribution-release-v2/`.
- **Generation 3 semantic update** — wires non-overlapping semantic-update child phases and profiles `cli`, `measure`, and WCA; binary SHA-256 `fdef90933f669c117870494db60830ae096ac1e8cfb9d207632aba742b191773`; evidence under `evidence/2026-12-07-semantic-update-attribution-release/`.
- **Generation 4 module-body drill-down** — nests module binding, module initializer, downstream callable-body, diagnostics, and publication-preparation ownership inside `semantic.update.module_bodies`; binary SHA-256 `49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278`; evidence under `evidence/2026-12-07-semantic-module-body-attribution-release/`.

The first three matrices cover all five representative workloads; the two semantic-focused matrices intentionally use the three dependency-light/root probes to isolate semantic scaling. All 42 instrumented checks across these accepted datasets succeeded. The observer-off Q1 matrix remains the authoritative absolute wall-time baseline; detailed matrices are ownership evidence.

## 6.1 Phase ownership

Generation 2 produced the following package-level decomposition:

| Package / state | Recorder | Toolchain load | Universe section validation | Package captures | Semantic update | Incremental graph |
|---|---:|---:|---:|---:|---:|---:|
| `cli` cold | 6,174 ms | 2,206 ms | 1,332 ms | 1 | 2,753 ms | 941 ms |
| `cli` warm | 5,525 ms | 2,101 ms | 1,226 ms | 1 | 2,439 ms | 831 ms |
| `measure` cold | 8,302 ms | 1,978 ms | 1,180 ms | 1 | 2,926 ms | 3,181 ms |
| `measure` warm | 8,359 ms | 2,016 ms | 1,225 ms | 1 | 2,947 ms | 3,214 ms |
| `weave-composable-api` cold | 26,877 ms | 2,079 ms | 1,281 ms | 1 | 12,411 ms | 12,050 ms |
| `weave-composable-api` warm | 27,092 ms | 2,047 ms | 1,202 ms | 1 | 12,977 ms | 11,751 ms |
| `weave` cold | 22,531 ms | 2,075 ms | 1,240 ms | 2 | 10,742 ms | 8,424 ms |
| `weave` warm | 19,009 ms | 2,032 ms | 1,200 ms | 1 | 8,932 ms | 7,567 ms |
| `ecom` cold | 37,110 ms | 2,136 ms | 1,268 ms | 4 | 14,913 ms | 15,895 ms |
| `ecom` warm | 14,447 ms | 2,012 ms | 1,200 ms | 1 | 4,880 ms | 6,176 ms |

Three conclusions are already decisive.

First, fresh-process toolchain loading is a stable approximately 2.0–2.2 s floor in the instrumented runs, with Universe section validation alone around 1.18–1.33 s. This confirms the fixed-process-floor hypothesis and justifies retaining the Universe loader target in the eventual optimization ranking.

Second, the old `compilation` bucket is now resolved: **semantic update owns almost all of it**. Link is only about 0.7–4.5 ms per package capture in the root probes, executable-link finalization is about 12–39 ms, and semantic session construction is about 18–29 ms. The next semantic optimization campaign therefore should not spend time on link mechanics before semantic-update internals are measured.

Third, check-only incremental graph capture is not a small tail. It is comparable to or larger than semantic analysis for several packages: 3.18 s versus 2.93 s on `measure`, 12.05 s versus 12.41 s on WCA, and 6.18 s versus 4.88 s on warm `ecom`.

## 6.2 Dependency state explains the large cold/warm delta on dependency-heavy packages

The corrected harness removes package-local state for the copied dependency closure, not merely the root output directory. That exposes a distinction that the earlier baseline hid.

- `weave` state-cold performs **2** package captures; state-warm performs **1**.
- `ecom` state-cold performs **4** package captures; state-warm performs **1**.
- Root-only `cli`, `measure`, and WCA perform **1** capture in both states.

Accordingly, `ecom` drops from 37.11 s cold to 14.45 s warm in generation 2, while `measure` and WCA remain effectively unchanged. This is dependency artifact reuse, not root-package semantic reuse. The root package is still freshly captured in the warm fresh-process path.

## 6.3 Incremental graph capture is dominated by portable identity conversion

Generation 2 times stable query-key conversion and dependency-key conversion while capturing persisted query evidence:

| Package / state | Graph time | Persisted nodes | Stable-key conversion | Dependency-key conversion | Persisted edges |
|---|---:|---:|---:|---:|---:|
| `cli` cold | 941 ms | 1,011 | 501 ms | 394 ms | 1,082 |
| `measure` cold | 3,181 ms | 1,866 | 1,951 ms | 1,211 ms | 1,171 |
| WCA cold | 12,050 ms | 3,791 | 6,574 ms | 4,767 ms | 3,892 |
| `weave` warm | 7,567 ms | 2,550 | 4,274 ms | 2,758 ms | 2,504 |
| `ecom` warm | 6,176 ms | 3,259 | 3,854 ms | 2,311 ms | 2,121 |

For WCA, the accumulated stable-key and dependency-conversion timers are of the same order as the full graph-capture span, and the v2 replication shows the same shape: 12.89 s graph capture, 7.09 s primary stable-key conversion and 4.97 s dependency conversion. These timers are nested inside node capture rather than independent wall-time partitions. In addition, stable-key sampling begins before a candidate is known to be persistable, so its sample count can exceed the final persisted-node count (WCA v2: 3,893 stable-key samples versus 3,791 persisted nodes). The correct conclusion is therefore ownership, not exact additivity: portable stable-identity construction dominates the measured graph-capture work. This is a high-confidence measured optimization target, but it remains **unactivated** until Q3 completes and the final cross-target ranking is ratified.

## 6.4 Semantic-update attribution closes the wall-time ownership gap

Generation 3 wired non-overlapping child phases directly into the real `SemanticWorkspaceSession::update_with_budget_and_cancel` path. Generation 4 then nested the only remaining coarse bucket, `semantic.update.module_bodies`, into module-value binding publication, value-import-order module initializer checking, downstream callable-body convergence, diagnostics projection, and publication-map preparation.

The final focused matrix reports **99.82–99.91% direct-child coverage of `semantic.update.total`** across cold and warm `cli`, `measure`, and WCA samples. The residual is only about **2.8–11.3 ms** per semantic update. The nested `module_bodies` span has effectively **100.00% child coverage**, with a residual around **0.002–0.004 ms**.

Cold semantic ownership in the final generation is:

| Workload | Semantic total | Downstream callable bodies | Initial callable bodies | Callable signatures | Conformances | Other semantic work |
|---|---:|---:|---:|---:|---:|---:|
| `cli` | 2.644 s | 1.348 s (50.98%) | 0.680 s (25.71%) | 0.419 s (15.84%) | 0.048 s (1.83%) | ~0.149 s |
| `measure` | 3.015 s | 1.733 s (57.48%) | 0.438 s (14.53%) | 0.071 s (2.35%) | 0.381 s (12.62%) | ~0.392 s |
| WCA | 11.769 s | 5.995 s (50.94%) | 3.205 s (27.23%) | 1.804 s (15.33%) | 0.264 s (2.24%) | ~0.501 s |

The decisive finding is that the former ~6 s WCA `module_bodies` bucket is **not module initialization or publication overhead**. In the final cold WCA sample, downstream callable-body convergence owns **5.995 s of 6.004 s** of `module_bodies`; module bindings are ~0.6 ms, module initializers ~1.6 ms, diagnostics ~4.6 ms, and publication preparation ~2.4 ms. The same shape holds for `cli` and `measure`: downstream callable-body convergence owns **98.6–99.9%** of `module_bodies`.

This also resolves the earlier query-timing gap. Query recomputation metrics remain valuable provider attribution but are not an additive wall-time partition because nested/re-entrant provider work overlaps. Phase ownership now shows where the wall clock is spent: repeated/downstream callable-body convergence is the largest semantic owner, followed by initial callable-body analysis and, on source-heavy packages, callable-signature work. `measure` additionally exposes material conformance and static-definition work.

Evidence is recorded in:

- `../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-semantic-update-attribution-release/SEMANTIC-ATTRIBUTION.md`;
- `../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-semantic-module-body-attribution-release/SEMANTIC-ATTRIBUTION.md`;
- `../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-semantic-module-body-attribution-release/MODULE-BODY-ATTRIBUTION.md`.

Q2 semantic phase/provider ownership is therefore **complete**. The next uncertainty is not “where does semantic time go?” but “which providers execute unnecessarily after specific edits, and which persisted values can avoid provider entry entirely?” That is the Q3 edited-source matrix.

## 6.5 Attribution-build overhead is visible and must not replace observer-off baselines

Generation-2 / generation-1 recorder elapsed ratios ranged from about 0.976× to 1.167× across the ten single samples. Some of that range is normal single-run thermal/page-cache noise, but the detailed per-node `Instant` sampling also adds real work. Therefore:

- observer-off release measurements remain the source of truth for absolute latency and before/after optimization qualification;
- detailed observability builds are for ownership, scaling, query/provider and structural attribution;
- matched observer-off runs are required to certify any optimization speedup.

Recent Wave A structural improvements remain valid evidence. Q2 now closes the semantic-update attribution gap; Q3 edit-locality measurements are still required before those improvements or new semantic tickets are promoted as release-performance priorities.

## 6.6 Current-binary replication confirms ownership and package scaling

The fresh `2026-12-07-phase-attribution-release-v2` matrix reran the same five workloads with the same generation-2 binary (`3b7e0896...`). All 10 checks succeeded and all 10 detailed reports were emitted. Absolute single-sample times moved enough between the two generation-2 matrices to reinforce that these detailed runs are attribution evidence rather than latency certification, but the structural conclusions replicated:

| Package | v2 cold | v2 warm | Warm / cold | Cold captures | Warm captures | Cold semantic update | Cold graph canonicalization |
|---|---:|---:|---:|---:|---:|---:|---:|
| `cli` | 6.285 s | 6.173 s | 0.982× | 1 | 1 | 2.819 s | 0.864 s |
| `measure` | 8.717 s | 9.840 s | 1.129× | 1 | 1 | 2.980 s | 3.295 s |
| WCA | 28.242 s | 26.820 s | 0.950× | 1 | 1 | 12.946 s | 12.888 s |
| `weave` | 19.921 s | 17.376 s | 0.872× | 2 | 1 | 9.410 s aggregate | 7.302 s aggregate |
| `ecom` | 34.079 s | 14.076 s | 0.413× | 4 | 1 | 13.818 s aggregate | 14.111 s aggregate |

For dependency-light probes, state warmth again provides no consistent root-package speedup: `cli`, `measure`, and WCA each perform one package capture in both states and retain essentially the same semantic/query shape. For dependency-heavy probes, warm execution avoids dependency package captures, explaining the large `weave`/`ecom` deltas without implying root semantic reuse.

The graph drill-down also scales strongly with persisted graph size and key complexity. Cold persisted-node counts rise from 1,011 (`cli`) to 1,866 (`measure`) to 3,791 (WCA), while graph canonicalization rises from 0.864 s to 3.295 s to 12.888 s. Average primary stable-key conversion likewise rises from roughly 0.45 ms to 1.08 ms to 1.82 ms per sampled key. That does not prove a single asymptotic cause—the workloads have different key shapes—but it rules out treating graph capture as a fixed per-node serialization tail.

The latest cross-package summary is `../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-phase-attribution-release-v2/OVERVIEW.md`; each of the ten JSON reports also has an adjacent `.summary.md` rendering.

---

# 7. Measurement program required before optimization activation

## 7.1 Release wall-time matrix

First record the corrected 3× cold / 5× warm fresh-process matrix for:

- `cli`;
- `measure`;
- `weave-composable-api`.

These have no normal production dependency graph in their default library check and are therefore strong probes of root-package work.

Then add:

- `weave`;
- `ecom`;
- canonical `universe` as a separately interpreted path.

## 7.2 Phase attribution

**Status: COMPLETE.** Package-level real-CLI ownership, semantic-update internal ownership, check-only products, Universe loading, dependency captures, query-family/provider attribution, and incremental-graph drill-down are all measured. The final semantic-focused generation covers more than 99.8% of `semantic.update.total` and fully decomposes the former `module_bodies` hotspot.

The latest semantic summaries are `../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-semantic-module-body-attribution-release/SEMANTIC-ATTRIBUTION.md` and `MODULE-BODY-ATTRIBUTION.md`. The latest five-workload package-level summary remains `../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-phase-attribution-release-v2/OVERVIEW.md`.

The real CLI path needs inclusive/exclusive ownership for:

```text
toolchain load
project/workspace resolution
dependency build
graph realization
dependency admission
root source discovery/parse/interface
link
semantic update
executable-link finalization
query freeze
dependency fingerprint capture
documentation index
incremental graph capture
diagnostics/output
```

Semantic attribution must record actual provider entry and provider wall time by query kind/owner.

## 7.3 Incremental edit matrix

After exact no-op attribution:

- private body edit;
- public signature edit;
- import edit;
- conformance edit;
- dependency body edit;
- dependency public-interface edit;
- edit → revert.

For a one-body edit, the principal target is:

```text
unrelated eligible body providers == 0
```

A query reported green after provider execution does not satisfy that target.

---

# 8. Provisional optimization targets

Q2 attribution is complete. These targets remain **provisional until the Q3 edited-source locality/reuse matrix is complete**.

## Target A — exact no-op root check generation

Expected leverage: **extreme for developer iteration**.

The end state should allow a fresh process to validate a prior successful check generation from complete source/compiler/toolchain/dependency authority and return without root semantic provider execution.

Acceptance direction:

```text
root provider executions      = 0
root queries recomputed       = 0
root callable bodies checked  = 0
root query image rebuilt      = 0
```

except for work proven necessary to authenticate current authority.

Likely owning tasks: `opt.compile.package-build-scheduling-and-incrementality`, `opt.compile.qualification-baseline`, then pre-provider persistence tasks as required.

## Target B — cross-process semantic value reuse before provider entry

Expected leverage: **very high for small edits**.

The package-image `Resumed` path and existing query graph are the starting substrate. Cross-process persistence must provide actual reusable values, not only evidence that a prior query was green.

Likely owner: `opt.compile.pre-provider-reuse` plus `opt.compile.pre-provider-query-gates` and semantic body/proof persistence tasks.

This task remains planned until Q3 establishes edit-locality/reuse behavior and the final target ranking activates it.

## Target C — fixed fresh-process Universe load floor

Expected leverage: **material fixed-floor candidate**.

Detailed attribution puts fresh-process toolchain load around 2 s on the representative runs, with Universe section validation around 1.2–1.6 s and therefore the dominant loader component. First remove demonstrably redundant read/validation work, then evaluate lazy/demand-driven semantic import only if matched observer-off measurements confirm that the loader floor remains material.

Likely owner: `opt.artifact.io-and-validation-reuse`; `opt.compile.lazy-semantic-import` only after Q3/final target ratification.

## Target D — check-only incremental-graph specialization

Expected leverage: **high for medium/large checks**.

Incremental-graph canonicalization is now a measured first-order cost rather than an unknown tail: roughly 0.86–1.12 s on `cli`, 3.30–3.93 s on `measure`, and 12.37–12.89 s on WCA in the v2 detailed matrix. Stable query-key and dependency-key conversion dominate the nested node-capture work. The final design question is whether check correctness actually requires constructing/persisting the full portable graph on every root check; if it does, stable identity conversion needs a cheaper representation/reuse path. Observer-off before/after measurements remain required for certification.

## Target E — semantic callable-body convergence and unavoidable cold semantic work

Expected leverage: **very high inside semantic execution, with avoidable fraction still gated by Q3**.

Q2 identifies downstream callable-body convergence as the dominant semantic phase: about 50–58% of total semantic wall time on the focused probes. Initial callable-body analysis adds another ~15–27%, and callable-signature work reaches ~15% on `cli`/WCA; `measure` additionally spends ~13% in conformances and ~6% in static definitions. Q3 must distinguish work that should be eliminated through pre-provider reuse/local invalidation from work that is genuinely unavoidable after each edit. Only the latter should drive CFG, inference, proof/memoization, candidate-index, substitution, or static-evaluation micro-optimization.

---

# 9. Decision rule for final ranking

Each final optimization direction will be scored against:

```text
measured wall time affected
× avoidable fraction
× developer-workload frequency
÷ implementation and correctness risk
```

This deliberately favors eliminating 20 seconds of no-op work over shaving a small percentage from a subsystem that should not have executed.

---

# 10. Current verdict

The strongest finding is already source-confirmed:

> **The root check path does not currently consume the package incremental engine's exact-fresh short circuit, even though that infrastructure exists for build/freeze.**

The corrected observer-off release matrix establishes that package-state isolation does not materially change fresh-process root check latency for the three dependency-light probes: warm/cold is 1.006×, 1.027× and 0.969×. Two independent generation-2 detailed matrices now replicate the package-level ownership picture: toolchain load is a roughly 2 s fresh-process floor, semantic update owns compilation, incremental-graph canonicalization is a first-order cost, and warm dependency-heavy runs become faster primarily by avoiding dependency package captures rather than by reusing the root semantic session.

Q2 now closes the attribution question decisively: downstream callable-body convergence is the dominant semantic owner, incremental-graph stable/dependency-key conversion is a separate first-order check-only product cost, and Universe loading remains the stable fresh-process floor. No optimization ticket is activated by this measurement turn.

The next bounded step is **Q3 edited-source locality/reuse measurement**: private-body, public-signature, import, conformance, dependency-body, dependency-interface, and edit→revert cases. Q3 must establish which providers execute, which queries are reused before provider entry, and the invalidation fanout for each edit class. Only after that matrix should the provisional optimization targets be ratified and lifecycle tasks moved into implementation.
