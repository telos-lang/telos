# G2a3 — Contextual coordinate repair and imported demand authority

Branch feat/const-data, HEAD c444b3e76. Focused-tested coordinate repair;
static demand imported leaf acquisition implemented, full portability blocked.
No staging, commits, pushes, cleanup, or Universe source edits.

## Bootstrap root cause and repair

Reproduced prior G2a2 error with a temporary Debug extension to
vm/bootstrap.rs's existing compile error. The exact source span
10961..10973 in packages/universe/src/collection/range_map.telos line 309
was Option::None in return (leftResult, Option::None, 0, 0).
Removed temporary diagnostic instrumentation after identifying the span.

The G2a2 contextual change conflated unavailable payload knowledge with
unavailable scalar extent. The scalar has a known coordinate even if its
payload type has not been established. Withholding the later expectation
lost Option::None's associated singleton lowering product.

In checker/expression.rs TupleConstructionLane now maintains prefix_count
separately from fixed typed elements. Unknown fixed positional and exact
labeled payloads advance prefix_count before open contributions, but do
not fabricate a typed element. Contextual component and remainder
expectations use the known extent. Unknown expansion/label coordinates
still withhold unjustified fixed expectations. New semantic regression
asserts both associated resolutions survive an earlier unresolved scalar
while aggregate type remains unavailable.

Confirmed causality: before repair, refreshed Universe failed at the
identified associated lookup; after repair, normal artifact refresh
succeeded and all four focused core tests passed. The user-authorized
ordinary refresh updated artifacts/universe.telosc; no manual substitution
or freshness bypass. Later acquisition changes alter producer fingerprint
again; the later source-denied test builds a fresh scratch Universe.

## Imported static-constant demand acquisition

StaticConstantDemandDriver::force now checks cancellation before
acquisition, admits only authoritative reduced products in the immutable
imported owner table (the same authority used by formal dependency
replay), checks value-store lineage and validity, and avoids reopening
source for the imported constant. Existing inherited product is not
reinserted over a frozen parent. Conflicting immutable product identity
fails closed. No eager speculative reads in ordinary Tuple checking.

New source-denied provider/consumer acceptance probe constructs a
computed Record key in a callable signature (the existing demand-driver
consumer path), using a provider-exported const Key: Symbol = #token.
Provider is built and its temp fixture source removed. The consumer
gets past key formation and fails later on canonical query-image export:
required CallableDeclarationContract is not export-closed because
StaticConstant dependency has no representable portable owner.
This is a separate portability blocker, not a passing end-to-end test.

The acceptance test is retained with an explicit ignore reason until
the query-image contract is implemented. Reproduce with:
cargo test -p telos-core --test core stable_tuple_static_key_demand_reuses_source_denied_constant_owner -j 2 -- --ignored

The native query-image wire already defines PortableQueryKindV1::StaticConstant
and PortableQueryOwnerKeyV1::StaticConstant. However, current query profile
marks StaticConstant unsupported; export.rs portable_query_owner_v4 has
no mapping and query_root_dependency_closure_failure only permits reusable
roots or HierarchyEdge. query_import.rs, query_product_import.rs and
artifact/query.rs must reconstruct/validate dependency-only static
constant evidence against authenticated reduced semantic-world authority
and exact value fingerprint. canonical_image.rs already derives imported
static constant fingerprints through static_constant_facts.
Do not promote StaticConstant to a reusable source query or omit its edge.
Manifest and wire validation/profile compatibility need a coordinated pass.

## Verification

- cargo test -p telos-semantic --test semantic foundations::expression_composition -j 2: 33 passed.
- cargo test -p telos-core --test core stable_tuple_ -j 2: 4 passed
  (before imported-leaf change). Exact Symbol, unordered Record/Map,
  native reservation effect, and source-denied ordered Tuple package chain.
- cargo test -p telos-semantic --test semantic foundations::static_constants -j 2:
  33 passed, 1 failed. Failure product_constant_reduces_to_canonical_data_value
  expects ordinary data Point to reduce in const expression, conflicts
  with current explicit const data requirement (ConstBodyNotStatic).
  Not modified or independently bisected.
- New imported-key source-denied full test: failed at query-image export
  after computed signature demand; no runtime claim. Now explicitly ignored
  pending implementation; not counted in passing tests.
- git diff --check passed.

70 distinct passing tests across these suites (33+4+33), one adjacent
failure and one new portability acceptance failure. Full workspace/release
certification not performed. Core 4-test qualification precedes the
imported demand driver change, which has separate static constant tests.

## Next steps

1. Complete portable StaticConstant dependency-only owner contract,
   test fingerprint relocation, wrong owner/value/hash, absence, old
   compatibility, and source-denied callable signature publication.
2. Implement ordinary callable exact static-key demand transport,
   targeted scheduling/replay and cycle handling per
   scratch/g2a-static-key-demand-integration.md. Imported acquisition
   correction does not yet activate exact nonliteral Tuple label inference.
3. Implement construction evidence and static Tuple value/residual
   portability, then G2b kinded lane solver. Full G1 release gate still open.
