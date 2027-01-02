use telos_type_meta::bundle::SemanticMetadataBundle;
use telos_type_meta::declaration::{StaticDomainCaseRecord, StaticDomainDeclarationRecord, StaticDomainParameterRecord};
use telos_type_meta::encode::{decode_metadata_json, encode_metadata_json};
use telos_type_meta::field_key::FieldKeyRef;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::generic::{GenericParameterModeRef, StableTypeParameterOwnerRef, StableTypeParameterRef, TypeParameterRecord, VarianceRef};
use telos_type_meta::header::{
    ArtifactIdentityScheme, MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity,
    SEMANTIC_MODEL_VERSION, SemanticMetadataHeader, TYPE_METADATA_SCHEMA_VERSION,
};
use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef};
use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId, PackLaneRef, StaticDomainRef};
use telos_type_meta::scoped_type::{
    ScopedOpenRecordTypeRef, ScopedRecordFieldRef, ScopedRecordRowTailRef, ScopedRecordRowTypeRef, ScopedRecordTailRef, ScopedTypeNode, ScopedTypeNodeEntry,
    ScopedTypeNodeId,
};
use telos_type_meta::type_node::{
    OpenRecordTypeRef, RecordFieldRef, StaticArgumentRef, StaticConstructorRef, StaticDataRef, StructuralMemberPresenceRef, TypeMemberProjectionRef,
    TypeMemberSelectorRef, TypeNode, TypeNodeEntry, TypeNodeId,
};
use telos_type_meta::validate::{MetadataValidationError, ValidationLimits, validate_metadata_bundle};

fn sample_header(version: u32, record_rows: bool) -> SemanticMetadataHeader {
    SemanticMetadataHeader {
        schema_version: version,
        semantic_model_version: SEMANTIC_MODEL_VERSION,
        producer: ProducerIdentity("telos-test".into()),
        producer_version: "0.1.0".into(),
        native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
        profile: MetadataProfile::RuntimePublic,
        features: MetadataFeatures {
            type_lambdas: true,
            record_rows,
            static_domains: false,
            runtime_type_constants: false,
            source_occurrences: false,
            static_values: false,
            static_constants: false,
            static_definitions: false,
            advanced_sections: Box::new([]),
        },
        identity_scheme: ArtifactIdentityScheme::V1Standard,
        source_fingerprint: Fingerprint128::ZERO,
        interface_fingerprint: Fingerprint128::ZERO,
    }
}

#[test]
fn callable_owner_v11_roundtrips_and_v10_declaration_owner_decodes() {
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide, StableImplRef, StableVariantRef};
    let module = StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        },
        path: Box::new([]),
    };
    let declaration = StableDeclarationRef {
        module: module.clone(),
        path: Box::new(["Box".into()]),
    };
    let owners = [
        StableCallableOwnerRef::Declaration(declaration.clone()),
        StableCallableOwnerRef::Variant(StableVariantRef {
            owner: declaration.clone(),
            selector: "Some(_)".into(),
        }),
        StableCallableOwnerRef::Conformance(StableImplRef { module, local_id: 3 }),
    ];
    for owner in owners {
        let callable = StableCallableRef {
            owner,
            side: StableDispatchSide::Instance,
            selector: "foo(_)".into(),
        };
        let encoded = serde_json::to_value(&callable).unwrap();
        assert_eq!(serde_json::from_value::<StableCallableRef>(encoded.clone()).unwrap(), callable);
        let mut bundle = sample_bundle(TYPE_METADATA_SCHEMA_VERSION, false);
        bundle.callables = Box::new([telos_type_meta::declaration::CallableSemanticRecord {
            callable: callable.clone(),
            generic_signature: None,
            parameters: Box::new([]),
            return_type: telos_type_meta::declaration::PublishedTypeSlot::Known {
                form: TypeNodeId(0),
                authority: telos_type_meta::declaration::PublishedTypeAuthority::DeclaredAnnotation,
            },
            declared_return_type: Some(telos_type_meta::declaration::PublishedTypeSlot::Known {
                form: TypeNodeId(0),
                authority: telos_type_meta::declaration::PublishedTypeAuthority::DeclaredAnnotation,
            }),
            static_call_contract: Some(telos_type_meta::declaration::StaticCallContractRef::RuntimeOrdinary),
            is_final: Some(false),
            is_intrinsic: Some(false),
            source: None,
        }]);
        let json = encode_metadata_json(&bundle).unwrap();
        assert_eq!(decode_metadata_json(&json, &ValidationLimits::default()).unwrap(), bundle);
        if let StableCallableOwnerRef::Declaration(_) = &callable.owner {
            let mut legacy = encoded;
            legacy["owner"] = serde_json::to_value(&declaration).unwrap();
            assert_eq!(serde_json::from_value::<StableCallableRef>(legacy.clone()).unwrap(), callable);
            let mut legacy_bundle = serde_json::to_value(&bundle).unwrap();
            legacy_bundle["header"]["schema_version"] = serde_json::json!(10);
            legacy_bundle["callables"][0]["callable"] = legacy;
            // Schema 10 predates every V18 callable-exactness field. Legacy
            // callable-owner compatibility must be tested without smuggling
            // newer semantic claims into the old bundle.
            legacy_bundle["callables"][0].as_object_mut().unwrap().remove("declared_return_type");
            legacy_bundle["callables"][0].as_object_mut().unwrap().remove("static_call_contract");
            legacy_bundle["callables"][0].as_object_mut().unwrap().remove("is_final");
            legacy_bundle["callables"][0].as_object_mut().unwrap().remove("is_intrinsic");
            let decoded = decode_metadata_json(&serde_json::to_string(&legacy_bundle).unwrap(), &ValidationLimits::default()).unwrap();
            assert_eq!(decoded.header.schema_version, 10);
            assert_eq!(decoded.callables[0].callable, callable);
        }
    }
    // The schema floor is a compile-time invariant, not a runtime assertion.
    const { assert!(TYPE_METADATA_SCHEMA_VERSION >= 11) };
}

#[test]
fn schema_v12_exact_integers_round_trip_and_legacy_numeric_terms_decode() {
    use telos_type_meta::StaticInt;
    let mut bundle = sample_bundle(12, false);
    bundle.header.features.static_domains = true;
    bundle.kinds = Box::new([KindNodeEntry {
        node: KindNode::StaticDomain(StaticDomainRef::ConstInt),
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    bundle.types = ["1234567890123456789012345678901234567890", "-1234567890123456789012345678901234567890", "7"]
        .map(|text| TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::ConstInt(StaticInt::new(text.parse().unwrap())),
            structural_fingerprint: Fingerprint128::ZERO,
        })
        .into();
    let json = encode_metadata_json(&bundle).unwrap();
    assert_eq!(decode_metadata_json(&json, &ValidationLimits::default()).unwrap(), bundle);

    let mut legacy = serde_json::to_value(&bundle).unwrap();
    legacy["header"]["schema_version"] = serde_json::json!(11);
    legacy["types"] = serde_json::json!([{
        "kind": 0, "form": {"ConstInt": -7}, "structural_fingerprint": vec![0_u8; 16]
    }]);
    let decoded = decode_metadata_json(&legacy.to_string(), &ValidationLimits::default()).unwrap();
    assert_eq!(decoded.types[0].form, TypeNode::ConstInt(StaticInt::Small(-7)));
}

fn sample_bundle(version: u32, record_rows: bool) -> SemanticMetadataBundle {
    SemanticMetadataBundle {
        header: sample_header(version, record_rows),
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
        module_roots: Box::new([]),
        runtime_roots: Box::new([]),
        occurrences: Box::new([]),
        static_values: Box::new([]),
        static_constants: Box::new([]),
        static_definitions: Box::new([]),
        extensions: Box::new([]),
    }
}

fn scoped_record_row_bundle(version: u32) -> SemanticMetadataBundle {
    let declaration = schema_v8_static_declaration("RowOwner");
    let row_parameter = StableTypeParameterRef {
        owner: StableTypeParameterOwnerRef::Declaration(declaration),
        index: 0,
    };
    let mut bundle = sample_bundle(version, true);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::RecordRow,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(0), KindNodeId(1)]),
                result: KindNodeId(1),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(1)]),
                result: KindNodeId(1),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.parameters = Box::new([TypeParameterRecord {
        id: row_parameter.clone(),
        name: "Fs".into(),
        kind: KindNodeId(1),
        variance: VarianceRef::Invariant,
        mode: GenericParameterModeRef::LabeledPack,
        source: None,
    }]);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(1),
            form: TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
                subject: TypeNodeId(0),
                selector: TypeMemberSelectorRef::Named("Fields".into()),
                arguments: Box::new([]),
                source_declaration: None,
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Free(TypeNodeId(0)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::RecordRow(ScopedRecordRowTypeRef {
                fields: Box::new([ScopedRecordFieldRef {
                    key: FieldKeyRef::Symbol("payload".into()),
                    ty: ScopedTypeNodeId(0),
                    presence: StructuralMemberPresenceRef::Required,
                }]),
                tail: ScopedRecordRowTailRef::Closed,
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::Lambda {
                parameter_kinds: Box::new([KindNodeId(0), KindNodeId(1)]),
                parameter_modes: None,
                body: ScopedTypeNodeId(1),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::RecordRow(ScopedRecordRowTypeRef {
                fields: Box::new([]),
                tail: ScopedRecordRowTailRef::Bound { depth: 0, index: 1 },
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::RecordRow(ScopedRecordRowTypeRef {
                fields: Box::new([]),
                tail: ScopedRecordRowTailRef::FreeParameter(row_parameter),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::Lambda {
                parameter_kinds: Box::new([KindNodeId(0), KindNodeId(1)]),
                parameter_modes: None,
                body: ScopedTypeNodeId(3),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::RecordRow(ScopedRecordRowTypeRef {
                fields: Box::new([]),
                tail: ScopedRecordRowTailRef::Projection(TypeNodeId(1)),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle
}

#[test]
fn schema_v9_scoped_record_rows_round_trip_all_tail_forms_and_v8_remains_compatible() {
    let limits = ValidationLimits::default();
    let mut v8 = sample_bundle(8, true);
    v8.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::RecordRow,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(1)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    v8.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::OpenRecord(ScopedOpenRecordTypeRef {
                fields: Box::new([]),
                tail: ScopedRecordTailRef::Bound { depth: 0, index: 0 },
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::Lambda {
                parameter_kinds: Box::new([KindNodeId(1)]),
                parameter_modes: None,
                body: ScopedTypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    validate_metadata_bundle(&v8, &limits).expect("legacy schema-v8 scoped open-row bundle validates");
    let encoded_v8 = encode_metadata_json(&v8).unwrap();
    assert_eq!(decode_metadata_json(&encoded_v8, &limits).unwrap(), v8);

    let bundle = scoped_record_row_bundle(9);
    validate_metadata_bundle(&bundle, &limits).expect("v9 scoped row args should validate");
    let encoded = encode_metadata_json(&bundle).unwrap();
    assert_eq!(decode_metadata_json(&encoded, &limits).unwrap(), bundle);

    let mut old_schema = bundle.clone();
    old_schema.header.schema_version = 8;
    assert!(matches!(
        validate_metadata_bundle(&old_schema, &limits),
        Err(MetadataValidationError::Malformed(message)) if message.contains("schema before v9")
    ));

    let mut wrong_kind = bundle.clone();
    wrong_kind.scoped_types[3].kind = KindNodeId(0);
    assert!(
        matches!(validate_metadata_bundle(&wrong_kind, &limits), Err(MetadataValidationError::Malformed(message)) if message.contains("must have kind RecordRow"))
    );

    let mut wrong_field_kind = bundle.clone();
    wrong_field_kind.scoped_types[0].kind = KindNodeId(1);
    assert!(matches!(
        validate_metadata_bundle(&wrong_field_kind, &limits),
        Err(MetadataValidationError::Malformed(message)) if message.contains("payload") && message.contains("must have kind Type")
    ));

    let mut duplicate = bundle.clone();
    let ScopedTypeNode::RecordRow(row) = &mut duplicate.scoped_types[1].form else {
        unreachable!()
    };
    row.fields = Box::new([
        ScopedRecordFieldRef {
            key: FieldKeyRef::Symbol("payload".into()),
            ty: ScopedTypeNodeId(0),
            presence: StructuralMemberPresenceRef::Required,
        },
        ScopedRecordFieldRef {
            key: FieldKeyRef::Symbol("payload".into()),
            ty: ScopedTypeNodeId(0),
            presence: StructuralMemberPresenceRef::Required,
        },
    ]);
    assert!(matches!(
        validate_metadata_bundle(&duplicate, &limits),
        Err(MetadataValidationError::RecordDuplicateField { .. })
    ));

    let mut bad_projection = bundle;
    let ScopedTypeNode::RecordRow(row) = &mut bad_projection.scoped_types[4].form else {
        unreachable!()
    };
    row.tail = ScopedRecordRowTailRef::Projection(TypeNodeId(0));
    assert!(
        matches!(validate_metadata_bundle(&bad_projection, &limits), Err(MetadataValidationError::Malformed(message)) if message.contains("projection tail") && message.contains("RecordRow"))
    );
}

fn schema_v8_static_declaration(name: &str) -> StableDeclarationRef {
    StableDeclarationRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "schema-v8".into(),
                version: "1".into(),
            },
            path: Box::new(["types".into()]),
        },
        path: Box::new([name.into()]),
    }
}

fn schema_v8_nominal_domain_bundle(version: u32) -> (SemanticMetadataBundle, StableDeclarationRef) {
    let declaration = schema_v8_static_declaration("Shape");
    let mut bundle = sample_bundle(version, false);
    bundle.header.features.static_domains = true;
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::StaticDomain(StaticDomainRef::Nominal {
                declaration: declaration.clone(),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    (bundle, declaration)
}

fn schema_v8_domain_record(declaration: &StableDeclarationRef, cases: Box<[StaticDomainCaseRecord]>) -> StaticDomainDeclarationRecord {
    StaticDomainDeclarationRecord {
        declaration: StableStaticDomainDeclarationRef::Nominal(declaration.clone()),
        owner_parameters: Box::new([]),
        cases,
    }
}

fn schema_v8_value_data_bundle() -> (SemanticMetadataBundle, StableDeclarationRef) {
    let (mut bundle, declaration) = schema_v8_nominal_domain_bundle(8);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(1),
            form: TypeNode::StaticData(StaticDataRef {
                domain: StaticDomainRef::Nominal {
                    declaration: declaration.clone(),
                },
                constructor: StaticConstructorRef {
                    declaration: declaration.clone(),
                    case_name: "Value".into(),
                },
                arguments: Box::new([StaticArgumentRef::Term(TypeNodeId(0))]),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.static_domains = Box::new([schema_v8_domain_record(
        &declaration,
        Box::new([StaticDomainCaseRecord {
            name: "Value".into(),
            parameter_kinds: Box::new([KindNodeId(0)]),
        }]),
    )]);
    (bundle, declaration)
}

#[test]
fn schema_v8_requires_a_catalog_for_nominal_and_associated_static_domain_kinds() {
    let limits = ValidationLimits::default();
    let (nominal, declaration) = schema_v8_nominal_domain_bundle(8);
    assert_eq!(
        validate_metadata_bundle(&nominal, &limits).unwrap_err(),
        MetadataValidationError::MissingStaticDomainCatalogEntry(StableStaticDomainDeclarationRef::Nominal(declaration))
    );

    let mut associated = sample_bundle(8, false);
    associated.header.features.static_domains = true;
    let owner = schema_v8_static_declaration("Container");
    let associated_declaration = telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef { owner, name: "State".into() };
    associated.kinds = Box::new([KindNodeEntry {
        node: KindNode::StaticDomain(StaticDomainRef::Associated {
            declaration: associated_declaration.clone(),
            owner_environment: Box::new([]),
        }),
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    assert_eq!(
        validate_metadata_bundle(&associated, &limits).unwrap_err(),
        MetadataValidationError::MissingStaticDomainCatalogEntry(StableStaticDomainDeclarationRef::Associated(associated_declaration))
    );
}

#[test]
fn older_projection_metadata_without_source_identity_remains_compatible() {
    use telos_type_meta::encode::decode_metadata_json;

    let mut bundle = sample_bundle(8, false);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
                subject: TypeNodeId(0),
                selector: TypeMemberSelectorRef::Named("Fields".into()),
                arguments: Box::new([]),
                source_declaration: None,
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    let mut wire = serde_json::to_value(&bundle).expect("schema-v8 bundle serializes");
    fn remove_projection_source_identity(value: &mut serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(object) => {
                if let Some(serde_json::Value::Object(projection)) = object.get_mut("TypeMemberProjection") {
                    return projection.remove("source_declaration").is_some();
                }
                object.values_mut().any(remove_projection_source_identity)
            }
            serde_json::Value::Array(items) => items.iter_mut().any(remove_projection_source_identity),
            _ => false,
        }
    }
    assert!(
        remove_projection_source_identity(&mut wire),
        "projection field should be present in current serialization"
    );

    let decoded = decode_metadata_json(&wire.to_string(), &ValidationLimits::default()).expect("legacy source-less projection remains valid metadata");
    let TypeNode::TypeMemberProjection(projection) = &decoded.types[1].form else {
        panic!("expected decoded type-member projection");
    };
    assert!(projection.source_declaration.is_none());
}

#[test]
fn schema_v8_rejects_duplicate_declarations_and_duplicate_or_unsorted_cases() {
    let limits = ValidationLimits::default();
    let (mut bundle, declaration) = schema_v8_nominal_domain_bundle(8);
    let record = schema_v8_domain_record(&declaration, Box::new([]));
    bundle.static_domains = Box::new([record.clone(), record]);
    assert_eq!(
        validate_metadata_bundle(&bundle, &limits).unwrap_err(),
        MetadataValidationError::DuplicateStaticDomainCatalogEntry(StableStaticDomainDeclarationRef::Nominal(declaration.clone()))
    );

    let (mut duplicate_cases, declaration) = schema_v8_nominal_domain_bundle(8);
    duplicate_cases.static_domains = Box::new([schema_v8_domain_record(
        &declaration,
        Box::new([
            StaticDomainCaseRecord {
                name: "A".into(),
                parameter_kinds: Box::new([]),
            },
            StaticDomainCaseRecord {
                name: "A".into(),
                parameter_kinds: Box::new([]),
            },
        ]),
    )]);
    assert!(matches!(
        validate_metadata_bundle(&duplicate_cases, &limits),
        Err(MetadataValidationError::DuplicateStaticDomainCase { case, .. }) if case.as_ref() == "A"
    ));

    let (mut unsorted_cases, declaration) = schema_v8_nominal_domain_bundle(8);
    unsorted_cases.static_domains = Box::new([schema_v8_domain_record(
        &declaration,
        Box::new([
            StaticDomainCaseRecord {
                name: "Z".into(),
                parameter_kinds: Box::new([]),
            },
            StaticDomainCaseRecord {
                name: "A".into(),
                parameter_kinds: Box::new([]),
            },
        ]),
    )]);
    assert!(matches!(
        validate_metadata_bundle(&unsorted_cases, &limits),
        Err(MetadataValidationError::Malformed(message)) if message.contains("static-domain cases must be sorted")
    ));
}

#[test]
fn schema_v8_validates_owner_parameter_modes_and_owner_environment_kinds() {
    let limits = ValidationLimits::default();
    let (mut invalid_mode, declaration) = schema_v8_nominal_domain_bundle(8);
    invalid_mode.static_domains = Box::new([StaticDomainDeclarationRecord {
        declaration: StableStaticDomainDeclarationRef::Nominal(declaration),
        owner_parameters: Box::new([StaticDomainParameterRecord {
            kind: KindNodeId(0),
            mode: GenericParameterModeRef::PositionalPack,
        }]),
        cases: Box::new([]),
    }]);
    assert!(matches!(
        validate_metadata_bundle(&invalid_mode, &limits),
        Err(MetadataValidationError::Malformed(message)) if message.contains("owner parameter mode")
    ));

    let owner = schema_v8_static_declaration("Container");
    let associated_declaration = telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef { owner, name: "State".into() };
    let mut wrong_environment = sample_bundle(8, false);
    wrong_environment.header.features.static_domains = true;
    wrong_environment.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::RecordRow,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::StaticDomain(StaticDomainRef::Associated {
                declaration: associated_declaration.clone(),
                owner_environment: Box::new([StaticArgumentRef::Term(TypeNodeId(0))]),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    wrong_environment.types = Box::new([TypeNodeEntry {
        kind: KindNodeId(0),
        form: TypeNode::Unit,
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    wrong_environment.static_domains = Box::new([StaticDomainDeclarationRecord {
        declaration: StableStaticDomainDeclarationRef::Associated(associated_declaration),
        owner_parameters: Box::new([StaticDomainParameterRecord {
            kind: KindNodeId(1),
            mode: GenericParameterModeRef::Single,
        }]),
        cases: Box::new([]),
    }]);
    assert!(matches!(
        validate_metadata_bundle(&wrong_environment, &limits),
        Err(MetadataValidationError::StaticDomainOwnerKindMismatch { .. })
    ));
}

#[test]
fn schema_v8_validates_static_data_case_membership_arity_and_payload_kind() {
    let limits = ValidationLimits::default();
    let (mut valid_shape, declaration) = schema_v8_value_data_bundle();
    assert!(validate_metadata_bundle(&valid_shape, &limits).is_ok());

    let mut missing_case = valid_shape.clone();
    missing_case.static_domains = Box::new([schema_v8_domain_record(&declaration, Box::new([]))]);
    assert!(matches!(
        validate_metadata_bundle(&missing_case, &limits),
        Err(MetadataValidationError::MissingStaticDomainCase { case, .. }) if case.as_ref() == "Value"
    ));

    valid_shape.types[1].form = TypeNode::StaticData(StaticDataRef {
        domain: StaticDomainRef::Nominal {
            declaration: declaration.clone(),
        },
        constructor: StaticConstructorRef {
            declaration: declaration.clone(),
            case_name: "Value".into(),
        },
        arguments: Box::new([]),
    });
    assert!(matches!(
        validate_metadata_bundle(&valid_shape, &limits),
        Err(MetadataValidationError::StaticDomainCaseArityMismatch { .. })
    ));

    let (mut wrong_kind, declaration) = schema_v8_value_data_bundle();
    wrong_kind.kinds = Box::new([
        wrong_kind.kinds[0].clone(),
        wrong_kind.kinds[1].clone(),
        KindNodeEntry {
            node: KindNode::StaticDomain(StaticDomainRef::ConstInt),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    let mut static_data = wrong_kind.types[1].clone();
    static_data.form = TypeNode::StaticData(StaticDataRef {
        domain: StaticDomainRef::Nominal {
            declaration: declaration.clone(),
        },
        constructor: StaticConstructorRef {
            declaration,
            case_name: "Value".into(),
        },
        arguments: Box::new([StaticArgumentRef::Term(TypeNodeId(1))]),
    });
    wrong_kind.types = Box::new([
        wrong_kind.types[0].clone(),
        TypeNodeEntry {
            kind: KindNodeId(2),
            form: TypeNode::ConstInt(telos_type_meta::StaticInt::from(7)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        static_data,
    ]);
    assert!(matches!(
        validate_metadata_bundle(&wrong_kind, &limits),
        Err(MetadataValidationError::StaticDomainCaseKindMismatch { .. })
    ));
}

#[test]
fn schema_v7_keeps_pre_catalog_static_domain_compatibility_floor() {
    let limits = ValidationLimits::default();
    let (v7, declaration) = schema_v8_nominal_domain_bundle(7);
    assert!(validate_metadata_bundle(&v7, &limits).is_ok());
    assert!(v7.static_domains.is_empty());
    assert_eq!(v7.kinds[1].node, KindNode::StaticDomain(StaticDomainRef::Nominal { declaration }));
}

#[test]
fn test_v1_fixture_decodes_and_validates_under_v2_decoder() {
    let fixture_str = include_str!("fixtures/schema-v1/basic.json");
    let limits = ValidationLimits::default();
    // The old wire format is still readable, but old nominal fingerprint
    // authority must never be admitted as the current semantic model.
    assert!(
        decode_metadata_json(fixture_str, &limits)
            .unwrap_err()
            .to_string()
            .contains("unsupported semantic model version")
    );
    let mut fixture: serde_json::Value = serde_json::from_str(fixture_str).unwrap();
    fixture["header"]["semantic_model_version"] = serde_json::json!(SEMANTIC_MODEL_VERSION);
    // This fixture contains only Unit and Record, whose wire representation
    // and fingerprint algorithm are unaffected by nominal qualification.
    let bundle = decode_metadata_json(&fixture.to_string(), &limits).expect("failed to decode v1 wire fixture with current semantic model");
    assert_eq!(bundle.header.schema_version, 1);
    assert_eq!(bundle.types.len(), 2);
    assert!(matches!(bundle.types[1].form, TypeNode::Record(_)));
}

#[test]
fn every_supported_metadata_schema_reaches_feature_validation() {
    let limits = ValidationLimits::default();
    for version in MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION..=TYPE_METADATA_SCHEMA_VERSION {
        let bundle = sample_bundle(version, false);
        validate_metadata_bundle(&bundle, &limits).unwrap_or_else(|error| panic!("supported schema {version} rejected its basic bundle: {error}"));
    }
}

#[test]
fn test_unsupported_schema_versions_rejected() {
    let limits = ValidationLimits::default();

    // Version 0
    let b0 = sample_bundle(0, false);
    let err0 = validate_metadata_bundle(&b0, &limits).unwrap_err();
    assert_eq!(
        err0,
        MetadataValidationError::UnsupportedSchemaVersion {
            found: 0,
            minimum: MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION,
            maximum: TYPE_METADATA_SCHEMA_VERSION,
        }
    );

    // The first unsupported future version.
    let b11 = sample_bundle(TYPE_METADATA_SCHEMA_VERSION + 1, false);
    let err11 = validate_metadata_bundle(&b11, &limits).unwrap_err();
    assert_eq!(
        err11,
        MetadataValidationError::UnsupportedSchemaVersion {
            found: TYPE_METADATA_SCHEMA_VERSION + 1,
            minimum: MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION,
            maximum: TYPE_METADATA_SCHEMA_VERSION,
        }
    );
}

#[test]
fn test_schema_v1_cannot_contain_record_row_constructs() {
    let limits = ValidationLimits::default();

    // v1 with record_rows feature bit = true -> error
    let b_feat = sample_bundle(1, true);
    assert!(validate_metadata_bundle(&b_feat, &limits).is_err());

    // v1 with KindNode::RecordRow -> error
    let mut b_kind = sample_bundle(1, false);
    b_kind.kinds = Box::new([KindNodeEntry {
        node: KindNode::RecordRow,
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    assert!(validate_metadata_bundle(&b_kind, &limits).is_err());
}

#[test]
fn schema_v5_static_domain_nodes_require_the_feature_and_matching_kinds() {
    let limits = ValidationLimits::default();

    let mut missing_feature = sample_bundle(5, false);
    missing_feature.kinds = Box::new([KindNodeEntry {
        node: KindNode::StaticDomain(StaticDomainRef::ConstInt),
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    missing_feature.types = Box::new([TypeNodeEntry {
        kind: KindNodeId(0),
        form: TypeNode::ConstInt(telos_type_meta::StaticInt::from(3)),
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    assert!(validate_metadata_bundle(&missing_feature, &limits).is_err());

    let mut wrong_kind = missing_feature.clone();
    wrong_kind.header.features.static_domains = true;
    wrong_kind.kinds = Box::new([KindNodeEntry {
        node: KindNode::Type,
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    assert!(validate_metadata_bundle(&wrong_kind, &limits).is_err());
}

#[test]
fn test_schema_v2_open_record_validation() {
    let limits = ValidationLimits::default();
    let mut b = sample_bundle(2, true);

    b.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::RecordRow,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    let decl_ref = StableDeclarationRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "test".into(),
                version: "0.1.0".into(),
            },
            path: Box::new(["mod".into()]),
        },
        path: Box::new(["MyType".into()]),
    };

    let param_ref = StableTypeParameterRef {
        owner: StableTypeParameterOwnerRef::Declaration(decl_ref.clone()),
        index: 0,
    };

    b.parameters = Box::new([TypeParameterRecord {
        id: param_ref.clone(),
        name: "R".into(),
        kind: KindNodeId(1), // RecordRow
        variance: VarianceRef::Invariant,
        mode: Default::default(),
        source: None,
    }]);

    // Valid open record
    b.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::OpenRecord(OpenRecordTypeRef {
                fields: Box::new([
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("a".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("b".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                ]),
                tail: param_ref.clone(),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    validate_metadata_bundle(&b, &limits).expect("v2 open record should validate");

    // Negative test: unsorted fields
    let mut b_unsorted = b.clone();
    b_unsorted.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::OpenRecord(OpenRecordTypeRef {
                fields: Box::new([
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("z".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("a".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                ]),
                tail: param_ref.clone(),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    assert!(matches!(
        validate_metadata_bundle(&b_unsorted, &limits).unwrap_err(),
        MetadataValidationError::RecordFieldOrderInvalid { .. }
    ));

    // Negative test: duplicate fields
    let mut b_dup = b.clone();
    b_dup.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::OpenRecord(OpenRecordTypeRef {
                fields: Box::new([
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("a".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("a".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                ]),
                tail: param_ref.clone(),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    assert!(matches!(
        validate_metadata_bundle(&b_dup, &limits).unwrap_err(),
        MetadataValidationError::RecordDuplicateField { .. }
    ));

    // Negative test: tail parameter is not kind RecordRow (point it to Type kind 0)
    let mut b_kind_mismatch = b.clone();
    b_kind_mismatch.parameters = Box::new([TypeParameterRecord {
        id: param_ref.clone(),
        name: "T".into(),
        kind: KindNodeId(0), // Type instead of RecordRow
        variance: VarianceRef::Invariant,
        mode: Default::default(),
        source: None,
    }]);
    assert!(matches!(
        validate_metadata_bundle(&b_kind_mismatch, &limits).unwrap_err(),
        MetadataValidationError::RecordTailKindMismatch { .. }
    ));

    // Negative test: missing record_rows feature
    let mut b_no_feat = b.clone();
    b_no_feat.header.features.record_rows = false;
    assert_eq!(
        validate_metadata_bundle(&b_no_feat, &limits).unwrap_err(),
        MetadataValidationError::RecordRowFeatureRequired
    );
}

#[test]
fn test_scoped_open_record_validation() {
    let limits = ValidationLimits::default();
    let mut b = sample_bundle(2, true);

    b.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::RecordRow,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    // Scoped lambda with row binder at depth 0, index 0
    b.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::OpenRecord(ScopedOpenRecordTypeRef {
                fields: Box::new([]),
                tail: ScopedRecordTailRef::Bound { depth: 0, index: 0 },
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Lambda {
                parameter_kinds: Box::new([KindNodeId(1)]), // RecordRow binder
                parameter_modes: None,
                body: ScopedTypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    validate_metadata_bundle(&b, &limits).expect("scoped open record with row binder should validate");
}

#[test]
fn schema_v3_validates_complete_and_concat_pack_nodes_and_rejects_them_in_v2() {
    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(3, false);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::TypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LabeledTypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::CompleteTypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(1),
            form: TypeNode::TypePack(Box::new([])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(2),
            form: TypeNode::LabeledTypePack(Box::new([])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(3),
            form: TypeNode::CompleteTypePack {
                positionals: TypeNodeId(1),
                labeled: TypeNodeId(2),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(1),
            form: TypeNode::TypePackConcat(Box::new([TypeNodeId(1)])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(2),
            form: TypeNode::LabeledTypePackConcat(Box::new([TypeNodeId(2)])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    validate_metadata_bundle(&bundle, &limits).expect("schema v3 C2 pack nodes should validate");

    let mut old_schema = bundle.clone();
    old_schema.header.schema_version = 2;
    assert!(validate_metadata_bundle(&old_schema, &limits).is_err());

    let mut current_schema = bundle.clone();
    current_schema.header.schema_version = TYPE_METADATA_SCHEMA_VERSION;
    current_schema.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Positional,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Labeled,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Complete,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    current_schema.types = Box::new([
        current_schema.types[0].clone(),
        current_schema.types[1].clone(),
        current_schema.types[2].clone(),
        current_schema.types[3].clone(),
        current_schema.types[4].clone(),
        current_schema.types[5].clone(),
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::PackFromPacks {
                positionals: TypeNodeId(4),
                labeled: TypeNodeId(5),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::TupleFromPacks {
                positionals: TypeNodeId(4),
                labeled: TypeNodeId(5),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::CallableFromPacks {
                positionals: TypeNodeId(4),
                labeled: TypeNodeId(5),
                return_type: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    validate_metadata_bundle(&current_schema, &limits).expect("current PackRepr lanes should validate canonical pack forms");

    let mut invalid_mode = sample_bundle(3, false);
    invalid_mode.parameters = Box::new([TypeParameterRecord {
        id: StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "test".into(),
                        version: "0.1.0".into(),
                    },
                    path: Box::new(["mod".into()]),
                },
                path: Box::new(["C".into()]),
            }),
            index: 0,
        },
        name: "P".into(),
        kind: KindNodeId(0),
        variance: VarianceRef::Invariant,
        mode: GenericParameterModeRef::PositionalPack,
        source: None,
    }]);
    assert!(validate_metadata_bundle(&invalid_mode, &limits).is_err());
}

#[test]
fn p3_schema_v4_scoped_pack_nodes_validate_and_reject_in_v3() {
    use telos_type_meta::scoped_type::{ScopedPackProjectionLaneRef, TypeLambdaRef};

    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(4, false);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::TypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LabeledTypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::CompleteTypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::TypeLambda(TypeLambdaRef {
                parameter_kinds: Box::new([KindNodeId(1)]),
                parameter_modes: Some(Box::new([GenericParameterModeRef::PositionalPack])),
                body: ScopedTypeNodeId(0),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::TypePack(Box::new([])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::LabeledTypePack(Box::new([])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(3),
            form: ScopedTypeNode::CompleteTypePack {
                positionals: ScopedTypeNodeId(0),
                labeled: ScopedTypeNodeId(1),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::TypePackConcat(Box::new([ScopedTypeNodeId(0)])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::LabeledTypePackConcat(Box::new([ScopedTypeNodeId(1)])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::TupleFromPacks {
                positionals: ScopedTypeNodeId(0),
                labeled: ScopedTypeNodeId(1),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::CallableFromPacks {
                positionals: ScopedTypeNodeId(0),
                labeled: ScopedTypeNodeId(1),
                return_type: ScopedTypeNodeId(5), // Unit
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::PackProjection {
                subject: ScopedTypeNodeId(2),
                lane: ScopedPackProjectionLaneRef::Positionals,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::PackProjection {
                subject: ScopedTypeNodeId(2),
                lane: ScopedPackProjectionLaneRef::Labeled,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(3),
            form: ScopedTypeNode::PackProjection {
                subject: ScopedTypeNodeId(2),
                lane: ScopedPackProjectionLaneRef::Complete,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::PackFromPacks {
                positionals: ScopedTypeNodeId(3),
                labeled: ScopedTypeNodeId(4),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Lambda {
                parameter_kinds: Box::new([KindNodeId(1)]),
                parameter_modes: Some(Box::new([GenericParameterModeRef::PositionalPack])),
                body: ScopedTypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    validate_metadata_bundle(&bundle, &limits).expect("schema v4 scoped pack bundle should validate");

    // V3 rejects scoped pack forms or explicit lambda modes
    let mut v3_bundle = bundle.clone();
    v3_bundle.header.schema_version = 3;
    assert!(validate_metadata_bundle(&v3_bundle, &limits).is_err());

    let mut current_schema = bundle.clone();
    current_schema.header.schema_version = TYPE_METADATA_SCHEMA_VERSION;
    current_schema.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Positional,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Labeled,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Complete,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    validate_metadata_bundle(&current_schema, &limits).expect("current PackRepr lanes should validate scoped pack forms");

    let mut wrong_projection_lane = current_schema.clone();
    wrong_projection_lane.scoped_types[7].kind = KindNodeId(2);
    assert!(validate_metadata_bundle(&wrong_projection_lane, &limits).is_err());
}

#[test]
fn p3_schema_v4_rejects_malformed_lambda_modes() {
    use telos_type_meta::scoped_type::TypeLambdaRef;

    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(4, false);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::TypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    // Missing parameter_modes in v4
    bundle.types = Box::new([TypeNodeEntry {
        kind: KindNodeId(0),
        form: TypeNode::TypeLambda(TypeLambdaRef {
            parameter_kinds: Box::new([KindNodeId(1)]),
            parameter_modes: None,
            body: ScopedTypeNodeId(0),
        }),
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    bundle.scoped_types = Box::new([ScopedTypeNodeEntry {
        kind: KindNodeId(0),
        form: ScopedTypeNode::Bound { depth: 0, index: 0 },
        structural_fingerprint: Fingerprint128::ZERO,
    }]);
    assert!(validate_metadata_bundle(&bundle, &limits).is_err());

    // Mismatched length
    bundle.types[0].form = TypeNode::TypeLambda(TypeLambdaRef {
        parameter_kinds: Box::new([KindNodeId(1)]),
        parameter_modes: Some(Box::new([])),
        body: ScopedTypeNodeId(0),
    });
    assert!(validate_metadata_bundle(&bundle, &limits).is_err());

    // Mismatched mode to kind (PositionalPack mode with Type kind)
    bundle.types[0].form = TypeNode::TypeLambda(TypeLambdaRef {
        parameter_kinds: Box::new([KindNodeId(0)]),
        parameter_modes: Some(Box::new([GenericParameterModeRef::PositionalPack])),
        body: ScopedTypeNodeId(0),
    });
    assert!(validate_metadata_bundle(&bundle, &limits).is_err());
}

#[test]
fn schema_v10_structural_presence_and_remainders_roundtrip_and_validate() {
    use telos_type_meta::scoped_type::{
        ScopedAnonymousRecordRemainderRef, ScopedAnonymousRecordTypeRef, ScopedAnonymousTupleRemainderRef, ScopedOpenTupleTypeRef, ScopedTupleElementRef,
    };
    use telos_type_meta::type_node::{AnonymousRecordRemainderRef, AnonymousRecordTypeRef, AnonymousTupleRemainderRef, OpenTupleTypeRef, TupleElementRef};

    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(10, true);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::RecordRow,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::OpenTuple(OpenTupleTypeRef {
                elements: Box::new([
                    TupleElementRef {
                        label: None,
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    TupleElementRef {
                        label: Some("opt".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                ]),
                positional_remainder: AnonymousTupleRemainderRef::Unconstrained,
                labeled_remainder: AnonymousTupleRemainderRef::Typed(TypeNodeId(0)),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
                fields: Box::new([
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("a".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    RecordFieldRef {
                        key: FieldKeyRef::Symbol("b".into()),
                        ty: TypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Optional,
                    },
                ]),
                remainder: AnonymousRecordRemainderRef::Typed(TypeNodeId(0)),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Free(TypeNodeId(0)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::OpenTuple(ScopedOpenTupleTypeRef {
                elements: Box::new([
                    ScopedTupleElementRef {
                        label: None,
                        ty: ScopedTypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    ScopedTupleElementRef {
                        label: Some("opt".into()),
                        ty: ScopedTypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                ]),
                positional_remainder: ScopedAnonymousTupleRemainderRef::Unconstrained,
                labeled_remainder: ScopedAnonymousTupleRemainderRef::Typed(ScopedTypeNodeId(0)),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::AnonymousRecord(ScopedAnonymousRecordTypeRef {
                fields: Box::new([
                    ScopedRecordFieldRef {
                        key: FieldKeyRef::Symbol("a".into()),
                        ty: ScopedTypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Required,
                    },
                    ScopedRecordFieldRef {
                        key: FieldKeyRef::Symbol("b".into()),
                        ty: ScopedTypeNodeId(0),
                        presence: StructuralMemberPresenceRef::Optional,
                    },
                ]),
                remainder: ScopedAnonymousRecordRemainderRef::Typed(ScopedTypeNodeId(0)),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    validate_metadata_bundle(&bundle, &limits).expect("schema v10 bundle should validate");

    let encoded = encode_metadata_json(&bundle).expect("encode should succeed");
    let decoded = decode_metadata_json(&encoded, &limits).expect("decode should succeed");
    validate_metadata_bundle(&decoded, &limits).expect("decoded bundle should validate");
    assert_eq!(bundle, decoded);

    // Schema v9 rejects v10 structural nodes
    let mut v9_bundle = bundle.clone();
    v9_bundle.header.schema_version = 9;
    assert!(validate_metadata_bundle(&v9_bundle, &limits).is_err());
}

#[test]
fn pack_metadata_roundtrip() {
    use telos_type_meta::encode::{decode_metadata_json, encode_metadata_json};
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId};
    use telos_type_meta::scoped_type::{
        ScopedAnonymousTupleRemainderRef, ScopedPackTypeRef, ScopedTupleElementRef, ScopedTypeNode, ScopedTypeNodeEntry, ScopedTypeNodeId,
    };
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef, PackTypeRef, TupleElementRef, TypeNode, TypeNodeEntry, TypeNodeId};
    use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(10, true);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::TypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LabeledTypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(1),
            form: TypeNode::TypePack(Box::new([TypeNodeId(0)])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(2),
            form: TypeNode::LabeledTypePack(Box::new([])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Pack(PackTypeRef {
                elements: Box::new([TupleElementRef {
                    label: None,
                    ty: TypeNodeId(0),
                    presence: Default::default(),
                }]),
                positional_remainder: AnonymousTupleRemainderRef::None,
                labeled_remainder: AnonymousTupleRemainderRef::None,
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::PackFromPacks {
                positionals: TypeNodeId(1),
                labeled: TypeNodeId(2),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    bundle.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Free(TypeNodeId(0)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::Free(TypeNodeId(1)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(2),
            form: ScopedTypeNode::Free(TypeNodeId(2)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Pack(ScopedPackTypeRef {
                elements: Box::new([ScopedTupleElementRef {
                    label: None,
                    ty: ScopedTypeNodeId(0),
                    presence: Default::default(),
                }]),
                positional_remainder: ScopedAnonymousTupleRemainderRef::None,
                labeled_remainder: ScopedAnonymousTupleRemainderRef::None,
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::PackFromPacks {
                positionals: ScopedTypeNodeId(1),
                labeled: ScopedTypeNodeId(2),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    validate_metadata_bundle(&bundle, &limits).expect("Pack metadata should validate");
    let encoded = encode_metadata_json(&bundle).expect("encode should succeed");
    let decoded = decode_metadata_json(&encoded, &limits).expect("decode should succeed");
    validate_metadata_bundle(&decoded, &limits).expect("decoded pack bundle should validate");
    assert_eq!(bundle, decoded);
}

#[test]
fn schema_v13_field_keys_and_static_values_roundtrip_and_validate() {
    use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, compute_static_value_fingerprint};

    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(13, true);
    bundle.header.features.static_values = true;

    // v13 all four Record keys: Symbol, String, Int, Bool
    let sym_key = FieldKeyRef::Symbol("a".into());
    let str_key = FieldKeyRef::String("b".into());
    let int_key = FieldKeyRef::Int(telos_type_meta::scalar::StaticInt::Small(42));
    let bool_key = FieldKeyRef::Bool(true);

    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Record(Box::new([
                RecordFieldRef {
                    key: sym_key.clone(),
                    ty: TypeNodeId(0),
                    presence: StructuralMemberPresenceRef::Required,
                },
                RecordFieldRef {
                    key: str_key.clone(),
                    ty: TypeNodeId(0),
                    presence: StructuralMemberPresenceRef::Required,
                },
                RecordFieldRef {
                    key: int_key.clone(),
                    ty: TypeNodeId(0),
                    presence: StructuralMemberPresenceRef::Required,
                },
                RecordFieldRef {
                    key: bool_key.clone(),
                    ty: TypeNodeId(0),
                    presence: StructuralMemberPresenceRef::Required,
                },
            ])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    // Static value node
    let unit_node = StaticValueNode::Unit;
    let unit_fp = compute_static_value_fingerprint(&unit_node, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);
    let int_node = StaticValueNode::Int(telos_type_meta::scalar::StaticInt::Small(42));
    let int_fp = compute_static_value_fingerprint(&int_node, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);

    bundle.static_values = Box::new([
        StaticValueNodeEntry {
            node: unit_node,
            structural_fingerprint: unit_fp,
        },
        StaticValueNodeEntry {
            node: int_node,
            structural_fingerprint: int_fp,
        },
    ]);

    validate_metadata_bundle(&bundle, &limits).expect("v13 bundle should validate");
    let encoded = encode_metadata_json(&bundle).expect("encode v13 bundle");
    let decoded = decode_metadata_json(&encoded, &limits).expect("decode v13 bundle");
    validate_metadata_bundle(&decoded, &limits).expect("decoded v13 bundle should validate");
    assert_eq!(bundle, decoded);

    // Negative test: invalid unsorted keys
    let mut unsorted = bundle.clone();
    let TypeNode::Record(ref mut fields) = unsorted.types[1].form else {
        unreachable!()
    };
    fields.swap(0, 1); // str before sym violates Symbol < String order
    assert!(matches!(
        validate_metadata_bundle(&unsorted, &limits),
        Err(MetadataValidationError::RecordFieldOrderInvalid { .. })
    ));

    // Negative test: duplicate keys
    let mut duplicate = bundle.clone();
    let TypeNode::Record(ref mut fields) = duplicate.types[1].form else {
        unreachable!()
    };
    fields[1].key = sym_key; // two sym_key fields
    assert!(matches!(
        validate_metadata_bundle(&duplicate, &limits),
        Err(MetadataValidationError::RecordDuplicateField { .. })
    ));

    // Negative test: future schema rejected
    let mut future = bundle.clone();
    future.header.schema_version = TYPE_METADATA_SCHEMA_VERSION + 1;
    assert!(matches!(
        validate_metadata_bundle(&future, &limits),
        Err(MetadataValidationError::UnsupportedSchemaVersion { found, .. }) if found == TYPE_METADATA_SCHEMA_VERSION + 1
    ));
}

#[test]
fn legacy_nominal_fingerprint_semantic_model_is_rejected() {
    let mut bundle = sample_bundle(TYPE_METADATA_SCHEMA_VERSION, false);
    bundle.header.semantic_model_version = 1;
    let error = validate_metadata_bundle(&bundle, &ValidationLimits::default()).unwrap_err();
    assert!(error.to_string().contains("unsupported semantic model version"));
}

#[test]
fn schema_v12_legacy_record_field_names_decode_as_symbol_keys() {
    let limits = ValidationLimits::default();
    let legacy_json = serde_json::json!({
        "header": {
            "schema_version": 12,
            // Wire-format compatibility is independent of fingerprint semantics.
            "semantic_model_version": SEMANTIC_MODEL_VERSION,
            "producer": "test",
            "producer_version": "0.1.0",
            "native_surface_schema_version": 2,
            "profile": "RuntimePublic",
            "features": {
                "type_lambdas": false,
                "record_rows": false,
                "runtime_type_constants": false,
                "source_occurrences": false,
                "advanced_sections": []
            },
            "identity_scheme": "V1Standard",
            "source_fingerprint": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            "interface_fingerprint": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        },
        "kinds": [{
            "node": "Type",
            "structural_fingerprint": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        }],
        "types": [
            {
                "kind": 0,
                "form": "Unit",
                "structural_fingerprint": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            },
            {
                "kind": 0,
                "form": {
                    "Record": [
                        {
                            "name": "legacy_field",
                            "ty": 0,
                            "presence": "Required"
                        }
                    ]
                },
                "structural_fingerprint": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            }
        ],
        "scoped_types": [],
        "parameters": [],
        "generic_signatures": [],
        "declarations": [],
        "aliases": [],
        "callables": [],
        "fields": [],
        "module_roots": [],
        "runtime_roots": [],
        "occurrences": [],
        "extensions": []
    });

    let decoded = decode_metadata_json(&legacy_json.to_string(), &limits).expect("v12 legacy JSON should decode");
    let TypeNode::Record(ref fields) = decoded.types[1].form else {
        unreachable!()
    };
    assert_eq!(fields[0].key, FieldKeyRef::Symbol("legacy_field".into()));
    assert_eq!(fields[0].ty, TypeNodeId(0));
    assert!(decoded.static_values.is_empty(), "older bundle should default static_values empty");
    assert!(decoded.static_constants.is_empty(), "older bundle should default static_constants empty");
}

#[test]
fn test_static_value_validation_attacks() {
    use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, StaticValueNodeId, compute_static_value_fingerprint};

    let limits = ValidationLimits {
        max_static_values: 3,
        max_static_constants: 1,
        ..ValidationLimits::default()
    };
    let mut bundle = sample_bundle(13, true);
    bundle.header.features.static_values = true;
    bundle.header.features.static_constants = true;

    // 1. Child out of range (node 0 references node 99)
    let bad_child = StaticValueNode::Tuple(Box::new([StaticValueNodeId(99)]));
    let fp = compute_static_value_fingerprint(&bad_child, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);
    bundle.static_values = Box::new([StaticValueNodeEntry {
        node: bad_child,
        structural_fingerprint: fp,
    }]);
    assert!(matches!(
        validate_metadata_bundle(&bundle, &limits),
        Err(MetadataValidationError::TopologicalOrderViolation { index: 0, target: 99 })
    ));

    // 2. Limit exceeded: too many static values
    let unit_node = StaticValueNode::Unit;
    let unit_fp = compute_static_value_fingerprint(&unit_node, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);
    bundle.static_values = Box::new([
        StaticValueNodeEntry {
            node: unit_node.clone(),
            structural_fingerprint: unit_fp,
        },
        StaticValueNodeEntry {
            node: unit_node.clone(),
            structural_fingerprint: unit_fp,
        },
        StaticValueNodeEntry {
            node: unit_node.clone(),
            structural_fingerprint: unit_fp,
        },
        StaticValueNodeEntry {
            node: unit_node.clone(),
            structural_fingerprint: unit_fp,
        },
    ]);
    assert!(matches!(
        validate_metadata_bundle(&bundle, &limits),
        Err(MetadataValidationError::Malformed(msg)) if msg.contains("exceeds limit")
    ));

    // 3. Static constant value index out of range
    bundle.static_values = Box::new([StaticValueNodeEntry {
        node: unit_node,
        structural_fingerprint: unit_fp,
    }]);
    let const_id = telos_type_meta::identity::StableStaticConstantRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: Box::new([]),
        },
        name: "C".into(),
    };
    bundle.static_constants = Box::new([telos_type_meta::static_value::StaticConstantRecord {
        id: const_id.clone(),
        domain: telos_type_meta::static_value::StaticValueDomainRef::Kind(KindNodeId(0)),
        value: StaticValueNodeId(50), // out of range!
        value_fingerprint: unit_fp,
        dependency_fingerprint: Fingerprint128::ZERO,
    }]);
    assert!(matches!(
        validate_metadata_bundle(&bundle, &ValidationLimits::default()),
        Err(MetadataValidationError::Malformed(msg)) if msg.contains("out of bounds")
    ));

    // 4. Static constant value fingerprint mismatch
    bundle.static_constants[0].value = StaticValueNodeId(0);
    bundle.static_constants[0].value_fingerprint = Fingerprint128::from_u128(999);
    assert!(matches!(
        validate_metadata_bundle(&bundle, &ValidationLimits::default()),
        Err(MetadataValidationError::Malformed(msg)) if msg.contains("fingerprint mismatch")
    ));
}

#[test]
fn schema_v15_kinds_and_type_forms_roundtrip_and_validate() {
    use telos_type_meta::kind::{BinderModeRef, KindNode, KindNodeEntry, KindNodeId, PackLaneRef, ParameterNode};
    use telos_type_meta::type_node::{TypeNode, TypeNodeEntry, TypeNodeId};

    let limits = ValidationLimits::default();
    let mut bundle = sample_bundle(15, false);

    // Kinds:
    // 0: Type
    // 1: Row { field: TypeNodeId(0) }
    // 2: PackRepr { lane: Positional, element: TypeNodeId(0) }
    // 3: Bound { level: 0 }
    // 4: Arrow { parameters: [Single Type], result: Type }
    bundle.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::TypeForm(KindNodeId(0)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::TypeForm(KindNodeId(2)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::Row { field: TypeNodeId(0) },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Positional,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::Bound { level: 0 },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::Arrow {
                parameters: Box::new([ParameterNode {
                    mode: BinderModeRef::Single,
                    element: TypeNodeId(0),
                }]),
                result: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);

    assert!(validate_metadata_bundle(&bundle, &limits).is_ok());

    // Validation rejects PackRepr inside arrow parameter
    let mut bad_bundle = bundle.clone();
    bad_bundle.types[1].form = TypeNode::TypeForm(KindNodeId(1));
    bad_bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::PackRepr {
                lane: PackLaneRef::Positional,
                element: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::Arrow {
                parameters: Box::new([ParameterNode {
                    mode: BinderModeRef::Single,
                    element: TypeNodeId(1), // TypeForm of PackRepr (KindNodeId(1))
                }]),
                result: TypeNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    let err = validate_metadata_bundle(&bad_bundle, &limits).unwrap_err();
    assert!(matches!(
        err,
        MetadataValidationError::Malformed(msg) if msg.contains("PackRepr is not allowed inside an arrow parameter")
    ));
}

#[test]
fn schema_v18_callable_contracts_round_trip_and_older_bundles_cannot_claim_them() {
    use telos_type_meta::declaration::{
        CallableParameterRecord, CallableParameterRoleRef, CallableSemanticRecord, PublishedTypeAuthority, PublishedTypeSlot, RestContractRef, RestModeRef,
        StaticCallContractRef,
    };
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide};

    let module = StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        },
        path: Box::new([]),
    };
    let callable = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module,
            path: Box::new(["Shape".into()]),
        }),
        side: StableDispatchSide::Instance,
        selector: "scale(_)".into(),
    };
    let known = || PublishedTypeSlot::Known {
        form: TypeNodeId(0),
        authority: PublishedTypeAuthority::DeclaredAnnotation,
    };
    let record = |rest: RestModeRef, contract: Option<StaticCallContractRef>, declared: Option<PublishedTypeSlot>| CallableSemanticRecord {
        callable: callable.clone(),
        generic_signature: None,
        parameters: Box::new([CallableParameterRecord {
            index: 0,
            local_name: "factor".into(),
            external_label: None,
            rest,
            role: rest.requires_schema_18().then(|| CallableParameterRoleRef::Rest {
                mode: rest,
                contract: RestContractRef::Element(known()),
            }),
            ty: known(),
            source: None,
        }]),
        return_type: known(),
        declared_return_type: declared,
        static_call_contract: contract,
        is_final: contract.map(|_| true),
        is_intrinsic: contract.map(|_| false),
        source: None,
    };

    for rest in [RestModeRef::Positional, RestModeRef::Labeled, RestModeRef::Complete] {
        let mut bundle = sample_bundle(TYPE_METADATA_SCHEMA_VERSION, false);
        bundle.callables = Box::new([record(rest, Some(StaticCallContractRef::DeclaredConst), Some(known()))]);
        let json = encode_metadata_json(&bundle).unwrap();
        assert_eq!(
            decode_metadata_json(&json, &ValidationLimits::default()).unwrap(),
            bundle,
            "{rest:?} round-trips at the current schema"
        );

        let mut older = serde_json::to_value(&bundle).unwrap();
        older["header"]["schema_version"] = serde_json::json!(17);
        assert!(
            decode_metadata_json(&serde_json::to_string(&older).unwrap(), &ValidationLimits::default()).is_err(),
            "{rest:?} cannot appear in a schema 17 bundle"
        );
    }

    // A legacy bundle carries none of the new fields; they decode as unavailable.
    let mut legacy = sample_bundle(17, false);
    legacy.callables = Box::new([record(RestModeRef::Anonymous, None, None)]);
    let mut value = serde_json::to_value(&legacy).unwrap();
    value["callables"][0].as_object_mut().unwrap().remove("declared_return_type");
    value["callables"][0].as_object_mut().unwrap().remove("static_call_contract");
    value["callables"][0].as_object_mut().unwrap().remove("is_final");
    value["callables"][0].as_object_mut().unwrap().remove("is_intrinsic");
    value["callables"][0]["parameters"][0].as_object_mut().unwrap().remove("role");
    let decoded = decode_metadata_json(&serde_json::to_string(&value).unwrap(), &ValidationLimits::default()).unwrap();
    assert_eq!(decoded.callables[0].declared_return_type, None);
    assert_eq!(decoded.callables[0].static_call_contract, None);
    assert_eq!(decoded.callables[0].is_final, None);
    assert_eq!(decoded.callables[0].is_intrinsic, None);
    assert_eq!(decoded.callables[0].parameters[0].role, None);

    // A pre-18 bundle must not claim a static-call contract or declared return.
    let mut claimed = sample_bundle(17, false);
    claimed.callables = Box::new([record(RestModeRef::None, Some(StaticCallContractRef::RuntimeOrdinary), None)]);
    assert!(decode_metadata_json(&encode_metadata_json(&claimed).unwrap(), &ValidationLimits::default()).is_err());
}

#[test]
fn canonical_callable_rest_mode_schema_23_is_exact_and_legacy_is_not_authority() {
    use telos_type_meta::declaration::RestModeRef as R;
    use telos_type_meta::type_node::{CallableParamRef, CallableTypeRef};
    let limits = ValidationLimits::default();
    let make = |version, rest, rest_mode| {
        let mut bundle = sample_bundle(version, false);
        let mut types = bundle.types.into_vec();
        types.push(TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Callable(CallableTypeRef {
                parameters: Box::new([CallableParamRef {
                    label: None,
                    ty: TypeNodeId(0),
                    rest,
                    rest_mode,
                    rest_value: None,
                }]),
                return_type: TypeNodeId(0),
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        });
        bundle.types = types.into_boxed_slice();
        bundle
    };
    for mode in [R::Positional, R::Labeled, R::Complete] {
        let bundle = make(23, true, Some(mode));
        let encoded = encode_metadata_json(&bundle).unwrap();
        let decoded = decode_metadata_json(&encoded, &limits).unwrap();
        let mut budget = telos_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
        let budgeted = telos_type_meta::encode::decode_metadata_json_with_allocation_budget(&encoded, &limits, None, &mut budget).unwrap();
        assert_eq!(decoded, budgeted);
        let TypeNode::Callable(callable) = &decoded.types[1].form else {
            panic!("expected callable");
        };
        assert_eq!(callable.parameters[0].exact_rest_mode(), Some(mode));
        assert!(validate_metadata_bundle(&make(22, true, Some(mode)), &limits).is_err());
        assert!(validate_metadata_bundle(&make(23, false, Some(mode)), &limits).is_err());
    }
    assert!(validate_metadata_bundle(&make(23, true, None), &limits).is_err());
    for invalid in [R::None, R::Anonymous, R::Named] {
        assert!(validate_metadata_bundle(&make(23, true, Some(invalid)), &limits).is_err());
    }
    let legacy = make(22, true, None);
    let legacy_json = encode_metadata_json(&legacy).unwrap();
    let legacy = decode_metadata_json(&legacy_json, &limits).unwrap();
    let TypeNode::Callable(callable) = &legacy.types[1].form else {
        panic!("expected callable");
    };
    assert_eq!(callable.parameters[0].exact_rest_mode(), None);
    assert!(validate_metadata_bundle(&make(23, false, None), &limits).is_ok());
}

#[test]
fn tuple_metadata_rejects_malformed_base_and_scoped_topology() {
    use telos_type_meta::scoped_type::{ScopedAnonymousTupleRemainderRef as SR, ScopedOpenTupleTypeRef, ScopedTupleElementRef};
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef as R, OpenTupleTypeRef, TupleElementRef};
    let limits = ValidationLimits::default();
    let mut base = sample_bundle(10, true);
    base.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::TypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    base.types = Box::new([
        TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Unit,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        TypeNodeEntry {
            kind: KindNodeId(1),
            form: TypeNode::TypePack(Box::new([])),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    base.scoped_types = Box::new([
        ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form: ScopedTypeNode::Free(TypeNodeId(0)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
        ScopedTypeNodeEntry {
            kind: KindNodeId(1),
            form: ScopedTypeNode::Free(TypeNodeId(1)),
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    let cases = [
        ("valid order", vec![(None, 0, false), (Some("z"), 0, false), (Some("a"), 0, false)], 0, true),
        ("duplicate", vec![(Some("x"), 0, false), (Some("x"), 0, false)], 0, false),
        ("late positional", vec![(Some("x"), 0, false), (None, 0, false)], 0, false),
        ("wrong child kind", vec![(None, 1, false)], 0, false),
        ("wrong owner kind", vec![(None, 0, false)], 1, false),
        ("optional", vec![(Some("x"), 0, true)], 0, false),
        ("forward child", vec![(None, 2, false)], 0, false),
    ];
    let presence = |optional| {
        if optional {
            StructuralMemberPresenceRef::Optional
        } else {
            StructuralMemberPresenceRef::Required
        }
    };
    for (name, entries, owner_kind, expected) in cases {
        for open in [false, true] {
            let elements = entries
                .iter()
                .map(|&(label, child, optional)| TupleElementRef {
                    label: label.map(Into::into),
                    ty: TypeNodeId(child),
                    presence: presence(optional),
                })
                .collect::<Box<[_]>>();
            let mut bundle = base.clone();
            let mut types = bundle.types.into_vec();
            types.push(TypeNodeEntry {
                kind: KindNodeId(owner_kind),
                form: if open {
                    TypeNode::OpenTuple(OpenTupleTypeRef {
                        elements,
                        positional_remainder: R::Unconstrained,
                        labeled_remainder: R::None,
                    })
                } else {
                    TypeNode::Tuple(elements)
                },
                structural_fingerprint: Fingerprint128::ZERO,
            });
            bundle.types = types.into_boxed_slice();
            assert_eq!(validate_metadata_bundle(&bundle, &limits).is_ok(), expected, "base {name}, open={open}");

            let elements = entries
                .iter()
                .map(|&(label, child, optional)| ScopedTupleElementRef {
                    label: label.map(Into::into),
                    ty: ScopedTypeNodeId(child),
                    presence: presence(optional),
                })
                .collect::<Box<[_]>>();
            let mut bundle = base.clone();
            let mut scoped = bundle.scoped_types.into_vec();
            scoped.push(ScopedTypeNodeEntry {
                kind: KindNodeId(owner_kind),
                form: if open {
                    ScopedTypeNode::OpenTuple(ScopedOpenTupleTypeRef {
                        elements,
                        positional_remainder: SR::Unconstrained,
                        labeled_remainder: SR::None,
                    })
                } else {
                    ScopedTypeNode::Tuple(elements)
                },
                structural_fingerprint: Fingerprint128::ZERO,
            });
            bundle.scoped_types = scoped.into_boxed_slice();
            assert_eq!(validate_metadata_bundle(&bundle, &limits).is_ok(), expected, "scoped {name}, open={open}");
        }
    }
}

#[test]
fn tuple_metadata_rejects_noncanonical_base_identity() {
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef as R, OpenTupleTypeRef, TupleElementRef};
    let limits = ValidationLimits::default();
    let mut base = sample_bundle(10, true);
    let entry = |form| TypeNodeEntry {
        kind: KindNodeId(0),
        form,
        structural_fingerprint: Fingerprint128::ZERO,
    };
    let required = TupleElementRef {
        label: None,
        ty: TypeNodeId(1),
        presence: StructuralMemberPresenceRef::Required,
    };
    for shape in [
        TypeNode::Tuple(Box::new([])),
        TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([required.clone()]),
            positional_remainder: R::None,
            labeled_remainder: R::None,
        }),
        TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([]),
            positional_remainder: R::Typed(TypeNodeId(1)),
            labeled_remainder: R::Unconstrained,
        }),
        TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([]),
            positional_remainder: R::Unconstrained,
            labeled_remainder: R::Typed(TypeNodeId(1)),
        }),
    ] {
        base.types = Box::new([entry(TypeNode::Unit), entry(TypeNode::Never), entry(shape)]);
        assert!(validate_metadata_bundle(&base, &limits).unwrap_err().to_string().contains("noncanonical"));
    }
    base.types = Box::new([entry(TypeNode::Unit), entry(TypeNode::Never), entry(TypeNode::Tuple(Box::new([required])))]);
    validate_metadata_bundle(&base, &limits).expect("required Never is a valid shape");
}

#[test]
fn tuple_metadata_authenticates_lexical_binder_kinds() {
    use telos_type_meta::scoped_type::{ScopedAnonymousTupleRemainderRef as R, ScopedOpenTupleTypeRef, TypeLambdaRef};
    let mut bundle = sample_bundle(10, true);
    bundle.kinds = Box::new([
        KindNodeEntry {
            node: KindNode::Type,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::TypePack,
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(0)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
        KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(1)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        },
    ]);
    let entry = |kind, form| ScopedTypeNodeEntry {
        kind: KindNodeId(kind),
        form,
        structural_fingerprint: Fingerprint128::ZERO,
    };
    bundle.scoped_types = Box::new([
        entry(0, ScopedTypeNode::Bound { depth: 0, index: 0 }),
        entry(
            0,
            ScopedTypeNode::OpenTuple(ScopedOpenTupleTypeRef {
                elements: Box::new([]),
                positional_remainder: R::Typed(ScopedTypeNodeId(0)),
                labeled_remainder: R::None,
            }),
        ),
    ]);
    let lambda = |kind, parameter| TypeNodeEntry {
        kind: KindNodeId(kind),
        form: TypeNode::TypeLambda(TypeLambdaRef {
            parameter_kinds: Box::new([KindNodeId(parameter)]),
            parameter_modes: None,
            body: ScopedTypeNodeId(1),
        }),
        structural_fingerprint: Fingerprint128::ZERO,
    };
    bundle.types = Box::new([lambda(2, 0)]);
    validate_metadata_bundle(&bundle, &ValidationLimits::default()).unwrap();
    bundle.types = Box::new([lambda(2, 0), lambda(3, 1)]);
    assert!(
        validate_metadata_bundle(&bundle, &ValidationLimits::default())
            .unwrap_err()
            .to_string()
            .contains("lexical binder")
    );
    bundle.types = Box::new([lambda(2, 0)]);
    bundle.scoped_types[0].form = ScopedTypeNode::Bound { depth: 1, index: 0 };
    assert!(validate_metadata_bundle(&bundle, &ValidationLimits::default()).is_err());
    bundle.scoped_types[0].form = ScopedTypeNode::Bound { depth: 0, index: 1 };
    assert!(validate_metadata_bundle(&bundle, &ValidationLimits::default()).is_err());
}

#[test]
fn schema_v29_static_range_roundtrip_and_hostile_controls() {
    use telos_type_meta::allocation::AllocationBudget;
    use telos_type_meta::encode::decode_metadata_json_with_allocation_budget;
    use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
    use telos_type_meta::scalar::StaticInt;
    use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, compute_static_value_fingerprint};

    let huge = "184467440737095516160000".parse::<StaticInt>().unwrap();
    let range = StaticRange::try_new(Some(StaticRangeBound::Int(huge)), Some(StaticRangeBound::FloatBits(0.5f64.to_bits())), true).unwrap();
    let node = StaticValueNode::Range(Box::new(range));
    let fp = compute_static_value_fingerprint(&node, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);

    let mut bundle = sample_bundle(TYPE_METADATA_SCHEMA_VERSION, false);
    bundle.header.features.static_values = true;
    bundle.static_values = Box::new([StaticValueNodeEntry {
        node,
        structural_fingerprint: fp,
    }]);

    let json = encode_metadata_json(&bundle).unwrap();
    let decoded = decode_metadata_json(&json, &ValidationLimits::default()).unwrap();
    assert_eq!(decoded, bundle);

    let mut budget = AllocationBudget::new(1024 * 1024);
    let budgeted = decode_metadata_json_with_allocation_budget(&json, &ValidationLimits::default(), None, &mut budget).unwrap();
    assert_eq!(budgeted, bundle);

    // Schema 28 must reject StaticValueNode::Range.
    let mut older = serde_json::to_value(&bundle).unwrap();
    older["header"]["schema_version"] = serde_json::json!(28);
    let older_json = serde_json::to_string(&older).unwrap();
    assert!(decode_metadata_json(&older_json, &ValidationLimits::default()).is_err());

    // Inclusive without upper bound must fail both serde and budgeted decode.
    let mut bad = serde_json::to_value(&bundle).unwrap();
    bad["static_values"][0]["node"]["Range"]["upper"] = serde_json::Value::Null;
    let bad_json = serde_json::to_string(&bad).unwrap();
    assert!(decode_metadata_json(&bad_json, &ValidationLimits::default()).is_err());
    let mut bad_budget = AllocationBudget::new(1024 * 1024);
    assert!(decode_metadata_json_with_allocation_budget(&bad_json, &ValidationLimits::default(), None, &mut bad_budget).is_err());

    // Ordinary product metadata may contain a Range, but an exact type
    // cannot indirectly admit that unsupported runtime test domain.
    use telos_type_meta::static_value::StaticValueNodeId;
    let mut nested = bundle.clone();
    let tuple = StaticValueNode::LabeledTuple {
        positionals: Box::new([]),
        labeled: Box::new([("bound".into(), StaticValueNodeId(0))]),
    };
    let tuple_fp = compute_static_value_fingerprint(&tuple, |_| fp, |_| Fingerprint128::ZERO);
    let mut entries = nested.static_values.into_vec();
    entries.push(StaticValueNodeEntry {
        node: tuple,
        structural_fingerprint: tuple_fp,
    });
    nested.static_values = entries.into_boxed_slice();
    validate_metadata_bundle(&nested, &ValidationLimits::default()).unwrap();
    for value in [StaticValueNodeId(0), StaticValueNodeId(1)] {
        let mut hostile = nested.clone();
        let mut types = hostile.types.into_vec();
        types.push(TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Exact(value),
            structural_fingerprint: Fingerprint128::ZERO,
        });
        hostile.types = types.into_boxed_slice();
        let error = validate_metadata_bundle(&hostile, &ValidationLimits::default()).unwrap_err();
        assert!(error.to_string().contains("not admitted as exact types or generic value arguments"), "{error}");
    }
    // Associated static-domain owner environments are also generic value
    // argument sites, even if the domain is only present in the kind graph.
    let mut associated = nested.clone();
    let declaration = telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
        owner: schema_v8_static_declaration("Container"),
        name: "State".into(),
    };
    associated.header.features.static_domains = true;
    associated.static_domains = Box::new([StaticDomainDeclarationRecord {
        declaration: StableStaticDomainDeclarationRef::Associated(declaration.clone()),
        owner_parameters: Box::new([StaticDomainParameterRecord {
            kind: KindNodeId(0),
            mode: GenericParameterModeRef::Single,
        }]),
        cases: Box::new([]),
    }]);
    let scalar = StaticValueNode::Int("7".parse().unwrap());
    let scalar_fp = compute_static_value_fingerprint(&scalar, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);
    let mut entries = associated.static_values.into_vec();
    entries.push(StaticValueNodeEntry {
        node: scalar,
        structural_fingerprint: scalar_fp,
    });
    associated.static_values = entries.into_boxed_slice();
    let mut kinds = associated.kinds.into_vec();
    kinds.push(KindNodeEntry {
        node: KindNode::StaticDomain(StaticDomainRef::Associated {
            declaration,
            owner_environment: Box::new([StaticArgumentRef::Value(StaticValueNodeId(2))]),
        }),
        structural_fingerprint: Fingerprint128::ZERO,
    });
    associated.kinds = kinds.into_boxed_slice();
    validate_metadata_bundle(&associated, &ValidationLimits::default()).unwrap();
    for index in [0, 1, 99] {
        let mut hostile = associated.clone();
        let KindNode::StaticDomain(StaticDomainRef::Associated { owner_environment, .. }) = &mut hostile.kinds.last_mut().unwrap().node else {
            unreachable!()
        };
        owner_environment[0] = StaticArgumentRef::Value(StaticValueNodeId(index));
        let error = validate_metadata_bundle(&hostile, &ValidationLimits::default()).unwrap_err();
        assert!(
            error.to_string().contains(if index == 99 {
                "out of bounds"
            } else {
                "not admitted as exact types or generic value arguments"
            }),
            "{error}"
        );
    }

    // Labeled tuple children must precede the parent, even without a type root.
    let mut cycle = nested.clone();
    let StaticValueNode::LabeledTuple { labeled, .. } = &mut cycle.static_values[1].node else {
        unreachable!()
    };
    labeled[0].1 = StaticValueNodeId(1);
    assert!(matches!(
        validate_metadata_bundle(&cycle, &ValidationLimits::default()),
        Err(MetadataValidationError::TopologicalOrderViolation { index: 1, target: 1 })
    ));

    // Tampered fingerprint must fail validation.
    let mut tampered = bundle.clone();
    tampered.static_values[0].structural_fingerprint = Fingerprint128::ZERO;
    assert!(validate_metadata_bundle(&tampered, &ValidationLimits::default()).is_err());
}

#[test]
fn wildcard_selector_patterns_require_schema_32_and_concrete_projection_names() {
    use telos_type_meta::scoped_type::{ScopedTypeMemberArgumentRef, ScopedTypeMemberProjectionRef};
    use telos_type_meta::type_node::{SelectorKindPatternRef, SelectorPatternRef, TypeMemberArgumentRef};

    let limits = ValidationLimits::default();
    for scoped in [false, true] {
        for (base, kind) in [
            (TypeMemberSelectorRef::Any, SelectorKindPatternRef::AnyNamed),
            (TypeMemberSelectorRef::Named("_".into()), SelectorKindPatternRef::Any),
            (TypeMemberSelectorRef::Any, SelectorKindPatternRef::Any),
        ] {
            let pattern = SelectorPatternRef {
                base,
                kind,
                prefix: Box::new([]),
                suffix: Box::new([]),
                has_gap: true,
            };
            let mut bundle = sample_bundle(32, false);
            let selector = TypeMemberSelectorRef::Named("Pick".into());
            if scoped {
                let entry = |form| ScopedTypeNodeEntry {
                    kind: KindNodeId(0),
                    form,
                    structural_fingerprint: Fingerprint128::ZERO,
                };
                bundle.scoped_types = Box::new([
                    entry(ScopedTypeNode::Free(TypeNodeId(0))),
                    entry(ScopedTypeNode::TypeMemberProjection(ScopedTypeMemberProjectionRef {
                        subject: ScopedTypeNodeId(0),
                        selector,
                        arguments: Box::new([ScopedTypeMemberArgumentRef::SelectorPattern(pattern)]),
                        source_declaration: None,
                    })),
                ]);
            } else {
                bundle.types = Box::new([
                    bundle.types[0].clone(),
                    TypeNodeEntry {
                        kind: KindNodeId(0),
                        form: TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
                            subject: TypeNodeId(0),
                            selector,
                            arguments: Box::new([TypeMemberArgumentRef::SelectorPattern(pattern)]),
                            source_declaration: None,
                        }),
                        structural_fingerprint: Fingerprint128::ZERO,
                    },
                ]);
            }
            let json = encode_metadata_json(&bundle).unwrap();
            assert_eq!(decode_metadata_json(&json, &limits).unwrap(), bundle);
            bundle.header.schema_version = 31;
            let error = validate_metadata_bundle(&bundle, &limits).unwrap_err();
            assert!(error.to_string().contains("schema 32"), "{error}");
            bundle.header.schema_version = 32;
            if scoped {
                let ScopedTypeNode::TypeMemberProjection(p) = &mut bundle.scoped_types[1].form else {
                    unreachable!()
                };
                p.selector = TypeMemberSelectorRef::Any;
            } else {
                let TypeNode::TypeMemberProjection(p) = &mut bundle.types[1].form else {
                    unreachable!()
                };
                p.selector = TypeMemberSelectorRef::Any;
            }
            let error = validate_metadata_bundle(&bundle, &limits).unwrap_err();
            assert!(error.to_string().contains("concrete selector"), "{error}");
        }
    }
}
