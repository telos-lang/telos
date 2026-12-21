# Contextual rejected witness-plan authority

2026-12-08. ACQ-032, T0093/T0094. Dirty feat/const-data at 89fa9338f45d5be29527602568db8453853e3abb. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-032-20261208/).

## Baseline and necessity

In generic_evidence.rs::evaluate_conformance_goal the single exact candidate branch looks up a witness plan, checks completeness and discharges its generic constraints. The existing selected-evidence observations omit this plan when the proof fails. trait_dispatch.rs::conformance_dispatch_fingerprint already returns the plan fingerprint for existing plans; conformance_identity.rs::witness_plan_identity_with includes completeness, generic signature, requirement views, selections, associated type plan and invalid explicit members. session.rs::publish_conformance_witness_plans already owns the typed ConformanceDispatch product. Do not invent a second identity or promote a contextual proposition into a global proof cache.

The regression uses a Gate trait requiring value -> Int, an explicit Gate for Subject in the trait-owning module, a guarded Tagged provider in a third module and an unchanged consumer in a fourth. The receiver adds and removes an inherent getter. The initial standalone implementation module did not admit the plan; the fixture was moved to the trait owner, without changing production code. Three Rust type errors in the initial test were fixed. These unsuccessful setup attempts are not evidence of compiler correctness defects.

The final baseline fixture passes cold parity: dispatch 0/1/0, incomplete/complete/incomplete, stable head, exact discovery and both coarse owner catalog fingerprints. The direct plan edge is absent/present/absent. The actual existing invalidation path has not been isolated; the receiver's member surface changes, so the test cannot demonstrate that the missing edge alone causes stale results.

## Implementation

ContextualProofReads now collects consulted existing ConformanceHeadId values into a deduplicated BTreeSet immediately after successful plans.get, before completeness and constraints. CheckingContext::record_contextual_dispatch_catalog_reads records the existing SemanticDependency::ConformanceDispatch before borrowing the extra observations map. The live semantic view supplies the plan fingerprint, with the established publication and replay policy unchanged. Successful evidence remains deduplicated. No observation is fabricated for a missing plan; no new query key, wire change, persistence promotion, or removal of coarse authorities. Current/retired/provisional handling remains a separate audit.

The candidate regression passes with current plan product fingerprint equal to the body observation in all three revisions, preserved exact membership/catalogs and cold diagnostics/dispatch parity. Baseline and candidate fingerprint values: incomplete 4c1980f4d130513d22758caaad2e8600; complete d310935184ad69f260a4cf75b2a1c28d; incomplete 4c1980f4d130513d22758caaad2e8600. No claimed stale-result repair, provider avoidance or latency improvement. A complete exact head rejected by a generic constraint, actual plan absence, retirement from a rejected state and provisional plan publication require distinct tests.

## Next work

Keep T0093/T0094/T0095 open. The repeated authority additions establish correctness prerequisites, not net speed. A separate narrow T0095 experiment should take priority over expanding the proof census indefinitely: identify existing admitted body values for a syntactically and semantically restricted provider family, specify a finite complete input contract, reject bodies with open-world dispatch/projections/unresolved calls or unrelocated source attachments, prove actual pre-provider value serving, and compare exclusive admission/relocation/validation cost against provider cost. Use the ACQ-023 opt-in path, preserve its default-off gate, and explicitly report eligible/all denominators and cold artifact/diagnostic parity. Do not silently use a provider run as a certificate. Independently continue direct resolver reads in impls.rs, rejected nested rule headers, projections and lexical equality; keep coarse fallback until each is certified. Dependency interface/implementation separation ACQ-024 and ordinary successful check persistence ACQ-002 Phase B remain independent gates.

## Structural qualification

24/24 combined, guarded derived and algebraic incremental integration tests passed in a feature-off semantic integration executable; focused candidate 1/1 included in the 24. Perf-observability debug Archon build passed, version invocation succeeded. Preserved ACQ-031 executable via APFS clone. No Ecom benchmark, release build, artifact byte parity or broad suite qualification in this slice; no performance assertion. No commits, pushes, task closure or cache deletion. Original Universe SHA verified unchanged.
