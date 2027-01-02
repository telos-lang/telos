use telos_compiler_artifact::attribute::{
    ATTRIBUTE_SECTION_SCHEMA_V1, AttributeArtifactSectionV1, AttributeSectionLimitsV1, PortableAttributeAnalysisContextV1, PortableAttributeApplicationIdV1,
    PortableAttributeArgumentIdV1, PortableAttributeEffectKindV1, PortableAttributeOwnerV1, PortableAttributePublicationAppV1, PortableAttributeStageKindV1,
    PortableDeclarationAttributePublicationV1, PortableModuleAttributeSemanticV1,
};
use telos_compiler_artifact::*;
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};

fn base_header(capabilities: TeloscCapabilities) -> TeloscHeaderV2 {
    TeloscHeaderV2 {
        container_schema: TELOSC_CONTAINER_SCHEMA_V2,
        minimum_reader_schema: TELOSC_MIN_READER_SCHEMA_V2,
        package_identity: TeloscPackageIdentity::universe(),
        semantic_model_version: 1,
        stable_identity_schema: header::STABLE_IDENTITY_SCHEMA_V1,
        module_semantic_abi: header::MODULE_SEMANTIC_ABI_V2,
        semantic_artifact_abi: header::SEMANTIC_ARTIFACT_ABI_V3,
        query_fingerprint_abi: header::QUERY_FINGERPRINT_ABI_V3,
        native_surface_schema_version: 1,
        native_catalog_fingerprint: [6; 16],
        type_metadata_schema_version: 1,
        capabilities,
        source_digest: ArtifactDigest([1; 32]),
        interface_digest: ArtifactDigest([2; 32]),
        semantic_digest: ArtifactDigest([3; 32]),
        query_digest: ArtifactDigest([4; 32]),
        metadata_digest: ArtifactDigest([5; 32]),
        artifact_digest: ArtifactDigest::ZERO,
        section_count: 0,
    }
}

fn add_required_base_sections(builder: &mut TeloscContainerBuilder) {
    builder.add_section(
        SectionKind::ModuleWorld,
        telos_compiler_artifact::module_world::MODULE_WORLD_SCHEMA_V2,
        SectionFlags::REQUIRED,
        b"module".to_vec(),
    );
    builder.add_section(
        SectionKind::SemanticWorld,
        telos_compiler_artifact::semantic::world::SEMANTIC_WORLD_SCHEMA_V10,
        SectionFlags::REQUIRED,
        b"semantic".to_vec(),
    );
    builder.add_section(
        SectionKind::QueryImage,
        telos_compiler_artifact::query::QUERY_IMAGE_SCHEMA_V4,
        SectionFlags::REQUIRED,
        b"query".to_vec(),
    );
    builder.add_section(SectionKind::Metadata, 1, SectionFlags::REQUIRED, b"meta".to_vec());
}

fn sample_attribute_section() -> AttributeArtifactSectionV1 {
    let module = StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        },
        path: Box::new(["demo".into()]),
    };
    let owner = StableDeclarationRef {
        module: module.clone(),
        path: Box::new(["Widget".into()]),
    };
    let app_id = PortableAttributeApplicationIdV1 {
        owner: PortableAttributeOwnerV1::Declaration { declaration: owner.clone() },
        declaration: StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["Tag".into()]),
        },
        name: "Tag".into(),
        occurrence: 0,
    };
    let arg_id = PortableAttributeArgumentIdV1 {
        owner: PortableAttributeOwnerV1::Declaration { declaration: owner.clone() },
        attribute_name: "Tag".into(),
        occurrence: 0,
        argument: u32::MAX,
        context: PortableAttributeAnalysisContextV1::ModuleInitialization,
        consumer_callable: None,
    };
    AttributeArtifactSectionV1 {
        error_recipes: Vec::new(),
        semantic_modules: vec![PortableModuleAttributeSemanticV1 {
            module,
            publications: vec![PortableDeclarationAttributePublicationV1 {
                owner,
                applications: vec![PortableAttributePublicationAppV1 {
                    application_id: app_id,
                    argument_id: arg_id,
                    source_ordinal: 0,
                    stage: PortableAttributeStageKindV1::RuntimeRetained,
                    attribute_type: None,
                    host: None,
                    effects: vec![PortableAttributeEffectKindV1::HiddenState],
                    has_runtime_retained_value: true,
                    has_closed_runtime_dependencies: true,
                    privileged: None,
                }],
                hidden_slots: Vec::new(),
                class_wide_targets: Vec::new(),
                pending_providers: Vec::new(),
                argument_packs: Vec::new(),
                input_fingerprint: 11,
                product_fingerprint: 22,
                product_digest: 33,
            }],
            extra_argument_analyses: Vec::new(),
        }],
        executable: None,
    }
}

#[test]
fn attribute_section_round_trips_deterministically_and_enforces_envelope() {
    let section = sample_attribute_section();
    let encoded_a = section.encode().expect("encode A");
    let encoded_b = section.encode().expect("encode B");
    assert_eq!(encoded_a, encoded_b, "attribute section encoding must be deterministic");

    let limits = ValidationLimits::default();
    let attr_limits = AttributeSectionLimitsV1::default();
    let decoded = AttributeArtifactSectionV1::decode(&encoded_a, &limits, &attr_limits).expect("decode section");
    assert_eq!(decoded, section);

    // Container round-trip with capability + REQUIRED section.
    let mut header =
        base_header(TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1 | TeloscCapabilities::RUNTIME_PUBLIC_METADATA | TeloscCapabilities::ATTRIBUTE_PUBLICATION);
    let mut builder = TeloscContainerBuilder::new(header.clone());
    add_required_base_sections(&mut builder);
    builder.add_section(SectionKind::Attributes, ATTRIBUTE_SECTION_SCHEMA_V1, SectionFlags::REQUIRED, encoded_a.clone());
    let container_bytes = builder.build().expect("build container");
    let view = TeloscContainerView::parse(&container_bytes, &limits).expect("parse container");
    assert_eq!(view.get_section(SectionKind::Attributes), Some(encoded_a.as_slice()));

    // Capability present without section -> rejected.
    let mut missing_sec_builder = TeloscContainerBuilder::new(header.clone());
    add_required_base_sections(&mut missing_sec_builder);
    let missing_sec_bytes = missing_sec_builder.build().expect("build missing section");
    let err = TeloscContainerView::parse(&missing_sec_bytes, &limits).unwrap_err();
    assert!(matches!(
        err,
        ArtifactError::Container(ContainerError::MissingRequiredSection(SectionKind::Attributes))
    ));

    // Section present without capability -> rejected.
    header.capabilities.remove(TeloscCapabilities::ATTRIBUTE_PUBLICATION);
    let mut missing_cap_builder = TeloscContainerBuilder::new(header);
    add_required_base_sections(&mut missing_cap_builder);
    missing_cap_builder.add_section(SectionKind::Attributes, ATTRIBUTE_SECTION_SCHEMA_V1, SectionFlags::REQUIRED, encoded_a.clone());
    let missing_cap_bytes = missing_cap_builder.build().expect("build missing capability");
    let err = TeloscContainerView::parse(&missing_cap_bytes, &limits).unwrap_err();
    assert!(matches!(
        err,
        ArtifactError::Container(ContainerError::CapabilitySectionMismatch {
            section: SectionKind::Attributes,
            ..
        })
    ));

    // Supported directory schema cannot relabel the payload.
    let mut mismatch = TeloscContainerBuilder::new(base_header(
        TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1 | TeloscCapabilities::RUNTIME_PUBLIC_METADATA | TeloscCapabilities::ATTRIBUTE_PUBLICATION,
    ));
    add_required_base_sections(&mut mismatch);
    mismatch.add_section(
        SectionKind::Attributes,
        telos_compiler_artifact::attribute::ATTRIBUTE_SECTION_SCHEMA_V2,
        SectionFlags::REQUIRED,
        encoded_a.clone(),
    );
    let bytes = mismatch.build().unwrap();
    assert!(
        TeloscContainerView::parse(&bytes, &limits)
            .unwrap_err()
            .to_string()
            .contains("directory and payload schema disagree")
    );

    // Unsupported schema version -> rejected.
    let unsupported_schema_header =
        base_header(TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1 | TeloscCapabilities::RUNTIME_PUBLIC_METADATA | TeloscCapabilities::ATTRIBUTE_PUBLICATION);
    let mut bad_schema_builder = TeloscContainerBuilder::new(unsupported_schema_header);
    add_required_base_sections(&mut bad_schema_builder);
    bad_schema_builder.add_section(
        SectionKind::Attributes,
        telos_compiler_artifact::attribute::ATTRIBUTE_SECTION_SCHEMA_V3 + 1,
        SectionFlags::REQUIRED,
        encoded_a.clone(),
    );
    let bad_schema_bytes = bad_schema_builder.build().expect("build bad schema");
    let err = TeloscContainerView::parse(&bad_schema_bytes, &limits).unwrap_err();
    assert!(matches!(
        err,
        ArtifactError::Container(ContainerError::UnsupportedSectionSchema {
            section: SectionKind::Attributes,
            ..
        })
    ));

    // Allocation budget failure is transactional.
    let mut tiny_budget = AllocationBudget::new(8);
    let budget_err = AttributeArtifactSectionV1::decode_with_allocation_budget(&encoded_a, &limits, &attr_limits, &mut tiny_budget).unwrap_err();
    assert!(matches!(budget_err, ArtifactError::Allocation(_)));
    assert_eq!(tiny_budget.requested(), 0, "failed decode must not commit allocations");

    // Tight AttributeSectionLimitsV1 rejects overflow.
    let tight_limits = AttributeSectionLimitsV1 {
        max_applications: 0,
        ..Default::default()
    };
    let limit_err = AttributeArtifactSectionV1::decode(&encoded_a, &limits, &tight_limits).unwrap_err();
    assert!(matches!(limit_err, ArtifactError::LimitExceeded(_)));
}
