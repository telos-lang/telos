//! Spec 41 8-target adversarial mutation + transactional rollback visibility matrix
//! for Stable Tuples wire schemas (`TM28` / `SV5` / `V69` / `V45` / `ABI21`) and
//! `RetiredPackIdentity` / `AllocationBudget` preservation.

use telos_compiler_artifact::container::TeloscContainerBuilder;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::error::ArtifactError;
use telos_compiler_artifact::executable::compatibility::{CompilationProfileV1, ExecutableCompatibilityV1};
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
use telos_compiler_artifact::executable::module::{
    PortableBootstrapModuleV1, PortableBootstrapPlanV1, PortableModuleV1, PortableSourceMapV1,
};
use telos_compiler_artifact::executable::prototype::{
    ConstantId, ParameterShapeV1, PortablePrototypeV1, PortableSendSiteKindV1, PortableSendSiteV2, PortableTupleAtSiteV1,
    PortableTupleOperationV1, PrototypeId, PrototypeOwnerV1, SemanticPoolId, SourceMapId,
};
use telos_compiler_artifact::executable::semantic::PortableSemanticPoolV1;
use telos_compiler_artifact::executable::{
    EXECUTABLE_SCHEMA_V44, EXECUTABLE_SCHEMA_V45, PORTABLE_BYTECODE_ABI_V20, PORTABLE_BYTECODE_ABI_V21,
};
use telos_compiler_artifact::header::{
    MODULE_SEMANTIC_ABI_V2, QUERY_FINGERPRINT_ABI_V3, SEMANTIC_ARTIFACT_ABI_V3, TELOSC_CONTAINER_SCHEMA_V2, TELOSC_MIN_READER_SCHEMA_V2,
    TeloscCapabilities, TeloscHeaderV2,
};
use telos_compiler_artifact::identity::TeloscPackageIdentity;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::metadata::{MetadataPreflightLimits, MetadataSectionV1};
use telos_compiler_artifact::module_world::{
    ArtifactModuleId, MODULE_WORLD_SCHEMA_V2, ModuleKindV1, ModuleV2, ModuleWorldV2, SpanV1,
};
use telos_compiler_artifact::payload::CompilerArtifactPayload;
use telos_compiler_artifact::query::{
    PortableQueryKeyV1, PortableQueryKindV1, PortableQueryOwnerKeyV1, PortableQueryProductFamilyV1, QUERY_IMAGE_SCHEMA_V4, QueryImageV4,
    QueryProductRefV3, QueryRootEntryV4,
};
use telos_compiler_artifact::section::{SectionFlags, SectionKind};
use telos_compiler_artifact::semantic::aggregates::{AlgebraicStaticCapabilityRowsV1, StructuralPrimaryContractsV2};
use telos_compiler_artifact::semantic::static_value::{
    ArtifactStaticSymbolId, ArtifactStaticTupleId, ArtifactStaticValueId, STATIC_VALUE_GRAPH_SCHEMA_V5, StaticTupleLaneRowsV1,
    StaticTupleLaneV1, StaticValueGraphV1, StaticValueV1,
};
use telos_compiler_artifact::semantic::type_store::{
    ArtifactKindId, ArtifactScopedTypeId, ArtifactTypeId, KindV1, ScopedElementV1, ScopedPackV1, ScopedRemainderV1, ScopedTypeV1, TypeEntryV1,
    TypeGraphV1, TypeV1,
};
use telos_compiler_artifact::semantic::world::{
    CallableAnalysisRecordV1, CallableAnalysisRecordV2, CallableAnalysisStatusV1, CallableFlowGraphV1, CallableFlowStateSummaryV1,
    CallableTupleAtKeyV1, CallableTupleAtPresenceV1, CallableTupleAtResultV1, CallableTupleAtRowsV1, CallableTupleAtV1,
    CallableTupleOperationV1, ClassInstantiationRowsV1, ModuleExecutionAuthorityV1, ModuleImportPhaseProductV1, PhaseEvidenceCoverageV1,
    ReturnContractValidationV1, SEMANTIC_WORLD_SCHEMA_V55, SEMANTIC_WORLD_SCHEMA_V68, SEMANTIC_WORLD_SCHEMA_V69, SEMANTIC_WORLD_SCHEMA_CURRENT, SemanticWorldV4,
};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef,
};
use telos_type_meta::{
    ArtifactIdentityScheme, KindNode, KindNodeEntry, KindNodeId, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION,
    ProducerIdentity, SEMANTIC_MODEL_VERSION, SemanticMetadataBundle, SemanticMetadataHeader, TYPE_METADATA_SCHEMA_VERSION, TypeNode,
    TypeNodeEntry,
};

fn universe_project() -> StableProjectRef {
    StableProjectRef::Builtin {
        namespace: "universe".into(),
        version: "0.1.0".into(),
    }
}

fn root_module_ref() -> StableModuleRef {
    StableModuleRef {
        project: universe_project(),
        path: Box::new([]),
    }
}

fn sample_bundle() -> SemanticMetadataBundle {
    assert_eq!(TYPE_METADATA_SCHEMA_VERSION, 29, "TM29 schema version must be 29");
    SemanticMetadataBundle {
        header: SemanticMetadataHeader {
            schema_version: TYPE_METADATA_SCHEMA_VERSION,
            semantic_model_version: SEMANTIC_MODEL_VERSION,
            producer: ProducerIdentity("stable-tuple-hostile-test".into()),
            producer_version: "1.0.0".into(),
            native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
            profile: MetadataProfile::RuntimePublic,
            features: MetadataFeatures::default(),
            identity_scheme: ArtifactIdentityScheme::V1Standard,
            source_fingerprint: Fingerprint128::ZERO,
            interface_fingerprint: Fingerprint128::ZERO,
        },
        kinds: Box::new([KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        }]),
        types: Box::new([TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        }]),
        scoped_types: Box::new([]),
        parameters: Box::new([]),
        generic_signatures: Box::new([]),
        declarations: Box::new([]),
        static_domains: Box::new([]),
        aliases: Box::new([]),
        callables: Box::new([]),
        fields: Box::new([]),
        static_definitions: Box::new([]),
        static_constants: Box::new([]),
        static_values: Box::new([]),
        module_roots: Box::new([]),
        runtime_roots: Box::new([]),
        occurrences: Box::new([]),
        extensions: Box::new([]),
    }
}

fn sample_metadata(pkg_identity: &TeloscPackageIdentity) -> MetadataSectionV1 {
    let bundle = sample_bundle();
    let limits = MetadataPreflightLimits {
        max_metadata_bytes: 65536,
        max_token_count: 10000,
        max_container_count: 10000,
        max_nesting_depth: 32,
    };
    MetadataSectionV1::from_bundle(&bundle, pkg_identity.digest().0, &limits, &telos_type_meta::ValidationLimits::default()).unwrap()
}

fn sample_payload() -> CompilerArtifactPayload {
    let pkg_id = TeloscPackageIdentity::universe();
    let header = TeloscHeaderV2 {
        container_schema: TELOSC_CONTAINER_SCHEMA_V2,
        minimum_reader_schema: TELOSC_MIN_READER_SCHEMA_V2,
        package_identity: pkg_id.clone(),
        semantic_model_version: 1,
        stable_identity_schema: 1,
        module_semantic_abi: MODULE_SEMANTIC_ABI_V2,
        semantic_artifact_abi: SEMANTIC_ARTIFACT_ABI_V3,
        query_fingerprint_abi: QUERY_FINGERPRINT_ABI_V3,
        native_surface_schema_version: 1,
        native_catalog_fingerprint: [1; 16],
        type_metadata_schema_version: TYPE_METADATA_SCHEMA_VERSION,
        capabilities: TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1 | TeloscCapabilities::RUNTIME_PUBLIC_METADATA,
        source_digest: ArtifactDigest::ZERO,
        interface_digest: ArtifactDigest::ZERO,
        semantic_digest: ArtifactDigest::ZERO,
        query_digest: ArtifactDigest::ZERO,
        metadata_digest: ArtifactDigest::ZERO,
        artifact_digest: ArtifactDigest::ZERO,
        section_count: 4,
    };

    let root_module = ModuleV2 {
        identity: root_module_ref(),
        path: vec![],
        kind: ModuleKindV1::Package,
        declarations: vec![],
        exports: vec![],
        imports: vec![],
        exposed_children: vec![],
        metadata: vec![],
        linked_exports: vec![],
        globals: vec![],
        import_bindings: vec![],
        linked_reads: vec![],
        runtime_dependencies: vec![],
        references: vec![],
        runtime_edges: vec![],
        topology_parent: None,
        topology_children: vec![],
        interface_fingerprint: 0,
        linked_interface_fingerprint: 0,
        dependency_fingerprint: 0,
    };

    let mut module_world = ModuleWorldV2 {
        entry: ArtifactModuleId(0),
        initialization_order: vec![ArtifactModuleId(0)],
        modules: vec![root_module],
        semantic_rows: vec![],
        external_projects: vec![],
        topology_fingerprint: 0,
    };
    module_world.refresh_portable_topology_fingerprint().unwrap();

    let semantic_world = SemanticWorldV4 {
        type_graph: TypeGraphV1 {
            types: vec![TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Unit,
            }],
            kinds: vec![KindV1::Type],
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
        structural_contracts: StructuralPrimaryContractsV2 {
            declaration_shells: vec![],
            intrinsic_static_domains: vec![],
            intrinsic_type_owners: vec![],
            algebraic_static_capabilities: AlgebraicStaticCapabilityRowsV1::Available(vec![]),
            hierarchy_edges: vec![],
            type_aliases: vec![],
            generic_signatures: vec![],
            data_contracts: vec![],
            enum_contracts: vec![],
            variant_contracts: vec![],
        },
        enum_requirements: vec![],
        static_values: StaticValueGraphV1 {
            values: vec![StaticValueV1::Unit],
            strings: vec![],
            symbols: vec![],
            tuples: vec![],
            sequences: vec![],
            records: vec![],
            data_values: vec![],
            variant_values: vec![],
            pack_backings: vec![],
            packs: vec![],
            tuple_lanes: StaticTupleLaneRowsV1 {
                present: true,
                rows: vec![],
            },
        },
        static_definitions: vec![],
        static_constants: vec![],
        module_static_bindings: vec![],
        witness_plans: vec![],
        derived_conformance_rules: vec![],
        callable_signatures: vec![],
        callable_definitions: vec![],
        callable_analyses: vec![],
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
        static_callable_bodies: vec![],
        class_instantiations: ClassInstantiationRowsV1::Available(vec![]),
        module_execution_authority: ModuleExecutionAuthorityV1 {
            import_phase_products: vec![ModuleImportPhaseProductV1 {
                module: root_module_ref(),
                bindings: vec![],
                coverage: PhaseEvidenceCoverageV1::Full,
            }],
            runtime_requirements: vec![],
        },
    };

    let query_image = QueryImageV4 {
        supported_roots: vec![],
        dependency_evidence: vec![],
    };

    CompilerArtifactPayload {
        header,
        module_world,
        semantic_world,
        query_image,
        metadata: sample_metadata(&pkg_id),
    }
}

/// Re-encodes a `.telosc` container with fresh outer digests so hostile inner
/// section bytes penetrate past container checksums to semantic/query validators.
fn rebuild_container_with_semantic_bytes(base: &CompilerArtifactPayload, semantic_schema: u32, semantic_bytes: Vec<u8>) -> Vec<u8> {
    let mut builder = TeloscContainerBuilder::new(base.header.clone());
    builder.add_section(
        SectionKind::ModuleWorld,
        MODULE_WORLD_SCHEMA_V2,
        SectionFlags::REQUIRED,
        base.module_world.encode().unwrap(),
    );
    builder.add_section(SectionKind::SemanticWorld, semantic_schema, SectionFlags::REQUIRED, semantic_bytes);
    builder.add_section(
        SectionKind::QueryImage,
        QUERY_IMAGE_SCHEMA_V4,
        SectionFlags::REQUIRED,
        base.query_image.encode().unwrap(),
    );
    builder.add_section(
        SectionKind::Metadata,
        TYPE_METADATA_SCHEMA_VERSION,
        SectionFlags::REQUIRED,
        base.metadata.encode().unwrap(),
    );
    builder.build().unwrap()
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
        provenance: None,
    }
}

fn sample_executable_image() -> ExecutableImageV1 {
    let module = root_module_ref();
    let native_anchors = Vec::new();
    let primordial_roles = Vec::new();
    let mut compatibility = ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &native_anchors, &primordial_roles).unwrap();
    compatibility.executable_schema = EXECUTABLE_SCHEMA_V45;
    compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V21;
    ExecutableImageV1 {
        compatibility,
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
                rest: None,
            },
            name: "hostile probe".into(),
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
            logical_uri: "universe://hostile.telos".into(),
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

fn assert_payload_rejected_with_clean_rollback(hostile_bytes: &[u8], valid_bytes: &[u8], label: &str) {
    let limits = ValidationLimits::default();
    let mut hostile_budget = AllocationBudget::new(32 * 1024 * 1024);
    let err = CompilerArtifactPayload::decode_and_validate(hostile_bytes, &limits, None, &mut hostile_budget)
        .expect_err(&format!("{label}: hostile container must be rejected"));
    assert_eq!(
        hostile_budget.requested(),
        0,
        "{label}: failed decode must preserve AllocationBudget (requested == 0), got error: {err:?}"
    );

    let mut recovery_budget = AllocationBudget::new(32 * 1024 * 1024);
    let recovered = CompilerArtifactPayload::decode_and_validate(valid_bytes, &limits, None, &mut recovery_budget);
    assert!(recovered.is_ok(), "{label}: subsequent valid load must succeed: {recovered:?}");
    assert!(recovery_budget.requested() > 0);
}

#[test]
fn target_1_shape_duplicate_tuple_labels_and_overflow_rejected_with_rollback() {
    let valid_payload = sample_payload();
    let valid_bytes = valid_payload.encode().unwrap();

    // Case A: duplicate static Tuple label in StaticTupleLaneRowsV1
    let mut dup_label = valid_payload.clone();
    dup_label.semantic_world.static_values = StaticValueGraphV1 {
        values: vec![
            StaticValueV1::Unit,
            StaticValueV1::Tuple {
                id: ArtifactStaticTupleId(0),
            },
        ],
        strings: vec![],
        symbols: vec!["dup".into()],
        tuples: vec![vec![ArtifactStaticValueId(0), ArtifactStaticValueId(0)]],
        sequences: vec![],
        records: vec![],
        data_values: vec![],
        variant_values: vec![],
        pack_backings: vec![],
        packs: vec![],
        tuple_lanes: StaticTupleLaneRowsV1 {
            present: true,
            rows: vec![StaticTupleLaneV1 {
                tuple: ArtifactStaticTupleId(0),
                positional_len: 0,
                labels: vec![ArtifactStaticSymbolId(0), ArtifactStaticSymbolId(0)],
            }],
        },
    };
    let dup_bytes = rebuild_container_with_semantic_bytes(
        &dup_label,
        SEMANTIC_WORLD_SCHEMA_V69,
        dup_label
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&dup_bytes, &valid_bytes, "target_1_dup_tuple_label");

    // Case B: positional_len > tuple.len() (view/lane overflow)
    let mut overflow = valid_payload.clone();
    overflow.semantic_world.static_values = StaticValueGraphV1 {
        values: vec![
            StaticValueV1::Unit,
            StaticValueV1::Tuple {
                id: ArtifactStaticTupleId(0),
            },
        ],
        strings: vec![],
        symbols: vec!["a".into()],
        tuples: vec![vec![ArtifactStaticValueId(0)]],
        sequences: vec![],
        records: vec![],
        data_values: vec![],
        variant_values: vec![],
        pack_backings: vec![],
        packs: vec![],
        tuple_lanes: StaticTupleLaneRowsV1 {
            present: true,
            rows: vec![StaticTupleLaneV1 {
                tuple: ArtifactStaticTupleId(0),
                positional_len: 5,
                labels: vec![ArtifactStaticSymbolId(0)],
            }],
        },
    };
    let overflow_bytes = rebuild_container_with_semantic_bytes(
        &overflow,
        SEMANTIC_WORLD_SCHEMA_V69,
        overflow
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&overflow_bytes, &valid_bytes, "target_1_tuple_lane_overflow");
}

#[test]
fn target_2_scope_invalid_scoped_tuple_bounds_rejected_with_rollback() {
    let valid_payload = sample_payload();
    let valid_bytes = valid_payload.encode().unwrap();

    let mut hostile = valid_payload.clone();
    hostile.semantic_world.type_graph.scoped = vec![ScopedTypeV1::Tuple {
        elements: vec![ScopedElementV1 {
            label: None,
            ty: ArtifactScopedTypeId(99),
        }],
    }];
    let hostile_bytes = rebuild_container_with_semantic_bytes(
        &hostile,
        SEMANTIC_WORLD_SCHEMA_V69,
        hostile
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&hostile_bytes, &valid_bytes, "target_2_scoped_tuple_oob");
}

#[test]
fn target_3_checked_site_tuple_at_impossible_presence_non_never_rejected_with_rollback() {
    let valid_payload = sample_payload();
    let valid_bytes = valid_payload.encode().unwrap();

    let mut hostile = valid_payload.clone();
    let owner = StableDeclarationRef {
        module: root_module_ref(),
        path: Box::new(["Probe".into()]),
    };
    let callable = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(owner),
        selector: "at(_)".into(),
        side: StableDispatchSide::Class,
    };
    let mut analysis = CallableAnalysisRecordV2::from_v1_with_observed_import_phases(
        CallableAnalysisRecordV1 {
            callable: callable.clone(),
            body_source_owner: None,
            body_range: SpanV1 { start: 0, end: 0 },
            status: CallableAnalysisStatusV1::Complete,
            exits_unreachable: false,
            flow_graph: CallableFlowGraphV1 {
                entry: Some(0),
                exits: vec![],
                nodes: vec![],
                edges: vec![],
            },
            constructor_super_initializer: None,
            expressions: vec![],
            conformance_evidence: vec![],
            bindings: vec![],
            for_iteration_lanes: vec![],
            positional_expansions: vec![],
            known_invalid_positional_expansions: vec![],
            type_tests: vec![],
            existential_coercions: vec![],
            sequence_literals: vec![],
            associated_resolutions: vec![],
            callable_reference_resolutions: vec![],
            family_applications: vec![],
            local_proof_graph: None,
            match_resolutions: vec![],
            pattern_site_resolutions: vec![],
            entry_flow: CallableFlowStateSummaryV1 {
                bindings: vec![],
                fields: vec![],
                fact_count: 0,
            },
            normal_returns: vec![],
            throws: vec![],
            return_validation: ReturnContractValidationV1::NotApplicable,
            explanations: vec![],
            return_explanation: None,
            diagnostic_cause_count: 0,
            diagnostics: vec![],
            dependencies: vec![],
            semantic_dependencies: vec![],
        },
        vec![],
    );
    analysis.tuple_at = CallableTupleAtRowsV1(vec![CallableTupleAtV1 {
        expression: 0,
        receiver_expression: 0,
        key_expression: 0,
        receiver: ArtifactTypeId(0),
        callable,
        declaration_revision: Fingerprint128::ZERO,
        option_origin: None,
        key: CallableTupleAtKeyV1::Runtime,
        result: CallableTupleAtResultV1::Resolved {
            payload: ArtifactTypeId(0), // Unit, NOT Never!
            result: ArtifactTypeId(0),
            presence: CallableTupleAtPresenceV1::Impossible,
            slot: None,
        },
        operation: CallableTupleOperationV1::SafeIntegerLookup,
    }]);
    hostile.semantic_world.callable_analyses.push(analysis);

    let hostile_bytes = rebuild_container_with_semantic_bytes(
        &hostile,
        SEMANTIC_WORLD_SCHEMA_V69,
        hostile
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&hostile_bytes, &valid_bytes, "target_3_checked_tuple_at_impossible");
}

#[test]
fn target_4_static_graph_sv5_empty_tuple_rejected_with_rollback() {
    let valid_payload = sample_payload();
    let valid_bytes = valid_payload.encode().unwrap();
    let limits = ValidationLimits::default();

    // Empty static tuple row must canonicalize to Unit; rejected on decode
    let mut empty_tuple_payload = valid_payload.clone();
    empty_tuple_payload.semantic_world.static_values = StaticValueGraphV1 {
        values: vec![StaticValueV1::Tuple {
            id: ArtifactStaticTupleId(0),
        }],
        tuples: vec![vec![]],
        tuple_lanes: StaticTupleLaneRowsV1 {
            present: true,
            rows: vec![],
        },
        ..Default::default()
    };
    let empty_tuple_bytes = rebuild_container_with_semantic_bytes(
        &empty_tuple_payload,
        SEMANTIC_WORLD_SCHEMA_V69,
        empty_tuple_payload
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&empty_tuple_bytes, &valid_bytes, "target_4_empty_static_tuple");

    // Valid SV5 graph encodes and decodes with tuple_lanes.present == true
    let valid_sv5 = valid_payload.semantic_world.static_values.encode().unwrap();
    let decoded = StaticValueGraphV1::decode(&valid_sv5, &limits).expect("valid SV5 graph decodes");
    assert!(decoded.tuple_lanes.present);
}

#[test]
fn target_5_runtime_recipe_forged_tuple_at_site_rejected_with_rollback() {
    let valid_image = sample_executable_image();
    let valid_bytes = valid_image.encode().unwrap();
    let common = ValidationLimits::default();
    let caps = ExecutableImageLimitsV1::default();

    // Encode a valid V45 RangeSlice executable image with a marker expression, then
    // mutate the encoded bytes to forge an invalid open-upper inclusive flag.
    let marker_expr: u32 = 0x5152_5354;
    let marker_bytes = marker_expr.to_le_bytes();
    let mut valid_range = valid_image.clone();
    valid_range.constants = vec![telos_compiler_artifact::executable::constant::ConstantRecipeV1::Symbol {
        text: "at(_)".into(),
    }];
    valid_range.semantic_pools[0]
        .type_recipes
        .push(telos_compiler_artifact::executable::semantic::PortableTypeRecipeV1::Special { name: "Int".into() });
    valid_range.semantic_pools[0].exact_value_types = vec![
        telos_compiler_artifact::executable::semantic::PortableRuntimeTypeRecipeV1::Template {
            ty: telos_compiler_artifact::executable::semantic::PortableTypeRecipeId(0),
        },
    ];
    valid_range.prototypes[0].constants = vec![ConstantId(0)];
    valid_range.prototypes[0].max_slots = 2;
    valid_range.prototypes[0].code = vec![
        PortableInstructionV1::GetLocal { operand0: 1 },
        PortableInstructionV1::BuildRange {
            has_lower: false,
            has_upper: false,
            upper_inclusive: false,
        },
        PortableInstructionV1::Invoke { operand0: 1, operand1: 0 },
        PortableInstructionV1::Return {},
    ];
    valid_range.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }; 4];
    valid_range.prototypes[0].send_sites.push(PortableSendSiteV2 {
        instruction: 2,
        kind: PortableSendSiteKindV1::Proven,
        caller_surface: Some(0),
        proven_arguments: Some(0),
        proven_result: Some(0),
        actual_scalar_arguments: None,
        tuple_at: Some(PortableTupleAtSiteV1 {
            expression: marker_expr,
            receiver_slot: 1,
            literal_bits: 0,
            receiver: 0,
            key: 0,
            payload: 0,
            result: 0,
            operation: PortableTupleOperationV1::RangeSlice,
            key_symbol: None,
            key_range: Some(telos_compiler_artifact::executable::prototype::PortableRangeKeyV1 {
                lower: None,
                upper: None,
                upper_inclusive: false,
            }),
        }),
    });
    let mut hostile_bytes = valid_range.encode().unwrap();
    let marker_offset = hostile_bytes
        .windows(4)
        .enumerate()
        .find_map(|(idx, w)| (w == marker_bytes).then_some(idx))
        .expect("marker expression in encoded bytes");
    // Corrupt upper_inclusive flag on open-upper RangeSlice
    hostile_bytes[marker_offset + 29] = 1;

    let mut budget = AllocationBudget::new(32 * 1024 * 1024);
    let err = ExecutableImageV1::decode(&hostile_bytes, &common, &caps, &mut budget).expect_err("forged TupleAt recipe must be rejected");
    assert!(
        matches!(err, ArtifactError::Validation(_) | ArtifactError::LimitExceeded(_)),
        "unexpected error: {err:?}"
    );
    assert_eq!(budget.requested(), 0, "failed executable decode must preserve AllocationBudget");

    let mut recovery_budget = AllocationBudget::new(32 * 1024 * 1024);
    let recovered = ExecutableImageV1::decode(&valid_bytes, &common, &caps, &mut recovery_budget);
    assert!(recovered.is_ok(), "subsequent valid executable load must succeed: {recovered:?}");
    assert!(recovery_budget.requested() > 0);
}

#[test]
fn target_6_executable_v45_abi21_retired_instruction_and_oob_tuple_slot_rejected_with_rollback() {
    let valid_image = sample_executable_image();
    let valid_bytes = valid_image.encode().unwrap();
    let common = ValidationLimits::default();
    let caps = ExecutableImageLimitsV1::default();

    // Retired JumpIfUnsupported under V45 / ABI21
    let mut retired_jump = valid_image.clone();
    retired_jump.prototypes[0].code = vec![
        PortableInstructionV1::JumpIfUnsupported { operand0: 0 },
        PortableInstructionV1::Return {},
    ];
    retired_jump.prototypes[0].spans = vec![SpanV1 { start: 0, end: 0 }, SpanV1 { start: 0, end: 0 }];
    let retired_bytes = retired_jump.encode_unchecked().unwrap();

    let mut budget = AllocationBudget::new(32 * 1024 * 1024);
    let err = ExecutableImageV1::decode(&retired_bytes, &common, &caps, &mut budget).expect_err("retired instruction must be rejected");
    assert!(
        matches!(err, ArtifactError::Validation(_) | ArtifactError::LimitExceeded(_)),
        "unexpected error: {err:?}"
    );
    assert_eq!(budget.requested(), 0, "failed executable decode must preserve AllocationBudget");

    // Out-of-bounds ConstantId in prototype constants under V45 / ABI21
    let mut oob_const = valid_image.clone();
    oob_const.prototypes[0].constants = vec![ConstantId(77)];
    let oob_bytes = oob_const.encode_unchecked().unwrap();

    let mut budget2 = AllocationBudget::new(32 * 1024 * 1024);
    let err2 = ExecutableImageV1::decode(&oob_bytes, &common, &caps, &mut budget2).expect_err("oob ConstantId must be rejected");
    assert!(
        matches!(err2, ArtifactError::Validation(_) | ArtifactError::LimitExceeded(_) | ArtifactError::Codec(_)),
        "unexpected error: {err2:?}"
    );
    assert_eq!(budget2.requested(), 0, "failed executable decode must preserve AllocationBudget");

    let mut recovery_budget = AllocationBudget::new(32 * 1024 * 1024);
    assert!(ExecutableImageV1::decode(&valid_bytes, &common, &caps, &mut recovery_budget).is_ok());
}

#[test]
fn target_7_compatibility_tm28_sv5_v69_v45_abi21_mismatches_rejected_with_rollback() {
    let valid_payload = sample_payload();
    let valid_bytes = valid_payload.encode().unwrap();
    let valid_exec = sample_executable_image();
    let valid_exec_bytes = valid_exec.encode().unwrap();
    let common = ValidationLimits::default();
    let caps = ExecutableImageLimitsV1::default();

    // 1. EXECUTABLE_SCHEMA_V45 paired with PORTABLE_BYTECODE_ABI_V20
    let mut bad_abi = valid_exec.clone();
    bad_abi.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V20;
    let bad_abi_bytes = bad_abi.encode_unchecked().unwrap();
    let mut budget = AllocationBudget::new(32 * 1024 * 1024);
    let err = ExecutableImageV1::decode(&bad_abi_bytes, &common, &caps, &mut budget).expect_err("V45 + ABI20 mismatch must be rejected");
    assert!(
        matches!(err, ArtifactError::Validation(_) | ArtifactError::LimitExceeded(_)),
        "unexpected error: {err:?}"
    );
    assert_eq!(budget.requested(), 0);

    // 2. EXECUTABLE_SCHEMA_V44 paired with PORTABLE_BYTECODE_ABI_V21
    let mut bad_schema = valid_exec.clone();
    bad_schema.compatibility.executable_schema = EXECUTABLE_SCHEMA_V44;
    bad_schema.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V21;
    let bad_schema_bytes = bad_schema.encode_unchecked().unwrap();
    let mut budget2 = AllocationBudget::new(32 * 1024 * 1024);
    let err2 = ExecutableImageV1::decode(&bad_schema_bytes, &common, &caps, &mut budget2).expect_err("V44 + ABI21 mismatch must be rejected");
    assert!(
        matches!(err2, ArtifactError::Validation(_) | ArtifactError::LimitExceeded(_)),
        "unexpected error: {err2:?}"
    );
    assert_eq!(budget2.requested(), 0);

    // 3. Future SemanticWorld schema (current + 1) rejected cleanly
    let future_sem = rebuild_container_with_semantic_bytes(
        &valid_payload,
        SEMANTIC_WORLD_SCHEMA_CURRENT + 1,
        valid_payload
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_CURRENT + 1)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&future_sem, &valid_bytes, "target_7_future_semantic_schema");

    // 4. Future nested OpenTuple tag under old SEMANTIC_WORLD_SCHEMA_V55 rejected cleanly
    let mut future_tag_in_old = valid_payload.clone();
    future_tag_in_old.semantic_world.type_graph.scoped = vec![ScopedTypeV1::OpenTuple {
        tuple: ScopedPackV1 {
            elements: vec![],
            positionals: ScopedRemainderV1::None,
            labeled: ScopedRemainderV1::None,
        },
    }];
    let future_tag_bytes = rebuild_container_with_semantic_bytes(
        &future_tag_in_old,
        SEMANTIC_WORLD_SCHEMA_V55,
        future_tag_in_old
            .semantic_world
            .encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V55)
            .unwrap(),
    );
    assert_payload_rejected_with_clean_rollback(&future_tag_bytes, &valid_bytes, "target_7_future_tag_under_v55");

    // Verify valid executable image still loads cleanly
    let mut recovery_budget = AllocationBudget::new(32 * 1024 * 1024);
    assert!(ExecutableImageV1::decode(&valid_exec_bytes, &common, &caps, &mut recovery_budget).is_ok());
}

#[test]
fn target_8_dependencies_forged_query_product_and_family_rejected_with_rollback() {
    let valid_payload = sample_payload();
    let valid_bytes = valid_payload.encode().unwrap();

    // Forge a QueryImageV4 root with mismatched physical product family
    let mut hostile = valid_payload.clone();
    hostile.query_image.supported_roots = vec![QueryRootEntryV4 {
        key: PortableQueryKeyV1 {
            kind: PortableQueryKindV1::StaticDefinition,
            owner: PortableQueryOwnerKeyV1::Declaration(StableDeclarationRef {
                module: root_module_ref(),
                path: Box::new(["Forged".into()]),
            }),
        },
        product: QueryProductRefV3 {
            family: PortableQueryProductFamilyV1::Module,
            row_index: 0,
        },
        input_fingerprint: 1,
        product_fingerprint: 2,
        dependency_indices: vec![],
    }];

    let mut builder = TeloscContainerBuilder::new(hostile.header.clone());
    builder.add_section(
        SectionKind::ModuleWorld,
        MODULE_WORLD_SCHEMA_V2,
        SectionFlags::REQUIRED,
        hostile.module_world.encode().unwrap(),
    );
    builder.add_section(
        SectionKind::SemanticWorld,
        SEMANTIC_WORLD_SCHEMA_CURRENT,
        SectionFlags::REQUIRED,
        hostile.semantic_world.encode().unwrap(),
    );
    builder.add_section(
        SectionKind::QueryImage,
        QUERY_IMAGE_SCHEMA_V4,
        SectionFlags::REQUIRED,
        hostile.query_image.encode().unwrap(),
    );
    builder.add_section(
        SectionKind::Metadata,
        TYPE_METADATA_SCHEMA_VERSION,
        SectionFlags::REQUIRED,
        hostile.metadata.encode().unwrap(),
    );
    let hostile_bytes = builder.build().unwrap();

    assert_payload_rejected_with_clean_rollback(&hostile_bytes, &valid_bytes, "target_8_forged_query_family");
}

#[test]
fn v71_static_range_world_gate_preserves_legacy_and_rejects_type_graph_admission() {
    use telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1;
    use telos_compiler_artifact::semantic::world::{SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V70, SEMANTIC_WORLD_SCHEMA_V71};
    let limits = ValidationLimits::default();
    let mut world = sample_payload().semantic_world;
    let old = world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V70).unwrap();
    assert_eq!(SemanticWorldV4::decode(&old, &limits).unwrap(), world);
    let range = StaticValueV1::Range {
        lower: Some(StaticRangeBoundV1::Int { decimal: "-18446744073709551616".into() }),
        upper: None,
        inclusive: false,
    };
    world.static_values.values.push(range.clone());
    let bytes = world.encode().unwrap();
    assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
    assert_eq!(SemanticWorldV4::decode(&bytes, &limits).unwrap(), world);
    let v71 = world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V71).unwrap();
    assert_eq!(SemanticWorldV4::decode(&v71, &limits).unwrap(), world);
    assert!(world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V70).is_err());
    let mut mislabeled = bytes;
    mislabeled[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V70.to_le_bytes());
    assert!(SemanticWorldV4::decode(&mislabeled, &limits).is_err());
    world.type_graph.values.values.push(range);
    assert!(world.encode().is_err(), "native Range cannot enter paired type graph");
}

#[test]
fn retired_pack_identity_error_variant_and_codec_surface() {
    let err = ArtifactError::RetiredPackIdentity("proper Pack type retired in V69".into());
    assert!(matches!(err, ArtifactError::RetiredPackIdentity(_)));
    assert!(err.to_string().contains("retired Pack identity"));
    assert_eq!(SEMANTIC_WORLD_SCHEMA_V68 + 1, SEMANTIC_WORLD_SCHEMA_V69);
    assert_eq!(STATIC_VALUE_GRAPH_SCHEMA_V5, 5);
    assert_eq!(EXECUTABLE_SCHEMA_V45, 45);
    assert_eq!(PORTABLE_BYTECODE_ABI_V21, 21);
    assert_eq!(TYPE_METADATA_SCHEMA_VERSION, 29);
}
