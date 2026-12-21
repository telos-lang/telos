# Status

Date: 2026-12-20<br>
State: **ACQ-039 qualified; fresh V76 observer-off release baseline recorded (`../../../../logs/planning/optimization/compiler/archon/evidence/v76-baseline-2026-12-20/RESULTS.md`); `packages/telos-semantic` Gate G0 110/110 PASS; Q3 edited-source matrix & ACQ-040–044 open**<br>
Primary lifecycle task: [opt.compile.qualification-baseline](../../../../tasks/open/opt.compile.qualification-baseline.md)

## Current gate

**ACQ-039 is the checked-body acquisition stopping boundary.** Its provider-avoidance implementation and qualification evidence are approved. Persistent acquisition, receiving-generation authority, transport, economics, and production policy remain deferred to ACQ-040/042/041/043/044.

The fresh V76 observer-off release `archon check` baseline (`../../../../logs/planning/optimization/compiler/archon/evidence/v76-baseline-2026-12-20/RESULTS.md`) records: `cli` 1973.28 ms cold / 1755.46 ms warm (0.890×), `measure` 1662.22 ms cold / 1599.09 ms warm (0.962×), `semver` 1306.02 ms cold / 1270.10 ms warm (0.972×), and `telos` 16456.19 ms cold / 3447.33 ms warm (0.209×). `packages/telos-semantic` Gate G0 passes 110/110 in a single run. Q3 edited-source locality/reuse matrix and ACQ-040–044 remain open.

The audit described `packages/telos` as a root Cargo workspace member. The live root `Cargo.toml` lists Rust crates explicitly and does not include `packages/*`, so Cargo workspace exclusion would not address standalone Archon checks.

## Historical Q2/Q3 planning state (2026-12-07)

The following Q2/Q3 notes record the qualification plan's earlier gate. They remain useful history; the ACQ-039 and integration-stabilization state above is current.

## Completed in this plan

- [x] Audited the existing release baseline and identified that deleting only `--target-dir` does not make local/workspace package compiler state cold.
- [x] Identified that source-root `.telos` files are semantic/module markers and must not be deleted as compiler state.
- [x] Added `scripts/archon_check_benchmark.py`.
- [x] Harness isolates selected package/path-dependency closures in a standalone temporary sandbox, preserving source markers and keeping developer package state untouched.
- [x] Harness records exact Archon and Universe hashes, source commit, dirty-worktree status, host, Rust version, commands, raw logs, medians and MAD.
- [x] 1×1 `cli` smoke passed with the release binary and returned `checked cli 0.1.0: no errors`.
- [x] 3× state-cold / 5× state-warm observer-off release matrix for `cli`, `measure`, and `weave-composable-api` — 24/24 checks passed; warm/cold ratios 1.006×, 1.027× and 0.969× respectively.
- [x] Added real CLI observability controls: `--perf-report`, `--perf-level`, and `--perf-run-id` on observability-enabled Archon builds.
- [x] Added top-level Archon/toolchain/package spans, Universe loader spans, scheduler context propagation, query-report summarization, and cross-report comparison tooling.
- [x] Collected first-generation detailed cold/warm reports for `cli`, `measure`, `weave-composable-api`, `weave`, and `ecom` — 10/10 checks passed.
- [x] Added link/semantic/finalization drill-down plus incremental-graph detailed distributions; rebuilt from the preserved Cargo target and collected a second matched five-package cold/warm matrix — 10/10 checks passed.
- [x] Replicated the current `3b7e0896...` observability binary in `2026-12-07-phase-attribution-release-v2` — another 10/10 checks passed; all ten JSON reports have adjacent summaries and the matrix has a cross-report `OVERVIEW.md`.
- [x] Quantified the previously opaque incremental graph cost: stable query-key and dependency-key conversion dominate nested node-capture work across representative packages. Their accumulated timers are diagnostic ownership evidence rather than additive wall-time partitions, and stable-key samples may include candidates later rejected from persistence.
- [x] Added non-overlapping semantic-update phase ownership and recorded focused cold/warm `cli`, `measure`, and WCA reports with binary `fdef90933f66...`; direct-child coverage is above 99.8%.
- [x] Drilled `semantic.update.module_bodies` into module bindings, module initializers, downstream callable-body convergence, diagnostics, and publication preparation with binary `49a3d8097a6d...`; nested child coverage is effectively 100%, and downstream callable-body convergence owns 98.6–99.9% of that bucket.
- [x] Closed Q2 phase/provider attribution: downstream callable-body convergence owns roughly 50–58% of total semantic wall time on the focused probes, with initial callable bodies and callable signatures the next major source-heavy owners.
- [x] Completed source/history diagnosis of the downstream body bucket: the dominant late module-value body pass is a regression of the earlier dependency-sensitive staging invariant. Recorded plan-local ACQ-003 and broadened ACQ-001 to check-minimal compiler-image product specialization; neither ticket is activated in the global task lifecycle.
- [ ] Edited-source locality/reuse matrix.
- [x] Implemented and release-certified ACQ-001 (Stages A/B/C), ACQ-003, and ACQ-002 Phase A on `feat/const-data` (`72e22ce16`, release binary `archon.acq-72e22ce169a5`, SHA-256 `c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d`).
  - Observer-off warm medians vs `49a3d8097a6d`: `cli` 5,681 ms -> 4,104 ms (1.38x), `measure` 8,303 ms -> 3,672 ms (2.26x), `ecom` 14,252 ms -> 7,079 ms (2.01x), `weave-composable-api` 27,225 ms -> 8,613 ms (3.16x).
  - ACQ-002 Phase A exact hit on `ecom` (after `archon build`): 3,498 ms median (`package.capture.total = 0`, `semantic.update.total = 0`).
  - Opt logs: [ACQ-001](../../../../logs/opt/2026-12-07-archon-check-skip-discarded-compiler-image.md), [ACQ-003](../../../../logs/opt/2026-12-07-semantic-module-value-body-staging.md), [ACQ-002 Phase A](../../../../logs/opt/2026-12-07-archon-check-exact-noop-freshness.md).

## Invalid measurement attempts retained deliberately

### Detached-worktree attempt

The first harness version created a detached worktree containing the repository workspace manifest. Workspace discovery then validated `packages/universe` as an ordinary workspace member and rejected its reserved `universe` namespace before checking the requested package. Those ~8–12 ms failures are **not performance measurements**.

Evidence is retained under:

`evidence/2026-12-07-invalid-detached-worktree-attempt/`

### Over-broad `.telos` cleanup

A subsequent smoke removed every path named `.telos`, including required `src/.telos` source-root marker files. Archon correctly rejected the sandbox with `Project source root ... is missing .telos`. No result from that attempt is accepted or stored as qualification evidence.

The harness now removes only package-root `.telos` directories for the copied package closure.

## Historical task lifecycle note (2026-12-07)

No lifecycle move is required in this turn: `opt.compile.qualification-baseline` is already under `docs/workflow/tasks/open`.

Planned optimization tasks such as `opt.compile.pre-provider-reuse` and `opt.compile.lazy-semantic-import` remain planned through Q3 and final target ratification. When a measured target is selected for implementation, its lifecycle task must be moved to `open` before implementation proceeds.

## Historical next step recorded on 2026-12-07

At the time, the planned next step was the Q3 edited-source locality/reuse matrix across private-body, public-signature, import, conformance, dependency-body, dependency-interface, and edit/revert cases. ACQ-039 later established a provider-avoidance stopping boundary, but the matrix remains open. Resolve the facade integration gate before deciding whether that historical Q3 gate should be resumed.

The earlier instruction to defer optimization tickets until Q3 completion is retained as historical planning context. The current instruction is to stabilize the promoted package integration before opening ACQ-040.

## 2026-12-08 — runtime execution authority and remaining priorities

See [indexed runtime authority opt log](../../../../logs/opt/2026-12-08-artifact-index-runtime-execution-authority.md) and [native-context/executable investigation](analysis/post-acq004-native-context-executable-authority.md). Focused debug verification complete; release and broader artifact regression gates open. Native setup reuse and wrapper indexing remain implementation targets.

## 2026-12-08 — native signature context reuse and wrapper indexing

See [opt log](../../../../logs/opt/2026-12-08-semantic-reuse-native-signature-context.md) and [full analysis](analysis/post-acq004-native-context-reuse-wrapper-index.md). WCA debug signature phase 9673.285 -> 927.573 ms, 769 native constructions -> 1. Wrapper index passes focused differential tests but no demonstrated net wall-time gain. Next measure first-use canonical intrinsic registry/Universe baseline, then provenance collection. Release qualification remains open.

## 2026-12-08 — narrow wrapper bootstrap removal and provenance/availability reuse

See [opt log](../../../../logs/opt/2026-12-08-check-wrapper-bootstrap-provenance-availability.md) and [full analysis](analysis/post-acq004-wrapper-bootstrap-provenance-availability.md). WCA wrapper 1004.037 -> 4.097 ms, native availability 436.537 -> 26.811 ms, provenance 889.645 -> 670.584 ms. Four-workload debug matrix 8/8 and strict attribution 8/8. Ecom retains full canonical registry initialization outside wrapper phase (1019.243 ms warm). Next exact registry caller attribution, provenance forwarded-authority/capture indexes, and checker/conformance/static subcomponent attribution. Release qualification remains open.


## 2026-12-08 — Ecom cold graph critical path

The subsequent Ecom-specific handoff ratified T0154, now open. Preserved release attribution showed graph capture 9.128 s (48.2% cold command). Implemented scoped revision identity reuse, split graph node mapping from actual ordering, and verified ten focused tests. Candidate detailed debug Ecom graph capture 24.211 s -> 0.127 s; cold command 58.386 s -> 34.559 s; 8,917 fallback requests require six actual scans. Candidate release not rebuilt. Q3 and broader qualification remain open. See [critical path](analysis/ecom-check-critical-path.md) and [opt log](../../../../logs/opt/2026-12-08-incremental-graph-source-revision-reuse.md).

## 2026-12-08 — Ecom state matrix

All C0-C2/W0-W1/E1-E4/H1 scenario categories exercised, 18/18 preserved-release commands successful including setup/reverts. W0 3.786 s / 362 body recomputations; W1 2.704 s / zero semantic capture. Measure revert restores generation key but not artifact digest; root freshness remains a miss. ACQ-002 Phase B requires compiler-only publication/admission measurements. Q3 provider-locality and T0154 release qualification remain open. See [matrix results](../../../../logs/opt/results/release-2026-12-08/2026-12-08-ecom-release-state-matrix.md).

## 2026-12-08 — Measure artifact identity reversion parity

Identified and fixed portable semantic dependency ordering and two metadata root census order leaks. Strict five-stage Measure byte parity and four-stage Ecom private dependency edit/revert debug matrix passed. Reversion now restores dependency artifact identity and skips Ecom root capture. Existing package-incrementality task remains open for wider regression. See [analysis](analysis/measure-artifact-reversion-parity.md). T0154 release qualification and ACQ-002 Phase B remain open.

## 2026-12-08 — exact historical generation restoration

Shared typed validated incremental engine restores exact retained generation by BuildKey with ordinary admission and atomic promotion. 15/15 isolated incremental tests, 4/4 Ecom checks/build, 10/10 Measure builds including manifest-evicted reconstruction parity. Ecom dependency reversion debug 14.656 s → 7.769 s, 327 → 0 bodies; no release claim. See [analysis](analysis/historical-generation-reuse.md) and [opt log](../../../../logs/opt/2026-12-08-historical-generation-restoration.md). T0154 release qualification, ACQ-002 Phase B, broader artifact suite, and fixed-cost admission/bootstrap remain open.

## 2026-12-08 — canonical intrinsic registry bootstrap

Exact first-use caller attributed to executable artifact validation on warm checks and semantic lowering on build. Verified source/catalog projection matches all 51 bindings and native keys, edited live source fallback passed. Ecom focused debug 4/4; registry warm 1041.336 -> 12.225 ms, no full baseline build, restore 7768.504 -> 6017.827 ms with zero semantic work. Cold wall increased. See [analysis](analysis/intrinsic-registry-bootstrap.md) and [opt log](../../../../logs/opt/2026-12-08-runtime-intrinsic-registry-projection.md). Broader, embedded runtime, receipt refresh and release gates open; T0154 and ACQ-002 Phase B still open.

## 2026-12-08 — validation-local provenance indexes

Reclaimed 11.36 GiB while preserving incremental targets and baselines. Indexed forwarding caller authority and nested closure capture adjacency with bounded fallible scratch and scan fallback. Ecom debug D0-check 5972.440 -> 5275.923 ms, Universe provenance 674.376 -> 284.881 ms, forwarded authority 290.903 -> 29.283 ms. All four matrix commands pass; 31 selected core tests pass across original/isolated artifact runs, 4 registry unit tests pass. Strict producer manifest mismatch remains a distinct qualification gate. See [analysis](analysis/executable-provenance-indexes.md) and [opt log](../../../../logs/opt/2026-12-08-executable-provenance-indexes.md). Next target exact artifact admission/import attribution and command-local prefix authority. Release and full gates open.

## 2026-12-08 — retrospective implementation/result reconciliation

Registered 15 missing plan-local implementation tickets (ACQ-004 and ACQ-006–019), retaining ACQ-005 as reserved/deferred and ACQ-001–003 unchanged. Nine missing standalone achievement logs added, six previously dedicated logs linked, shared historical results preserved. Register statuses now distinguish structural, historical release, and focused debug qualification. ACQ-004 release matrix 32/32 checks; historical detailed attribution has recorder interval defects fixed subsequently. No new benchmark, code change, task promotion or closure. Existing qualification gates remain open. See [ticket register](tickets/README.md) and [opt log index](../../../../logs/opt/README.md).

## 2026-12-08 — ACQ-020 attribution and ACQ-021 transport reuse

See [analysis](analysis/artifact-admission-import-attribution.md) and [ACQ-020](../../../../tasks/closed/opt.compile.archon.artifact-admission-import-attribution.md) and [ACQ-021](../../../../tasks/closed/opt.compile.archon.reuse-authenticated-package-transport.md). Four exact-hit package admissions, eight package imports plus Universe, two portable-prefix candidates but zero full-tag context matches. Removed second authentication within each admission (eight exact-hit parses); four Ecom scenarios and strict attribution passed. No demonstrated wall gain; cold overlap excluded, seven focused tests passed; feature-off gate remains open. Next importer subfamily attribution; typed prefix reuse still open.


## 2026-12-08 — 08:08 release package matrix

40/44 checks passed across 11 packages (known nanoid failure). Relative to previous expanded release, ten successful package cold medians sum to 31.457 s from 44.613 s (-29.49%); warm 22.353 s from 23.375 s (-4.37%). Ecom cold 18.552 -> 9.702 s; WCA small apparent regression requires repeats. Same Universe, dirty source, one cold/three warm, no perf report. Release executable digest matches pre-selected-opt snapshot; exact build-time source and separate feature-off qualification remain open. See [results](../../../../logs/opt/results/release-2026-12-08/2026-12-08-archon-check-release-0808.md).


## 2026-12-08 — ACQ-022–024 selected slices

[Analysis](analysis/selected-importer-and-prior-acquisition.md), [evidence](../../../../logs/planning/optimization/compiler/archon/evidence/acq-022-024-selected-20261208/). Duplicate binding-denotation reconstruction removed; focused budget/malformed-binding test passed. Typed prior acquisition experiment: Ecom edited-root 362 -> 329 body recomputes but 10317.75 -> 11672.07 ms wall (additional admission); preserve opt-in experimental API and default exact-only path. Dependency classifier distinguishes module-world equality, but no cross-generation reuse is authorized; complete observed product/candidate authority and relocation first. Pre-slice release and Universe preserved. No lifecycle closure or isolated release gain claim.

Final gated verification: 17/17 incremental tests, expanded package parity and debug build passed. Full suite regenerated configured Universe; exact prior projection restored, matching retained generation selected, new history kept. See evidence correction; future full suites isolate Universe paths.

## 2026-12-08 — release provenance and pinned repeat investigation

See [analysis](analysis/release-0808-provenance-and-followup.md). 08:08 binary predates ACQ-022–024; initial release benchmark overlapped debug compilation. Follow-up uncovered live Universe replacement during UIC-01, restored by implementation agent; affected dataset excluded. Pinned original toolchain WCA repeat 2996.11/3064.22 ms (8/8), minor regression not reproduced. Ecom pinned detailed graph capture 23.61 ms, semantic update 4014.62/1223.84 ms, toolchain 978.88/943.61 ms. Final selected-slice and feature-off releases, machine-exclusive 3/5 matrix, and canonical harness toolchain isolation remain open. No compiler changes or lifecycle closure.


## 2026-12-08 — ACQ-025/026

Ordinary explicit candidate bucket observation before both fallback paths; six-revision negative/positive/ambiguity test passes with unchanged unrelated consumer revision. Shared exact conformance match slice between fingerprint and dependency capture; four unit tests pass, one contribution instead of two in focused fixture. 84/87 first-slice wider tests; three failures reproduce on older 02:07 test binary. S8/S9A remain open: guarded/derived and associated discovery, rejected proof authority, trait/target-specific generic catalog. [Analysis](analysis/open-world-dispatch-observations-and-exact-match-reuse.md).

Final ACQ-025/026 candidate: 4/4 generic-conformance unit, 18/18 incremental integration tests and debug build passed; Ecom isolated cold/warm checks 2/2 pass. No latency comparison; debug detailed 33.146/10.445 s. Original Universe hash unchanged; release preserved. S8/S9A/T0095 remain open.


## 2026-12-08 — ACQ-027

Guarded dispatch selector/side discovery root added to live callable-body graph, including empty sets. Existing explicit bucket and portable schema unchanged. Eight-revision incremental/cold regression passes after fixing retired-head replay leaving stale empty bucket. Unsupported canonical/SessionOnly private persistence. Proof prerequisite completeness and other checker consumers remain gated. [Analysis](analysis/guarded-dispatch-selector-authority.md).

Final ACQ-027 verification: 19/19 incremental, 6/6 policy, 1/1 manifest, 4/4 generic conformance, debug build and four Ecom smoke commands pass. Matched debug single samples: cold +1.13%, warm +4.14%; body/proof counts unchanged. No demonstrated speedup; repeated discovery fingerprint cost remains a target. Original Universe and release preserved. T0093/T0094/T0095 remain open.


## 2026-12-08 — ACQ-028

Prepared revision-local guarded discovery authority shared across ten conformance views, exact old fingerprint parity; 1/1 unit and 19/19 incremental tests, semantic check, debug build and Ecom 4/4 passed. 25 populated buckets/1 participating surface per build, 1.071/0.303 ms preparation cold/warm. Matched debug single sample -1.85%/-0.34%, unchanged semantic work counts, no qualified latency gain. [Analysis](analysis/prepared-guarded-discovery-authority.md). Rejected proof prerequisite authority next; T0093/T0094/T0095 open.


ACQ-029: contextual proof read frontier, 21/21 integration, 4/4 unit, debug build. Recovered Ecom smoke 4/4, unqualified wall regression with remote interruption; see [analysis](analysis/contextual-dispatch-proof-read-frontier.md).


## 2026-12-08 — ACQ-030

[Exact/target-wide discovery](analysis/live-conformance-discovery-partitions.md): third-module implied-parent addition/removal regression passes, 22/22 incremental, 6/6 policy, 1/1 manifest, 4/4 proof unit, debug build and Ecom 4/4. Detailed debug single sample -7.24%/-2.42%, no qualified gain, +224 cold bucket reads and unchanged proof/body counts. Coarse catalogs retained; rejected witness/trait contract authority and other read families still open. ACQ-029 recovered evidence and ticket recorded; interrupted timing not causal. Original Universe preserved, no release or feature-off qualification.


## 2026-12-08 — ACQ-031

[Contextual rejected supertrait contracts](analysis/contextual-rejected-supertrait-contract-authority.md): baseline stale dispatch 0 vs cold 1 with existing head; candidate three-revision parity, 23/23 incremental. Existing TraitSurface authority, no query/policy change. Witness and remaining proof/body census gates open; 11/11 unit/policy/manifest tests, debug build, Ecom 4/4 passed; timing excluded due to competing compilation.


## 2026-12-08 — ACQ-032

[Existing rejected witness-plan authority](analysis/contextual-rejected-witness-plan-authority.md): baseline cold parity already passes, rejected direct edge missing; candidate exact observed fingerprint and parity, 24/24 incremental, debug build passed. No speed or stale-result repair claim, no persistence promotion. T0093/T0094/T0095 remain open. Prioritize narrow certified body-value acquisition with measured net cost alongside remaining proof census.


## 2026-12-08 — ACQ-033

[Prior body acquisition boundary and exact prefix reuse](analysis/prior-body-value-acquisition-and-exact-prefix-reuse.md): imported callable values lack source-only authority and original query evidence; no body seeding. Exact authenticated prior dependency prefix reused, 8/8 plan parity, debug build, Ecom edited admission sets 6 -> 5, decodes 15 -> 12, wall -6.98% single detailed debug sample; 329 body recomputes unchanged. Framework object digests differ across cold arms, unresolved; no release qualification or default changed-source promotion.


## 2026-12-08 — ACQ-034

[Callable-body acquisition census](analysis/callable-body-acquisition-eligibility-census.md): 4/960 strict literal-getter candidates cold closure, 0/298 edited Ecom; relaxed intersection 2 bodies/0.74 ms edited; module functions 1653/1943 ms checker work. No cache-policy promotion. Prioritize complete checked module-function value roundtrip, source-only fields and exact observed authority. T0094/T0095 open.


## 2026-12-08 — ACQ-035 A/B

[Checked-body send facts roundtrip](analysis/checked-body-send-facts-roundtrip.md): cfg(test) prototype reconstructs two proven, two checked boundaries, two receiver surfaces, one bilateral plan and 11 validity dependency identities from an authored module-function fixture over fresh type-store relocation; canonical re-export and neighboring suite 3/3 pass. No full value equality, production admission or observed edge certificate. T0094/T0095 open; ACQ-035 partial.


## 2026-12-08 — ACQ-035 C

[Real Ecom roundtrip and authority blockers](analysis/checked-body-ecom-roundtrip-and-authority-blockers.md): initial standalone type importer refuses package owner; exact source-catalog probe reconstructs all 3 target bodies, V1 base and supplemental/phase equality 3/3 but product fingerprint 1/3. Component diagnostic identifies differing binding IDs in two bodies, dependent expressions/matches/exit facts. Exact native frontiers 95/69/55 edges all current at request return; same keys but 3+3 changed DataDeclaration fingerprints. Source/input/final body product stable. Prioritize ACQ-036 A binding relocation and ACQ-037 A portable DataDeclaration authority. No actual acquisition or speed claim.


## 2026-12-08 — ACQ-036 A

[Source-native binding relocation](analysis/source-native-binding-relocation.md): single-body explicit ordinal-to-native binding decoder across callable binding consumers, default artifact dense mode retained. Ecom cold and edited builds 2/2; V1/V2, supplemental, observed import phase, native expression/binding IDs and body FP 6/6; component mismatches eliminated. Source attachment authority and remaining source-only products still open. No acquisition, persistence promotion or release run.


## 2026-12-08 — ACQ-036 B

[Checked-body source attachment receipt](analysis/checked-body-source-attachment-receipt.md): trusted in-memory receipt validates exact module bytes, AST function coordinates, binding identities/sites and typed record/supplement/graph completeness. Actual module lexical namespace; rebuild formal attachments from reconstructed analysis and scope. Focused negative regression passed, Ecom cold/edited 6/6 source receipt/formal attachment/V2/body FP parity. Durable authentication, cross-generation source authority, missing source facts and portable query frontier open. No provider installation or release run by this slice; concurrent unrelated processes invalidate timing qualification.


## 2026-12-08 — ACQ-037 A

[Portable DataDeclaration fingerprints](analysis/portable-data-declaration-fingerprints.md): old raw-slot algorithm demonstrated false-red and false-green; shared portable input/product hashing through native and artifact paths. Focused tests and adjacent suite 30/30, debug build, Ecom cold/edit 2/2. Six changed DataDeclaration observed fingerprints eliminated; 219/219 selected native edges stable and current, six receipt/attachment/V2/body product roundtrips pass. No provider avoidance, portable edge codec or speed qualification. No release run. Storage near 6.5 GiB; stop additional builds.


## 2026-12-08 — ACQ-037 B/C

[Portable observed CallableBody frontier](analysis/portable-observed-callable-dependency-frontier.md): compiler-private typed key contract covers the selected 15/15 query families and roundtrips 219/219 observations for all three Ecom qualification bodies in cold/edit runs, with 0 lost/added/changed observations. Conflicting duplicates, unsupported kinds and incomplete trusted frontiers reject. Receiving-generation currentness reuses the existing mutation-free SemanticDb publication validator; all six selected captures are current with zero stale edges. No body installation or provider avoidance.

[Portable EnumDeclaration fingerprints](analysis/portable-enum-declaration-fingerprints.md): raw-slot instability reproduced and replaced with store-aware PortableIdentity hashing plus audited enum/variant/constructor/case/visibility authority. Focused regression, structural artifact reconstruction, neighboring fingerprint suite 10/10, debug build and Ecom cold/edit pass; selected frontier remains 219/219 with 0 changes. No release run or latency claim. T0094/T0095 remain open pending complete checked-value authority and actual pre-provider acquisition.


## 2026-12-08 — ACQ-038 A/B

[Reconstructed checked-body acquisition](../../../../tasks/open/opt.compile.archon.reconstructed-checked-body-acquisition.md): focused pre-provider regressions pass 4/4 and fresh-store roundtrip passes 1/1. The debug Archon build passed. Selected Ecom W1/E1 shadow installation passed 6/6 with exact frontiers 55/95/69, matching body fingerprints, source/formal attachments, expression/binding identities, and no differing components. Repository and retained Universe hashes stayed unchanged. Candidate capture now accepts exact current aggregate-only immutable dependency fingerprints; fail-closed tests still pass. The receiver uses copied producer dependency authority, and an explicit provider invocation counter remains open. No release measurement or persistent cross-process claim. T0094/T0095 remain open. Evidence: [ACQ-038b](../../../../logs/planning/optimization/compiler/archon/evidence/acq-038b-20261208/README.md).


## 2026-12-08 — ACQ-039

[Provider avoidance and acquisition stabilization](../../../../tasks/closed/opt.compile.archon.provider-avoidance-and-acquisition-stabilization.md): added a feature-gated counter at the actual callable-body analysis dispatch. Focused query tests prove one valid detached acquisition with zero provider calls/recomputes, and one provider fallback for invalid product, missing authority, changed input, and stale aggregate-only authority; current aggregate-only authority acquires successfully. Fresh-store body fingerprint equality is checked against a recomputation and producer value. Feature-off semantic and Archon checks, debug perf-observability build, ordinary diagnostic-free Ecom, scoped diff check, and the full semantic library suite passed (811/811). Selected W1/E1 reconstructed-body probes passed 6/6 with frontiers 55/95/69 and fingerprint-only authority counts 45/51/33. Whole-process Ecom provider totals do not identify shadow-candidate bypass. Universe hashes are unchanged. No release performance claim. Persistent payload, receiving-generation authority, transport, economics, and production policy are planned as ACQ-040–044; T0094/T0095 remain open. Evidence: [ACQ-039](../../../../logs/planning/optimization/compiler/archon/evidence/acq-039-20261208/README.md).
