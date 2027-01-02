use std::collections::BTreeSet;

use telos_compiler_artifact::executable::compatibility::{CompilationProfileV1, ExecutableCompatibilityV1};
use telos_compiler_artifact::executable::constant::{
    ConstantRecipeV1, ContractRecipeV1, MethodBodyV1, MethodOriginV1, MethodRecipeV1, MethodSignatureKindV1, MethodSignatureV1, SelectorBaseV1,
    SelectorKindPatternV1, SelectorKindV1, SelectorPatternV1, SelectorSlotV1, StableClassRefV1, VisibilityV1,
};
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
use telos_compiler_artifact::executable::module::{PortableBootstrapModuleV1, PortableBootstrapPlanV1, PortableModuleV1, PortableSourceMapV1};
use telos_compiler_artifact::executable::module::{PortableClassAllocationV1, PortableClassRecipeV2};
use telos_compiler_artifact::executable::prototype::{
    ConstantId, ExecutablePrototypeLimitsV1, ParameterShapeV1, PortableCaseAnchorKindV1, PortableCaseProvenanceAnchorV1, PortableCaseTraitSiteV1,
    PortablePrototypeV1, PortableSendSiteKindV1, PortableSendSiteV2, PrototypeId, PrototypeOwnerV1, RestKindV1, SemanticPoolId, SourceMapId, UpvalueCaptureV1,
};
use telos_compiler_artifact::executable::semantic::{
    PortableCallEnvironmentV1, PortableConformanceSlotV1, PortableExistentialAlternativeV1, PortableExistentialEvidenceRecipeV1, PortableExistentialPackSpecV1,
    PortableExistentialViewRecipeV1, PortableExistentialViewSlotV1, PortableSemanticPoolV1, PortableTraitInvocationV1, PortableTraitRequirementInvocationV1,
    PortableTraitRequirementSlotV1, PortableTraitRequirementV1, PortableTraitSelectionTargetV1,
};
use telos_compiler_artifact::executable::staging::StagedExecutableSectionV1;
use telos_compiler_artifact::module_world::SpanV1;
use telos_compiler_artifact::{
    ArtifactDigest, ArtifactError, BinaryReader, CodecError, SectionFlags, SectionKind, TELOSC_CONTAINER_SCHEMA_V2, TELOSC_MIN_READER_SCHEMA_V2,
    TeloscCapabilities, TeloscContainerBuilder, TeloscContainerView, TeloscHeaderV2, TeloscPackageIdentity, ValidationLimits,
};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableImplRef, StableModuleRef, StableProjectRef, StableVariantRef,
};

fn module_ref() -> StableModuleRef {
    StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        },
        path: Box::new(["test".into()]),
    }
}

fn dependency_callable() -> StableCallableRef {
    StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "dependency".into(),
                    version: "1.0.0".into(),
                },
                path: Box::new(["lib".into()]),
            },
            path: Box::new(["Provider".into()]),
        }),
        side: StableDispatchSide::Instance,
        selector: "read".into(),
    }
}

fn empty_semantic_pool() -> PortableSemanticPoolV1 {
    PortableSemanticPoolV1 {
        type_recipes: Vec::new(),
        kind_recipes: Vec::new(),
        enum_specs: Vec::new(),
        variant_targets: Vec::new(),
        data_specs: Vec::new(),
        data_targets: Vec::new(),
        data_constructions: Vec::new(),
        anonymous_products: Vec::new(),
        call_environments: Vec::new(),
        associated_targets: Vec::new(),
        family_descriptors: Vec::new(),
        conditional_families: Vec::new(),
        acquired_families: Vec::new(),
        trait_family_members: Vec::new(),
        assumed_family_members: Vec::new(),
        existential_family_members: Vec::new(),
        family_operations: Vec::new(),
        family_candidate_sets: Vec::new(),
        family_restriction_specs: Vec::new(),
        trait_invocations: Vec::new(),
        trait_requirement_invocations: Vec::new(),
        existential_requirement_invocations: Vec::new(),
        existential_packs: Vec::new(),
        type_parameter_class_receivers: Vec::new(),
        type_tests: Vec::new(),
        runtime_test_carriers: Vec::new(),
        exact_value_types: Vec::new(),
        proxy_creation_specs: Vec::new(),
        type_test_surfaces: Vec::new(),
        variant_constructions: Vec::new(),
        runtime_intrinsics: Vec::new(),
        runtime_intrinsic_wrapper_certificates: Vec::new(),
        console_intrinsics: Vec::new(),
        checked_existential_packs: Vec::new(),
        trait_call_selectors: Vec::new(),
        provenance: None,
    }
}

fn image() -> ExecutableImageV1 {
    let module = module_ref();
    let native_anchors = Vec::new();
    let primordial_roles = Vec::new();
    ExecutableImageV1 {
        compatibility: ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &native_anchors, &primordial_roles).unwrap(),
        modules: vec![PortableModuleV1 {
            identity: module.clone(),
            initializer: PrototypeId(0),
            linked_reads: Vec::new(),
            source: SourceMapId(0),
            eager: true,
        }],
        prototypes: vec![PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::ModuleInitializer { module: module.clone() },
            code: vec![PortableInstructionV1::Return {}],
            constants: Vec::<ConstantId>::new(),
            max_slots: 1,
            arity: 0,
            upvalues: Vec::new(),
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: Vec::new(),
                rest: None::<RestKindV1>,
            },
            name: "test initializer".into(),
            local_names: Vec::new(),
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            spans: vec![SpanV1 { start: 0, end: 0 }],
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            family_restriction_sites: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
        }],
        constants: Vec::new(),
        semantic_pools: vec![empty_semantic_pool()],
        classes: Vec::new(),
        native_anchors,
        primordial_roles,
        source_maps: vec![PortableSourceMapV1 {
            logical_uri: "universe://test.telos".into(),
            module: module.clone(),
            line_starts: vec![0],
            source_span: Some(SpanV1 { start: 0, end: 0 }),
        }],
        detached_methods: Vec::new(),
        bootstrap: PortableBootstrapPlanV1 {
            native_runtime_roles: Vec::new(),
            eager_modules: vec![PortableBootstrapModuleV1 {
                module,
                initializer: PrototypeId(0),
            }],
            deferred_modules: Vec::new(),
            required_declarations: Vec::new(),
        },
    }
}

fn container_header(capabilities: TeloscCapabilities) -> TeloscHeaderV2 {
    TeloscHeaderV2 {
        container_schema: TELOSC_CONTAINER_SCHEMA_V2,
        minimum_reader_schema: TELOSC_MIN_READER_SCHEMA_V2,
        package_identity: TeloscPackageIdentity::universe(),
        semantic_model_version: 1,
        stable_identity_schema: telos_compiler_artifact::header::STABLE_IDENTITY_SCHEMA_V1,
        module_semantic_abi: telos_compiler_artifact::header::MODULE_SEMANTIC_ABI_V2,
        semantic_artifact_abi: telos_compiler_artifact::header::SEMANTIC_ARTIFACT_ABI_V3,
        query_fingerprint_abi: telos_compiler_artifact::header::QUERY_FINGERPRINT_ABI_V3,
        native_surface_schema_version: 1,
        native_catalog_fingerprint: [0; 16],
        type_metadata_schema_version: 1,
        capabilities,
        source_digest: ArtifactDigest::ZERO,
        interface_digest: ArtifactDigest::ZERO,
        semantic_digest: ArtifactDigest::ZERO,
        query_digest: ArtifactDigest::ZERO,
        metadata_digest: ArtifactDigest::ZERO,
        artifact_digest: ArtifactDigest::ZERO,
        section_count: 0,
    }
}

fn checked_site(instruction: u32, construction: u32) -> PortableSendSiteV2 {
    PortableSendSiteV2 {
        instruction,
        kind: PortableSendSiteKindV1::Checked { construction },
        caller_surface: None,
        proven_arguments: None,
        proven_result: None,
        actual_scalar_arguments: None,
        tuple_at: None,
    }
}

fn proven_site(instruction: u32) -> PortableSendSiteV2 {
    PortableSendSiteV2 {
        instruction,
        kind: PortableSendSiteKindV1::Proven,
        caller_surface: None,
        proven_arguments: None,
        proven_result: None,
        actual_scalar_arguments: None,
        tuple_at: None,
    }
}

fn decode_prototype(bytes: &[u8]) -> Result<PortablePrototypeV1, ArtifactError> {
    let mut budget = AllocationBudget::new(1024 * 1024);
    PortablePrototypeV1::decode(bytes, &ValidationLimits::default(), &ExecutablePrototypeLimitsV1::default(), &mut budget)
}

fn two_send_prototype() -> PortablePrototypeV1 {
    let mut prototype = image().prototypes.remove(0);
    prototype.code = vec![
        PortableInstructionV1::Invoke { operand0: 0, operand1: 0 },
        PortableInstructionV1::InvokeSpecialized {
            operand0: 0,
            operand1: 0,
            operand2: 0,
        },
        PortableInstructionV1::Return {},
    ];
    prototype.spans = vec![SpanV1 { start: 0, end: 0 }; 3];
    prototype
}

fn case_trait_prototype() -> PortablePrototypeV1 {
    let mut prototype = two_send_prototype();
    prototype.owner = PrototypeOwnerV1::Callable {
        callable: dependency_callable(),
    };
    prototype.max_slots = 2;
    prototype.code = vec![
        PortableInstructionV1::GetLocal { operand0: 0 },
        PortableInstructionV1::IsVariant { operand0: 0 },
        PortableInstructionV1::GetVariantPayload { operand0: 0 },
        PortableInstructionV1::GetLocal { operand0: 1 },
        PortableInstructionV1::Invoke { operand0: 1, operand1: 0 },
        PortableInstructionV1::InvokeCaseTraitRequirement {
            slot: 0,
            case_local: 0,
            variant: 0,
        },
        PortableInstructionV1::Return {},
    ];
    prototype.spans = vec![SpanV1 { start: 0, end: 0 }; prototype.code.len()];
    prototype.case_trait_sites = vec![PortableCaseTraitSiteV1 { instruction: 5, operation: 7 }];
    prototype.case_provenance_anchors = vec![
        PortableCaseProvenanceAnchorV1 {
            instruction: 1,
            kind: PortableCaseAnchorKindV1::VariantTest { match_expression: 3, arm: 0 },
        },
        PortableCaseProvenanceAnchorV1 {
            instruction: 2,
            kind: PortableCaseAnchorKindV1::Payload {
                match_expression: 3,
                arm: 0,
                binding: 2,
                field: 0,
            },
        },
        PortableCaseProvenanceAnchorV1 {
            instruction: 3,
            kind: PortableCaseAnchorKindV1::BindingRead { expression: 8 },
        },
        PortableCaseProvenanceAnchorV1 {
            instruction: 4,
            kind: PortableCaseAnchorKindV1::CheckedCall {
                expression: 9,
                case_local: 0,
                variant: 0,
            },
        },
    ];
    prototype
}

fn case_trait_image() -> ExecutableImageV1 {
    let mut image = image();
    let mut prototype = case_trait_prototype();
    prototype.code = vec![
        PortableInstructionV1::InvokeCaseTraitRequirement {
            slot: 0,
            case_local: 0,
            variant: 0,
        },
        PortableInstructionV1::Return {},
    ];
    prototype.spans = vec![SpanV1 { start: 0, end: 0 }; prototype.code.len()];
    prototype.case_trait_sites = vec![PortableCaseTraitSiteV1 { instruction: 0, operation: 7 }];
    prototype.case_provenance_anchors.clear();
    image.prototypes.push(prototype);

    let trait_owner = StableDeclarationRef {
        module: module_ref(),
        path: vec!["ProbeTrait".into()].into(),
    };
    image.semantic_pools[0].variant_targets.push(StableVariantRef {
        owner: trait_owner.clone(),
        selector: "Item".into(),
    });
    image.semantic_pools[0]
        .trait_requirement_invocations
        .push(PortableTraitRequirementInvocationV1 {
            requirement: PortableTraitRequirementV1 {
                owner: trait_owner,
                selector: "compare".into(),
                side: StableDispatchSide::Instance,
            },
            requirement_slot: 0,
            call_environment: None,
        });
    image.compatibility = ExecutableCompatibilityV1::current_v31(CompilationProfileV1::Debug, &[], &[]).unwrap();
    image
}

#[test]
fn prototype_send_sites_round_trip_proven_and_checked_rows() {
    let mut prototype = two_send_prototype();
    prototype.send_sites = vec![checked_site(0, 7), proven_site(1)];
    let bytes = prototype.encode().unwrap();
    assert_eq!(decode_prototype(&bytes).unwrap(), prototype);
}

#[test]
fn prototype_case_sites_and_all_anchor_kinds_round_trip_in_v31() {
    let prototype = case_trait_prototype();
    let bytes = prototype.encode().unwrap();
    assert_eq!(decode_prototype(&bytes).unwrap(), prototype);

    let caps = ExecutablePrototypeLimitsV1 {
        max_case_trait_sites: 0,
        ..Default::default()
    };
    let mut budget = AllocationBudget::new(1024 * 1024);
    assert!(PortablePrototypeV1::decode(&bytes, &ValidationLimits::default(), &caps, &mut budget).is_err());
    assert_eq!(budget.requested(), 0, "failed case-site decode is transactional");

    let caps = ExecutablePrototypeLimitsV1 {
        max_case_provenance_anchors: 0,
        ..Default::default()
    };
    let mut budget = AllocationBudget::new(1024 * 1024);
    assert!(PortablePrototypeV1::decode(&bytes, &ValidationLimits::default(), &caps, &mut budget).is_err());
    assert_eq!(budget.requested(), 0, "failed provenance-anchor decode is transactional");
}

#[test]
fn v31_case_image_round_trips_and_v30_noncase_image_keeps_legacy_shape() {
    let case_image = case_trait_image();
    assert!(case_image.requires_executable_schema_v31());
    let case_bytes = case_image.encode().unwrap();
    let mut budget = AllocationBudget::new(8 * 1024 * 1024);
    assert_eq!(
        ExecutableImageV1::decode(&case_bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap(),
        case_image
    );

    let mut legacy = image();
    legacy.compatibility = ExecutableCompatibilityV1::current_v30(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let legacy_bytes = legacy.encode().unwrap();
    let mut budget = AllocationBudget::new(8 * 1024 * 1024);
    assert_eq!(
        ExecutableImageV1::decode(&legacy_bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap(),
        legacy
    );
}

#[test]
fn v30_case_opcode_or_metadata_cannot_be_admitted_after_downgrade() {
    let mut with_rows = case_trait_image();
    with_rows.compatibility = ExecutableCompatibilityV1::current_v30(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(with_rows.requires_executable_schema_v31());
    assert!(with_rows.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
    assert!(with_rows.encode_unchecked().is_err(), "V30 cannot encode nonempty V31 rows");

    let mut without_rows = case_trait_image();
    without_rows.prototypes[1].case_trait_sites.clear();
    without_rows.prototypes[1].case_provenance_anchors.clear();
    without_rows.compatibility = ExecutableCompatibilityV1::current_v30(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(without_rows.requires_executable_schema_v31(), "the opcode alone prevents downgrade");
    assert!(without_rows.validate_structure(&ExecutableImageLimitsV1::default()).is_err());

    let mut bad_abi = case_trait_image();
    bad_abi.compatibility.portable_bytecode_abi = 17;
    assert!(bad_abi.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
}

#[test]
fn v31_case_rows_reject_bad_instruction_kinds_and_aggregate_caps() {
    let mut missing_site = case_trait_prototype();
    missing_site.case_trait_sites.clear();
    assert!(missing_site.encode().is_err(), "every case opcode requires one site row");

    let mut duplicate_site = case_trait_prototype();
    let duplicate = duplicate_site.case_trait_sites[0];
    duplicate_site.case_trait_sites.push(duplicate);
    assert!(duplicate_site.encode().is_err(), "case site instruction keys must be unique");

    let mut wrong_site = case_trait_prototype();
    wrong_site.case_trait_sites[0].instruction = 0;
    assert!(wrong_site.encode().is_err(), "a site cannot point at a non-case opcode");

    let mut wrong_anchor = case_trait_prototype();
    wrong_anchor.case_provenance_anchors[0].instruction = 6;
    assert!(wrong_anchor.encode().is_err(), "VariantTest must point at IsVariant");

    let mut wrong_payload = case_trait_prototype();
    wrong_payload.case_provenance_anchors[1].kind = PortableCaseAnchorKindV1::Payload {
        match_expression: 3,
        arm: 0,
        binding: 2,
        field: 1,
    };
    assert!(wrong_payload.encode().is_err(), "payload field must match GetVariantPayload operand");

    let case_image = case_trait_image();
    let caps = ExecutableImageLimitsV1 {
        max_total_case_trait_sites: 0,
        ..Default::default()
    };
    assert!(case_image.validate_structure(&caps).is_err());
    let caps = ExecutableImageLimitsV1 {
        max_total_case_provenance_anchors: 0,
        ..Default::default()
    };
    let mut anchored_image = case_trait_image();
    anchored_image.prototypes[1] = case_trait_prototype();
    let bytes = anchored_image.encode_unchecked().unwrap();
    let mut budget = AllocationBudget::new(8 * 1024 * 1024);
    assert!(ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &caps, &mut budget).is_err());
    assert_eq!(budget.requested(), 0, "failed aggregate provenance-anchor decode is transactional");

    let mut metadata_only = image();
    metadata_only.prototypes[0].case_trait_sites = vec![PortableCaseTraitSiteV1 { instruction: 0, operation: 7 }];
    assert!(metadata_only.requires_executable_schema_v31(), "metadata alone requires V31");
}

#[test]
fn v32_binding_initialization_anchors_round_trip_and_reject_v31_encode_or_decode() {
    let mut prototype = case_trait_prototype();
    prototype.code.insert(5, PortableInstructionV1::SetLocal { operand0: 2 });
    prototype.spans.insert(5, prototype.spans[0].clone());
    for site in &mut prototype.case_trait_sites {
        if site.instruction >= 5 {
            site.instruction += 1;
        }
    }
    for anchor in &mut prototype.case_provenance_anchors {
        if anchor.instruction >= 5 {
            anchor.instruction += 1;
        }
    }
    prototype.case_provenance_anchors.push(PortableCaseProvenanceAnchorV1 {
        instruction: 5,
        kind: PortableCaseAnchorKindV1::BindingInitialization {
            binding: 4,
            producer_expression: 9,
        },
    });
    prototype.case_provenance_anchors.sort_by_key(|anchor| anchor.instruction);

    assert!(prototype.has_binding_initialization_anchors());
    let encoded = prototype.encode().expect("V32 encodes BindingInitialization");
    let decoded = decode_prototype(&encoded).expect("V32 decodes BindingInitialization");
    assert_eq!(decoded, prototype);

    // A-N19: encoding V32-only anchor under V31 is rejected.
    let mut v31_image = case_trait_image();
    v31_image.prototypes[1] = prototype.clone();
    v31_image.compatibility = ExecutableCompatibilityV1::current_v31(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(
        v31_image.validate_structure(&ExecutableImageLimitsV1::default()).is_err(),
        "V31 image must reject V32 BindingInitialization anchors"
    );
    assert!(
        v31_image.encode_unchecked().is_err(),
        "V31 image encoder must reject V32 BindingInitialization anchors"
    );

    // Non-SetLocal anchor is rejected by structural validation.
    let mut wrong_op = prototype.clone();
    wrong_op.case_provenance_anchors.retain(|anchor| anchor.instruction != 5);
    wrong_op.case_provenance_anchors.push(PortableCaseProvenanceAnchorV1 {
        instruction: 0,
        kind: PortableCaseAnchorKindV1::BindingInitialization {
            binding: 4,
            producer_expression: 9,
        },
    });
    wrong_op.case_provenance_anchors.sort_by_key(|anchor| anchor.instruction);
    assert!(wrong_op.encode().is_err(), "BindingInitialization requires SetLocal");
}

#[test]
fn prototype_send_site_rejects_unknown_kind_tag() {
    let mut prototype = two_send_prototype();
    prototype.send_sites = vec![proven_site(1)];
    let mut bytes = prototype.encode().unwrap();
    // An absent surface and absent proven contract take three bytes after the
    // kind tag. Six empty u32-counted row families follow the send-site row.
    let tag = bytes.len() - 4 - 6 * size_of::<u32>();
    assert_eq!(bytes[tag], 0);
    bytes[tag] = 2;
    assert!(matches!(
        decode_prototype(&bytes),
        Err(ArtifactError::Codec(CodecError::InvalidTag {
            type_name: "PortableSendSiteKindV1",
            tag: 2,
        }))
    ));
}

#[test]
fn prototype_send_site_accepts_invoke_specialized() {
    let mut prototype = two_send_prototype();
    prototype.send_sites = vec![checked_site(1, 3)];
    let bytes = prototype.encode().unwrap();
    assert_eq!(decode_prototype(&bytes).unwrap(), prototype);
}

#[test]
fn prototype_send_site_contract_rejects_non_send_instruction() {
    let mut prototype = two_send_prototype();
    prototype.send_sites = vec![proven_site(2)];
    assert!(prototype.encode().is_err());
}

#[test]
fn executable_schema_below_seven_rejects_send_site_contract_metadata() {
    let mut image = image();
    image.prototypes[0].send_sites = vec![checked_site(0, 0)];
    assert!(image.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
}

#[test]
fn executable_schema_seven_rejects_absent_send_site_construction() {
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v7(CompilationProfileV1::Debug, &image.native_anchors, &image.primordial_roles).unwrap();
    image.prototypes[0].send_sites = vec![checked_site(0, 0)];
    assert!(image.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
}

#[test]
fn executable_schema_below_ten_rejects_proven_send_site_rows() {
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v9(CompilationProfileV1::Debug, &image.native_anchors, &image.primordial_roles).unwrap();
    image.prototypes[0] = two_send_prototype();
    image.prototypes[0].send_sites = vec![proven_site(1)];
    assert!(image.requires_executable_schema_v10());
    assert!(image.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
}

#[test]
fn executable_schema_ten_round_trips_proven_send_site_rows() {
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v10(CompilationProfileV1::Debug, &image.native_anchors, &image.primordial_roles).unwrap();
    image.prototypes[0] = two_send_prototype();
    image.prototypes[0].send_sites = vec![proven_site(0), proven_site(1)];
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
}

fn caller_surface_image() -> ExecutableImageV1 {
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1};

    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v14(CompilationProfileV1::Debug, &[], &[]).unwrap();
    image.prototypes[0] = two_send_prototype();
    image.prototypes[0].send_sites = vec![PortableSendSiteV2 {
        caller_surface: Some(0),
        ..proven_site(0)
    }];
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
    pool.exact_value_types
        .push(PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(0) });
    image
}

#[test]
fn executable_schema_fourteen_round_trips_caller_surface_and_reads_schema_thirteen() {
    let mut image = caller_surface_image();
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);

    image.compatibility = ExecutableCompatibilityV1::current_v13(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(image.encode().is_err(), "schema 13 cannot encode caller surfaces");
    image.prototypes[0].send_sites[0].caller_surface = None;
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
}

#[test]
fn executable_schema_fifteen_preserves_proven_contracts_without_changing_fourteen() {
    let mut image = caller_surface_image();
    let v14_bytes = image.encode().unwrap();
    image.prototypes[0].send_sites[0].proven_arguments = Some(0);
    image.prototypes[0].send_sites[0].proven_result = Some(0);
    assert!(image.encode().unwrap_err().to_string().contains("schema 15"));

    image.compatibility = ExecutableCompatibilityV1::current_v15(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let v15_bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&v15_bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);

    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let legacy = ExecutableImageV1::decode(&v14_bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(legacy, caller_surface_image());
    assert_eq!(legacy.prototypes[0].send_sites[0].proven_arguments, None);
    assert_eq!(legacy.prototypes[0].send_sites[0].proven_result, None);
}

#[test]
fn executable_schema_fourteen_rejects_out_of_range_caller_surface() {
    let mut image = caller_surface_image();
    image.prototypes[0].send_sites[0].caller_surface = Some(1);
    let error = image.encode().expect_err("caller surface must index the prototype's semantic pool");
    assert!(error.to_string().contains("references absent caller surface 1"), "{error}");
}

#[test]
fn executable_image_encoding_is_deterministic_and_round_trips() {
    let original = image();
    let first = original.encode().unwrap();
    let second = original.encode().unwrap();
    assert_eq!(first, second);

    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&first, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);
    assert!(budget.requested() > 0);
}

#[test]
fn reified_type_test_targets_round_trip_and_require_schema_eight() {
    use telos_compiler_artifact::executable::semantic::{PortableReifiedTypeTestV1, PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1};

    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v8(CompilationProfileV1::Debug, &[], &[]).unwrap();
    original.semantic_pools[0]
        .type_recipes
        .push(PortableTypeRecipeV1::Special { name: "Any".into() });
    original.semantic_pools[0].type_tests.push(PortableReifiedTypeTestV1 {
        target: PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(0) },
        viewer: module_ref(),
    });
    original.prototypes[0].code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::TypeTestReified { index: 0, negated: true },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 3];
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);

    original.compatibility = ExecutableCompatibilityV1::current_v7(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(original.encode().is_err(), "schema 7 cannot carry reified type tests");
}

#[test]
fn exact_value_types_round_trip_and_require_schema_nine() {
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1};

    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v9(CompilationProfileV1::Debug, &[], &[]).unwrap();
    original.semantic_pools[0]
        .type_recipes
        .push(PortableTypeRecipeV1::Special { name: "Any".into() });
    original.semantic_pools[0]
        .exact_value_types
        .push(PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(0) });
    original.prototypes[0].code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::RetainRuntimeType { index: 0 },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 3];
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);

    original.compatibility = ExecutableCompatibilityV1::current_v8(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(
        original.encode().is_err(),
        "schema 8 cannot carry exact value type retention instructions or entries"
    );
}

#[test]
fn legacy_semantic_pool_wire_shapes_preserve_empty_reified_targets() {
    for compatibility in [
        ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).unwrap(),
        ExecutableCompatibilityV1::current_with_existentials(CompilationProfileV1::Debug, &[], &[]).unwrap(),
        ExecutableCompatibilityV1::current_v5(CompilationProfileV1::Debug, &[], &[]).unwrap(),
        ExecutableCompatibilityV1::current_v7(CompilationProfileV1::Debug, &[], &[]).unwrap(),
        ExecutableCompatibilityV1::current_v8(CompilationProfileV1::Debug, &[], &[]).unwrap(),
    ] {
        let mut original = image();
        original.compatibility = compatibility;
        let bytes = original.encode().unwrap();
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
        assert_eq!(decoded, original);
        assert!(decoded.semantic_pools[0].type_tests.is_empty());
        assert!(decoded.semantic_pools[0].exact_value_types.is_empty());
    }
}

#[test]
fn executable_decode_budget_is_transactional_at_n_and_n_minus_one() {
    let bytes = image().encode().unwrap();
    let mut exact = AllocationBudget::new(4 * 1024 * 1024);
    ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut exact).unwrap();
    let requested = exact.requested();

    let mut one_short = AllocationBudget::new(requested - 1);
    let error = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut one_short).unwrap_err();
    assert!(matches!(error, ArtifactError::Allocation(_)));
    assert_eq!(one_short.requested(), 0, "failed decode must not publish a partial charge");

    let mut exact_limit = AllocationBudget::new(requested);
    ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut exact_limit).unwrap();
    assert_eq!(exact_limit.requested(), requested);
}

#[test]
fn executable_decode_rejects_tight_dimensions_oversized_strings_and_truncation() {
    let bytes = image().encode().unwrap();
    let caps = ExecutableImageLimitsV1 {
        max_modules: 0,
        ..Default::default()
    };
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    assert!(ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &caps, &mut budget).is_err());
    assert_eq!(budget.requested(), 0);

    let limits = ValidationLimits {
        max_string_bytes: 2,
        ..Default::default()
    };
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    assert!(ExecutableImageV1::decode(&bytes, &limits, &ExecutableImageLimitsV1::default(), &mut budget).is_err());
    assert_eq!(budget.requested(), 0);

    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    assert!(
        ExecutableImageV1::decode(
            &bytes[..bytes.len() - 1],
            &ValidationLimits::default(),
            &ExecutableImageLimitsV1::default(),
            &mut budget
        )
        .is_err()
    );
    assert_eq!(budget.requested(), 0);
}

#[test]
fn executable_constant_recipe_tags_round_trip_with_exact_scalar_bits_and_graph_edges() {
    let mut original = image();
    let module = module_ref();
    let class = StableClassRefV1 {
        declaration: StableDeclarationRef {
            module: module.clone(),
            path: vec!["Fixture".into()].into_boxed_slice(),
        },
        side: StableDispatchSide::Instance,
    };
    original.classes.push(PortableClassRecipeV2 {
        class: class.clone(),
        allocation: PortableClassAllocationV1::SourceDeclared,
        superclass: None,
        metaclass: None,
        fields: Vec::new(),
        field_count: 0,
        immutable_slots: Vec::new(),
        native_repr: false,
        sealed: false,
        is_abstract: false,
        is_base: false,
    });
    original.classes.push(PortableClassRecipeV2 {
        class: StableClassRefV1 {
            declaration: class.declaration.clone(),
            side: StableDispatchSide::Class,
        },
        allocation: PortableClassAllocationV1::SourceDeclared,
        superclass: None,
        metaclass: None,
        fields: Vec::new(),
        field_count: 0,
        immutable_slots: Vec::new(),
        native_repr: false,
        sealed: false,
        is_abstract: false,
        is_base: false,
    });
    original
        .classes
        .sort_by(|left, right| (&left.class.declaration, left.class.side).cmp(&(&right.class.declaration, right.class.side)));
    original.compatibility = ExecutableCompatibilityV1::current_v5(CompilationProfileV1::Debug, &[], &[]).unwrap();
    original.constants = vec![
        ConstantRecipeV1::None,
        ConstantRecipeV1::Unit,
        ConstantRecipeV1::EmptyRecord,
        ConstantRecipeV1::EmptyPack,
        ConstantRecipeV1::Boolean { value: true },
        ConstantRecipeV1::Integer { bits: (-42_i64) as u64 },
        ConstantRecipeV1::Float { bits: 0x7ff8_0000_0000_0042 },
        ConstantRecipeV1::Character { scalar: 0x1f680 },
        ConstantRecipeV1::Symbol { text: "symbol".into() },
        ConstantRecipeV1::String { text: "string".into() },
        ConstantRecipeV1::BigInteger {
            negative: true,
            magnitude: vec![0, 0, 0x80],
        },
        ConstantRecipeV1::Class { reference: class.clone() },
        ConstantRecipeV1::Module { module: module.clone() },
        ConstantRecipeV1::ClosureTemplate {
            prototype: PrototypeId(0),
            module: module.clone(),
            lexical_class: Some(class.clone()),
            super_anchor: Some(class.clone()),
        },
        ConstantRecipeV1::Method {
            recipe: MethodRecipeV1 {
                body: MethodBodyV1::Closure { template: ConstantId(13) },
                signature: MethodSignatureV1 {
                    selector: "run".into(),
                    kind: MethodSignatureKindV1::Method { slots: 1 },
                    positional_arity: 0,
                    rest: None,
                },
                holder: Some(class.clone()),
                access_owner: Some(class.clone()),
                visibility: VisibilityV1::Public,
                origin: MethodOriginV1 {
                    module: Some(module.clone()),
                    package: None,
                    project: None,
                },
                contracts: Some(vec![ContractRecipeV1 {
                    predicate: "pre".into(),
                    value: ConstantId(0),
                }]),
                attributes: vec![ConstantId(1)],
                attributes_frozen: true,
            },
        },
        ConstantRecipeV1::SelectorPattern {
            pattern: SelectorPatternV1 {
                base: SelectorBaseV1::Named { name: "run".into() },
                kind: SelectorKindPatternV1::Exact { kind: SelectorKindV1::Method },
                prefix: vec![SelectorSlotV1::Label { label: "input".into() }],
                suffix: vec![SelectorSlotV1::Positional],
                has_gap: true,
            },
        },
        ConstantRecipeV1::Vector { elements: vec![ConstantId(4)] },
        ConstantRecipeV1::FrozenArray { elements: vec![ConstantId(5)] },
        ConstantRecipeV1::Tuple {
            positionals: vec![ConstantId(6)],
            labels: vec!["label".into()],
            labeled_values: vec![ConstantId(7)],
        },
        ConstantRecipeV1::Record {
            labels: vec!["field".into()],
            values: vec![ConstantId(8)],
        },
        ConstantRecipeV1::Pack {
            positionals: vec![ConstantId(9)],
            labels: vec!["rest".into()],
            labeled_values: vec![ConstantId(10)],
        },
        ConstantRecipeV1::Nil,
    ];
    original.prototypes[0].constants = (0..u32::try_from(original.constants.len()).unwrap()).map(ConstantId).collect();

    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);
    assert!(!decoded.classes[0].is_base, "schema 5 preserves closed-class eligibility");
}

#[test]
fn legacy_class_recipes_keep_their_wire_shape_and_open_policy() {
    let class = StableClassRefV1 {
        declaration: StableDeclarationRef {
            module: module_ref(),
            path: vec!["LegacyFixture".into()].into_boxed_slice(),
        },
        side: StableDispatchSide::Instance,
    };
    for schema in 1..=4 {
        let mut image = image();
        image.compatibility = match schema {
            1 | 2 => {
                let mut compatibility = ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).unwrap();
                compatibility.executable_schema = schema;
                compatibility
            }
            3 => ExecutableCompatibilityV1::current_with_existentials(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            4 => ExecutableCompatibilityV1::current_v4(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            _ => unreachable!(),
        };
        image.classes.push(PortableClassRecipeV2 {
            class: class.clone(),
            allocation: PortableClassAllocationV1::SourceDeclared,
            superclass: None,
            metaclass: None,
            fields: Vec::new(),
            field_count: 0,
            immutable_slots: Vec::new(),
            native_repr: false,
            sealed: false,
            is_abstract: false,
            is_base: true,
        });

        let bytes = image.encode().expect("legacy class rows retain their old shape");
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
            .expect("legacy class recipes decode");
        assert!(decoded.classes[0].is_base, "schema {schema} recipes preserve prior openness");
    }
}

#[test]
fn closed_class_recipes_cannot_be_downgraded_to_schemas_one_through_four() {
    let class = StableClassRefV1 {
        declaration: StableDeclarationRef {
            module: module_ref(),
            path: vec!["ClosedFixture".into()].into_boxed_slice(),
        },
        side: StableDispatchSide::Instance,
    };
    for schema in 1..=4 {
        let mut image = image();
        image.compatibility = match schema {
            1 | 2 => {
                let mut compatibility = ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).unwrap();
                compatibility.executable_schema = schema;
                compatibility
            }
            3 => ExecutableCompatibilityV1::current_with_existentials(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            4 => ExecutableCompatibilityV1::current_v4(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            _ => unreachable!(),
        };
        image.classes.push(PortableClassRecipeV2 {
            class: class.clone(),
            allocation: PortableClassAllocationV1::SourceDeclared,
            superclass: None,
            metaclass: None,
            fields: Vec::new(),
            field_count: 0,
            immutable_slots: Vec::new(),
            native_repr: false,
            sealed: false,
            is_abstract: false,
            is_base: false,
        });
        assert!(image.encode().is_err(), "schema {schema} cannot discard closed-class policy");
    }
}

#[test]
fn prototype_round_trip_preserves_owner_parameters_upvalues_and_spans() {
    let mut prototype = image().prototypes.remove(0);
    prototype.owner = PrototypeOwnerV1::Nested {
        parent: PrototypeId(3),
        ordinal: 9,
    };
    prototype.max_slots = 3;
    prototype.arity = 2;
    prototype.upvalues = vec![UpvalueCaptureV1::Local(1), UpvalueCaptureV1::Upvalue(0)];
    prototype.parameters = ParameterShapeV1 {
        fixed_positionals: 2,
        fixed_labels: vec!["named".into()],
        rest: Some(RestKindV1::Split),
    };
    prototype.name = "nested callable".into();
    prototype.local_names = vec!["self".into(), "first".into(), "second".into()];
    prototype.spans = vec![SpanV1 { start: 4, end: 8 }];

    let bytes = prototype.encode().unwrap();
    let mut budget = AllocationBudget::new(1024 * 1024);
    let decoded = PortablePrototypeV1::decode(&bytes, &ValidationLimits::default(), &ExecutablePrototypeLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, prototype);
}

#[test]
fn prototype_decoder_applies_string_limit_to_owner_identity() {
    let mut prototype = image().prototypes.remove(0);
    let PrototypeOwnerV1::ModuleInitializer { module } = &mut prototype.owner else {
        unreachable!();
    };
    *module = StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "u".into(),
            version: "1".into(),
        },
        path: vec!["owner-string-that-exceeds-the-limit".into()].into_boxed_slice(),
    };
    prototype.name.clear();
    prototype.source = SourceMapId(0);
    let bytes = prototype.encode().unwrap();
    let common = ValidationLimits {
        max_string_bytes: 8,
        ..Default::default()
    };
    let mut budget = AllocationBudget::new(1024 * 1024);
    assert!(PortablePrototypeV1::decode(&bytes, &common, &ExecutablePrototypeLimitsV1::default(), &mut budget).is_err());
    assert_eq!(budget.requested(), 0);
}

#[test]
fn executable_image_rejects_dangling_bootstrap_and_prototype_references() {
    let mut bad_initializer = image();
    bad_initializer.modules[0].initializer = PrototypeId(1);
    assert!(bad_initializer.validate_structure(&ExecutableImageLimitsV1::default()).is_err());

    let mut bad_bootstrap = image();
    bad_bootstrap.bootstrap.eager_modules[0].initializer = PrototypeId(1);
    assert!(bad_bootstrap.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
}

#[test]
fn staged_executable_section_is_optional_until_validation_authorizes_it() {
    let image = image();
    let staged = StagedExecutableSectionV1::from_image(&image).unwrap();
    let expected_payload = image.encode().unwrap();
    assert_eq!(staged.schema_version(), telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V2);
    assert_eq!(staged.payload(), expected_payload);

    let mut builder = TeloscContainerBuilder::new(container_header(TeloscCapabilities::empty()));
    builder.add_section(
        SectionKind::ModuleWorld,
        telos_compiler_artifact::module_world::MODULE_WORLD_SCHEMA_V2,
        SectionFlags::REQUIRED,
        Vec::new(),
    );
    builder.add_section(
        SectionKind::SemanticWorld,
        telos_compiler_artifact::semantic::world::SEMANTIC_WORLD_SCHEMA_V9,
        SectionFlags::REQUIRED,
        Vec::new(),
    );
    builder.stage_executable_section(staged).unwrap();
    let bytes = builder.build().unwrap();
    let view = TeloscContainerView::parse(&bytes, &ValidationLimits::default()).unwrap();
    assert!(!view.header().capabilities.contains(TeloscCapabilities::PORTABLE_EXECUTABLE));
    assert_eq!(view.get_section(SectionKind::Executable), Some(expected_payload.as_slice()));

    let mut authorized_header = container_header(TeloscCapabilities::PORTABLE_EXECUTABLE);
    authorized_header.section_count = 0;
    let mut builder = TeloscContainerBuilder::new(authorized_header);
    let error = builder
        .stage_executable_section(StagedExecutableSectionV1::from_image(&image).unwrap())
        .unwrap_err();
    assert!(matches!(
        error,
        ArtifactError::Container(telos_compiler_artifact::ContainerError::UnvalidatedExecutableCapability)
    ));
}

#[test]
fn schema_two_round_trips_foreign_detached_method_references_and_schema_one_remains_readable() {
    let callable = dependency_callable();
    let mut current = image();
    current.compatibility.executable_schema = telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V2;
    current.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V2;
    current.constants.push(ConstantRecipeV1::DetachedMethodRef { callable: callable.clone() });
    let bytes = current.encode().expect("encode schema two image");
    assert_eq!(
        u32::from_le_bytes(bytes[..4].try_into().expect("schema word")),
        telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V2
    );

    let mut budget = AllocationBudget::new(64 * 1024);
    let decoded =
        ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).expect("decode schema two image");
    assert_eq!(decoded.constants.last(), Some(&ConstantRecipeV1::DetachedMethodRef { callable }));

    let mut mismatched = bytes.clone();
    mismatched[4..8].copy_from_slice(&telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V1.to_le_bytes());
    let mut mismatch_budget = AllocationBudget::new(64 * 1024);
    let error = ExecutableImageV1::decode(
        &mismatched,
        &ValidationLimits::default(),
        &ExecutableImageLimitsV1::default(),
        &mut mismatch_budget,
    )
    .expect_err("outer and compatibility schema versions must agree");
    assert!(
        matches!(&error, telos_compiler_artifact::ArtifactError::Codec(_)),
        "schema mismatch is a codec error, got {error}"
    );

    let mut legacy = image();
    legacy.compatibility.executable_schema = telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V1;
    legacy.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V2;
    let legacy_bytes = legacy.encode().expect("encode legacy schema one image");
    let mut legacy_budget = AllocationBudget::new(64 * 1024);
    let legacy_decoded = ExecutableImageV1::decode(
        &legacy_bytes,
        &ValidationLimits::default(),
        &ExecutableImageLimitsV1::default(),
        &mut legacy_budget,
    )
    .expect("new reader accepts supported schema one image");
    assert_eq!(
        legacy_decoded.compatibility.executable_schema,
        telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V1
    );

    legacy.constants.push(ConstantRecipeV1::DetachedMethodRef {
        callable: dependency_callable(),
    });
    assert!(
        legacy.validate_structure(&ExecutableImageLimitsV1::default()).is_err(),
        "schema one cannot carry the new recipe"
    );
}

#[test]
fn detached_method_references_must_be_foreign_and_resolve_in_a_prefix() {
    let callable = dependency_callable();
    let mut dependent = image();
    dependent.constants.push(ConstantRecipeV1::DetachedMethodRef { callable: callable.clone() });
    dependent
        .validate_structure(&ExecutableImageLimitsV1::default())
        .expect("foreign reference has valid structure");

    let mut dependency = image();
    let dependency_module = match &callable.owner {
        StableCallableOwnerRef::Declaration(declaration) => declaration.module.clone(),
        _ => unreachable!("test callable uses declaration owner"),
    };
    dependency.modules[0].identity = dependency_module.clone();
    dependency.source_maps[0].module = dependency_module;
    assert!(
        dependent.validate_upstream_over(&[&dependency]).is_err(),
        "missing canonical detached method must fail composition"
    );

    dependency
        .detached_methods
        .push(telos_compiler_artifact::executable::module::PortableDetachedMethodV1 {
            callable: callable.clone(),
            method_constant: ConstantId(0),
        });
    dependent
        .validate_upstream_over(&[&dependency])
        .expect("dependency canonical row resolves the foreign reference");

    let mut self_callable = dependency_callable();
    self_callable.owner = StableCallableOwnerRef::Declaration(StableDeclarationRef {
        module: module_ref(),
        path: Box::new(["Local".into()]),
    });
    let mut self_reference = image();
    self_reference.constants.push(ConstantRecipeV1::DetachedMethodRef { callable: self_callable });
    assert!(
        self_reference.validate_structure(&ExecutableImageLimitsV1::default()).is_err(),
        "self-reference is not a foreign recipe"
    );
}

fn conformance_owner(local_id: u32) -> StableImplRef {
    StableImplRef {
        module: module_ref(),
        local_id,
    }
}

#[test]
fn conformance_witness_must_name_an_admitted_conformance_owner() {
    let witness_owner = conformance_owner(7);
    let mut witnessed = image();
    witnessed.semantic_pools[0].call_environments.push(PortableCallEnvironmentV1 {
        callable: dependency_callable(),
        bindings: Vec::new(),
        conformance_slots: vec![PortableConformanceSlotV1::Selection {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Conformance(witness_owner.clone()),
                side: StableDispatchSide::Instance,
                selector: "read".into(),
            },
            selector: SelectorPatternV1 {
                base: SelectorBaseV1::Named { name: "read".into() },
                kind: SelectorKindPatternV1::AnyNamed,
                prefix: Vec::new(),
                suffix: Vec::new(),
                has_gap: false,
            },
            nested: Vec::new(),
        }],
    });
    witnessed
        .validate_structure(&ExecutableImageLimitsV1::default())
        .expect("witness row has valid structure");

    witnessed
        .validate_conformance_owners_over(&BTreeSet::from([witness_owner]))
        .expect("admitted conformance owner resolves the witness");
    let absent = witnessed.validate_conformance_owners_over(&BTreeSet::new()).unwrap_err();
    assert!(absent.to_string().contains("is not a conformance of the admitted world"), "{absent}");
    // The admitted set holds only conformance owners, so an inherent impl
    // sharing the module is absent from it and must not satisfy the witness.
    let not_conformance = witnessed.validate_conformance_owners_over(&BTreeSet::from([conformance_owner(3)])).unwrap_err();
    assert!(
        not_conformance.to_string().contains("is not a conformance of the admitted world"),
        "{not_conformance}"
    );
}

#[test]
fn existential_pack_witness_must_name_an_admitted_conformance_owner() {
    let witness_owner = conformance_owner(7);
    let mut witnessed = image();
    witnessed.semantic_pools[0].existential_packs.push(PortableExistentialPackSpecV1 {
        target_trait_ref: StableDeclarationRef {
            module: module_ref(),
            path: Box::new(["Readable".into()]),
        },
        alternatives: vec![PortableExistentialAlternativeV1 {
            discriminator: None,
            evidence: PortableExistentialEvidenceRecipeV1 {
                views: vec![PortableExistentialViewRecipeV1 {
                    trait_ref: StableDeclarationRef {
                        module: module_ref(),
                        path: Box::new(["Readable".into()]),
                    },
                    slots: vec![PortableExistentialViewSlotV1 {
                        slot: 0,
                        recipe: PortableConformanceSlotV1::Selection {
                            callable: StableCallableRef {
                                owner: StableCallableOwnerRef::Conformance(witness_owner.clone()),
                                side: StableDispatchSide::Instance,
                                selector: "read".into(),
                            },
                            selector: SelectorPatternV1 {
                                base: SelectorBaseV1::Named { name: "read".into() },
                                kind: SelectorKindPatternV1::AnyNamed,
                                prefix: Vec::new(),
                                suffix: Vec::new(),
                                has_gap: false,
                            },
                            nested: Vec::new(),
                        },
                    }],
                }],
            },
        }],
    });
    witnessed.compatibility =
        ExecutableCompatibilityV1::current_with_existentials(CompilationProfileV1::Debug, &[], &[]).expect("schema 3 compatibility header is valid");
    witnessed
        .validate_structure(&ExecutableImageLimitsV1::default())
        .expect("existential pack row has valid structure");

    witnessed
        .validate_conformance_owners_over(&BTreeSet::from([witness_owner]))
        .expect("admitted conformance owner resolves the existential pack witness");
    let absent = witnessed.validate_conformance_owners_over(&BTreeSet::new()).unwrap_err();
    assert!(absent.to_string().contains("is not a conformance of the admitted world"), "{absent}");
    let not_conformance = witnessed.validate_conformance_owners_over(&BTreeSet::from([conformance_owner(3)])).unwrap_err();
    assert!(
        not_conformance.to_string().contains("is not a conformance of the admitted world"),
        "{not_conformance}"
    );

    let bytes = witnessed.encode().expect("schema 3 encodes existential recipes");
    let mut budget = AllocationBudget::new(64 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
        .expect("schema 3 decodes existential recipes");
    assert_eq!(decoded.semantic_pools[0].existential_packs, witnessed.semantic_pools[0].existential_packs);

    witnessed.compatibility.executable_schema = telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V2;
    witnessed.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V2;
    assert!(
        witnessed.validate_structure(&ExecutableImageLimitsV1::default()).is_err(),
        "existential recipes cannot be emitted under the older schema"
    );
}

#[test]
fn trait_invocation_source_must_name_an_admitted_conformance_owner() {
    let source_owner = conformance_owner(7);
    let requirement = PortableTraitRequirementV1 {
        owner: StableDeclarationRef {
            module: module_ref(),
            path: Box::new(["Readable".into()]),
        },
        selector: "read".into(),
        side: StableDispatchSide::Instance,
    };
    let mut invoked = image();
    invoked.semantic_pools[0].trait_invocations.push(PortableTraitInvocationV1 {
        source_impl: source_owner.clone(),
        selection: PortableTraitSelectionTargetV1::Callable {
            callable: dependency_callable(),
        },
        selection_is_trait_default: false,
        requirement: requirement.clone(),
        requirement_slot: 0,
        requirement_slots: vec![PortableTraitRequirementSlotV1 { requirement, slot: 0 }],
        requirement_targets: Vec::new(),
        antecedent_slots: Vec::new(),
        type_bindings: Vec::new(),
        call_environment: None,
    });

    invoked
        .validate_conformance_owners_over(&BTreeSet::from([source_owner]))
        .expect("admitted conformance owner resolves the invocation source");
    let absent = invoked.validate_conformance_owners_over(&BTreeSet::new()).unwrap_err();
    assert!(absent.to_string().contains("is not a conformance of the admitted world"), "{absent}");
}

#[test]
fn portable_instruction_decoder_rejects_unknown_and_truncated_records() {
    let unknown_bytes = u16::MAX.to_le_bytes();
    let mut unknown = BinaryReader::new(&unknown_bytes);
    assert!(matches!(PortableInstructionV1::read_from(&mut unknown), Err(CodecError::InvalidTag { .. })));

    let mut truncated = BinaryReader::new(&[1, 0, 0]);
    assert!(matches!(PortableInstructionV1::read_from(&mut truncated), Err(CodecError::UnexpectedEof)));
}

fn schema_four_image(code: Vec<PortableInstructionV1>) -> ExecutableImageV1 {
    let mut image = image();
    image.prototypes[0].code = code;
    image.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; image.prototypes[0].code.len()];
    image.compatibility = ExecutableCompatibilityV1::current_v4(CompilationProfileV1::Debug, &[], &[]).expect("schema 4 compatibility header is valid");
    image
}

#[test]
fn schema_four_round_trips_bottom_intrinsics_and_probe_control() {
    use telos_compiler_artifact::executable::instruction::PortableBottomIntrinsicV1;
    let image = schema_four_image(vec![
        PortableInstructionV1::ArmBilateralCandidate { arity: 1, decline_offset: 2 },
        PortableInstructionV1::Return {},
        PortableInstructionV1::DisarmBilateralCandidate {},
        PortableInstructionV1::BottomIntrinsic {
            kind: PortableBottomIntrinsicV1::Unreachable,
        },
    ]);
    image
        .validate_structure(&ExecutableImageLimitsV1::default())
        .expect("schema 4 accepts probe control and intrinsics");
    let bytes = image.encode().expect("schema 4 encodes");
    let mut budget = AllocationBudget::new(64 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).expect("schema 4 decodes");
    assert_eq!(decoded.prototypes[0].code, image.prototypes[0].code);
    assert_eq!(
        decoded.compatibility.executable_schema,
        telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V4
    );
}

#[test]
fn schema_four_instructions_are_rejected_under_older_schemas() {
    use telos_compiler_artifact::executable::instruction::PortableBottomIntrinsicV1;
    let mut image = schema_four_image(vec![PortableInstructionV1::BottomIntrinsic {
        kind: PortableBottomIntrinsicV1::Unsupported,
    }]);
    image.compatibility = ExecutableCompatibilityV1::current_with_existentials(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(
        image.validate_structure(&ExecutableImageLimitsV1::default()).is_err(),
        "schema 3 cannot carry bottom intrinsics"
    );
    image.compatibility = ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(
        image.validate_structure(&ExecutableImageLimitsV1::default()).is_err(),
        "schema 2 cannot carry bottom intrinsics"
    );
}

#[test]
fn schema_four_rejects_retired_unsupported_jump_and_mismatched_abi() {
    let image = schema_four_image(vec![PortableInstructionV1::JumpIfUnsupported { operand0: 1 }, PortableInstructionV1::Return {}]);
    let error = image.validate_structure(&ExecutableImageLimitsV1::default()).unwrap_err();
    assert!(error.to_string().contains("JumpIfUnsupported"), "{error}");

    let mut mismatched = schema_four_image(vec![PortableInstructionV1::Return {}]);
    mismatched.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V3;
    assert!(mismatched.validate_structure(&ExecutableImageLimitsV1::default()).is_err());
}

#[test]
fn bottom_intrinsic_decoder_rejects_invalid_kind_tag() {
    use telos_compiler_artifact::executable::instruction::PortableBottomIntrinsicV1;
    let mut writer = telos_compiler_artifact::BinaryWriter::new();
    PortableInstructionV1::BottomIntrinsic {
        kind: PortableBottomIntrinsicV1::Unreachable,
    }
    .write_to(&mut writer);
    let mut bytes = writer.into_vec();
    *bytes.last_mut().expect("operand byte") = 9;
    let mut reader = BinaryReader::new(&bytes);
    assert!(matches!(PortableInstructionV1::read_from(&mut reader), Err(CodecError::InvalidTag { .. })));
}

#[test]
fn intrinsic_context_metadata_round_trips_and_rejects_invalid_wire_tag() {
    let mut prototype = image().prototypes.remove(0);
    prototype.owner = PrototypeOwnerV1::Nested {
        parent: PrototypeId(0),
        ordinal: 0,
    };
    prototype.needs_intrinsic_context = true;
    let bytes = prototype.encode().unwrap();
    let mut budget = AllocationBudget::new(1024 * 1024);
    let decoded = PortablePrototypeV1::decode(&bytes, &ValidationLimits::default(), &ExecutablePrototypeLimitsV1::default(), &mut budget).unwrap();
    assert!(decoded.needs_intrinsic_context);
    let mut malformed = bytes;
    *malformed.last_mut().unwrap() = 2;
    let mut budget = AllocationBudget::new(1024 * 1024);
    assert!(PortablePrototypeV1::decode(&malformed, &ValidationLimits::default(), &ExecutablePrototypeLimitsV1::default(), &mut budget).is_err());
}

#[test]
fn acquired_family_inventory_round_trips_and_requires_schema_sixteen() {
    use telos_compiler_artifact::executable::instruction::PortableFamilyKindV1;
    use telos_compiler_artifact::executable::semantic::{PortableAcquiredFamilyMemberV1, PortableAcquiredFamilyV1, PortableTraitFamilyMemberV1};
    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v15(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let old = original.encode().unwrap();
    let mut callable = dependency_callable();
    callable.selector = "read(_)".into();
    original.semantic_pools[0].acquired_families.push(PortableAcquiredFamilyV1 {
        members: vec![PortableAcquiredFamilyMemberV1 {
            callable,
            selector: "read(_)".into(),
            positional_rest: true,
            labeled_rest: false,
        }],
        conditional: None,
    });
    original.constants.push(ConstantRecipeV1::SelectorPattern {
        pattern: SelectorPatternV1 {
            base: SelectorBaseV1::Named { name: "read".into() },
            kind: SelectorKindPatternV1::AnyNamed,
            prefix: Vec::new(),
            suffix: Vec::new(),
            has_gap: true,
        },
    });
    original.prototypes[0].constants.push(ConstantId(0));
    original.prototypes[0].code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::MakeAcquiredFamily {
            spec: 0,
            kind: PortableFamilyKindV1::Pattern,
            inventory: 0,
        },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 3];
    assert!(original.encode().unwrap_err().to_string().contains("schema 16"));
    original.compatibility = ExecutableCompatibilityV1::current_v16(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let legacy = ExecutableImageV1::decode(&old, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert!(legacy.semantic_pools[0].acquired_families.is_empty());
    assert!(legacy.semantic_pools[0].trait_family_members.is_empty());
    assert!(decoded.semantic_pools[0].trait_family_members.is_empty());

    // Schema 17 adds only the per-member evidence table, retaining bytecode ABI 8.
    let mut trait_pattern = original.clone();
    let requirement = PortableTraitRequirementV1 {
        owner: StableDeclarationRef {
            module: module_ref(),
            path: Box::new(["Readable".into()]),
        },
        selector: "read(_)".into(),
        side: StableDispatchSide::Instance,
    };
    let callable = trait_pattern.semantic_pools[0].acquired_families[0].members[0].callable.clone();
    trait_pattern.semantic_pools[0].trait_invocations.push(PortableTraitInvocationV1 {
        source_impl: conformance_owner(7),
        selection: PortableTraitSelectionTargetV1::Callable { callable },
        selection_is_trait_default: false,
        requirement: requirement.clone(),
        requirement_slot: 0,
        requirement_slots: vec![PortableTraitRequirementSlotV1 { requirement, slot: 0 }],
        requirement_targets: Vec::new(),
        antecedent_slots: Vec::new(),
        type_bindings: Vec::new(),
        call_environment: None,
    });
    trait_pattern.semantic_pools[0].trait_family_members.push(PortableTraitFamilyMemberV1 {
        inventory: 0,
        member: 0,
        invocation: 0,
    });
    assert!(trait_pattern.encode().unwrap_err().to_string().contains("schema 17"));
    trait_pattern.compatibility = ExecutableCompatibilityV1::current_v17(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = trait_pattern.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, trait_pattern);

    let mut forged = trait_pattern.clone();
    forged.semantic_pools[0].trait_family_members[0].invocation = 1;
    assert!(forged.encode().unwrap_err().to_string().contains("trait Family invocation index"));
    let mut forged = trait_pattern.clone();
    forged.semantic_pools[0].trait_family_members[0].member = 1;
    assert!(forged.encode().unwrap_err().to_string().contains("trait Family member index"));
    let mut forged = trait_pattern.clone();
    let duplicate = forged.semantic_pools[0].trait_family_members[0].clone();
    forged.semantic_pools[0].trait_family_members.push(duplicate);
    assert!(forged.encode().unwrap_err().to_string().contains("duplicate trait Family member"));

    let mut bad_index = original.clone();
    bad_index.prototypes[0].code[1] = PortableInstructionV1::MakeAcquiredFamily {
        spec: 0,
        kind: PortableFamilyKindV1::Pattern,
        inventory: 1,
    };
    assert!(bad_index.encode().unwrap_err().to_string().contains("invalid acquired Family operand"));
    let mut bad_kind = original.clone();
    bad_kind.prototypes[0].code[1] = PortableInstructionV1::MakeAcquiredFamily {
        spec: 0,
        kind: PortableFamilyKindV1::Exact,
        inventory: 0,
    };
    assert!(bad_kind.encode().unwrap_err().to_string().contains("invalid acquired Family operand"));
    let mut bad_constant = original.clone();
    bad_constant.prototypes[0].code[1] = PortableInstructionV1::MakeAcquiredFamily {
        spec: 1,
        kind: PortableFamilyKindV1::Pattern,
        inventory: 0,
    };
    assert!(bad_constant.encode().unwrap_err().to_string().contains("invalid acquired Family operand"));

    original.semantic_pools[0].acquired_families[0].members[0].selector = "other(_)".into();
    assert!(original.encode().unwrap_err().to_string().contains("declaration domain"));
}

#[test]
fn attributes_schema_one_preserves_pre_acquisition_pool_wire_layout() {
    use telos_compiler_artifact::attribute::{AttributeArtifactSectionV1, AttributeSectionLimitsV1, PortableExecutableAttributeSectionV1};
    use telos_compiler_artifact::executable::semantic::PortableAcquiredFamilyV1;
    let mut section = AttributeArtifactSectionV1 {
        error_recipes: Vec::new(),
        semantic_modules: vec![],
        executable: Some(PortableExecutableAttributeSectionV1 {
            semantic_pool: empty_semantic_pool(),
            hidden_layouts: vec![],
            method_chains: vec![],
            representations: vec![],
            registrations: vec![],
            reflections: vec![],
        }),
    };
    // Schema 1, empty semantic module vector, Some executable section,
    // 24 empty legacy pool vectors, absent provenance, five empty vectors.
    let mut expected = vec![1, 0, 0, 0, 0, 0, 0, 0, 1];
    expected.extend([0; 24 * 4 + 1 + 5 * 4]);
    let bytes = section.encode().unwrap();
    assert_eq!(bytes, expected, "attribute schema one must not inherit new executable-pool fields");
    let restored = AttributeArtifactSectionV1::decode(&bytes, &ValidationLimits::default(), &AttributeSectionLimitsV1::default()).unwrap();
    assert_eq!(restored, section);
    section
        .executable
        .as_mut()
        .unwrap()
        .semantic_pool
        .acquired_families
        .push(PortableAcquiredFamilyV1 {
            members: vec![],
            conditional: None,
        });
    assert!(section.encode().is_err(), "attribute pool cannot silently lose an acquisition inventory");
}

#[test]
fn assumed_family_acquisition_requires_schema_eighteen_and_abi_nine() {
    use telos_compiler_artifact::executable::semantic::PortableTraitRequirementInvocationV1;
    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v17(CompilationProfileV1::Debug, &[], &[]).unwrap();
    original.semantic_pools[0]
        .trait_requirement_invocations
        .push(PortableTraitRequirementInvocationV1 {
            requirement: PortableTraitRequirementV1 {
                owner: StableDeclarationRef {
                    module: module_ref(),
                    path: Box::new(["Readable".into()]),
                },
                selector: "read(_)".into(),
                side: StableDispatchSide::Instance,
            },
            requirement_slot: 0,
            call_environment: None,
        });
    original.prototypes[0].code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::MakeAssumedFamily { operand0: 0 },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 3];
    assert!(original.encode().unwrap_err().to_string().contains("schema 18"));
    original.compatibility = ExecutableCompatibilityV1::current_v18(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);
    original.compatibility.portable_bytecode_abi = 8;
    assert!(original.encode().is_err());
}

#[test]
fn generalized_family_acquisition_requires_schema_nineteen_and_abi_ten() {
    use telos_compiler_artifact::executable::semantic::{
        PortableAcquiredFamilyMemberV1, PortableAcquiredFamilyV1, PortableExistentialRequirementInvocationV1, PortableTraitFamilyMemberV1,
        PortableTraitRequirementInvocationV1,
    };
    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v18(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let trait_ref = StableDeclarationRef {
        module: module_ref(),
        path: Box::new(["Readable".into()]),
    };
    let requirement = PortableTraitRequirementV1 {
        owner: trait_ref.clone(),
        selector: "read(_)".into(),
        side: StableDispatchSide::Instance,
    };
    original.semantic_pools[0]
        .existential_requirement_invocations
        .push(PortableExistentialRequirementInvocationV1 {
            trait_ref,
            requirement: requirement.clone(),
            view_hint: 0,
            slot: 0,
            erases_self_result: true,
        });
    original.prototypes[0].code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::MakeExistentialFamily { operand0: 0 },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 3];
    assert!(original.encode().unwrap_err().to_string().contains("schema 19"));
    original.compatibility = ExecutableCompatibilityV1::current_v19(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);

    let mut pattern_img = original.clone();
    pattern_img.semantic_pools[0].acquired_families.push(PortableAcquiredFamilyV1 {
        members: vec![PortableAcquiredFamilyMemberV1 {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(requirement.owner.clone()),
                selector: "read(_)".into(),
                side: StableDispatchSide::Instance,
            },
            selector: "read(_)".into(),
            positional_rest: false,
            labeled_rest: false,
        }],
        conditional: None,
    });
    pattern_img.semantic_pools[0]
        .trait_requirement_invocations
        .push(PortableTraitRequirementInvocationV1 {
            requirement,
            requirement_slot: 0,
            call_environment: None,
        });
    pattern_img.semantic_pools[0].assumed_family_members.push(PortableTraitFamilyMemberV1 {
        inventory: 0,
        member: 0,
        invocation: 0,
    });
    let bytes = pattern_img.encode().unwrap();
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, pattern_img);

    // Duplicate evidence for the same (inventory, member) across assumed and existential tables must fail closed.
    let mut duplicate = pattern_img.clone();
    duplicate.semantic_pools[0].existential_family_members.push(PortableTraitFamilyMemberV1 {
        inventory: 0,
        member: 0,
        invocation: 0,
    });
    assert!(duplicate.encode().unwrap_err().to_string().contains("duplicate existential Family member"));

    original.compatibility.portable_bytecode_abi = 9;
    assert!(original.encode().is_err());
}

#[test]
fn unbound_family_instruction_round_trips_and_requires_schema_twenty() {
    use telos_compiler_artifact::executable::instruction::PortableFamilyKindV1;
    use telos_compiler_artifact::executable::semantic::{PortableAcquiredFamilyMemberV1, PortableAcquiredFamilyV1};

    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v19(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let mut callable = dependency_callable();
    callable.selector = "read(_)".into();
    original.semantic_pools[0].acquired_families.push(PortableAcquiredFamilyV1 {
        members: vec![PortableAcquiredFamilyMemberV1 {
            callable,
            selector: "read(_)".into(),
            positional_rest: false,
            labeled_rest: false,
        }],
        conditional: None,
    });
    original.constants.push(ConstantRecipeV1::Symbol { text: "read(_)".into() });
    original.prototypes[0].constants.push(ConstantId(0));
    original.prototypes[0].code = vec![
        PortableInstructionV1::MakeUnboundFamily {
            spec: 0,
            kind: PortableFamilyKindV1::Exact,
            inventory: 0,
            callable: false,
        },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 2];

    assert!(original.encode().unwrap_err().to_string().contains("schema 20"));
    original.compatibility = ExecutableCompatibilityV1::current_v20(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);

    let mut converted = original.clone();
    converted.prototypes[0].code[0] = PortableInstructionV1::MakeUnboundFamily {
        spec: 0,
        kind: PortableFamilyKindV1::Exact,
        inventory: 0,
        callable: true,
    };
    let bytes = converted.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, converted);

    let mut bad_kind = original.clone();
    bad_kind.prototypes[0].code[0] = PortableInstructionV1::MakeUnboundFamily {
        spec: 0,
        kind: PortableFamilyKindV1::Pattern,
        inventory: 0,
        callable: false,
    };
    assert!(bad_kind.encode().unwrap_err().to_string().contains("invalid unbound Family operand"));

    let mut bad_inventory = original;
    bad_inventory.prototypes[0].code[0] = PortableInstructionV1::MakeUnboundFamily {
        spec: 0,
        kind: PortableFamilyKindV1::Exact,
        inventory: 1,
        callable: false,
    };
    assert!(bad_inventory.encode().unwrap_err().to_string().contains("invalid unbound Family operand"));
}

#[test]
fn runtime_test_carrier_instructions_round_trip_and_require_schema_twenty_two() {
    use telos_compiler_artifact::executable::semantic::{
        PortableRuntimeTestCarrierV1, PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1,
    };

    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v21(CompilationProfileV1::Debug, &[], &[]).unwrap();
    original.semantic_pools[0]
        .type_recipes
        .push(PortableTypeRecipeV1::Special { name: "Any".into() });
    original.semantic_pools[0].runtime_test_carriers.push(PortableRuntimeTestCarrierV1 {
        bound: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
        result_carrier: Some(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) }),
        viewer: module_ref(),
    });
    original.semantic_pools[0].runtime_test_carriers.push(PortableRuntimeTestCarrierV1 {
        bound: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
        result_carrier: None,
        viewer: module_ref(),
    });
    original.prototypes[0].code = vec![
        PortableInstructionV1::RuntimeTestAsTest { index: 0 },
        PortableInstructionV1::RuntimeTestAdmits { index: 1 },
        PortableInstructionV1::RuntimeTestNarrow { index: 1 },
        PortableInstructionV1::TypeTestRuntime { index: 1, negated: true },
        PortableInstructionV1::Return {},
    ];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 5];

    assert!(original.encode().unwrap_err().to_string().contains("schema 22"));

    original.compatibility = ExecutableCompatibilityV1::current_v22(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);

    let mut bad_abi = original;
    bad_abi.compatibility.portable_bytecode_abi = 11;
    assert!(bad_abi.encode().is_err());
}

#[test]
fn reify_type_form_round_trips_and_requires_schema_twenty_three() {
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1};
    let mut original = image();
    original.compatibility = ExecutableCompatibilityV1::current_v22(CompilationProfileV1::Debug, &[], &[]).unwrap();
    original.semantic_pools[0]
        .type_recipes
        .push(PortableTypeRecipeV1::Special { name: "Any".into() });
    original.semantic_pools[0]
        .exact_value_types
        .push(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) });
    original.prototypes[0].code = vec![PortableInstructionV1::ReifyTypeForm { index: 0 }, PortableInstructionV1::Return {}];
    original.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 2];
    assert!(original.encode().unwrap_err().to_string().contains("schema 23"));
    original.compatibility = ExecutableCompatibilityV1::current_v23(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let bytes = original.encode().unwrap();
    let mut budget = AllocationBudget::new(4 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, original);
    original.compatibility.portable_bytecode_abi = 12;
    assert!(original.encode().is_err(), "V23 requires ABI 13");
}

#[test]
fn schema_34_preserves_exact_callable_rest_modes_and_rejects_older_schema() {
    use telos_compiler_artifact::executable::semantic::{PortableExactCallableTypeParameterV1, PortableRestModeV1, PortableTypeRecipeId, PortableTypeRecipeV1};
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v34(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
    for rest_mode in [PortableRestModeV1::Positional, PortableRestModeV1::Labeled, PortableRestModeV1::Complete] {
        pool.type_recipes.push(PortableTypeRecipeV1::CallableExact {
            parameters: vec![PortableExactCallableTypeParameterV1 {
                label: None,
                ty: PortableTypeRecipeId(0),
                rest_mode,
            }],
            return_type: PortableTypeRecipeId(0),
        });
    }
    assert!(image.requires_executable_schema_v34());
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
    image.compatibility = ExecutableCompatibilityV1::current_v33(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(image.encode().unwrap_err().to_string().contains("schema 34"));
    image.compatibility = ExecutableCompatibilityV1::current_v34(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let PortableTypeRecipeV1::CallableExact { parameters, .. } = &mut image.semantic_pools[0].type_recipes[1] else {
        panic!("expected callable");
    };
    parameters[0].ty = PortableTypeRecipeId(999);
    assert!(image.encode().is_err(), "exact recipe children must be in range");
}

#[test]
fn schema_35_preserves_structural_rest_roles_and_rejects_older_schema() {
    use telos_compiler_artifact::executable::semantic::{
        PortableContractCallableTypeParameterV1, PortableRestModeV1, PortableRestValueKindV1, PortableTypeRecipeId, PortableTypeRecipeV1,
    };
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v35(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
    for role in [
        PortableRestValueKindV1::Unconstrained,
        PortableRestValueKindV1::Element,
        PortableRestValueKindV1::Lane,
    ] {
        pool.type_recipes.push(PortableTypeRecipeV1::CallableContract {
            parameters: vec![PortableContractCallableTypeParameterV1 {
                label: None,
                ty: PortableTypeRecipeId(0),
                rest_mode: PortableRestModeV1::Complete,
                rest_value: Some(role),
            }],
            return_type: PortableTypeRecipeId(0),
        });
    }
    assert!(image.requires_executable_schema_v35());
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
    image.compatibility = ExecutableCompatibilityV1::current_v34(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(image.encode().unwrap_err().to_string().contains("schema 35"));
    image.compatibility = ExecutableCompatibilityV1::current_v35(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let PortableTypeRecipeV1::CallableContract { parameters, .. } = &mut image.semantic_pools[0].type_recipes[1] else {
        panic!("expected callable");
    };
    parameters[0].rest_mode = PortableRestModeV1::None;
    assert!(image.encode().is_err());
}

#[test]
fn schema_35_nested_surface_callable_rest_role_requires_new_schema() {
    use telos_compiler_artifact::executable::semantic::*;
    use telos_type_meta::identity::{StableModuleRef, StableProjectRef};
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v35(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
    let any = PortableSurfaceTermV1::Reified {
        recipe: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
    };
    let term = PortableSurfaceTermV1::Callable {
        parameters: vec![PortableSurfaceParamV1 {
            label: None,
            rest: PortableSurfaceRestModeV1::CompleteContract {
                value: PortableRestValueKindV1::Lane,
            },
            ty: any.clone(),
        }],
        return_type: Box::new(any),
    };
    pool.type_test_surfaces.push(PortableSurfaceTestSpecV1 {
        classes: vec![],
        reified: vec![],
        surfaces: vec![],
        terms: vec![PortableSurfaceTermV1::Union { members: vec![term] }],
        viewer: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "test".into(),
                version: "1".into(),
            },
            path: Box::new([]),
        },
    });
    assert!(image.requires_executable_schema_v35());
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
    image.compatibility = ExecutableCompatibilityV1::current_v34(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(image.encode().unwrap_err().to_string().contains("schema 35"));
}

#[test]
fn schema_36_declared_rest_domain_nested_surface_round_trip_and_layout_gate() {
    use telos_compiler_artifact::executable::semantic::*;
    use telos_type_meta::identity::{StableModuleRef, StableProjectRef};
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v36(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
    let any = PortableSurfaceTermV1::Reified {
        recipe: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
    };
    let rest = PortableSurfaceRestEntryV1 {
        domain: PortableSurfaceRestDomainV1::Declared {
            encoded: "[rest-domain]:p:route()".into(),
        },
        optional: false,
        arms: vec![PortableSurfaceArmV1 {
            is_final: false,
            routable: true,
            parameters: vec![PortableSurfaceParamV1 {
                label: None,
                rest: PortableSurfaceRestModeV1::PositionalContract {
                    value: PortableRestValueKindV1::Element,
                },
                ty: any.clone(),
            }],
            return_type: any,
        }],
    };
    let row = PortableSurfaceRowV1 {
        is_recursive: false,
        entries: vec![],
        rest_entries: vec![rest],
        closed: true,
    };
    pool.type_test_surfaces.push(PortableSurfaceTestSpecV1 {
        classes: vec![],
        reified: vec![],
        surfaces: vec![],
        terms: vec![PortableSurfaceTermV1::Union {
            members: vec![PortableSurfaceTermV1::Surface { row }],
        }],
        viewer: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "test".into(),
                version: "1".into(),
            },
            path: Box::new([]),
        },
    });
    assert!(image.requires_executable_schema_v36());
    let attribute = telos_compiler_artifact::attribute::AttributeArtifactSectionV1 {
        error_recipes: Vec::new(),
        semantic_modules: vec![],
        executable: Some(telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1 {
            semantic_pool: image.semantic_pools[0].clone(),
            hidden_layouts: vec![],
            method_chains: vec![],
            representations: vec![],
            registrations: vec![],
            reflections: vec![],
        }),
    };
    assert!(attribute.encode().unwrap_err().to_string().contains("ATTRIBUTES schema 1"));
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
    image.compatibility = ExecutableCompatibilityV1::current_v35(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(image.encode().unwrap_err().to_string().contains("schema 36"));
    image.compatibility = ExecutableCompatibilityV1::current_v36(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let PortableSurfaceTermV1::Union { members } = &mut image.semantic_pools[0].type_test_surfaces[0].terms[0] else {
        panic!("expected union")
    };
    let PortableSurfaceTermV1::Surface { row } = &mut members[0] else {
        panic!("expected surface")
    };
    row.rest_entries[0].domain = PortableSurfaceRestDomainV1::Declared {
        encoded: "[rest-domain]:pl:route()".into(),
    };
    assert!(image.encode().unwrap_err().to_string().contains("disagrees"));
}

#[test]
fn schema_37_runtime_intrinsics_round_trip_and_compatibility_gates() {
    use telos_compiler_artifact::executable::constant::NativeAnchorId;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::*;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef};

    let mut img = image();
    img.compatibility = ExecutableCompatibilityV1::current_v37(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let callable = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "1".into(),
                },
                path: Box::new(["number".into()]),
            },
            path: Box::new(["Number".into()]),
        }),
        side: StableDispatchSide::Instance,
        selector: "*(_)".into(),
    };
    img.semantic_pools[0].runtime_intrinsics.push(PortableRuntimeIntrinsicSiteV1 {
        operation: PortableRuntimeIntrinsicOperationV1::NumberMul,
        callable,
        representation: PortableRuntimeRepresentationProofV1::Guarded {
            shape: PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
        },
        authority: PortableRuntimeIntrinsicAuthorityV1::ExactCallable,
        coverage: PortableRuntimeIntrinsicCoverageV1::FastShapeOnly,
        orientation: Some(PortableBilateralOrientationV1::Direct),
        native_anchor: Some(NativeAnchorId(0)),
    });
    img.prototypes[0].code = vec![
        PortableInstructionV1::TryRuntimeIntrinsic {
            site: 0,
            operands: 2,
            miss_offset: 1,
        },
        PortableInstructionV1::RuntimeIntrinsic { site: 0, operands: 2 },
        PortableInstructionV1::Return {},
    ];
    img.prototypes[0].spans = vec![SpanV1 { start: 0, end: 1 }; 3];
    assert!(img.requires_executable_schema_v37());
    assert!(img.requires_portable_bytecode_abi_v19());

    // Round-trip under V37 / ABI V19.
    let bytes = img.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, img);

    // Downgrade to V36 with non-empty runtime_intrinsics / instructions must fail.
    let mut downgrade = img.clone();
    downgrade.compatibility = ExecutableCompatibilityV1::current_v36(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(downgrade.encode().unwrap_err().to_string().contains("schema 37"));

    // Downgrade with empty code but non-empty runtime_intrinsics must also fail.
    let mut pool_only = img.clone();
    pool_only.prototypes[0].code = vec![PortableInstructionV1::Return {}];
    pool_only.prototypes[0].spans = vec![SpanV1 { start: 0, end: 1 }];
    pool_only.compatibility = ExecutableCompatibilityV1::current_v36(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(pool_only.encode().unwrap_err().to_string().contains("schema 37"));

    // V36 image upgrades to empty runtime_intrinsics cleanly.
    let mut v36_image = image();
    v36_image.compatibility = ExecutableCompatibilityV1::current_v36(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let v36_bytes = v36_image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let upgraded = ExecutableImageV1::decode(&v36_bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert!(upgraded.semantic_pools[0].runtime_intrinsics.is_empty());
}

#[test]
fn runtime_intrinsic_wrapper_certificates_require_v38_and_round_trip() {
    use telos_compiler_artifact::executable::semantic::{
        PortableRuntimeIntrinsicAuthorityV1, PortableRuntimeIntrinsicCoverageV1, PortableRuntimeIntrinsicFastShapeV1, PortableRuntimeIntrinsicOperationV1,
        PortableRuntimeIntrinsicSiteV1, PortableRuntimeRepresentationProofV1, RuntimeIntrinsicWrapperCertificateId,
    };
    use telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1;

    let owner = StableCallableOwnerRef::Declaration(StableDeclarationRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: vec!["collection".into(), "bytes".into()].into_boxed_slice(),
        },
        path: vec!["Bytes".into()].into_boxed_slice(),
    });
    let wrapper = StableCallableRef {
        owner: owner.clone(),
        side: StableDispatchSide::Instance,
        selector: "size".into(),
    };
    let delegated = StableCallableRef {
        owner,
        side: StableDispatchSide::Instance,
        selector: "rawSize".into(),
    };
    let cert = PortableRuntimeIntrinsicWrapperCertificateV1 {
        callable: wrapper.clone(),
        delegated_callable: delegated,
        operation: PortableRuntimeIntrinsicOperationV1::BytesSize,
        body_digest: [0x5a; 32],
        semantic_normalization_version: 2,
        compiler_normalization_version: 1,
    };

    let mut img = image();
    img.compatibility = ExecutableCompatibilityV1::current_v38(CompilationProfileV1::Debug, &[], &[]).unwrap();
    img.semantic_pools[0].runtime_intrinsic_wrapper_certificates.push(cert.clone());
    img.semantic_pools[0].runtime_intrinsics.push(PortableRuntimeIntrinsicSiteV1 {
        operation: PortableRuntimeIntrinsicOperationV1::BytesSize,
        callable: wrapper,
        representation: PortableRuntimeRepresentationProofV1::Guarded {
            shape: PortableRuntimeIntrinsicFastShapeV1::BytesObject,
        },
        authority: PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper {
            certificate: RuntimeIntrinsicWrapperCertificateId(0),
        },
        coverage: PortableRuntimeIntrinsicCoverageV1::FastShapeOnly,
        orientation: None,
        native_anchor: None,
    });
    img.prototypes[0].code = vec![
        PortableInstructionV1::TryRuntimeIntrinsic {
            site: 0,
            operands: 1,
            miss_offset: 1,
        },
        PortableInstructionV1::Return {},
        PortableInstructionV1::Return {},
    ];
    img.prototypes[0].spans = vec![SpanV1 { start: 0, end: 1 }; 3];
    assert!(img.requires_executable_schema_v38());

    // Round-trip under V38 / ABI V19.
    let bytes = img.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, img);

    // Truncated payload must fail decode.
    let mut trunc_budget = AllocationBudget::new(64 * 1024 * 1024);
    assert!(
        ExecutableImageV1::decode(
            &bytes[..bytes.len() - 1],
            &ValidationLimits::default(),
            &ExecutableImageLimitsV1::default(),
            &mut trunc_budget
        )
        .is_err()
    );

    // Downgrade to V37 with certificate or CertifiedWrapper authority must fail.
    let mut downgrade = img.clone();
    downgrade.compatibility = ExecutableCompatibilityV1::current_v37(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(downgrade.encode().unwrap_err().to_string().contains("schema 38"));

    // Out-of-bounds certificate index must fail structural validation.
    let mut bad_idx = img.clone();
    bad_idx.semantic_pools[0].runtime_intrinsics[0].authority = PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper {
        certificate: RuntimeIntrinsicWrapperCertificateId(1),
    };
    assert!(bad_idx.validate_structure(&ExecutableImageLimitsV1::default()).is_err());

    // Duplicate certificate row must fail structural validation.
    let mut dup = img.clone();
    dup.semantic_pools[0].runtime_intrinsic_wrapper_certificates.push(cert);
    assert!(dup.validate_structure(&ExecutableImageLimitsV1::default()).is_err());

    // Legacy V37 image upgrades cleanly with empty wrapper certificates.
    let mut v37_image = image();
    v37_image.compatibility = ExecutableCompatibilityV1::current_v37(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let v37_bytes = v37_image.encode().unwrap();
    let mut v37_budget = AllocationBudget::new(64 * 1024 * 1024);
    let upgraded = ExecutableImageV1::decode(&v37_bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut v37_budget).unwrap();
    assert!(upgraded.semantic_pools[0].runtime_intrinsic_wrapper_certificates.is_empty());
}

#[test]
fn tuple_schema_39_preserves_open_recipes_and_rejects_malformed_shapes() {
    use telos_compiler_artifact::executable::semantic::{
        PortableTupleRemainderV1 as R, PortableTupleTypeElementV1, PortableTypeRecipeId, PortableTypeRecipeV1 as T,
    };
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v39(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut image.semantic_pools[0];
    let any = PortableTypeRecipeId(pool.type_recipes.len() as u32);
    pool.type_recipes.push(T::Special { name: "Any".into() });
    let never = PortableTypeRecipeId(pool.type_recipes.len() as u32);
    pool.type_recipes.push(T::Special { name: "Never".into() });
    let row = pool.type_recipes.len();
    let element = |label: Option<&str>| PortableTupleTypeElementV1 {
        label: label.map(str::to_owned),
        ty: any,
    };
    let shape = T::OpenTuple {
        elements: vec![element(None), element(Some("z")), element(Some("a"))],
        positional_remainder: R::Typed { ty: any },
        labeled_remainder: R::Unconstrained,
    };
    pool.type_recipes.push(shape.clone());
    assert!(image.requires_executable_schema_v39());
    let bytes = image.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget).unwrap();
    assert_eq!(decoded, image);
    let old = ExecutableCompatibilityV1::current_v38(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let mut downgrade = image.clone();
    downgrade.compatibility = old;
    assert!(downgrade.encode().unwrap_err().to_string().contains("schema 39"));
    for malformed in [
        T::OpenTuple {
            elements: vec![element(Some("x")), element(None)],
            positional_remainder: R::Unconstrained,
            labeled_remainder: R::Closed,
        },
        T::OpenTuple {
            elements: vec![element(Some("x")), element(Some("x"))],
            positional_remainder: R::Unconstrained,
            labeled_remainder: R::Closed,
        },
        T::OpenTuple {
            elements: vec![],
            positional_remainder: R::Closed,
            labeled_remainder: R::Closed,
        },
        T::OpenTuple {
            elements: vec![],
            positional_remainder: R::Typed { ty: never },
            labeled_remainder: R::Unconstrained,
        },
        T::OpenTuple {
            elements: vec![],
            positional_remainder: R::Typed {
                ty: PortableTypeRecipeId(u32::MAX),
            },
            labeled_remainder: R::Closed,
        },
        T::TupleLabeled {
            elements: vec![element(Some("x")), element(None)],
        },
    ] {
        image.semantic_pools[0].type_recipes[row] = malformed;
        assert!(image.encode().is_err());
    }
}

#[test]
fn tuple_attributes_schema_2_admits_only_checked_open_recipes() {
    use telos_compiler_artifact::attribute::{
        ATTRIBUTE_SECTION_SCHEMA_V1, ATTRIBUTE_SECTION_SCHEMA_V2, AttributeArtifactSectionV1, AttributeSectionLimitsV1, PortableExecutableAttributeSectionV1,
    };
    use telos_compiler_artifact::executable::semantic::{
        PortableTupleRemainderV1 as R, PortableTupleTypeElementV1, PortableTypeRecipeId, PortableTypeRecipeV1 as T,
    };
    let mut pool = empty_semantic_pool();
    pool.type_recipes.push(T::Special { name: "Any".into() });
    let element = |label: Option<&str>| PortableTupleTypeElementV1 {
        label: label.map(str::to_owned),
        ty: PortableTypeRecipeId(0),
    };
    pool.type_recipes.push(T::OpenTuple {
        elements: vec![element(None), element(Some("z")), element(Some("a"))],
        positional_remainder: R::Typed { ty: PortableTypeRecipeId(0) },
        labeled_remainder: R::Unconstrained,
    });
    let mut section = AttributeArtifactSectionV1 {
        error_recipes: Vec::new(),
        semantic_modules: vec![],
        executable: Some(PortableExecutableAttributeSectionV1 {
            semantic_pool: pool,
            hidden_layouts: vec![],
            method_chains: vec![],
            representations: vec![],
            registrations: vec![],
            reflections: vec![],
        }),
    };
    let limits = ValidationLimits::default();
    let caps = AttributeSectionLimitsV1::default();
    let bytes = section.encode().unwrap();
    assert_eq!(&bytes[..4], &ATTRIBUTE_SECTION_SCHEMA_V2.to_le_bytes());
    assert_eq!(AttributeArtifactSectionV1::decode(&bytes, &limits, &caps).unwrap(), section);
    assert_eq!(section.encode_with_project_inventory().unwrap().0, bytes);
    let mut downgraded = bytes.clone();
    downgraded[..4].copy_from_slice(&ATTRIBUTE_SECTION_SCHEMA_V1.to_le_bytes());
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let remaining = budget.remaining();
    assert!(
        AttributeArtifactSectionV1::decode_with_allocation_budget(&downgraded, &limits, &caps, &mut budget)
            .unwrap_err()
            .to_string()
            .contains("schema 2")
    );
    assert_eq!(budget.remaining(), remaining, "failed decode is transactional");
    for malformed in [
        T::OpenTuple {
            elements: vec![element(Some("x")), element(None)],
            positional_remainder: R::Unconstrained,
            labeled_remainder: R::Closed,
        },
        T::OpenTuple {
            elements: vec![element(Some("x")), element(Some("x"))],
            positional_remainder: R::Closed,
            labeled_remainder: R::Unconstrained,
        },
        T::OpenTuple {
            elements: vec![],
            positional_remainder: R::Closed,
            labeled_remainder: R::Closed,
        },
        T::OpenTuple {
            elements: vec![],
            positional_remainder: R::Typed { ty: PortableTypeRecipeId(99) },
            labeled_remainder: R::Closed,
        },
    ] {
        section.executable.as_mut().unwrap().semantic_pool.type_recipes[1] = malformed;
        assert!(section.encode().is_err());
    }
    section.executable.as_mut().unwrap().semantic_pool.type_recipes.pop();
    assert_eq!(&section.encode().unwrap()[..4], &ATTRIBUTE_SECTION_SCHEMA_V1.to_le_bytes());
}

#[test]
fn tuple_v43_downgrade_and_illegal_symbol_or_range_descriptors_fail_decode() {
    use telos_compiler_artifact::executable::prototype::{PortableRangeKeyV1, PortableTupleAtSiteV1, PortableTupleOperationV1};
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1 as T};

    let mut base = image();
    let module = module_ref();
    base.semantic_pools[0].type_recipes.push(T::Special { name: "Int".into() });
    base.semantic_pools[0]
        .exact_value_types
        .push(PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(0) });
    base.constants.push(ConstantRecipeV1::Symbol { text: "[_]".into() });
    base.prototypes[0].constants.push(ConstantId(0));
    base.prototypes[0].max_slots = 2;
    base.prototypes[0].code = vec![
        PortableInstructionV1::GetLocal { operand0: 1 },
        PortableInstructionV1::BuildRange {
            has_lower: false,
            has_upper: false,
            upper_inclusive: false,
        },
        PortableInstructionV1::Invoke { operand0: 1, operand1: 0 },
        PortableInstructionV1::Return {},
    ];
    base.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 4];

    let send_site = |at: PortableTupleAtSiteV1| PortableSendSiteV2 {
        instruction: 2,
        kind: PortableSendSiteKindV1::Proven,
        caller_surface: Some(0),
        proven_arguments: Some(0),
        proven_result: Some(0),
        actual_scalar_arguments: None,
        tuple_at: Some(at),
    };
    let marker_expr = 0x5544_3322u32;
    let marker_bytes = marker_expr.to_le_bytes();
    let find_marker = |bytes: &[u8]| -> usize {
        let mut matches = bytes.windows(4).enumerate().filter_map(|(idx, w)| (w == marker_bytes).then_some(idx));
        let offset = matches.next().expect("marker expression in encoded bytes");
        assert!(matches.next().is_none(), "marker expression must be unique");
        offset
    };

    let limits = ValidationLimits::default();
    let caps = ExecutableImageLimitsV1::default();

    // 1. V44 RangeSlice round-trips cleanly.
    let mut v44_range = base.clone();
    v44_range.compatibility = ExecutableCompatibilityV1::current_v44(CompilationProfileV1::Debug, &[], &[]).unwrap();
    v44_range.prototypes[0].owner = PrototypeOwnerV1::ModuleInitializer { module: module.clone() };
    v44_range.prototypes[0].send_sites = vec![send_site(PortableTupleAtSiteV1 {
        expression: marker_expr,
        receiver_slot: 1,
        literal_bits: 0,
        receiver: 0,
        key: 0,
        payload: 0,
        result: 0,
        operation: PortableTupleOperationV1::RangeSlice,
        key_symbol: None,
        key_range: Some(PortableRangeKeyV1 {
            lower: None,
            upper: None,
            upper_inclusive: false,
        }),
    })];
    let v44_bytes = v44_range.encode().unwrap();
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let decoded = ExecutableImageV1::decode(&v44_bytes, &limits, &caps, &mut budget).unwrap();
    assert_eq!(decoded, v44_range);

    // 2. V44 RangeSlice with invalid open-upper inclusive flag fails at decoder.
    {
        let mut bad_inclusive = v44_bytes.clone();
        let m = find_marker(&bad_inclusive);
        // Layout from expression: expr(4) + receiver_slot(4) + 4*u32(16) + op(1) + key_symbol(1: 0) + key_range_some(1: 1) + lower(1: 0) + upper(1: 0) + upper_inclusive(1)
        assert_eq!(bad_inclusive[m + 24], 4); // RangeSlice
        assert_eq!(bad_inclusive[m + 25], 0); // key_symbol = None
        assert_eq!(bad_inclusive[m + 26], 1); // key_range = Some
        assert_eq!(bad_inclusive[m + 29], 0); // upper_inclusive = false
        bad_inclusive[m + 29] = 1;
        let mut budget = AllocationBudget::new(64 * 1024 * 1024);
        let remaining = budget.remaining();
        let err = ExecutableImageV1::decode(&bad_inclusive, &limits, &caps, &mut budget).unwrap_err();
        assert!(err.to_string().contains("invalid checked Tuple at site profile"), "{err}");
        assert_eq!(budget.remaining(), remaining, "failed decode is transactional");
    }

    // 3. V44 RangeSlice with invalid key_range presence tag fails at decoder.
    {
        let mut bad_presence = v44_bytes.clone();
        let m = find_marker(&bad_presence);
        bad_presence[m + 26] = 2;
        let mut budget = AllocationBudget::new(64 * 1024 * 1024);
        let err = ExecutableImageV1::decode(&bad_presence, &limits, &caps, &mut budget).unwrap_err();
        assert!(err.to_string().contains("invalid checked Tuple Range key presence"), "{err}");
    }

    // 4. V43 downgrade: V43-framed bytes carrying RangeSlice operation tag (4) fail at decoder.
    {
        let mut v43_int = base.clone();
        v43_int.compatibility = ExecutableCompatibilityV1::current_v43(CompilationProfileV1::Debug, &[], &[]).unwrap();
        v43_int.prototypes[0].send_sites = vec![send_site(PortableTupleAtSiteV1 {
            expression: marker_expr,
            receiver_slot: 1,
            literal_bits: 0,
            receiver: 0,
            key: 0,
            payload: 0,
            result: 0,
            operation: PortableTupleOperationV1::RaisingIntegerLookup,
            key_symbol: None,
            key_range: None,
        })];
        let mut v43_downgraded = v43_int.encode().unwrap();
        let m = find_marker(&v43_downgraded);
        assert_eq!(v43_downgraded[m + 24], 2); // RaisingIntegerLookup
        v43_downgraded[m + 24] = 4; // RangeSlice
        let mut budget = AllocationBudget::new(64 * 1024 * 1024);
        let remaining = budget.remaining();
        let err = ExecutableImageV1::decode(&v43_downgraded, &limits, &caps, &mut budget).unwrap_err();
        assert!(err.to_string().contains("invalid checked Tuple at site profile: schema=43"), "{err}");
        assert_eq!(budget.remaining(), remaining, "failed decode is transactional");
    }

    // 5. Illegal Symbol descriptors at decoder (SafeSymbolLookup / RaisingSymbolLookup with key_symbol: None).
    {
        let mut v44_int = base.clone();
        v44_int.compatibility = ExecutableCompatibilityV1::current_v44(CompilationProfileV1::Debug, &[], &[]).unwrap();
        v44_int.prototypes[0].send_sites = vec![send_site(PortableTupleAtSiteV1 {
            expression: marker_expr,
            receiver_slot: 1,
            literal_bits: 0,
            receiver: 0,
            key: 0,
            payload: 0,
            result: 0,
            operation: PortableTupleOperationV1::RaisingIntegerLookup,
            key_symbol: None,
            key_range: None,
        })];
        let v44_int_bytes = v44_int.encode().unwrap();
        let m = find_marker(&v44_int_bytes);
        assert_eq!(v44_int_bytes[m + 24], 2); // RaisingIntegerLookup
        assert_eq!(v44_int_bytes[m + 25], 0); // key_symbol = None

        for op_tag in [1u8, 3u8] {
            // 1 = SafeSymbolLookup, 3 = RaisingSymbolLookup
            let mut missing_sym = v44_int_bytes.clone();
            missing_sym[m + 24] = op_tag;
            let mut budget = AllocationBudget::new(64 * 1024 * 1024);
            let err = ExecutableImageV1::decode(&missing_sym, &limits, &caps, &mut budget).unwrap_err();
            assert!(err.to_string().contains("invalid checked Tuple at site profile"), "{err}");
        }

        let mut bad_sym_presence = v44_int_bytes.clone();
        bad_sym_presence[m + 24] = 3;
        bad_sym_presence[m + 25] = 2;
        let mut budget = AllocationBudget::new(64 * 1024 * 1024);
        let err = ExecutableImageV1::decode(&bad_sym_presence, &limits, &caps, &mut budget).unwrap_err();
        assert!(err.to_string().contains("invalid checked Tuple Symbol key presence"), "{err}");
    }

    // 6. Illegal Integer descriptors at decoder (SafeIntegerLookup / RaisingIntegerLookup with key_symbol: Some).
    {
        let mut v44_sym = base.clone();
        v44_sym.compatibility = ExecutableCompatibilityV1::current_v44(CompilationProfileV1::Debug, &[], &[]).unwrap();
        v44_sym.prototypes[0].send_sites = vec![send_site(PortableTupleAtSiteV1 {
            expression: marker_expr,
            receiver_slot: 1,
            literal_bits: 0,
            receiver: 0,
            key: 0,
            payload: 0,
            result: 0,
            operation: PortableTupleOperationV1::RaisingSymbolLookup,
            key_symbol: Some("ready".into()),
            key_range: None,
        })];
        let v44_sym_bytes = v44_sym.encode().unwrap();
        let m = find_marker(&v44_sym_bytes);
        assert_eq!(v44_sym_bytes[m + 24], 3); // RaisingSymbolLookup
        assert_eq!(v44_sym_bytes[m + 25], 1); // key_symbol = Some

        for op_tag in [0u8, 2u8] {
            // 0 = SafeIntegerLookup, 2 = RaisingIntegerLookup
            let mut extra_sym = v44_sym_bytes.clone();
            extra_sym[m + 24] = op_tag;
            let mut budget = AllocationBudget::new(64 * 1024 * 1024);
            let err = ExecutableImageV1::decode(&extra_sym, &limits, &caps, &mut budget).unwrap_err();
            assert!(err.to_string().contains("invalid checked Tuple at site profile"), "{err}");
        }
    }
}

#[test]
fn executable_v46_scalar_argument_candidates_roundtrip_and_structural_controls() {
    use telos_compiler_artifact::executable::prototype::{PortableActualScalarArgumentV1, PortableActualScalarArgumentsV1};
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1};
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v46(CompilationProfileV1::Debug, &[], &[]).unwrap();
    image.constants.push(ConstantRecipeV1::Symbol {
        text: "capture(_,ready)".into(),
    });
    let prototype = &mut image.prototypes[0];
    prototype.constants = vec![ConstantId(0)];
    prototype.code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::Nil {},
        PortableInstructionV1::Nil {},
        PortableInstructionV1::Invoke { operand0: 2, operand1: 0 },
        PortableInstructionV1::Return {},
    ];
    prototype.spans = vec![SpanV1 { start: 0, end: 0 }; 5];
    prototype.max_slots = 3;
    prototype.send_sites = vec![PortableSendSiteV2 {
        actual_scalar_arguments: Some(PortableActualScalarArgumentsV1 {
            expression: 12,
            contributions: vec![
                PortableActualScalarArgumentV1 {
                    producer: 3,
                    label: None,
                    recipe: None,
                },
                PortableActualScalarArgumentV1 {
                    producer: 8,
                    label: Some("ready".into()),
                    recipe: Some(0),
                },
            ],
        }),
        ..proven_site(3)
    }];
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
    pool.exact_value_types.push(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) });
    let bytes = image.encode().unwrap();
    let decode = |bytes: &[u8]| {
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        ExecutableImageV1::decode(bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
    };
    assert!(image.requires_executable_schema_v46());
    assert_eq!(decode(&bytes).unwrap(), image);
    let mut legacy = image.clone();
    legacy.compatibility = ExecutableCompatibilityV1::current_v45(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(legacy.encode().is_err(), "V45 must not silently discard the V46 candidate");
    legacy.prototypes[0].send_sites[0].actual_scalar_arguments = None;
    assert_eq!(decode(&legacy.encode().unwrap()).unwrap(), legacy);
    for mutation in 0..7 {
        let mut changed = image.clone();
        let site = &mut changed.prototypes[0].send_sites[0];
        let row = site.actual_scalar_arguments.as_mut().unwrap();
        match mutation {
            0 => row.contributions[1].producer = row.contributions[0].producer,
            1 => row.contributions[0].producer = row.expression,
            2 => row.contributions[1].label = Some("wrong".into()),
            3 => row.contributions[1].recipe = Some(u32::MAX),
            4 => {
                row.contributions.pop();
            }
            5 => site.kind = PortableSendSiteKindV1::Checked { construction: 0 },
            6 => row.contributions.swap(0, 1),
            _ => unreachable!(),
        }
        assert!(changed.encode().is_err(), "invalid candidate {mutation}");
    }
}

fn checked_pack_codec_image() -> ExecutableImageV1 {
    use telos_compiler_artifact::executable::instruction::{PortableAccessV1, PortableSendKindV1};
    use telos_compiler_artifact::executable::prototype::PortableResolvedCallEnvironmentSiteV1;
    use telos_compiler_artifact::executable::semantic::{
        PortableRuntimeTypeRecipeV1, PortableTypeBindingV1, PortableTypeParameterOwnerV1, PortableTypeParameterRefV1, PortableTypeRecipeId,
        PortableTypeRecipeV1,
    };
    let mut image = image();
    image.compatibility = ExecutableCompatibilityV1::current_v47(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let callable = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: module_ref(),
            path: Box::new(["<module-behavior>".into()]),
        }),
        side: StableDispatchSide::Instance,
        selector: "gather()".into(),
    };
    image.constants.push(ConstantRecipeV1::Symbol { text: "gather".into() });
    let prototype = &mut image.prototypes[0];
    prototype.constants = vec![ConstantId(0)];
    prototype.code = vec![
        PortableInstructionV1::Nil {},
        PortableInstructionV1::NewArgumentPack {},
        PortableInstructionV1::InvokePack {
            base_name: 0,
            kind: PortableSendKindV1::Method,
            access: PortableAccessV1::Ordinary,
        },
        PortableInstructionV1::Return {},
    ];
    prototype.spans = vec![SpanV1 { start: 0, end: 0 }; 4];
    prototype.max_slots = 2;
    prototype.resolved_call_environments = vec![PortableResolvedCallEnvironmentSiteV1 {
        instruction: 2,
        environment: 0,
    }];
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Canonical { digest: [19; 32] });
    pool.call_environments.push(PortableCallEnvironmentV1 {
        callable: callable.clone(),
        bindings: vec![PortableTypeBindingV1 {
            parameter: PortableTypeParameterRefV1 {
                owner: PortableTypeParameterOwnerV1::Callable { owner: callable },
                index: 0,
            },
            recipe: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
        }],
        conformance_slots: Vec::new(),
    });
    image
}

#[test]
fn v47_checked_pack_environment_roundtrip_and_hostile_controls() {
    use telos_compiler_artifact::executable::instruction::{PortableAccessV1, PortableSendKindV1};
    use telos_compiler_artifact::executable::semantic::PortableTypeParameterOwnerV1;
    let image = checked_pack_codec_image();
    let decode = |bytes: &[u8]| {
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        ExecutableImageV1::decode(bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
    };
    assert!(image.requires_executable_schema_v47());
    assert_eq!(decode(&image.encode().unwrap()).unwrap(), image);
    let mut legacy = image.clone();
    legacy.compatibility = ExecutableCompatibilityV1::current_v46(CompilationProfileV1::Debug, &[], &[]).unwrap();
    assert!(legacy.encode().is_err(), "V46 cannot carry a checked pack environment");
    legacy.prototypes[0].resolved_call_environments.clear();
    assert_eq!(decode(&legacy.encode().unwrap()).unwrap(), legacy);
    for mutation in 0..7 {
        let mut hostile = image.clone();
        let environment = &mut hostile.semantic_pools[0].call_environments[0];
        match mutation {
            0 => environment.callable = dependency_callable(),
            1 => environment.bindings.clear(),
            2 => environment.bindings[0].parameter.owner = PortableTypeParameterOwnerV1::Callable { owner: dependency_callable() },
            3 => hostile.constants[0] = ConstantRecipeV1::Symbol { text: "different".into() },
            4 => {
                hostile.prototypes[0].code[2] = PortableInstructionV1::InvokePack {
                    base_name: 0,
                    kind: PortableSendKindV1::SubscriptGet,
                    access: PortableAccessV1::Ordinary,
                }
            }
            5 => {
                hostile.prototypes[0].code[2] = PortableInstructionV1::InvokePack {
                    base_name: 0,
                    kind: PortableSendKindV1::Method,
                    access: PortableAccessV1::CompilerInternal,
                }
            }
            6 => hostile.prototypes[0].resolved_call_environments[0].environment = u32::MAX,
            _ => unreachable!(),
        }
        assert!(hostile.encode().is_err(), "invalid checked pack environment {mutation}");
    }
}

#[test]
fn v48_checked_foreign_provider_roundtrip_and_hostile_controls() {
    use telos_compiler_artifact::executable::module::PortableLinkedReadV1;
    use telos_compiler_artifact::executable::semantic::PortableTypeParameterOwnerV1;
    let mut image = checked_pack_codec_image();
    assert!(!image.requires_executable_schema_v48());
    let mut provider = module_ref();
    provider.path = Box::new(["zz_provider".into()]);
    let mut provider_initializer = self::image().prototypes.remove(0);
    provider_initializer.owner = PrototypeOwnerV1::ModuleInitializer { module: provider.clone() };
    provider_initializer.source = SourceMapId(1);
    provider_initializer.semantics = SemanticPoolId(1);
    image.prototypes.push(provider_initializer);
    image.semantic_pools.push(empty_semantic_pool());
    image.source_maps.push(PortableSourceMapV1 {
        logical_uri: "universe://zz_provider.telos".into(),
        module: provider.clone(),
        line_starts: vec![0],
        source_span: None,
    });
    image.modules.push(PortableModuleV1 {
        identity: provider.clone(),
        initializer: PrototypeId(1),
        linked_reads: vec![],
        source: SourceMapId(1),
        eager: false,
    });
    image.bootstrap.deferred_modules.push(provider.clone());
    image.modules[0].linked_reads.push(PortableLinkedReadV1::Module { module: provider.clone() });
    image.prototypes[0].code[0] = PortableInstructionV1::GetLinked { operand0: 0 };
    let environment = &mut image.semantic_pools[0].call_environments[0];
    let StableCallableOwnerRef::Declaration(owner) = &mut environment.callable.owner else {
        unreachable!()
    };
    owner.module = provider.clone();
    environment.bindings[0].parameter.owner = PortableTypeParameterOwnerV1::Callable {
        owner: environment.callable.clone(),
    };
    assert!(image.requires_executable_schema_v48());
    assert!(image.encode().is_err(), "V47 must retain its local-only profile");
    image.compatibility = ExecutableCompatibilityV1::current_v48(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let decode = |bytes: &[u8]| {
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        ExecutableImageV1::decode(bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
    };
    assert_eq!(decode(&image.encode().unwrap()).unwrap(), image);
    for mutation in 0..6 {
        let mut changed = image.clone();
        match mutation {
            0 => changed.modules[0].linked_reads.clear(),
            1 => changed.modules[0].linked_reads[0] = PortableLinkedReadV1::Module { module: module_ref() },
            2 => {
                changed.modules[0].linked_reads[0] = PortableLinkedReadV1::Binding {
                    module: provider.clone(),
                    name: "__module__".into(),
                }
            }
            3 => changed.compatibility = ExecutableCompatibilityV1::current_v47(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            4 => changed.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V20,
            5 => {
                let environment = &mut changed.semantic_pools[0].call_environments[0];
                environment.callable.selector = "other()".into();
                environment.bindings[0].parameter.owner = PortableTypeParameterOwnerV1::Callable {
                    owner: environment.callable.clone(),
                };
            }
            _ => unreachable!(),
        }
        assert!(changed.encode().is_err(), "invalid foreign provider profile {mutation}");
        assert!(
            decode(&changed.encode_unchecked().unwrap()).is_err(),
            "decoder accepted foreign provider profile {mutation}"
        );
    }
    // Prefix composition independently authenticates the foreign project.
    let mut upstream = checked_pack_codec_image();
    upstream.compatibility = image.compatibility.clone();
    let mut prefix = self::image();
    let StableCallableOwnerRef::Declaration(dependency) = dependency_callable().owner else {
        unreachable!()
    };
    let external = dependency.module;
    prefix.modules[0].identity = external.clone();
    prefix.prototypes[0].owner = PrototypeOwnerV1::ModuleInitializer { module: external.clone() };
    prefix.source_maps[0].module = external.clone();
    prefix.bootstrap.eager_modules[0].module = external.clone();
    upstream.modules[0].linked_reads = vec![PortableLinkedReadV1::Module { module: external.clone() }];
    upstream.prototypes[0].code[0] = PortableInstructionV1::GetLinked { operand0: 0 };
    let environment = &mut upstream.semantic_pools[0].call_environments[0];
    let StableCallableOwnerRef::Declaration(owner) = &mut environment.callable.owner else {
        unreachable!()
    };
    owner.module = external;
    environment.bindings[0].parameter.owner = PortableTypeParameterOwnerV1::Callable {
        owner: environment.callable.clone(),
    };
    assert_eq!(decode(&upstream.encode().unwrap()).unwrap(), upstream);
    assert!(upstream.validate_upstream_over(&[]).is_err());
    assert!(upstream.validate_upstream_over(&[&self::image()]).is_err());
    upstream.validate_upstream_over(&[&prefix]).unwrap();

    let staged = StagedExecutableSectionV1::from_image(&upstream).unwrap();
    assert_eq!(staged.schema_version(), telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V48);
    let mut builder = TeloscContainerBuilder::new(container_header(TeloscCapabilities::empty()));
    builder.add_section(
        SectionKind::ModuleWorld,
        telos_compiler_artifact::module_world::MODULE_WORLD_SCHEMA_V2,
        SectionFlags::REQUIRED,
        Vec::new(),
    );
    builder.add_section(
        SectionKind::SemanticWorld,
        telos_compiler_artifact::semantic::world::SEMANTIC_WORLD_SCHEMA_V74,
        SectionFlags::REQUIRED,
        Vec::new(),
    );
    builder.stage_executable_section(staged).unwrap();
    let bytes = builder.build().unwrap();
    let view = TeloscContainerView::parse(&bytes, &ValidationLimits::default()).unwrap();
    assert!(!view.header().capabilities.contains(TeloscCapabilities::PORTABLE_EXECUTABLE));
    assert_eq!(view.get_section(SectionKind::Executable), Some(upstream.encode().unwrap().as_slice()));
    // The wire layer authenticates structural coordinates only; actual receiver
    // producer flow, the checked obligation census and runtime module identity
    // must be independently authenticated by core P7 and the VM.
}

#[test]
fn v51_checked_existential_pack_roundtrip_and_hostile_controls() {
    use telos_compiler_artifact::executable::semantic::{
        PortableCheckedExistentialPackV1, PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1,
    };
    let decode = |bytes: &[u8]| {
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        ExecutableImageV1::decode(bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
    };
    let plain = image();
    assert!(!plain.requires_executable_schema_v51());

    let mut image = plain;
    image.compatibility = ExecutableCompatibilityV1::current_v51(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut image.semantic_pools[0];
    pool.type_recipes.push(PortableTypeRecipeV1::Canonical { digest: [23; 32] });
    let ty = PortableTypeRecipeId(u32::try_from(pool.type_recipes.len() - 1).unwrap());
    pool.checked_existential_packs.push(PortableCheckedExistentialPackV1 {
        target_trait_ref: StableDeclarationRef {
            module: module_ref(),
            path: Box::new(["Error".into()]),
        },
        target: PortableRuntimeTypeRecipeV1::Template { ty },
    });
    assert!(image.requires_executable_schema_v51(), "the row alone prevents downgrade");
    assert_eq!(decode(&image.encode().unwrap()).unwrap(), image);

    let mut opcode_only = image.clone();
    opcode_only.semantic_pools[0].checked_existential_packs.clear();
    opcode_only.prototypes[0].code.insert(0, PortableInstructionV1::PackExistentialChecked { spec: 0 });
    assert!(opcode_only.requires_executable_schema_v51(), "the opcode alone prevents downgrade");

    for mutation in 0..3 {
        let mut hostile = image.clone();
        match mutation {
            0 => hostile.compatibility = ExecutableCompatibilityV1::current_v50(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            1 => hostile.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V22,
            2 => {
                hostile.semantic_pools[0].checked_existential_packs[0].target = PortableRuntimeTypeRecipeV1::Template {
                    ty: PortableTypeRecipeId(u32::MAX),
                }
            }
            _ => unreachable!(),
        }
        assert!(hostile.encode().is_err(), "invalid checked existential pack {mutation}");
    }
}

#[test]
fn v53_trait_call_selectors_roundtrip_and_hostile_controls() {
    use telos_compiler_artifact::executable::semantic::{
        PortableTraitCallSelectorV1, PortableTraitCallTargetV1, PortableTraitRequirementInvocationV1, PortableTraitRequirementV1,
    };
    let decode = |bytes: &[u8]| {
        let mut budget = AllocationBudget::new(4 * 1024 * 1024);
        ExecutableImageV1::decode(bytes, &ValidationLimits::default(), &ExecutableImageLimitsV1::default(), &mut budget)
    };
    let plain = image();
    assert!(!plain.requires_executable_schema_v53());

    let mut img = plain;
    img.compatibility = ExecutableCompatibilityV1::current_v53(CompilationProfileV1::Debug, &[], &[]).unwrap();
    let pool = &mut img.semantic_pools[0];
    pool.trait_requirement_invocations.push(PortableTraitRequirementInvocationV1 {
        requirement: PortableTraitRequirementV1 {
            owner: StableDeclarationRef {
                module: module_ref(),
                path: Box::new(["Sink".into()]),
            },
            selector: "put()".into(),
            side: StableDispatchSide::Instance,
        },
        requirement_slot: 0,
        call_environment: None,
    });
    pool.trait_call_selectors.push(PortableTraitCallSelectorV1 {
        target: PortableTraitCallTargetV1::TraitRequirementInvocation { index: 0 },
        call_selector: "put(_,_)".into(),
    });
    assert!(img.requires_executable_schema_v53());
    assert_eq!(decode(&img.encode().unwrap()).unwrap(), img);

    for mutation in 0..4 {
        let mut hostile = img.clone();
        match mutation {
            0 => hostile.compatibility = ExecutableCompatibilityV1::current_v52(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            1 => {
                hostile.semantic_pools[0].trait_call_selectors[0].target = PortableTraitCallTargetV1::TraitRequirementInvocation { index: 9 };
            }
            2 => {
                let dup = hostile.semantic_pools[0].trait_call_selectors[0].clone();
                hostile.semantic_pools[0].trait_call_selectors.push(dup);
            }
            3 => {
                hostile.semantic_pools[0].trait_call_selectors[0].call_selector = "not a valid selector(((".into();
            }
            _ => unreachable!(),
        }
        assert!(hostile.encode().is_err(), "invalid V53 trait call selector mutation {mutation}");
    }
}
