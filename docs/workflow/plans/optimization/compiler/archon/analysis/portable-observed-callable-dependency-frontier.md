# ACQ-037 B — Portable observed CallableBody dependency frontier

Date: 2026-12-08  
Branch: `feat/const-data`  
Qualification: **B.1 portable roundtrip verified; B.2 receiving-generation currentness validator verified in the live database and selected Ecom capture path. Provider installation is not implemented.**

## Result

ACQ-037 B adds a compiler-private typed representation for the exact semantic observations consumed by a checked `CallableBody`. It is intentionally separate from executable artifact query persistence. No open-world query kind was promoted into ordinary reusable artifact roots.

The selected Ecom qualification frontier contains 219 observations across 15 query families:

| Family | Occurrences |
|---|---:|
| HierarchyEdge | 46 |
| CallableSignature | 39 |
| DeclarationShell | 34 |
| DeclarationSurface | 34 |
| LinkedName | 22 |
| TraitDispatchBucket | 9 |
| ModuleBehaviorRoute | 7 |
| DataDeclaration | 6 |
| DerivedDispatchCandidates | 6 |
| EnumDeclaration | 5 |
| CallableDeclarationContract | 3 |
| ModuleStaticBindingCatalog | 3 |
| AssociatedSurface | 2 |
| PublicExport | 2 |
| ModuleStaticBindings | 1 |

All 15 families are encoded explicitly; unsupported native query kinds reject acquisition eligibility. There is no Debug-string fallback.

## Implementation

`telos-semantic/src/artifact/export/checked_body_frontier.rs` defines the private detached contract:

- `PortableObservedQueryKey` for the 15 selected families.
- stable module/declaration/callable/variant identities using existing Telos stable-owner machinery.
- canonical selector text plus exact dispatch side for selector-owned queries.
- exact trait-dispatch target family.
- byte-exact transport of the provider's observed 128-bit product fingerprint.
- canonical portable ordering.
- collapse of identical duplicate observations.
- rejection of conflicting fingerprints for one exact portable key.
- exact native → portable → receiving-native relocation through `StableOwnerCatalog`.
- completeness verification against independently retained producer observations.

The fingerprint wrapper deliberately does **not** claim that each product-family digest algorithm is portable across independently allocated stores. ACQ-037 A/C audit those algorithms separately.

The diagnostic capture bridge in `db/query.rs` copies the exact dependency-index observations only for the three selected module functions and only under the existing perf/roundtrip diagnostic gates. The export probe never reconstructs the frontier from `CallableAnalysis.semantic_dependencies`.

## Currentness validation

B.2 reuses existing SemanticDb publication authority rather than implementing another currentness engine.

`SemanticDb::validate_observations_for_acquisition` delegates to the existing mutation-free `checked_observation_edges` validation. Therefore a detached candidate observation succeeds only when the receiving database has current authority whose product fingerprint exactly equals the producer observation.

The focused regression proves the distinction required by acquisition:

- exact current authority → accepted;
- wrong observed fingerprint → rejected, reporting the actual current fingerprint;
- absent authority → rejected with `current: None`;
- an old product after advancing the semantic revision → rejected with `current: None` until revalidated;
- an explicitly published empty product remains valid negative authority.

The selected Ecom capture store now receives a frontier only after this validator succeeds. The roundtrip probe then independently proves key relocation and full frontier equality.

## Qualification

Focused tests:

- `portable_observed_frontier_roundtrips_selected_query_families` — pass.
- `portable_observed_frontier_rejects_conflicts_unsupported_and_incomplete_rows` — pass.
- `detached_observation_validation_distinguishes_current_stale_and_unavailable_authority` — pass.

Real Ecom cold + unrelated-root-edit matrix:

| Metric | Cold | Edited |
|---|---:|---:|
| Selected bodies | 3 | 3 |
| Frontier observations | 219 | 219 |
| Supported families | 15 | 15 |
| Lost observations | 0 | 0 |
| Unexpected observations | 0 | 0 |
| Changed observations across edit | — | 0 |
| Selected frontiers current | 3/3 | 3/3 |
| Stale selected observations | 0 | 0 |
| Checked-value/source/body FP parity | 3/3 | 3/3 |

Per body: `manufacturing.requirements` 95 edges / 14 families; property test 69 / 13; `query.sortOrders` 55 / 10.

Universe authority remained byte-identical. The final B.2 debug executable was `53c3416d47b7ef7470db4eeff7c968e20966859b7830bb69883f2a9dc4cc5287`.

## What this does not prove

- No `CallableBody` product is installed from a detached candidate.
- No provider is skipped by this path.
- No persistent cache format is introduced.
- No release performance claim is made.
- Product-family fingerprint portability is not inferred merely from key portability.
- Currentness was proven in the live receiving database used for capture; ACQ-038 still needs an independent receiving semantic generation that acquires and publishes a reconstructed body pre-provider.

Evidence: `../../../../../logs/planning/optimization/compiler/archon/evidence/acq-037b-20261208/`.
