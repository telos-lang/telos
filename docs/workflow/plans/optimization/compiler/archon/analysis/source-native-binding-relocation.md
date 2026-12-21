# ACQ-036 A — Source-native callable binding relocation

2026-12-08. T0094/T0095. Dirty feat/const-data HEAD 89fa9338f45d5be29527602568db8453853e3abb. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-036a-20261208/). No release build or release measurement.

## Diagnosis and contract

ACQ-035 C recovered the canonical V1 payload and source-only supplemental facts for three expensive Ecom module functions but failed native body product fingerprint equality for sortOrders and reserveThenReleaseRestoresEverySmallStockState. Component hashes implicated binding states/origins, expression references, match resolutions and (sortOrders only) exit summaries. The ordinary artifact exporter maps sorted native BindingId values to dense local ordinals; importer previously used BindingId(ordinal) for all reconstructed references. This is appropriate for source-free executable artifacts, not necessarily the native source-checker product.

Keep the ordinary dense wire representation and importer semantics. Add a private explicit CallableBindingRelocation with default dense mode and source mode borrowing a validated ordinal-ordered native BindingId slice. Validate exact cardinality, strictly increasing order (therefore injectivity), and bounded ordinal lookup. The source-mode entry is compiled only for tests or perf-observability, accepts exactly one callable record and returns no value on malformed relocation. It does not publish or seed a query product. No thread-local mapping or global side effect. The original snapshot supplies IDs in canonical ordinal order; this is a diagnostic trusted input, not an authenticated cross-process relocation contract.

Thread one mapping through callable binding states and origins, formal attachment-range map, expression read/write references, checked-case result keys/records, runtime-carrier type tests, entry/normal-return/throw flow summaries, match/pattern binding nodes and nested runtime carriers, explanation binding steps and evidence. Source-free static definition/local-slot paths retain their separate dense identity spaces. Existing public ordinary import entry uses the default mapping. No product hash changes, wire schema changes, new persistent query eligibility, or automatic checked-value installation. The shared implementation now has a mapping selection at binding-reference decode sites; ordinary-path release overhead is unmeasured.

## Real Ecom roundtrip

Reuse the ACQ-035 C diagnostic source-owner catalog and supplemental type graph, passing a source binding map derived from original callable identity ordinals. Extend independent re-export parity from the V1 base to the complete constructed V2 record (case-trait/case-operator and checked-case call/result side tables plus phases). Record all component fingerprints and native ID-set parity. The re-export still uses the original binding source authority reindexed by ordinal, and phases supplied from the ordinary export; a reconstructed full SourceSemanticIndex is not established.

| Body | Expressions | Bindings | Source attachment ranges | Supplement rows | V1/V2 parity | Native body FP before -> after |
|---|---:|---:|---:|---:|---|---|
| manufacturing.requirements | 99 | 12 | 10 | 40 | yes/yes | yes -> yes |
| query.sortOrders | 79 | 12 | 12 | 23 | yes/yes | no -> yes |
| properties.reserveThenReleaseRestoresEverySmallStockState | 71 | 5 | 5 | 31 | yes/yes | no -> yes |

Both cold and unrelated root edit builds exit zero. All six observed reconstructions have identical canonical V1 and V2 records, supplemental rows, observed import phase products, native expression and binding ID sets, and original product fingerprints. All component hash differences eliminated (five in sortOrders, four in the property body). This establishes the causal repair of the tested binding relocation defect, not complete equality of every excluded native/presentation field or all possible body families.

The probe remains opt-in TELOS_CHECKED_BODY_ROUNDTRIP=1 + TELOS_CALLABLE_ACQUISITION_CENSUS=1. Probe wall ~352–980 ms/body in these runs, including repeated source scans, graph construction, relocation, re-export and verification. Not an exclusive acquisition-cost measurement or evidence of speedup. No provider avoided.

## Tests and limits

Dedicated map test exercises sparse ordered IDs, missing/excess length, duplicate and reversed IDs, out-of-range lookup and empty/default dense modes. Extend existing reconstructed callable import regression to check sparse ID 42 through binding row/origin, expression reads/writes, body fingerprint and formal attachment range; ordinary dense analysis unchanged; invalid map or bad reference rejected without budget commit. Existing live send-fact regression retained. See logs and final status for test results.

The CLI build was completed before the test-only assertions and doc-comment placement edit in import.rs; the production implementation used in the two Ecom diagnostic runs is unchanged by those edits. CLI and test executable provenance recorded separately. The mapping does not authenticate native IDs, bind them to source syntax/revision or certify every source-index association. It accepts an ordered list from live source authority, not untrusted persisted evidence. Complete source attachment and sparse row completeness, arbitrary body/expression/diagnostic/explanation/flow identity relocation, unsupported proof-predicate/alternate-capability/call-handle fields, exhaustive nonempty supplemental fixtures, lowering equality, portable observed edge encoding and complete provider installation remain open. Currentness of changed DataDeclaration dependency products is a separate blocker; ACQ-035 C observed six changes across two body frontiers.

Next: ACQ-036 B authenticate source attachment and complete map/row census with exact owner/source revision and current syntax identities; ACQ-035 D finish source-only products; ACQ-037 A isolate and repair portable DataDeclaration fingerprint instability and encode observed frontier; only then ACQ-038 acquisition. Batch source/catalog/type-graph costs at generation level. No default promotion or release run.

Final debug verification passed: three focused tests, plus 20/20 adjacent artifact-import/proof unit tests (overlapping two focused tests). Universe authority unchanged; release not run or rebuilt.
