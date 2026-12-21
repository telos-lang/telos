# Guarded dispatch selector discovery authority

Date: 2026-12-08. Dirty `feat/const-data` at `89fa9338f45d5be29527602568db8453853e3abb`. T0093/S8, T0094/S9A; ACQ-027. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-027-20261208/).

## Defect

`trait_dispatch::resolve_trait_evidenced_candidates` enumerates `TraitSurfaceTable::requirements_for_selector` and both explicit receiver-family contributions and `DerivedConformanceRuleIndex::rules_for_trait`. The ACQ-025 explicit bucket records explicit membership only. It cannot detect a new guarded rule contributing a candidate to an otherwise unchanged explicit bucket. Existing selected proof dependencies likewise cannot represent a newly introduced competing guarded rule.

## Implementation

Add `QueryKey::DerivedDispatchCandidates(Selector, DispatchSide)` and append its QueryKind to the inventory (52 -> 53; portable query kinds remain 50). `ConformanceSemanticView::derived_candidate_fingerprint` uses a separate domain and includes the exact selector and side, each participating trait identity and requirement list, trait-surface fingerprint, ordered guarded rule head IDs and complete rule fingerprints. Traits without guarded rules are excluded; the empty set is a valid explicit root. Selector/side is the conservative partition for arbitrary generic-target rules. It is not receiver-specific applicability evidence. Contract edits elsewhere in the same participating trait may conservatively change its fingerprint.

Both ordinary evidenced lookup entry paths collect the supplemental read-time fingerprint in `CheckingContext::semantic_observations`. Body query publication attaches that edge to the live DB graph and validates the observed fingerprint against the current view; it does not insert a fabricated portable SemanticDependency row. Roots publish lazily and refresh before retained body replay, including unchanged empty roots. Convergence uses their changed-key frontier. Replay revalidates against the current view; if the view is missing, discard the cached body. Tentative reads cannot be parked without current supplemental authority. No positive/negative proof memo or authority is introduced. Other checker consumers do not yet publish this supplemental edge and are not certified by this patch.

The new query has no portable mapping, is classified Unsupported for canonical freeze, SessionOnly for compiler-private graph persistence, and IntentionallyOmitted in artifact manifest. Existing CallableBody policy remains SessionOnly. No wire tag changes, no old explicit bucket fingerprint changes. No producer or artifact refresh requested.

## Discovered retired-root replay defect

The initial eight-revision regression passed steps 0–6, then failed at the removal of the last matching guarded rule (`Blocked(SuppressedDependency)`). Trace showed `try_revalidate_cached_formal_semantic_dependencies` returning RequiresRecomputation on a retired positive ConformanceDispatch head before revalidating an unchanged empty TraitDispatchBucket. New body consumed the correct empty discovery fingerprint but DB publication observed no current fingerprint. Convergence retried without progress. Fix in `db/query.rs`: a fresh explicit bucket read with missing/mismatching current fingerprint may refresh its root from the immutable current discovery view even when a stale local root exists. Preserve observed fingerprint comparison at publication and keep positive witness-root lazy-only gate unchanged. Added opt-in trace at callable stale publication. No replacement of actual observed evidence.

## Focused verification

Eight revisions: empty, unrelated selector rule addition, matching guarded rule addition, tightening guard, restoring guard, adding competing explicit conformance, removing it, removing final guarded rule. Check exact live root edge, derived root fingerprint transitions, explicit bucket fingerprint unchanged for guarded-only edits, selected witness count and ambiguity, cold diagnostics parity, body revision changes for affected transitions. All eight passed after replay correction. The unrelated selector test asserts unchanged derived root fingerprint, not whole-body provider avoidance. Unit/real-package qualification recorded in evidence separately.

## Remaining work

1. Rejected candidate proof dependencies: `resolve_trait_evidenced_candidates` invokes the pure proof evaluator with lexical evidence. `prove_conformance_with_context` records global proposition graph edges only when lexical_evidence is None. A candidate can become applicable when a nested antecedent changes while the selector root membership and rule fingerprints remain unchanged. Need proof-read observation contract for rejected, ambiguous and selected candidates, global/contextual distinction, and exact prerequisite mutation tests. Never fabricate a global proof key for a context-sensitive result.
2. Trait/target-specific conformance catalog partition including empty, structural and blanket families; currently module-level candidate catalog and exact matched heads.
3. Associated selector-base discovery and non-callable checker consumers; this live body-only edge is deliberately not a complete semantic dependency vocabulary.
4. Measure discovery/root refresh cost. Current root computation walks indexed matching selector traits, fingerprints participating trait surfaces and rules, and is repeated at observation/publication/replay. Potential per-immutable-view borrowed selector index or fingerprint memo requires explicit view lifecycle and update proof. Do not add a global cache. No claim that this correctness slice improves latency.
5. Complete T0094 dependency census/relocation and T0095 actual typed value acquisition. Keep cross-process body reuse and cross-dependency identity gates closed. No lifecycle closure.

## Final verification and matched Ecom smoke

19/19 incremental integration tests, 6/6 artifact query-policy tests, 1/1 artifact manifest test, 4/4 generic conformance query tests, semantic check and debug Archon build passed. Candidate binary SHA-256 `ff8f9ddf956491fb83ea7c3ca88a4390bfa2efc50498a4159faf578bf265cd92`; baseline `a2def88904d3c123efd604d7faa068163d9a04d7cd26d59bb61c0e89d28f3156`. Same original Universe SHA-256 `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8` throughout. No concurrent compilation in timed arms. Separate isolated package closures; one detailed debug cold and one warm check per binary; warm is check-after-check (not exact hit after full build). All four commands succeeded.

| Scenario | Baseline ms | Candidate ms | Delta |
|---|---:|---:|---:|
| State-cold | 32684.32 | 33055.04 | +1.13% |
| State-warm | 10425.27 | 10856.43 | +4.14% |

Body recomputes unchanged at 1181/362, generic proof queries 2728/789, proof attempts 3086/945, conformance bucket reads 22924/9428, contributions examined 39516/13333, trait surfaces examined 1797/76 (cold/warm, both arms). Root request/reuse aggregates and raw reports in evidence. No demonstrated speedup; sample count insufficient to isolate overhead. New root adds a correctness dependency; retain live correctness rather than disable it based on single debug samples. Next reduce repeated selector materialization/fingerprinting with a bounded immutable-view authority, then repeat matched release measurements. New root currently recomputes discovery fingerprint per body observation, publication, replay and refresh; instrument exclusive cost before committing broad memoization. No global cache, no cross-process authority. Feature-off/release certification outstanding.
