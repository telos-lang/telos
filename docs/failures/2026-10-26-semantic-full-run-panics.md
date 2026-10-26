# Semantic full run: full panic text for each failure

Appendix to [2026-10-26-semantic-full-run.md](2026-10-26-semantic-full-run.md). It reproduces the complete panic block of each of the 50 failing tests, as printed by the test harness. The run file gives the grouping and short messages. This file is the raw evidence.

Command that produced the output:

```bash
cargo test -p phalcom-semantic --test semantic -- --skip ordinary_float_horner_expression_is_stack_safe_without_realization
```

Log: `sem_skip_test.log` (scratchpad). Each block is copied from that log without edits. Blocks are sorted by group. Baseline status is the partial result from [the baseline record](2026-10-26-semantic-baseline-partial.md).

### `capabilities::generics::universe_future_preserves_payload_types_through_async_map_then_and_await`

- Group: G1
- Location: `tests/semantic/capabilities/generics.rs:575:70`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
cs must retain a formal type
```

### `capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery`

- Group: G1
- Location: `tests/semantic/capabilities/generics.rs:616:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
cs.tryResolve("wrong") must be rejected, diagnostics: {ModuleId { project: Universe, path: <root> }: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "unresolved type `CompletionSource`", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 23000, end: 23016 } }, primary_range: CopyRange { start: 23000, end: 23016 }, labels: [], notes: [], helps: [], guidance: [], explanations: [], fixes: [], root_cause: Some(DiagnosticCauseId(0)) }, SemanticDiagnostic { code: IncompatibleOverride, severity: Error, message: "override `new()` is incompatible with the inherited contract from `Class`", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 810, end: 833 } }, primary_range: CopyRange { start: 810, end: 833 }, labels: [], notes: [], helps: [], guidance: [], explanations: [], fixes: [], root_cause: None }, SemanticDiagnostic { code: ArgumentMismatch, severity: Error, message: "argument at position 1 does not match expected parameter type `v`", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 23047, end: 23054 } }, primary_range: CopyRange { start: 23047, end: 23054 }, labels: [], notes: [], helps: [], guidance: [], explanations: [ExplanationRef { callable: CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, name: "InvalidFutureProbe" }), selector: Selector { base: Named("run"), kind: Method, slots: [Positional, Positional] }, side: Class }, explanation: ExplanationId(8) }, ExplanationRef { callable: CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, name: "InvalidFutureProbe" }), selector: Selector { base: Named("run"), kind: Method, slots: [Positional, Positional] }, side: Class }, explanation: ExplanationId(9) }], fixes: [], root_cause: Some(DiagnosticCauseId(0)) }, SemanticDiagnostic { code: GenericInferenceUnderconstrained, severity: Error, message: "generic inference has insufficient value-producing evidence", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 23060, end: 23086 } }, primary_range: CopyRange { start: 23060, end: 23086 }, labels: [], notes: [], helps: [], guidance: [ResolveGenericParameter { parameter: TypeParameterId(378) }], explanations: [ExplanationRef { callable: CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, name: "InvalidFutureProbe" }), selector: Selector { base: Named("run"), kind: Method, slots: [Positional, Positional] }, side: Class }, explanation: ExplanationId(19) }], fixes: [], root_cause: None }, SemanticDiagnostic { code: ArgumentMismatch, severity: Error, message: "argument at position 1 does not match expected parameter type `callback`", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 23103, end: 23122 } }, primary_range: CopyRange { start: 23103, end: 23122 }, labels: [], notes: [], helps: [], guidance: [], explanations: [ExplanationRef { callable: CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, name: "InvalidFutureProbe" }), selector: Selector { base: Named("run"), kind: Method, slots: [Positional, Positional] }, side: Class }, explanation: ExplanationId(31) }, ExplanationRef { callable: CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, name: "InvalidFutureProbe" }), selector: Selector { base: Named("run"), kind: Method, slots: [Positional, Positional] }, side: Class }, explanation: ExplanationId(32) }], fixes: [], root_cause: Some(DiagnosticCauseId(1)) }]}
```

### `capabilities::traits::source_universe_integer_constants_and_trait_defaults_publish_to_clients`

- Group: G1
- Location: `src/session.rs:123:33`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
failed to symbolically link canonical Universe semantic baseline: module universe:random does not export 'SecureRandom'
```

### `foundations::expression_engine::test_block_and_control_flow_typing`

- Group: G1
- Location: `tests/semantic/foundations/expression_engine.rs:88:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
expected no errors, got: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "unresolved type `Unit`", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 71, end: 75 } }, primary_range: CopyRange { start: 71, end: 75 }, labels: [], notes: [], helps: [], guidance: [], explanations: [], fixes: [], root_cause: Some(DiagnosticCauseId(0)) }, SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "unresolved type `Unit`", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 71, end: 75 } }, primary_range: CopyRange { start: 71, end: 75 }, labels: [], notes: [], helps: [], guidance: [], explanations: [], fixes: [], root_cause: Some(DiagnosticCauseId(1)) }]
```

### `integration::native_conformance::test_native_surface_conformance`

- Group: G1
- Location: `tests/semantic/integration/native_conformance.rs:24:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed: Native surface conformance failed: ["Pack: canonical source declaration is not marked native", "Pack: source superclass None disagrees with canonical runtime relation Some(\"Object\")", "Pack: native type-form generic arity 0 disagrees with canonical source arity 1"]
  left: ["Pack: canonical source declaration is not marked native", "Pack: source superclass None disagrees with canonical runtime relation Some(\"Object\")", "Pack: native type-form generic arity 0 disagrees with canonical source arity 1"]
 right: []
```

### `integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index`

- Group: G1
- Location: `tests/semantic/integration/source_index.rs:1330:13`
- Baseline at `cb6f3bf6b`: unreached

```text
published module-body analysis; callables=[(CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <root> }, name: "<main>" }), selector: Selector { base: Named("<main>"), kind: Getter, slots: [] }, side: Instance }, None)]
```

### `integration::source_index::universe_numbers_runtime_binding_attaches_to_its_module_source_site`

- Group: G1
- Location: `tests/semantic/integration/source_index.rs:1393:10`
- Baseline at `cb6f3bf6b`: unreached

```text
published numbers module-body analysis
```

### `capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value`

- Group: G2
- Location: `tests/semantic/capabilities/authority.rs:767:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion failed: matches!(x.causal_invalidity,
    phalcom_semantic::checker::CausalInvalidity::One(_))
```

### `capabilities::structural::contextual_product_components_propagate_to_nested_literals`

- Group: G2
- Location: `tests/semantic/capabilities/structural.rs:175:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Some(Established)
 right: Some(Assumed)
```

### `foundations::authority_boundaries::contextual_empty_list_inherits_expected_contract_authority`

- Group: G2
- Location: `tests/semantic/foundations/authority_boundaries.rs:203:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Some(Established)
 right: Some(Assumed)
```

### `foundations::bidirectional_calls::test_bidirectional_empty_collections`

- Group: G2
- Location: `tests/semantic/foundations/bidirectional_calls.rs:104:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Some(Established)
 right: Some(Assumed)
```

### `foundations::expression_composition::assumed_expansion_weakens_aggregate`

- Group: G2
- Location: `tests/semantic/foundations/expression_composition.rs:636:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Some(Established)
 right: Some(Assumed)
```

### `foundations::expression_composition::assumed_list_element_weakens_aggregate`

- Group: G2
- Location: `tests/semantic/foundations/expression_composition.rs:67:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Some(Established)
 right: Some(Assumed)
```

### `foundations::expression_composition::list_unknown_element_does_not_disappear`

- Group: G2
- Location: `tests/semantic/foundations/expression_composition.rs:50:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Unknown(SuppressedByInvalidCause)
 right: Unknown(UnresolvedName("missing"))
```

### `foundations::expression_composition::map_expansion_does_not_fabricate_record_row`

- Group: G2
- Location: `tests/semantic/foundations/expression_composition.rs:619:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion failed: matches!(fixture.binding(run, "result").current, TypeKnowledge::Unknown(_))
```

### `foundations::expression_composition::unknown_expansions_do_not_disappear`

- Group: G2
- Location: `tests/semantic/foundations/expression_composition.rs:657:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: [*missing, 1]
  left: Known(TypeEvidence { ty: TypeId(1040), status: Established, origin: Syntax, provenance: EvidenceSet { ranges: [CopyRange { start: 60, end: 73 }], descriptions: [] } })
 right: Unknown(UnresolvedName("missing"))
```

### `golden::golden_07_unknown_authority`

- Group: G2
- Location: `tests/semantic/golden/mod.rs:246:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Some(Assumed)
 right: Some(Established)
```

### `integration::advisory::analysis::binding_attachment_incident_does_not_hide_expression_attachment`

- Group: G2
- Location: `tests/semantic/integration/advisory_analysis.rs:241:5`
- Baseline at `cb6f3bf6b`: unreached

```text
fixture should retain binding attachment incident
```

### `integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts`

- Group: G2
- Location: `tests/semantic/integration/advisory_analysis.rs:230:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion failed: matches!(y_site.causal_invalidity,
    phalcom_semantic::checker::CausalInvalidity::One(_))
```

### `adts::data_declarations::class_cannot_inherit_from_data_incremental`

- Group: G3
- Location: `tests/semantic/adts/data_declarations.rs:1373:60`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
diagnostics expected in update 2
```

### `adts::existentials::structural_wrapper_cannot_hide_local_existential_escape`

- Group: G3
- Location: `tests/semantic/support/fixture.rs:412:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: unexpected type.existential.escape diagnostics
  left: 0
 right: 1
```

### `advanced::integration_matrix::test_matrix_1_record_row_subtyping_and_unification`

- Group: G3
- Location: `tests/semantic/advanced/integration_matrix.rs:61:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
Record width subtyping must succeed for read-only fields
```

### `capabilities::flow_branches::bare_generic_type_tests_preserve_applied_facts_through_branch_and_loop_joins`

- Group: G3
- Location: `tests/semantic/support/fixture.rs:400:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
unexpected semantic errors: [
    SemanticDiagnostic {
        code: TypeMismatch,
        severity: Error,
        message: "expression does not match expected type",
        primary: SemanticSourceSpan {
            module: ModuleId {
                project: Universe,
                path: <root>,
            },
            range: CopyRange {
                start: 310,
                end: 342,
            },
        },
        primary_range: CopyRange {
            start: 310,
            end: 342,
        },
        labels: [],
        notes: [],
        helps: [],
        guidance: [],
        explanations: [
            ExplanationRef {
                callable: CallableId {
                    owner: Declaration(
                        DeclarationId {
                            module: ModuleId {
                                project: Universe,
                                path: <root>,
                            },
                            name: "Probe",
                        },
                    ),
                    selector: Selector {
                        base: Named(
                            "check",
                        ),
                        kind: Method,
                        slots: [
                            Positional,
                            Positional,
                        ],
                    },
                    side: Class,
                },
                explanation: ExplanationId(
                    83,
                ),
            },
        ],
        fixes: [],
        root_cause: Some(
            DiagnosticCauseId(
                0,
            ),
        ),
    },
]
```

### `capabilities::generic_associated_constraints::infer_generic_method_call_with_associated_specialization`

- Group: G3
- Location: `tests/semantic/capabilities/generic_associated_constraints.rs:321:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
expected 0 diagnostics, got: [SemanticDiagnostic { code: AssociatedMemberMissing, severity: Error, message: "no variant matching `nil` in expected owner(s) Option; check the case name, arguments and labels", primary: SemanticSourceSpan { module: ModuleId { project: Universe, path: <root> }, range: CopyRange { start: 229, end: 232 } }, primary_range: CopyRange { start: 229, end: 232 }, labels: [], notes: [], helps: [], guidance: [], explanations: [], fixes: [], root_cause: Some(DiagnosticCauseId(0)) }]
```

### `capabilities::generics::generic_pack_query_constructor_preserves_abstract_field_lane`

- Group: G3
- Location: `tests/semantic/support/fixture.rs:400:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
unexpected semantic errors: [
    SemanticDiagnostic {
        code: GenericInferenceUnderconstrained,
        severity: Error,
        message: "generic inference has insufficient value-producing evidence",
        primary: SemanticSourceSpan {
            module: ModuleId {
                project: Universe,
                path: <root>,
            },
            range: CopyRange {
                start: 125,
                end: 151,
            },
        },
        primary_range: CopyRange {
            start: 125,
            end: 151,
        },
        labels: [],
        notes: [],
        helps: [],
        guidance: [
            ResolveGenericParameter {
                parameter: TypeParameterId(
                    369,
                ),
            },
        ],
        explanations: [
            ExplanationRef {
                callable: CallableId {
                    owner: Declaration(
                        DeclarationId {
                            module: ModuleId {
                                project: Universe,
                                path: <root>,
                            },
                            name: "PackQuery",
                        },
                    ),
                    selector: Selector {
                        base: Named(
                            "of",
                        ),
                        kind: Method,
                        slots: [],
                    },
                    side: Class,
                },
                explanation: ExplanationId(
                    4,
                ),
            },
        ],
        fixes: [],
        root_cause: None,
    },
    SemanticDiagnostic {
        code: GenericInferenceConflict,
        severity: Error,
        message: "generic argument constraints conflict",
        primary: SemanticSourceSpan {
            module: ModuleId {
                project: Universe,
                path: <root>,
            },
            range: CopyRange {
                start: 144,
                end: 149,
            },
        },
        primary_range: CopyRange {
            start: 144,
            end: 149,
        },
        labels: [],
        notes: [],
        helps: [],
        guidance: [],
        explanations: [
            ExplanationRef {
                callable: CallableId {
                    owner: Declaration(
                        DeclarationId {
                            module: ModuleId {
                                project: Universe,
                                path: <root>,
                            },
                            name: "PackQuery",
                        },
                    ),
                    selector: Selector {
                        base: Named(
                            "of",
                        ),
                        kind: Method,
                        slots: [],
                    },
                    side: Class,
                },
                explanation: ExplanationId(
                    5,
                ),
            },
        ],
        fixes: [],
        root_cause: Some(
            DiagnosticCauseId(
                0,
            ),
        ),
    },
]
```

### `foundations::expression_composition::incompatible_open_record_expansions_have_explicit_diagnostic`

- Group: G3
- Location: `tests/semantic/foundations/expression_composition.rs:598:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
incompatible open tails must be invalid: ExpressionAnalysis {
    id: ExpressionId {
        owner: BodyId(
            0,
        ),
        local: LocalExpressionId(
            0,
        ),
    },
    range: CopyRange {
        start: 135,
        end: 154,
    },
    knowledge: Unknown(
        UnresolvedName(
            "S",
        ),
    ),
    callable: None,
    call_specialization: None,
    conditional_dispatch: None,
    conditional_capability: None,
    trait_dispatch: None,
    trait_dispatch_candidates: None,
    contextual_realization: None,
    denotation: None,
    status: Ready,
    causal_invalidity: Clean,
    explanation: Some(
        ExplanationId(
            2,
        ),
    ),
    call: None,
    binding_read_safety: None,
    binding_read: None,
    binding_write: None,
}
```

### `integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains`

- Group: G3
- Location: `tests/semantic/integration/metadata.rs:1571:9`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion failed: matches!(exporter.export_type_form(record),
    Err(MetadataExportError::NonExportableRecordKey(kind)) if kind !=
    FieldKeyKind::Symbol)
```

### `integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected`

- Group: G3
- Location: `tests/semantic/support/fixture.rs:412:9`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed: unexpected type.record.row_inference_conflict diagnostics
  left: 0
 right: 1
```

### `integration::record_row_polymorphism::row_conflict_message_does_not_expose_solver_variables`

- Group: G3
- Location: `tests/semantic/integration/record_row_polymorphism.rs:283:10`
- Baseline at `cb6f3bf6b`: unreached

```text
row conflict diagnostic
```

### `capabilities::flow_loops::field_mutation_through_loop_preserves_contract`

- Group: G4
- Location: `tests/semantic/support/fixture.rs:334:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: binding `count` should be established: BindingState {
    binding: BindingId(
        0,
    ),
    name: "count",
    parameter: None,
    range: CopyRange {
        start: 71,
        end: 76,
    },
    contract: Some(
        BindingContract {
            ty: TypeId(
                540,
            ),
            origin: InferredInitializer,
            source: Some(
                CopyRange {
                    start: 79,
                    end: 80,
                },
            ),
        },
    ),
    current: Known(
        TypeEvidence {
            ty: TypeId(
                540,
            ),
            status: Assumed,
            origin: Flow,
            provenance: EvidenceSet {
                ranges: [],
                descriptions: [],
            },
        },
    ),
    denotation: None,
    consistency: Assumed {
        basis: MissingValueEvidence(
            NoTypeEvidence,
        ),
    },
    causal_invalidity: Clean,
    mutable: true,
    initialization: DefinitelyInitialized,
    version: 6,
    explanation: None,
}
  left: Some(Assumed)
 right: Some(Established)
```

### `capabilities::flow_loops::loop_fixpoint_preserves_mutated_integer_and_abrupt_edges`

- Group: G4
- Location: `tests/semantic/support/fixture.rs:334:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: binding `total` should be established: BindingState {
    binding: BindingId(
        1,
    ),
    name: "total",
    parameter: None,
    range: CopyRange {
        start: 65,
        end: 70,
    },
    contract: Some(
        BindingContract {
            ty: TypeId(
                540,
            ),
            origin: InferredInitializer,
            source: Some(
                CopyRange {
                    start: 73,
                    end: 74,
                },
            ),
        },
    ),
    current: Known(
        TypeEvidence {
            ty: TypeId(
                540,
            ),
            status: Assumed,
            origin: Flow,
            provenance: EvidenceSet {
                ranges: [
                    CopyRange {
                        start: 267,
                        end: 279,
                    },
                ],
                descriptions: [],
            },
        },
    ),
    denotation: None,
    consistency: Assumed {
        basis: DerivedEvidence(
            Flow,
        ),
    },
    causal_invalidity: Clean,
    mutable: true,
    initialization: DefinitelyInitialized,
    version: 11,
    explanation: None,
}
  left: Some(Assumed)
 right: Some(Established)
```

### `integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths`

- Group: G4
- Location: `tests/semantic/integration/phase_evidence.rs:869:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed: each for loop has its own canonical Error read
  left: 1
 right: 2
```

### `integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control`

- Group: G4
- Location: `tests/semantic/integration/static_definition_bodies.rs:876:13`
- Baseline at `cb6f3bf6b`: unreached

```text
WhileShort should reduce, got Invalid(AmbiguousExpressionSite { start: 1077, end: 1083 })
```

### `capabilities::generics::higher_kinded_parameter_infers_list_constructor_and_element`

- Group: G5
- Location: `tests/semantic/capabilities/generics.rs:469:59`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
HKT result
```

### `capabilities::patterns::collection_and_destructure_facts_preserve_element_shapes`

- Group: G5
- Location: `tests/semantic/capabilities/patterns.rs:108:52`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
rest binding type
```

### `foundations::static_values_pack::static_pack_storage_slicing_and_equality`

- Group: G5
- Location: `tests/semantic/foundations/static_values_pack.rs:162:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Pack { positionals: [Int(Small(1)), Int(Small(2)), Int(Small(3))], labeled: [("x", String("alpha")), ("y", String("beta"))] }
 right: DeferredStructural(Pack)
```

### `foundations::static_values_sequence::static_sequence_materialization_is_recursive_and_truthfully_deferred`

- Group: G5
- Location: `tests/semantic/foundations/static_values_sequence.rs:232:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: Sequence { kind: FrozenArray, elements: [Tuple([Int(Small(1))])] }
 right: DeferredStructural(Sequence)
```

### `incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract`

- Group: G5
- Location: `tests/semantic/incremental/pack_types.rs:359:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left != right` failed: Map constructor changes must invalidate the dependent Pack contract
  left: "List<Int>"
 right: "List<Int>"
```

### `capabilities::traits::trait_default_replays_external_nominal_callable_dependencies`

- Group: G6
- Location: `tests/semantic/capabilities/traits.rs:2430:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion failed: !analysis.semantic_dependencies.iter().any(|dependency|
            {
                matches!(dependency,
                    phalcom_semantic::checker::analysis::SemanticDependency::DeclarationShell(declaration)
                    if declaration.module.project ==
                    phalcom_modules::ProjectIdentity::Universe)
            })
```

### `capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities`

- Group: G6
- Location: `tests/semantic/capabilities/traits.rs:2376:9`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: unknown must depend only on its trait contract surface
  left: [DeclarationShell(DeclarationId { module: ModuleId { project: Universe, path: scalar.bool }, name: "Bool" }), TraitSurface(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: main }, name: "Restricted" })]
 right: [TraitSurface(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: main }, name: "Restricted" })]
```

### `impls::bodies::class_indexer_match_publishes_callable_body_and_proven_resolution`

- Group: G6
- Location: `tests/semantic/impls/bodies.rs:320:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: the indexer body should be selected for source-body replay
  left: Some(SemanticRevision(2))
 right: Some(SemanticRevision(3))
```

### `incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence`

- Group: G6
- Location: `tests/semantic/incremental/derived_conformance.rs:834:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
editing Stream trait contract to require Bound on Element should invalidate derived conformance when Int does not conform to Bound; diags: {}
```

### `incremental::workspace_indexing::alias_dual_relation`

- Group: G7
- Location: `tests/semantic/incremental/workspace_indexing.rs:564:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed: Bar.make() and Bar.new()
  left: 0
 right: 2
```

### `incremental::workspace_indexing::imported_binding`

- Group: G7
- Location: `tests/semantic/incremental/workspace_indexing.rs:341:5`
- Baseline at `cb6f3bf6b`: pre-existing (fails at `cb6f3bf6b`, partial run)

```text
assertion `left == right` failed
  left: 0
 right: 1
```

### `incremental::workspace_indexing::production_module_session_import_products_preserve_dual_identity`

- Group: G7
- Location: `tests/semantic/incremental/workspace_indexing.rs:423:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed
  left: 0
 right: 1
```

### `integration::imported_resolution::exported_global_and_top_level_binding_use_module_binding_target`

- Group: G7
- Location: `tests/semantic/integration/imported_resolution.rs:1076:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed
  left: Some(Binding(SourceSiteId { owner: Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: provider }), local: SourceSiteLocalId(1) }))
 right: Some(ModuleBinding(SymbolId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: provider }, name: "version" }))
```

### `integration::imported_resolution::imported_alias_keeps_local_binding_and_separate_external_origin`

- Group: G7
- Location: `tests/semantic/integration/imported_resolution.rs:86:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed
  left: Some(Declaration(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: shapes }, name: "Circle" }))
 right: Some(Binding(SourceSiteId { owner: Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: main }), local: SourceSiteLocalId(0) }))
```

### `integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site`

- Group: G7
- Location: `tests/semantic/integration/imported_resolution.rs:53:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed
  left: Some(Declaration(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(1)), path: shapes }, name: "Circle" }))
 right: Some(Binding(SourceSiteId { owner: Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: main }), local: SourceSiteLocalId(0) }))
```

### `integration::imported_resolution::module_import_read_resolves_to_canonical_module_target`

- Group: G7
- Location: `tests/semantic/integration/imported_resolution.rs:134:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed
  left: Some(Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: shapes }))
 right: Some(Binding(SourceSiteId { owner: Module(ModuleId { project: Resolved(ResolvedProjectId(1)), path: main }), local: SourceSiteLocalId(0) }))
```

### `integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms`

- Group: G7
- Location: `tests/semantic/integration/workspace.rs:1318:5`
- Baseline at `cb6f3bf6b`: unreached

```text
assertion `left == right` failed
  left: Some(TypeAliasInfo { declaration: DeclarationId { module: ModuleId { project: Universe, path: collections.interval }, name: "LowerBound" }, kind: KindId(5), kind_shape: "(Type) -> Type", generic_signature: Some(GenericSignature { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: collections.interval }, name: "LowerBound" }), parameters: [TypeParameterId(369)], parameter_kinds: [KindId(0)], parameter_kind_shapes: ["Type"], parameter_variances: [Invariant], parameter_modes: [Single], constraint_shapes: [], constraints: [] }), form: TypeId(2248), structural_form: "[TypeLambda]", dependencies: [], source: SemanticSourceSpan { module: ModuleId { project: Universe, path: collections.interval }, range: CopyRange { start: 21261, end: 21290 } } })
 right: Some(TypeAliasInfo { declaration: DeclarationId { module: ModuleId { project: Universe, path: collections.interval }, name: "LowerBound" }, kind: KindId(5), kind_shape: "(Type) -> Type", generic_signature: Some(GenericSignature { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: collections.interval }, name: "LowerBound" }), parameters: [TypeParameterId(369)], parameter_kinds: [KindId(0)], parameter_kind_shapes: ["Type"], parameter_variances: [Invariant], parameter_modes: [Single], constraint_shapes: [], constraints: [] }), form: TypeId(2340), structural_form: "[TypeLambda]", dependencies: [], source: SemanticSourceSpan { module: ModuleId { project: Universe, path: collections.interval }, range: CopyRange { start: 21261, end: 21290 } } })
```
