# Durable fingerprint raw-ID audit ledger

**Base:** `92a323e73` (`feat/artifact-universe-consolidation`, local tip).
**Scope:** `phalcom-semantic` query fingerprints outside the conformance-rule /
conformance-evidence symbols already canonicalized in `34af428d0`.
**Method:** static read only. Nothing in this ledger was executed.

Priority comes from `canonical_query_persistence` (`phalcom-semantic/src/canonical_image.rs`).
A fingerprint matters only if its query kind is persisted (`EligibleStructural`
or `OpenWorld`). An `Unsupported` kind is in-session only, so its raw IDs are a
latent hazard that becomes real once the kind is persisted.

Rule for every repair: take the raw locator out and put the semantic meaning
in. Never just drop the input.

## Reusable machinery (do not add a third ontology)

- `conformance_identity::PortableIdentity::ty(TypeId) -> u64`, alpha-equivalent
  variant, `sequence` / `unordered` / `keyed` combinators.
- `db::static_fingerprint::StaticSemanticFingerprinter` (`ty`, `value`,
  `residual`, `domain`). It goes through `MetadataExporter::type_fingerprint`
  and already excludes value/residual store offsets.

Choose one of these per site. The fingerprinter is the right fit wherever a
`StaticValueStore` is in scope.

## L1: `CallableSignature` / `FieldSignature` product fingerprints hash raw `TypeId` (FIXED)

**Status: fixed** on `feat/artifact-universe-consolidation` (commit
"fix(semantic): fingerprint callable and field signatures portably"). Covered:

- `CallableSignature`: `callable_signature_{input,product}_fingerprint(sig, store)`.
- `FieldSignature`: `field_signature_{input,product}_fingerprint(sig, store)`.
- `CallableDefinition`: `callable_definition_{input,product}_fingerprint(def, store)`
  (the embedded signature). The duplicate copy in `artifact/query.rs` is gone;
  that path calls the `fingerprint.rs` function with `snapshot.store`.

Every `DeclaredTypeFact`, `ParameterContract`, `TypeKnowledge` and generic
constraint goes through `PortableIdentity::{type_term, ty, generic_constraint}`;
constraints combine with `unordered`. Callers thread the store:
`query_bootstrap_callable_signature` and `query_callable_definition` gained a
`store: &TypeStore` parameter, the canonical-image paths use `snapshot.store`,
and artifact import (`reconstruct_structural_query_products`) uses the
reconstructed graph's store. Tests in
`phalcom-semantic/tests/semantic/incremental/fingerprints.rs`: allocation
shift keeps callable/field product and input fingerprints equal; a changed
parameter/field type changes them; generic-constraint order does not matter.

A `TypeId` absent from the store still hashes as `unresolved(id)`, i.e. by
slot. That only happens for dangling ids (hand-built test signatures).

Original finding, kept for reference:


- **File / symbol:** `phalcom-semantic/src/db/fingerprint.rs`,
  `hash_callable_semantic_signature` (`parameter.declared_type.hash`,
  `signature.declared_return.hash`) and `hash_field_semantic_signature`
  (`signature.declared_type.hash`). Both are reached from
  `callable_signature_product_fingerprint` / the field equivalent.
- **Raw identity:** `DeclaredTypeFact { state: DeclaredTypeState::Known(TypeTerm::Canonical(TypeId)) }`
  uses the derived `Hash`, so the `TypeId` arena slot goes into the hash.
- **Why unstable:** `CallableSignature` and `FieldSignature` are
  `EligibleStructural`, so they are persisted into the canonical image and read
  back as `CanonicalDependencyFingerprints`. The slot is stable only while a
  consumer reuses the exact image `TypeStore` lineage. A store rebuilt from
  `.telosc` metadata, or a store with different allocation history, assigns
  different slots to the same type.
- **Replacement:** structural type digest of `TypeTerm`. For `Canonical(ty)`
  use `PortableIdentity::ty`. For `SelfType` use its owner declaration, side and
  role, which are already stable. `inferred_return` (`hash_type_knowledge_option`)
  needs the same check.
- **Scope:** medium. `callable_signature_product_fingerprint(signature)` has no
  `TypeStore` parameter. Its callers are `fingerprint.rs` (≈1238, 1243, 1831),
  `canonical_image.rs::aggregate_structural_fingerprint` (QueryKey::CallableSignature
  arm) and the `query.rs` publication sites. Each caller needs a store threaded
  in. `aggregate_structural_fingerprint` has a `SemanticSnapshot` and should
  reach the store from it.
- **Collision risk:** HIGH. `fingerprint.rs`, `query.rs` and `canonical_image.rs`
  are all touched by the main implementer's in-flight commits. Land this as one
  dedicated commit after rebasing.
- **Tests:** (a) allocate unrelated types first in store B, intern the same
  parameter type, and assert equal signature fingerprints; (b) change the
  parameter type `Int` to `String` with the same allocation pattern and assert
  the fingerprints differ.

## L1b: trait surface, iteration requirement and realization selection hashed store-relative signatures (FIXED)

**Status: fixed** on `feat/artifact-universe-consolidation` (commit
"fix(semantic): fingerprint trait surfaces and nested signatures portably").

- `trait_surface_{input,product}_fingerprint(surface, store)` now take the
  `TypeStore`. Member signatures go through
  `hash_callable_semantic_signature_portable`, and the trait's own generic
  signature goes through `hash_generic_signature_portable` (constraints combine
  with `unordered`). That second part was not in the original finding: the
  surface's generic constraints also hashed raw `TypeId`s.
- `hash_iteration_requirement` and `hash_realization_capability_selection`
  use the portable signature hash with the `PortableIdentity` already in scope
  in `callable_body_product_fingerprint`.
- Caller threading: `query_bootstrap_trait_surface(db, surface, store)`,
  `ConformanceSemanticView::fingerprint(store)` (no callers today),
  `artifact/query.rs` uses `snapshot.store`.
- Deleted: raw `hash_callable_semantic_signature`,
  `callable_signature_store_relative_fingerprint`, and the two helpers that
  became dead (`hash_parameter_contract`, `hash_type_knowledge_option`).
- Tests (`tests/semantic/incremental/fingerprints.rs`):
  `trait_surface_fingerprints_survive_type_allocation_shift` and
  `trait_surface_fingerprints_track_member_signature_across_stores`. The shift
  test was negative-controlled: with the member hash reverted to raw `TypeId`s
  it fails.
- **Not directly tested:** the iteration-requirement and realization-selection
  sites. They are reachable only through `callable_body_product_fingerprint`,
  which still hashes raw `TypeId`s elsewhere (`hash_type_knowledge`,
  `expression.callable`, `selection.exact_target`, ...). A shift test on them
  would fail for reasons outside L1b. See "Not yet audited".

## L2: static-definition program fingerprint hashes `Debug` of `TypeId` / `StaticValueRef` (latent)

- **File / symbol:** `fingerprint.rs::hash_canonical_static_program`, which runs
  `format!("{:?}", program.root)`, `program.result.hash` and
  `format!("{dependency:?}")`. It is reached from
  `static_definition_product_fingerprint`.
- **Raw identity:** `OperationalNode::{TypeForm, StaticConstruction.result_type, Sequence.result_type}`
  carry a `TypeId`. `OperationalNode::Constant` carries `StaticValueRef { store, value }`,
  a value-store locator. `StaticValueDomain::ValueType(TypeId)` is hashed
  through the derived `Hash`.
- **Why unstable:** these are arena and store slots. Today the impact is
  in-session only, because `QueryKind::StaticDefinition` is `Unsupported`.
- **Replacement:** walk `OperationalNode` structurally with
  `StaticSemanticFingerprinter`. `TypeId` maps to `ty`, `StaticValueRef` maps to
  `value`, `domain` stays as is, and `SymbolId` keeps its stable linker symbol.
- **Scope:** medium. `query_static_definition` has no `StaticValueStore` in
  scope at either caller (`session.rs` alias loop and the
  `ensure_formal_semantic_dependency_current` StaticDefinition arm), and
  `FormalQueryInputs` carries no value store. A store parameter, or a
  `FormalQueryInputs` field, is needed.
- **Collision risk:** medium (`query.rs`, `session.rs`).
- **Tests:** an allocation-shifted store gives an equal fingerprint, and a
  changed constant value gives a different one.

## L3: `checked_static_body_product_fingerprint` hashes `Debug` of the whole body (OPEN-WORLD)

- **File / symbol:** `fingerprint.rs::checked_static_body_product_fingerprint`,
  which runs `format!("{body:?}")`.
- **Raw identity:** every `TypeId`, `StaticValueRef` and residual ref inside
  `CheckedStaticBody`, plus `SourceRange`.
- **Why unstable:** `QueryKind::CheckedStaticBody` is `OpenWorld`, so it is
  persisted. Debug text is not a semantic contract, and adding a field or
  renaming a variant changes identity.
- **Replacement:** a structural walk with `StaticSemanticFingerprinter`, the
  same pattern `static_constant_product_fingerprint` already uses for its
  checked part.
- **Scope:** medium-large, because the type has many fields. **Collision:** low
  to medium. **Tests:** the same allocation-shift pair as L2.

## L4: `signature_projection_input_fingerprint` hashes `Debug` of checked roots (latent)

- **File / symbol:** `phalcom-semantic/src/db/query.rs`,
  `signature_projection_input_fingerprint`, which runs
  `format!("{:?}", fact.checked.root)` and `format!("{:?}", fact.projection)`.
- **Raw identity:** the TypeIds and value refs inside `CheckedStaticExpression`.
- **Why unstable:** it only feeds the StaticDefinition input fingerprint
  (`Unsupported`), so the impact is latent. Repair it together with L2.

## L5: `static_constant_input_fingerprint` hashes `expected_type: Option<TypeId>` (latent)

- **File / symbol:** `fingerprint.rs::static_constant_input_fingerprint`,
  which runs `expected_type.hash`.
- **Why unstable:** it is a raw `TypeId` slot. `StaticConstant` is
  `Unsupported`, so the impact is latent.
- **Replacement:** `StaticSemanticFingerprinter::ty`. The caller of
  `static_constant_product_fingerprint` already has a `TypeStore`. **Scope:** small.

## L6: `hash_project_universe_semantics` hashes `ResolvedProjectId` graph slots (conditional HIGH)

- **File / symbol:** `fingerprint.rs::hash_project_universe_semantics`, which
  hashes `project.id`, the dependency `target` and the import-root `target`.
  It is reached from `hash_project_universe_input` and from `hash_linked_program`,
  which feeds linked-program and linked-interface fingerprints.
- **Raw identity:** `ResolvedProjectId`. `ProjectUniverse::allocate_project_id`
  (`phalcom-modules/src/project.rs`) returns `package_project_id(name, version)`
  only when the caller forces it or the session opted in through
  `package_identity_ids`. Otherwise it returns the *next sequential id*.
  `load_synthetic_root` always allocates sequentially (`projects.len() + 1`).
  `register_resolved_project_graph` always uses package identity, which is
  correct.
- **Why unstable:** on the legacy and synthetic paths, the same project graph
  loaded in a different order gets different IDs, and therefore different
  fingerprints.
- **Replacement:** a local fix in this function is not enough. `ModuleId`
  carries `ProjectIdentity::Resolved(ResolvedProjectId)`, so every
  `DeclarationId`, `ModuleId` and `ImplId` hash in the tree inherits the same
  slot. (`persistent_project` is only a `bool`, and `ResolvedProject` stores no
  version, so this function has no stable identity to fall back on.) The real
  repair is in `phalcom-modules`: package-identity numbering must be
  unconditional on every path that can reach a durable artifact. Concretely,
  make `allocate_project_id` default to `package_project_id`, and derive
  `load_synthetic_root`'s ID from `(name, "0.0.0-synthetic")` or an equivalent
  stable key. Keep sequential numbering only behind an explicit
  test/REPL-only opt-out. This is a policy flip for the main implementer, not a
  drive-by edit.
- **Scope:** small code, wide blast radius (fixture fingerprints, ID-collision
  diagnostics). **Collision:** HIGH (`project.rs`).
- **Tests:** load two synthetic roots in order A,B and in order B,A, and assert
  the same per-project interface fingerprint.

## Classified as acceptable (no action)

- `ImplId { module, local: ImplLocalId(u32) }`: a per-module source ordinal,
  stable for identical source. Direct hashing is fine.
- `DeclarationId`, `ModuleId`, `SymbolId` (linker), `Selector`: stable
  declaration, module and member identity.
- Hashes of `.raw()` on nested `ProductFingerprint`s: canonical dependency
  fingerprints, which are fine.

## Not yet audited (next sweep)

- `hash_flow_graph_semantics`: `node.id` / `edge.id` are flow-graph arena IDs,
  but they are body-local and produced in source order. Confirm before
  classifying them. They reach `CallableBody` (`OpenWorld`).
- `callable_body_product_fingerprint`: `expression_id` / `binding_id` are
  body-local ordinals. They are likely fine, but confirm they come from source
  order and not from allocation in a shared store.
- `static_eval/residual.rs:707-717` (`cid` / `fid`), `semantic_shard.rs`
  (`source.id`), `trait_dispatch.rs:122-132`.
- `hash_debug_without_source_ranges` over AST (`StaticDefinitionBodyRepr` arms):
  the AST holds no arena IDs, but Debug text is not a durable contract. It
  needs a policy decision, not a bug fix.
