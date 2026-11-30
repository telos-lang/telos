# Testing implementation architecture

Status: **implemented source slices**, const-data baseline `fdd3ccfce` plus
local changes, inspected 2026-11-30. Scope is limited to the concrete topology,
identity and artifact-entry mechanisms below. No workspace-wide testing
orchestration or Hypothesis completion is inferred.

## Package topology

`telos-modules/src/testing.rs::Manifest::test_topology` constructs
`PackageTestTopology`, containing unit variants, integration targets,
an optional effective tests world and the source-test root. Library and
binary targets produce unit variants. Explicit integration targets are kept;
automatic integration discovery is controlled by `autotests`. The tests
world is materialized only when explicit targets or an inferred integration
root require it.

## Catalog and invocation authority

`telos-compiler-artifact/src/test_catalog_v2.rs` owns the portable descriptive
catalog, currently schema V4, with compatibility decoding for V1–V3.
It defines the distinct 128-bit identities:

- `StableTestId`: logical target/registration identity, independent of artifact
  bytes and occurrence order for the current identity model. Source fixtures
  use a separate hash domain over package identity and fixture path.
- `TestEntryId`: artifact-local invocation identity derived from artifact
  identity, stable test ID and adapter.

`test_entries_v1.rs` owns private entry authority binding each entry to
an exact `StableCallableRef`. Validation checks matching artifact identity,
catalog cardinality, entry ID, kind and arity. The public catalog is not
invocation authority. The container validator requires a portable executable,
catalog and private entries for `DIRECT_ENTRIES_V2`.

Runtime import and entry resolution are located in
`telos-core/src/modules/telosc_compiler_wire.rs` and
`telos-core/src/modules/package_executable.rs`. Catalog production is in
`telos-core/src/modules/package_artifact.rs`.

## Verification basis

Current regression sources include
`telos-compiler-artifact/src/test_catalog_v2.rs::stable_test_id_survives_artifact_rebuild_while_entry_id_rotates`,
`telos-core/src/modules/package_artifact.rs::test_catalog_v2_end_to_end_captures_skip_and_isolate`
and `archon/tests/vertical.rs::the_test_catalog_lists_tests_without_running_any_body`.
Their presence is source evidence, not a new passing test receipt.

The older [testing implementation map](../../../implementation-spec/architecture-history/testing/implementation-map.md)
is historical evidence. The former target architecture and certification
matrix are preserved in [testing planning history](../../../implementation-spec/architecture-history/testing/README.md).
The [testing language/API specification](../../next/testing/README.md)
remains separate from implementation status.
