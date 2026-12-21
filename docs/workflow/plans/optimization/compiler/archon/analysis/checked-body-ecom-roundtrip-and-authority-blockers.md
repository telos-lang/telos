# ACQ-035 C — Real Ecom checked-body roundtrip and remaining authority blockers

2026-12-08. ACQ-035 C, T0094/T0095. Dirty feat/const-data HEAD 89fa9338f45d5be29527602568db8453853e3abb. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-035c-20261208/).

## Scope and diagnostic contract

Extend A/B to actual module-function bodies manufacturing.requirements, query.sortOrders, properties.reserveThenReleaseRestoresEverySmallStockState. Opt-in TELOS_CHECKED_BODY_ROUNDTRIP=1 in perf-observability builds. Hook at completion of ordinary validated semantic world projection; never install the reconstructed value or alter output artifact contents. Original record projection stays unchanged. Caution: the diagnostic hook can allocate, perform source filesystem reads and fail; its timings are deliberately not a performance benchmark. Preserve the prior CLI binary.

The supplemental in-memory representation now carries interpolation-site IDs, bottom-intrinsic markers and unreachable-statement ranges for unchanged source attachments. Explicitly reject nonempty proof predicate index/internal incidents and expressions with opaque call handle or alternate conditional capability. No qualification of nonempty instances of the newly carried fields in the selected Ecom bodies; they are implementation coverage, not exhaustive parity. Additional missing-row authentication and bounded allocations remain open. No wire format or persistence promotion.

Use ordinary callable record export, reproject all callable roots plus supplemental roots, encode/decode a separate TypeGraphV1, and import the record into a distinct TypeStore. The probe copies actual observed-import phase rows from the package's normal portable record and exports case-trait/case-call/operator side tables to the experimental record. Compare V1 base re-export equality with relocated binding source attachments, supplemental re-export, import phase equality and original/reconstructed body product fingerprint separately. V2 additional side tables are not independently re-exported/equality-checked by this probe; this is NOT exhaustive equality of every field of CallableAnalysis or lowering. The diagnostic uses original source binding authorities with ordinal remapping, not a complete reconstructed SourceSemanticIndex.

First attempt: all 3 fail closed at the standalone Universe-only type-graph importer, "canonical type owner has incompatible project identity". Both ordinary Ecom builds succeed. Corrected attempt uses a diagnostic source-revision identity, exact existing project registry with already-admitted dependencies, source revision receipt and a cloned module-world owner catalog whose internal root module rows are rekeyed to that source identity. Scope excludes the publishing override for the separate probe; it does not fabricate a package receipt. Catalog-aware fresh type graph import and ambient owner scope for record import; validate source revision unchanged during probe. This diagnostic catalog is not a separately validated executable module world, and does not establish published-artifact receipt or cross-process source relocation. No production authority gates weakened.

## Observed results

Two initial debug builds, two catalog-corrected builds, one cold component diagnostic build: all 5 commands exit zero. Same isolated source closure with one unrelated root body edit in each two-build sequence, original Universe digest, per-run distinct process and writable state. Catalog revision and final component revision use different CLI binaries; record hashes in evidence. Results repeat across cold and edited-root catalog builds and final cold component build.

| Body | Expr | Bindings | Supplemental rows | Graph bytes | V1 base parity | Sidecar parity | Body fingerprint parity | Observed import phases |
|---|---:|---:|---:|---:|---|---|---|---|
| manufacturing.requirements | 99 | 12 | 40 | 4431 | yes | yes | yes | yes |
| query.sortOrders | 79 | 12 | 23 | 2096 | yes | yes | NO | yes |
| properties.reserveThenReleaseRestoresEverySmallStockState | 71 | 5 | 31 | 3079 | yes | yes | NO | yes |

All source attachment digests match retained source bytes in original query database. The catalog probe reports ~333–883 ms per body including root registration, graph export/encoding/decoding, source revision scans, owner catalog, import, re-export and equality checks; not exclusive acquire/validation cost. Prior ACQ-034 checker sums 140.62/77.43/69.96 ms were diagnostic measurements, not a matched performance qualification. Do not infer acquisition profitability from the prototype. Zero provider avoidance.

## Localize fingerprint mismatch

Added opt-in-use component helper in db/fingerprint.rs (feature gated, never used for authority or cache key) invoking same component hash routines as product hash. Cold component run:
- manufacturing.requirements: expression and binding native ID sets equal, all components equal.
- query.sortOrders: expression IDs equal; binding IDs differ; differing components binding_origins, bindings, exits, expressions, matches.
- properties.reserveThenReleaseRestoresEverySmallStockState: expression IDs equal; binding IDs differ; differing components binding_origins, bindings, expressions, matches.

Confirmed source: export.rs::callable_analysis_identity_ordinals assigns dense ordinals to sorted native binding IDs; import.rs::import_callable_binding_rows constructs BindingId(row.ordinal). Other import families directly build BindingId from wire ordinals in expression reads/writes, checked-case bindings, flow and match/proof indexes. db/fingerprint.rs hashes native binding IDs and cross-index references. The correlation and direct mapping explain the strongest candidate cause; complete bijective native-ID restoration and product equality after repair have not been performed. Do not change the fingerprint to ignore IDs simply to hide mismatch. ACQ-036 must preserve or relocate all references consistently, including source-index associations, binding states/origins, expression reads/writes, flows/exits, match/proof/case-result/evidence relationships. Inventory all BindingId construction in importer; consider a private explicit binding relocation map at decoding boundary rather than post-hoc partial mutation. Test sparse IDs, shadowing, loops, patterns, generic proofs, invalid/missing/duplicate mappings, identity and nonidentity mappings. Keep default artifact import dense. Also account for BodyId/ExpressionId, flow/explanation/cause ordinals, interpolation parser-local attachment and source movement; three observed expression sets matching is not general identity proof.

## Exact observed frontier

Opt-in detailed request census now emits exact native QueryKey Debug spelling, observed/current fingerprint, input/product fingerprint and retained-source BLAKE3 digest for the three named targets. Parsed 8 Ready request observations across 2 catalog runs; every edge matches current fingerprint at request return. Latest return per body:
| Body | Edges | Nonstructural | Same native keys across edit | Same observed fingerprints across edit |
|---|---:|---:|---|---|
| manufacturing.requirements | 95 | 24 | yes | NO (3 DataDeclaration) |
| query.sortOrders | 55 | 7 | yes | yes |
| properties.reserveThenReleaseRestoresEverySmallStockState | 69 | 15 | yes | NO (3 DataDeclaration) |

Source digest, body input fingerprint, final product fingerprint stable across runs in all three. manufacturing had 2 successful requests per run, first product b80c... then 7a50..., evidence preserves both; do not treat first ready observation as final. Native key spelling is diagnostic, not canonical persistent encoding. Changed DataDeclaration fingerprints: shared foundation.EntityId/Quantity plus manufacturing.MaterialRequirement or inventory.StockBalance. Source audit db/fingerprint.rs::data_declaration_product_fingerprint and input counterpart hash raw generic signature, component declared_type, result_type_template and (input) root_form without a TypeStore portable identity context. This is a source-supported candidate for store-local identity instability, not yet a causally isolated proof of the six changed observations. Audit those products across independently relocated stores and same source/contract; establish canonical fingerprinting with regression and verify incremental/persistence consumers before changing authority. A stable dependency key is insufficient. Current cross-process replay must reject a changed observed fingerprint.

## Required next implementation

1. ACQ-036 A: private source-native binding relocation, complete cross-index parity on all three Ecom bodies, preserve admitted source-free product immutability. Add separate regression for sparse IDs and audit source index reconstruction. Full V2/base/source-only parity and lowerer output parity, negative completeness tests.
2. ACQ-035 D: proof predicates (canonical goal, expression identity and result type), alternate conditional applicability/evidence graph, interpolation and unreachable/bottom live nonempty fixtures, call handle policy; explicit fail-closed cases.
3. ACQ-037 A: investigate DataDeclaration raw-ID fingerprint instability, repair if demonstrated and qualify exact observed-edge serialization. Native logs are not cache evidence. Source digest observation is not a signed/content-authenticated attachment envelope.
4. ACQ-038: validated pre-provider value installation only after above; cold/retained edit/revert differential, corrupted/missing owner/value/fingerprint rejection. No provider installation while original product identity mismatches or changed dependencies not independently validated. ACQ-039 exclusive cost, ACQ-040 private persisted objects, ACQ-041 cross-process performance qualification remain open.

No production reusable-body policy enabled; no task closure, commits, pushes or cache deletion. Feature-off build/complete tests and lowering parity not qualified in this slice. Diagnostic-only changes under perf-observability and env opt-in.

Final focused A/B regression passed 1/1 against component diagnostic source. Original Universe SHA unchanged.
