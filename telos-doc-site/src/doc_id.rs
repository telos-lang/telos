//! Doc ids: the string that addresses an entity in routes, anchors, search and graph nodes.
//!
//! A doc id is a pure function of the target (docsite spec 04 §2), computed only in the bundle
//! projection. Declarations in the bundle's own project use the bare dotted path; declarations
//! of another project are prefixed `<project>::`, so an id is globally unambiguous.

use phalcom_compiler_artifact::presentation::{PortableApiBinderOwnerV1, PortableApiFoundationV1, PortableApiSymbol, PortableApiTargetV1};
use phalcom_type_meta::identity::{StableDeclarationRef, StableProjectRef};
use std::collections::BTreeMap;

/// Computes doc ids for the targets of one presentation section.
pub struct DocIds {
    local: Option<StableProjectRef>,
    members: BTreeMap<PortableApiTargetV1, String>,
}

/// A readable name for the project that defines a declaration.
pub fn project_label(project: &StableProjectRef) -> String {
    match project {
        StableProjectRef::Builtin { namespace, .. } => namespace.to_string(),
        StableProjectRef::Package { package, .. } => package.to_string(),
        StableProjectRef::SourceArtifact { logical_uri, .. } => logical_uri.to_string(),
        StableProjectRef::Session { .. } => "session".to_owned(),
    }
}

fn dotted(declaration: &StableDeclarationRef) -> String {
    let module = declaration.module.path.join(".");
    let path = declaration.path.join(".");
    match (module.is_empty(), path.is_empty()) {
        (true, _) => path,
        (false, true) => module,
        (false, false) => format!("{module}.{path}"),
    }
}

impl DocIds {
    /// Indexes the members of `symbols` and records `local`, the project the bundle documents.
    pub fn new(local: Option<StableProjectRef>, symbols: &[PortableApiSymbol]) -> Self {
        let mut members = BTreeMap::new();
        for symbol in symbols {
            for member in symbol.members.iter() {
                members.insert(member.id.clone(), format!("{}#{}", symbol.id, member.anchor));
            }
        }
        Self { local, members }
    }

    /// Whether `declaration` is defined by the project the bundle documents.
    pub fn is_local(&self, declaration: &StableDeclarationRef) -> bool {
        self.local.as_ref().is_none_or(|local| *local == declaration.module.project)
    }

    fn declaration(&self, declaration: &StableDeclarationRef) -> String {
        let id = dotted(declaration);
        if self.is_local(declaration) { id } else { format!("{}::{id}", project_label(&declaration.module.project)) }
    }

    /// Whether `target` is published by this bundle: a symbol or member of it, or an
    /// associated type or type parameter owned by one of `symbols`.
    pub fn is_published(&self, target: &PortableApiTargetV1, symbols: &std::collections::BTreeSet<&str>) -> bool {
        let owner_published = |owner: &StableDeclarationRef| symbols.contains(dotted(owner).as_str()) && self.is_local(owner);
        match target {
            PortableApiTargetV1::Declaration(declaration) | PortableApiTargetV1::Metaclass(declaration) => owner_published(declaration),
            PortableApiTargetV1::AssociatedType { owner, .. } => owner_published(owner),
            PortableApiTargetV1::TypeParameter {
                owner: PortableApiBinderOwnerV1::Declaration(owner),
                ..
            } => owner_published(owner),
            PortableApiTargetV1::Foundation(_) => false,
            other => self.members.contains_key(other),
        }
    }

    /// The doc id of `target`, or none for a member the bundle does not publish.
    pub fn of(&self, target: &PortableApiTargetV1) -> Option<String> {
        match target {
            PortableApiTargetV1::Declaration(declaration) => Some(self.declaration(declaration)),
            PortableApiTargetV1::Metaclass(declaration) => Some(format!("{}:class", self.declaration(declaration))),
            PortableApiTargetV1::AssociatedType { owner, name } => Some(format!("{}#{name}:assoc", self.declaration(owner))),
            PortableApiTargetV1::TypeParameter {
                owner: PortableApiBinderOwnerV1::Declaration(owner),
                name,
                ..
            } => Some(format!("{}#tp:{name}", self.declaration(owner))),
            PortableApiTargetV1::Foundation(foundation) => Some(format!("foundation::{}", foundation_name(*foundation))),
            other => self.members.get(other).cloned(),
        }
    }
}

fn foundation_name(foundation: PortableApiFoundationV1) -> &'static str {
    match foundation {
        PortableApiFoundationV1::Any => "Any",
        PortableApiFoundationV1::Never => "Never",
        PortableApiFoundationV1::Unit => "Unit",
        PortableApiFoundationV1::Dynamic => "Dynamic",
        PortableApiFoundationV1::Type => "Type",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalcom_type_meta::identity::StableModuleRef;

    fn project(name: &str) -> StableProjectRef {
        StableProjectRef::Builtin {
            namespace: name.into(),
            version: "1".into(),
        }
    }

    fn declaration(project_name: &str, module: &[&str], path: &[&str]) -> StableDeclarationRef {
        StableDeclarationRef {
            module: StableModuleRef {
                project: project(project_name),
                path: module.iter().map(|s| (*s).into()).collect(),
            },
            path: path.iter().map(|s| (*s).into()).collect(),
        }
    }

    #[test]
    fn local_declaration_is_bare_and_foreign_is_project_prefixed() {
        let ids = DocIds::new(Some(project("mine")), &[]);
        let local = declaration("mine", &["collections", "iteration"], &["MappedIterator"]);
        let foreign = declaration("universe", &["object", "object"], &["Object"]);
        assert_eq!(ids.of(&PortableApiTargetV1::Declaration(local.clone())).unwrap(), "collections.iteration.MappedIterator");
        assert_eq!(ids.of(&PortableApiTargetV1::Declaration(foreign)).unwrap(), "universe::object.object.Object");
        assert_eq!(ids.of(&PortableApiTargetV1::Metaclass(local)).unwrap(), "collections.iteration.MappedIterator:class");
    }

    #[test]
    fn associated_type_foundation_and_type_parameter_ids() {
        let ids = DocIds::new(Some(project("mine")), &[]);
        let iterator = declaration("mine", &["collections", "iteration"], &["Iterator"]);
        let assoc = PortableApiTargetV1::AssociatedType {
            owner: iterator.clone(),
            name: "Item".into(),
        };
        assert_eq!(ids.of(&assoc).unwrap(), "collections.iteration.Iterator#Item:assoc");
        let tp = PortableApiTargetV1::TypeParameter {
            owner: PortableApiBinderOwnerV1::Declaration(iterator),
            index: 0,
            name: "I".into(),
        };
        assert_eq!(ids.of(&tp).unwrap(), "collections.iteration.Iterator#tp:I");
        assert_eq!(ids.of(&PortableApiTargetV1::Foundation(PortableApiFoundationV1::Any)).unwrap(), "foundation::Any");
    }
}
