# Selected importer and pre-provider acquisition slices

2026-12-08, dirty feat/const-data at 89fa9338f45d5be29527602568db8453853e3abb. Owners T0050, T0091, T0093–T0095, T0049; coordinated T0135 remains gated. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-022-024-selected-20261208/).

## ACQ-022: callable-analysis importer

`import_callable_analysis_records` previously reconstructed binding denotations via `import_callable_binding_rows` and then repeated that work in `import_callable_denotations`, whose binding vector was discarded. Extract expression-only denotation import, preserving the full public import function and allocation transaction. Focused test proves expression equivalence and lower allocation charge; malformed bindings still reject through the mandatory binding import. No claim that this is the dominant internal importer family or has a standalone latency win.

## ACQ-023: acquisition experiment and default gate

`SemanticPrior<P>` distinguishes Fresh, ChangedSources and Unavailable, with producer, manifest, source, object membership/digest and exact dependency authority checks. Loaded artifact identity and admitted source provenance are checked. Refactor the existing incremental build seed path into a shared preparation function, and reuse it in a CheckOnly capture; do not publish artifacts from checks. No new body cache or persistence-policy exception. Prior artifact admission can fail, in which case the normal authoritative check runs. Semantic errors from the seeded check must propagate.

Initial candidate wired this route into default check to measure it. Baseline and candidate each ran four successful commands in a new isolated Ecom closure, same Universe, detailed debug mode, one sample per scenario. All check-only commands retained the committed root generation.

| Scenario | Baseline wall ms | Experimental wall ms | Baseline body recomputes | Experimental body recomputes |
|---|---:|---:|---:|---:|
| W1-build | 41018.69 | 39368.50 | 1181 | 1181 |
| W1-check-after-build | 5022.38 | 4977.39 | 0 | 0 |
| E1-root-body-edit | 10317.75 | 11672.07 | 362 | 329 |
| E1-root-body-edit-restored | 5092.20 | 4949.92 | 0 | 0 |

Edited capture 5910.658 -> 5536.376 ms; semantic update 5365.662 -> 4990.531 ms; body recomputes 362 -> 329 (-9.12%). Admission set total 1834.123 -> 3450.248 ms (4 -> 5 sets); callable-analysis import total 803.456 -> 1199.021 ms (8 -> 12 imports). Edited wall +13.13%. The reduction in recomputes does not prove that 33 bodies were served as persisted checked values; they are still open-world/session-only in canonical persistence. Exact hit and cold changes are combined-candidate, single detailed debug observations, not isolated importer speedups. Admission/semantic phase totals are nested, not additive. This evidence rejects enabling edited-source reuse by default. Final code retains explicit `check_package_with_state_and_prior_reuse` for qualification; default `check_package_with_state` uses exact-hit acquisition only. No Archon flag or default behavior change beyond importer and tighter exact checks.

## ACQ-024: dependency change boundary

`classify_dependency_changes` distinguishes exact triples, same module world with changed artifact digest, and interface/topology-or-module-world differences. Changed pseudo-dependency Universe/configuration digests cannot enter the same-module-world class; name ambiguity is conservative. This classification is diagnostic, not a proof of unchanged interface. Freshness rejects nonexact dependencies before source scanning or prior object admission. Full-build eligibility retains exactness. No authorization for private implementation edits across artifact generations.

`telos-compiler-artifact/src/identity.rs::package_identity_fingerprint` hashes source digest, sorted external StableProjectRefs, semantic and native ABI dimensions. StableProjectRef::Package includes the artifact fingerprint; portable identities therefore change transitively even on a private implementation edit. `payload.rs` computes interface_digest from DOMAIN_MODULE_WORLD over encoded module bytes. This digest includes owner identity and cannot serve as a complete semantic-interface proof or even guarantee detection of an implementation-only edit. `telos-semantic/src/incremental/policy.rs` maps OpenWorld to SessionOnly. The normal exact admission path must not be weakened to accept stale owner/proof identities.

### Remaining implementation, in dependency order

1. T0093/S8: certify candidate buckets including empty and negative dependencies; preserve open-world lookup and capability inputs. T0094/S9A: complete callable observed dependencies, currentness and per-value relocation inventory.
2. T0095/S9B: acquire bounded checked values before provider execution, not merely evidence. Measure validation, relocation and attachment costs per family; reject unusable values and fall back. Preserve diagnostics, resource terminals, cancellation, exact semantic/lowering input coverage.
3. Establish explicit mapping between old/current admitted logical package/module/callable identities, with exact observed product comparison under current authority. Keep current portable identity unchanged and relocate every referenced type, row, evidence, static value, source attachment and callable. Do not equate raw local IDs or reuse an old admitted base against a new dependency closure.
4. Reconstruct current executable dependency authority and publication headers independently; cold equivalence, source-denied behavior, dependency implementation/signature/candidate/static edits, deletion, corrupt/foreign objects, producer and limits tests. Measure actual provider count, not green evidence only.
5. Remove repeated admission/capture cost only via verified exact prefix authority or bounded compiler-private typed value cache; repeat balanced observer-off release measurements. Target zero unrelated eligible providers, >=90% eligible prior nodes green without provider and <=25% warm provider time of cold, per existing T0095 acceptance.

No closure of T0050/T0091/T0093–T0095/T0049/T0135, ACQ-002 Phase B, Q3 or release qualification. No commit/push. The pre-slice 08:08 release baseline remains preserved. An independent release matrix initially overlapped an interrupted debug compilation, so overlapping samples are not controlled measurements of these slices.

## Final verification

After the default gate, all 17 incremental tests passed, expanded parity test passed and final debug Archon build passed (SHA-256 `6ee7dd54aba94cea0c1e65b25f2ca333f6df028db2334f873350b11a75eb3cb6`). Full-suite UIC-01 regenerated the configured Universe; original projection restored byte-for-byte from retained object and matching generation pointer restored. New historical generation remains. Gated parity ran with regenerated Universe; earlier focused parity and both measured arms used original. See environment correction (unavailable in this checkout, `../../../../../logs/planning/optimization/compiler/archon/evidence/acq-022-024-selected-20261208/universe-restoration.log`). Final gated build not benchmarked; feature-off and release gates remain open.
