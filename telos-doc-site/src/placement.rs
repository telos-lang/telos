//! Where each documented owner lives in the site (contract §5).
//!
//! Placement is a pure function of the owner: it never consults other records,
//! so a record's page and anchor cannot change when unrelated records do.

use crate::path::escape_component;
use phalcom_compiler_artifact::presentation::PortableDocumentationOwnerV1;
use phalcom_type_meta::identity::{StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableStaticDomainDeclarationRef};

/// Identity of a generated module or declaration page.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PageKey {
    /// A module page.
    Module(Vec<String>),
    /// A declaration page.
    Declaration {
        /// Module path of the declaration.
        module: Vec<String>,
        /// Declaration path inside the module.
        path: Vec<String>,
    },
}

impl PageKey {
    /// The module a page belongs to (a module page's own path).
    pub fn module(&self) -> &[String] {
        match self {
            Self::Module(module) | Self::Declaration { module, .. } => module,
        }
    }
}

/// Member groups of a declaration page, in display order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MemberGroup {
    /// Type members.
    TypeMember,
    /// Associated type requirements.
    AssociatedType,
    /// Fields.
    Field,
    /// Data-constructor components.
    DataComponent,
    /// Variants, their fields, their callables, and variant families.
    Variant,
    /// Static domains and cases.
    StaticCase,
    /// Class-side callables.
    ClassCallable,
    /// Instance-side callables.
    InstanceCallable,
}

impl MemberGroup {
    /// Section heading of the group.
    pub fn heading(self) -> &'static str {
        match self {
            Self::TypeMember => "Type members",
            Self::AssociatedType => "Associated types",
            Self::Field => "Fields",
            Self::DataComponent => "Components",
            Self::Variant => "Variants",
            Self::StaticCase => "Static domains and cases",
            Self::ClassCallable => "Class-side callables",
            Self::InstanceCallable => "Instance-side callables",
        }
    }
}

/// Section of a page a record is shown in.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Section {
    /// The page header (the module's or declaration's own documentation).
    Header,
    /// A member of a declaration page.
    Member(MemberGroup),
    /// A module-level binding.
    Binding,
    /// A callable of an implementation block, shown on its module page.
    Implementation,
}

/// Page, section, and anchor of one owner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Placement {
    /// The page the record is shown on.
    pub page: PageKey,
    /// The section of that page.
    pub section: Section,
    /// Escaped in-page anchor; `None` for page headers. Anchors also order a group.
    pub anchor: Option<String>,
}

fn module_parts(module: &StableModuleRef) -> Vec<String> {
    module.path.iter().map(|part| part.to_string()).collect()
}

fn declaration_page(declaration: &StableDeclarationRef) -> PageKey {
    PageKey::Declaration {
        module: module_parts(&declaration.module),
        path: declaration.path.iter().map(|part| part.to_string()).collect(),
    }
}

fn anchor(parts: &[&str]) -> String {
    parts.iter().map(|part| escape_component(part)).collect::<Vec<_>>().join(".")
}

fn index_part(index: u32) -> String {
    format!("{index:010}")
}

fn side_part(side: StableDispatchSide) -> &'static str {
    match side {
        StableDispatchSide::Instance => "instance",
        StableDispatchSide::Class => "class",
    }
}

fn member(page: PageKey, group: MemberGroup, anchor: String) -> Placement {
    Placement {
        page,
        section: Section::Member(group),
        anchor: Some(anchor),
    }
}

fn static_domain_page(domain: &StableStaticDomainDeclarationRef) -> (PageKey, Vec<String>) {
    match domain {
        StableStaticDomainDeclarationRef::Nominal(declaration) => (declaration_page(declaration), vec!["static".to_owned()]),
        StableStaticDomainDeclarationRef::Associated(associated) => {
            (declaration_page(&associated.owner), vec!["assoc".to_owned(), associated.name.to_string()])
        }
    }
}

/// Places `owner`. The match is exhaustive on purpose: a new owner variant must
/// be given a placement before the crate compiles.
pub fn place(owner: &PortableDocumentationOwnerV1) -> Placement {
    match owner {
        PortableDocumentationOwnerV1::Module(module) => Placement {
            page: PageKey::Module(module_parts(module)),
            section: Section::Header,
            anchor: None,
        },
        PortableDocumentationOwnerV1::Declaration(declaration) => Placement {
            page: declaration_page(declaration),
            section: Section::Header,
            anchor: None,
        },
        PortableDocumentationOwnerV1::Callable(callable) => {
            let side = side_part(callable.side);
            let selector = callable.selector.as_ref();
            match &callable.owner {
                StableCallableOwnerRef::Declaration(declaration) => {
                    let group = match callable.side {
                        StableDispatchSide::Class => MemberGroup::ClassCallable,
                        StableDispatchSide::Instance => MemberGroup::InstanceCallable,
                    };
                    member(declaration_page(declaration), group, anchor(&["callable", side, selector]))
                }
                StableCallableOwnerRef::Variant(variant) => member(
                    declaration_page(&variant.owner),
                    MemberGroup::Variant,
                    anchor(&["variant", &variant.selector, "callable", side, selector]),
                ),
                StableCallableOwnerRef::Conformance(implementation) => Placement {
                    page: PageKey::Module(module_parts(&implementation.module)),
                    section: Section::Implementation,
                    anchor: Some(anchor(&["impl", &index_part(implementation.local_id), "callable", side, selector])),
                },
            }
        }
        PortableDocumentationOwnerV1::Field(field) => member(
            declaration_page(&field.owner),
            MemberGroup::Field,
            anchor(&["field", side_part(field.side), &field.name]),
        ),
        PortableDocumentationOwnerV1::DataComponent(component) => member(
            declaration_page(&component.owner),
            MemberGroup::DataComponent,
            anchor(&["component", &index_part(component.index)]),
        ),
        PortableDocumentationOwnerV1::Variant(variant) => {
            member(declaration_page(&variant.owner), MemberGroup::Variant, anchor(&["variant", &variant.selector]))
        }
        PortableDocumentationOwnerV1::VariantField(field) => member(
            declaration_page(&field.variant.owner),
            MemberGroup::Variant,
            anchor(&["variant", &field.variant.selector, "field", &index_part(field.index)]),
        ),
        PortableDocumentationOwnerV1::VariantFamily(declaration, base) => {
            member(declaration_page(declaration), MemberGroup::Variant, anchor(&["family", base]))
        }
        PortableDocumentationOwnerV1::StaticDomainDeclaration(domain) => {
            let (page, prefix) = static_domain_page(domain);
            let parts = prefix.iter().map(String::as_str).collect::<Vec<_>>();
            member(page, MemberGroup::StaticCase, anchor(&parts))
        }
        PortableDocumentationOwnerV1::StaticCase(domain, selector) => {
            let (page, prefix) = static_domain_page(domain);
            let mut parts = prefix.iter().map(String::as_str).collect::<Vec<_>>();
            parts.push("case");
            parts.push(selector);
            member(page, MemberGroup::StaticCase, anchor(&parts))
        }
        PortableDocumentationOwnerV1::AssociatedType(requirement) => member(
            declaration_page(&requirement.owner),
            MemberGroup::AssociatedType,
            anchor(&["assoctype", &index_part(requirement.index)]),
        ),
        PortableDocumentationOwnerV1::TypeMember(type_member) => member(
            declaration_page(&type_member.owner),
            MemberGroup::TypeMember,
            anchor(&["typemember", &type_member.selector]),
        ),
        PortableDocumentationOwnerV1::Binding(module, name) => Placement {
            page: PageKey::Module(module_parts(module)),
            section: Section::Binding,
            anchor: Some(anchor(&["binding", name])),
        },
        PortableDocumentationOwnerV1::ModuleBinding(module, name) => Placement {
            page: PageKey::Module(module_parts(module)),
            section: Section::Binding,
            anchor: Some(anchor(&["modulebinding", name])),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalcom_type_meta::identity::{StableCallableRef, StableFieldRef, StableImplRef, StableProjectRef, StableVariantRef};

    fn module(parts: &[&str]) -> StableModuleRef {
        StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "test".into(),
                version: "0".into(),
            },
            path: parts.iter().map(|part| Box::<str>::from(*part)).collect(),
        }
    }

    fn declaration(module_path: &[&str], path: &[&str]) -> StableDeclarationRef {
        StableDeclarationRef {
            module: module(module_path),
            path: path.iter().map(|part| Box::<str>::from(*part)).collect(),
        }
    }

    fn page(module_path: &[&str], path: &[&str]) -> PageKey {
        PageKey::Declaration {
            module: module_path.iter().map(|part| (*part).to_owned()).collect(),
            path: path.iter().map(|part| (*part).to_owned()).collect(),
        }
    }

    #[test]
    fn module_and_declaration_headers_have_no_anchor() {
        let placed = place(&PortableDocumentationOwnerV1::Module(module(&["a", "b"])));
        assert_eq!(
            placed,
            Placement {
                page: PageKey::Module(vec!["a".into(), "b".into()]),
                section: Section::Header,
                anchor: None
            }
        );
        let placed = place(&PortableDocumentationOwnerV1::Declaration(declaration(&["a"], &["Outer", "Inner"])));
        assert_eq!(
            placed,
            Placement {
                page: page(&["a"], &["Outer", "Inner"]),
                section: Section::Header,
                anchor: None
            }
        );
    }

    #[test]
    fn callables_group_by_side_and_variant_callables_follow_their_variant() {
        let owner = declaration(&["m"], &["T"]);
        let callable = |side, selector: &str| {
            PortableDocumentationOwnerV1::Callable(StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(owner.clone()),
                side,
                selector: selector.into(),
            })
        };
        let class = place(&callable(StableDispatchSide::Class, "new(_)"));
        let instance = place(&callable(StableDispatchSide::Instance, "+"));
        assert_eq!(class.section, Section::Member(MemberGroup::ClassCallable));
        assert_eq!(instance.section, Section::Member(MemberGroup::InstanceCallable));
        assert_eq!(instance.anchor.as_deref(), Some("callable.instance.~2B"));
        let variant = StableVariantRef {
            owner: owner.clone(),
            selector: "Some".into(),
        };
        let variant_owner = place(&PortableDocumentationOwnerV1::Variant(variant.clone()));
        let variant_callable = place(&PortableDocumentationOwnerV1::Callable(StableCallableRef {
            owner: StableCallableOwnerRef::Variant(variant),
            side: StableDispatchSide::Instance,
            selector: "map(_)".into(),
        }));
        assert_eq!(variant_owner.page, variant_callable.page);
        assert!(variant_owner.anchor < variant_callable.anchor, "{variant_owner:?} {variant_callable:?}");
    }

    #[test]
    fn implementation_callables_live_on_the_implementing_module() {
        let placed = place(&PortableDocumentationOwnerV1::Callable(StableCallableRef {
            owner: StableCallableOwnerRef::Conformance(StableImplRef {
                module: module(&["m"]),
                local_id: 7,
            }),
            side: StableDispatchSide::Instance,
            selector: "show".into(),
        }));
        assert_eq!(placed.page, PageKey::Module(vec!["m".into()]));
        assert_eq!(placed.section, Section::Implementation);
        assert_eq!(placed.anchor.as_deref(), Some("impl.0000000007.callable.instance.show"));
    }

    #[test]
    fn fields_bindings_and_indexed_members_get_distinct_anchors() {
        let owner = declaration(&["m"], &["T"]);
        let field = place(&PortableDocumentationOwnerV1::Field(StableFieldRef {
            owner: owner.clone(),
            side: StableDispatchSide::Instance,
            name: "x".into(),
        }));
        assert_eq!(field.section, Section::Member(MemberGroup::Field));
        assert_eq!(field.anchor.as_deref(), Some("field.instance.x"));
        let binding = place(&PortableDocumentationOwnerV1::Binding(module(&["m"]), "b".into()));
        let module_binding = place(&PortableDocumentationOwnerV1::ModuleBinding(module(&["m"]), "b".into()));
        assert_eq!(binding.section, Section::Binding);
        assert_ne!(binding.anchor, module_binding.anchor);
        let family = place(&PortableDocumentationOwnerV1::VariantFamily(owner, "Opt".into()));
        assert_eq!(family.anchor.as_deref(), Some("family.Opt"));
    }
}
