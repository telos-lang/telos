# Serializable artifact schema report

Review snapshot: branch `feat/const-data` at `c444b3e7` on 2026-12-09. The report covers the live `.telosc` container and section schemas. It is based on source inspection; no build or tests were run.

## Summary

`.telosc` has one outer container schema and independently versioned sections. The outer container is schema **V2**. The highest section schemas currently defined are Semantic World **V55**, Executable **V38**, Module World **V8**, Query Image **V5**, and Test Catalog V2 **V4**. Metadata, presentation, attributes, and test-entry authority use V1 or V2 wrappers. These numbers describe different payloads and cannot be compared as one artifact-wide version.

Two producer paths contain section-directory mismatches: Query Image payloads encode V5 while their directory entries say V4. Package artifacts also encode Semantic World V55 while the directory entry says V19. The container parser checks directory versions against its allowlist and verifies section digests. The inspected paths do not compare the directory version with the payload's leading version. A consumer that trusts the directory can see an older number while a section decoder reads the newer payload prefix.

## Version layers

The 8-byte `.telosc` magic is fixed and is not the container schema number. The header separately stores container schema V2, a minimum reader schema, package identity, digests, capabilities, and compatibility fields. Each directory entry then names a section kind and section schema. Several sections also begin with their own schema prefix; the directory and payload prefix should agree.

## Current section schemas

| Section or contract | Current schema | Container reader accepts | What it covers |
| --- | ---: | ---: | --- |
| `.telosc` header | V2 | V2 | Container layout, directory, digests, capabilities, compatibility identity. |
| Module World | V8 | V2–V8 | Module graph and linked routes, including route origin and resolved target. |
| Semantic World | V55 | V8–V55 | Portable semantic products. V53 adds exact scoped callable rest modes; V54 adds structural callable value-contract roles; V55 adds explicit declared structural rest domains. |
| Query Image | V5 | V4–V5 | Reusable query roots and dependency evidence; V5 permits query owners to identify individual heads of combined conformances. |
| Executable | V38 | V1–V38 | Portable executable recipes and evidence. V38 adds proof-directed runtime-intrinsic wrapper certificates and `CertifiedWrapper` authority. It uses portable bytecode ABI V19. |
| Metadata section | V1 | V1 | Bounded wrapper around RuntimePublic type metadata. Its inner type-metadata schema is V26. |
| Presentation | V2 | V2 | Rich presentation data, including documentation. |
| Attributes | V1 | V1 | Semantic attribute publications and executable attribute recipes. |
| Test Catalog V2 | V4 | V1–V4 | Typed test registrations and target policy. V4 adds standalone `Example` registrations and distinct package-example/package-benchmark roles. |
| Test Entries | V1 | V1 | Private test-entry-to-callable execution authority. |
| Legacy Test Catalog and Source Maps | V1 | V1 | These sections use the container's default V1 schema rule. |

The reader ranges are explicit in the container parser. A few older DTO constants remain in source but are not admitted at that boundary: Module World V1 and Query Image V2, for example. The container parser accepts Semantic World V8 through V55.

## Nested schemas and header compatibility fields

Semantic World contains independently versioned graphs:

- Type Graph V11. Its V9, V10, and V11 changes correspond to exact scoped callable rest modes, structural callable rest value contracts, and explicit declared rest domains.
- Static Value Graph V3.
- Structural Primary Contracts V5, which carries explicit ordinary algebraic static-capability rows.

The header also records compatibility versions that are separate from section schemas: module semantic ABI V3, semantic artifact ABI V4, query fingerprint ABI V6, stable identity schema V1, native surface schema V2, and type metadata schema V26. Semantic model version V2 is another header field. These values gate compatibility; they do not replace section schema numbers. The executable section has its own compatibility record, including portable bytecode ABI V19.

## Writer output and directory consistency

The canonical Universe writer encodes Semantic World with the current V55 prefix and places V55 in its directory entry. It encodes Query Image with a V5 prefix, then labels the directory entry V4. The generic `CompilerArtifactPayload::encode()` path labels its Query Image entry V5, matching the encoder.

The package artifact writer calls the current Semantic World encoder, which prefixes its bytes with V55, but labels the section V19. It also encodes Query Image with a V5 prefix and labels the section V4. The executable-attachment path preserves the Semantic World prefix when copying that section, while its Query Image fallback remains V4.

The producer sites are [the canonical Universe writer](../../../telos-core/src/modules/canonical_artifact.rs#L474) and [the package writer](../../../telos-core/src/modules/package_artifact.rs#L204).

The payload prefixes are written by the [Semantic World encoder](../../../telos-compiler-artifact/src/semantic/world.rs#L5785) and [Query Image encoder](../../../telos-compiler-artifact/src/query.rs#L1508).

[Container parsing](../../../telos-compiler-artifact/src/container.rs#L193) validates the directory schema and payload digest. This review did not build a fresh artifact or run a decoder test, so it does not establish a downstream failure. Producers should derive each directory version from the encoded section or use the same version constant for both. A shared validation check could reject future mismatches.

## Specification status

The accepted [Telosc specification](../../spec/compiler/telosc.md#container-schema-v2) defines the V2 container boundary. Its semantic-payload discussion still describes early schemas, including V3 and V10, while the current code defines and accepts Semantic World V55. Use the implementation constants and encoders above for the current code inventory. The specification remains the authority for accepted language and artifact behavior; this report does not treat implementation details as new semantic rules.

## Worktree and verification

The checkout had pre-existing edits in `packages/telos-parser/src/main.telos` and `packages/telos-parser/src/token.telos`; they were left untouched. This report is based on source inspection only. No tests, builds, or artifact regeneration were run.
