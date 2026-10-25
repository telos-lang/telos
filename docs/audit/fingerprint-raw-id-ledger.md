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
  which still hashed raw `TypeId`s elsewhere at the time
  (`hash_type_knowledge`, `selection.exact_target`, ...). A shift test on them
  would have failed for reasons outside L1b. Closed by L3, which made the
  whole callable path portable.

## L2: static-definition program fingerprint hashed `Debug` of `TypeId` / `StaticValueRef` (FIXED)

**Status: fixed** in `f3541cfdd` ("fingerprint static semantics portably").
`hash_canonical_static_program` now takes `TypeStore`, `StaticValueStore` and
`ProjectUniverse` and walks `OperationalNode` through
`hash_operational_node` with `StaticSemanticFingerprinter` (`Constant` goes to
`value`, `TypeForm` / `StaticConstruction` / `Sequence` types go to `ty`). The
result domain goes through `PortableIdentity::static_value_domain`, and
dependencies go through `hash_unordered_dependencies`. The store reaches the
query through a parameter on `static_definition_product_fingerprint`. Test
added in `0346b3c9d`:
`canonical_static_program_hash_survives_type_and_value_allocation_shift`
(`db/fingerprint_case_tests.rs`). The fixture guard asserts that the raw
`Debug` text really moves. Reverting the `Constant` arm to `Debug` fails the
test. The original audit notes follow.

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

## L3: `checked_static_body_product_fingerprint` hashed `Debug` of the whole body (FIXED)

**Status: fixed** on `agent/fp-l3` (commits "fix(semantic): fingerprint callable
body analyses portably" and "fix(semantic): fingerprint checked static bodies
portably"). Plan and slice list: [`fingerprint-l3-plan.md`](fingerprint-l3-plan.md).

- The ledger's original replacement (`StaticSemanticFingerprinter`) was wrong
  for most of the body: that fingerprinter only knows static values and
  residuals. The twelve checker indexes inside `CheckedStaticBody` are the same
  ones `callable_body_product_fingerprint` already walks, so the walker is
  **shared**: `hash_expression_analysis`, `hash_binding_state`,
  `hash_associated_resolutions`, `hash_sequence_literals`,
  `hash_match_resolutions`, `hash_pattern_site_resolutions`.
- `checked_static_body_product_fingerprint(body, store)` destructures
  `CheckedStaticBody` exhaustively (a new field fails the build) and adds
  static-only walkers: applications, constructions, member projections,
  iteration lanes, proof predicates, `SemanticDependency` (only
  `GenericConformance` embeds ids) and diagnostic guidance. Source ranges are
  kept where the old `Debug` hash had them, because the evaluator keys AST
  continuation lookup on `CheckedStaticApplication.source_range`.
- `static_definition_product_fingerprint(product, store)` also digests the
  signature's static domains and generic signature portably (they were raw).
- **The callable-body path had the same defect and a worse one.** Every
  `TypeKnowledge`, denotation, binding contract, dispatch site, match proof
  environment, sequence literal, associated resolution and family application
  hashed raw ids. All are now portable through `PortableIdentity`.
- **Merge-loss regression found on the way.** Commit `828489376` (callable-body
  coverage) was dropped by merge `f1d2b6dc7`, so the callable fingerprint
  silently ignored most of the analysis. The twelve failing
  `callable_body_product_*` tests were its spec, not "empty-store" noise as the
  handoff said. Restored coverage makes all 55 `incremental::fingerprints`
  tests pass.
- Tests: `callable_body_product_{survives_type_allocation_shift,covers_every_typed_site}`
  and `checked_static_body_product_{survives_type_allocation_shift,covers_every_typed_site}`
  (hand-built, no session). The shift tests were negative-controlled: reverting
  one leaf to a raw id fails them.
- **Still raw:** `StaticValueRef` in value-variant member projections (the
  checker never produces them; the raw ref can only over-invalidate). The
  `Operational` root arm goes through `hash_canonical_static_program` and has
  been portable since L2 was fixed.
- **Findings, not fixed** (they change coverage and need a decision):
  - F1. `callable_body_product_fingerprint` hashes `analysis.dependencies`
    (callable ids) but not `analysis.semantic_dependencies`, which the static
    walker does cover. Whether callable-body consumers need it is a coverage
    decision.
  - F2. `ResolvedVariantCandidate.case_instantiation` is not hashed.
  - F3. `hash_debug_without_source_ranges` over AST is still `Debug` text
    (policy, see "Not yet audited").
  - F4. L2 needs a `StaticValueStore` and is separate. (Closed: L2 fixed in
    `f3541cfdd`.)

## L4: `signature_projection_input_fingerprint` hashed `Debug` of checked roots (FIXED)

**Status: fixed** in `f3541cfdd`. The function now lives in `fingerprint.rs`
and is called from `query.rs`. Each fact hashes:

- `use_id`;
- `hash_ast_structure(&fact.checked.root)`, which drops source ranges;
- the local proof graph, through `PortableIdentity`;
- `hash_static_key_projection`, a structural walk;
- `static_constant_reads`;
- dependencies, through `hash_unordered_dependencies`.

Coverage is unchanged in spirit: the result type and the checker indexes are
still not hashed. Test added in `0346b3c9d`:
`signature_projection_input_ignores_source_movement_but_tracks_key_semantics`.
Moving the key leaves the input equal. Changing the key expression or the
projected key changes it. Reverting the root to `Debug` fails the test. The
original audit notes follow.

- **File / symbol:** `phalcom-semantic/src/db/query.rs`,
  `signature_projection_input_fingerprint`, which runs
  `format!("{:?}", fact.checked.root)` and `format!("{:?}", fact.projection)`.
- **Raw identity:** the TypeIds and value refs inside `CheckedStaticExpression`.
- **Why unstable:** it only feeds the StaticDefinition input fingerprint
  (`Unsupported`), so the impact is latent. Repair it together with L2.

## L5: `static_constant_input_fingerprint` hashed `expected_type: Option<TypeId>` (FIXED)

**Status: fixed** in `f3541cfdd`. It hashes `expected_type` through
`PortableIdentity::ty` (not `StaticSemanticFingerprinter`, because the input
fingerprint has no value store in scope). Test:
`static_constant_expected_type_fingerprint_survives_allocation_shift`
(`tests/semantic/incremental/fingerprints.rs`). Reverting to `expected_type.hash`
fails it (checked 2026-10-25). The original audit notes follow.

- **File / symbol:** `fingerprint.rs::static_constant_input_fingerprint`,
  which runs `expected_type.hash`.
- **Why unstable:** it is a raw `TypeId` slot. `StaticConstant` is
  `Unsupported`, so the impact is latent.
- **Replacement:** `StaticSemanticFingerprinter::ty`. The caller of
  `static_constant_product_fingerprint` already has a `TypeStore`. **Scope:** small.

## L6: `hash_project_universe_semantics` hashes `ResolvedProjectId` graph slots (guarded at the durable boundary; namespaces typed per ruling Y)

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
- **Replacement (superseded in part by ruling Y below):** a local fix in this function is not enough. `ModuleId`
  carries `ProjectIdentity::Resolved(ResolvedProjectId)`, so every
  `DeclarationId`, `ModuleId` and `ImplId` hash in the tree inherits the same
  slot. (`persistent_project` is only a `bool`, and `ResolvedProject` stores no
  version, so this function has no stable identity to fall back on.) The real
  repair is in `phalcom-modules`: package-identity numbering must be
  unconditional on every path that can reach a durable artifact. Concretely,
  make `allocate_project_id` default to `package_project_id`, and derive
  `load_synthetic_root`'s ID from `(name, "0.0.0-synthetic")` or an equivalent
  stable key. Keep sequential numbering only behind an explicit
  test/REPL-only opt-out. The later ruling selected typed namespaces and the
  durable-boundary guard instead; option A remains deferred.
- **Scope:** small code, wide blast radius (fixture fingerprints, ID-collision
  diagnostics). **Collision:** HIGH (`project.rs`).
- **Tests:** load two synthetic roots in order A,B and in order B,A, and assert
  the same per-project interface fingerprint.

### L6 status (2026-10-25): step B landed; ruling Y follows

Commits on `agent/fp-l6`: `9ca8a4215` (guard), `53781cce9` (id-order hashing).

**What B enforces.** `ResolvedProjectId` has two namespaces, split on the top
bit: package-identity (`package_project_id`, top bit set) and session-sequential
(top bit clear). `ProjectUniverse::is_durable_numbered()` is true iff every
project is in the first. `export_query_image`, `export_query_image_v4_scoped` and
`export_semantic_world_scoped` (every other export entry delegates to one of
them) return `ValidationError::NonDurableProjectNumbering` otherwise, in release
builds. In-session fingerprints never reach an export and are unaffected.

**Durable entry points** (the only production builders are the first two):

| Entry point | Universe it exports from | Numbering | Guarded |
|---|---|---|---|
| `build_universe_telosc` (`canonical_artifact.rs`), via `build_full_universe_telosc` / `regenerate_universe_artifact` | `snapshot.module_products.universe` (canonical Universe program) | no `Resolved` projects; `committed_universe_artifact_is_current` passes under the guard | yes (`export_semantic_world_v4_with_runtime_requirements`, `export_query_image_v4`) |
| `build_package_telosc` (`package_artifact.rs`) | `PackageCompilerImage.projects` | opted in: `package_image.rs` `capture_from_base` (`use_package_identity_ids`) and `capture_from_resolved_root` | yes (`..._v4_scoped`) |
| `build_full_package_telosc_from_resolved_graph` / `check_package_from_resolved_graph` (`package_executable.rs`, `toolchain/execute.rs`) | `register_resolved_project_graph` (forces package ids) | opted in | yes, via `build_package_telosc` |
| `admit_package_set` (`package_executable.rs`) | admitted artifact set | opted in | not an exporter; import side |
| `compile.rs` `load_standalone_package` / `load_synthetic_root` | user compile sessions | sequential | no export reaches them (`compile.rs` never calls a builder) |
| artifact tests (`compatibility_tests.rs` ~2325, ~2490) | hand-built | opted in | yes, still green |

Answer to the handoff's open question: **no production path reaches a durable
export on a sequentially numbered universe.** Every producer already opts in; B
turns that convention into a checked invariant.

**Evidence from the audit.**

- `hash_project_universe_semantics` / `hash_project_universe_input` feed only
  `SemanticComponent` and linked-program fingerprints, which are `Unsupported`
  for persistence. The persisted leak is not here: `LinkedInterface` (eligible)
  hashes `interface.module`, so every persisted row inherits the project id
  through `ModuleId`/`DeclarationId`/`ImplId`. This is why a boundary check on
  the universe, not a change to this one function, is the right level.
- **Found and fixed (`53781cce9`):** both hashers walked `projects()` in
  registration order, so package-numbered universes registered A,B and B,A
  fingerprinted differently. They now walk in id order. Package numbering alone
  was not sufficient for order independence.
- Collateral: 10 `phalcom-core` tests fail with the guard in place and fail
  identically at base `6484aa416` (2 lib: `temporary_current_loaded_publication_allocation_census`,
  `retained_random_fixture_replacement_publishes_current_source`; 8 `core`:
  `numerics_modules_compile_and_run_as_one_public_client`, `mat_01_export_slots_populated`,
  `source_backed_and_artifact_backed_compiler_program_parity`,
  `universe_math_exports_exact_families_and_rejects_non_matching_numeric_arguments`,
  `test_module_reflection_contract`, `boot_01_bootstrap_measurement_separates_catalog_closure_and_execution`,
  `telogue_project_compiles_from_declared_entry`, `parse_runtime_fixtures_pass`).
  None involve the guard. The `artifact-allocation` test target does not compile
  (stale against `ModuleWorldV5`), also independent of this work.
- Artifact bytes are unchanged; `universe.telosc` needed no regeneration.

**State at the step-B handoff (later superseded by ruling Y):** options A (flip
the default), Y (typed stable vs ephemeral namespaces; B's predicate is its
enforcement half) and Z (digest by meaning) were open. The audit supported Y:
no sequential id leaks past the boundary today, so Z's blast radius was not
justified.

### L6 ruling (2026-10-25): Y, namespaces typed

Ruled by the user: **Y**. (1) Synthetic and unversioned projects are never
persisted. (2) A source project's stable key is its *logical URI*, never a
filesystem path. (3) Ids stay 32-bit (31 bits of digest).

Landed:

- `ProjectIdNamespace::{Stable, Ephemeral}`, `ResolvedProjectId::namespace()`,
  `ResolvedProjectId::ephemeral(slot)` (panics before a slot can reach the stable
  half). The three sequential allocation sites now share
  `ProjectUniverse::next_ephemeral_id`.
- `stable_project_id(&StableProjectRef)`: a pure function of the identity.
  `Package` hashes `(name, version)` (identical to `package_project_id`, pinned
  by an independent FNV oracle test, so no existing id or artifact byte moves);
  `SourceArtifact` hashes the logical URI only (not the source fingerprint, so
  an edit does not renumber; domain-separated from packages by a leading `0xFF`).
  Scheme-less strings, absolute and relative paths, Windows drives and `file:`
  URIs are rejected as physical locations. Builtin and Session have no id.
- `is_package_identity` / `sequentially_numbered_projects` became
  `namespace()` / `ephemeral_projects()`; B's guard is unchanged in behaviour.

**Deliberately not done, with the reason.**

- *No producer was migrated onto `SourceArtifact` ids.* A published package
  artifact rejects `SourceArtifact` external projects today
  (`package_artifact.rs::collect_external_projects`,
  `TeloscPackageIdentity::try_from`), so the derivation has no durable consumer.
  It is the contract for when one exists.
- *`to_stable_project_with_context` still builds `SourceArtifact.logical_uri`
  from `project.source_identity` (the canonical filesystem path).* That
  contradicts ruling 2 for any future durable use. Source projects have no
  logical URI of their own yet; defining one (and where it is declared) is the
  next design question, gated on the same consumer.
- *`allocate_project_id` still gates manifest projects on
  `use_package_identity_ids`.* A versioned manifest is stable only when the
  session opts in. Flipping that default is option A; the typed namespaces now
  make the flip checkable but it was not requested.
- 31-bit digests can collide across unrelated identities. In-universe collisions
  are detected (`PackageProjectIdCollision`); `stable_project_id` documents that
  callers admitting identities must check.

### L6 source logical-URI consumer check (2026-10-25)

There is no durable consumer of a source-keyed `ResolvedProjectId` yet, so this
track stops without declaring a source-project URI scheme.

- Non-package compilation builds `SemanticMetadataBundle` values with
  `MetadataExporter::with_project_universe`, which can contain
  `SourceArtifact` references. Those bundles remain in the in-memory
  `CompiledProgram` path.
- The only production bundle serializers are `build_package_telosc`, which
  rejects `SourceArtifact` external projects, and `build_universe_telosc`,
  whose canonical Universe contains no source project. No serialized artifact
  persists a source-project number.
- `stable_project_id`'s `SourceArtifact` arm therefore remains a tested
  derivation contract. Do not change
  `to_stable_project_with_context` or `resolve_stable_project` until a durable
  producer exists and the user chooses how source projects declare their
  logical URI.

## L7: module static binding index hashes raw slots on purpose (documented)

`hash_module_static_binding_index` digests binding contracts, knowledge,
denotations and consistency with `RawSlots`, the explicit raw implementation of
`IdentityDigest`. It feeds `ModuleStaticBindings` products consumed in-session
by static bodies. Switching it to `PortableIdentity` needs the module's store at
the two `module_static_binding_*_fingerprint` callers. Open; low risk while
`QueryKind::ModuleStaticBindings` is not persisted.

## L8: declaration surface hashes raw slots on purpose (documented)

The declaration-surface walkers (`hash_type_knowledge` and friends called from
the surface fingerprints) also use `RawSlots`. Same shape as L7 and the same
condition for closing it: thread the store, then swap in `PortableIdentity`.

## Classified as acceptable (no action)

- `ImplId { module, local: ImplLocalId(u32) }`: a per-module source ordinal,
  stable for identical source. Direct hashing is fine.
- `DeclarationId`, `ModuleId`, `SymbolId` (linker), `Selector`: stable
  declaration, module and member identity.
- Hashes of `.raw()` on nested `ProductFingerprint`s: canonical dependency
  fingerprints, which are fine.

## L9: diagnostic and proof `Debug` text in persisted fingerprints (FIXED)

Found during the 2026-10-25 sweep of the "not yet audited" list.

- `trait_surface_input_fingerprint` (`TraitSurface`, `EligibleStructural`) and
  `static_constant_product_fingerprint` (`StaticConstant`, `Unsupported`) hashed
  `format!("{diagnostic:?}")`. `SemanticDiagnostic`'s `Debug` prints
  `root_cause: Some(DiagnosticCauseId(n))`, a snapshot-local allocator id that
  `hash_semantic_diagnostic` deliberately leaves out. It also prints the raw
  `TypeId`s in `DiagnosticGuidance::{ChangeAnnotation, SupplyAssignableValue, ..}`.
  **Fix:** a new `hash_portable_diagnostic` combines `hash_semantic_diagnostic`
  with `hash_diagnostic_guidance` through `PortableIdentity`. It is the pattern
  the checked-static-body walker already used, which now calls the helper too.
  Coverage is equal to the `Debug` form, except that the cause id is reduced to
  `is_some()`. Test: `portable_diagnostic_hash_ignores_cause_ids_and_type_slots`
  (`db/fingerprint_case_tests.rs`). Its fixture guard checks that the raw text
  differs, and reverting the helper to `Debug` fails the test.
- `generic_conformance_proof_fingerprint` (`GenericConformance`, `OpenWorld`)
  hashed `Debug` of `UnknownReason`, `BlockReason`, `DynamicBoundaryObligation`
  and `BudgetReport`. None of these carries a raw id (`StableModuleKey`,
  `QueryKey`, strings, enums), so this was a durable-contract problem, not a
  portability one. It now uses the derived `Hash`, `hash_block_reason`,
  `obligation.reason` and `hash_budget_report`, the same as
  `static_constant_product_fingerprint`.

## Audited 2026-10-25 (formerly "not yet audited")

Static read at `25a8c9e9a`.

- `hash_flow_graph_semantics`: **acceptable.** `FlowNodeId` / `FlowEdgeId` come
  from a per-graph counter (`SourceFlowGraph::next_node_id`, starting at 0) and
  are allocated by the checker walk, so the same source gives the same ids.
  `FlowNodeKind::Statement(usize)` is a statement index. Node ranges are stored
  but not hashed.
- `ExpressionId` / `BindingId` in callable and static bodies: **acceptable.**
  `ExpressionId { owner: BodyId, local }`. In production the owner is always
  `BodyId(0)`: the `CheckContext` constructors set it and only probes copy it.
  `local`, like `next_binding_id`, is a per-context counter starting at 0 and
  advanced in walk order. Probes copy the counter, which is deterministic for
  equal source.
- `static_eval/residual.rs` `cid` / `fid`: **acceptable.** `DataComponentId { owner:
  DeclarationId, index }` and `VariantFieldId { variant, index }` are declaration
  ordinals. In the same function (`StaticResidualStore::content_fingerprint`),
  `result_type: TypeId` is hashed raw, and `StaticValueStore::content_fingerprint`
  hashes `ty.0` raw. Neither has a production caller (tests only). Both are
  store-local equality helpers and **must not** reach a persisted fingerprint.
  The persisted path is `StaticSemanticFingerprinter::residual` / `value`, which
  has its own portable walk.
- `semantic_shard.rs` `source.id`: **acceptable.** It is a `ModuleId`.
  `structural_fingerprint` is a whitespace-split text hash used for in-session
  shard retention, not persisted.
- `trait_dispatch.rs` `bucket_fingerprint` and the `TraitDispatchIndex`
  fingerprint: **acceptable.** Keys and contributions hold only `DeclarationId`,
  `VariantId`, `ImplId`, `Selector`, `DispatchSide` and `TraitRequirementId`, in
  `OrderedMap` order. `ConformanceSemanticView::fingerprint(store)` iterates
  `ParentMap` layer by layer, so the hash depends on layering as well as content.
  It currently has no caller. Do not persist it without flattening the order.
- `hash_debug_without_source_ranges`: **resolved by removal.** `f3541cfdd`
  replaced it with `hash_ast_structure` (`phalcom_ast::StructuralHash`, ranges
  excluded), which settles the policy question in favour of structural hashing.

**Remaining `Debug`-text hashes, all classified:**

- `CheckedStaticPayloadId::PackExpansion(mode)` (`ExpansionMode`, fieldless)
  and the iteration-lane `mode` (`StaticIterationMode`) are id-free.
  `StaticIterationMode`'s only payload is the fieldless `OrderedProductOrigin`,
  so the `Debug` text is their shape.
- `session.rs::field_lifecycle_source_fingerprint` hashes `Debug` of the AST
  field, ranges included. It is in-session only, so the cost is
  over-invalidation, not unsoundness.
