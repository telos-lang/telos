//! Round-trip, ordering, and rejection tests for the `PRESENTATION` section codec.

use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_compiler_artifact::presentation::{
    DocumentationCoverageV1, DocumentationRetentionV1, PortableApiMember, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature,
    PortableApiSignatureToken, PortableApiSymbol, PortableApiSymbolKind, PortableApiTokenKind, PortableApiVisibility, PortableDocDirectiveV1,
    PortableDocExampleModeV1, PortableDocExampleV1, PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1,
    PortableDocumentationRecordV1, PresentationSectionV1,
};
use phalcom_type_meta::allocation::AllocationBudget;
use phalcom_type_meta::identity::{
    StableAssociatedStaticDomainDeclarationRef, StableDeclarationRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef,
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

#[test]
fn api_surface_round_trips_symbols_signatures_and_relationships() {
    let symbols = vec![PortableApiSymbol {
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

    let signatures = vec![PortableApiSignature {
        id: "sig:Vector".into(),
        tokens: Box::new([
            PortableApiSignatureToken {
                kind: PortableApiTokenKind::Keyword,
                text: "class".into(),
                target: None,
            },
            PortableApiSignatureToken {
                kind: PortableApiTokenKind::Identifier,
                text: "Vector".into(),
                target: Some("collections.Vector".into()),
            },
            PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: "<".into(),
                target: None,
            },
            PortableApiSignatureToken {
                kind: PortableApiTokenKind::TypeParameter,
                text: "Element".into(),
                target: None,
            },
            PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ">".into(),
                target: None,
            },
        ]),
    }];

    let relationships = vec![
        PortableApiRelationship {
            source: "collections.Vector".into(),
            target: "collections.Sequence".into(),
            kind: PortableApiRelationshipKind::Inherits,
        },
        PortableApiRelationship {
            source: "collections.Vector".into(),
            target: "collections.Collection".into(),
            kind: PortableApiRelationshipKind::ConformsTo,
        },
    ];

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
    let decoded = decode(&bytes).expect("decode presentation with api surface");

    assert_eq!(decoded.retention, DocumentationRetentionV1::Public);
    assert_eq!(decoded.coverage.documented_symbols, 1);
    assert_eq!(decoded.coverage.total_symbols, 1);
    assert_eq!(decoded.symbols, symbols);
    assert_eq!(decoded.signatures, signatures);
    assert_eq!(decoded.relationships, relationships);
    assert_eq!(decoded.records.len(), 4);
}
