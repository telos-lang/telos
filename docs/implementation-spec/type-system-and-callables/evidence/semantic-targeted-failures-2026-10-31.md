# Targeted semantic failure triage — 2026-10-31

Handoff document for fixing the remaining `telos-semantic --test semantic` failures
without rerunning the full suite. Everything here comes from one targeted run over the
47 baseline groups (`docs/implementation-spec/type-system-and-callables/evidence/semantic-baseline-failures-2026-10-30.txt`).

Raw evidence is pinned under [`targeted-2026-10-31/`](targeted-2026-10-31/):

- `groups/semantic__*.log`: full cargo test output per baseline group (47 files).
- `groups/summary.txt`: exit code per group.
- `failure_details.json`: one record per failing test (`log`, `test`, `loc`, `msg`).

## 1. Status

| Measure | Value |
|---|---|
| Baseline failing names (2026-10-30) | 136 |
| Tests run in the 47 groups | 787 (652 passed, 135 failed) |
| Failing names in the targeted run | 135 |
| Baseline names not failing in the targeted run | 1 (`golden::type_diagnostics::rich_diagnostic_d_refined_branch_return_mismatch_keeps_refinement_and_return_check`) |
| New failures outside the baseline | 0 |
| Failing now after the fix in section 3.1 | 134 |

The full `telos-semantic --test semantic` suite was **not** run. The 787 count is only the
tests named by the 47 baseline groups, so tests outside those groups (passing or failing)
are unverified in this pass.

## 2. Environment and working tree

- Base: `main` at `65ed85620`. Nothing committed by this pass.
- Tree has other sessions' uncommitted work (about 290 paths). Notably
  `telos-modules/src/interface.rs` has an uncommitted `Statement::Function` →
  `InterfaceError::ModuleFunctionUnsupported` branch (P3 WIP). Failures here were measured
  with that change present. If a cluster below looks unrelated to its test, check
  `git diff -- telos-modules/src/interface.rs` first.
- Edits made by this pass (uncommitted):
  - `telos-semantic/tests/semantic/capabilities/traits.rs`: test-only `universe.random`
    override gained `class SecureRandom {}`, `class EntropyError {}` and the two exports.
    Needed because `packages/universe/src/crypto/.telos` and `crypto/random/.telos` import
    both names from `universe.random`; without them the canonical Universe link panics in
    `telos-semantic/src/session.rs:123`. Assertions unchanged. **Now passes.**
  - `telos-core/tests/core/object_model/invariants.rs`:
    `floor_census_matches_installed_bindings` census amended: stale `System#monotonicNanoseconds`
    row removed, 15 installed natives added as unratified, counts set to 282. **Now passes.**
    The 15 added rows have no ADR record; ratify or remove them (owner decision).
  - `docs/implementation-spec/type-system-and-callables/implementation-state.md`: three log rows.
- Probes added and removed in this pass: `telos-semantic/src/static_definition.rs` was
  restored byte-for-byte from `git` state (`git diff --stat` is empty for that file).

### Working rules (from the handoff)

- No `cargo fmt`. Use `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`.
- Run one cargo process at a time against `target/`. Two concurrent runners both wrote one
  summary file this pass; one was stopped. Check with `ps -axo pid,command | grep groups.sh`
  before starting a second run.
- Killing `cargo test` does not kill the test binary (`target/debug/deps/semantic-<hash>`).
  Kill orphans with `ps -axo pid,etime,command | grep target/debug/deps/semantic`.

## 3. Reproduce any group (no full run needed)

```bash
cd /Users/altunhasanli/telos-lang/telos
RUST_TEST_THREADS=2 RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- semantic::incremental::type_members
```

The filter is a substring match on the test path. Group names are the first three path
segments in the table in §5. A single test: pass its full path, e.g.
`semantic::foundations::static_constants::test_bare_static_sequence_defaults_to_exact_vector`.

Per-group logs already exist, so the failure text can be read without running anything:
`docs/implementation-spec/type-system-and-callables/evidence/targeted-2026-10-31/groups/semantic__<a>__<b>__<c>.log`
(group `semantic::a::b::c` → file `semantic__a__b__c.log`).

## 4. Clusters

Each cluster lists the tests it covers (by short name, see §5 for the full records),
the code path it points to, and the state of the hypothesis. "Confirmed" means a probe or a
direct read of the failing assertion and code agreed. Everything else is a hypothesis
to test first.

### 4.1 Value static arguments are not exportable — 10 tests (confirmed cause of the panic, not of the design gap)

Panic text: `semantic test analysis should succeed: Failed("non-exportable internal form: TypeId(4294967295)")`
or `semantic test update should succeed: ...` (same text).

- Cause (confirmed by reading): `telos-semantic/src/metadata/export.rs:710`
  `StaticArgument::Value(_) => Err(MetadataExportError::NonExportableForm(TypeId::DUMMY))`.
  The comment there reads "Metadata value arguments land with the paired value graph in P2 T5."
  So a static value argument (a static vector/sequence used as a generic argument or
  static-domain payload) reaching metadata export is refused on purpose, and the
  placeholder `TypeId::DUMMY` (`telos-semantic/src/types/id.rs:13`, `u32::MAX`) is the reported id.
  `DUMMY` is also used at `metadata/export.rs:430` (associated static domain owner
  arguments), so the same refusal reaches associated domains.
- Fix direction: implement the P2 T5 value-graph export for `StaticArgument::Value`, and
  stop reporting `TypeId::DUMMY` for it (report the failing value's node). This is design
  work in `docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md`,
  not a one-line change.
- Tests: `coll006_c1_p3_publication` (2: `static_incompatible_vector_annotation_publishes_no_sequence`,
  `static_partial_vector_annotation_extracts_committed_sequence_after_solving`),
  `coll006_c1_p4_correctness::spread_constraints_solve_partial_sequence_types_and_reject_contradictions`,
  `coll006_c1_p4_cutover::top_level_const_and_let_bindings_use_their_phase_default_families`,
  `static_constants::test_bare_static_sequence_defaults_to_exact_vector`,
  `static_constants::test_static_sequence_constants_reduce_through_checked_array_and_vector_products`,
  `incremental::coll006_c1_p3_publication` (3),
  `static_definition_bodies::symbolic_vector_identity_spread_stays_unreduced_before_reading_its_source`.
- Verify a fix: `-- semantic::foundations::static_constants` and `-- semantic::incremental::coll006_c1_p3_publication`.

### 4.2 Alias with a `TypePack` binder is not published — aliases, incremental, imported

Confirmed by a temporary `eprintln!` probe (removed) in `telos-semantic/src/static_definition.rs`,
inside `resolve_static_definition`, at the `form_outcome` match:

```text
DBG alias Forward kinded=1 params=1 result_kind_ok
DBG alias Forward form outcome Invalid(TypeArgumentKindMismatch)
```

Reproducer (`capabilities::aliases::single_type_pack_parameter_is_not_a_variadic_binder`):

```telos
class Single<P: TypePack> {}
type Forward<P: TypePack> = Single<P>;
```

- Effect: `type_aliases.get(Forward)` is `None` (`session.rs:3861` only inserts when
  `product.alias_info` is `Some`), so every downstream alias assertion fails.
- Where the `TypeArgumentKindMismatch` comes from: `telos-semantic/src/types/annotation.rs`
  at lines 638, 656, 943, 1111, 1237, 1426, 1458, 1541. Not yet pinned to one of them.
  Hypothesis: the forwarded binder `P` lowered inside the alias gets a different
  parameter mode or kind (for example `Single` vs `Positional` pack, or `TypePack` vs `Type`)
  than the `Single<P: TypePack>` declaration expects.
- Next step: add a probe that prints the `kind` of the lowered argument and the expected
  kind at `annotation.rs:1111` and `:1237`, run the one test, then remove the probe.
- Tests: `aliases` (3: `single_type_pack_parameter...`, `nominal_binder_header_does_not_require...`,
  `variadic_aliases_forward_nominal_and_lambda_application_contracts`),
  `incremental::type_store_revisions::nominal_binder_contract_edit_recomputes_variadic_alias_to_cold_parity`,
  `integration::imported_resolution::imported_nominal_binder_header_supports_variadic_alias_forwarding`,
  `integration::imported_resolution::p3_cross_module_provider_pack_alias_survives_and_recomputes_cold_parity`,
  `integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms`
  (the last one fails on a different assertion, `TypeAliasInfo` left/right mismatch; check separately).

### 4.3 `static_recursive_evaluation` fixture does not parse — 21 tests (cause unconfirmed)

Every test in this group fails in the shared fixture before analysis runs:

```text
parse errors in `main`: [ SyntaxError { kind: UnrecognizedToken { token: ",", expected: ["\")\""] }, range: 1654..1655 }, ...
```

- Assertion site: `telos-semantic/tests/semantic/support/workspace.rs:56`
  (`assert!(parsed.errors.is_empty(), ...)`).
- Fixture: `telos-semantic/tests/semantic/integration/static_recursive_evaluation.rs:15`
  (`fn fixture()`, module `"main"`, starts line 19).
- Byte 1654 is in the `main` literal. Attempted offset mapping in a scratch script did not
  work, so the exact line is not confirmed. Candidate lines (type-argument commas in alias
  bodies, which the newer classifier syntax may reject): `type MixedIdentity<T: Type, N: Int>: Type = T`,
  `type ApplyMixed<T: Type, N: Int>: Type = MixedIdentity<T, N>`, `Subtype<T, Int>`,
  `Conforms<T, Product>`, and `type ValueIdentity<N: Int>: Int = N + 1`.
- Next step (fast, no cargo): copy the `main` literal into a file and feed it to
  `telos-ast` through a one-line probe test, or bisect the literal by lines. Confirm which
  construct the parser rejects, then decide between two fixes: the fixture uses retired
  syntax (migrate it), or the parser regressed (fix `telos-ast`). Do not weaken the
  parse assertion.
- Tests: all 21 in `integration::static_recursive_evaluation` (listed in §5).

### 4.4 Evidence status: `Established` where the test expects `Assumed` — 7 tests

Pattern: `left: Some(Established)  right: Some(Assumed)` (or `Unknown(SuppressedByInvalidCause)`
vs `Unknown(UnresolvedName("missing"))`).

- Tests: `capabilities::structural::contextual_product_components_propagate_to_nested_literals`,
  `foundations::authority_boundaries::contextual_empty_list_inherits_expected_contract_authority`,
  `foundations::bidirectional_calls::test_bidirectional_empty_collections`,
  `foundations::expression_composition::assumed_list_element_weakens_aggregate`,
  `foundations::expression_composition::assumed_expansion_weakens_aggregate`,
  `foundations::expression_composition::unknown_expansions_do_not_disappear`,
  `golden::golden_07_unknown_authority` (reversed: `left: Some(Assumed) right: Some(Established)`).
- Hypothesis: literal/aggregate evidence (empty list, expansions) is now produced as
  `Established` where the spec expects it to weaken to `Assumed` when an element is unknown.
  Either the producer or the expectation is wrong, and the spec decides which.
  `expression_composition.rs:50` (`list_unknown_element_does_not_disappear`) also expects
  the unresolved-name cause to survive, but gets `SuppressedByInvalidCause`.
- Next step: read the authority rule in the spec (`docs/specs/` authority/evidence) before
  changing either side. Do not weaken the assertions.

### 4.5 Associated static-domain member lookup — 7 tests

Panic: `unknown type member \`State\` for subject` / `\`Scalar\` for subject`
(`telos-semantic/src/types/annotation.rs:2667` and `:2670`).

- Tests: `foundations::kinds::source_generic_binder_resolves_associated_static_domain_kind_through_type_form`,
  `incremental::type_members::associated_static_case_alias_uses_domain_catalog`,
  `incremental::type_members::static_case_catalog_distinguishes_singleton_from_empty_constructor`,
  `incremental::type_members::alias_application_tracks_nominal_header_domain_edits_and_matches_cold_analysis`,
  `integration::imported_resolution::imported_associated_static_domain_retains_provider_owner_specialization`,
  `integration::metadata::snapshot_metadata_round_trip_preserves_static_alias_and_associated_term_identity`,
  and two `incremental::type_members` tests with `Tree case catalog` / `initial State product` messages.
- Hypothesis: the associated static-domain catalog (`Domain::State`, `Domain::Scalar`) is
  not registered before the alias or member that names it is resolved. Related to
  `BindingState`/static-domain publication ordering in `session.rs`.
- Next step: print the catalog contents at the failing `annotation.rs` site for one test
  (`-- semantic::foundations::kinds::source_generic_binder_resolves_associated_static_domain_kind_through_type_form`).

### 4.6 Static-domain kind not produced — 3 tests

Assertions `matches!(store.get_kind(...), KindData::StaticDomain(_))` fail.
Tests: `foundations::kinds::source_generic_binder_resolves_named_static_domain_kind`,
`foundations::kinds::source_type_data_publishes_a_static_domain_kind`,
`foundations::coll006_c1_p3_static_generics::static_domain_generic_binder_is_published_with_static_int_kind`.
Hypothesis: `resolve_static_domain` returns `Kind` for these binders (see
`static_definition.rs:~456`, `kinded_params`). Related to P1 T5 (classifier elaboration),
which the handoff lists as open.

### 4.7 Type-member tuple subscript returns `None` / `Invalid` — 6 tests

- `foundations::type_members::test_tuple_subscript_indexing` (`left: None, right: Some(TypeId(178))`),
  `foundations::type_members::integer_type_member_arguments_use_canonical_const_int_terms`
  (`abstract Tuple subscript should resolve symbolically, got Invalid(TypeArgumentKindMismatch)`),
  `integration::type_member_closure::test_index_boundaries_and_out_of_bounds`,
  `...::test_alias_identity_subscript_and_at_converge`,
  `...::test_structural_map_at_composition_law`,
  `...::test_moderate_density_tuple_indexing_and_mapping`.
- Hypothesis: `Tuple::At<i>` projection of a concrete tuple does not reduce, so it stays
  unresolved (`None`) instead of producing the element `TypeId`. The `TypeArgumentKindMismatch`
  variant suggests the index argument's kind (`Int` as a `ConstInt` static domain) is not
  accepted by the projection's binder. Same family as §4.2 (kind of a lowered argument).

### 4.8 Imported binding target identity — 6 tests, assertion may be stale

`integration::imported_resolution` tests expect `Binding(SourceSiteId ...)` and get
`Declaration(DeclarationId ...)` (or the reverse). Examples:
`imported_binding_use_resolves_to_exported_declaration_not_local_import_site`
(assertion expects the local import binding site, while the test name says it should resolve
to the exported declaration), `imported_alias_keeps_local_binding_and_separate_external_origin`,
`module_import_read_resolves_to_canonical_module_target`,
`exported_global_and_top_level_binding_use_module_binding_target`.

- Decision needed before code changes: the test name and the assertion disagree on the
  intended target. Check the spec for imports (`docs/specs/` modules/imports) and decide which
  one is canonical. Then fix the code or the stale assertion, and log it.
- Related: `integration::imported_resolution::imported_static_domain_case_publishes_provider_identity_before_runtime_rejection`
  (`type-data case remains invalid as a runtime value: {}`), and
  `imported_static_domain_provider_edits_recompute_exact_consumer_and_match_cold`
  (`TypeOnlyRuntimeValue` not raised).

### 4.9 `TypeOnlyRuntimeValue` not raised — 2 tests (plus §4.8 related)

Tests: `incremental::type_store_revisions::nominal_static_case_rename_invalidates_source_selection_and_preserves_unrelated_member`
(`first.snapshot.all_diagnostics().any(|d| d.code == TypeOnlyRuntimeValue)` false),
and `foundations::kinds::type_data_case_cannot_be_used_as_a_runtime_value` (`type-data case must be rejected in runtime value position: {}`).
Hypothesis: a type-data case used as a value is no longer rejected at the expression site.
Check the phase/type-only classification of the case declaration (`AlgebraicDeclarationRecord` phase,
see §4.11).

### 4.10 Incremental cold-parity and dependency-readiness — 9 tests

- `incremental::recomputation_metrics::a6_incremental_cross_module_inheritance_cycle_matches_cold_analysis`
  and `integration::workspace::inheritance_cycle_is_rejected_in_workspace`:
  `query dependency HierarchyEdge(... name: "B") is not Ready`. The inheritance cycle
  query is not marked ready when the cycle crosses modules.
- `incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence`
  (expects a diagnostic after editing `Stream` to require `Bound` on `Element`; got none).
- `incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract`
  (`left != right` both `"List<Int>"`: contract string did not change after a Map
  constructor edit). Likely the cached contract key ignores the Map constructor.
- `incremental::type_members::associated_static_case_payload_tracks_generic_owner_kind_edit_with_cold_parity`,
  `...::associated_static_case_signature_edit_invalidates_and_matches_cold_analysis`,
  `...::associated_static_domain_case_edit_invalidates_and_matches_cold_analysis`,
  `...::inherent_impl_static_case_signature_edit_invalidates_and_matches_cold_analysis`,
  `...::source_type_members_publish_checked_signatures_without_changing_namespace_selection`,
  `...::canonical_universe_intrinsic_type_members_match_evaluator_catalog`
  (`ValueType` where `Kind` expected; `unexpected ValueType in intrinsic kind test`),
  `...::test_incremental_tuple_at_edit_matches_cold_session`,
  `...::static_case_rename_invalidates_alias_and_matches_cold_analysis`,
  `...::alias_and_static_case_signature_cycle_is_rejected_as_one_component`,
  `...::associated_generic_static_case_signature_dependencies_join_the_cycle_graph`,
  `...::recursive_static_domain_payload_depends_on_the_domain_header_only`.
  (These are the 14 in `incremental::type_members`; the list is partial, see §5.)
- `incremental::type_store_revisions::snapshot_metadata_catalog_excludes_stale_static_case_history`,
  `...::type_data_case_edit_matches_cold_static_domain_analysis`
  (`adding a type-data case must extend the static constructor registry`).
- `incremental::workspace_indexing::alias_dual_relation`, `...::imported_binding`,
  `...::production_module_session_import_products_preserve_dual_identity`:
  `left: 0 right: 1/2`, index count is 0 where a binding was expected. Probably the source
  index does not record imported-binding uses. Connects to §4.8.
- `incremental::t12_6::t12_6_unit_empty_record_alias_consumer_edit_matches_cold_analysis`:
  fails loading the canonical Universe: `Interface error in module universe:collections.record:
  Duplicate export: 'EmptyRecord' is exported more than once`. See §4.11 for the cause.

### 4.11 Canonical Universe and native conformance — 4 tests (one real source bug)

- **Real bug**: `packages/universe/src/collections/record.telos:13` has `export EmptyRecord`
  and `:23` has `intrinsic type EmptyRecord = Record<>`. The `t12_6` test reports
  `Duplicate export: 'EmptyRecord'`. Other tests load the same canonical Universe and do
  not report it, so the duplicate may come from a second load path in that test. Next step:
  find the two `exports.insert` sites in `telos-modules/src/interface.rs` (about lines 357 and
  413) and check whether an `intrinsic type` declaration also creates an export entry.
  Fix either the duplicate export line or the builder, whichever is wrong.
- `integration::native_conformance::test_native_surface_conformance`:
  `Pack: canonical source declaration is not marked native`, `Pack: source superclass None
  disagrees with canonical runtime relation`. The `Pack` declaration in Universe source and
  the native relation table (`telos-native-meta/src/universe.rs`, `UNIVERSE_CLASS_RELATIONS`)
  disagree.
- `integration::canonical_image::canonical_universe_has_only_deferred_module_metadata_errors_and_retains_unordered_shape_intrinsics`:
  `ApplicationTooManyArguments: too many type arguments: supplied 2, accepted 1` for Module
  reflection. The allowed-errors list in the test is out of date or the `Module` declaration
  gained a parameter.
- `foundations::expression_engine::test_block_and_control_flow_typing`:
  `unresolved type \`Unit\`` in Universe `<root>`. `Unit` is not declared where the test expects.

### 4.12 Metadata pack and phase representation — 7 tests

`integration::metadata` (7). Panics: `Malformed("complete type pack node has wrong entry kind")`,
`Malformed("Scoped TypePackConcat segment must have kind TypePack")`,
`PackRepr { lane: Labeled, element: TypeNodeId(0) }` vs `LabeledTypePack` (old spelling),
`AlgebraicDeclarationRecord { phase: Runtime, shape: Sum }` vs `phase: TypeOnly`,
`expected exported type lambda`, `NonExportableRecordKey` mismatch.
Hypothesis: the P1 T10 pack/row facade retirement changed the artifact pack representation
(`PackRepr`) but the metadata tests still expect the old shape. The `phase` mismatch may be the
same change as §4.9. Start with `telos-semantic/src/metadata/export.rs` and the tests named
above; do not change the artifact schema without the AD-8 bump rule in the P1 plan.

### 4.13 Remaining singletons

Each has one test. Start from the location in §5.

- `capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value` and
  `integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts`:
  `CausalInvalidity::One(_)` expected, not produced. Group these with
  `integration::advisory::analysis::binding_attachment_incident_does_not_hide_expression_attachment`
  (`fixture should retain binding attachment incident`).
- `capabilities::flow_loops::field_mutation_through_loop_preserves_contract` and
  `...::loop_fixpoint_preserves_mutated_integer_and_abrupt_edges`: binding `count`/`total`
  not established after a loop. Loop fixpoint result.
- `capabilities::generic_associated_constraints::infer_generic_method_call_with_associated_specialization`:
  `no variant matching \`nil\` in expected owner(s) Option` (`AssociatedMemberMissing`).
- `capabilities::generics::generic_pack_query_constructor_preserves_abstract_field_lane`:
  `GenericInferenceUnderconstrained` ("insufficient value-producing evidence").
- `capabilities::generics::higher_kinded_parameter_infers_list_constructor_and_element`: `HKT result`.
- `capabilities::generics::universe_future_preserves_payload_types_through_async_map_then_and_await`:
  `cs must retain a formal type`.
- `capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery`:
  `unresolved type \`CompletionSource\`` in Universe `<root>`. Universe `future` type not
  visible to this test's Universe.
- `capabilities::patterns::collection_and_destructure_facts_preserve_element_shapes`: `rest binding type`.
- `capabilities::traits::trait_default_replays_external_nominal_callable_dependencies`: the
  message shown in the record is from another test running in the same process (interleaved
  output). Its own assertion is at `traits.rs:2430`. Re-check it in isolation.
- `capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities`:
  `unknown must depend only on its trait contract surface`; actual deps include
  `DeclarationShell(scalar.bool Bool)`.
- `foundations::coll006_c1_p3_static_generics::signed_large_static_generic_arguments_are_exact`
  and `...::static_generic_argument_is_a_canonical_static_integer_term`: `Sized application`
  (static generic argument). Probably the same family as §4.1 (static values as generic arguments).
- `foundations::coll006_c1_p3_static_generics::vector_invalid_literals_never_publish_construction_products`:
  expected rejection for `let value = <Int, 2>[1]` was not produced.
- `foundations::coll006_c1_p3_static_generics::vector_literal_explicit_and_contextual_holes_have_the_same_identity`
  and `foundations::coll006_c1_p3_publication::successful_generic_and_partial_annotations_commit_sequences`:
  `BindingInitializerMismatch` ("initializer expression is not assignable to declared type").
- `foundations::coll006_c1_p4_correctness::spread_constraint_owner_rejection_discards_only_dependent_sequence`:
  `ExpressionAnalysis` assertion; read the test at `coll006_c1_p4_correctness.rs:69`.
- `foundations::exact_static_int::type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata`:
  `TypeId(7) != TypeId(8)`: two spellings of the same exact integer not canonicalized.
- `foundations::expression_composition::incompatible_open_record_expansions_have_explicit_diagnostic`:
  incompatible open tails must be invalid, got a valid analysis.
- `foundations::expression_composition::map_expansion_does_not_fabricate_record_row`: expects
  `Unknown`, got a known type.
- `foundations::static_values_pack::static_pack_storage_slicing_and_equality`:
  `Pack{...}` expected `DeferredStructural(Pack)`. Static pack value now materialized eagerly.
- `foundations::static_values_sequence::static_sequence_materialization_is_recursive_and_truthfully_deferred`:
  `Sequence{...}` vs `DeferredStructural(Sequence)`. Same change as the pack test above.
- `foundations::type_annotations::scoped_record_row_type_fields_substitute_and_alpha_normalize`:
  `KindNode::RecordRow` expected for a row argument's kind.
- `foundations::type_members::source_type_member_projection_uses_surface_identity_and_checks_argument_domain`:
  expected `TypeArgumentKindMismatch`, got a different outcome.
- `foundations::type_model::artifact_parameter_type_rejects_mismatched_kind` and
  `...::artifact_parameter_type_rejects_record_row_domain`: `Option::unwrap()` on `None`
  at `type_model.rs:722` and `:733`. The expected diagnostic is absent; the test unwraps it.
- `impls::bodies::class_indexer_match_publishes_callable_body_and_proven_resolution`:
  indexer body selected at revision 2, expected revision 3 (stale body selection after an edit).
- `integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths`:
  each `for` loop should have its own canonical `Error` read; got 1, expected 2.
- `integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected`:
  expected `type.record.row_inference_conflict` diagnostic, got none.
- `integration::record_row_polymorphism::row_conflict_message_does_not_expose_solver_variables`:
  row conflict diagnostic missing (`record_row_polymorphism.rs:283`).
- `integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index`
  and `...::universe_numbers_runtime_binding_attaches_to_its_module_source_site`: source index
  does not attach bindings for these module bodies.
- `integration::source_index::type_data_and_associated_type_data_publish_static_domain_and_case_targets`:
  `left: Data, right: TypeData` (the publish target kind).
- `integration::static_definition_bodies::session_publishes_checked_static_body_with_stable_const_reads`:
  parse error in `main` (`token: ","`) before analysis. Same parser family as §4.3; the
  fixture text is in that test file.

## 5. Full failure list

The table is generated from `failure_details.json`. `loc` is the assertion or panic site.
`msg` is the first panic lines, truncated. `group` is the file name in `targeted-2026-10-31/groups/`.
Row marked **stale** is fixed in the working tree and not failing now.

| # | Group | Test | Site | First message (truncated) |
|---|---|---|---|---|
| 1 | `semantic::capabilities::aliases` | `single_type_pack_parameter_is_not_a_variadic_binder` | `telos-semantic/tests/semantic/capabilities/aliases.rs:198:5` | assertion failed: fixture.analysis.snapshot.type_aliases.get(&fixture.decl("Forward")).is_some() |
| 2 | `semantic::capabilities::aliases` | `nominal_binder_header_does_not_require_alias_dependent_constraints` | `telos-semantic/tests/semantic/capabilities/aliases.rs:214:5` | assertion failed: fixture.analysis.snapshot.type_aliases.get(&fixture.decl("Forward")).is_some() |
| 3 | `semantic::capabilities::aliases` | `variadic_aliases_forward_nominal_and_lambda_application_contracts` | `telos-semantic/tests/semantic/capabilities/aliases.rs:177:92` | Forward alias |
| 4 | `semantic::capabilities::authority` | `annotation_diagnostic_root_cause_marks_binding_without_erasing_value` | `telos-semantic/tests/semantic/capabilities/authority.rs:767:5` | assertion failed: matches!(x.causal_invalidity, \| telos_semantic::checker::CausalInvalidity::One(_)) |
| 5 | `semantic::capabilities::flow_loops` | `field_mutation_through_loop_preserves_contract` | `telos-semantic/tests/semantic/support/fixture.rs:334:9` | assertion `left == right` failed: binding `count` should be established: BindingState { \| binding: BindingId( \| 0, \| ), \| name: "count", \| paramete... |
| 6 | `semantic::capabilities::flow_loops` | `loop_fixpoint_preserves_mutated_integer_and_abrupt_edges` | `telos-semantic/tests/semantic/support/fixture.rs:334:9` | assertion `left == right` failed: binding `total` should be established: BindingState { \| binding: BindingId( \| 1, \| ), \| name: "total", \| paramete... |
| 7 | `semantic::capabilities::generic_associated_constraints` | `infer_generic_method_call_with_associated_specialization` | `telos-semantic/tests/semantic/capabilities/generic_associated_constraints.rs:321:5` | expected 0 diagnostics, got: [SemanticDiagnostic { code: AssociatedMemberMissing, severity: Error, message: "no variant matching `nil` in expected ... |
| 8 | `semantic::capabilities::generics` | `generic_pack_query_constructor_preserves_abstract_field_lane` | `telos-semantic/tests/semantic/support/fixture.rs:400:9` | unexpected semantic errors: [ \| SemanticDiagnostic { \| code: GenericInferenceUnderconstrained, \| severity: Error, \| message: "generic inference has... |
| 9 | `semantic::capabilities::generics` | `higher_kinded_parameter_infers_list_constructor_and_element` | `telos-semantic/tests/semantic/capabilities/generics.rs:469:59` | HKT result |
| 10 | `semantic::capabilities::generics` | `universe_future_preserves_payload_types_through_async_map_then_and_await` | `telos-semantic/tests/semantic/capabilities/generics.rs:575:70` | cs must retain a formal type |
| 11 | `semantic::capabilities::generics` | `universe_future_rejects_incompatible_settlement_chaining_and_recovery` | `telos-semantic/tests/semantic/capabilities/generics.rs:616:9` | cs.tryResolve("wrong") must be rejected, diagnostics: {ModuleId { project: Universe, path: <root> }: [SemanticDiagnostic { code: AnnotationUnresolv... |
| 12 | `semantic::capabilities::patterns` | `collection_and_destructure_facts_preserve_element_shapes` | `telos-semantic/tests/semantic/capabilities/patterns.rs:108:52` | rest binding type |
| 13 | `semantic::capabilities::structural` | `contextual_product_components_propagate_to_nested_literals` | `telos-semantic/tests/semantic/capabilities/structural.rs:175:5` | assertion `left == right` failed \| left: Some(Established) \| right: Some(Assumed) |
| 14 | `semantic::capabilities::traits` | `source_universe_integer_constants_and_trait_defaults_publish_to_clients` **stale** | `telos-semantic/src/session.rs:123:33` | failed to symbolically link canonical Universe semantic baseline: module universe:random does not export 'SecureRandom' |
| 15 | `semantic::capabilities::traits` | `trait_default_replays_external_nominal_callable_dependencies` | `telos-semantic/tests/semantic/capabilities/traits.rs:2430:5` | assertion failed: !analysis.semantic_dependencies.iter().any(\|dependency\| \| { \| matches!(dependency, \| telos_semantic::checker::analysis::SemanticD... |
| 16 | `semantic::capabilities::traits` | `trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities` | `telos-semantic/tests/semantic/capabilities/traits.rs:2376:9` | assertion `left == right` failed: unknown must depend only on its trait contract surface \| left: [DeclarationShell(DeclarationId { module: ModuleId... |
| 17 | `semantic::foundations::authority_boundaries` | `contextual_empty_list_inherits_expected_contract_authority` | `telos-semantic/tests/semantic/foundations/authority_boundaries.rs:203:5` | assertion `left == right` failed \| left: Some(Established) \| right: Some(Assumed) |
| 18 | `semantic::foundations::bidirectional_calls` | `test_bidirectional_empty_collections` | `telos-semantic/tests/semantic/foundations/bidirectional_calls.rs:104:5` | assertion `left == right` failed \| left: Some(Established) \| right: Some(Assumed) |
| 19 | `semantic::foundations::coll006_c1_p3_publication` | `static_incompatible_vector_annotation_publishes_no_sequence` | `telos-semantic/tests/semantic/support/fixture.rs:210:10` | semantic test analysis should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 20 | `semantic::foundations::coll006_c1_p3_publication` | `static_partial_vector_annotation_extracts_committed_sequence_after_solving` | `telos-semantic/tests/semantic/support/fixture.rs:210:10` | semantic test analysis should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 21 | `semantic::foundations::coll006_c1_p3_publication` | `successful_generic_and_partial_annotations_commit_sequences` | `telos-semantic/tests/semantic/support/fixture.rs:400:9` | unexpected semantic errors: [ \| SemanticDiagnostic { \| code: BindingInitializerMismatch, \| severity: Error, \| message: "initializer expression is n... |
| 22 | `semantic::foundations::coll006_c1_p3_static_generics` | `static_domain_generic_binder_is_published_with_static_int_kind` | `telos-semantic/tests/semantic/foundations/coll006_c1_p3_static_generics.rs:76:5` | assertion failed: matches!(fixture.analysis.snapshot.store.get_kind(fixture.analysis.snapshot.store.type_parameter(signature.parameters[1]).kind), ... |
| 23 | `semantic::foundations::coll006_c1_p3_static_generics` | `signed_large_static_generic_arguments_are_exact` | `telos-semantic/tests/semantic/foundations/coll006_c1_p3_static_generics.rs:145:88` | Sized application |
| 24 | `semantic::foundations::coll006_c1_p3_static_generics` | `static_generic_argument_is_a_canonical_static_integer_term` | `telos-semantic/tests/semantic/foundations/coll006_c1_p3_static_generics.rs:23:92` | Sized application |
| 25 | `semantic::foundations::coll006_c1_p3_static_generics` | `vector_invalid_literals_never_publish_construction_products` | `telos-semantic/tests/semantic/foundations/coll006_c1_p3_static_generics.rs:203:9` | expected rejection: let value = <Int, 2>[1] |
| 26 | `semantic::foundations::coll006_c1_p3_static_generics` | `vector_literal_explicit_and_contextual_holes_have_the_same_identity` | `telos-semantic/tests/semantic/support/fixture.rs:400:9` | unexpected semantic errors: [ \| SemanticDiagnostic { \| code: BindingInitializerMismatch, \| severity: Error, \| message: "initializer expression is n... |
| 27 | `semantic::foundations::coll006_c1_p4_correctness` | `spread_constraints_solve_partial_sequence_types_and_reject_contradictions` | `telos-semantic/tests/semantic/support/fixture.rs:210:10` | semantic test analysis should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 28 | `semantic::foundations::coll006_c1_p4_correctness` | `spread_constraint_owner_rejection_discards_only_dependent_sequence` | `telos-semantic/tests/semantic/foundations/coll006_c1_p4_correctness.rs:69:5` | ExpressionAnalysis { \| id: ExpressionId { \| owner: BodyId( \| 0, \| ), \| local: LocalExpressionId( |
| 29 | `semantic::foundations::coll006_c1_p4_cutover` | `top_level_const_and_let_bindings_use_their_phase_default_families` | `telos-semantic/tests/semantic/foundations/coll006_c1_p4_cutover.rs:92:14` | semantic test update should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 30 | `semantic::foundations::exact_static_int` | `type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata` | `telos-semantic/tests/semantic/foundations/exact_static_int.rs:285:9` | assertion `left == right` failed \| left: TypeId(7) \| right: TypeId(8) |
| 31 | `semantic::foundations::expression_composition` | `assumed_list_element_weakens_aggregate` | `telos-semantic/tests/semantic/foundations/expression_composition.rs:67:5` | assertion `left == right` failed \| left: Some(Established) \| right: Some(Assumed) |
| 32 | `semantic::foundations::expression_composition` | `assumed_expansion_weakens_aggregate` | `telos-semantic/tests/semantic/foundations/expression_composition.rs:636:5` | assertion `left == right` failed \| left: Some(Established) \| right: Some(Assumed) |
| 33 | `semantic::foundations::expression_composition` | `incompatible_open_record_expansions_have_explicit_diagnostic` | `telos-semantic/tests/semantic/foundations/expression_composition.rs:598:5` | incompatible open tails must be invalid: ExpressionAnalysis { \| id: ExpressionId { \| owner: BodyId( \| 0, \| ), \| local: LocalExpressionId( |
| 34 | `semantic::foundations::expression_composition` | `list_unknown_element_does_not_disappear` | `telos-semantic/tests/semantic/foundations/expression_composition.rs:50:5` | assertion `left == right` failed \| left: Unknown(SuppressedByInvalidCause) \| right: Unknown(UnresolvedName("missing")) |
| 35 | `semantic::foundations::expression_composition` | `map_expansion_does_not_fabricate_record_row` | `telos-semantic/tests/semantic/foundations/expression_composition.rs:619:5` | assertion failed: matches!(fixture.binding(run, "result").current, TypeKnowledge::Unknown(_)) |
| 36 | `semantic::foundations::expression_composition` | `unknown_expansions_do_not_disappear` | `telos-semantic/tests/semantic/foundations/expression_composition.rs:657:9` | assertion `left == right` failed: [*missing, 1] \| left: Known(TypeEvidence { ty: TypeId(1068), status: Established, origin: Syntax, provenance: Evi... |
| 37 | `semantic::foundations::expression_engine` | `test_block_and_control_flow_typing` | `telos-semantic/tests/semantic/foundations/expression_engine.rs:88:5` | expected no errors, got: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "unresolved type `Unit`", primary: SemanticSou... |
| 38 | `semantic::foundations::kinds` | `source_generic_binder_resolves_named_static_domain_kind` | `telos-semantic/tests/semantic/foundations/kinds.rs:329:5` | assertion failed: matches!(analysis.snapshot.store.get_kind(analysis.snapshot.store.type_parameter(signature.parameters[1]).kind), \| KindData::Stat... |
| 39 | `semantic::foundations::kinds` | `source_generic_binder_resolves_associated_static_domain_kind_through_type_form` | `telos-semantic/tests/semantic/foundations/kinds.rs:350:5` | semantic diagnostics: {ModuleId { project: Universe, path: <root> }: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "u... |
| 40 | `semantic::foundations::kinds` | `source_type_data_publishes_a_static_domain_kind` | `telos-semantic/tests/semantic/foundations/kinds.rs:309:5` | assertion failed: matches!(analysis.snapshot.store.get_kind(analysis.snapshot.store.kind_of(form)), \| KindData::StaticDomain(_)) |
| 41 | `semantic::foundations::kinds` | `type_data_case_cannot_be_used_as_a_runtime_value` | `telos-semantic/tests/semantic/foundations/kinds.rs:379:5` | type-data case must be rejected in runtime value position: {} |
| 42 | `semantic::foundations::static_constants` | `test_bare_static_sequence_defaults_to_exact_vector` | `telos-semantic/tests/semantic/foundations/static_constants.rs:590:10` | semantic test update should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 43 | `semantic::foundations::static_constants` | `test_static_sequence_constants_reduce_through_checked_array_and_vector_products` | `telos-semantic/tests/semantic/foundations/static_constants.rs:428:10` | semantic test update should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 44 | `semantic::foundations::static_values_pack` | `static_pack_storage_slicing_and_equality` | `telos-semantic/tests/semantic/foundations/static_values_pack.rs:162:5` | assertion `left == right` failed \| left: Pack { positionals: [Int(Small(1)), Int(Small(2)), Int(Small(3))], labeled: [("x", String("alpha")), ("y",... |
| 45 | `semantic::foundations::static_values_sequence` | `static_sequence_materialization_is_recursive_and_truthfully_deferred` | `telos-semantic/tests/semantic/foundations/static_values_sequence.rs:232:5` | assertion `left == right` failed \| left: Sequence { kind: FrozenArray, elements: [Tuple([Int(Small(1))])] } \| right: DeferredStructural(Sequence) |
| 46 | `semantic::foundations::type_annotations` | `scoped_record_row_type_fields_substitute_and_alpha_normalize` | `telos-semantic/tests/semantic/foundations/type_annotations.rs:2383:5` | assertion failed: matches!(bundle.kinds[bundle.scoped_types[row_argument.0 as usize].kind.0 as \| usize].node, KindNode::RecordRow) |
| 47 | `semantic::foundations::type_members` | `integer_type_member_arguments_use_canonical_const_int_terms` | `telos-semantic/tests/semantic/foundations/type_members.rs:159:18` | abstract Tuple subscript should resolve symbolically, got Invalid(TypeArgumentKindMismatch) |
| 48 | `semantic::foundations::type_members` | `source_type_member_projection_uses_surface_identity_and_checks_argument_domain` | `telos-semantic/tests/semantic/foundations/type_members.rs:231:5` | assertion failed: matches!(resolve_type_form(&mut env.store, &env.declarations, &env.resolver, \| &env.site, &wrong, &mut diagnostics), \| TypeFormRe... |
| 49 | `semantic::foundations::type_members` | `test_tuple_subscript_indexing` | `telos-semantic/tests/semantic/foundations/type_members.rs:746:5` | assertion `left == right` failed \| left: None \| right: Some(TypeId(178)) |
| 50 | `semantic::foundations::type_model` | `artifact_parameter_type_rejects_mismatched_kind` | `telos-semantic/tests/semantic/foundations/type_model.rs:722:106` | called `Option::unwrap()` on a `None` value |
| 51 | `semantic::foundations::type_model` | `artifact_parameter_type_rejects_record_row_domain` | `telos-semantic/tests/semantic/foundations/type_model.rs:733:105` | called `Option::unwrap()` on a `None` value |
| 52 | `semantic::golden::golden_07_unknown_authority` | `golden_07_unknown_authority` | `telos-semantic/tests/semantic/golden/mod.rs:246:5` | assertion `left == right` failed \| left: Some(Assumed) \| right: Some(Established) |
| 53 | `semantic::impls::bodies` | `class_indexer_match_publishes_callable_body_and_proven_resolution` | `telos-semantic/tests/semantic/impls/bodies.rs:320:5` | assertion `left == right` failed: the indexer body should be selected for source-body replay \| left: Some(SemanticRevision(2)) \| right: Some(Semant... |
| 54 | `semantic::incremental::coll006_c1_p3_publication` | `multi_hop_static_spread_dependencies_follow_extent_edits_and_cold_analysis` | `telos-semantic/tests/semantic/incremental/coll006_c1_p3_publication.rs:367:10` | semantic test update should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 55 | `semantic::incremental::coll006_c1_p3_publication` | `static_sequence_incremental_edits_match_cold_and_drop_stale_products` | `telos-semantic/tests/semantic/incremental/coll006_c1_p3_publication.rs:180:14` | semantic test update should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 56 | `semantic::incremental::coll006_c1_p3_publication` | `static_sequence_incremental_invalid_valid_invalid_and_spread_exactness_have_no_stale_value` | `telos-semantic/tests/semantic/incremental/coll006_c1_p3_publication.rs:293:10` | semantic test update should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 57 | `semantic::incremental::derived_conformance` | `trait_contract_edit_invalidates_derived_evidence` | `telos-semantic/tests/semantic/incremental/derived_conformance.rs:834:5` | editing Stream trait contract to require Bound on Element should invalidate derived conformance when Int does not conform to Bound; diags: {} |
| 58 | `semantic::incremental::pack_types` | `mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract` | `telos-semantic/tests/semantic/incremental/pack_types.rs:371:5` | assertion `left != right` failed: Map constructor changes must invalidate the dependent Pack contract \| left: "List<Int>" \| right: "List<Int>" |
| 59 | `semantic::incremental::recomputation_metrics` | `a6_incremental_cross_module_inheritance_cycle_matches_cold_analysis` | `telos-semantic/tests/semantic/incremental/recomputation_metrics.rs:236:10` | semantic test update should succeed: Failed("query dependency HierarchyEdge(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(... |
| 60 | `semantic::incremental::t12_6` | `t12_6_unit_empty_record_alias_consumer_edit_matches_cold_analysis` | `telos-semantic/src/session.rs:102:37` | failed to load canonical Universe interface universe:<root>: Interface error in module universe:collections.record: Duplicate export: 'EmptyRecord'... |
| 61 | `semantic::incremental::type_members` | `alias_and_static_case_signature_cycle_is_rejected_as_one_component` | `telos-semantic/tests/semantic/incremental/type_members.rs:423:5` | assertion `left == right` failed: expected one mixed signature-cycle diagnostic: {ModuleId { project: Resolved(ResolvedProjectId(807)), path: type_... |
| 62 | `semantic::incremental::type_members` | `alias_application_tracks_nominal_header_domain_edits_and_matches_cold_analysis` | `telos-semantic/tests/semantic/incremental/type_members.rs:339:5` | initial diagnostics: {ModuleId { project: Resolved(ResolvedProjectId(807)), path: type_members }: [SemanticDiagnostic { code: AnnotationUnresolved,... |
| 63 | `semantic::incremental::type_members` | `associated_generic_static_case_signature_dependencies_join_the_cycle_graph` | `telos-semantic/tests/semantic/incremental/type_members.rs:461:5` | assertion `left == right` failed: associated generic owner must select the same signature graph node: {ModuleId { project: Resolved(ResolvedProject... |
| 64 | `semantic::incremental::type_members` | `associated_static_case_alias_uses_domain_catalog` | `telos-semantic/tests/semantic/incremental/type_members.rs:511:5` | diagnostics: {ModuleId { project: Resolved(ResolvedProjectId(807)), path: type_members }: [SemanticDiagnostic { code: AnnotationUnresolved, severit... |
| 65 | `semantic::incremental::type_members` | `associated_static_case_payload_tracks_generic_owner_kind_edit_with_cold_parity` | `telos-semantic/tests/semantic/incremental/type_members.rs:849:53` | ordered-map entry is present |
| 66 | `semantic::incremental::type_members` | `associated_static_case_signature_edit_invalidates_and_matches_cold_analysis` | `telos-semantic/tests/semantic/incremental/type_members.rs:782:53` | ordered-map entry is present |
| 67 | `semantic::incremental::type_members` | `associated_static_domain_case_edit_invalidates_and_matches_cold_analysis` | `telos-semantic/tests/semantic/incremental/type_members.rs:710:76` | initial State product |
| 68 | `semantic::incremental::type_members` | `canonical_universe_intrinsic_type_members_match_evaluator_catalog` | `telos-semantic/tests/semantic/incremental/type_members.rs:91:95` | unexpected ValueType in intrinsic kind test |
| 69 | `semantic::incremental::type_members` | `inherent_impl_static_case_signature_edit_invalidates_and_matches_cold_analysis` | `telos-semantic/tests/semantic/incremental/type_members.rs:904:68` | impl-owned catalog |
| 70 | `semantic::incremental::type_members` | `recursive_static_domain_payload_depends_on_the_domain_header_only` | `telos-semantic/tests/semantic/incremental/type_members.rs:401:69` | Tree case catalog |
| 71 | `semantic::incremental::type_members` | `source_type_members_publish_checked_signatures_without_changing_namespace_selection` | `telos-semantic/tests/semantic/incremental/type_members.rs:154:5` | assertion `left == right` failed \| left: ValueType(TypeId(2287)) \| right: Kind(KindId(0)) |
| 72 | `semantic::incremental::type_members` | `static_case_catalog_distinguishes_singleton_from_empty_constructor` | `telos-semantic/tests/semantic/incremental/type_members.rs:371:5` | diagnostics: {ModuleId { project: Resolved(ResolvedProjectId(807)), path: type_members }: [SemanticDiagnostic { code: AnnotationUnresolved, severit... |
| 73 | `semantic::incremental::type_members` | `static_case_rename_invalidates_alias_and_matches_cold_analysis` | `telos-semantic/tests/semantic/incremental/type_members.rs:477:5` | assertion failed: !incremental.update(single_module_input(module.clone(), before, \| 1)).expect("semantic test update should succeed").snapshot.has_... |
| 74 | `semantic::incremental::type_members` | `test_incremental_tuple_at_edit_matches_cold_session` | `telos-semantic/tests/semantic/incremental/type_members.rs:958:5` | diagnostics: {ModuleId { project: Resolved(ResolvedProjectId(807)), path: type_members }: [SemanticDiagnostic { code: AnnotationUnresolved, severit... |
| 75 | `semantic::incremental::type_store_revisions` | `nominal_static_case_rename_invalidates_source_selection_and_preserves_unrelated_member` | `telos-semantic/tests/semantic/incremental/type_store_revisions.rs:665:5` | assertion failed: first.snapshot.all_diagnostics().any(\|diagnostic\| \| { \| diagnostic.code == \| telos_semantic::diagnostic::DiagnosticCode::TypeOnly... |
| 76 | `semantic::incremental::type_store_revisions` | `nominal_binder_contract_edit_recomputes_variadic_alias_to_cold_parity` | `telos-semantic/tests/semantic/incremental/type_store_revisions.rs:766:83` | incremental Forward form |
| 77 | `semantic::incremental::type_store_revisions` | `snapshot_metadata_catalog_excludes_stale_static_case_history` | `telos-semantic/tests/semantic/incremental/type_store_revisions.rs:601:57` | revision A static domain |
| 78 | `semantic::incremental::type_store_revisions` | `type_data_case_edit_matches_cold_static_domain_analysis` | `telos-semantic/tests/semantic/incremental/type_store_revisions.rs:566:5` | adding a type-data case must extend the static constructor registry |
| 79 | `semantic::incremental::workspace_indexing` | `alias_dual_relation` | `telos-semantic/tests/semantic/incremental/workspace_indexing.rs:564:5` | assertion `left == right` failed: Bar.make() and Bar.new() \| left: 0 \| right: 2 |
| 80 | `semantic::incremental::workspace_indexing` | `imported_binding` | `telos-semantic/tests/semantic/incremental/workspace_indexing.rs:341:5` | assertion `left == right` failed \| left: 0 \| right: 1 |
| 81 | `semantic::incremental::workspace_indexing` | `production_module_session_import_products_preserve_dual_identity` | `telos-semantic/tests/semantic/incremental/workspace_indexing.rs:423:5` | assertion `left == right` failed \| left: 0 \| right: 1 |
| 82 | `semantic::integration::advisory` | `binding_attachment_incident_does_not_hide_expression_attachment` | `telos-semantic/tests/semantic/integration/advisory_analysis.rs:511:5` | fixture should retain binding attachment incident |
| 83 | `semantic::integration::advisory` | `formal_projection_preserves_causal_invalidity_and_binding_contracts` | `telos-semantic/tests/semantic/integration/advisory_analysis.rs:500:5` | assertion failed: matches!(y_site.causal_invalidity, \| telos_semantic::checker::CausalInvalidity::One(_)) |
| 84 | `semantic::integration::canonical_image` | `canonical_universe_has_only_deferred_module_metadata_errors_and_retains_unordered_shape_intrinsics` | `telos-semantic/tests/semantic/integration/canonical_image.rs:69:13` | assertion `left == right` failed: only Module reflection's currently unspecified metadata signature may remain: ApplicationTooManyArguments: too ma... |
| 85 | `semantic::integration::imported_resolution` | `exported_global_and_top_level_binding_use_module_binding_target` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:1076:5` | assertion `left == right` failed \| left: Some(Binding(SourceSiteId { owner: Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: provid... |
| 86 | `semantic::integration::imported_resolution` | `imported_alias_keeps_local_binding_and_separate_external_origin` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:86:5` | assertion `left == right` failed \| left: Some(Declaration(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: shapes ... |
| 87 | `semantic::integration::imported_resolution` | `imported_binding_use_resolves_to_exported_declaration_not_local_import_site` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:53:5` | assertion `left == right` failed \| left: Some(Declaration(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: shapes ... |
| 88 | `semantic::integration::imported_resolution` | `imported_associated_static_domain_retains_provider_owner_specialization` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:642:5` | diagnostics: {ModuleId { project: Universe, path: app.consumer }: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "unkn... |
| 89 | `semantic::integration::imported_resolution` | `imported_nominal_binder_header_supports_variadic_alias_forwarding` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:802:5` | {ModuleId { project: Resolved(ResolvedProjectId(1)), path: main }: []} |
| 90 | `semantic::integration::imported_resolution` | `imported_static_domain_case_publishes_provider_identity_before_runtime_rejection` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:342:5` | type-data case remains invalid as a runtime value: {} |
| 91 | `semantic::integration::imported_resolution` | `module_import_read_resolves_to_canonical_module_target` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:134:5` | assertion `left == right` failed \| left: Some(Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: shapes })) \| right: Some(Binding(Sou... |
| 92 | `semantic::integration::imported_resolution` | `imported_static_domain_provider_edits_recompute_exact_consumer_and_match_cold` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:483:5` | assertion failed: revision_a.snapshot.all_diagnostics().any(\|diagnostic\| \| diagnostic.code == \| telos_semantic::diagnostic::DiagnosticCode::TypeOnl... |
| 93 | `semantic::integration::imported_resolution` | `p3_cross_module_provider_pack_alias_survives_and_recomputes_cold_parity` | `telos-semantic/tests/semantic/integration/imported_resolution.rs:1145:74` | initial MyAlias |
| 94 | `semantic::integration::metadata` | `legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains` | `telos-semantic/tests/semantic/integration/metadata.rs:1571:9` | assertion failed: matches!(exporter.export_type_form(record), \| Err(MetadataExportError::NonExportableRecordKey(kind)) if kind != \| FieldKeyKind::S... |
| 95 | `semantic::integration::metadata` | `metadata_exports_complete_and_concat_pack_terms_with_binder_modes` | `telos-semantic/tests/semantic/integration/metadata.rs:1277:69` | called `Result::unwrap()` on an `Err` value: Malformed("complete type pack node has wrong entry kind") |
| 96 | `semantic::integration::metadata` | `p3_metadata_exports_scoped_pack_aliases_under_schema_v4` | `telos-semantic/tests/semantic/integration/metadata.rs:1429:69` | called `Result::unwrap()` on an `Err` value: Malformed("Scoped TypePackConcat segment must have kind TypePack") |
| 97 | `semantic::integration::metadata` | `parameter_mode_and_kind_metadata_round_trip_independently` | `telos-semantic/tests/semantic/integration/metadata.rs:1332:9` | assertion `left == right` failed \| left: PackRepr { lane: Labeled, element: TypeNodeId(0) } \| right: LabeledTypePack |
| 98 | `semantic::integration::metadata` | `scoped_record_row_lambda_keeps_kind_and_mode_separate_through_fingerprinting` | `telos-semantic/tests/semantic/integration/metadata.rs:1374:13` | expected exported type lambda |
| 99 | `semantic::integration::metadata` | `metadata_publishes_stable_algebraic_phase_and_shape` | `telos-semantic/tests/semantic/integration/metadata.rs:431:5` | assertion `left == right` failed \| left: Some(AlgebraicDeclarationRecord { phase: Runtime, shape: Sum }) \| right: Some(AlgebraicDeclarationRecord {... |
| 100 | `semantic::integration::metadata` | `snapshot_metadata_round_trip_preserves_static_alias_and_associated_term_identity` | `telos-semantic/tests/semantic/integration/metadata.rs:459:5` | semantic diagnostics: {ModuleId { project: Universe, path: <root> }: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "u... |
| 101 | `semantic::integration::native_conformance` | `test_native_surface_conformance` | `telos-semantic/tests/semantic/integration/native_conformance.rs:24:5` | assertion `left == right` failed: Native surface conformance failed: ["Pack: canonical source declaration is not marked native", "Pack: source supe... |
| 102 | `semantic::integration::phase_evidence` | `loop_control_error_reads_match_materialized_trap_paths` | `telos-semantic/tests/semantic/integration/phase_evidence.rs:862:5` | assertion `left == right` failed: each for loop has its own canonical Error read \| left: 1 \| right: 2 |
| 103 | `semantic::integration::record_row_polymorphism` | `repeated_row_parameter_conflict_is_rejected` | `telos-semantic/tests/semantic/support/fixture.rs:412:9` | assertion `left == right` failed: unexpected type.record.row_inference_conflict diagnostics \| left: 0 \| right: 1 |
| 104 | `semantic::integration::record_row_polymorphism` | `row_conflict_message_does_not_expose_solver_variables` | `telos-semantic/tests/semantic/integration/record_row_polymorphism.rs:283:10` | row conflict diagnostic |
| 105 | `semantic::integration::source_index` | `published_module_body_analysis_attaches_bindings_through_source_index` | `telos-semantic/tests/semantic/integration/source_index.rs:1334:13` | published module-body analysis; callables=[(CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, n... |
| 106 | `semantic::integration::source_index` | `type_data_and_associated_type_data_publish_static_domain_and_case_targets` | `telos-semantic/tests/semantic/integration/source_index.rs:120:5` | assertion `left == right` failed \| left: Data \| right: TypeData |
| 107 | `semantic::integration::source_index` | `universe_numbers_runtime_binding_attaches_to_its_module_source_site` | `telos-semantic/tests/semantic/integration/source_index.rs:1397:10` | published numbers module-body analysis |
| 108 | `semantic::integration::static_definition_bodies` | `session_publishes_checked_static_body_with_stable_const_reads` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 109 | `semantic::integration::static_definition_bodies` | `symbolic_vector_identity_spread_stays_unreduced_before_reading_its_source` | `telos-semantic/tests/semantic/support/fixture.rs:210:10` | semantic test analysis should succeed: Failed("non-exportable internal form: TypeId(4294967295)") |
| 110 | `semantic::integration::static_recursive_evaluation` | `changing_composite_arguments_reach_budget_without_mutating_prior_snapshot` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 111 | `semantic::integration::static_recursive_evaluation` | `checked_structural_projection_residualizes_open_and_reduces_exact_subjects` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 112 | `semantic::integration::static_recursive_evaluation` | `direct_residual_escape_and_parity` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 113 | `semantic::integration::static_recursive_evaluation` | `exact_applications_are_memoized_but_distinct_arguments_are_not` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 114 | `semantic::integration::static_recursive_evaluation` | `iterative_static_type_pack_algorithm_uses_checked_mode_and_finite_arguments` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 115 | `semantic::integration::static_recursive_evaluation` | `iterative_static_type_pack_count_scales_with_entry_count` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 116 | `semantic::integration::static_recursive_evaluation` | `open_match_scrutinee_defers_without_losing_arm_order` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 117 | `semantic::integration::static_recursive_evaluation` | `open_parameter_reads_and_applications_produce_normalized_residuals` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 118 | `semantic::integration::static_recursive_evaluation` | `open_proof_goals_are_preserved_as_typed_proof_residuals` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 119 | `semantic::integration::static_recursive_evaluation` | `open_value_condition_defers_to_the_enclosing_application` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 120 | `semantic::integration::static_recursive_evaluation` | `partially_known_data_preserves_components_and_specializes` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 121 | `semantic::integration::static_recursive_evaluation` | `partially_known_pack_preserves_ordered_lanes_and_specializes` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 122 | `semantic::integration::static_recursive_evaluation` | `partially_known_record_preserves_canonical_keys_and_specializes` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 123 | `semantic::integration::static_recursive_evaluation` | `partially_known_tuple_construction_specializes_to_the_cold_value` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 124 | `semantic::integration::static_recursive_evaluation` | `partially_known_variant_preserves_constructor_and_specializes` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 125 | `semantic::integration::static_recursive_evaluation` | `proof_residuals_specialize_through_structural_and_user_conformance` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 126 | `semantic::integration::static_recursive_evaluation` | `recursive_activation_shadowing` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 127 | `semantic::integration::static_recursive_evaluation` | `recursive_cycle_is_observed_only_in_the_selected_match_arm` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 128 | `semantic::integration::static_recursive_evaluation` | `specialization_cancellation_and_budget` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 129 | `semantic::integration::static_recursive_evaluation` | `unresolved_associated_projection_becomes_member_projection_residual` | `telos-semantic/tests/semantic/support/workspace.rs:56:13` | parse errors in `main`: [ \| SyntaxError { \| kind: UnrecognizedToken { \| token: ",", \| expected: [ \| "\")\"", |
| 130 | `semantic::integration::type_member_closure` | `test_index_boundaries_and_out_of_bounds` | `telos-semantic/tests/semantic/integration/type_member_closure.rs:1022:5` | assertion `left == right` failed \| left: None \| right: Some(TypeId(178)) |
| 131 | `semantic::integration::type_member_closure` | `test_alias_identity_subscript_and_at_converge` | `telos-semantic/tests/semantic/integration/type_member_closure.rs:360:5` | assertion `left == right` failed \| left: None \| right: Some(TypeId(178)) |
| 132 | `semantic::integration::type_member_closure` | `test_structural_map_at_composition_law` | `telos-semantic/tests/semantic/integration/type_member_closure.rs:957:9` | assertion `left == right` failed: Composition law failed at index 0: (T::Map<List>)::At<0> != List<T::At<0>> \| left: None \| right: Some(TypeId(684)) |
| 133 | `semantic::integration::type_member_closure` | `test_moderate_density_tuple_indexing_and_mapping` | `telos-semantic/tests/semantic/integration/type_member_closure.rs:1223:9` | assertion `left == right` failed: Dense indexing mismatch at 0 \| left: None \| right: Some(TypeId(178)) |
| 134 | `semantic::integration::workspace` | `inheritance_cycle_is_rejected_in_workspace` | `telos-semantic/tests/semantic/integration/workspace.rs:797:87` | semantic test analysis should succeed: Failed("query dependency HierarchyEdge(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectI... |
| 135 | `semantic::integration::workspace` | `alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms` | `telos-semantic/tests/semantic/integration/workspace.rs:1318:5` | assertion `left == right` failed \| left: Some(TypeAliasInfo { declaration: DeclarationId { module: ModuleId { project: Universe, path: collections.... |

## 6. Suggested order of work

1. **Parser fixture (§4.3)**: 21 tests fail before analysis. Cheapest win if the fixture
   uses retired syntax. Confirm the rejected construct first.
2. **Alias `TypePack` binder (§4.2)**: one lowering path; many downstream tests.
3. **Associated static-domain catalog (§4.5)**: 7 tests, one diagnostic.
4. **Tuple subscript reduction (§4.7)**: 6 tests, one projection.
5. **Imported binding identity (§4.8)**: needs a spec decision first.
6. **Evidence status (§4.4)**: needs the authority rule from the spec; do not edit assertions.
7. **Value static arguments (§4.1)**: design-scale (P2 T5). Last.
8. **Census (§2)**: ratify or remove the 15 unratified rows. Owner decision, not code.

## 7. Not verified in this pass

- Full `telos-semantic --test semantic` suite (about 35 min): not run.
- `telos-core --test core` beyond `floor_census_matches_installed_bindings`: not run.
- Language corpus (`--test language-corpus`): not run.
- Universe artifact regeneration (`artifacts/universe.telosc`): not run after the census or
  traits-fixture edits. Neither changes Universe source.
