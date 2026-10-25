//! Portable projection of compiler-owned documentation (`DOCS003.C4`).
//!
//! Converts between canonical [`DocumentationRecord`]s keyed by snapshot
//! identities and the source-free [`PortableDocumentationRecordV1`] images
//! stored in an artifact's `PRESENTATION` section. Portable records carry
//! stable identities only: no source ranges, no snapshot-local site ids
//! (`TLD-I7`), and no parameter ids that would require a signature table.

use std::collections::BTreeSet;

use phalcom_common::range::SourceRange;
use phalcom_common::selector::Selector;
use phalcom_compiler_artifact::presentation::{
    PortableDocDirectiveV1, PortableDocExampleModeV1, PortableDocExampleV1, PortableDocMemberSideV1, PortableDocReferenceV1,
    PortableDocumentationOwnerV1, PortableDocumentationRecordV1,
};
use phalcom_modules::ModuleId;
use phalcom_type_meta::identity::{StableAssociatedStaticDomainDeclarationRef, StableStaticDomainDeclarationRef, StableTypeMemberRef};
use telos_doc::{DocExampleMode, DocExampleSyntax, DocMemberSide, DocReferenceSyntax};

use crate::documentation::{
    DocumentationIndex, DocumentationOrigin, DocumentationOwnerId, DocumentationRecord, ResolvedDocDirective, ResolvedParameterDoc, ResolvedRaisesDoc,
    ResolvedReturnsDoc, ResolvedSeeDoc, ResolvedTypeParameterDoc,
};
use crate::identity::{
    AssociatedStaticDomainDeclarationId, DataComponentId, FieldId, StaticCaseId, StaticDomainDeclarationId, VariantFamilyId, VariantFieldId,
};
use crate::metadata::stable_identity::{
    StableIdentityContext, from_stable_callable, from_stable_declaration, from_stable_dispatch_side, from_stable_module, from_stable_variant,
    to_stable_callable_with_context, to_stable_data_component_with_context, to_stable_declaration_with_context, to_stable_field_with_context,
    to_stable_module_with_context, to_stable_variant_field_with_context, to_stable_variant_with_context,
};
use crate::traits::AssociatedTypeRequirementId;
use crate::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

/// Selector spelling that stands for [`TypeMemberSelector::Subscript`] in stable type-member refs.
const SUBSCRIPT_SELECTOR: &str = "[]";

/// Returns the module that lexically contains `owner`, if it has a portable one.
///
/// Source-site bindings have no module-level identity and return `None`.
pub fn owner_module(owner: &DocumentationOwnerId) -> Option<ModuleId> {
    Some(match owner {
        DocumentationOwnerId::Module(module) => module.clone(),
        DocumentationOwnerId::Declaration(declaration) => declaration.module.clone(),
        DocumentationOwnerId::Callable(callable) => match &callable.owner {
            crate::identity::CallableOwnerId::Declaration(declaration) => declaration.module.clone(),
            crate::identity::CallableOwnerId::Variant(variant) => variant.owner.module.clone(),
            crate::identity::CallableOwnerId::Conformance(implementation) => implementation.module.clone(),
        },
        DocumentationOwnerId::Field(field) => field.owner.module.clone(),
        DocumentationOwnerId::Variant(variant) => variant.owner.module.clone(),
        DocumentationOwnerId::VariantFamily(family) => family.owner.module.clone(),
        DocumentationOwnerId::VariantField(field) => field.variant.owner.module.clone(),
        DocumentationOwnerId::DataComponent(component) => component.owner.module.clone(),
        DocumentationOwnerId::StaticDomain(domain) => static_domain_declaration(domain).module.clone(),
        DocumentationOwnerId::StaticCase(case) => static_domain_declaration(&case.domain).module.clone(),
        DocumentationOwnerId::AssociatedType(requirement) => requirement.owner.module.clone(),
        DocumentationOwnerId::TypeMember(member) => member.owner.module.clone(),
        DocumentationOwnerId::Binding(_) => return None,
        DocumentationOwnerId::ModuleBinding(symbol) => symbol.module.clone(),
    })
}

/// Returns the top-level declaration name an owner belongs to, when it has one.
///
/// Used by retention filters to decide whether an owner sits under an exported
/// declaration. Module owners and bindings without a declaration return `None`.
pub fn owner_declaration_name(owner: &DocumentationOwnerId) -> Option<Box<str>> {
    Some(match owner {
        DocumentationOwnerId::Module(_) | DocumentationOwnerId::Binding(_) => return None,
        DocumentationOwnerId::Declaration(declaration) => declaration.name.clone(),
        DocumentationOwnerId::Callable(callable) => match &callable.owner {
            crate::identity::CallableOwnerId::Declaration(declaration) => declaration.name.clone(),
            crate::identity::CallableOwnerId::Variant(variant) => variant.owner.name.clone(),
            // Conformance bodies have no declaration of their own.
            crate::identity::CallableOwnerId::Conformance(_) => return None,
        },
        DocumentationOwnerId::Field(field) => field.owner.name.clone(),
        DocumentationOwnerId::Variant(variant) => variant.owner.name.clone(),
        DocumentationOwnerId::VariantFamily(family) => family.owner.name.clone(),
        DocumentationOwnerId::VariantField(field) => field.variant.owner.name.clone(),
        DocumentationOwnerId::DataComponent(component) => component.owner.name.clone(),
        DocumentationOwnerId::StaticDomain(domain) => static_domain_declaration(domain).name.clone(),
        DocumentationOwnerId::StaticCase(case) => static_domain_declaration(&case.domain).name.clone(),
        DocumentationOwnerId::AssociatedType(requirement) => requirement.owner.name.clone(),
        DocumentationOwnerId::TypeMember(member) => member.owner.name.clone(),
        DocumentationOwnerId::ModuleBinding(symbol) => symbol.name.clone(),
    })
}

fn static_domain_declaration(domain: &StaticDomainDeclarationId) -> &crate::identity::DeclarationId {
    match domain {
        StaticDomainDeclarationId::Nominal(declaration) => declaration,
        StaticDomainDeclarationId::Associated(associated) => &associated.owner,
    }
}

fn domain_to_stable(domain: &StaticDomainDeclarationId, context: &StableIdentityContext<'_>) -> StableStaticDomainDeclarationRef {
    match domain {
        StaticDomainDeclarationId::Nominal(declaration) => StableStaticDomainDeclarationRef::Nominal(to_stable_declaration_with_context(declaration, context)),
        StaticDomainDeclarationId::Associated(associated) => {
            StableStaticDomainDeclarationRef::Associated(StableAssociatedStaticDomainDeclarationRef {
                owner: to_stable_declaration_with_context(&associated.owner, context),
                name: associated.name.clone(),
            })
        }
    }
}

fn domain_from_stable(domain: &StableStaticDomainDeclarationRef) -> Result<StaticDomainDeclarationId, String> {
    Ok(match domain {
        StableStaticDomainDeclarationRef::Nominal(declaration) => StaticDomainDeclarationId::Nominal(from_stable_declaration(declaration)?),
        StableStaticDomainDeclarationRef::Associated(associated) => StaticDomainDeclarationId::Associated(AssociatedStaticDomainDeclarationId {
            owner: from_stable_declaration(&associated.owner)?,
            name: associated.name.clone(),
        }),
    })
}

fn canonical_selector(text: &str) -> Result<Selector, String> {
    let selector = Selector::decode(text);
    if selector.encode() != text {
        return Err(format!("stable selector `{text}` is not canonical"));
    }
    Ok(selector)
}

/// Maps a canonical owner to its portable key.
///
/// Returns `None` for source-site bindings: they are snapshot-local, and every
/// top-level binding is also documented under its [`DocumentationOwnerId::ModuleBinding`]
/// owner, which does have a portable identity.
pub fn to_portable_owner(owner: &DocumentationOwnerId, context: &StableIdentityContext<'_>) -> Option<PortableDocumentationOwnerV1> {
    Some(match owner {
        DocumentationOwnerId::Module(module) => PortableDocumentationOwnerV1::Module(to_stable_module_with_context(module, context)),
        DocumentationOwnerId::Declaration(declaration) => {
            PortableDocumentationOwnerV1::Declaration(to_stable_declaration_with_context(declaration, context))
        }
        DocumentationOwnerId::Callable(callable) => PortableDocumentationOwnerV1::Callable(to_stable_callable_with_context(callable, context)),
        DocumentationOwnerId::Field(field) => PortableDocumentationOwnerV1::Field(to_stable_field_with_context(field, context)),
        DocumentationOwnerId::Variant(variant) => PortableDocumentationOwnerV1::Variant(to_stable_variant_with_context(variant, context)),
        DocumentationOwnerId::VariantFamily(family) => {
            PortableDocumentationOwnerV1::VariantFamily(to_stable_declaration_with_context(&family.owner, context), family.base_name.clone())
        }
        DocumentationOwnerId::VariantField(field) => PortableDocumentationOwnerV1::VariantField(to_stable_variant_field_with_context(field, context)),
        DocumentationOwnerId::DataComponent(component) => {
            PortableDocumentationOwnerV1::DataComponent(to_stable_data_component_with_context(component, context))
        }
        DocumentationOwnerId::StaticDomain(domain) => PortableDocumentationOwnerV1::StaticDomainDeclaration(domain_to_stable(domain, context)),
        DocumentationOwnerId::StaticCase(case) => {
            PortableDocumentationOwnerV1::StaticCase(domain_to_stable(&case.domain, context), case.selector.encode().into_boxed_str())
        }
        DocumentationOwnerId::AssociatedType(requirement) => {
            PortableDocumentationOwnerV1::AssociatedType(phalcom_type_meta::generic::StableAssociatedTypeRequirementRef {
                owner: to_stable_declaration_with_context(&requirement.owner, context),
                index: requirement.index,
            })
        }
        DocumentationOwnerId::TypeMember(member) => PortableDocumentationOwnerV1::TypeMember(StableTypeMemberRef {
            owner: to_stable_declaration_with_context(&member.owner, context),
            selector: match &member.selector {
                TypeMemberSelector::Named(name) => name.clone(),
                TypeMemberSelector::Subscript => SUBSCRIPT_SELECTOR.into(),
            },
        }),
        DocumentationOwnerId::Binding(_) => return None,
        DocumentationOwnerId::ModuleBinding(symbol) => {
            PortableDocumentationOwnerV1::ModuleBinding(to_stable_module_with_context(&symbol.module, context), symbol.name.clone())
        }
    })
}

/// Resolves a portable owner back to a canonical owner.
///
/// Non-Universe projects resolve through the active
/// [`crate::metadata::stable_identity::artifact_scope`]. Returns `Ok(None)` for
/// the reserved portable `Binding` owner, which has no canonical site.
pub fn from_portable_owner(owner: &PortableDocumentationOwnerV1) -> Result<Option<DocumentationOwnerId>, String> {
    Ok(Some(match owner {
        PortableDocumentationOwnerV1::Module(module) => DocumentationOwnerId::Module(from_stable_module(module)?),
        PortableDocumentationOwnerV1::Declaration(declaration) => DocumentationOwnerId::Declaration(from_stable_declaration(declaration)?),
        PortableDocumentationOwnerV1::Callable(callable) => DocumentationOwnerId::Callable(from_stable_callable(callable)?),
        PortableDocumentationOwnerV1::Field(field) => DocumentationOwnerId::Field(FieldId::new(
            from_stable_declaration(&field.owner)?,
            field.name.clone(),
            from_stable_dispatch_side(field.side),
        )),
        PortableDocumentationOwnerV1::DataComponent(component) => {
            DocumentationOwnerId::DataComponent(DataComponentId::new(from_stable_declaration(&component.owner)?, component.index))
        }
        PortableDocumentationOwnerV1::Variant(variant) => DocumentationOwnerId::Variant(from_stable_variant(variant)?),
        PortableDocumentationOwnerV1::VariantField(field) => {
            DocumentationOwnerId::VariantField(VariantFieldId::new(from_stable_variant(&field.variant)?, field.index))
        }
        PortableDocumentationOwnerV1::StaticDomainDeclaration(domain) => DocumentationOwnerId::StaticDomain(domain_from_stable(domain)?),
        PortableDocumentationOwnerV1::StaticCase(domain, selector) => {
            DocumentationOwnerId::StaticCase(StaticCaseId::with_selector(domain_from_stable(domain)?, canonical_selector(selector)?))
        }
        PortableDocumentationOwnerV1::AssociatedType(requirement) => {
            DocumentationOwnerId::AssociatedType(AssociatedTypeRequirementId::new(from_stable_declaration(&requirement.owner)?, requirement.index))
        }
        PortableDocumentationOwnerV1::TypeMember(member) => DocumentationOwnerId::TypeMember(TypeMemberDeclarationId::new(
            from_stable_declaration(&member.owner)?,
            if member.selector.as_ref() == SUBSCRIPT_SELECTOR {
                TypeMemberSelector::Subscript
            } else {
                TypeMemberSelector::named(member.selector.clone())
            },
        )),
        PortableDocumentationOwnerV1::Binding(..) => return Ok(None),
        PortableDocumentationOwnerV1::ModuleBinding(module, name) => DocumentationOwnerId::ModuleBinding(phalcom_modules::linker::SymbolId {
            module: from_stable_module(module)?,
            name: name.clone(),
        }),
        PortableDocumentationOwnerV1::VariantFamily(owner, base_name) => {
            DocumentationOwnerId::VariantFamily(VariantFamilyId::new(from_stable_declaration(owner)?, base_name.clone()))
        }
    }))
}

fn reference_to_portable(reference: &DocReferenceSyntax) -> PortableDocReferenceV1 {
    match reference {
        DocReferenceSyntax::LexicalDeclaration { path, .. } => PortableDocReferenceV1::LexicalDeclaration { path: path.clone() },
        DocReferenceSyntax::Member { owner, side, selector, .. } => PortableDocReferenceV1::Member {
            owner: owner.clone(),
            side: match side {
                DocMemberSide::Instance => PortableDocMemberSideV1::Instance,
                DocMemberSide::Class => PortableDocMemberSideV1::Class,
            },
            selector: selector.clone(),
        },
        DocReferenceSyntax::ExternalUrl { label, url, .. } => PortableDocReferenceV1::ExternalUrl {
            label: label.clone(),
            url: url.clone(),
        },
    }
}

fn reference_from_portable(reference: &PortableDocReferenceV1) -> DocReferenceSyntax {
    let range = SourceRange::default();
    match reference {
        PortableDocReferenceV1::LexicalDeclaration { path } => DocReferenceSyntax::LexicalDeclaration { path: path.clone(), range },
        PortableDocReferenceV1::Member { owner, side, selector } => DocReferenceSyntax::Member {
            owner: owner.clone(),
            side: match side {
                PortableDocMemberSideV1::Instance => DocMemberSide::Instance,
                PortableDocMemberSideV1::Class => DocMemberSide::Class,
            },
            selector: selector.clone(),
            range,
        },
        PortableDocReferenceV1::ExternalUrl { label, url } => DocReferenceSyntax::ExternalUrl {
            label: label.clone(),
            url: url.clone(),
            range,
        },
    }
}

fn example_to_portable(example: &DocExampleSyntax) -> PortableDocExampleV1 {
    PortableDocExampleV1 {
        language: example.language.clone(),
        mode: example.mode.map(|mode| match mode {
            DocExampleMode::Run => PortableDocExampleModeV1::Run,
            DocExampleMode::NoRun => PortableDocExampleModeV1::NoRun,
            DocExampleMode::CompileFail => PortableDocExampleModeV1::CompileFail,
            DocExampleMode::Ignore => PortableDocExampleModeV1::Ignore,
        }),
        source: example.source.clone(),
    }
}

fn example_from_portable(example: &PortableDocExampleV1) -> DocExampleSyntax {
    DocExampleSyntax {
        language: example.language.clone(),
        mode: example.mode.map(|mode| match mode {
            PortableDocExampleModeV1::Run => DocExampleMode::Run,
            PortableDocExampleModeV1::NoRun => DocExampleMode::NoRun,
            PortableDocExampleModeV1::CompileFail => DocExampleMode::CompileFail,
            PortableDocExampleModeV1::Ignore => DocExampleMode::Ignore,
        }),
        source: example.source.clone(),
        range: SourceRange::default(),
    }
}

fn directive_to_portable(directive: &ResolvedDocDirective) -> PortableDocDirectiveV1 {
    match directive {
        ResolvedDocDirective::Param(param) => PortableDocDirectiveV1::Param {
            authored_name: param.authored_name.clone(),
            description: param.description.clone(),
        },
        ResolvedDocDirective::TypeParam(param) => PortableDocDirectiveV1::TypeParam {
            authored_name: param.authored_name.clone(),
            description: param.description.clone(),
        },
        ResolvedDocDirective::Returns(returns) => PortableDocDirectiveV1::Returns {
            description: returns.description.clone(),
        },
        ResolvedDocDirective::Raises(raises) => PortableDocDirectiveV1::Raises {
            target: reference_to_portable(&raises.target),
            description: raises.description.clone(),
        },
        ResolvedDocDirective::See(see) => PortableDocDirectiveV1::See {
            targets: see.targets.iter().map(reference_to_portable).collect(),
        },
    }
}

fn directive_from_portable(directive: &PortableDocDirectiveV1) -> ResolvedDocDirective {
    let range = SourceRange::default();
    match directive {
        PortableDocDirectiveV1::Param { authored_name, description } => ResolvedDocDirective::Param(ResolvedParameterDoc {
            parameter_id: None,
            authored_name: authored_name.clone(),
            description: description.clone(),
            range,
        }),
        PortableDocDirectiveV1::TypeParam { authored_name, description } => ResolvedDocDirective::TypeParam(ResolvedTypeParameterDoc {
            authored_name: authored_name.clone(),
            description: description.clone(),
            range,
        }),
        PortableDocDirectiveV1::Returns { description } => ResolvedDocDirective::Returns(ResolvedReturnsDoc {
            description: description.clone(),
            range,
        }),
        PortableDocDirectiveV1::Raises { target, description } => ResolvedDocDirective::Raises(ResolvedRaisesDoc {
            target: reference_from_portable(target),
            description: description.clone(),
            range,
        }),
        PortableDocDirectiveV1::See { targets } => ResolvedDocDirective::See(ResolvedSeeDoc {
            targets: targets.iter().map(reference_from_portable).collect(),
            range,
        }),
    }
}

/// Projects one canonical record, or `None` when its owner has no portable identity.
pub fn to_portable_record(record: &DocumentationRecord, context: &StableIdentityContext<'_>) -> Option<PortableDocumentationRecordV1> {
    Some(PortableDocumentationRecordV1 {
        owner: to_portable_owner(&record.owner, context)?,
        summary: record.summary.clone(),
        body_markdown: record.body_markdown.clone(),
        directives: record.directives.iter().map(directive_to_portable).collect(),
        references: record.references.iter().map(reference_to_portable).collect(),
        examples: record.examples.iter().map(example_to_portable).collect(),
        source_relative_path: None,
    })
}

/// Projects every record of `index` accepted by `keep`, in owner order.
///
/// Records whose owner has no portable identity are skipped.
pub fn project_documentation_records(
    index: &DocumentationIndex,
    context: &StableIdentityContext<'_>,
    keep: &dyn Fn(&DocumentationOwnerId) -> bool,
) -> Vec<PortableDocumentationRecordV1> {
    index
        .iter()
        .filter(|(owner, _)| keep(owner))
        .filter_map(|(_, record)| to_portable_record(record, context))
        .collect()
}

/// Rebuilds a canonical record from a portable one, or `None` for reserved owners.
pub fn from_portable_record(record: &PortableDocumentationRecordV1) -> Result<Option<DocumentationRecord>, String> {
    let Some(owner) = from_portable_owner(&record.owner)? else {
        return Ok(None);
    };
    let project = owner_module(&owner)
        .map(|module| module.project)
        .ok_or_else(|| "documentation owner has no module".to_owned())?;
    Ok(Some(DocumentationRecord {
        owner,
        summary: record.summary.clone(),
        body_markdown: record.body_markdown.clone(),
        directives: record.directives.iter().map(directive_from_portable).collect(),
        references: record.references.iter().map(reference_from_portable).collect(),
        examples: record.examples.iter().map(example_from_portable).collect(),
        origin: DocumentationOrigin::Artifact { project },
    }))
}

/// Rebuilds a [`DocumentationIndex`] from portable records.
///
/// Fails closed on any record whose stable identity cannot be resolved in the
/// active identity scope or that repeats an owner.
pub fn documentation_index_from_records(records: &[PortableDocumentationRecordV1]) -> Result<DocumentationIndex, String> {
    let mut index = DocumentationIndex::new();
    let mut seen = BTreeSet::new();
    for record in records {
        let Some(canonical) = from_portable_record(record)? else {
            continue;
        };
        if !seen.insert(canonical.owner.clone()) {
            return Err(format!("duplicate documentation record for {:?}", record.owner));
        }
        index.insert(canonical);
    }
    Ok(index)
}
