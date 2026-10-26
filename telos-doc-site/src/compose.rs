//! Dependency composition and cross-package links (contract §11).
//!
//! Each dependency is generated as a self-contained site under
//! `deps/<name>-<version>/`. A reference in the primary package reaches into a
//! dependency only when its authored path is explicitly qualified by that
//! dependency's module namespace; dependencies are never searched for an
//! unqualified name.

use crate::generate::PackageLabel;
use crate::links::{LinkContext, LinkIndex, Resolution};
use crate::path::{SitePath, escape_component};
use crate::route::Router;
use phalcom_compiler_artifact::presentation::{PortableDocMemberSideV1, PortableDocReferenceV1, PresentationSectionV1};

/// One dependency of the primary package.
#[derive(Debug)]
pub struct Dependency<'a> {
    /// Title data of the dependency.
    pub package: PackageLabel,
    /// The module namespace the primary package qualifies references with.
    pub namespace: String,
    /// The dependency's decoded `PRESENTATION` section; `None` when it retains no documentation.
    pub section: Option<&'a PresentationSectionV1>,
}

impl Dependency<'_> {
    /// The directory of the dependency's subtree, relative to the site root, without a trailing `/`.
    pub fn directory(&self) -> String {
        format!("deps/{}-{}", escape_component(&self.package.name), escape_component(&self.package.version))
    }
}

/// The link-resolution view of one documented dependency.
pub(crate) struct CrossDep {
    pub namespace: String,
    pub directory: String,
    pub index: LinkIndex,
    pub router: Router,
}

/// Every documented dependency, in the order given.
#[derive(Default)]
pub(crate) struct Cross {
    pub deps: Vec<CrossDep>,
}

impl Cross {
    /// Resolves `text` through a dependency; `None` when no dependency namespace qualifies it.
    ///
    /// `Some(Ok(href))` is relative to the page at `from`; `Some(Err(reason))` is a qualified
    /// reference that matched no single target.
    pub fn resolve_text(&self, from: &SitePath, text: &str) -> Option<Result<String, String>> {
        let text = text.trim();
        let matching: Vec<(&CrossDep, &str)> = self
            .deps
            .iter()
            .filter_map(|dep| {
                text.strip_prefix(dep.namespace.as_str())
                    .and_then(|rest| rest.strip_prefix('.'))
                    .map(|rest| (dep, rest))
            })
            .collect();
        match matching.as_slice() {
            [] => None,
            [(dep, rest)] => {
                let context = LinkContext {
                    module: String::new(),
                    enclosing_declaration: None,
                };
                Some(match dep.index.resolve_text(&context, rest) {
                    Resolution::Target(target) => {
                        let mut url = format!("{}{}/{}", from.root_prefix(), dep.directory, dep.router.path(&target.page));
                        if let Some(anchor) = &target.anchor {
                            url.push('#');
                            url.push_str(anchor);
                        }
                        Ok(url)
                    }
                    Resolution::Ambiguous(count) => Err(format!("ambiguous: {count} declarations match in `{}`; qualify the name", dep.namespace)),
                    Resolution::Unresolved(reason) => Err(format!("{reason} (in dependency `{}`)", dep.namespace)),
                    Resolution::External(_) => Err("not an in-site target".to_owned()),
                })
            }
            several => Some(Err(format!("ambiguous: {} dependencies share the namespace", several.len()))),
        }
    }
}

/// The authored text of a stored reference, for resolution through a dependency.
pub(crate) fn reference_text(reference: &PortableDocReferenceV1) -> Option<String> {
    match reference {
        PortableDocReferenceV1::LexicalDeclaration { path } => Some(path.to_string()),
        PortableDocReferenceV1::Member { owner, side, selector } => {
            let separator = if matches!(side, PortableDocMemberSideV1::Class) { "::" } else { "#" };
            Some(format!("{}{separator}{selector}", owner.as_deref().unwrap_or("")))
        }
        PortableDocReferenceV1::ExternalUrl { .. } => None,
    }
}
