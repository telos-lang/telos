//! Round-trip, ordering, and rejection tests for the `PRESENTATION` section codec.

use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_compiler_artifact::presentation::{
    DocumentationCoverageV1, DocumentationRetentionV1, PortableApiEntityRefV1, PortableApiMember, PortableApiRelationship, PortableApiRelationshipKind,
    PortableApiSignature, PortableApiSignatureToken, PortableApiSymbol, PortableApiSymbolKind, PortableApiTokenKind, PortableApiVisibility,
    PortableDocDirectiveV1, PortableDocExampleModeV1, PortableDocExampleV1, PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1,
    PortableDocumentationRecordV1, PresentationSectionV1, SignatureGraphRefV1, SignatureRootRoleV1, SignatureTypeRootV1,
    SignatureDeclaredBasisV1, SignatureEvidenceOriginV1, SignatureEvidenceStatusV1, SignatureFactKnowledgeV1, SignatureParameterContractV1, SignatureParameterV1, SignatureRestModeV1, SignatureTypeFactV1, SignatureTypeStateV1, SignatureUnknownReasonV1, SignatureConstraintKindV1, SignatureConstraintTermV1, SignatureConstraintV1,
};
use phalcom_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactScopedTypeId, ArtifactTypeId, ArtifactTypeLambdaId, KindV1, LambdaV1, ParameterModeV1, ScopedTypeV1, TypeEntryV1, TypeGraphV1, TypeV1};
use phalcom_type_meta::allocation::AllocationBudget;
use phalcom_type_meta::fingerprint::Fingerprint128;
use phalcom_type_meta::identity::{
    StableAssociatedStaticDomainDeclarationRef, StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef,
    StableProjectRef, StableStaticDomainDeclarationRef,
};

fn module(path: &str) -> StableModuleRef {
    StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "test".into(),
            version: "1".into(),
        },
        path: Box::new([path.into()]),
    }
}

fn declaration(module_path: &str, name: &str) -> StableDeclarationRef {
    StableDeclarationRef {
        module: module(module_path),
        path: Box::new([name.into()]),
    }
}

fn declaration_entity(module_path: &str, name: &str) -> PortableApiEntityRefV1 {
    PortableApiEntityRefV1::Declaration(declaration(module_path, name))
}

fn callable_entity(module_path: &str, owner: &str, selector: &str) -> PortableApiEntityRefV1 {
    PortableApiEntityRefV1::Callable(StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(declaration(module_path, owner)),
        side: StableDispatchSide::Instance,
        selector: selector.into(),
    })
}

fn record(owner: PortableDocumentationOwnerV1, summary: &str) -> PortableDocumentationRecordV1 {
    PortableDocumentationRecordV1 {
        owner,
        summary: Some(summary.into()),
        body_markdown: format!("{summary}\n\nBody.").into(),
        directives: Box::new([
            PortableDocDirectiveV1::Param {
                authored_name: "x".into(),
                description: "the x".into(),
            },
            PortableDocDirectiveV1::Returns { description: "result".into() },
            PortableDocDirectiveV1::See {
                targets: Box::new([PortableDocReferenceV1::Member {
                    owner: Some("Object".into()),
                    side: PortableDocMemberSideV1::Instance,
                    selector: "at(_)".into(),
                }]),
            },
        ]),
        references: Box::new([PortableDocReferenceV1::LexicalDeclaration { path: "String".into() }]),
        examples: Box::new([PortableDocExampleV1 {
            language: "phalcom".into(),
            mode: Some(PortableDocExampleModeV1::CompileFail),
            source: "1 + \"a\"".into(),
        }]),
        source_relative_path: None,
    }
}

fn decode(bytes: &[u8]) -> Result<PresentationSectionV1, phalcom_compiler_artifact::ArtifactError> {
    let limits = ValidationLimits::default();
    let mut budget = AllocationBudget::new(8 * 1024 * 1024);
    PresentationSectionV1::decode_with_allocation_budget(bytes, &limits, &mut budget)
}

fn sample_records() -> Vec<PortableDocumentationRecordV1> {
    vec![
        record(
            PortableDocumentationOwnerV1::VariantFamily(declaration("m", "Shape"), "Circle".into()),
            "family",
        ),
        record(
            PortableDocumentationOwnerV1::StaticCase(
                StableStaticDomainDeclarationRef::Associated(StableAssociatedStaticDomainDeclarationRef {
                    owner: declaration("m", "Shape"),
                    name: "Kind".into(),
                }),
                "area".into(),
            ),
            "case",
        ),
        record(PortableDocumentationOwnerV1::Module(module("m")), "module"),
        record(PortableDocumentationOwnerV1::Declaration(declaration("m", "Shape")), "decl"),
    ]
}

#[test]
fn round_trips_every_example_mode_and_new_owner_kinds() {
    let section = PresentationSectionV1::new(
        DocumentationRetentionV1::All,
        DocumentationCoverageV1 {
            documented_symbols: 4,
            total_symbols: 9,
        },
        sample_records(),
    );
    let decoded = decode(&section.encode().unwrap()).unwrap();
    assert_eq!(decoded.retention, DocumentationRetentionV1::All);
    assert_eq!(decoded.coverage, section.coverage);
    assert_eq!(decoded.records.len(), 4);
    for original in &section.records {
        assert!(decoded.records.contains(original), "missing {:?}", original.owner);
    }
}

#[test]
fn example_mode_tags_match_doc_example_mode_order() {
    for (tag, mode) in [
        (0u8, PortableDocExampleModeV1::Run),
        (1, PortableDocExampleModeV1::NoRun),
        (2, PortableDocExampleModeV1::CompileFail),
        (3, PortableDocExampleModeV1::Ignore),
    ] {
        assert_eq!(mode as u8, tag);
    }
}

#[test]
fn encoding_is_independent_of_record_input_order() {
    let forward = sample_records();
    let mut reversed = forward.clone();
    reversed.reverse();
    let coverage = DocumentationCoverageV1::default();
    let a = PresentationSectionV1::new(DocumentationRetentionV1::Public, coverage, forward)
        .encode()
        .unwrap();
    let b = PresentationSectionV1::new(DocumentationRetentionV1::Public, coverage, reversed)
        .encode()
        .unwrap();
    assert_eq!(a, b);
    let decoded = decode(&a).unwrap();
    let owners: Vec<_> = decoded.records.iter().map(|r| r.owner.clone()).collect();
    let mut sorted = owners.clone();
    sorted.sort();
    assert_eq!(owners, sorted);
}

#[test]
fn rejects_trailing_bytes_unknown_schema_and_excess_records() {
    let section = PresentationSectionV1::new(DocumentationRetentionV1::All, DocumentationCoverageV1::default(), sample_records());
    let bytes = section.encode().unwrap();

    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(decode(&trailing).is_err());

    let mut bad_schema = bytes.clone();
    bad_schema[0] = 0xff;
    assert!(decode(&bad_schema).is_err());

    let limits = ValidationLimits {
        max_documentation_records: 2,
        ..ValidationLimits::default()
    };
    let mut budget = AllocationBudget::new(8 * 1024 * 1024);
    assert!(PresentationSectionV1::decode_with_allocation_budget(&bytes, &limits, &mut budget).is_err());
}

#[test]
fn rejects_truncated_input() {
    let section = PresentationSectionV1::new(DocumentationRetentionV1::All, DocumentationCoverageV1::default(), sample_records());
    let bytes = section.encode().unwrap();
    for cut in [1, 5, bytes.len() / 2, bytes.len() - 1] {
        assert!(decode(&bytes[..cut]).is_err(), "cut {cut} decoded");
    }
}

#[test]
fn api_surface_round_trips_symbols_signatures_and_relationships() {
    let mut symbols = vec![PortableApiSymbol {
        entity: declaration_entity("collections", "Vector"),
        id: "collections.Vector".into(),
        module: Box::new(["collections".into()]),
        name: "Vector".into(),
        kind: PortableApiSymbolKind::Class,
        visibility: PortableApiVisibility::Public,
        documented: true,
        signature_id: Some("sig:Vector".into()),
        summary: Some("A persistent indexed vector.".into()),
        body_markdown: Some("Vectors provide efficient indexing.".into()),
        type_params: Box::new(["Element".into()]),
        members: Box::new([PortableApiMember {
            entity: callable_entity("collections", "Vector", "get"),
            anchor: "get".into(),
            name: "get".into(),
            kind: PortableApiSymbolKind::Method,
            side: Some(PortableDocMemberSideV1::Instance),
            signature_id: Some("sig:Vector#get".into()),
            summary: Some("Returns element at index.".into()),
            body_markdown: None,
        }]),
        superclass: Some("collections.Sequence".into()),
        conformances: Box::new(["collections.Collection".into()]),
    }];

    let signatures = vec![
        PortableApiSignature {
            id: "sig:Vector".into(),
            tokens: Box::new([
                PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Keyword,
                    text: "class".into(),
                    target: None,
                    target_entity: None,
                },
                PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Identifier,
                    text: "Vector".into(),
                    target: Some("collections.Vector".into()),
                    target_entity: None,
                },
                PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Punctuation,
                    text: "<".into(),
                    target: None,
                    target_entity: None,
                },
                PortableApiSignatureToken {
                    kind: PortableApiTokenKind::TypeParameter,
                    text: "Element".into(),
                    target: None,
                    target_entity: None,
                },
                PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Punctuation,
                    text: ">".into(),
                    target: None,
                    target_entity: None,
                },
            ]),
        },
        PortableApiSignature {
            id: "sig:Vector#get".into(),
            tokens: Box::new([]),
        },
    ];

    let relationships = vec![
        PortableApiRelationship {
            source: "collections.Vector".into(),
            target: "collections.Sequence".into(),
            kind: PortableApiRelationshipKind::Inherits,
            source_entity: declaration_entity("collections", "Vector"),
            target_entity: declaration_entity("collections", "Sequence"),
        },
        PortableApiRelationship {
            source: "collections.Vector".into(),
            target: "collections.Collection".into(),
            kind: PortableApiRelationshipKind::ConformsTo,
            source_entity: declaration_entity("collections", "Vector"),
            target_entity: declaration_entity("collections", "Collection"),
        },
    ];

    let mut second = symbols[0].clone();
    second.entity = declaration_entity("collections", "Array");
    second.id = "collections.Array".into();
    second.name = "Array".into();
    second.members = Box::new([]);
    second.signature_id = None;
    symbols.push(second);

    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1 {
            documented_symbols: 1,
            total_symbols: 1,
        },
        symbols.clone(),
        signatures.clone(),
        relationships.clone(),
        sample_records(),
    );

    let bytes = section.encode().expect("encode presentation with api surface");
    let local_project = module("collections").project;
    assert!(section.validate_project_admission(|project| project == &local_project).is_ok());
    let mut external = section.clone();
    let dependency = StableProjectRef::Package {
        package: "dependency".into(),
        version: "1".into(),
        artifact_fingerprint: Fingerprint128::ZERO,
    };
    let mut target = declaration("dependency", "Element");
    target.module.project = dependency.clone();
    external.signatures[0].tokens[0].target_entity = Some(PortableApiEntityRefV1::Declaration(target));
    assert!(external.validate_project_admission(|project| project == &local_project).is_err());
    assert!(external.validate_project_admission(|project| project == &local_project || project == &dependency).is_ok());
    for nonpersistent in [
        StableProjectRef::Session { session_fingerprint: Fingerprint128::ZERO },
        StableProjectRef::SourceArtifact { logical_uri: "source:test".into(), source_fingerprint: Fingerprint128::ZERO },
    ] {
        let mut invalid = external.clone();
        let Some(PortableApiEntityRefV1::Declaration(target)) = &mut invalid.signatures[0].tokens[0].target_entity else {
            panic!("expected declaration target");
        };
        target.module.project = nonpersistent;
        assert!(invalid.validate_project_admission(|_| true).is_err());
    }
    let mut reversed = section.clone();
    reversed.symbols.reverse();
    reversed.signatures.reverse();
    reversed.relationships.reverse();
    reversed.records.reverse();
    assert_eq!(bytes, reversed.encode().unwrap(), "unordered API tables must encode deterministically");
    let mut bad_target = section.clone();
    bad_target.relationships[0].target_entity = declaration_entity("collections", "Array");
    let error = decode(&bad_target.encode().unwrap()).expect_err("local target route must match its stable identity");
    assert!(error.to_string().contains("relationship target identity does not match"), "{error}");

    // An external identity may use the same readable route as a local symbol.
    let mut external_target = section.clone();
    external_target.relationships[0].target = "collections.Array".into();
    external_target.relationships[0].target_entity = declaration_entity("dependency", "Array");
    decode(&external_target.encode().unwrap()).expect("external target is not required to be retained locally");
    let decoded = decode(&bytes).expect("decode presentation with api surface");

    assert_eq!(decoded.retention, DocumentationRetentionV1::Public);
    assert_eq!(decoded.coverage.documented_symbols, 1);
    assert_eq!(decoded.coverage.total_symbols, 1);
    symbols.sort_unstable_by(|a, b| (&a.id, &a.entity).cmp(&(&b.id, &b.entity)));
    assert_eq!(decoded.symbols, symbols);
    assert_eq!(decoded.signatures, signatures);
    let mut sorted_relationships = relationships;
    sorted_relationships.sort_unstable();
    assert_eq!(decoded.relationships, sorted_relationships);
    assert_eq!(decoded.records.len(), 4);
}

#[test]
fn api_entity_refs_preserve_package_identity_and_external_project_closure() {
    let package = |fingerprint| StableProjectRef::Package {
        package: "collections".into(),
        version: "1.0.0".into(),
        artifact_fingerprint: Fingerprint128::from_u128(fingerprint),
    };
    let reference = |project| {
        PortableApiEntityRefV1::Declaration(StableDeclarationRef {
            module: StableModuleRef {
                project,
                path: Box::new(["collections".into()]),
            },
            path: Box::new(["Vector".into()]),
        })
    };
    let first = reference(package(1));
    let second = reference(package(2));
    assert_ne!(first, second, "identically named declarations from different artifacts remain distinct");

    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        vec![PortableApiSymbol {
            entity: first,
            id: "collections.Vector".into(),
            module: Box::new(["collections".into()]),
            name: "Vector".into(),
            kind: PortableApiSymbolKind::Class,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            type_params: Box::new([]),
            members: Box::new([]),
            superclass: None,
            conformances: Box::new([]),
        }],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let mut projects = std::collections::BTreeSet::new();
    section.collect_external_projects(&mut projects).unwrap();
    assert!(projects.contains(&package(1)), "API identities participate in package dependency closure");
}

#[test]
fn presentation_type_graph_roots_are_bound_to_retained_owners() {
    let owner = declaration_entity("collections", "Vector");
    let mut section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        vec![PortableApiSymbol {
            entity: owner.clone(), id: "collections.Vector".into(), module: Box::new(["collections".into()]),
            name: "Vector".into(), kind: PortableApiSymbolKind::Class, visibility: PortableApiVisibility::Public,
            documented: false, signature_id: None, summary: None, body_markdown: None, type_params: Box::new([]),
            members: Box::new([]), superclass: None, conformances: Box::new([]),
        }], vec![], vec![], vec![],
    );
    section.type_graph = Some(TypeGraphV1 {
        types: vec![TypeEntryV1 { kind: ArtifactKindId(0), form: TypeV1::Nominal { declaration: declaration("collections", "Vector") } }],
        kinds: vec![KindV1::Type], parameters: vec![], current_parameters: vec![], rows: vec![], families: vec![],
        variants: vec![], static_domains: vec![], static_constructors: vec![], scoped: vec![], lambdas: vec![], variance_overrides: vec![],
    });
    section.type_roots.push(SignatureTypeRootV1 {
        owner, role: SignatureRootRoleV1::Superclass, ordinal: 0, value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
    });
    section.type_roots.push(SignatureTypeRootV1 {
        owner: declaration_entity("collections", "Vector"), role: SignatureRootRoleV1::GenericKind,
        ordinal: 0, value: SignatureGraphRefV1::Kind(ArtifactKindId(0)),
    });
    let callable = callable_entity("collections", "Vector", "get");
    section.symbols[0].members = Box::new([PortableApiMember {
        entity: callable.clone(), anchor: "get".into(), name: "get".into(), kind: PortableApiSymbolKind::Method,
        side: Some(PortableDocMemberSideV1::Instance), signature_id: None, summary: None, body_markdown: None,
    }]);
    for role in [SignatureRootRoleV1::ParameterDeclared, SignatureRootRoleV1::ParameterContract] {
        section.type_roots.push(SignatureTypeRootV1 { owner: callable.clone(), role, ordinal: 0, value: SignatureGraphRefV1::Type(ArtifactTypeId(0)) });
        section.type_facts.push(SignatureTypeFactV1 {
            owner: callable.clone(), role, ordinal: 0,
            knowledge: SignatureFactKnowledgeV1::Declared { state: SignatureTypeStateV1::Canonical, basis: SignatureDeclaredBasisV1::SourceAnnotation },
        });
    }
    section.parameters.push(SignatureParameterV1 {
        owner: callable, ordinal: 0, local_name: "index".into(), external_label: Some("at".into()),
        rest: SignatureRestModeV1::None, contract: SignatureParameterContractV1::Fixed,
    });
    let bytes = section.encode().unwrap();
    assert_eq!(decode(&bytes).unwrap(), section);
    let mut reversed = section.clone();
    reversed.type_roots.reverse();
    assert_eq!(bytes, reversed.encode().unwrap());
    let mut without_graph = section.clone();
    without_graph.type_graph = None;
    without_graph.type_roots.clear();
    without_graph.type_facts.clear();
    without_graph.parameters.clear();
    let mut baseline_budget = AllocationBudget::new(8 * 1024 * 1024);
    PresentationSectionV1::decode_with_allocation_budget(&without_graph.encode().unwrap(), &ValidationLimits::default(), &mut baseline_budget).unwrap();
    let baseline_cost = 8 * 1024 * 1024 - baseline_budget.remaining();
    let mut budget = AllocationBudget::new(baseline_cost + 1);
    assert!(PresentationSectionV1::decode_with_allocation_budget(&bytes, &ValidationLimits::default(), &mut budget).is_err());
    assert_eq!(budget.remaining(), baseline_cost + 1, "failed graph decode rolls back the section budget");
    let dependency = StableProjectRef::Package { package: "graph-dependency".into(), version: "1".into(), artifact_fingerprint: Fingerprint128::ZERO };
    let local = module("collections").project;
    let mut external = section.clone();
    let TypeV1::Nominal { declaration: target } = &mut external.type_graph.as_mut().unwrap().types[0].form else { panic!("nominal type"); };
    target.module.project = dependency.clone();
    assert!(external.validate_project_admission(|project| project == &local).is_err());
    assert!(external.validate_project_admission(|project| project == &local || project == &dependency).is_ok());
    let mut projects = std::collections::BTreeSet::new();
    external.collect_external_projects(&mut projects).unwrap();
    assert!(projects.contains(&dependency));
    let mut constrained = section.clone();
    let owner = declaration_entity("collections", "Vector");
    constrained.type_roots.push(SignatureTypeRootV1 { owner: owner.clone(), role: SignatureRootRoleV1::Constraint, ordinal: 0, value: SignatureGraphRefV1::Type(ArtifactTypeId(0)) });
    constrained.constraints.push(SignatureConstraintV1 { owner, ordinal: 0, kind: SignatureConstraintKindV1::Conforms { subject: SignatureConstraintTermV1::Inference, trait_owner: declaration("collections", "Shape"), arguments: vec![0] } });
    assert!(decode(&constrained.encode().unwrap()).is_ok());
    let mut missing = constrained.clone();
    missing.type_roots.retain(|root| root.role != SignatureRootRoleV1::Constraint);
    assert!(decode(&missing.encode().unwrap()).is_err());
    let mut duplicate = constrained.clone();
    let SignatureConstraintKindV1::Conforms { arguments, .. } = &mut duplicate.constraints[0].kind else { panic!("conformance constraint"); };
    arguments.push(0);
    assert!(decode(&duplicate.encode().unwrap()).is_err());
    let mut external_constraint = constrained;
    let SignatureConstraintKindV1::Conforms { trait_owner, .. } = &mut external_constraint.constraints[0].kind else { panic!("conformance constraint"); };
    trait_owner.module.project = dependency.clone();
    assert!(external_constraint.validate_project_admission(|project| project == &local).is_err());
    assert!(external_constraint.validate_project_admission(|project| project == &local || project == &dependency).is_ok());
    let mut unknown = section.clone();
    unknown.type_roots.retain(|root| root.role != SignatureRootRoleV1::ParameterDeclared);
    unknown.type_facts[0].knowledge = SignatureFactKnowledgeV1::Declared {
        state: SignatureTypeStateV1::Unknown { reason: SignatureUnknownReasonV1::UnderconstrainedTypeVariable },
        basis: SignatureDeclaredBasisV1::SourceAnnotation,
    };
    assert_eq!(decode(&unknown.encode().unwrap()).unwrap(), unknown);
    let mut inferred = section.clone();
    let callable = inferred.parameters[0].owner.clone();
    inferred.type_roots.push(SignatureTypeRootV1 { owner: callable.clone(), role: SignatureRootRoleV1::ReturnResolved, ordinal: 0, value: SignatureGraphRefV1::Type(ArtifactTypeId(0)) });
    inferred.type_facts.push(SignatureTypeFactV1 { owner: callable, role: SignatureRootRoleV1::ReturnResolved, ordinal: 0,
        knowledge: SignatureFactKnowledgeV1::Inferred { state: SignatureTypeStateV1::Canonical, status: Some(SignatureEvidenceStatusV1::Established), origin: Some(SignatureEvidenceOriginV1::Flow) },
    });
    assert!(decode(&inferred.encode().unwrap()).is_ok());
    if let SignatureFactKnowledgeV1::Inferred { origin, .. } = &mut inferred.type_facts.last_mut().unwrap().knowledge { *origin = None; }
    assert!(decode(&inferred.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.type_facts[0].knowledge = SignatureFactKnowledgeV1::Declared { state: SignatureTypeStateV1::Inference, basis: SignatureDeclaredBasisV1::SourceAnnotation };
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.parameters[0].rest = SignatureRestModeV1::Positional;
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.type_roots[0].value = SignatureGraphRefV1::Kind(ArtifactKindId(0));
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.type_roots[0].role = SignatureRootRoleV1::ParameterDeclared;
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.type_roots[0].value = SignatureGraphRefV1::Type(ArtifactTypeId(1));
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.type_roots[0].owner = declaration_entity("collections", "Missing");
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut bad = section.clone();
    bad.type_roots.push(bad.type_roots[0].clone());
    assert!(decode(&bad.encode().unwrap()).is_err());
    let mut lambda = section.clone();
    let graph = lambda.type_graph.as_mut().unwrap();
    graph.scoped.push(ScopedTypeV1::Bound { depth: 0, index: 0 });
    graph.lambdas.push(LambdaV1 { parameter_kinds: vec![ArtifactKindId(0)], parameter_modes: vec![ParameterModeV1::Single], body: ArtifactScopedTypeId(0), result_kind: ArtifactKindId(0) });
    lambda.type_roots[0].role = SignatureRootRoleV1::Alias;
    lambda.type_roots[0].value = SignatureGraphRefV1::Lambda(ArtifactTypeLambdaId(0));
    assert!(decode(&lambda.encode().unwrap()).is_ok());
    lambda.type_graph.as_mut().unwrap().scoped[0] = ScopedTypeV1::Bound { depth: 1, index: 0 };
    assert!(decode(&lambda.encode().unwrap()).is_err());
    let mut bad = section;
    bad.type_graph = None;
    assert!(decode(&bad.encode().unwrap()).is_err());
}
