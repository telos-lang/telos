//! Presentation-level link resolution (contract §8).
//!
//! `PRESENTATION` V1 stores authored references, not resolved targets, so this
//! resolver matches authored text against the labels of the owners present in
//! the same section. A reference resolves only when **exactly one** owner
//! matches; zero and several both degrade to inert text. It never picks the
//! first of several matches (semantic-links.md §3) and claims no semantic
//! authority.

use crate::label::{OwnerKind, owner_label};
use crate::markdown::{LinkResolution, SemanticLinks, UrlClass, classify_url};
use crate::path::SitePath;
use crate::placement::{PageKey, place};
use crate::route::Router;
use phalcom_compiler_artifact::presentation::{PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1};
use std::collections::BTreeMap;
use telos_doc::{DocMemberSide, ReferenceTarget, parse_reference_target};

/// A resolved in-site target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    /// Page holding the target.
    pub page: PageKey,
    /// In-page anchor, `None` for a page header.
    pub anchor: Option<String>,
    /// What the target is.
    pub kind: OwnerKind,
}

/// The outcome of resolving one reference.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Resolution {
    /// Exactly one in-site target.
    Target(Target),
    /// An allowlisted external URL.
    External(String),
    /// No target; the reason names what was looked for.
    Unresolved(String),
    /// More than one target; none was chosen.
    Ambiguous(usize),
}

/// The documented owner a reference is written in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinkContext {
    /// Dot-joined module path of the documented owner; empty for the root module.
    pub module: String,
    /// Qualified label of the enclosing declaration, when the owner lives on a declaration page.
    pub enclosing_declaration: Option<String>,
}

impl LinkContext {
    /// The context of an owner, derived from its placement.
    pub fn of(owner: &PortableDocumentationOwnerV1) -> Self {
        let page = place(owner).page;
        let module = page.module().join(".");
        let enclosing_declaration = match &page {
            PageKey::Module(_) => None,
            PageKey::Declaration { module, path } => Some(if module.is_empty() {
                path.join(".")
            } else {
                format!("{}.{}", module.join("."), path.join("."))
            }),
        };
        Self { module, enclosing_declaration }
    }
}

/// Labels of every owner in a section.
#[derive(Debug, Default)]
pub struct LinkIndex {
    by_label: BTreeMap<String, Vec<Target>>,
}

impl LinkIndex {
    /// Indexes `owners`.
    pub fn build<'a>(owners: impl IntoIterator<Item = &'a PortableDocumentationOwnerV1>) -> Self {
        let mut by_label: BTreeMap<String, Vec<Target>> = BTreeMap::new();
        for owner in owners {
            let (kind, label) = owner_label(owner);
            let placement = place(owner);
            by_label.entry(label).or_default().push(Target {
                page: placement.page,
                anchor: placement.anchor,
                kind,
            });
        }
        for targets in by_label.values_mut() {
            targets.sort_by(|a, b| a.page.cmp(&b.page).then_with(|| a.anchor.cmp(&b.anchor)));
            targets.dedup();
        }
        Self { by_label }
    }

    fn lookup(&self, label: &str, accepts: impl Fn(OwnerKind) -> bool) -> Vec<&Target> {
        self.by_label
            .get(label)
            .map(|targets| targets.iter().filter(|target| accepts(target.kind)).collect())
            .unwrap_or_default()
    }

    /// Resolves a declaration-like name: first relative to the owner's module, then fully qualified.
    fn resolve_name(&self, context: &LinkContext, path: &str, accepts: impl Fn(OwnerKind) -> bool + Copy, what: &str) -> Resolution {
        let relative = if context.module.is_empty() {
            path.to_owned()
        } else {
            format!("{}.{path}", context.module)
        };
        let mut candidates = vec![relative];
        if candidates[0] != path {
            candidates.push(path.to_owned());
        }
        for candidate in &candidates {
            let found = self.lookup(candidate, accepts);
            match found.as_slice() {
                [] => continue,
                [only] => return Resolution::Target((*only).clone()),
                several => return Resolution::Ambiguous(several.len()),
            }
        }
        Resolution::Unresolved(format!("no {what} named `{path}`"))
    }

    /// Resolves the text between the backticks of `` [`target`] ``.
    pub fn resolve_text(&self, context: &LinkContext, text: &str) -> Resolution {
        match parse_reference_target(text) {
            ReferenceTarget::LexicalDeclaration { path } => self.resolve_lexical(context, &path),
            ReferenceTarget::Member { owner, side, selector } => {
                self.resolve_member(context, owner.as_deref(), matches!(side, DocMemberSide::Class), &selector)
            }
        }
    }

    /// Resolves a stored reference.
    pub fn resolve_reference(&self, context: &LinkContext, reference: &PortableDocReferenceV1) -> Resolution {
        match reference {
            PortableDocReferenceV1::LexicalDeclaration { path } => self.resolve_lexical(context, path),
            PortableDocReferenceV1::Member { owner, side, selector } => {
                self.resolve_member(context, owner.as_deref(), matches!(side, PortableDocMemberSideV1::Class), selector)
            }
            PortableDocReferenceV1::ExternalUrl { url, .. } => match classify_url(url) {
                UrlClass::External(url) => Resolution::External(url),
                UrlClass::Fragment(_) | UrlClass::Denied => Resolution::Unresolved("external link target not allowed".to_owned()),
            },
        }
    }

    fn resolve_lexical(&self, context: &LinkContext, path: &str) -> Resolution {
        if path.is_empty() {
            return Resolution::Unresolved("empty reference".to_owned());
        }
        self.resolve_name(context, path, |_| true, "declaration, module, or binding")
    }

    fn resolve_member(&self, context: &LinkContext, owner: Option<&str>, class_side: bool, selector: &str) -> Resolution {
        if selector.is_empty() {
            return Resolution::Unresolved("empty member selector".to_owned());
        }
        let declaration_label = match owner {
            Some(owner) => match self.resolve_name(context, owner, |kind| kind == OwnerKind::Declaration, "declaration") {
                Resolution::Target(target) => match owner_label_of(&target) {
                    Some(label) => label,
                    None => return Resolution::Unresolved(format!("no declaration named `{owner}`")),
                },
                other => return other,
            },
            None => match &context.enclosing_declaration {
                Some(label) => label.clone(),
                None => return Resolution::Unresolved("a relative member reference needs an enclosing declaration".to_owned()),
            },
        };
        let separator = if class_side { "::" } else { "#" };
        let key = format!("{declaration_label}{separator}{selector}");
        let found = self.lookup(&key, |kind| matches!(kind, OwnerKind::Callable | OwnerKind::Field));
        match found.as_slice() {
            [] => Resolution::Unresolved(format!("no member `{separator}{selector}` on `{declaration_label}`")),
            [only] => Resolution::Target((*only).clone()),
            several => Resolution::Ambiguous(several.len()),
        }
    }
}

/// The qualified label of a declaration target, recovered from its page key.
fn owner_label_of(target: &Target) -> Option<String> {
    match &target.page {
        PageKey::Declaration { module, path } => Some(if module.is_empty() {
            path.join(".")
        } else {
            format!("{}.{}", module.join("."), path.join("."))
        }),
        PageKey::Module(_) => None,
    }
}

/// Relative URL from the page at `from` to `target`.
pub fn href(router: &Router, from: &SitePath, target: &Target) -> String {
    let mut url = format!("{}{}", from.root_prefix(), router.path(&target.page));
    if let Some(anchor) = &target.anchor {
        url.push('#');
        url.push_str(anchor);
    }
    url
}

/// Adapts a [`LinkIndex`] to the Markdown renderer for one page and one documented owner.
pub struct PageLinks<'a> {
    /// The section's link index.
    pub index: &'a LinkIndex,
    /// The router of all pages.
    pub router: &'a Router,
    /// The page being rendered.
    pub from: &'a SitePath,
    /// The documented owner's context.
    pub context: &'a LinkContext,
    /// Documented dependencies, reachable by qualified references only.
    pub(crate) cross: &'a crate::compose::Cross,
}

impl SemanticLinks for PageLinks<'_> {
    fn resolve(&self, target: &str) -> LinkResolution {
        match self.index.resolve_text(self.context, target) {
            Resolution::Target(found) => LinkResolution::Resolved {
                href: href(self.router, self.from, &found),
            },
            Resolution::External(_) => LinkResolution::Unresolved {
                reason: "not an in-site target".to_owned(),
            },
            Resolution::Unresolved(reason) => match self.cross.resolve_text(self.from, target) {
                Some(Ok(href)) => LinkResolution::Resolved { href },
                Some(Err(reason)) => LinkResolution::Unresolved { reason },
                None => LinkResolution::Unresolved { reason },
            },
            Resolution::Ambiguous(count) => LinkResolution::Unresolved {
                reason: format!("ambiguous: {count} declarations match; qualify the name"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalcom_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef};

    fn module(parts: &[&str]) -> StableModuleRef {
        StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "test".into(),
                version: "0".into(),
            },
            path: parts.iter().map(|part| Box::<str>::from(*part)).collect(),
        }
    }

    fn declaration(module_path: &[&str], name: &str) -> StableDeclarationRef {
        StableDeclarationRef {
            module: module(module_path),
            path: vec![Box::<str>::from(name)].into_boxed_slice(),
        }
    }

    fn callable(module_path: &[&str], name: &str, side: StableDispatchSide, selector: &str) -> PortableDocumentationOwnerV1 {
        PortableDocumentationOwnerV1::Callable(StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(declaration(module_path, name)),
            side,
            selector: selector.into(),
        })
    }

    fn corpus() -> (Vec<PortableDocumentationOwnerV1>, LinkIndex) {
        let owners = vec![
            PortableDocumentationOwnerV1::Module(module(&["counter"])),
            PortableDocumentationOwnerV1::Declaration(declaration(&["counter"], "Counter")),
            callable(&["counter"], "Counter", StableDispatchSide::Instance, "value"),
            callable(&["counter"], "Counter", StableDispatchSide::Class, "call(_)"),
            callable(&["counter"], "Counter", StableDispatchSide::Instance, "at(_)"),
            callable(&["counter"], "Counter", StableDispatchSide::Instance, "at(_, _)"),
            PortableDocumentationOwnerV1::Module(module(&["other"])),
            PortableDocumentationOwnerV1::Declaration(declaration(&["other"], "Counter")),
            PortableDocumentationOwnerV1::Declaration(declaration(&["dup"], "X")),
            PortableDocumentationOwnerV1::Binding(module(&["dup"]), "X".into()),
            PortableDocumentationOwnerV1::Module(module(&["third"])),
            PortableDocumentationOwnerV1::Declaration(declaration(&[], "Root")),
        ];
        let index = LinkIndex::build(owners.iter());
        (owners, index)
    }

    fn context(module_path: &str, enclosing: Option<&str>) -> LinkContext {
        LinkContext {
            module: module_path.to_owned(),
            enclosing_declaration: enclosing.map(str::to_owned),
        }
    }

    fn target(resolution: Resolution) -> (PageKey, Option<String>) {
        match resolution {
            Resolution::Target(target) => (target.page, target.anchor),
            other => panic!("expected a target, got {other:?}"),
        }
    }

    fn decl_page(module_path: &[&str], name: &str) -> PageKey {
        PageKey::Declaration {
            module: module_path.iter().map(|p| (*p).to_owned()).collect(),
            path: vec![name.to_owned()],
        }
    }

    #[test]
    fn module_relative_and_qualified_names_resolve() {
        let (_, index) = corpus();
        let (page, anchor) = target(index.resolve_text(&context("counter", None), "Counter"));
        assert_eq!((page, anchor), (decl_page(&["counter"], "Counter"), None));
        // From a third module the bare name is not visible to presentation-level resolution.
        assert!(matches!(index.resolve_text(&context("third", None), "Counter"), Resolution::Unresolved(_)));
        let (page, _) = target(index.resolve_text(&context("third", None), "other.Counter"));
        assert_eq!(page, decl_page(&["other"], "Counter"));
        let (page, _) = target(index.resolve_text(&context("third", None), "Root"));
        assert_eq!(page, decl_page(&[], "Root"));
        let (page, _) = target(index.resolve_text(&context("third", None), "counter"));
        assert_eq!(page, PageKey::Module(vec!["counter".into()]));
    }

    #[test]
    fn module_relative_match_shadows_the_qualified_one() {
        let (_, index) = corpus();
        // `Counter` from `other` is `other.Counter`, never `counter.Counter`.
        let (page, _) = target(index.resolve_text(&context("other", None), "Counter"));
        assert_eq!(page, decl_page(&["other"], "Counter"));
    }

    #[test]
    fn member_forms_resolve_to_member_anchors() {
        let (_, index) = corpus();
        let (page, anchor) = target(index.resolve_text(&context("counter", None), "Counter#value"));
        assert_eq!(page, decl_page(&["counter"], "Counter"));
        assert_eq!(anchor.as_deref(), Some("callable.instance.value"));
        let (_, anchor) = target(index.resolve_text(&context("third", None), "counter.Counter::call(_)"));
        assert_eq!(anchor.as_deref(), Some("callable.class.call~28_~29"));
        // Relative to the documented owner's enclosing declaration.
        let inside = context("counter", Some("counter.Counter"));
        let (_, anchor) = target(index.resolve_text(&inside, "#value"));
        assert_eq!(anchor.as_deref(), Some("callable.instance.value"));
        let (_, anchor) = target(index.resolve_text(&inside, "::call(_)"));
        assert!(anchor.unwrap().starts_with("callable.class."));
    }

    #[test]
    fn overloads_with_different_arity_are_not_conflated() {
        let (_, index) = corpus();
        let inside = context("counter", Some("counter.Counter"));
        let (_, one) = target(index.resolve_text(&inside, "#at(_)"));
        let (_, two) = target(index.resolve_text(&inside, "#at(_, _)"));
        assert_ne!(one, two);
        assert!(
            matches!(index.resolve_text(&inside, "#at"), Resolution::Unresolved(_)),
            "a selector without its signature is not an exact match"
        );
    }

    #[test]
    fn relative_members_need_an_enclosing_declaration() {
        let (_, index) = corpus();
        let resolution = index.resolve_text(&context("counter", None), "#value");
        assert!(matches!(resolution, Resolution::Unresolved(reason) if reason.contains("enclosing")));
    }

    #[test]
    fn several_matches_are_ambiguous_and_none_is_chosen() {
        let (_, index) = corpus();
        // `dup.X` names both a declaration and a binding.
        assert_eq!(index.resolve_text(&context("dup", None), "X"), Resolution::Ambiguous(2));
        assert_eq!(index.resolve_text(&context("third", None), "dup.X"), Resolution::Ambiguous(2));
    }

    #[test]
    fn member_on_an_unknown_or_non_declaration_owner_is_unresolved() {
        let (_, index) = corpus();
        assert!(matches!(
            index.resolve_text(&context("counter", None), "Missing#value"),
            Resolution::Unresolved(_)
        ));
        assert!(
            matches!(index.resolve_text(&context("counter", None), "counter#value"), Resolution::Unresolved(_)),
            "a module is not a type"
        );
        assert!(matches!(
            index.resolve_text(&context("counter", None), "Counter#missing"),
            Resolution::Unresolved(_)
        ));
        assert!(
            matches!(index.resolve_text(&context("counter", None), "Counter::value"), Resolution::Unresolved(_)),
            "side matters"
        );
    }

    #[test]
    fn external_references_are_checked_against_the_url_allowlist() {
        let (_, index) = corpus();
        let ok = PortableDocReferenceV1::ExternalUrl {
            label: "x".into(),
            url: "https://example.com".into(),
        };
        let bad = PortableDocReferenceV1::ExternalUrl {
            label: "x".into(),
            url: "javascript:alert(1)".into(),
        };
        assert_eq!(
            index.resolve_reference(&context("", None), &ok),
            Resolution::External("https://example.com".into())
        );
        assert!(matches!(index.resolve_reference(&context("", None), &bad), Resolution::Unresolved(_)));
    }

    #[test]
    fn context_of_an_owner_follows_its_placement() {
        let owner = callable(&["counter"], "Counter", StableDispatchSide::Instance, "value");
        assert_eq!(LinkContext::of(&owner), context("counter", Some("counter.Counter")));
        assert_eq!(
            LinkContext::of(&PortableDocumentationOwnerV1::Module(module(&["a", "b"]))),
            context("a.b", None)
        );
        assert_eq!(
            LinkContext::of(&PortableDocumentationOwnerV1::Declaration(declaration(&[], "Root"))),
            context("", Some("Root"))
        );
    }
}
