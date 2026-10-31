//! Round-trip, ordering, and rejection tests for the `PRESENTATION` section codec.

use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::presentation::{
    DocumentationCoverageV1, DocumentationRetentionV1, PortableApiBinderOwnerV1, PortableApiDeclarationShapeV1, PortableApiEntityRefV1,
    PortableApiFoundationV1, PortableApiGroupRoleV1, PortableApiMember, PortableApiMemberKindV1, PortableApiMutabilityV1, PortableApiReferenceKindV1,
    PortableApiReferenceV1, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureElementV1,
    PortableApiSuperclassOriginV1, PortableApiSymbol, PortableApiSymbolKind, PortableApiTokenRoleV1, PortableApiTypeProvenanceV1, PortableApiVisibility,
    PortableDocDirectiveV1, PortableDocExampleModeV1, PortableDocExampleV1, PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1,
    PortableDocumentationRecordV1, PresentationSectionV1, SignatureConstraintKindV1, SignatureConstraintTermV1, SignatureConstraintV1,
    SignatureDeclaredBasisV1, SignatureEvidenceOriginV1, SignatureEvidenceStatusV1, SignatureFactKnowledgeV1, SignatureGraphRefV1,
    SignatureParameterContractV1, SignatureParameterV1, SignatureRestModeV1, SignatureRootRoleV1, SignatureTypeFactV1, SignatureTypeRootV1,
    SignatureTypeStateV1, SignatureUnknownReasonV1,
};
use telos_compiler_artifact::semantic::type_store::{
    ArtifactKindId, ArtifactScopedTypeId, ArtifactTypeId, ArtifactTypeLambdaId, KindV1, LambdaV1, ParameterModeV1, ScopedTypeV1, TypeEntryV1, TypeGraphV1,
    TypeV1,
};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::{
    StableAssociatedStaticDomainDeclarationRef, StableCallableOwnerRef, StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableDispatchSide,
    StableFieldRef, StableImplRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef, StableTypeMemberRef, StableVariantFieldRef,
    StableVariantRef,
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

fn api_reference(target: PortableApiEntityRefV1, display_name: &str, qualified_name: &str, kind: PortableApiReferenceKindV1) -> PortableApiReferenceV1 {
    PortableApiReferenceV1 {
        target,
        display_name: display_name.into(),
        qualified_name: qualified_name.into(),
        kind,
    }
}

fn class_surface(names: &[&str], mut members: Vec<PortableApiMember>) -> (Vec<PortableApiSymbol>, Vec<PortableApiReferenceV1>) {
    let object = declaration("core", "Object");
    let object_meta = PortableApiEntityRefV1::Metaclass(object.clone());
    let mut targets = std::collections::BTreeSet::from([PortableApiEntityRefV1::Declaration(object.clone()), object_meta.clone()]);
    for name in names {
        let owner = declaration("collections", name);
        targets.insert(PortableApiEntityRefV1::Declaration(owner.clone()));
        targets.insert(PortableApiEntityRefV1::Metaclass(owner));
    }
    let references: Vec<_> = targets
        .into_iter()
        .map(|target| {
            let (display, qualified) = match &target {
                PortableApiEntityRefV1::Declaration(value) => (
                    value.path.last().unwrap().to_string(),
                    format!("{}.{}", value.module.path.join("."), value.path.join(".")),
                ),
                PortableApiEntityRefV1::Metaclass(value) => (
                    format!("{} metaclass", value.path.last().unwrap()),
                    format!("{}.{}.$class", value.module.path.join("."), value.path.join(".")),
                ),
                _ => unreachable!(),
            };
            api_reference(target, &display, &qualified, PortableApiReferenceKindV1::Declaration)
        })
        .collect();
    let index = |target: &PortableApiEntityRefV1| references.binary_search_by(|reference| reference.target.cmp(target)).unwrap() as u32;
    let object_ref = index(&PortableApiEntityRefV1::Declaration(object.clone()));
    let object_meta_ref = index(&object_meta);
    let mut symbols = Vec::new();
    for (position, name) in names.iter().enumerate() {
        let owner = declaration("collections", name);
        let entity = PortableApiEntityRefV1::Declaration(owner.clone());
        let metaclass = PortableApiEntityRefV1::Metaclass(owner.clone());
        let symbol_members = if position == 0 { std::mem::take(&mut members) } else { Vec::new() };
        symbols.push(PortableApiSymbol {
            entity: entity.clone(),
            id: format!("collections.{name}").into(),
            module: Box::new(["collections".into()]),
            name: (*name).into(),
            kind: PortableApiSymbolKind::Class,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            shape: PortableApiDeclarationShapeV1::Class {
                effective_superclass: Some(object_ref),
                superclass_origin: PortableApiSuperclassOriginV1::ImplicitObject,
                metaclass: index(&metaclass),
            },
            members: symbol_members.into_boxed_slice(),
        });
        symbols.push(PortableApiSymbol {
            entity: metaclass.clone(),
            id: format!("collections.{name}.$class").into(),
            module: Box::new(["collections".into()]),
            name: format!("{name} metaclass").into(),
            kind: PortableApiSymbolKind::Metaclass,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            shape: PortableApiDeclarationShapeV1::Metaclass {
                instance_class: index(&entity),
                effective_superclass: object_meta_ref,
            },
            members: Box::new([]),
        });
    }
    symbols.sort_unstable_by(|left, right| (&left.id, &left.entity).cmp(&(&right.id, &right.entity)));
    (symbols, references)
}

fn api_member(
    entity: PortableApiEntityRefV1,
    parent: Option<PortableApiEntityRefV1>,
    anchor: &str,
    name: &str,
    kind: PortableApiMemberKindV1,
    dispatch_side: Option<StableDispatchSide>,
    mutability: Option<PortableApiMutabilityV1>,
) -> PortableApiMember {
    PortableApiMember {
        entity,
        parent,
        anchor: anchor.into(),
        name: name.into(),
        kind,
        dispatch_side,
        mutability,
        type_provenance: None,
        signature_id: None,
        flags: Default::default(),
        deprecated: None,
        summary: None,
        body_markdown: None,
    }
}

fn api_symbol(
    entity: PortableApiEntityRefV1,
    id: &str,
    name: &str,
    kind: PortableApiSymbolKind,
    shape: PortableApiDeclarationShapeV1,
    members: Vec<PortableApiMember>,
) -> PortableApiSymbol {
    PortableApiSymbol {
        entity,
        id: id.into(),
        module: Box::new(["matrix".into()]),
        name: name.into(),
        kind,
        visibility: PortableApiVisibility::Public,
        documented: false,
        signature_id: None,
        summary: None,
        body_markdown: None,
        shape,
        members: members.into_boxed_slice(),
    }
}

fn reverse_reference_interning_order(section: &mut PresentationSectionV1) {
    let old = section.references.clone();
    section.references.reverse();
    let positions = section
        .references
        .iter()
        .enumerate()
        .map(|(index, reference)| (reference.target.clone(), index as u32))
        .collect::<std::collections::BTreeMap<_, _>>();
    let remap = |index: &mut u32| {
        let target = &old[*index as usize].target;
        *index = positions[target];
    };
    for symbol in &mut section.symbols {
        match &mut symbol.shape {
            PortableApiDeclarationShapeV1::Class {
                effective_superclass,
                metaclass,
                ..
            } => {
                if let Some(index) = effective_superclass {
                    remap(index);
                }
                remap(metaclass);
            }
            PortableApiDeclarationShapeV1::Metaclass {
                instance_class,
                effective_superclass,
            } => {
                remap(instance_class);
                remap(effective_superclass);
            }
            PortableApiDeclarationShapeV1::Trait { refines } => refines.iter_mut().for_each(remap),
            _ => {}
        }
    }
    for signature in &mut section.signatures {
        for element in signature.elements.iter_mut() {
            if let PortableApiSignatureElementV1::Atom { reference: Some(index), .. } = element {
                remap(index);
            }
        }
    }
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
            language: "telos".into(),
            mode: Some(PortableDocExampleModeV1::CompileFail),
            source: "1 + \"a\"".into(),
        }]),
        source_relative_path: None,
    }
}

fn decode(bytes: &[u8]) -> Result<PresentationSectionV1, telos_compiler_artifact::ArtifactError> {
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
    let member = api_member(
        callable_entity("collections", "Vector", "get"),
        Some(declaration_entity("collections", "Vector")),
        "get",
        "get",
        PortableApiMemberKindV1::Method,
        Some(StableDispatchSide::Instance),
        None,
    );
    let (mut symbols, references) = class_surface(&["Vector", "Array"], vec![member]);
    let vector = declaration_entity("collections", "Vector");
    let vector_reference = references.binary_search_by(|reference| reference.target.cmp(&vector)).unwrap() as u32;
    let signatures = vec![
        PortableApiSignature {
            id: "sig:Vector".into(),
            elements: Box::new([
                PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration),
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Keyword,
                    text: "class".into(),
                    reference: None,
                    anchor: None,
                },
                PortableApiSignatureElementV1::Break { flat: " ".into() },
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Declaration,
                    text: "Vector".into(),
                    reference: Some(vector_reference),
                    anchor: None,
                },
                PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::GenericParameters),
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: "<".into(),
                    reference: None,
                    anchor: None,
                },
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::TypeParameter,
                    text: "Element".into(),
                    reference: None,
                    anchor: None,
                },
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: ">".into(),
                    reference: None,
                    anchor: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::GroupEnd,
            ]),
        },
        PortableApiSignature {
            id: "sig:Vector#get".into(),
            elements: Box::new([]),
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

    let vector_index = symbols.iter().position(|symbol| symbol.id.as_ref() == "collections.Vector").unwrap();
    symbols[vector_index].documented = true;
    symbols[vector_index].signature_id = Some("sig:Vector".into());
    symbols[vector_index].summary = Some("A persistent indexed vector.".into());
    symbols[vector_index].body_markdown = Some("Vectors provide efficient indexing.".into());
    symbols[vector_index].members[0].signature_id = Some("sig:Vector#get".into());
    symbols[vector_index].members[0].summary = Some("Returns element at index.".into());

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
    )
    .with_references(references.clone());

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
    let external_target = PortableApiEntityRefV1::Declaration(target);
    external.references.push(api_reference(
        external_target,
        "Element",
        "dependency.Element",
        PortableApiReferenceKindV1::Declaration,
    ));
    let external_index = (external.references.len() - 1) as u32;
    let Some(PortableApiSignatureElementV1::Atom { reference, .. }) = external.signatures[0].elements.get_mut(3) else {
        panic!("declaration atom");
    };
    *reference = Some(external_index);
    assert!(external.validate_project_admission(|project| project == &local_project).is_err());
    assert!(
        external
            .validate_project_admission(|project| project == &local_project || project == &dependency)
            .is_ok()
    );
    for nonpersistent in [
        StableProjectRef::Session {
            session_fingerprint: Fingerprint128::ZERO,
        },
        StableProjectRef::SourceArtifact {
            logical_uri: "source:test".into(),
            source_fingerprint: Fingerprint128::ZERO,
        },
    ] {
        let mut invalid = external.clone();
        let index = external_index as usize;
        let PortableApiEntityRefV1::Declaration(target) = &mut invalid.references[index].target else {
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
    let mut reverse_references = section.clone();
    reverse_reference_interning_order(&mut reverse_references);
    assert_eq!(
        bytes,
        reverse_references.encode().unwrap(),
        "reference discovery order must not affect canonical indexes or bytes"
    );
    let mut bad_target = section.clone();
    bad_target.relationships[0].target_entity = declaration_entity("collections", "Array");
    let error = bad_target.encode().expect_err("local target route must match its stable identity");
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
fn rich_presentation_matrix_round_trips_every_entity_and_signature_role() {
    let owner = declaration("matrix", "Widget");
    let variant = StableVariantRef {
        owner: owner.clone(),
        selector: "Some".into(),
    };
    let domain = StableStaticDomainDeclarationRef::Associated(StableAssociatedStaticDomainDeclarationRef {
        owner: owner.clone(),
        name: "Kind".into(),
    });
    let callable = StableCallableRef {
        owner: StableCallableOwnerRef::Conformance(StableImplRef {
            module: module("matrix"),
            local_id: 7,
        }),
        side: StableDispatchSide::Class,
        selector: "build(_)".into(),
    };
    let entities = vec![
        PortableApiEntityRefV1::Module(module("matrix")),
        PortableApiEntityRefV1::Declaration(owner.clone()),
        PortableApiEntityRefV1::Metaclass(owner.clone()),
        PortableApiEntityRefV1::Callable(callable.clone()),
        PortableApiEntityRefV1::Field(StableFieldRef {
            owner: owner.clone(),
            side: StableDispatchSide::Class,
            name: "shared".into(),
        }),
        PortableApiEntityRefV1::DataComponent(StableDataComponentRef {
            owner: owner.clone(),
            index: 2,
        }),
        PortableApiEntityRefV1::Variant(variant.clone()),
        PortableApiEntityRefV1::VariantField(StableVariantFieldRef {
            variant: variant.clone(),
            index: 1,
        }),
        PortableApiEntityRefV1::AssociatedType {
            owner: owner.clone(),
            name: "Item".into(),
        },
        PortableApiEntityRefV1::TypeMember(StableTypeMemberRef {
            owner: owner.clone(),
            selector: "Element".into(),
        }),
        PortableApiEntityRefV1::TypeParameter {
            owner: PortableApiBinderOwnerV1::Declaration(owner.clone()),
            index: 0,
        },
        PortableApiEntityRefV1::TypeParameter {
            owner: PortableApiBinderOwnerV1::Callable(callable),
            index: 1,
        },
        PortableApiEntityRefV1::StaticDomain(StableStaticDomainDeclarationRef::Nominal(owner.clone())),
        PortableApiEntityRefV1::StaticCase {
            domain,
            selector: "Kind::Fast".into(),
        },
        PortableApiEntityRefV1::ModuleBinding {
            module: module("matrix"),
            name: "COUNT".into(),
        },
        PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Any),
        PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Never),
        PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Unit),
        PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Dynamic),
        PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Type),
    ];
    let mut references: Vec<_> = entities
        .into_iter()
        .map(|target| {
            let kind = match &target {
                PortableApiEntityRefV1::Module(_) | PortableApiEntityRefV1::ModuleBinding { .. } => PortableApiReferenceKindV1::Module,
                PortableApiEntityRefV1::Declaration(_) => PortableApiReferenceKindV1::Declaration,
                PortableApiEntityRefV1::Metaclass(_) => PortableApiReferenceKindV1::Type,
                PortableApiEntityRefV1::TypeParameter { .. } => PortableApiReferenceKindV1::TypeParameter,
                PortableApiEntityRefV1::Foundation(_) => PortableApiReferenceKindV1::Foundation,
                _ => PortableApiReferenceKindV1::Member,
            };
            api_reference(target, "display", "matrix.display", kind)
        })
        .collect();
    references.sort_unstable_by(|left, right| left.target.cmp(&right.target));

    let mut elements = vec![PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration)];
    for role in [
        PortableApiTokenRoleV1::Keyword,
        PortableApiTokenRoleV1::Declaration,
        PortableApiTokenRoleV1::NominalType,
        PortableApiTokenRoleV1::TypeParameter,
        PortableApiTokenRoleV1::Kind,
        PortableApiTokenRoleV1::Member,
        PortableApiTokenRoleV1::Receiver,
        PortableApiTokenRoleV1::Parameter,
        PortableApiTokenRoleV1::Mutability,
        PortableApiTokenRoleV1::Operator,
        PortableApiTokenRoleV1::Punctuation,
        PortableApiTokenRoleV1::Literal,
        PortableApiTokenRoleV1::Text,
    ] {
        elements.push(PortableApiSignatureElementV1::Atom {
            role,
            text: format!("{role:?}").into(),
            reference: None,
            anchor: None,
        });
    }
    for role in [
        PortableApiGroupRoleV1::GenericParameters,
        PortableApiGroupRoleV1::Parameters,
        PortableApiGroupRoleV1::ReturnType,
        PortableApiGroupRoleV1::WhereClause,
        PortableApiGroupRoleV1::Constraint,
        PortableApiGroupRoleV1::Member,
    ] {
        elements.push(PortableApiSignatureElementV1::GroupStart(role));
        elements.push(PortableApiSignatureElementV1::Break { flat: " ".into() });
        elements.push(PortableApiSignatureElementV1::GroupEnd);
    }
    elements.push(PortableApiSignatureElementV1::GroupEnd);
    let section = PresentationSectionV1::new(DocumentationRetentionV1::Public, DocumentationCoverageV1::default(), Vec::new()).with_references(references);
    let mut section = section;
    section.signatures.push(PortableApiSignature {
        id: "matrix".into(),
        elements: elements.into_boxed_slice(),
    });
    let bytes = section.encode().unwrap();
    assert_eq!(decode(&bytes).unwrap().encode().unwrap(), bytes);
}

#[test]
fn rich_presentation_matrix_round_trips_symbol_member_and_relationship_vocabularies() {
    let widget = declaration("collections", "Widget");
    let widget_entity = PortableApiEntityRefV1::Declaration(widget.clone());
    let field = |side, name: &str| {
        PortableApiEntityRefV1::Field(StableFieldRef {
            owner: widget.clone(),
            side,
            name: name.into(),
        })
    };
    let callable = |side, selector: &str| {
        PortableApiEntityRefV1::Callable(StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(widget.clone()),
            side,
            selector: selector.into(),
        })
    };
    let mut widget_members = vec![
        api_member(
            field(StableDispatchSide::Instance, "value"),
            Some(widget_entity.clone()),
            "value:field",
            "value",
            PortableApiMemberKindV1::InstanceField,
            Some(StableDispatchSide::Instance),
            Some(PortableApiMutabilityV1::Immutable),
        ),
        api_member(
            field(StableDispatchSide::Class, "shared"),
            Some(widget_entity.clone()),
            "shared:class-field",
            "shared",
            PortableApiMemberKindV1::ClassField,
            Some(StableDispatchSide::Class),
            Some(PortableApiMutabilityV1::Mutable),
        ),
        api_member(
            callable(StableDispatchSide::Class, "new(_)"),
            Some(widget_entity.clone()),
            "new:class",
            "new",
            PortableApiMemberKindV1::Constructor,
            Some(StableDispatchSide::Class),
            None,
        ),
        api_member(
            callable(StableDispatchSide::Class, "make(_)"),
            Some(widget_entity.clone()),
            "make:class",
            "make",
            PortableApiMemberKindV1::Method,
            Some(StableDispatchSide::Class),
            None,
        ),
        api_member(
            callable(StableDispatchSide::Instance, "+(_)"),
            Some(widget_entity.clone()),
            "operator:add",
            "+",
            PortableApiMemberKindV1::Operator,
            Some(StableDispatchSide::Instance),
            None,
        ),
        api_member(
            callable(StableDispatchSide::Instance, "get value"),
            Some(widget_entity.clone()),
            "value:getter",
            "value",
            PortableApiMemberKindV1::Property,
            Some(StableDispatchSide::Instance),
            None,
        ),
        api_member(
            PortableApiEntityRefV1::TypeMember(StableTypeMemberRef {
                owner: widget.clone(),
                selector: "Element".into(),
            }),
            Some(widget_entity.clone()),
            "Element:type-member",
            "Element",
            PortableApiMemberKindV1::TypeMember,
            None,
            None,
        ),
        api_member(
            PortableApiEntityRefV1::StaticCase {
                domain: StableStaticDomainDeclarationRef::Nominal(widget.clone()),
                selector: "Kind::Fast".into(),
            },
            Some(widget_entity.clone()),
            "Kind.Fast:static-case",
            "Fast",
            PortableApiMemberKindV1::StaticCase,
            None,
            None,
        ),
    ];
    widget_members[0].type_provenance = Some(PortableApiTypeProvenanceV1::CompilerInferred);
    widget_members[0].flags.is_native = true;
    widget_members[1].type_provenance = Some(PortableApiTypeProvenanceV1::Dynamic);
    widget_members[1].flags.is_abstract = true;
    widget_members[2].type_provenance = Some(PortableApiTypeProvenanceV1::Declared);
    widget_members[3].type_provenance = Some(PortableApiTypeProvenanceV1::TrustedNative);
    widget_members[4].type_provenance = Some(PortableApiTypeProvenanceV1::Generated);
    widget_members[5].type_provenance = Some(PortableApiTypeProvenanceV1::Unknown);
    widget_members[6].flags.is_final = true;
    widget_members[7].flags.is_primitive = true;

    let (mut symbols, references) = class_surface(&["Widget"], widget_members);
    let product = declaration("matrix", "Point");
    let product_entity = PortableApiEntityRefV1::Declaration(product.clone());
    let component = api_member(
        PortableApiEntityRefV1::DataComponent(StableDataComponentRef {
            owner: product.clone(),
            index: 0,
        }),
        Some(product_entity.clone()),
        "x:component",
        "x",
        PortableApiMemberKindV1::DataComponent,
        None,
        Some(PortableApiMutabilityV1::Immutable),
    );
    symbols.push(api_symbol(
        product_entity,
        "matrix.Point",
        "Point",
        PortableApiSymbolKind::Data,
        PortableApiDeclarationShapeV1::DataProduct,
        vec![component],
    ));

    let sum = declaration("matrix", "Option");
    let sum_entity = PortableApiEntityRefV1::Declaration(sum.clone());
    let variant = StableVariantRef {
        owner: sum.clone(),
        selector: "Some".into(),
    };
    let variant_entity = PortableApiEntityRefV1::Variant(variant.clone());
    let variant_member = api_member(
        variant_entity.clone(),
        Some(sum_entity.clone()),
        "Some:variant",
        "Some",
        PortableApiMemberKindV1::Variant,
        None,
        None,
    );
    let field_member = api_member(
        PortableApiEntityRefV1::VariantField(StableVariantFieldRef {
            variant: variant.clone(),
            index: 0,
        }),
        Some(variant_entity),
        "Some.value:field",
        "value",
        PortableApiMemberKindV1::VariantField,
        None,
        None,
    );
    symbols.push(api_symbol(
        sum_entity,
        "matrix.Option",
        "Option",
        PortableApiSymbolKind::Data,
        PortableApiDeclarationShapeV1::DataSum,
        vec![variant_member, field_member],
    ));

    let trait_owner = declaration("matrix", "Iterable");
    let trait_entity = PortableApiEntityRefV1::Declaration(trait_owner.clone());
    let associated = api_member(
        PortableApiEntityRefV1::AssociatedType {
            owner: trait_owner.clone(),
            name: "Item".into(),
        },
        Some(trait_entity.clone()),
        "Item:assoc",
        "Item",
        PortableApiMemberKindV1::AssociatedType,
        None,
        None,
    );
    symbols.push(api_symbol(
        trait_entity,
        "matrix.Iterable",
        "Iterable",
        PortableApiSymbolKind::Trait,
        PortableApiDeclarationShapeV1::Trait { refines: Box::new([]) },
        vec![associated],
    ));

    let module_entity = PortableApiEntityRefV1::Module(module("matrix"));
    symbols.push(api_symbol(
        module_entity,
        "matrix",
        "matrix",
        PortableApiSymbolKind::Module,
        PortableApiDeclarationShapeV1::Module,
        vec![],
    ));
    let alias = declaration("matrix", "Scalar");
    symbols.push(api_symbol(
        PortableApiEntityRefV1::Declaration(alias),
        "matrix.Scalar",
        "Scalar",
        PortableApiSymbolKind::TypeAlias,
        PortableApiDeclarationShapeV1::TypeAlias,
        vec![],
    ));
    let constant = PortableApiEntityRefV1::ModuleBinding {
        module: module("matrix"),
        name: "COUNT".into(),
    };
    symbols.push(api_symbol(
        constant,
        "matrix.COUNT",
        "COUNT",
        PortableApiSymbolKind::Constant,
        PortableApiDeclarationShapeV1::Constant,
        vec![],
    ));
    let function = PortableApiEntityRefV1::ModuleBinding {
        module: module("matrix"),
        name: "helper".into(),
    };
    symbols.push(api_symbol(
        function,
        "matrix.helper",
        "helper",
        PortableApiSymbolKind::Function,
        PortableApiDeclarationShapeV1::Function,
        vec![],
    ));

    let widget_meta = PortableApiEntityRefV1::Metaclass(widget.clone());
    let canonical_metaclass = PortableApiEntityRefV1::Declaration(declaration("object.metaclass", "Metaclass"));
    let edge_to = PortableApiEntityRefV1::Declaration(declaration("matrix", "External"));
    let mut relationships = Vec::new();
    for kind in [
        PortableApiRelationshipKind::Contains,
        PortableApiRelationshipKind::Inherits,
        PortableApiRelationshipKind::ConformsTo,
        PortableApiRelationshipKind::Refines,
        PortableApiRelationshipKind::Requires,
        PortableApiRelationshipKind::Implements,
        PortableApiRelationshipKind::Overrides,
    ] {
        relationships.push(PortableApiRelationship {
            source: "collections.Widget".into(),
            target: "matrix.External".into(),
            kind,
            source_entity: widget_entity.clone(),
            target_entity: edge_to.clone(),
        });
    }
    relationships.extend([
        PortableApiRelationship {
            source: "collections.Widget".into(),
            target: "collections.Widget.$class".into(),
            kind: PortableApiRelationshipKind::MetaclassOf,
            source_entity: widget_entity.clone(),
            target_entity: widget_meta.clone(),
        },
        PortableApiRelationship {
            source: "collections.Widget.$class".into(),
            target: "object.metaclass.Metaclass".into(),
            kind: PortableApiRelationshipKind::InstanceOf,
            source_entity: widget_meta,
            target_entity: canonical_metaclass,
        },
        PortableApiRelationship {
            source: "collections.Widget".into(),
            target: "Any".into(),
            kind: PortableApiRelationshipKind::Subtypes,
            source_entity: widget_entity,
            target_entity: PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Any),
        },
    ]);
    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        symbols,
        Vec::new(),
        relationships,
        Vec::new(),
    )
    .with_references(references);
    let bytes = section.encode().unwrap();
    let decoded = decode(&bytes).unwrap();
    assert_eq!(decoded.encode().unwrap(), bytes);
    let symbols = &decoded.symbols;
    assert!(symbols.iter().any(|symbol| symbol.kind == PortableApiSymbolKind::Metaclass));
    assert!(symbols.iter().any(|symbol| symbol.shape == PortableApiDeclarationShapeV1::DataProduct));
    assert!(symbols.iter().any(|symbol| symbol.shape == PortableApiDeclarationShapeV1::DataSum));
    assert_eq!(
        decoded
            .relationships
            .iter()
            .map(|relationship| relationship.kind)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        10
    );
    let kinds = symbols
        .iter()
        .flat_map(|symbol| symbol.members.iter().map(|member| member.kind))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(kinds.len(), 12);
    let widget = symbols.iter().find(|symbol| symbol.id.as_ref() == "collections.Widget").unwrap();
    assert_eq!(
        widget
            .members
            .iter()
            .find(|member| member.kind == PortableApiMemberKindV1::InstanceField)
            .unwrap()
            .type_provenance,
        Some(PortableApiTypeProvenanceV1::CompilerInferred)
    );
    assert!(
        widget
            .members
            .iter()
            .find(|member| member.kind == PortableApiMemberKindV1::ClassField)
            .unwrap()
            .flags
            .is_abstract
    );
}

#[test]
fn presentation_schema_rejects_unbalanced_signature_groups_and_stale_v1_layout() {
    let mut section = PresentationSectionV1::new(DocumentationRetentionV1::Public, DocumentationCoverageV1::default(), Vec::new());
    section.signatures.push(PortableApiSignature {
        id: "grouped".into(),
        elements: Box::new([
            PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration),
            PortableApiSignatureElementV1::Break { flat: " ".into() },
            PortableApiSignatureElementV1::GroupEnd,
        ]),
    });
    let bytes = section.encode().unwrap();
    let mut stale = bytes.clone();
    stale[..4].copy_from_slice(&1u32.to_le_bytes());
    assert!(decode(&stale).is_err(), "reduced schema-1 presentation layouts must fail closed");

    section.signatures[0].elements = Box::new([PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration)]);
    assert!(section.encode().is_err(), "unbalanced signature groups must be rejected before encoding");
    section.signatures[0].elements = Box::new([PortableApiSignatureElementV1::Break { flat: " ".into() }]);
    assert!(section.encode().is_err(), "a break outside a group must be rejected");
    let limits = ValidationLimits {
        max_signature_group_depth: 1,
        ..ValidationLimits::default()
    };
    section.signatures[0].elements = Box::new([
        PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration),
        PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Parameters),
        PortableApiSignatureElementV1::GroupEnd,
        PortableApiSignatureElementV1::GroupEnd,
    ]);
    assert!(section.validate(&limits).is_err(), "group-depth limits must be enforced");
}

#[test]
fn presentation_validator_rejects_duplicate_entities_bad_indexes_and_invalid_shapes() {
    let member = api_member(
        callable_entity("collections", "Widget", "read"),
        Some(declaration_entity("collections", "Widget")),
        "read:instance",
        "read",
        PortableApiMemberKindV1::Method,
        Some(StableDispatchSide::Instance),
        None,
    );
    let (symbols, references) = class_surface(&["Widget"], vec![member]);
    let base = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        symbols,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .with_references(references);

    let mut duplicate_symbol = base.clone();
    duplicate_symbol.symbols.push(duplicate_symbol.symbols[0].clone());
    assert!(duplicate_symbol.encode().is_err(), "duplicate symbol identities are rejected");

    let mut duplicate_member = base.clone();
    let class = duplicate_member
        .symbols
        .iter_mut()
        .find(|symbol| symbol.id.as_ref() == "collections.Widget")
        .unwrap();
    class.members = Box::new([class.members[0].clone(), class.members[0].clone()]);
    assert!(duplicate_member.encode().is_err(), "duplicate member identities are rejected");

    let mut duplicate_anchor = base.clone();
    let class = duplicate_anchor
        .symbols
        .iter_mut()
        .find(|symbol| symbol.id.as_ref() == "collections.Widget")
        .unwrap();
    let mut second = class.members[0].clone();
    let PortableApiEntityRefV1::Callable(callable) = &mut second.entity else {
        panic!("callable fixture");
    };
    callable.selector = "write".into();
    second.name = "write".into();
    class.members = Box::new([class.members[0].clone(), second]);
    assert!(duplicate_anchor.encode().is_err(), "duplicate owner anchors are rejected");

    let mut duplicate_reference = base.clone();
    duplicate_reference.references.push(duplicate_reference.references[0].clone());
    assert!(duplicate_reference.encode().is_err(), "duplicate typed reference targets are rejected");

    let mut invalid_storage = base.clone();
    let class = invalid_storage
        .symbols
        .iter_mut()
        .find(|symbol| symbol.id.as_ref() == "collections.Widget")
        .unwrap();
    class.members[0].kind = PortableApiMemberKindV1::InstanceField;
    class.members[0].entity = PortableApiEntityRefV1::Field(StableFieldRef {
        owner: declaration("collections", "Widget"),
        side: StableDispatchSide::Instance,
        name: "value".into(),
    });
    class.members[0].mutability = None;
    assert!(invalid_storage.encode().is_err(), "storage requires compiler-supplied mutability");

    let mut illegal_root = base.clone();
    let class = illegal_root
        .symbols
        .iter_mut()
        .find(|symbol| symbol.id.as_ref() == "collections.Widget")
        .unwrap();
    let PortableApiDeclarationShapeV1::Class {
        effective_superclass,
        superclass_origin,
        ..
    } = &mut class.shape
    else {
        panic!("class shape");
    };
    *effective_superclass = None;
    *superclass_origin = PortableApiSuperclassOriginV1::Root;
    assert!(illegal_root.encode().is_err(), "only Object may have Root shape");

    let mut invalid_metaclass = base.clone();
    let object = PortableApiEntityRefV1::Declaration(declaration("core", "Object"));
    let object_index = invalid_metaclass
        .references
        .binary_search_by(|reference| reference.target.cmp(&object))
        .unwrap() as u32;
    let meta = invalid_metaclass
        .symbols
        .iter_mut()
        .find(|symbol| symbol.kind == PortableApiSymbolKind::Metaclass)
        .unwrap();
    let PortableApiDeclarationShapeV1::Metaclass { instance_class, .. } = &mut meta.shape else {
        panic!("metaclass shape");
    };
    *instance_class = object_index;
    assert!(invalid_metaclass.encode().is_err(), "metaclass instance target must be its paired class");

    let mut invalid_reference = base;
    invalid_reference.signatures.push(PortableApiSignature {
        id: "bad-reference".into(),
        elements: Box::new([PortableApiSignatureElementV1::Atom {
            role: PortableApiTokenRoleV1::NominalType,
            text: "Missing".into(),
            reference: Some(u32::MAX),
            anchor: None,
        }]),
    });
    assert!(invalid_reference.encode().is_err(), "out-of-range typed reference indexes are rejected");
}

#[test]
fn presentation_decoder_fails_closed_on_unknown_entity_member_and_relationship_tags() {
    let target = declaration_entity("wire", "Target");
    let reference_section = PresentationSectionV1::new(DocumentationRetentionV1::Public, DocumentationCoverageV1::default(), Vec::new())
        .with_references(vec![api_reference(target, "Target", "wire.Target", PortableApiReferenceKindV1::Declaration)]);
    let mut unknown_entity = reference_section.encode().unwrap();
    unknown_entity[21] = 0xff;
    assert!(decode(&unknown_entity).is_err(), "unknown entity tags must fail closed");

    let member = api_member(
        callable_entity("collections", "Widget", "read"),
        Some(declaration_entity("collections", "Widget")),
        "wire-member-anchor-unique",
        "wire-member-name-unique",
        PortableApiMemberKindV1::Method,
        Some(StableDispatchSide::Instance),
        None,
    );
    let (symbols, references) = class_surface(&["Widget"], vec![member]);
    let member_section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        symbols,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .with_references(references);
    let mut unknown_member = member_section.encode().unwrap();
    let anchor = b"wire-member-anchor-unique";
    let anchor_start = unknown_member.windows(anchor.len()).position(|window| window == anchor).unwrap();
    let kind_offset = anchor_start + anchor.len() + 4 + b"wire-member-name-unique".len();
    unknown_member[kind_offset] = 0xff;
    assert!(decode(&unknown_member).is_err(), "unknown member-kind tags must fail closed");

    let (symbols, references) = class_surface(&["Widget"], Vec::new());
    let source_entity = declaration_entity("collections", "Widget");
    let relationship = PortableApiRelationship {
        source: "collections.Widget".into(),
        target: "route-marker-0001".into(),
        kind: PortableApiRelationshipKind::Inherits,
        source_entity,
        target_entity: declaration_entity("external", "Target"),
    };
    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        symbols,
        Vec::new(),
        vec![relationship],
        Vec::new(),
    )
    .with_references(references);
    let mut unknown_relationship = section.encode().unwrap();
    let target_route = b"route-marker-0001";
    let target_start = unknown_relationship
        .windows(target_route.len())
        .position(|window| window == target_route)
        .unwrap();
    unknown_relationship[target_start + target_route.len()] = 0xff;
    assert!(decode(&unknown_relationship).is_err(), "unknown relationship-kind tags must fail closed");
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
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .with_references(vec![api_reference(
        first.clone(),
        "Vector",
        "collections.Vector",
        PortableApiReferenceKindV1::Declaration,
    )]);
    let mut projects = std::collections::BTreeSet::new();
    section.collect_external_projects(&mut projects).unwrap();
    assert!(projects.contains(&package(1)), "API identities participate in package dependency closure");
}

#[test]
fn presentation_type_graph_roots_are_bound_to_retained_owners() {
    let owner = declaration_entity("collections", "Vector");
    let (mut symbols, references) = class_surface(&["Vector"], Vec::new());
    let mut section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1::default(),
        std::mem::take(&mut symbols),
        vec![],
        vec![],
        vec![],
    )
    .with_references(references);
    section.type_graph = Some(TypeGraphV1 {
        types: vec![TypeEntryV1 {
            kind: ArtifactKindId(0),
            form: TypeV1::Nominal {
                declaration: declaration("collections", "Vector"),
            },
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
    });
    section.type_roots.push(SignatureTypeRootV1 {
        owner: owner.clone(),
        role: SignatureRootRoleV1::Superclass,
        ordinal: 0,
        value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
    });
    section.type_roots.push(SignatureTypeRootV1 {
        owner: declaration_entity("collections", "Vector"),
        role: SignatureRootRoleV1::GenericKind,
        ordinal: 0,
        value: SignatureGraphRefV1::Kind(ArtifactKindId(0)),
    });
    let callable = callable_entity("collections", "Vector", "get");
    let vector_index = section.symbols.iter().position(|symbol| symbol.id.as_ref() == "collections.Vector").unwrap();
    section.symbols[vector_index].members = Box::new([api_member(
        callable.clone(),
        Some(owner.clone()),
        "get",
        "get",
        PortableApiMemberKindV1::Method,
        Some(StableDispatchSide::Instance),
        None,
    )]);
    for role in [SignatureRootRoleV1::ParameterDeclared, SignatureRootRoleV1::ParameterContract] {
        section.type_roots.push(SignatureTypeRootV1 {
            owner: callable.clone(),
            role,
            ordinal: 0,
            value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
        });
        section.type_facts.push(SignatureTypeFactV1 {
            owner: callable.clone(),
            role,
            ordinal: 0,
            knowledge: SignatureFactKnowledgeV1::Declared {
                state: SignatureTypeStateV1::Canonical,
                basis: SignatureDeclaredBasisV1::SourceAnnotation,
            },
        });
    }
    section.parameters.push(SignatureParameterV1 {
        owner: callable,
        ordinal: 0,
        local_name: "index".into(),
        external_label: Some("at".into()),
        rest: SignatureRestModeV1::None,
        contract: SignatureParameterContractV1::Fixed,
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
    let dependency = StableProjectRef::Package {
        package: "graph-dependency".into(),
        version: "1".into(),
        artifact_fingerprint: Fingerprint128::ZERO,
    };
    let local = module("collections").project;
    let mut external = section.clone();
    let TypeV1::Nominal { declaration: target } = &mut external.type_graph.as_mut().unwrap().types[0].form else {
        panic!("nominal type");
    };
    target.module.project = dependency.clone();
    assert!(external.validate_project_admission(|project| project == &local).is_err());
    assert!(
        external
            .validate_project_admission(|project| project == &local || project == &dependency)
            .is_ok()
    );
    let mut projects = std::collections::BTreeSet::new();
    external.collect_external_projects(&mut projects).unwrap();
    assert!(projects.contains(&dependency));
    let mut constrained = section.clone();
    let owner = declaration_entity("collections", "Vector");
    constrained.type_roots.push(SignatureTypeRootV1 {
        owner: owner.clone(),
        role: SignatureRootRoleV1::Constraint,
        ordinal: 0,
        value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
    });
    constrained.constraints.push(SignatureConstraintV1 {
        owner,
        ordinal: 0,
        kind: SignatureConstraintKindV1::Conforms {
            subject: SignatureConstraintTermV1::Inference,
            trait_owner: declaration("collections", "Shape"),
            arguments: vec![0],
        },
    });
    assert!(decode(&constrained.encode().unwrap()).is_ok());
    let mut missing = constrained.clone();
    missing.type_roots.retain(|root| root.role != SignatureRootRoleV1::Constraint);
    assert!(missing.encode().is_err());
    let mut duplicate = constrained.clone();
    let SignatureConstraintKindV1::Conforms { arguments, .. } = &mut duplicate.constraints[0].kind else {
        panic!("conformance constraint");
    };
    arguments.push(0);
    assert!(duplicate.encode().is_err());
    let mut external_constraint = constrained;
    let SignatureConstraintKindV1::Conforms { trait_owner, .. } = &mut external_constraint.constraints[0].kind else {
        panic!("conformance constraint");
    };
    trait_owner.module.project = dependency.clone();
    assert!(external_constraint.validate_project_admission(|project| project == &local).is_err());
    assert!(
        external_constraint
            .validate_project_admission(|project| project == &local || project == &dependency)
            .is_ok()
    );
    let mut unknown = section.clone();
    unknown.type_roots.retain(|root| root.role != SignatureRootRoleV1::ParameterDeclared);
    unknown.type_facts[0].knowledge = SignatureFactKnowledgeV1::Declared {
        state: SignatureTypeStateV1::Unknown {
            reason: SignatureUnknownReasonV1::UnderconstrainedTypeVariable,
        },
        basis: SignatureDeclaredBasisV1::SourceAnnotation,
    };
    assert_eq!(decode(&unknown.encode().unwrap()).unwrap(), unknown);
    let mut inferred = section.clone();
    let callable = inferred.parameters[0].owner.clone();
    inferred.type_roots.push(SignatureTypeRootV1 {
        owner: callable.clone(),
        role: SignatureRootRoleV1::ReturnResolved,
        ordinal: 0,
        value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
    });
    inferred.type_facts.push(SignatureTypeFactV1 {
        owner: callable,
        role: SignatureRootRoleV1::ReturnResolved,
        ordinal: 0,
        knowledge: SignatureFactKnowledgeV1::Inferred {
            state: SignatureTypeStateV1::Canonical,
            status: Some(SignatureEvidenceStatusV1::Established),
            origin: Some(SignatureEvidenceOriginV1::Flow),
        },
    });
    assert!(decode(&inferred.encode().unwrap()).is_ok());
    if let SignatureFactKnowledgeV1::Inferred { origin, .. } = &mut inferred.type_facts.last_mut().unwrap().knowledge {
        *origin = None;
    }
    assert!(inferred.encode().is_err());
    let mut bad = section.clone();
    bad.type_facts[0].knowledge = SignatureFactKnowledgeV1::Declared {
        state: SignatureTypeStateV1::Inference,
        basis: SignatureDeclaredBasisV1::SourceAnnotation,
    };
    assert!(bad.encode().is_err());
    let mut bad = section.clone();
    bad.parameters[0].rest = SignatureRestModeV1::Positional;
    assert!(bad.encode().is_err());
    let mut bad = section.clone();
    bad.type_roots[0].value = SignatureGraphRefV1::Kind(ArtifactKindId(0));
    assert!(bad.encode().is_err());
    let mut bad = section.clone();
    bad.type_roots[0].role = SignatureRootRoleV1::ParameterDeclared;
    assert!(bad.encode().is_err());
    let mut bad = section.clone();
    bad.type_roots[0].value = SignatureGraphRefV1::Type(ArtifactTypeId(1));
    assert!(bad.encode().is_err());
    let mut bad = section.clone();
    bad.type_roots[0].owner = declaration_entity("collections", "Missing");
    assert!(bad.encode().is_err());
    let mut bad = section.clone();
    bad.type_roots.push(bad.type_roots[0].clone());
    assert!(bad.encode().is_err());
    let mut lambda = section.clone();
    let graph = lambda.type_graph.as_mut().unwrap();
    graph.scoped.push(ScopedTypeV1::Bound { depth: 0, index: 0 });
    graph.lambdas.push(LambdaV1 {
        parameter_kinds: vec![ArtifactKindId(0)],
        parameter_modes: vec![ParameterModeV1::Single],
        body: ArtifactScopedTypeId(0),
        result_kind: ArtifactKindId(0),
    });
    lambda.type_roots[0].role = SignatureRootRoleV1::Alias;
    lambda.type_roots[0].value = SignatureGraphRefV1::Lambda(ArtifactTypeLambdaId(0));
    assert!(decode(&lambda.encode().unwrap()).is_ok());
    lambda.type_graph.as_mut().unwrap().scoped[0] = ScopedTypeV1::Bound { depth: 1, index: 0 };
    assert!(lambda.encode().is_err());
    let mut bad = section;
    bad.type_graph = None;
    assert!(bad.encode().is_err());
}
