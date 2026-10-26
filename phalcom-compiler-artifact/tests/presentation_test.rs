//! Round-trip, ordering, and rejection tests for the `PRESENTATION` section codec.

use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_compiler_artifact::presentation::PortableApiReferenceKindV1;
use phalcom_compiler_artifact::presentation::{
    DocumentationCoverageV1, DocumentationRetentionV1, PortableApiDeclarationShapeV1, PortableApiFoundationV1, PortableApiGroupRoleV1, PortableApiMember,
    PortableApiMemberFlagsV1, PortableApiMemberKindV1, PortableApiMutabilityV1, PortableApiReferenceV1, PortableApiRelationship, PortableApiRelationshipKind,
    PortableApiSignature, PortableApiSignatureElementV1, PortableApiSignatureShapeV1, PortableApiSuperclassOriginV1, PortableApiSymbol, PortableApiSymbolKind,
    PortableApiTargetV1, PortableApiTokenRoleV1, PortableApiTypeProvenanceV1, PortableApiVisibility, PortableDocDirectiveV1, PortableDocExampleModeV1,
    PortableDocExampleV1, PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1, PresentationSectionV1,
};
use phalcom_type_meta::allocation::AllocationBudget;
use phalcom_type_meta::identity::{
    StableAssociatedStaticDomainDeclarationRef, StableCallableOwnerRef, StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableDispatchSide,
    StableFieldRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef, StableTypeMemberRef, StableVariantFieldRef, StableVariantRef,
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

fn sample_section_for_round_trip() -> PresentationSectionV1 {
    let mut refs = vec![
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Declaration(declaration("collections", "Collection")),
            display_name: "Collection".into(),
            qualified_name: "collections.Collection".into(),
            kind: PortableApiReferenceKindV1::Trait,
        },
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Declaration(declaration("collections", "Iterable")),
            display_name: "Iterable".into(),
            qualified_name: "collections.Iterable".into(),
            kind: PortableApiReferenceKindV1::Trait,
        },
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Declaration(declaration("collections", "Sequence")),
            display_name: "Sequence".into(),
            qualified_name: "collections.Sequence".into(),
            kind: PortableApiReferenceKindV1::Class,
        },
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Declaration(declaration("collections", "Vector")),
            display_name: "Vector".into(),
            qualified_name: "collections.Vector".into(),
            kind: PortableApiReferenceKindV1::Class,
        },
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Declaration(declaration("core", "Class")),
            display_name: "Class".into(),
            qualified_name: "core.Class".into(),
            kind: PortableApiReferenceKindV1::Class,
        },
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Metaclass(declaration("collections", "Vector")),
            display_name: "Vector class".into(),
            qualified_name: "collections.Vector class".into(),
            kind: PortableApiReferenceKindV1::Metaclass,
        },
        PortableApiReferenceV1 {
            target: PortableApiTargetV1::Foundation(PortableApiFoundationV1::Any),
            display_name: "Any".into(),
            qualified_name: "Any".into(),
            kind: PortableApiReferenceKindV1::Foundation,
        },
    ];
    refs.sort();

    let symbols = vec![
        PortableApiSymbol {
            id: "collections.Vector".into(),
            module: Box::new(["collections".into()]),
            name: "Vector".into(),
            kind: PortableApiSymbolKind::Class,
            shape: PortableApiDeclarationShapeV1::Class {
                effective_superclass: Some(2),
                superclass_origin: PortableApiSuperclassOriginV1::Explicit,
                metaclass: 5,
            },
            visibility: PortableApiVisibility::Public,
            documented: true,
            signature_id: Some("sig:Vector".into()),
            summary: Some("A persistent indexed vector.".into()),
            body_markdown: Some("Vectors provide efficient indexing.".into()),
            members: Box::new([
                PortableApiMember {
                    id: PortableApiTargetV1::Field(StableFieldRef {
                        owner: declaration("collections", "Vector"),
                        side: StableDispatchSide::Instance,
                        name: "_len".into(),
                    }),
                    anchor: "_len".into(),
                    name: "_len".into(),
                    kind: PortableApiMemberKindV1::InstanceField,
                    dispatch_side: Some(PortableDocMemberSideV1::Instance),
                    mutability: Some(PortableApiMutabilityV1::Mutable),
                    parent: None,
                    signature_id: Some("sig:struct_sig".into()),
                    type_provenance: Some(PortableApiTypeProvenanceV1::Declared),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1::default(),
                    summary: None,
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::Field(StableFieldRef {
                        owner: declaration("collections", "Vector"),
                        side: StableDispatchSide::Class,
                        name: "capacity".into(),
                    }),
                    anchor: "capacity".into(),
                    name: "capacity".into(),
                    kind: PortableApiMemberKindV1::ClassField,
                    dispatch_side: Some(PortableDocMemberSideV1::Class),
                    mutability: Some(PortableApiMutabilityV1::Immutable),
                    parent: None,
                    signature_id: None,
                    type_provenance: Some(PortableApiTypeProvenanceV1::CompilerInferred),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1 {
                        is_abstract: false,
                        is_final: false,
                        is_native: false,
                        is_primitive: false,
                    },
                    summary: None,
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::Callable(StableCallableRef {
                        owner: StableCallableOwnerRef::Declaration(declaration("collections", "Vector")),
                        side: StableDispatchSide::Instance,
                        selector: "get(_) -> T".into(),
                    }),
                    anchor: "get".into(),
                    name: "get".into(),
                    kind: PortableApiMemberKindV1::Method,
                    dispatch_side: Some(PortableDocMemberSideV1::Instance),
                    mutability: None,
                    parent: None,
                    signature_id: Some("sig:Vector#get".into()),
                    type_provenance: Some(PortableApiTypeProvenanceV1::Declared),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1 {
                        is_abstract: false,
                        is_final: true,
                        is_native: true,
                        is_primitive: false,
                    },
                    summary: Some("Returns element at index.".into()),
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::DataComponent(StableDataComponentRef {
                        owner: declaration("collections", "Vector"),
                        index: 0,
                    }),
                    anchor: "item".into(),
                    name: "item".into(),
                    kind: PortableApiMemberKindV1::DataComponent,
                    dispatch_side: None,
                    mutability: Some(PortableApiMutabilityV1::Immutable),
                    parent: None,
                    signature_id: None,
                    type_provenance: Some(PortableApiTypeProvenanceV1::Declared),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1::default(),
                    summary: None,
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::Variant(StableVariantRef {
                        owner: declaration("collections", "Vector"),
                        selector: "Empty".into(),
                    }),
                    anchor: "Empty".into(),
                    name: "Empty".into(),
                    kind: PortableApiMemberKindV1::Variant,
                    dispatch_side: None,
                    mutability: None,
                    parent: None,
                    signature_id: None,
                    type_provenance: None,
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1::default(),
                    summary: None,
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::VariantField(StableVariantFieldRef {
                        variant: StableVariantRef {
                            owner: declaration("collections", "Vector"),
                            selector: "Empty".into(),
                        },
                        index: 0,
                    }),
                    anchor: "Empty.0".into(),
                    name: "0".into(),
                    kind: PortableApiMemberKindV1::VariantField,
                    dispatch_side: None,
                    mutability: None,
                    parent: Some(PortableApiTargetV1::Variant(StableVariantRef {
                        owner: declaration("collections", "Vector"),
                        selector: "Empty".into(),
                    })),
                    signature_id: None,
                    type_provenance: Some(PortableApiTypeProvenanceV1::Declared),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1::default(),
                    summary: None,
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::AssociatedType {
                        owner: declaration("collections", "Vector"),
                        name: "Item".into(),
                    },
                    anchor: "Item".into(),
                    name: "Item".into(),
                    kind: PortableApiMemberKindV1::AssociatedType,
                    dispatch_side: None,
                    mutability: None,
                    parent: None,
                    signature_id: Some("sig:type_expr".into()),
                    type_provenance: Some(PortableApiTypeProvenanceV1::Declared),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1::default(),
                    summary: None,
                    body_markdown: None,
                },
                PortableApiMember {
                    id: PortableApiTargetV1::TypeMember(StableTypeMemberRef {
                        owner: declaration("collections", "Vector"),
                        selector: "SelfItem".into(),
                    }),
                    anchor: "SelfItem".into(),
                    name: "SelfItem".into(),
                    kind: PortableApiMemberKindV1::TypeMember,
                    dispatch_side: None,
                    mutability: None,
                    parent: None,
                    signature_id: None,
                    type_provenance: Some(PortableApiTypeProvenanceV1::Declared),
                    deprecated: None,
                    flags: PortableApiMemberFlagsV1::default(),
                    summary: None,
                    body_markdown: None,
                },
            ]),
        },
        PortableApiSymbol {
            id: "core.Object".into(),
            module: Box::new(["core".into()]),
            name: "Object".into(),
            kind: PortableApiSymbolKind::Class,
            shape: PortableApiDeclarationShapeV1::Class {
                effective_superclass: None,
                superclass_origin: PortableApiSuperclassOriginV1::Root,
                metaclass: 4,
            },
            visibility: PortableApiVisibility::Public,
            documented: true,
            signature_id: None,
            summary: Some("Root class.".into()),
            body_markdown: None,
            members: Box::new([]),
        },
        PortableApiSymbol {
            id: "collections.CustomTrait".into(),
            module: Box::new(["collections".into()]),
            name: "CustomTrait".into(),
            kind: PortableApiSymbolKind::Trait,
            shape: PortableApiDeclarationShapeV1::Trait { refines: Box::new([1]) },
            visibility: PortableApiVisibility::Public,
            documented: true,
            signature_id: None,
            summary: None,
            body_markdown: None,
            members: Box::new([]),
        },
        PortableApiSymbol {
            id: "collections.Point".into(),
            module: Box::new(["collections".into()]),
            name: "Point".into(),
            kind: PortableApiSymbolKind::Data,
            shape: PortableApiDeclarationShapeV1::DataProduct,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            members: Box::new([]),
        },
        PortableApiSymbol {
            id: "collections.Result".into(),
            module: Box::new(["collections".into()]),
            name: "Result".into(),
            kind: PortableApiSymbolKind::Data,
            shape: PortableApiDeclarationShapeV1::DataSum,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            members: Box::new([]),
        },
        PortableApiSymbol {
            id: "collections.Math".into(),
            module: Box::new(["collections".into()]),
            name: "Math".into(),
            kind: PortableApiSymbolKind::Module,
            shape: PortableApiDeclarationShapeV1::Module,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            members: Box::new([]),
        },
        PortableApiSymbol {
            id: "collections.Vector class".into(),
            module: Box::new(["collections".into()]),
            name: "Vector class".into(),
            kind: PortableApiSymbolKind::Metaclass,
            shape: PortableApiDeclarationShapeV1::Metaclass {
                instance_class: 3,
                effective_superclass: 4,
            },
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            members: Box::new([]),
        },
        PortableApiSymbol {
            id: "core.IntAlias".into(),
            module: Box::new(["core".into()]),
            name: "IntAlias".into(),
            kind: PortableApiSymbolKind::TypeAlias,
            shape: PortableApiDeclarationShapeV1::TypeAlias,
            visibility: PortableApiVisibility::Public,
            documented: false,
            signature_id: Some("sig:doc_summary".into()),
            summary: None,
            body_markdown: None,
            members: Box::new([]),
        },
    ];

    let signatures = vec![
        PortableApiSignature {
            id: "sig:Vector".into(),
            shape: PortableApiSignatureShapeV1::Declaration,
            elements: Box::new([
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::GenericParameters,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Keyword,
                    text: "class".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Break { flat: " ".into() },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Declaration,
                    text: "Vector".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: "<".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::TypeParameter,
                    text: "T".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: ">".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
            ]),
        },
        PortableApiSignature {
            id: "sig:Vector#get".into(),
            shape: PortableApiSignatureShapeV1::Callable,
            elements: Box::new([
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::Parameters,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Member,
                    text: "get".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: "(".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Parameter,
                    text: "index".into(),
                    reference: Some(6),
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: ":".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Operator,
                    text: "&".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Break { flat: " ".into() },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Literal,
                    text: "0".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Receiver,
                    text: "self".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Space,
                    text: " ".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Kind,
                    text: "Type".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::NominalType,
                    text: "Int".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Mutability,
                    text: "mut".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: ")".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::Result,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::NominalType,
                    text: "T".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::WhereClause,
                },
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::Constraint,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::NominalType,
                    text: "T".into(),
                    reference: Some(0),
                },
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::GroupEnd,
            ]),
        },
        PortableApiSignature {
            id: "sig:type_expr".into(),
            shape: PortableApiSignatureShapeV1::Storage,
            elements: Box::new([
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::GenericParameter,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::NominalType,
                    text: "Int".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
            ]),
        },
        PortableApiSignature {
            id: "sig:struct_sig".into(),
            shape: PortableApiSignatureShapeV1::Component,
            elements: Box::new([
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::Component,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Keyword,
                    text: "let".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
            ]),
        },
        PortableApiSignature {
            id: "sig:doc_summary".into(),
            shape: PortableApiSignatureShapeV1::Constraint,
            elements: Box::new([
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::Declaration,
                },
                PortableApiSignatureElementV1::GroupStart {
                    role: PortableApiGroupRoleV1::Parameter,
                },
                PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::Keyword,
                    text: "doc".into(),
                    reference: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::GroupEnd,
            ]),
        },
    ];

    let mut relationships = vec![
        PortableApiRelationship {
            source: PortableApiTargetV1::Declaration(declaration("collections", "Vector")),
            target: PortableApiTargetV1::Declaration(declaration("collections", "Sequence")),
            kind: PortableApiRelationshipKind::Inherits,
        },
        PortableApiRelationship {
            source: PortableApiTargetV1::Declaration(declaration("collections", "Vector")),
            target: PortableApiTargetV1::Declaration(declaration("collections", "Collection")),
            kind: PortableApiRelationshipKind::ConformsTo,
        },
        PortableApiRelationship {
            source: PortableApiTargetV1::Declaration(declaration("collections", "Vector")),
            target: PortableApiTargetV1::Declaration(declaration("collections", "Vector")),
            kind: PortableApiRelationshipKind::Contains,
        },
        PortableApiRelationship {
            source: PortableApiTargetV1::Declaration(declaration("collections", "Vector")),
            target: PortableApiTargetV1::Metaclass(declaration("collections", "Vector")),
            kind: PortableApiRelationshipKind::InstanceOf,
        },
        PortableApiRelationship {
            source: PortableApiTargetV1::Declaration(declaration("collections", "Collection")),
            target: PortableApiTargetV1::Declaration(declaration("collections", "Iterable")),
            kind: PortableApiRelationshipKind::Refines,
        },
    ];
    relationships.sort();

    PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        DocumentationCoverageV1 {
            documented_symbols: 4,
            total_symbols: 8,
        },
        refs,
        symbols,
        signatures,
        relationships,
        sample_records(),
    )
}

#[test]
fn at_pres_3_encode_decode_encode_byte_identical_round_trip() {
    let section = sample_section_for_round_trip();
    let bytes1 = section.encode().expect("encode presentation with api surface");
    let decoded = decode(&bytes1).expect("decode presentation with api surface");
    let bytes2 = decoded.encode().expect("re-encode presentation with api surface");

    assert_eq!(bytes1, bytes2, "encode -> decode -> encode must be byte-identical");
    assert_eq!(decoded.retention, DocumentationRetentionV1::Public);
    assert_eq!(decoded.coverage.documented_symbols, 4);
    assert_eq!(decoded.coverage.total_symbols, 8);
    assert_eq!(decoded.references, section.references);
    // Symbols and signatures are written in id order.
    let mut symbols = section.symbols.clone();
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    let mut signatures = section.signatures.clone();
    signatures.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(decoded.symbols, symbols);
    assert_eq!(decoded.signatures, signatures);
    assert_eq!(decoded.relationships, section.relationships);
    assert_eq!(decoded.records.len(), 4);
}

#[test]
fn at_pres_4_decoder_rejections() {
    let base = sample_section_for_round_trip();

    // 1. Unbalanced groups: GroupStart without GroupEnd
    let mut bad_groups = base.clone();
    bad_groups.signatures[0].elements = Box::new([
        PortableApiSignatureElementV1::GroupStart {
            role: PortableApiGroupRoleV1::GenericParameters,
        },
        PortableApiSignatureElementV1::Token {
            role: PortableApiTokenRoleV1::Keyword,
            text: "class".into(),
            reference: None,
        },
    ]);
    let err = decode(&bad_groups.encode().unwrap()).unwrap_err();
    assert!(format!("{err}").contains("unbalanced"), "expected unbalanced group error, got: {err}");

    // Extra GroupEnd
    let mut extra_close = base.clone();
    extra_close.signatures[0].elements = Box::new([PortableApiSignatureElementV1::GroupEnd]);
    let err = decode(&extra_close.encode().unwrap()).unwrap_err();
    assert!(format!("{err}").contains("unbalanced"), "expected unbalanced group error, got: {err}");

    // 2. Break outside a group
    let mut break_outside = base.clone();
    break_outside.signatures[0].elements = Box::new([PortableApiSignatureElementV1::Break { flat: " ".into() }]);
    let err = decode(&break_outside.encode().unwrap()).unwrap_err();
    assert!(
        format!("{err}").to_lowercase().contains("outside"),
        "expected break outside group error, got: {err}"
    );

    // 3. Out-of-range reference index
    let mut bad_ref = base.clone();
    bad_ref.signatures[0].elements = Box::new([
        PortableApiSignatureElementV1::GroupStart {
            role: PortableApiGroupRoleV1::GenericParameters,
        },
        PortableApiSignatureElementV1::Token {
            role: PortableApiTokenRoleV1::NominalType,
            text: "Foo".into(),
            reference: Some(999),
        },
        PortableApiSignatureElementV1::GroupEnd,
    ]);
    let err = decode(&bad_ref.encode().unwrap()).unwrap_err();
    assert!(format!("{err}").contains("out of range"), "expected out of range reference index, got: {err}");

    // 4. Duplicate anchors within a symbol
    let mut dup_anchor = base.clone();
    let mut members = dup_anchor.symbols[0].members.to_vec();
    members.push(members[0].clone());
    dup_anchor.symbols[0].members = members.into_boxed_slice();
    let err = decode(&dup_anchor.encode().unwrap()).unwrap_err();
    assert!(
        format!("{err}").contains("duplicate member anchor") || format!("{err}").contains("duplicate target definition"),
        "got: {err}"
    );

    // 5. Duplicate target definitions
    let mut dup_target = base.clone();
    dup_target.symbols.push(base.symbols[0].clone());
    let err = decode(&dup_target.encode().unwrap()).unwrap_err();
    assert!(
        format!("{err}").contains("duplicate target definition"),
        "expected duplicate target definition error, got: {err}"
    );

    // 6. Non-root class without superclass
    let mut non_root = base.clone();
    non_root.symbols[0].shape = PortableApiDeclarationShapeV1::Class {
        effective_superclass: None,
        superclass_origin: PortableApiSuperclassOriginV1::Explicit,
        metaclass: 6,
    };
    let err = decode(&non_root.encode().unwrap()).unwrap_err();
    assert!(format!("{err}").contains("effective superclass"), "expected superclass error, got: {err}");

    // 7. Group depth over limit
    let mut deep_groups = base.clone();
    let mut deep_elems = Vec::new();
    for _ in 0..33 {
        deep_elems.push(PortableApiSignatureElementV1::GroupStart {
            role: PortableApiGroupRoleV1::GenericParameters,
        });
    }
    for _ in 0..33 {
        deep_elems.push(PortableApiSignatureElementV1::GroupEnd);
    }
    deep_groups.signatures[0].elements = deep_elems.into_boxed_slice();
    let limits = ValidationLimits {
        max_signature_group_depth: 32,
        ..ValidationLimits::default()
    };
    let mut budget = AllocationBudget::new(8 * 1024 * 1024);
    let bytes = deep_groups.encode().unwrap();
    let err = PresentationSectionV1::decode_with_allocation_budget(&bytes, &limits, &mut budget).unwrap_err();
    assert!(
        format!("{err}").contains("depth") || format!("{err}").contains("limit"),
        "expected depth limit error, got: {err}"
    );
}

#[test]
fn at_pres_5_stale_artifact_rejection() {
    let mut stale_bytes = vec![0x01];
    stale_bytes.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    let err = decode(&stale_bytes).unwrap_err();
    assert!(!format!("{err}").is_empty(), "decode must return a clear diagnostic");

    let bad_schema = vec![0xfe, 0x00, 0x00, 0x00, 0x00];
    let err = decode(&bad_schema).unwrap_err();
    assert!(format!("{err}").contains("schema") || format!("{err}").contains("version"), "got: {err}");
}

#[test]
fn at_pres_7_collect_external_projects() {
    use std::collections::BTreeSet;

    let proj_ref = StableProjectRef::Builtin {
        namespace: "proj_ref".into(),
        version: "1".into(),
    };
    let proj_rel = StableProjectRef::Builtin {
        namespace: "proj_rel".into(),
        version: "1".into(),
    };
    let proj_owner = StableProjectRef::Builtin {
        namespace: "proj_owner".into(),
        version: "1".into(),
    };

    let decl_ref = StableDeclarationRef {
        module: StableModuleRef {
            project: proj_ref.clone(),
            path: Box::new(["m".into()]),
        },
        path: Box::new(["RefType".into()]),
    };
    let decl_rel = StableDeclarationRef {
        module: StableModuleRef {
            project: proj_rel.clone(),
            path: Box::new(["m".into()]),
        },
        path: Box::new(["RelType".into()]),
    };
    let decl_owner = StableDeclarationRef {
        module: StableModuleRef {
            project: proj_owner.clone(),
            path: Box::new(["m".into()]),
        },
        path: Box::new(["OwnerType".into()]),
    };

    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::All,
        DocumentationCoverageV1::default(),
        vec![PortableApiReferenceV1 {
            target: PortableApiTargetV1::Declaration(decl_ref),
            display_name: "RefType".into(),
            qualified_name: "m.RefType".into(),
            kind: PortableApiReferenceKindV1::Class,
        }],
        vec![],
        vec![],
        vec![PortableApiRelationship {
            source: PortableApiTargetV1::Declaration(decl_owner.clone()),
            target: PortableApiTargetV1::Declaration(decl_rel),
            kind: PortableApiRelationshipKind::Inherits,
        }],
        vec![record(PortableDocumentationOwnerV1::Declaration(decl_owner), "doc")],
    );

    let mut projects = BTreeSet::new();
    section.collect_external_projects(&mut projects);

    assert!(projects.contains(&proj_ref), "must contain project from reference target");
    assert!(projects.contains(&proj_rel), "must contain project from relationship target");
    assert!(projects.contains(&proj_owner), "must contain project from relationship source and record owner");
}

#[test]
fn at_pres_8_old_token_kinds_absent() {
    fn check_role(role: PortableApiTokenRoleV1) -> &'static str {
        match role {
            PortableApiTokenRoleV1::Keyword => "keyword",
            PortableApiTokenRoleV1::Declaration => "declaration",
            PortableApiTokenRoleV1::NominalType => "nominal_type",
            PortableApiTokenRoleV1::TypeParameter => "type_parameter",
            PortableApiTokenRoleV1::Kind => "kind",
            PortableApiTokenRoleV1::Member => "member",
            PortableApiTokenRoleV1::Receiver => "receiver",
            PortableApiTokenRoleV1::Parameter => "parameter",
            PortableApiTokenRoleV1::Mutability => "mutability",
            PortableApiTokenRoleV1::Operator => "operator",
            PortableApiTokenRoleV1::Punctuation => "punctuation",
            PortableApiTokenRoleV1::Literal => "literal",
            PortableApiTokenRoleV1::Space => "space",
        }
    }
    assert_eq!(check_role(PortableApiTokenRoleV1::Keyword), "keyword");
}
