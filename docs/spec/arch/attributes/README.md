# Attribute implementation architecture

Status: **implemented slices**, reviewed against the const-data worktree
(`fdd3ccfce` plus local changes), 2026-11-30.

Scope: completed, focused-tested ATTR001 slices with current source ownership
rechecked. This is not a release-certification claim. The language/API
contracts remain in [attribute specifications](../../next/attributes/README.md).

## Staging and declaration transactions

`telos-semantic/src/attribute_staging.rs` owns privileged protocol discovery,
target-view selection and phase order. The actual `PrivilegedProtocol::PHASE_ORDER`
is Layout, Implementation, Registration, Dynamic, DynamicClass.
`attribute_context.rs` records typed hook effects through `HookRecorder`;
`attribute_publication.rs` builds declaration publication products.

`telos-core/src/compiler/attribute_plan.rs` owns `DeclarationTransaction`
and `FrozenAttributePlan`. Hooks record effects against existing semantic
targets, rather than mutating a live class. Commit validates the transaction
and yields a frozen plan or conflicts. Hidden slots have separate identities;
data hosts do not admit extra mutable hidden instance state.

## Runtime mediation and storage

The VM invocation ABI is `AttributeInvocationObject` in
`telos-core/src/vm/attribute.rs`: retained call, mediation tier, application
identity, arguments and continuation state. Its GC tracing retains the call
methods, receiver, arguments, mediators and witness handles. Runtime
conformance-slot materialization is implemented in
`telos-core/src/vm/dispatch.rs::materialize_single_conformance_slot_against`.

Physical representations are registered in
`RepresentationRuntimeRegistry` by canonical `AttributeStorageId`, with
a data-component index by declaration and component coordinate. The registry
retains representation recipes and traces materialized values. Class
installation is implemented by `install_class_storage_representations`.
The scoped raw-storage capability is `StorageCellObject` in
`telos-core/src/heap/storage_cell.rs`; minting is VM-owned in
`telos-core/src/vm/storage_cell.rs`.

These are established mechanisms, not a claim that every possible host,
representation or callable shape is supported.

## Evidence

The [ATTR001 checkpoint](../../../implementation/ATTR001-attributes/CHECKPOINT.md)
records focused completion of staging, provider/implementation chains,
runtime mediation, hidden slots, registration, physical representation and
artifact equivalence. Read its latest plans ledger, not superseded incident
snapshots lower in the file. Current test sources corroborate these slices:

| Slice | Current regression source | Recorded evidence |
|---|---|---|
| Chains and providers | `telos-core/tests/core/modules/universe.rs`: `implementation_attributes_execute_chains_replacements_and_providers` | P2 focused pass |
| Hidden slots | same file: `layout_slot_capabilities_support_lazy_memoization_inheritance_and_generics` | P4.1 focused pass |
| Represented class/data | `telos-core/tests/core/modules/attribute_representation.rs` | P5 module 5/5 |
| Artifact/runtime equivalence and reflection | `telos-core/tests/core/modules/attribute_artifact_equivalence.rs` | P7 module 4/4 |

The [P7 completion receipt](../../../implementation/ATTR001-attributes/ATTR001.C1.P7-walkthrough.md)
records exact callable provenance, semantic-pool remapping, physical runtime
type relocation and route-aware fingerprints; focused fingerprint tests
passed 33/33 at its baseline. These are historical test results, not reruns
against this dirty checkout. The receipt records workspace test/format/clippy
blockers and deferred broader verification.

The superseded implementation assignments and mixed in-progress architecture
document are retained in [planning history](../../../implementation-spec/architecture-history/attributes/attribute-implementation-architecture.md).
