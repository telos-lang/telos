//! Display labels of portable documentation owners and references.
//!
//! This is the one label authority: `telos doc` and the site generator both
//! render owners through these functions, so a name never differs between the
//! single-document formats and the site.

use phalcom_compiler_artifact::presentation::{PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1};
use phalcom_type_meta::identity::{StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableStaticDomainDeclarationRef};

/// The kind of entity a documentation record describes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OwnerKind {
    /// A module.
    Module,
    /// A declaration (class, enum, trait, …).
    Declaration,
    /// A callable (method, constructor, function).
    Callable,
    /// A field.
    Field,
    /// A data-constructor component.
    DataComponent,
    /// An enum variant.
    Variant,
    /// A field of an enum variant.
    VariantField,
    /// A variant family.
    VariantFamily,
    /// A static domain.
    StaticDomain,
    /// A case of a static domain.
    StaticCase,
    /// An associated type requirement.
    AssociatedType,
    /// A type member.
    TypeMember,
    /// A module-level binding.
    Binding,
}

impl OwnerKind {
    /// The lower-case human spelling used in every rendering.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Module => "module",
            Self::Declaration => "declaration",
            Self::Callable => "callable",
            Self::Field => "field",
            Self::DataComponent => "component",
            Self::Variant => "variant",
            Self::VariantField => "variant field",
            Self::VariantFamily => "variant family",
            Self::StaticDomain => "static domain",
            Self::StaticCase => "static case",
            Self::AssociatedType => "associated type",
            Self::TypeMember => "type member",
            Self::Binding => "binding",
        }
    }
}

/// Dot-joined module path; `<root>` for the root module.
pub fn module_label(module: &StableModuleRef) -> String {
    if module.path.is_empty() {
        "<root>".to_owned()
    } else {
        module.path.iter().map(|part| part.to_string()).collect::<Vec<_>>().join(".")
    }
}

/// Qualified declaration name: `module.Decl.Path`, or `Decl.Path` in the root module.
pub fn declaration_label(declaration: &StableDeclarationRef) -> String {
    let name = declaration.path.iter().map(|part| part.to_string()).collect::<Vec<_>>().join(".");
    if declaration.module.path.is_empty() {
        name
    } else {
        format!("{}.{name}", module_label(&declaration.module))
    }
}

/// `#` for the instance side, `::` for the class side.
pub fn side_separator(side: StableDispatchSide) -> &'static str {
    match side {
        StableDispatchSide::Instance => "#",
        StableDispatchSide::Class => "::",
    }
}

/// Label of a static domain declaration.
pub fn domain_label(domain: &StableStaticDomainDeclarationRef) -> String {
    match domain {
        StableStaticDomainDeclarationRef::Nominal(declaration) => declaration_label(declaration),
        StableStaticDomainDeclarationRef::Associated(associated) => format!("{}.{}", declaration_label(&associated.owner), associated.name),
    }
}

/// The kind and qualified name a portable owner is shown under.
pub fn owner_label(owner: &PortableDocumentationOwnerV1) -> (OwnerKind, String) {
    match owner {
        PortableDocumentationOwnerV1::Module(module) => (OwnerKind::Module, module_label(module)),
        PortableDocumentationOwnerV1::Declaration(declaration) => (OwnerKind::Declaration, declaration_label(declaration)),
        PortableDocumentationOwnerV1::Callable(callable) => {
            let owner = match &callable.owner {
                StableCallableOwnerRef::Declaration(declaration) => declaration_label(declaration),
                StableCallableOwnerRef::Variant(variant) => format!("{}.{}", declaration_label(&variant.owner), variant.selector),
                StableCallableOwnerRef::Conformance(implementation) => format!("{}.impl{}", module_label(&implementation.module), implementation.local_id),
            };
            (OwnerKind::Callable, format!("{owner}{}{}", side_separator(callable.side), callable.selector))
        }
        PortableDocumentationOwnerV1::Field(field) => (
            OwnerKind::Field,
            format!("{}{}{}", declaration_label(&field.owner), side_separator(field.side), field.name),
        ),
        PortableDocumentationOwnerV1::DataComponent(component) => (
            OwnerKind::DataComponent,
            format!("{}[{}]", declaration_label(&component.owner), component.index),
        ),
        PortableDocumentationOwnerV1::Variant(variant) => (OwnerKind::Variant, format!("{}.{}", declaration_label(&variant.owner), variant.selector)),
        PortableDocumentationOwnerV1::VariantField(field) => (
            OwnerKind::VariantField,
            format!("{}.{}[{}]", declaration_label(&field.variant.owner), field.variant.selector, field.index),
        ),
        PortableDocumentationOwnerV1::VariantFamily(owner, base) => (OwnerKind::VariantFamily, format!("{}.{base}", declaration_label(owner))),
        PortableDocumentationOwnerV1::StaticDomainDeclaration(domain) => (OwnerKind::StaticDomain, domain_label(domain)),
        PortableDocumentationOwnerV1::StaticCase(domain, selector) => (OwnerKind::StaticCase, format!("{}.{selector}", domain_label(domain))),
        PortableDocumentationOwnerV1::AssociatedType(requirement) => (
            OwnerKind::AssociatedType,
            format!("{}.type#{}", declaration_label(&requirement.owner), requirement.index),
        ),
        PortableDocumentationOwnerV1::TypeMember(member) => (OwnerKind::TypeMember, format!("{}.{}", declaration_label(&member.owner), member.selector)),
        PortableDocumentationOwnerV1::Binding(module, name) | PortableDocumentationOwnerV1::ModuleBinding(module, name) => {
            (OwnerKind::Binding, format!("{}.{name}", module_label(module)))
        }
    }
}

/// The authored form of a stored reference, as shown in directives.
pub fn reference_label(reference: &PortableDocReferenceV1) -> String {
    match reference {
        PortableDocReferenceV1::LexicalDeclaration { path } => path.to_string(),
        PortableDocReferenceV1::Member { owner, side, selector } => {
            let separator = match side {
                PortableDocMemberSideV1::Instance => "#",
                PortableDocMemberSideV1::Class => "::",
            };
            format!("{}{separator}{selector}", owner.as_deref().unwrap_or(""))
        }
        PortableDocReferenceV1::ExternalUrl { label, url } => format!("{label} <{url}>"),
    }
}
