use telos_compiler_artifact::module_world::SpanV1;
use telos_compiler_artifact::semantic::aggregates::{StructuralPrimaryContractsV1, VisibilityV1};
use telos_compiler_artifact::semantic::static_value::StaticValueGraphV1;
use telos_compiler_artifact::semantic::type_store::TypeGraphV1;
use telos_compiler_artifact::semantic::world::StaticCallContractV1;
use telos_compiler_artifact::semantic::world::{
    CallableAnalysisRecordV1, CallableAnalysisRecordV2, CallableAnalysisSourceOwnerV1, CallableAnalysisStatusV1, CallableBindingAuthorityV1,
    CallableBindingConsistencyV1, CallableBindingRowV1, CallableCallSpecializationV1, CallableCausalInvalidityV1, CallableConformanceEvidenceNodeV1,
    CallableExactConformanceEvidenceV1, CallableExpressionRowV1, CallableFlowEdgeKindV1, CallableFlowEdgeV1, CallableFlowGraphV1, CallableFlowNodeKindV1,
    CallableFlowNodeV1, CallableFlowStateSummaryV1, CallableGenericCallConformanceBindingV1, CallableGenericCallConformanceSourceV1,
    CallableGenericConformanceProofRefV1, CallableInitializationStateV1, CallableSignatureRecordV1, CallableTypeEnvironmentV1, ConstructorSuperInitializerV1,
    EvidenceOriginV1, EvidenceSetV1, EvidenceStatusV1, GenericConformanceKeyV1, ModuleExecutionAuthorityV1, ModuleStaticBindingIndexV1,
    ModuleStaticBindingPhaseV1, ModuleStaticBindingRecordV1, ModuleStaticBindingVisibleNameV1, ReturnContractValidationV1, SemanticWorldV3, SemanticWorldV4,
    StaticConstantSymbolV1, TypeKnowledgeV1,
};
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableImplRef, StableModuleRef, StableProjectRef,
};

fn callable() -> StableCallableRef {
    StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: vec!["test".into()].into_boxed_slice(),
            },
            path: vec!["Owner".into()].into_boxed_slice(),
        }),
        side: StableDispatchSide::Instance,
        selector: "method".into(),
    }
}

fn owner_ref() -> StableDeclarationRef {
    StableDeclarationRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: vec!["test".into()].into_boxed_slice(),
        },
        path: vec!["Owner".into()].into_boxed_slice(),
    }
}

fn expression_row(ordinal: u32) -> CallableExpressionRowV1 {
    CallableExpressionRowV1 {
        ordinal,
        range: SpanV1 { start: 0, end: 0 },
        knowledge: TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        causal_invalidity: CallableCausalInvalidityV1::Clean,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: None,
        call_specialization: None,
    }
}

fn generic_conformance_key() -> GenericConformanceKeyV1 {
    GenericConformanceKeyV1 {
        subject: telos_compiler_artifact::semantic::aggregates::TypeTermV1::Canonical {
            ty: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
        },
        trait_ref: telos_compiler_artifact::semantic::aggregates::TraitRefV1 {
            declaration: owner_ref(),
            arguments: vec![telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0)],
        },
    }
}

fn callable_proof_world() -> SemanticWorldV3 {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, KindV1};
    use telos_compiler_artifact::semantic::world::*;
    let mut world = world(CallableAnalysisStatusV1::Complete);
    world.type_graph.kinds.push(KindV1::Type);
    let record = &mut world.callable_analyses[0];
    record.local_proof_graph = Some(CallableProofGraphV1 {
        owner: record.callable.clone(),
        scopes: vec![
            CallableProofScopeV1 { parent: None },
            CallableProofScopeV1 { parent: Some(0) },
            CallableProofScopeV1 { parent: Some(0) },
        ],
        rigids: (0..3)
            .map(|scope| CallableRigidV1 {
                scope,
                kind: ArtifactKindId(0),
                origin: CallableRigidOriginV1::Synthetic,
            })
            .collect(),
    });
    record.pattern_site_resolutions.push(CallablePatternSiteResolutionV1 {
        ordinal: 0,
        kind: CallablePatternSiteKindV1::IfLet,
        range: SpanV1 { start: 1, end: 2 },
        subject: TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        pattern: CallablePatternV1::Binding {
            binding: 0,
            name: "shared".into(),
            knowledge: TypeKnowledgeV1::Unknown {
                reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
            },
        },
        bindings: vec![CallablePatternBindingV1 {
            binding: 0,
            name: "shared".into(),
            knowledge: TypeKnowledgeV1::Unknown {
                reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
            },
            local_type: Some(CallableLocalTypeV1::Rigid { rigid: 1 }),
            source: SpanV1 { start: 1, end: 2 },
        }],
        usefulness: CallablePatternUsefulnessV1::Useful,
        checked_dynamic_boundary: telos_compiler_artifact::semantic::world::CallableDynamicBoundaryFlagV1(false),
    });
    world
}

#[test]
fn callable_proof_graph_validates_owner_closure_acyclicity_and_limits() {
    use telos_compiler_artifact::semantic::world::*;
    let source = callable_proof_world();
    source.validate(&Default::default()).unwrap();
    assert_eq!(source.encode().unwrap(), source.clone().encode().unwrap());
    let reject = |mutant: SemanticWorldV3| assert!(mutant.validate(&Default::default()).is_err());
    let mut wrong_owner = source.clone();
    wrong_owner.callable_analyses[0].local_proof_graph.as_mut().unwrap().owner.selector = "another".into();
    reject(wrong_owner);
    let mut cyclic = source.clone();
    cyclic.callable_analyses[0].local_proof_graph.as_mut().unwrap().scopes[0].parent = Some(1);
    reject(cyclic);
    let mut missing_scope = source.clone();
    missing_scope.callable_analyses[0].local_proof_graph.as_mut().unwrap().rigids[0].scope = 99;
    reject(missing_scope);
    let mut missing_rigid = source.clone();
    missing_rigid.callable_analyses[0].pattern_site_resolutions[0].bindings[0].local_type = Some(CallableLocalTypeV1::Rigid { rigid: 99 });
    reject(missing_rigid);
    let mut missing_kind = source.clone();
    missing_kind.type_graph.kinds.clear();
    reject(missing_kind);
    let mut missing_graph = source.clone();
    missing_graph.callable_analyses[0].local_proof_graph = None;
    reject(missing_graph);
    let mut missing_binding = source.clone();
    missing_binding.callable_analyses[0].pattern_site_resolutions[0].bindings[0].binding = 99;
    reject(missing_binding);
    let mut too_deep = source.clone();
    let term = &mut too_deep.callable_analyses[0].pattern_site_resolutions[0].bindings[0].local_type;
    *term = Some(CallableLocalTypeV1::Union {
        members: vec![term.take().unwrap()],
    });
    let limits = telos_compiler_artifact::ValidationLimits {
        max_recursion_depth: 0,
        ..Default::default()
    };
    assert!(too_deep.validate(&limits).is_err());
}

#[test]
fn callable_proof_case_terms_obey_scope_visibility_and_distinguish_independent_openings() {
    use telos_compiler_artifact::semantic::type_store::ArtifactTypeId;
    use telos_compiler_artifact::semantic::world::*;
    let mut world = callable_proof_world();
    let record = &mut world.callable_analyses[0];
    let variant = telos_type_meta::identity::StableVariantRef {
        owner: owner_ref(),
        selector: "Some(_)".into(),
    };
    let proof = CallableBranchProofV1 {
        bindings: vec![],
        equalities: vec![],
        local_bindings: vec![],
        local_equalities: vec![],
    };
    record.pattern_site_resolutions[0].pattern = CallablePatternV1::Variant {
        owner: Some(owner_ref()),
        family: None,
        owner_candidates: vec![],
        selector: CallableVariantSelectorV1::WholeFamily,
        candidates: vec![CallableVariantCandidateV1 {
            variant: variant.clone(),
            exact_case: ArtifactTypeId(0),
            fields: vec![],
            proof,
            case_instantiation: Some(CallableCaseInstantiationV1 {
                variant,
                scope: 1,
                local_rigids: vec![],
                payload_types: vec![CallableLocalTypeV1::Rigid { rigid: 0 }],
                result_type: CallableLocalTypeV1::Rigid { rigid: 1 },
                constraints: vec![],
            }),
        }],
        blocked: None,
    };
    // This discriminator concerns local closure; the full-world checker separately
    // requires canonical variant/type authorities, absent from this small fixture.
    record.validate_proof_graph(&Default::default()).unwrap();
    let CallablePatternV1::Variant { candidates, .. } = &mut record.pattern_site_resolutions[0].pattern else {
        unreachable!()
    };
    candidates[0].case_instantiation.as_mut().unwrap().payload_types[0] = CallableLocalTypeV1::Rigid { rigid: 2 };
    assert!(
        record.validate_proof_graph(&Default::default()).is_err(),
        "a sibling opening is not an ancestor-visible rigid"
    );
}

#[test]
fn callable_resolution_family_applications_validate_local_closure_and_nested_limits() {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        CallableFamilyApplicationCandidateV1, CallableFamilyApplicationKindV1, CallableFamilyApplicationSelectionV1, CallableFamilyApplicationV1,
        FamilyOperationShapeV1, InvocationTargetV1, SelectorKindV1, SelectorSlotV1,
    };

    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner_ref() },
    }];
    let operation = FamilyOperationShapeV1 {
        kind: SelectorKindV1::Method,
        slots: vec![SelectorSlotV1::Positional],
    };
    image.callable_analyses[0].expressions = vec![expression_row(0), expression_row(1)];
    image.callable_analyses[0].family_applications = vec![
        CallableFamilyApplicationV1 {
            expression: 0,
            family_type: ArtifactTypeId(0),
            kind: CallableFamilyApplicationKindV1::Associated,
            selection: CallableFamilyApplicationSelectionV1::Static {
                operation: operation.clone(),
                target: None,
                callable_type: ArtifactTypeId(0),
                result_type: ArtifactTypeId(0),
            },
        },
        CallableFamilyApplicationV1 {
            expression: 1,
            family_type: ArtifactTypeId(0),
            kind: CallableFamilyApplicationKindV1::Behavioral,
            selection: CallableFamilyApplicationSelectionV1::Dynamic {
                candidates: vec![CallableFamilyApplicationCandidateV1 {
                    operation,
                    target: None,
                    callable_type: ArtifactTypeId(0),
                }],
                result_type: None,
            },
        },
    ];
    image
        .validate(&Default::default())
        .expect("both checked family-application representations are valid");
    image.encode().expect("family application payload encodes");

    let mut dangling = image.clone();
    dangling.callable_analyses[0].family_applications[1].expression = 2;
    assert!(dangling.validate(&Default::default()).unwrap_err().to_string().contains("absent expression"));
    let mut duplicate = image.clone();
    duplicate.callable_analyses[0].family_applications[1].expression = 0;
    assert!(duplicate.validate(&Default::default()).unwrap_err().to_string().contains("not sorted"));
    let mut absent_type = image.clone();
    absent_type.callable_analyses[0].family_applications[0].family_type = ArtifactTypeId(1);
    assert!(absent_type.validate(&Default::default()).is_err());
    let mut absent_target = image.clone();
    let CallableFamilyApplicationSelectionV1::Static { target, .. } = &mut absent_target.callable_analyses[0].family_applications[0].selection else {
        unreachable!()
    };
    *target = Some(InvocationTargetV1::Behavioral { callable: callable() });
    assert!(
        absent_target.validate(&Default::default()).is_err(),
        "a target must have primary callable authority"
    );
    let mut invalid_shape = image.clone();
    let CallableFamilyApplicationSelectionV1::Dynamic { candidates, .. } = &mut invalid_shape.callable_analyses[0].family_applications[1].selection else {
        unreachable!()
    };
    candidates[0].operation.kind = SelectorKindV1::Getter;
    assert!(invalid_shape.validate(&Default::default()).is_err(), "getters cannot carry method slots");
    let limits = telos_compiler_artifact::ValidationLimits {
        max_semantic_entries_per_family: 6,
        ..Default::default()
    };
    assert!(image.validate(&limits).unwrap_err().to_string().contains("nested row budget"));
}

#[test]
fn callable_resolution_known_invalid_expansions_validate_local_closure() {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::CallableKnownInvalidPositionalExpansionV1;

    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner_ref() },
    }];
    image.callable_analyses[0].expressions = vec![expression_row(0), expression_row(1)];
    image.callable_analyses[0].known_invalid_positional_expansions = vec![
        CallableKnownInvalidPositionalExpansionV1 {
            expression: 0,
            source_range: SpanV1 { start: 2, end: 4 },
            source_type: ArtifactTypeId(0),
        },
        CallableKnownInvalidPositionalExpansionV1 {
            expression: 1,
            source_range: SpanV1 { start: 4, end: 6 },
            source_type: ArtifactTypeId(0),
        },
    ];
    image
        .validate(&Default::default())
        .expect("known-invalid facts are retained rather than dropped");
    let mut dangling = image.clone();
    dangling.callable_analyses[0].known_invalid_positional_expansions[1].expression = 2;
    assert!(dangling.validate(&Default::default()).unwrap_err().to_string().contains("absent expression"));
    let mut duplicate = image.clone();
    duplicate.callable_analyses[0].known_invalid_positional_expansions[1].expression = 0;
    assert!(duplicate.validate(&Default::default()).unwrap_err().to_string().contains("not sorted"));
    let mut inverted = image.clone();
    inverted.callable_analyses[0].known_invalid_positional_expansions[0].source_range.start = 5;
    assert!(inverted.validate(&Default::default()).unwrap_err().to_string().contains("range is inverted"));
    image.callable_analyses[0].known_invalid_positional_expansions[0].source_type = ArtifactTypeId(1);
    assert!(image.validate(&Default::default()).is_err());
}

#[test]
fn callable_resolution_positional_expansions_require_owner_local_evidence() {
    use telos_compiler_artifact::semantic::aggregates::{DeclaredTypeBasisV1, DeclaredTypeFactV1, DeclaredTypeStateV1, UnknownReasonV1};
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        CallableCompilerDerivedConformanceEvidenceV1, CallableCompilerDerivedConformanceKindV1, CallableForIterationRequirementV1,
        CallableOrderedProductFormV1, CallablePositionalExpansionV1, CallableRequirementIdentityV1, CallableSignatureRecordV1,
        CallableStructuralClassificationV1, EffectSpecV1, ImplementationKindV1, NativeLifecycleSpecV1, RaisesSpecV1, ReturnFlowV1,
    };

    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner_ref() },
    }];
    let signature = CallableSignatureRecordV1 {
        static_call_contract: StaticCallContractV1::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
        callable: callable(),
        owner: owner_ref(),
        side: 0,
        selector: callable().selector,
        generics: None,
        parameters: vec![],
        declared_return: DeclaredTypeFactV1 {
            state: DeclaredTypeStateV1::Unknown {
                reason: UnknownReasonV1::NoTypeEvidence,
            },
            basis: DeclaredTypeBasisV1::Unspecified,
        },
        return_validation: ReturnContractValidationV1::NotApplicable,
        inferred_return: None,
        source: None,
        implementation: ImplementationKindV1::Telos,
        native_id: None,
        effects: EffectSpecV1::Unknown,
        raises: RaisesSpecV1::Unknown,
        flow: ReturnFlowV1::Value,
        lifecycle: NativeLifecycleSpecV1 {
            since: None,
            deprecated_since: None,
            replacement: None,
        },
    };
    let requirement = CallableRequirementIdentityV1 {
        owner: owner_ref(),
        selector: callable().selector,
        side: 0,
    };
    image.callable_analyses[0].expressions = vec![expression_row(0)];
    image.callable_analyses[0].conformance_evidence = vec![CallableConformanceEvidenceNodeV1::CompilerDerived {
        evidence: CallableCompilerDerivedConformanceEvidenceV1 {
            key: generic_conformance_key(),
            kind: CallableCompilerDerivedConformanceKindV1::OrderedProduct,
            classification: CallableStructuralClassificationV1::OrderedProduct {
                form: CallableOrderedProductFormV1::Tuple,
            },
        },
    }];
    image.callable_analyses[0].positional_expansions = vec![CallablePositionalExpansionV1 {
        expression: 0,
        source_range: SpanV1 { start: 1, end: 3 },
        source_type: ArtifactTypeId(0),
        item_type: ArtifactTypeId(0),
        iterator_type: ArtifactTypeId(0),
        iterator: CallableForIterationRequirementV1::AbstractRequirement {
            requirement: requirement.clone(),
            signature: signature.clone(),
        },
        next: CallableForIterationRequirementV1::Evidence {
            conformance: generic_conformance_key(),
            evidence: 0,
            requirement,
            signature,
        },
    }];
    image
        .validate(&Default::default())
        .expect("expansion requirements retain abstract and evidence-backed authority");
    let mut absent_expression = image.clone();
    absent_expression.callable_analyses[0].positional_expansions[0].expression = 1;
    assert!(
        absent_expression
            .validate(&Default::default())
            .unwrap_err()
            .to_string()
            .contains("absent expression")
    );
    let mut absent_evidence = image.clone();
    absent_evidence.callable_analyses[0].conformance_evidence.clear();
    assert!(
        absent_evidence
            .validate(&Default::default())
            .unwrap_err()
            .to_string()
            .contains("evidence reference is out of range")
    );
    let mut absent_type = image.clone();
    absent_type.callable_analyses[0].positional_expansions[0].item_type = ArtifactTypeId(1);
    assert!(absent_type.validate(&Default::default()).is_err());
    image.callable_analyses[0].positional_expansions[0].source_range.start = 4;
    assert!(image.validate(&Default::default()).unwrap_err().to_string().contains("range is inverted"));
}

#[test]
fn callable_expression_binding_links_must_close_over_the_owner() {
    let mut valid = world(CallableAnalysisStatusV1::Complete);
    let mut row = expression_row(0);
    row.binding_read = Some(0);
    row.binding_write = Some(0);
    valid.callable_analyses[0].expressions.push(row);
    valid
        .validate(&Default::default())
        .expect("expression binding links resolve within their callable owner");

    let mut absent_binding = valid.clone();
    absent_binding.callable_analyses[0].expressions[0].binding_write = Some(1);
    assert!(absent_binding.validate(&Default::default()).is_err());

    let mut inverted_range = valid;
    inverted_range.callable_analyses[0].expressions[0].range = SpanV1 { start: 2, end: 1 };
    assert!(inverted_range.validate(&Default::default()).is_err());
}

#[test]
fn callable_conformance_references_are_kind_checked_and_graph_cycles_fail_closed() {
    let key = generic_conformance_key();
    let mut wrong_kind = world(CallableAnalysisStatusV1::Complete);
    wrong_kind.callable_analyses[0].conformance_evidence = vec![CallableConformanceEvidenceNodeV1::Assumed {
        key: key.clone(),
        owner: telos_compiler_artifact::semantic::type_store::ParameterOwnerV1::Callable { owner: callable() },
    }];
    let mut expression = expression_row(0);
    expression.call_specialization = Some(CallableCallSpecializationV1 {
        callable: callable(),
        bindings: vec![],
        conformances: vec![CallableGenericCallConformanceBindingV1 {
            callee_conformance: key.clone(),
            source: CallableGenericCallConformanceSourceV1::Exact { evidence: 0 },
        }],
    });
    wrong_kind.callable_analyses[0].expressions.push(expression);
    assert!(wrong_kind.validate(&Default::default()).is_err(), "Exact sources must reference Exact nodes");

    let mut cyclic = world(CallableAnalysisStatusV1::Complete);
    let source_impl = StableImplRef {
        module: owner_ref().module,
        local_id: 0,
    };
    let source_head = telos_compiler_artifact::semantic::world::StableConformanceHeadRefV1 {
        source_impl: source_impl.clone(),
        index: 0,
    };
    cyclic.conformance_heads = vec![telos_compiler_artifact::semantic::world::ConformanceHeadRecordV1 {
        head_id: source_head.clone(),
        source_module: source_impl.module.clone(),
        target: telos_compiler_artifact::semantic::world::ConformanceTargetV1::Declaration { declaration: owner_ref() },
        target_type: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
        trait_ref: key.trait_ref.clone(),
        generic_signature: None,
        authorized: true,
        eligible: true,
    }];
    cyclic.callable_analyses[0].conformance_evidence = vec![CallableConformanceEvidenceNodeV1::Exact {
        evidence: CallableExactConformanceEvidenceV1 {
            source_head,
            exact_target: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
            exact_trait_ref: key.trait_ref.clone(),
            impl_environment: CallableTypeEnvironmentV1 {
                bindings: vec![],
                self_binding: None,
            },
            requirement_views: vec![],
            requirements: vec![],
            associated_types: vec![],
            trait_header_contract: vec![],
            trait_header_conformance_proofs: Some(vec![CallableGenericConformanceProofRefV1 { key, evidence: 0 }]),
        },
    }];
    assert!(cyclic.validate(&Default::default()).is_err(), "self-referential evidence is not a finite proof");
}

fn body_local_binding_row(ordinal: u32) -> CallableBindingRowV1 {
    CallableBindingRowV1 {
        ordinal,
        name: format!("binding_{ordinal}"),
        parameter: None,
        range: SpanV1 { start: 0, end: 1 },
        contract: None,
        current: TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        denotation: None,
        consistency: CallableBindingConsistencyV1::Unconstrained,
        causal_invalidity: CallableCausalInvalidityV1::Clean,
        mutable: false,
        initialization: CallableInitializationStateV1::DefinitelyInitialized,
        version: 0,
        explanation: None,
        authority: CallableBindingAuthorityV1::BodyLocalSource {
            site_owner: CallableAnalysisSourceOwnerV1::Module { module: owner_ref().module },
            site_local: ordinal,
            declaration_range: SpanV1 { start: 0, end: 1 },
        },
    }
}

fn world(status: CallableAnalysisStatusV1) -> SemanticWorldV3 {
    SemanticWorldV3 {
        type_graph: TypeGraphV1 {
            types: vec![],
            kinds: vec![],
            parameters: vec![],
            current_parameters: vec![],
            rows: vec![],
            families: vec![],
            variants: vec![],
            static_domains: vec![],
            static_constructors: vec![],
            scoped: vec![],
            lambdas: vec![],
            variance_overrides: vec![],
            values: Default::default(),
        },
        structural_contracts: StructuralPrimaryContractsV1 {
            declaration_shells: vec![],
            hierarchy_and_aliases: vec![],
            generic_signatures: vec![],
            data_contracts: vec![],
            enum_contracts: vec![],
            variant_contracts: vec![],
        },
        static_values: StaticValueGraphV1 {
            values: vec![],
            strings: vec![],
            symbols: vec![],
            tuples: vec![],
            sequences: vec![],
            records: vec![],
            data_values: vec![],
            variant_values: vec![],
            pack_backings: vec![],
            packs: vec![],
            tuple_lanes: Default::default(),
        },
        static_definitions: vec![],
        static_constants: vec![],
        module_static_bindings: vec![],
        witness_plans: vec![],
        derived_conformance_rules: vec![],
        callable_signatures: vec![],
        callable_definitions: vec![],
        callable_analyses: vec![CallableAnalysisRecordV1 {
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            explanations: Vec::new(),
            return_explanation: None,
            diagnostic_cause_count: 0,
            diagnostics: Vec::new(),
            dependencies: Vec::new(),
            semantic_dependencies: Vec::new(),
            callable: callable(),
            body_source_owner: None,
            body_range: SpanV1 { start: 0, end: 8 },
            status,
            exits_unreachable: true,
            flow_graph: CallableFlowGraphV1 {
                nodes: vec![],
                edges: vec![],
                entry: None,
                exits: vec![],
            },
            constructor_super_initializer: Some(ConstructorSuperInitializerV1 {
                call_range: SpanV1 { start: 7, end: 9 },
                initializer: callable(),
            }),
            expressions: vec![],
            conformance_evidence: vec![],
            for_iteration_lanes: vec![],
            positional_expansions: vec![],
            known_invalid_positional_expansions: vec![],
            sequence_literals: vec![],
            associated_resolutions: vec![],
            callable_reference_resolutions: vec![],
            family_applications: vec![],
            local_proof_graph: None,
            match_resolutions: vec![],
            pattern_site_resolutions: vec![],
            match_test_resolutions: telos_compiler_artifact::semantic::world::CallableMatchTestTableV1::default(),
            entry_flow: CallableFlowStateSummaryV1 {
                bindings: vec![],
                fields: vec![],
                fact_count: 0,
            },
            normal_returns: vec![],
            throws: vec![],
            return_validation: ReturnContractValidationV1::NotApplicable,
            bindings: vec![CallableBindingRowV1 {
                ordinal: 0,
                name: "shared".into(),
                parameter: None,
                range: SpanV1 { start: 0, end: 1 },
                contract: None,
                current: TypeKnowledgeV1::Unknown {
                    reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
                },
                denotation: None,
                consistency: CallableBindingConsistencyV1::Unconstrained,
                causal_invalidity: CallableCausalInvalidityV1::Clean,
                mutable: false,
                initialization: CallableInitializationStateV1::DefinitelyInitialized,
                version: 0,
                explanation: None,
                authority: CallableBindingAuthorityV1::ModuleValue {
                    module: StableModuleRef {
                        project: StableProjectRef::Builtin {
                            namespace: "universe".into(),
                            version: "0.1.0".into(),
                        },
                        path: vec!["test".into()].into_boxed_slice(),
                    },
                    name: "shared".into(),
                    import_binding: Some(2),
                },
            }],
        }],
        trait_surfaces: vec![],
        dispatch_surfaces: vec![],
        conditional_inherent_sets: vec![],
        conformance_heads: vec![],
        constructor_initializations: vec![],
        type_member_declarations: vec![],
        associated_static_domains: vec![],
        static_case_catalogs: vec![],
        static_case_signatures: vec![],
        associated_surfaces: vec![],
        enum_requirements: vec![],
    }
}

// V3 remains a validation projection. Codec round trips must exercise the
// current V4 schema, whose allocation-aware decoder is the supported path.
fn current_world(world: SemanticWorldV3) -> SemanticWorldV4 {
    use telos_compiler_artifact::semantic::aggregates::{
        AlgebraicStaticCapabilityRecordV1, AlgebraicStaticCapabilityRowsV1, AlgebraicStaticCapabilityV1, StructuralPrimaryContractsV2,
    };
    // These fixtures are constructed with the historical implicit-static
    // algebraic policy. Current-schema encoders require explicit owner rows.
    // Preserve fixture meaning rather than change the production V1 adapter.
    let mut structural: StructuralPrimaryContractsV2 = world.structural_contracts.into();
    let mut capabilities = structural
        .data_contracts
        .iter()
        .map(|row| &row.owner)
        .chain(structural.enum_contracts.iter().map(|row| &row.owner))
        .map(|owner| AlgebraicStaticCapabilityRecordV1 {
            declaration: owner.clone(),
            capability: AlgebraicStaticCapabilityV1::DeclaredConst,
        })
        .collect::<Vec<_>>();
    capabilities.sort_by(|left, right| left.declaration.cmp(&right.declaration));
    structural.algebraic_static_capabilities = AlgebraicStaticCapabilityRowsV1::Available(capabilities);
    SemanticWorldV4 {
        type_graph: world.type_graph,
        structural_contracts: structural,
        enum_requirements: world.enum_requirements,
        static_values: world.static_values,
        static_definitions: world.static_definitions,
        static_constants: world.static_constants,
        module_static_bindings: world.module_static_bindings,
        witness_plans: world.witness_plans,
        derived_conformance_rules: world.derived_conformance_rules,
        callable_signatures: world.callable_signatures,
        callable_definitions: world.callable_definitions,
        callable_analyses: world
            .callable_analyses
            .into_iter()
            .map(|analysis| CallableAnalysisRecordV2::from_v1_with_observed_import_phases(analysis, Vec::new()))
            .collect(),
        trait_surfaces: world.trait_surfaces,
        dispatch_surfaces: world.dispatch_surfaces,
        conditional_inherent_sets: world.conditional_inherent_sets,
        conformance_heads: world.conformance_heads,
        constructor_initializations: world.constructor_initializations,
        type_member_declarations: world.type_member_declarations,
        associated_static_domains: world.associated_static_domains,
        static_case_catalogs: world.static_case_catalogs,
        static_case_signatures: world.static_case_signatures,
        associated_surfaces: world.associated_surfaces,
        static_callable_bodies: vec![],
        class_instantiations: telos_compiler_artifact::semantic::world::ClassInstantiationRowsV1::Available(vec![]),
        deprecations: Default::default(),
        module_execution_authority: ModuleExecutionAuthorityV1 {
            import_phase_products: Vec::new(),
            runtime_requirements: Vec::new(),
        },
    }
}

fn declared_const_signature() -> CallableSignatureRecordV1 {
    use telos_compiler_artifact::semantic::aggregates::{DeclaredTypeBasisV1, DeclaredTypeFactV1, DeclaredTypeStateV1, UnknownReasonV1};
    use telos_compiler_artifact::semantic::world::{EffectSpecV1, ImplementationKindV1, NativeLifecycleSpecV1, RaisesSpecV1, ReturnFlowV1};

    CallableSignatureRecordV1 {
        callable: callable(),
        owner: owner_ref(),
        side: 0,
        selector: callable().selector,
        generics: None,
        parameters: vec![],
        declared_return: DeclaredTypeFactV1 {
            state: DeclaredTypeStateV1::Unknown {
                reason: UnknownReasonV1::NoTypeEvidence,
            },
            basis: DeclaredTypeBasisV1::Unspecified,
        },
        return_validation: ReturnContractValidationV1::NotApplicable,
        inferred_return: None,
        source: None,
        implementation: ImplementationKindV1::Telos,
        native_id: None,
        effects: EffectSpecV1::Unknown,
        raises: RaisesSpecV1::Unknown,
        flow: ReturnFlowV1::Value,
        lifecycle: NativeLifecycleSpecV1 {
            since: None,
            deprecated_since: None,
            replacement: None,
        },
        static_call_contract: StaticCallContractV1::DeclaredConst,
        is_final: false,
        is_intrinsic: false,
    }
}

fn valid_static_callable_world() -> SemanticWorldV4 {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1;
    use telos_compiler_artifact::semantic::world::{StaticCallableBodyLaneV1, StaticCallableBodyRecordV1, StaticCallableProgramV1};

    let mut current = current_world(world(CallableAnalysisStatusV1::Complete));
    current.callable_signatures = vec![declared_const_signature()];
    current.static_callable_bodies = vec![StaticCallableBodyRecordV1 {
        callable: callable(),
        lane: StaticCallableBodyLaneV1::PublicEntry,
        program: StaticCallableProgramV1 {
            applications: Default::default(),
            parameter_count: 0,
            local_count: 0,
            root: OperationalOpV1::Tuple { elements: vec![] },
            calls: vec![],
            patterns: vec![],
            conformance_evidence: vec![],
            static_constant_reads: vec![],
        },
    }];
    current
}

fn valid_static_callable_match_world() -> SemanticWorldV4 {
    use telos_compiler_artifact::module_world::SpanV1;
    use telos_compiler_artifact::semantic::aggregates::UnknownReasonV1;
    use telos_compiler_artifact::semantic::operational::{OperationalMatchArmV1, OperationalOpV1};
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        CallableBranchProofV1, CallableExhaustivenessV1, CallableMatchArmV1, CallableMatchResolutionV1, CallablePatternBindingV1, CallablePatternSpaceV1,
        CallablePatternUsefulnessV1, StaticCallableBodyLaneV1, StaticCallableBodyRecordV1, StaticCallablePatternBindingV1, StaticCallablePatternV1,
        StaticCallableProgramV1,
    };

    fn checked_pattern_binding(binding: u32, name: &str) -> CallablePatternBindingV1 {
        CallablePatternBindingV1 {
            binding,
            name: name.into(),
            knowledge: TypeKnowledgeV1::Unknown {
                reason: UnknownReasonV1::NoTypeEvidence,
            },
            local_type: None,
            source: SpanV1 { start: 0, end: 1 },
        }
    }

    let unknown = TypeKnowledgeV1::Unknown {
        reason: UnknownReasonV1::NoTypeEvidence,
    };
    let binding_pattern = |binding, name: &str| telos_compiler_artifact::semantic::world::CallablePatternV1::Binding {
        binding,
        name: name.into(),
        knowledge: unknown.clone(),
    };
    let checked_bindings = vec![checked_pattern_binding(0, "shared"), checked_pattern_binding(1, "binding_1")];
    let pattern = telos_compiler_artifact::semantic::world::CallablePatternV1::Tuple {
        elements: vec![binding_pattern(0, "shared"), binding_pattern(1, "binding_1")],
    };
    let opaque = CallablePatternSpaceV1::Opaque {
        ty: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
    };
    let tuple_space = CallablePatternSpaceV1::Tuple {
        elements: vec![opaque.clone(), opaque],
    };

    let mut current = current_world(world(CallableAnalysisStatusV1::Complete));
    current.type_graph.kinds = vec![KindV1::Type];
    current.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner_ref() },
    }];
    current.callable_signatures = vec![declared_const_signature()];
    current.callable_analyses[0].bindings = vec![body_local_binding_row(0), body_local_binding_row(1), body_local_binding_row(2)];
    current.callable_analyses[0].expressions = vec![expression_row(0)];
    current.callable_analyses[0].match_resolutions = vec![CallableMatchResolutionV1 {
        expression: 0,
        scrutinee_expression: telos_compiler_artifact::semantic::world::CallableMatchScrutineeExpressionV1(None),
        scrutinee: unknown.clone(),
        initial_space: tuple_space.clone(),
        arms: vec![CallableMatchArmV1 {
            arm_index: 0,
            pattern,
            reachable_space: tuple_space,
            residual_after: CallablePatternSpaceV1::Empty,
            bindings: checked_bindings,
            proof: CallableBranchProofV1 {
                bindings: vec![],
                equalities: vec![],
                local_bindings: vec![],
                local_equalities: vec![],
            },
            usefulness: CallablePatternUsefulnessV1::Useful,
            branch_result: unknown.clone(),
            guard: telos_compiler_artifact::semantic::world::CallableMatchGuardFieldV1(None),
        }],
        result: unknown,
        exhaustiveness: CallableExhaustivenessV1::Proven,
    }];
    current.static_callable_bodies = vec![StaticCallableBodyRecordV1 {
        callable: callable(),
        lane: StaticCallableBodyLaneV1::PublicEntry,
        program: StaticCallableProgramV1 {
            applications: Default::default(),
            parameter_count: 0,
            local_count: 3,
            root: OperationalOpV1::Match {
                scrutinee: Box::new(OperationalOpV1::Tuple { elements: vec![] }),
                arms: vec![OperationalMatchArmV1 {
                    pattern: 0,
                    body: OperationalOpV1::Tuple { elements: vec![] },
                }],
            },
            calls: vec![],
            patterns: vec![StaticCallablePatternV1 {
                match_expression: 0,
                arm_index: 0,
                bindings: vec![
                    StaticCallablePatternBindingV1 { binding: 0, slot: 0 },
                    StaticCallablePatternBindingV1 { binding: 1, slot: 1 },
                ],
            }],
            conformance_evidence: vec![],
            static_constant_reads: vec![],
        },
    }];
    current
}

#[test]
fn static_callable_body_codec_requires_exact_owner_lane_and_checked_references() {
    use telos_compiler_artifact::semantic::operational::{OperationalMatchArmV1, OperationalOpV1};
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{ImplementationKindV1, StaticCallContractV1, StaticCallableCallSiteV1, StaticCallableDispatchV1};

    let valid = valid_static_callable_world();
    valid
        .validate(&Default::default())
        .expect("valid public const entry is owned by its exact signature and checked analysis");
    let encoded = valid.encode().expect("static callable body world encodes");
    let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("static callable body world decodes");
    assert_eq!(decoded, valid, "body table survives the current semantic-world codec exactly");

    let reject = |mutant: SemanticWorldV4| assert!(mutant.validate(&Default::default()).is_err());
    let add_call = |world: &mut SemanticWorldV4, target: StableCallableRef, dispatch: StaticCallableDispatchV1| {
        let body = &mut world.static_callable_bodies[0].program;
        body.calls = vec![StaticCallableCallSiteV1 {
            target,
            specialization: None,
            dispatch,
            conditional_capability: None,
            result_type: None,
            source: SpanV1 { start: 0, end: 0 },
        }];
        body.root = OperationalOpV1::Call {
            site: 0,
            receiver: None,
            arguments: vec![],
        };
    };

    let mut missing_target_signature = valid.clone();
    let mut missing_target = callable();
    missing_target.selector = "absent".into();
    add_call(&mut missing_target_signature, missing_target, StaticCallableDispatchV1::Exact);
    reject(missing_target_signature);

    let mut telos_target_without_body = valid.clone();
    let mut telos_target = callable();
    telos_target.selector = "zz_helper".into();
    let mut telos_signature = declared_const_signature();
    telos_signature.callable = telos_target.clone();
    telos_signature.selector = telos_target.selector.clone();
    telos_signature.static_call_contract = StaticCallContractV1::RuntimeOrdinary;
    telos_target_without_body.callable_signatures.push(telos_signature);
    add_call(&mut telos_target_without_body, telos_target, StaticCallableDispatchV1::Exact);
    reject(telos_target_without_body);

    let mut native_target_without_body = valid.clone();
    let mut native_target = callable();
    native_target.selector = "zz_native".into();
    let mut native_signature = declared_const_signature();
    native_signature.callable = native_target.clone();
    native_signature.selector = native_target.selector.clone();
    native_signature.implementation = ImplementationKindV1::Native;
    native_signature.static_call_contract = StaticCallContractV1::RuntimeOrdinary;
    native_target_without_body.callable_signatures.push(native_signature);
    add_call(&mut native_target_without_body, native_target, StaticCallableDispatchV1::Exact);
    native_target_without_body
        .validate(&Default::default())
        .expect("a local native target needs its canonical signature but has no portable Telos body");

    let mut foreign_target_without_signature = valid.clone();
    let mut foreign_target = callable();
    let StableCallableOwnerRef::Declaration(owner) = &mut foreign_target.owner else {
        unreachable!()
    };
    owner.module.project = StableProjectRef::SourceArtifact {
        logical_uri: "source://dependency".into(),
        source_fingerprint: telos_type_meta::fingerprint::Fingerprint128::ZERO,
    };
    add_call(&mut foreign_target_without_signature, foreign_target, StaticCallableDispatchV1::Exact);
    foreign_target_without_signature
        .validate(&Default::default())
        .expect("foreign exact targets are checked when dependency artifacts are linked");

    let mut assumed_target_without_body = valid.clone();
    assumed_target_without_body.type_graph.kinds = vec![KindV1::Type];
    assumed_target_without_body.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner_ref() },
    }];
    let mut abstract_target = callable();
    abstract_target.selector = "abstract".into();
    add_call(
        &mut assumed_target_without_body,
        abstract_target,
        StaticCallableDispatchV1::Assumed {
            conformance: generic_conformance_key(),
            requirement: telos_compiler_artifact::semantic::world::CallableRequirementIdentityV1 {
                owner: owner_ref(),
                selector: "abstract".into(),
                side: 0,
            },
        },
    );
    assumed_target_without_body
        .validate(&Default::default())
        .expect("an assumed abstract requirement has no local exact body to close");

    let mut dangling_owner = valid.clone();
    dangling_owner.static_callable_bodies[0].callable.selector = "missing".into();
    reject(dangling_owner);

    let mut duplicate_owner = valid.clone();
    duplicate_owner.static_callable_bodies.push(duplicate_owner.static_callable_bodies[0].clone());
    reject(duplicate_owner);

    let mut nonconst_entry = valid.clone();
    nonconst_entry.callable_signatures[0].static_call_contract = StaticCallContractV1::RuntimeOrdinary;
    reject(nonconst_entry);

    let valid_match = valid_static_callable_match_world();
    let mut mismatched_pattern_bindings = valid_match.clone();
    mismatched_pattern_bindings.static_callable_bodies[0].program.patterns[0].bindings[1].binding = 2;
    reject(mismatched_pattern_bindings);

    let mut duplicate_pattern_slots = valid_match.clone();
    duplicate_pattern_slots.static_callable_bodies[0].program.patterns[0].bindings[1].slot = 0;
    reject(duplicate_pattern_slots);

    let mut dangling_checked_match = valid_match;
    dangling_checked_match.static_callable_bodies[0].program.patterns[0].match_expression = 1;
    reject(dangling_checked_match);

    let mut dangling_checked_arm = valid_static_callable_match_world();
    dangling_checked_arm.static_callable_bodies[0].program.patterns[0].arm_index = 1;
    reject(dangling_checked_arm);

    let mut dangling_call_site = valid.clone();
    dangling_call_site.static_callable_bodies[0].program.root = OperationalOpV1::Call {
        site: 0,
        receiver: None,
        arguments: vec![],
    };
    reject(dangling_call_site);

    let mut dangling_pattern_ref = valid;
    dangling_pattern_ref.static_callable_bodies[0].program.root = OperationalOpV1::Match {
        scrutinee: Box::new(OperationalOpV1::Tuple { elements: vec![] }),
        arms: vec![OperationalMatchArmV1 {
            pattern: 0,
            body: OperationalOpV1::Tuple { elements: vec![] },
        }],
    };
    reject(dangling_pattern_ref);
}

#[test]
fn callable_analysis_status_is_preserved_by_semantic_world_codec() {
    for status in [
        CallableAnalysisStatusV1::Complete,
        CallableAnalysisStatusV1::Partial,
        CallableAnalysisStatusV1::Blocked,
        CallableAnalysisStatusV1::Cancelled,
        CallableAnalysisStatusV1::BudgetExceeded,
    ] {
        let encoded = current_world(world(status.clone())).encode().expect("valid current semantic world encodes");
        let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("current semantic world decodes");
        assert_eq!(decoded.callable_analyses[0].status, status);
        assert_eq!(decoded.callable_analyses[0].callable, callable());
        assert!(decoded.callable_analyses[0].exits_unreachable);
        assert!(matches!(
            decoded.callable_analyses[0].bindings[0].authority,
            CallableBindingAuthorityV1::ModuleValue { import_binding: Some(2), .. }
        ));
        assert_eq!(
            decoded.callable_analyses[0]
                .constructor_super_initializer
                .as_ref()
                .expect("constructor attachment is preserved")
                .call_range,
            SpanV1 { start: 7, end: 9 }
        );
    }
}

#[test]
fn module_static_bindings_accept_exact_module_value_source_authority() {
    let module = owner_ref().module;
    let symbol = StaticConstantSymbolV1 {
        module: module.clone(),
        name: "shared".into(),
    };
    let record = ModuleStaticBindingRecordV1 {
        symbol: symbol.clone(),
        source_body: callable(),
        source_binding_ordinal: 0,
        phase: ModuleStaticBindingPhaseV1::Runtime,
        declaration_source: SpanV1 { start: 0, end: 8 },
        initializer_source: None,
    };
    let mut current = world(CallableAnalysisStatusV1::Complete);
    current.callable_analyses[0].bindings[0].authority = CallableBindingAuthorityV1::ModuleValue {
        module: module.clone(),
        name: "shared".into(),
        import_binding: None,
    };
    current.module_static_bindings.push(ModuleStaticBindingIndexV1 {
        module,
        bindings: vec![record],
        visible_names: vec![ModuleStaticBindingVisibleNameV1 { name: "shared".into(), symbol }],
    });

    current
        .validate(&Default::default())
        .expect("module binding must accept its exact same-module declaration authority");
}

#[test]
fn module_static_bindings_reject_import_alias_authority() {
    let module = owner_ref().module;
    let symbol = StaticConstantSymbolV1 {
        module: module.clone(),
        name: "shared".into(),
    };
    let mut imported = world(CallableAnalysisStatusV1::Complete);
    imported.callable_analyses[0].bindings[0].authority = CallableBindingAuthorityV1::ModuleValue {
        module: module.clone(),
        name: "shared".into(),
        import_binding: Some(1),
    };
    imported.module_static_bindings.push(ModuleStaticBindingIndexV1 {
        module,
        bindings: vec![ModuleStaticBindingRecordV1 {
            symbol: symbol.clone(),
            source_body: callable(),
            source_binding_ordinal: 0,
            phase: ModuleStaticBindingPhaseV1::Runtime,
            declaration_source: SpanV1 { start: 0, end: 8 },
            initializer_source: None,
        }],
        visible_names: vec![ModuleStaticBindingVisibleNameV1 { name: "shared".into(), symbol }],
    });

    assert!(
        imported.validate(&Default::default()).is_err(),
        "an imported alias is not a declaration owned by this module"
    );
}

fn explanation_node() -> telos_compiler_artifact::semantic::world::CallableExplanationNodeV1 {
    use telos_compiler_artifact::semantic::world::*;
    CallableExplanationNodeV1 {
        step: CallableExplanationStepV1::UnknownBoundary {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
            source: None,
        },
        rule: CallableDerivationRuleV1::UnknownPropagation,
        status: EvidenceStatusV1::Established,
        origin: EvidenceOriginV1::Syntax,
        evidence: Vec::new(),
        parents: Vec::new(),
    }
}

#[test]
fn callable_explanation_references_close_over_their_owner() {
    let mut valid = world(CallableAnalysisStatusV1::Complete);
    let analysis = &mut valid.callable_analyses[0];
    analysis.explanations.push(explanation_node());
    analysis.return_explanation = Some(0);
    analysis.bindings[0].explanation = Some(0);
    let mut expression = expression_row(0);
    expression.explanation = Some(0);
    analysis.expressions.push(expression);
    valid.validate(&Default::default()).expect("owner-local explanation references are valid");
    let encoded = current_world(valid.clone()).encode().expect("explanation references encode");
    let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("explanation references decode");
    assert_eq!(decoded.callable_analyses[0].explanations, valid.callable_analyses[0].explanations);
    assert_eq!(decoded.callable_analyses[0].return_explanation, Some(0));
    for field in ["expression", "binding", "return"] {
        let mut absent = valid.clone();
        let analysis = &mut absent.callable_analyses[0];
        match field {
            "expression" => analysis.expressions[0].explanation = Some(1),
            "binding" => analysis.bindings[0].explanation = Some(1),
            "return" => analysis.return_explanation = Some(1),
            _ => unreachable!(),
        }
        assert!(absent.validate(&Default::default()).is_err(), "dangling {field} explanation must fail");
    }
}

#[test]
fn callable_explanation_edges_require_closed_acyclic_owners() {
    use telos_compiler_artifact::semantic::world::*;
    for edge in ["parent", "generic_constraint", "product_source"] {
        let mut valid = world(CallableAnalysisStatusV1::Complete);
        let mut node = explanation_node();
        match edge {
            "parent" => node.parents.push(1),
            "generic_constraint" => {
                node.step = CallableExplanationStepV1::GenericConflict {
                    parameter: None,
                    constraints: vec![1],
                }
            }
            "product_source" => {
                node.step = CallableExplanationStepV1::ProductComponent {
                    source: 1,
                    index: 0,
                    result: TypeKnowledgeV1::Unknown {
                        reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
                    },
                }
            }
            _ => unreachable!(),
        }
        valid.callable_analyses[0].explanations = vec![node, explanation_node()];
        valid.validate(&Default::default()).expect("acyclic explanation dependency is valid");
        let mut absent = valid.clone();
        absent.callable_analyses[0].explanations.pop();
        assert!(absent.validate(&Default::default()).is_err(), "dangling {edge} must fail");
        valid.callable_analyses[0].explanations[1].parents.push(0);
        let error = valid.validate(&Default::default()).expect_err("explanation dependency cycle must fail");
        assert!(error.to_string().contains("cycle"), "{edge}: {error}");
    }
}

#[test]
fn callable_explanation_suppressed_evidence_requires_a_cause_owner() {
    use telos_compiler_artifact::semantic::world::CallableExplanationEvidenceV1;
    let mut valid = world(CallableAnalysisStatusV1::Complete);
    let mut node = explanation_node();
    node.evidence.push(CallableExplanationEvidenceV1::Suppressed { cause: 0 });
    valid.callable_analyses[0].explanations.push(node);
    valid.callable_analyses[0].diagnostic_cause_count = 1;
    valid.validate(&Default::default()).expect("suppressed evidence has a local cause owner");
    valid.callable_analyses[0].diagnostic_cause_count = 0;
    assert!(valid.validate(&Default::default()).is_err(), "absent diagnostic cause must fail");
}

#[test]
fn callable_flow_graph_round_trips_owner_local_nodes_edges_and_entry_exit() {
    let mut source = world(CallableAnalysisStatusV1::Complete);
    source.callable_analyses[0].flow_graph.nodes = vec![
        CallableFlowNodeV1 {
            kind: CallableFlowNodeKindV1::Entry,
            range: SpanV1 { start: 0, end: 0 },
        },
        CallableFlowNodeV1 {
            kind: CallableFlowNodeKindV1::Exit,
            range: SpanV1 { start: 4, end: 4 },
        },
    ];
    source.callable_analyses[0].flow_graph.edges = vec![CallableFlowEdgeV1 {
        source: 0,
        target: 1,
        kind: CallableFlowEdgeKindV1::Return,
    }];
    source.callable_analyses[0].flow_graph.entry = Some(0);
    source.callable_analyses[0].flow_graph.exits = vec![1];
    let expected = source.callable_analyses[0].flow_graph.clone();

    let encoded = current_world(source.clone()).encode().expect("well-formed owner-local graph encodes");
    let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("owner-local graph decodes");
    assert_eq!(decoded.callable_analyses[0].flow_graph, expected);

    let mut malformed = source.clone();
    malformed.callable_analyses[0].flow_graph.edges[0].target = 2;
    let error = malformed.encode().expect_err("dangling endpoint must fail closed");
    assert!(error.to_string().contains("dangling node reference"));

    let mut malformed = source;
    malformed.callable_analyses[0].body_range = SpanV1 { start: 9, end: 8 };
    let error = malformed.encode().expect_err("inverted body range must fail closed");
    assert!(error.to_string().contains("body source range is inverted"));
}

#[test]
fn callable_analysis_owner_and_constructor_range_are_validated() {
    let mut duplicate_owner = world(CallableAnalysisStatusV1::Complete);
    duplicate_owner.callable_analyses.push(duplicate_owner.callable_analyses[0].clone());
    assert!(duplicate_owner.validate(&Default::default()).is_err());

    let mut unsorted_owners = world(CallableAnalysisStatusV1::Complete);
    let mut earlier = unsorted_owners.callable_analyses[0].clone();
    earlier.callable.selector = "aaa".into();
    unsorted_owners.callable_analyses.push(earlier);
    assert!(unsorted_owners.validate(&Default::default()).is_err());

    let mut inverted_range = world(CallableAnalysisStatusV1::Complete);
    inverted_range.callable_analyses[0]
        .constructor_super_initializer
        .as_mut()
        .expect("constructor attachment is present")
        .call_range = SpanV1 { start: 9, end: 7 };
    assert!(inverted_range.validate(&Default::default()).is_err());

    let mut invalid_conditional_side = world(CallableAnalysisStatusV1::Complete);
    let mut expression = expression_row(0);
    expression.conditional_dispatch = Some(telos_compiler_artifact::semantic::world::ConditionalDispatchSelectionV1 {
        impl_id: StableImplRef {
            module: owner_ref().module,
            local_id: 0,
        },
        callable: callable(),
        declaring_owner: owner_ref(),
        side: 2,
    });
    invalid_conditional_side.callable_analyses[0].expressions = vec![expression];
    let error = invalid_conditional_side
        .validate(&Default::default())
        .expect_err("an expression conditional selection must use a valid dispatch side");
    assert!(error.to_string().contains("conditional dispatch selection has an invalid or inconsistent side"));
}

#[test]
fn callable_analysis_owner_local_families_obey_individual_and_cumulative_limits() {
    let mut oversized_expressions = world(CallableAnalysisStatusV1::Complete);
    oversized_expressions.callable_analyses[0].expressions = vec![expression_row(0), expression_row(1)];
    let zero_expression_limit = telos_compiler_artifact::ValidationLimits {
        max_semantic_entries_per_family: 1,
        ..Default::default()
    };
    let error = oversized_expressions
        .validate(&zero_expression_limit)
        .expect_err("dense expression rows must be bounded before ordinal use");
    assert!(error.to_string().contains("callable expression or binding rows exceed their owner-local limit"));

    let mut oversized_total = world(CallableAnalysisStatusV1::Complete);
    let analysis = &mut oversized_total.callable_analyses[0];
    analysis.flow_graph.nodes = vec![
        CallableFlowNodeV1 {
            kind: CallableFlowNodeKindV1::Entry,
            range: SpanV1 { start: 0, end: 0 },
        },
        CallableFlowNodeV1 {
            kind: CallableFlowNodeKindV1::Exit,
            range: SpanV1 { start: 8, end: 8 },
        },
    ];
    analysis.flow_graph.edges = vec![CallableFlowEdgeV1 {
        source: 0,
        target: 1,
        kind: CallableFlowEdgeKindV1::Return,
    }];
    analysis.flow_graph.entry = Some(0);
    analysis.flow_graph.exits = vec![1];

    let limits = telos_compiler_artifact::ValidationLimits {
        max_semantic_entries_per_family: 4,
        ..Default::default()
    };
    let error = oversized_total
        .validate(&limits)
        .expect_err("nested families must share the callable owner budget");
    assert!(error.to_string().contains("callable nested row budget exceeded"));
}

#[test]
fn callable_local_ordinals_are_scoped_per_owner_and_duplicates_fail() {
    use telos_compiler_artifact::semantic::world::CallableCallSpecializationV1;

    let mut two_owners = world(CallableAnalysisStatusV1::Complete);
    two_owners.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: None,
        call_specialization: Some(CallableCallSpecializationV1 {
            callable: callable(),
            bindings: vec![],
            conformances: vec![],
        }),
    }];
    let mut earlier_owner = two_owners.callable_analyses[0].clone();
    earlier_owner.callable.selector = "aaa".into();
    two_owners.callable_analyses.insert(0, earlier_owner);
    two_owners
        .validate(&Default::default())
        .expect("ordinal zero belongs independently to each callable record");

    let mut duplicate_expression_ordinal = world(CallableAnalysisStatusV1::Complete);
    duplicate_expression_ordinal.callable_analyses[0].expressions = vec![
        CallableExpressionRowV1 {
            ordinal: 0,
            range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
            knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
                reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
            },
            callable: None,
            conditional_dispatch: None,
            causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
            conditional_capability: None,
            trait_dispatch: None,
            trait_dispatch_candidates: None,
            contextual_realization: None,
            explanation: None,
            binding_read_safety: None,
            binding_read: None,
            binding_write: None,
            status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
            denotation: None,
            call_specialization: Some(CallableCallSpecializationV1 {
                callable: callable(),
                bindings: vec![],
                conformances: vec![],
            }),
        },
        CallableExpressionRowV1 {
            ordinal: 0,
            range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
            knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
                reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
            },
            callable: None,
            conditional_dispatch: None,
            causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
            conditional_capability: None,
            trait_dispatch: None,
            trait_dispatch_candidates: None,
            contextual_realization: None,
            explanation: None,
            binding_read_safety: None,
            binding_read: None,
            binding_write: None,
            status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
            denotation: None,
            call_specialization: Some(CallableCallSpecializationV1 {
                callable: callable(),
                bindings: vec![],
                conformances: vec![],
            }),
        },
    ];
    assert!(
        duplicate_expression_ordinal.validate(&Default::default()).is_err(),
        "duplicate ordinals in one callable family must be rejected"
    );

    let mut wrong_family = world(CallableAnalysisStatusV1::Complete);
    wrong_family.callable_analyses[0].expressions = (0..4).map(expression_row).collect();
    wrong_family.callable_analyses[0].bindings = vec![body_local_binding_row(0), body_local_binding_row(2)];
    assert!(
        wrong_family.validate(&Default::default()).is_err(),
        "a valid expression ordinal cannot stand in for an absent binding ordinal"
    );
}

#[test]
fn explicit_dynamic_call_argument_round_trips_without_a_type_node() {
    use telos_compiler_artifact::semantic::type_store::{
        ArtifactKindId, ArtifactTypeParameterId, KindV1, ParameterModeV1, ParameterOwnerV1, ParameterV1, StaticArgumentV1, VarianceV1,
    };
    use telos_compiler_artifact::semantic::world::{CallableCallSpecializationV1, CallableStaticArgumentBindingV1};

    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.parameters = vec![ParameterV1 {
        owner: ParameterOwnerV1::Callable { owner: callable() },
        index: 0,
        name: "T".into(),
        kind: ArtifactKindId(0),
        value_classifier: None,
        variance: VarianceV1::Invariant,
        mode: ParameterModeV1::Single,
    }];
    image.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: None,
        call_specialization: Some(CallableCallSpecializationV1 {
            callable: callable(),
            bindings: vec![CallableStaticArgumentBindingV1 {
                parameter: ArtifactTypeParameterId(0),
                argument: StaticArgumentV1::DynamicType,
            }],
            conformances: vec![],
        }),
    }];

    let encoded = current_world(image).encode().expect("explicit Dynamic is a valid call argument");
    let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("call argument decodes");
    assert_eq!(decoded.type_graph.types.len(), 0, "Dynamic has no proper type node");
    assert!(matches!(
        decoded.callable_analyses[0].expressions[0]
            .call_specialization
            .as_ref()
            .expect("call specialization is nested under its expression")
            .bindings[0]
            .argument,
        StaticArgumentV1::DynamicType
    ));
}

#[test]
fn call_specialization_rejects_unowned_ordinals_duplicate_bindings_and_wrong_dynamic_kind() {
    use telos_compiler_artifact::semantic::type_store::{
        ArtifactKindId, ArtifactTypeParameterId, KindV1, ParameterModeV1, ParameterOwnerV1, ParameterV1, StaticArgumentV1, VarianceV1,
    };
    use telos_compiler_artifact::semantic::world::{CallableCallSpecializationV1, CallableStaticArgumentBindingV1};

    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.parameters = vec![ParameterV1 {
        owner: ParameterOwnerV1::Callable { owner: callable() },
        index: 0,
        name: "T".into(),
        kind: ArtifactKindId(0),
        value_classifier: None,
        variance: VarianceV1::Invariant,
        mode: ParameterModeV1::Single,
    }];
    image.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: None,
        call_specialization: Some(CallableCallSpecializationV1 {
            callable: callable(),
            bindings: vec![
                CallableStaticArgumentBindingV1 {
                    parameter: ArtifactTypeParameterId(0),
                    argument: StaticArgumentV1::DynamicType,
                },
                CallableStaticArgumentBindingV1 {
                    parameter: ArtifactTypeParameterId(0),
                    argument: StaticArgumentV1::DynamicType,
                },
            ],
            conformances: vec![],
        }),
    }];
    assert!(image.validate(&Default::default()).is_err(), "duplicate parameter bindings must fail");

    let mut wrong_kind = world(CallableAnalysisStatusV1::Complete);
    wrong_kind.type_graph.kinds = vec![KindV1::RecordRow];
    wrong_kind.type_graph.parameters = vec![ParameterV1 {
        owner: ParameterOwnerV1::Callable { owner: callable() },
        index: 0,
        name: "R".into(),
        kind: ArtifactKindId(0),
        value_classifier: None,
        variance: VarianceV1::Invariant,
        mode: ParameterModeV1::Single,
    }];
    wrong_kind.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: None,
        call_specialization: Some(CallableCallSpecializationV1 {
            callable: callable(),
            bindings: vec![CallableStaticArgumentBindingV1 {
                parameter: ArtifactTypeParameterId(0),
                argument: StaticArgumentV1::DynamicType,
            }],
            conformances: vec![],
        }),
    }];
    assert!(wrong_kind.validate(&Default::default()).is_err(), "Dynamic requires a proper-type parameter");

    let mut bad_ordinal = world(CallableAnalysisStatusV1::Complete);
    bad_ordinal.callable_analyses[0].expressions = vec![expression_row(1)];
    assert!(
        bad_ordinal.validate(&Default::default()).is_err(),
        "expression rows must form the dense owner-local ordinal range"
    );
}

#[test]
fn associated_denotation_rejects_member_from_wrong_declaration_owner() {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        AssociatedFamilyIdentityV1, AssociatedFamilyKindV1, AssociatedFamilyRecordV1, AssociatedMemberV1, AssociatedSurfaceRecordV1,
        AssociatedValueDenotationV1, FamilyOperationShapeV1, SelectorKindV1, SemanticDenotationV1,
    };

    let lookup_owner = owner_ref();
    let foreign_owner = StableDeclarationRef {
        module: lookup_owner.module.clone(),
        path: vec!["Other".into()].into_boxed_slice(),
    };
    let foreign_variant = telos_type_meta::identity::StableVariantRef {
        owner: foreign_owner,
        selector: "Ready".into(),
    };
    let member = AssociatedMemberV1::Variant { variant: foreign_variant };

    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal {
            declaration: lookup_owner.clone(),
        },
    }];
    image.associated_surfaces = vec![AssociatedSurfaceRecordV1 {
        owner: lookup_owner.clone(),
        families: vec![AssociatedFamilyRecordV1 {
            selector: telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name: "State".into() },
            kind: AssociatedFamilyKindV1::Variant,
            members: vec![member.clone()],
        }],
    }];
    image.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: Some(SemanticDenotationV1::AssociatedValue {
            value: AssociatedValueDenotationV1::Family {
                owner_form: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
                lookup_owner: lookup_owner.clone(),
                family: AssociatedFamilyIdentityV1 {
                    owner: lookup_owner.clone(),
                    selector: telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name: "State".into() },
                },
                members: vec![telos_compiler_artifact::semantic::world::CapturedAssociatedMemberV1 {
                    operation: FamilyOperationShapeV1 {
                        kind: SelectorKindV1::Getter,
                        slots: vec![],
                    },
                    member,
                    target: None,
                }],
            },
        }),
        call_specialization: None,
    }];

    let error = image
        .validate(&Default::default())
        .expect_err("a denotation cannot use a foreign member even if the surface lists that identity");
    assert!(error.to_string().contains("owner disagrees"));
}

#[test]
fn associated_denotation_rejects_member_without_primary_owner_authority() {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        AssociatedFamilyKindV1, AssociatedFamilyRecordV1, AssociatedMemberV1, AssociatedSurfaceRecordV1, AssociatedValueDenotationV1, CallableExpressionRowV1,
        SemanticDenotationV1,
    };

    let owner = owner_ref();
    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner.clone() },
    }];
    image.associated_surfaces = vec![AssociatedSurfaceRecordV1 {
        owner: owner.clone(),
        families: vec![AssociatedFamilyRecordV1 {
            selector: telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name: "State".into() },
            kind: AssociatedFamilyKindV1::Variant,
            members: vec![AssociatedMemberV1::Variant {
                variant: telos_type_meta::identity::StableVariantRef {
                    owner: owner.clone(),
                    selector: "Invented".into(),
                },
            }],
        }],
    }];
    image.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: Some(SemanticDenotationV1::AssociatedValue {
            value: AssociatedValueDenotationV1::Exact {
                owner_form: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
                lookup_owner: owner,
                member: AssociatedMemberV1::Variant {
                    variant: telos_type_meta::identity::StableVariantRef {
                        owner: owner_ref(),
                        selector: "Invented".into(),
                    },
                },
                target: None,
            },
        }),
        call_specialization: None,
    }];

    let error = image
        .validate(&Default::default())
        .expect_err("an associated surface cannot invent a primary variant declaration");
    assert!(error.to_string().contains("primary owner authority"));
}

#[test]
fn associated_family_capture_round_trips_subset_and_optional_targets() {
    use telos_compiler_artifact::semantic::aggregates::{
        CaseEnvironmentV1, EnumInfoV1, PayloadKindV1, VariantConstructorV1, VariantInfoV1, VariantShapeV1, VariantVisibilityV1, VisibilityV1,
    };
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, ArtifactVariantTypeId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        AssociatedFamilyIdentityV1, AssociatedFamilyKindV1, AssociatedFamilyRecordV1, AssociatedMemberV1, AssociatedSurfaceRecordV1,
        AssociatedValueDenotationV1, CallableExpressionRowV1, CapturedAssociatedMemberV1, EnumRequirementOwnerV1, FamilyOperationShapeV1, SelectorKindV1,
        SelectorSlotV1, SemanticDenotationV1,
    };

    let owner = owner_ref();
    let variant_ready = telos_type_meta::identity::StableVariantRef {
        owner: owner.clone(),
        selector: "Ready".into(),
    };
    let variant_failed = telos_type_meta::identity::StableVariantRef {
        owner: owner.clone(),
        selector: "Failed".into(),
    };
    let variant_unselected = telos_type_meta::identity::StableVariantRef {
        owner: owner.clone(),
        selector: "Other".into(),
    };
    let variant_member = AssociatedMemberV1::Variant {
        variant: variant_ready.clone(),
    };
    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner.clone() },
    }];
    image.structural_contracts.enum_contracts.push(EnumInfoV1 {
        owner: owner.clone(),
        root_form: ArtifactTypeId(0),
        generic_signature: None,
        static_data: None,
        default_result_type: ArtifactTypeId(0),
        variants: vec![variant_failed.clone(), variant_ready.clone(), variant_unselected.clone()],
    });
    image.enum_requirements.push(EnumRequirementOwnerV1 {
        owner: owner.clone(),
        requirements: vec![],
        case_statuses: vec![],
    });
    let variant_contract = |variant, shape, constructor| {
        let payload_kind = if shape == VariantShapeV1::Singleton {
            PayloadKindV1::Singleton
        } else {
            PayloadKindV1::ExplicitEmpty
        };
        VariantInfoV1 {
            variant,
            variant_type: ArtifactVariantTypeId(0),
            shape,
            payload_kind,
            fields: vec![],
            result_type: ArtifactTypeId(0),
            exact_case_type: ArtifactTypeId(0),
            case_environment: CaseEnvironmentV1 {
                bindings: vec![],
                equalities: vec![],
            },
            constructor,
            visibility: VariantVisibilityV1 {
                name: VisibilityV1::Public,
                construct: VisibilityV1::Public,
                payload: VisibilityV1::Public,
            },
        }
    };
    image.structural_contracts.variant_contracts = vec![
        variant_contract(variant_failed.clone(), VariantShapeV1::Singleton, None),
        variant_contract(
            variant_ready.clone(),
            VariantShapeV1::Constructor,
            Some(VariantConstructorV1 {
                generic_signature: None,
                parameters: vec![],
                result_type: ArtifactTypeId(0),
                exact_case_type: ArtifactTypeId(0),
            }),
        ),
        variant_contract(variant_unselected.clone(), VariantShapeV1::Singleton, None),
    ];
    image.type_graph.variants = vec![variant_failed.clone(), variant_ready.clone(), variant_unselected.clone()];
    image.associated_surfaces = vec![AssociatedSurfaceRecordV1 {
        owner: owner.clone(),
        families: vec![AssociatedFamilyRecordV1 {
            selector: telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name: "State".into() },
            kind: AssociatedFamilyKindV1::Variant,
            members: vec![
                AssociatedMemberV1::Variant {
                    variant: variant_failed.clone(),
                },
                variant_member.clone(),
                AssociatedMemberV1::Variant { variant: variant_unselected },
            ],
        }],
    }];
    let source_denotation = SemanticDenotationV1::AssociatedValue {
        value: AssociatedValueDenotationV1::Family {
            owner_form: ArtifactTypeId(0),
            lookup_owner: owner.clone(),
            family: AssociatedFamilyIdentityV1 {
                owner,
                selector: telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name: "State".into() },
            },
            // Preserve both absent and present targets and the checker-captured
            // order; the declaration contains an additional unselected case.
            members: vec![
                CapturedAssociatedMemberV1 {
                    operation: FamilyOperationShapeV1 {
                        kind: SelectorKindV1::Getter,
                        slots: vec![],
                    },
                    member: AssociatedMemberV1::Variant { variant: variant_failed },
                    target: None,
                },
                CapturedAssociatedMemberV1 {
                    operation: FamilyOperationShapeV1 {
                        kind: SelectorKindV1::Method,
                        slots: vec![SelectorSlotV1::Positional],
                    },
                    member: variant_member,
                    target: Some(telos_compiler_artifact::semantic::world::InvocationTargetV1::VariantConstructor { variant: variant_ready }),
                },
            ],
        },
    };
    image.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: Some(source_denotation.clone()),
        call_specialization: None,
    }];

    let encoded = current_world(image).encode().expect("valid checker-captured subset should encode");
    let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("captured subset should validate and decode");
    assert_eq!(decoded.callable_analyses[0].expressions[0].denotation.as_ref(), Some(&source_denotation));
}

#[test]
fn behavioral_family_capture_requires_conditional_member_authority() {
    use telos_compiler_artifact::semantic::aggregates::TraitRefV1;
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeMemberSelectorV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        BehavioralFamilyDenotationV1, BehavioralFamilySpecV1, CallableExpressionRowV1, CapturedBehavioralMemberV1, ConditionalDispatchSelectionV1,
        ConformanceHeadRecordV1, ConformanceTargetV1, DeclarationSurfaceRecordV1, ExactSelectorV1, FamilyOperationShapeV1, SelectorKindV1, SelectorSlotV1,
        SemanticDenotationV1,
    };

    let owner = owner_ref();
    let callable = callable();
    let module = owner.module.clone();
    let impl_id = telos_type_meta::identity::StableImplRef {
        module: module.clone(),
        local_id: 7,
    };
    let operation = FamilyOperationShapeV1 {
        kind: SelectorKindV1::Method,
        slots: vec![SelectorSlotV1::Positional],
    };
    let target = telos_compiler_artifact::semantic::world::InvocationTargetV1::Behavioral { callable: callable.clone() };
    let selection = ConditionalDispatchSelectionV1 {
        impl_id: impl_id.clone(),
        callable: callable.clone(),
        declaring_owner: owner.clone(),
        side: 0,
    };
    let mut image = world(CallableAnalysisStatusV1::Complete);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Nominal { declaration: owner.clone() },
    }];
    image.dispatch_surfaces = vec![DeclarationSurfaceRecordV1 {
        declaration: owner.clone(),
        instance_callables: vec![telos_compiler_artifact::semantic::world::DispatchCallableFactV1 {
            callable: callable.clone(),
            knowledge: TypeKnowledgeV1::Known {
                ty: ArtifactTypeId(0),
                status: EvidenceStatusV1::Established,
                origin: EvidenceOriginV1::CallableSignature,
                provenance: EvidenceSetV1 {
                    ranges: vec![],
                    descriptions: vec![],
                },
            },
            visibility: VisibilityV1::Public,
        }],
        class_callables: vec![],
        fields: vec![
            telos_compiler_artifact::semantic::world::FieldSignatureV1 {
                owner: owner.clone(),
                name: "field".into(),
                declared_type: Some(telos_compiler_artifact::semantic::aggregates::DeclaredTypeFactV1 {
                    state: telos_compiler_artifact::semantic::aggregates::DeclaredTypeStateV1::Unknown {
                        reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
                    },
                    basis: telos_compiler_artifact::semantic::aggregates::DeclaredTypeBasisV1::Unspecified,
                }),
                knowledge: TypeKnowledgeV1::Known {
                    ty: ArtifactTypeId(0),
                    status: EvidenceStatusV1::Established,
                    origin: EvidenceOriginV1::DeclarationSemantics,
                    provenance: EvidenceSetV1 {
                        ranges: vec![],
                        descriptions: vec![],
                    },
                },
                mutable: Some(true),
                side: 0,
                visibility: VisibilityV1::Protected,
                source: Some(SpanV1 { start: 8, end: 13 }),
            },
            telos_compiler_artifact::semantic::world::FieldSignatureV1 {
                owner: owner.clone(),
                name: "native".into(),
                declared_type: None,
                knowledge: TypeKnowledgeV1::Unknown {
                    reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
                },
                mutable: None,
                side: 0,
                visibility: VisibilityV1::Public,
                source: None,
            },
        ],
        stored_properties: vec![],
    }];
    image.callable_signatures = vec![telos_compiler_artifact::semantic::world::CallableSignatureRecordV1 {
        static_call_contract: StaticCallContractV1::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
        callable: callable.clone(),
        owner: owner.clone(),
        side: 0,
        selector: callable.selector.clone(),
        generics: None,
        parameters: vec![],
        declared_return: telos_compiler_artifact::semantic::aggregates::DeclaredTypeFactV1 {
            state: telos_compiler_artifact::semantic::aggregates::DeclaredTypeStateV1::Unknown {
                reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
            },
            basis: telos_compiler_artifact::semantic::aggregates::DeclaredTypeBasisV1::Unspecified,
        },
        return_validation: telos_compiler_artifact::semantic::world::ReturnContractValidationV1::NotApplicable,
        inferred_return: None,
        source: None,
        implementation: telos_compiler_artifact::semantic::world::ImplementationKindV1::Telos,
        native_id: None,
        effects: telos_compiler_artifact::semantic::world::EffectSpecV1::Unknown,
        raises: telos_compiler_artifact::semantic::world::RaisesSpecV1::Unknown,
        flow: telos_compiler_artifact::semantic::world::ReturnFlowV1::Value,
        lifecycle: telos_compiler_artifact::semantic::world::NativeLifecycleSpecV1 {
            since: None,
            deprecated_since: None,
            replacement: None,
        },
    }];
    image.conformance_heads = vec![ConformanceHeadRecordV1 {
        head_id: telos_compiler_artifact::semantic::world::StableConformanceHeadRefV1 {
            source_impl: impl_id.clone(),
            index: 0,
        },
        source_module: module.clone(),
        target: ConformanceTargetV1::Declaration { declaration: owner.clone() },
        target_type: ArtifactTypeId(0),
        trait_ref: TraitRefV1 {
            declaration: owner.clone(),
            arguments: vec![],
        },
        generic_signature: None,
        authorized: true,
        eligible: true,
    }];
    image.conditional_inherent_sets = vec![telos_compiler_artifact::semantic::world::ConditionalInherentSetV1 {
        target: telos_compiler_artifact::semantic::world::InherentImplTargetV1::Declaration { declaration: owner.clone() },
        domains: vec![telos_compiler_artifact::semantic::world::InherentImplDomainV1 {
            impl_id: impl_id.clone(),
            target: telos_compiler_artifact::semantic::world::InherentImplTargetV1::Declaration { declaration: owner.clone() },
            head_type: ArtifactTypeId(0),
            generic_signature: None,
            constraints: vec![],
        }],
        members: vec![telos_compiler_artifact::semantic::world::ConditionalInherentMemberV1 {
            impl_id: impl_id.clone(),
            member_order: 0,
            is_conditionally_applicable: true,
            callable: callable.clone(),
            signature: image.callable_signatures[0].clone(),
            visibility: VisibilityV1::Public,
            source_member_index: 0,
            is_requirement: false,
        }],
    }];
    let denotation = SemanticDenotationV1::BehavioralFamily {
        family: BehavioralFamilyDenotationV1 {
            receiver_type: ArtifactTypeId(0),
            receiver_application: None,
            spec: BehavioralFamilySpecV1::Exact {
                selector: ExactSelectorV1 {
                    base: TypeMemberSelectorV1::Named { name: "run".into() },
                    kind: SelectorKindV1::Method,
                    slots: vec![SelectorSlotV1::Positional],
                },
            },
            members: vec![
                CapturedBehavioralMemberV1 {
                    operation: operation.clone(),
                    target: target.clone(),
                    conditional: None,
                },
                CapturedBehavioralMemberV1 {
                    operation,
                    target,
                    conditional: Some(selection),
                },
            ],
        },
    };
    image.callable_analyses[0].expressions = vec![CallableExpressionRowV1 {
        ordinal: 0,
        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        knowledge: telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Unknown {
            reason: telos_compiler_artifact::semantic::aggregates::UnknownReasonV1::NoTypeEvidence,
        },
        callable: None,
        conditional_dispatch: None,
        causal_invalidity: telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::Clean,
        conditional_capability: None,
        trait_dispatch: None,
        trait_dispatch_candidates: None,
        contextual_realization: None,
        explanation: None,
        binding_read_safety: None,
        binding_read: None,
        binding_write: None,
        status: telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Ready,
        denotation: Some(denotation.clone()),
        call_specialization: None,
    }];

    image
        .validate(&Default::default())
        .expect("serialized conditional member should authorize the captured selection");
    image.encode().expect("valid captured behavioral targets should encode");

    let mut missing_member_authority = image;
    missing_member_authority.conditional_inherent_sets.clear();
    assert!(missing_member_authority.validate(&Default::default()).is_err());
}

#[test]
fn external_behavioral_family_targets_are_deferred_but_require_exact_prefix_authority() {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeMemberSelectorV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        BehavioralFamilyDenotationV1, BehavioralFamilySpecV1, CapturedBehavioralMemberV1, ExactSelectorV1, FamilyOperationShapeV1, InvocationTargetV1,
        SelectorKindV1, SemanticDenotationV1,
    };
    use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};
    use telos_type_meta::allocation::AllocationBudget;

    let mut world = current_world(world(CallableAnalysisStatusV1::Complete));
    world.type_graph.kinds.push(KindV1::Type);
    world.type_graph.types.push(TypeEntryV1 {
        kind: ArtifactKindId(0),
        form: TypeV1::Unit,
    });
    let mut owner = owner_ref();
    owner.module.project = StableProjectRef::Builtin {
        namespace: "dependency".into(),
        version: "1".into(),
    };
    let upstream = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(owner),
        side: StableDispatchSide::Instance,
        selector: "value".into(),
    };
    let mut expression = expression_row(0);
    expression.denotation = Some(SemanticDenotationV1::BehavioralFamily {
        family: BehavioralFamilyDenotationV1 {
            receiver_type: ArtifactTypeId(0),
            receiver_application: None,
            spec: BehavioralFamilySpecV1::Exact {
                selector: ExactSelectorV1 {
                    base: TypeMemberSelectorV1::Named { name: "value".into() },
                    kind: SelectorKindV1::Getter,
                    slots: vec![],
                },
            },
            members: vec![CapturedBehavioralMemberV1 {
                operation: FamilyOperationShapeV1 {
                    kind: SelectorKindV1::Getter,
                    slots: vec![],
                },
                target: InvocationTargetV1::Behavioral { callable: upstream.clone() },
                conditional: None,
            }],
        },
    });
    world.callable_analyses[0].expressions = vec![expression];
    let limits = ValidationLimits::default();

    world.validate(&limits).expect("wire validation defers upstream authority");
    let observed = std::cell::Cell::new(0);
    let admit = |target: &StableCallableRef, _: &mut AllocationBudget| {
        assert_eq!(target, &upstream);
        observed.set(observed.get() + 1);
        Ok(())
    };
    let mut budget = AllocationBudget::new(1 << 20);
    world.validate_with_upstream_callable_authority(&limits, &mut budget, Some(&admit)).unwrap();
    assert_eq!(observed.get(), 1);

    let reject = |_: &StableCallableRef, _: &mut AllocationBudget| {
        Err(ArtifactError::from(ValidationError::ReferentialIntegrity(
            "missing exact upstream callable".into(),
        )))
    };
    let mut budget = AllocationBudget::new(1 << 20);
    let before = budget.remaining();
    assert!(world.validate_with_upstream_callable_authority(&limits, &mut budget, Some(&reject)).is_err());
    assert_eq!(budget.remaining(), before, "failed admission is transactional");

    // Even an approving dependency lookup cannot authorize a missing local
    // callable. Local declaration authority remains mandatory.
    let Some(SemanticDenotationV1::BehavioralFamily { family }) = world.callable_analyses[0].expressions[0].denotation.as_mut() else {
        panic!("missing family denotation");
    };
    let InvocationTargetV1::Behavioral { callable } = &mut family.members[0].target else {
        unreachable!()
    };
    callable.owner = StableCallableOwnerRef::Declaration(owner_ref());
    let unexpected = |_: &StableCallableRef, _: &mut AllocationBudget| panic!("local dangling target was deferred");
    let mut budget = AllocationBudget::new(1 << 20);
    let error = world
        .validate_with_upstream_callable_authority(&limits, &mut budget, Some(&unexpected))
        .unwrap_err();
    assert!(error.to_string().contains("no local callable authority"), "{error}");
}

#[test]
fn static_family_graph_members_require_exact_callable_authority() {
    use telos_compiler_artifact::semantic::static_value::{ArtifactStaticValueId, StaticValueV1};
    use telos_compiler_artifact::semantic::type_store::{
        ArtifactFamilyTypeId, ArtifactKindId, ArtifactTypeId, FamilyMemberKindV1, FamilyMemberV1, FamilyV1, KindV1, OperationV1,
        SelectorKindV1 as TypeSelectorKind, TypeEntryV1, TypeMemberSelectorV1, TypeV1,
    };
    use telos_compiler_artifact::semantic::world::{BehavioralFamilySpecV1, ExactSelectorV1, SelectorKindV1};
    use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};
    use telos_type_meta::{Fingerprint128, allocation::AllocationBudget};

    let limits = ValidationLimits::default();
    let mut owner = owner_ref();
    owner.module.project = StableProjectRef::Builtin {
        namespace: "dependency".into(),
        version: "1".into(),
    };
    let upstream = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(owner),
        side: StableDispatchSide::Instance,
        selector: "value".into(),
    };
    for paired in [false, true] {
        let mut image = current_world(world(CallableAnalysisStatusV1::Complete));
        image.type_graph.kinds.push(KindV1::Type);
        image.type_graph.types.extend([
            TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Unit,
            },
            TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Family {
                    family: ArtifactFamilyTypeId(0),
                },
            },
        ]);
        image.type_graph.families.push(FamilyV1 {
            members: vec![FamilyMemberV1 {
                operation: OperationV1 {
                    kind: TypeSelectorKind::Getter,
                    slots: vec![],
                },
                kind: FamilyMemberKindV1::Value,
                ty: ArtifactTypeId(0),
            }],
        });
        let graph = if paired { &mut image.type_graph.values } else { &mut image.static_values };
        graph.values.extend([
            StaticValueV1::Unit,
            StaticValueV1::BoundFamily {
                allocation_module: owner_ref().module,
                allocation_owner: Fingerprint128::ZERO,
                allocation_revision: Fingerprint128::ZERO,
                ordinal: 0,
                receiver: ArtifactStaticValueId(0),
                receiver_type: ArtifactTypeId(0),
                family_type: ArtifactTypeId(1),
                spec: BehavioralFamilySpecV1::Exact {
                    selector: ExactSelectorV1 {
                        base: TypeMemberSelectorV1::Named { name: "value".into() },
                        kind: SelectorKindV1::Getter,
                        slots: vec![],
                    },
                },
                viewer: owner_ref().module,
                members: vec![upstream.clone()],
            },
        ]);
        image.validate(&limits).expect("wire validation defers dependency authority");
        let observed = std::cell::Cell::new(0);
        let admit = |target: &StableCallableRef, _: &mut AllocationBudget| {
            assert_eq!(target, &upstream);
            observed.set(observed.get() + 1);
            Ok(())
        };
        let mut budget = AllocationBudget::new(1 << 20);
        image.validate_with_upstream_callable_authority(&limits, &mut budget, Some(&admit)).unwrap();
        assert_eq!(observed.get(), 1, "paired={paired}");
        let reject = |_: &StableCallableRef, _: &mut AllocationBudget| {
            Err(ArtifactError::from(ValidationError::ReferentialIntegrity(
                "missing exact upstream callable".into(),
            )))
        };
        let mut budget = AllocationBudget::new(1 << 20);
        let before = budget.remaining();
        assert!(image.validate_with_upstream_callable_authority(&limits, &mut budget, Some(&reject)).is_err());
        assert_eq!(budget.remaining(), before);

        // A locally embedded signature for a dependency must not bypass
        // the authenticated prefix, even when its identity is exact.
        let mut forged = image.clone();
        let mut signature = declared_const_signature();
        signature.callable = upstream.clone();
        let StableCallableOwnerRef::Declaration(owner) = &upstream.owner else {
            unreachable!()
        };
        signature.owner = owner.clone();
        signature.selector = upstream.selector.clone();
        forged.callable_signatures.push(signature);
        let external = [owner.module.project.clone()];
        let mut budget = AllocationBudget::new(1 << 20);
        let error = forged
            .validate_with_scoped_callable_authority(&limits, &mut budget, Some(&external), Some(&reject))
            .unwrap_err();
        assert!(error.to_string().contains("missing exact upstream callable"), "{error}");
        assert_eq!(budget.remaining(), before);
        let mut budget = AllocationBudget::new(1 << 20);
        forged
            .validate_with_scoped_callable_authority(&limits, &mut budget, Some(&external), Some(&admit))
            .unwrap();
        assert_eq!(observed.get(), 2, "paired={paired}: embedded row must not suppress the prefix lookup");

        let graph = if paired { &mut image.type_graph.values } else { &mut image.static_values };
        let StaticValueV1::BoundFamily { members, .. } = &mut graph.values[1] else {
            unreachable!()
        };
        members[0].owner = StableCallableOwnerRef::Declaration(owner_ref());
        let unexpected = |_: &StableCallableRef, _: &mut AllocationBudget| panic!("local dangling target was deferred");
        let mut budget = AllocationBudget::new(1 << 20);
        let error = image
            .validate_with_upstream_callable_authority(&limits, &mut budget, Some(&unexpected))
            .unwrap_err();
        assert!(error.to_string().contains("no local callable authority"), "{error}");
    }
}

#[test]
fn static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set() {
    use telos_compiler_artifact::semantic::world::{
        CallableBudgetKindV1, CallableBudgetReportV1, CallableExpressionStatusV1, SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V8,
    };

    let cases = [
        (CallableBudgetKindV1::StaticFuel, "static fuel"),
        (CallableBudgetKindV1::StaticSemanticBytes, "static semantic bytes"),
        (CallableBudgetKindV1::StaticCallDepth, "static call depth"),
    ];

    for (kind, label) in cases {
        let mut world = valid_static_callable_world();
        let mut expression = expression_row(0);
        expression.status = CallableExpressionStatusV1::BudgetExceeded {
            report: CallableBudgetReportV1 { kind, limit: 64, used: 65 },
        };
        world.callable_analyses[0].expressions = vec![expression];

        let encoded = world
            .encode()
            .unwrap_or_else(|error| panic!("{label} report encodes in current schema: {error}"));
        assert_eq!(u32::from_le_bytes(encoded[..4].try_into().unwrap()), SEMANTIC_WORLD_SCHEMA_CURRENT);
        let decoded =
            SemanticWorldV4::decode(&encoded, &Default::default()).unwrap_or_else(|error| panic!("{label} report decodes in current schema: {error}"));
        assert_eq!(decoded, world, "{label} report should round trip without changing its kind or counts");

        let mut misdeclared_v8 = encoded;
        misdeclared_v8[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V8.to_le_bytes());
        assert!(
            SemanticWorldV4::decode(&misdeclared_v8, &Default::default()).is_err(),
            "schema V8 must reject the V9-only {label} tag"
        );
    }

    let mut old_world = valid_static_callable_world();
    let mut expression = expression_row(0);
    expression.status = CallableExpressionStatusV1::BudgetExceeded {
        report: CallableBudgetReportV1 {
            kind: CallableBudgetKindV1::Steps,
            limit: 10_000,
            used: 10_001,
        },
    };
    old_world.callable_analyses[0].expressions = vec![expression];
    let old_bytes = old_world.encode().expect("old budget report encodes");
    let decoded = SemanticWorldV4::decode(&old_bytes, &Default::default()).expect("current schema reports round-trip");
    assert_eq!(decoded, old_world);
}

#[test]
fn proof_predicate_op_round_trips_in_schema_v10_and_validates_goal_closure() {
    use telos_compiler_artifact::semantic::aggregates::{TraitRefV1, TypeTermV1};
    use telos_compiler_artifact::semantic::operational::{OperationalOpV1, ProofPredicateGoalV1};
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{
        EnumRequirementSourceV1, GenericConformanceKeyV1, SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V8, SEMANTIC_WORLD_SCHEMA_V9,
        TraitSurfaceRecordV1,
    };

    let bool_declaration = StableDeclarationRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: vec!["bool".into()].into_boxed_slice(),
        },
        path: vec!["Bool".into()].into_boxed_slice(),
    };
    let with_root = |root: OperationalOpV1| {
        let mut world = valid_static_callable_world();
        world.type_graph.kinds = vec![KindV1::Type];
        world.type_graph.types = vec![
            TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Nominal {
                    declaration: bool_declaration.clone(),
                },
            },
            TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Nominal { declaration: owner_ref() },
            },
        ];
        world.static_callable_bodies[0].program.root = root;
        world
    };
    let predicate = |goal, result_type| OperationalOpV1::ProofPredicate { goal, result_type };
    let equivalent = |left, right| ProofPredicateGoalV1::Equivalent {
        left: ArtifactTypeId(left),
        right: ArtifactTypeId(right),
    };

    let legacy = with_root(OperationalOpV1::Tuple { elements: vec![] });
    let legacy_bytes = legacy.encode().expect("legacy-compatible world encodes");
    let decoded_legacy = SemanticWorldV4::decode(&legacy_bytes, &Default::default()).expect("legacy-compatible world decodes in current schema");
    assert_eq!(decoded_legacy, legacy);

    let valid = with_root(predicate(equivalent(1, 0), ArtifactTypeId(0)));
    valid.validate(&Default::default()).expect("closed symbolic goal with Bool result validates");
    let encoded = valid.encode().expect("proof predicate world encodes");
    assert_eq!(u32::from_le_bytes(encoded[..4].try_into().unwrap()), SEMANTIC_WORLD_SCHEMA_CURRENT);
    let decoded = SemanticWorldV4::decode(&encoded, &Default::default()).expect("current schema decodes the symbolic goal");
    assert_eq!(decoded, valid, "proof predicate goal survives the codec exactly");

    for schema in [SEMANTIC_WORLD_SCHEMA_V8, SEMANTIC_WORLD_SCHEMA_V9] {
        let mut relabeled = encoded.clone();
        relabeled[..4].copy_from_slice(&schema.to_le_bytes());
        assert!(
            SemanticWorldV4::decode(&relabeled, &Default::default()).is_err(),
            "schema V{schema} must reject the V10-only proof predicate tag"
        );
    }

    let reject = |world: SemanticWorldV4, why: &str| assert!(world.validate(&Default::default()).is_err(), "{why}");
    reject(with_root(predicate(equivalent(1, 0), ArtifactTypeId(1))), "result domain must be Bool");
    reject(
        with_root(predicate(equivalent(9, 0), ArtifactTypeId(0))),
        "goal operands must be closed over the type graph",
    );
    reject(
        with_root(predicate(
            ProofPredicateGoalV1::Conforms {
                key: GenericConformanceKeyV1 {
                    subject: TypeTermV1::Canonical { ty: ArtifactTypeId(1) },
                    trait_ref: TraitRefV1 {
                        declaration: owner_ref(),
                        arguments: vec![],
                    },
                },
            },
            ArtifactTypeId(0),
        )),
        "conformance goal needs a nominal trait surface",
    );

    let mut wrong_arity = with_root(predicate(
        ProofPredicateGoalV1::Conforms {
            key: GenericConformanceKeyV1 {
                subject: TypeTermV1::Canonical { ty: ArtifactTypeId(1) },
                trait_ref: TraitRefV1 {
                    declaration: owner_ref(),
                    arguments: vec![ArtifactTypeId(0)],
                },
            },
        },
        ArtifactTypeId(0),
    ));
    wrong_arity.trait_surfaces.push(TraitSurfaceRecordV1 {
        declaration: owner_ref(),
        generic_signature: None,
        header_source: EnumRequirementSourceV1 {
            module: owner_ref().module,
            range: SpanV1 { start: 0, end: 0 },
        },
        direct_supertraits: Vec::new(),
        transitive_supertraits: Vec::new(),
        members: vec![],
        associated_types: vec![],
        diagnostics: vec![],
    });
    reject(wrong_arity, "conformance goal must match the trait surface's zero-argument arity");
}

#[test]
fn typed_native_arm_round_trips_in_v17_semantic_world() {
    use telos_compiler_artifact::semantic::world::{ImplementationKindV1, NativeSurfaceIdV2, SEMANTIC_WORLD_SCHEMA_CURRENT};

    let mut current = current_world(world(CallableAnalysisStatusV1::Complete));
    current.callable_analyses.clear();
    let mut signature = declared_const_signature();
    signature.implementation = ImplementationKindV1::Native;
    signature.static_call_contract = StaticCallContractV1::RuntimeOrdinary;
    signature.native_id = Some(NativeSurfaceIdV2 {
        owner: "Int".into(),
        side: 0,
        selector: "~/(_)".into(),
        arm: "Float".into(),
    });
    current.callable_signatures = vec![signature];
    let encoded = current.encode().expect("typed native signature encodes");
    assert_eq!(&encoded[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
    let restored = SemanticWorldV4::decode(&encoded, &Default::default()).expect("typed native signature decodes");
    assert_eq!(restored.callable_signatures[0].native_id, current.callable_signatures[0].native_id);

    let limits = telos_compiler_artifact::ValidationLimits {
        max_string_bytes: 12,
        ..Default::default()
    };
    current.validate(&limits).expect("the short arm fits the bound");
    current.callable_signatures[0].native_id.as_mut().unwrap().arm = "FloatArmTooLong".into();
    assert!(current.validate(&limits).is_err(), "oversized native arm must be rejected");
}

#[test]
fn exact_case_slot_read_round_trip_and_authority() {
    use telos_compiler_artifact::semantic::aggregates::*;
    use telos_compiler_artifact::semantic::type_store::*;
    use telos_compiler_artifact::semantic::world::*;

    let owner = owner_ref();
    let variant = telos_type_meta::identity::StableVariantRef {
        owner: owner.clone(),
        selector: "Item(_)".into(),
    };
    let mut image = world(CallableAnalysisStatusV1::Complete);
    let nominal = ArtifactTypeId(0);
    let exact = ArtifactTypeId(1);
    let variant_type = ArtifactVariantTypeId(0);
    image.type_graph.kinds = vec![KindV1::Type];
    image.type_graph.types = vec![
        TypeEntryV1 {
            kind: ArtifactKindId(0),
            form: TypeV1::Nominal { declaration: owner.clone() },
        },
        TypeEntryV1 {
            kind: ArtifactKindId(0),
            form: TypeV1::ExactCase {
                variant: variant_type,
                enum_type: nominal,
            },
        },
    ];
    image.type_graph.variants = vec![variant.clone()];
    image.structural_contracts.enum_contracts.push(EnumInfoV1 {
        owner: owner.clone(),
        root_form: nominal,
        generic_signature: None,
        static_data: None,
        default_result_type: nominal,
        variants: vec![variant.clone()],
    });
    image.enum_requirements.push(EnumRequirementOwnerV1 {
        owner: owner.clone(),
        requirements: vec![],
        case_statuses: vec![],
    });
    let declared_type = DeclaredTypeFactV1 {
        state: DeclaredTypeStateV1::Known {
            term: TypeTermV1::Canonical { ty: nominal },
        },
        basis: DeclaredTypeBasisV1::SourceAnnotation,
    };
    image.structural_contracts.variant_contracts.push(VariantInfoV1 {
        variant: variant.clone(),
        variant_type,
        shape: VariantShapeV1::Constructor,
        payload_kind: PayloadKindV1::Tuple,
        fields: vec![VariantFieldV1 {
            local_name: "_secret".into(),
            external_label: None,
            declared_type: declared_type.clone(),
        }],
        result_type: nominal,
        exact_case_type: exact,
        case_environment: CaseEnvironmentV1 {
            bindings: vec![],
            equalities: vec![],
        },
        constructor: Some(VariantConstructorV1 {
            generic_signature: None,
            parameters: vec![VariantConstructorParameterV1 {
                external_label: None,
                local_name: "_secret".into(),
                declared_type,
            }],
            result_type: nominal,
            exact_case_type: exact,
        }),
        visibility: VariantVisibilityV1 {
            name: VisibilityV1::Public,
            construct: VisibilityV1::Public,
            payload: VisibilityV1::Public,
        },
    });
    let analysis = &mut image.callable_analyses[0];
    analysis.callable.owner = StableCallableOwnerRef::Variant(variant.clone());
    analysis.constructor_super_initializer = None;
    analysis.expressions = vec![expression_row(0)];
    analysis.associated_resolutions = vec![CallableAssociatedResolutionV1 {
        expression: 0,
        owner_form: exact,
        lookup_owner: owner.clone(),
        family: None,
        kind: CallableAssociatedResolutionKindV1::VariantSlotRead {
            variant: variant.clone(),
            index: 0,
            value_type: nominal,
        },
    }];
    let mut image = current_world(image);
    let callable = image.callable_analyses[0].callable.clone();
    let mut signature = declared_const_signature();
    signature.callable = callable.clone();
    image.callable_signatures = vec![signature];
    use telos_compiler_artifact::semantic::operational::OperationalOpV1;
    image.static_callable_bodies = vec![StaticCallableBodyRecordV1 {
        callable,
        lane: StaticCallableBodyLaneV1::PublicEntry,
        program: StaticCallableProgramV1 {
            applications: Default::default(),
            parameter_count: 0,
            local_count: 0,
            root: OperationalOpV1::VariantSlotRead {
                variant: variant.clone(),
                index: 0,
            },
            calls: vec![],
            patterns: vec![],
            conformance_evidence: vec![],
            static_constant_reads: vec![],
        },
    }];
    let bytes = image.encode().expect("encode slot read");
    let decoded = SemanticWorldV4::decode(&bytes, &Default::default()).expect("decode checked slot read");
    assert_eq!(
        decoded.callable_analyses[0].associated_resolutions,
        image.callable_analyses[0].associated_resolutions
    );

    assert_eq!(decoded.static_callable_bodies, image.static_callable_bodies);
    let mut forged_operation = image.clone();
    forged_operation.static_callable_bodies[0].program.root = OperationalOpV1::VariantSlotRead {
        variant: variant.clone(),
        index: 1,
    };
    assert!(forged_operation.validate(&Default::default()).is_err());

    let mut old_schema = bytes.clone();
    old_schema[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V31.to_le_bytes());
    assert!(SemanticWorldV4::decode(&old_schema, &Default::default()).is_err());

    let mut wrong_owner = image.clone();
    wrong_owner.callable_analyses[0].callable.owner = StableCallableOwnerRef::Declaration(owner);
    assert!(wrong_owner.validate(&Default::default()).is_err());

    let mut wrong_side = image.clone();
    wrong_side.callable_analyses[0].callable.side = StableDispatchSide::Class;
    assert!(wrong_side.validate(&Default::default()).is_err());

    let mut wrong_receiver = image.clone();
    wrong_receiver.callable_analyses[0].associated_resolutions[0].owner_form = nominal;
    assert!(wrong_receiver.validate(&Default::default()).is_err());

    let mut wrong_field = image;
    if let CallableAssociatedResolutionKindV1::VariantSlotRead { index, .. } = &mut wrong_field.callable_analyses[0].associated_resolutions[0].kind {
        *index = 1;
    }
    assert!(wrong_field.validate(&Default::default()).is_err());
}

#[test]
fn declaration_pattern_sites_reject_unknown_subjects_and_refutable_roots() {
    use telos_compiler_artifact::semantic::world::CallablePatternSiteKindV1;

    let mut world = callable_proof_world();
    world.validate(&Default::default()).expect("baseline if-let proof");
    world.callable_analyses[0].pattern_site_resolutions[0].kind = CallablePatternSiteKindV1::Declaration;
    assert!(world.validate(&Default::default()).is_err());
}

#[test]
fn upstream_structural_invocations_require_exact_authenticated_prefix() {
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeV1};
    use telos_compiler_artifact::semantic::world::{AssociatedMemberV1, AssociatedValueDenotationV1, InvocationTargetV1, SemanticDenotationV1};
    use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};
    use telos_type_meta::{allocation::AllocationBudget, identity::StableVariantRef};
    let mut owner = owner_ref();
    owner.module.project = StableProjectRef::Builtin {
        namespace: "dependency".into(),
        version: "1".into(),
    };
    let variant = StableVariantRef {
        owner: owner.clone(),
        selector: "Some(_)".into(),
    };
    let cases = [
        (
            AssociatedMemberV1::Variant { variant: variant.clone() },
            InvocationTargetV1::VariantConstructor { variant },
        ),
        (
            AssociatedMemberV1::DataConstructor { owner: owner.clone() },
            InvocationTargetV1::DataConstructor { owner: owner.clone() },
        ),
        (
            AssociatedMemberV1::DataComponent {
                owner: owner.clone(),
                index: 0,
            },
            InvocationTargetV1::DataComponent {
                owner: owner.clone(),
                index: 0,
            },
        ),
    ];
    let external = [owner.module.project.clone()];
    let limits = ValidationLimits::default();
    for (member, target) in cases {
        let mut image = current_world(world(CallableAnalysisStatusV1::Complete));
        image.type_graph.kinds.push(KindV1::Type);
        image.type_graph.types.push(TypeEntryV1 {
            kind: ArtifactKindId(0),
            form: TypeV1::Nominal { declaration: owner.clone() },
        });
        let mut expression = expression_row(0);
        expression.denotation = Some(SemanticDenotationV1::AssociatedValue {
            value: AssociatedValueDenotationV1::Exact {
                owner_form: ArtifactTypeId(0),
                lookup_owner: owner.clone(),
                member,
                target: Some(target.clone()),
            },
        });
        image.callable_analyses[0].expressions = vec![expression];
        image.validate(&limits).expect("wire validation defers external structural authority");
        let observed = std::cell::Cell::new(0);
        let admit = |actual: &InvocationTargetV1, _: &mut AllocationBudget| {
            assert_eq!(actual, &target);
            observed.set(observed.get() + 1);
            Ok(())
        };
        let reject = |_: &InvocationTargetV1, _: &mut AllocationBudget| {
            Err(ArtifactError::from(ValidationError::ReferentialIntegrity(
                "no exact admitted constructor or component".into(),
            )))
        };
        let mut budget = AllocationBudget::new(1 << 20);
        image
            .validate_with_scoped_invocation_authority(&limits, &mut budget, Some(&external), None, Some(&admit))
            .unwrap();
        assert_eq!(observed.get(), 1);
        for callback in [
            None,
            Some(&reject as &dyn Fn(&InvocationTargetV1, &mut AllocationBudget) -> Result<(), ArtifactError>),
        ] {
            let mut budget = AllocationBudget::new(1 << 20);
            let before = budget.remaining();
            assert!(
                image
                    .validate_with_scoped_invocation_authority(&limits, &mut budget, Some(&external), None, callback)
                    .is_err()
            );
            assert_eq!(budget.remaining(), before);
        }
        let mut budget = AllocationBudget::new(1 << 20);
        assert!(
            image
                .validate_with_scoped_invocation_authority(&limits, &mut budget, Some(&[]), None, Some(&admit))
                .is_err()
        );
        assert_eq!(observed.get(), 1, "unallowlisted owner must not reach dependency callback");
    }
}
