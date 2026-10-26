//! Records grouped into pages.

use crate::error::SiteError;
use crate::label::{OwnerKind, owner_label};
use crate::limits::{SiteLimits, check};
use crate::links::LinkContext;
use crate::path::SitePath;
use crate::placement::{MemberGroup, PageKey, Placement, Section, place};
use phalcom_compiler_artifact::presentation::PortableDocumentationRecordV1;
use std::collections::{BTreeMap, BTreeSet};

/// One documented owner, ready to render.
#[derive(Debug)]
pub(crate) struct Entry<'a> {
    pub record: &'a PortableDocumentationRecordV1,
    pub kind: OwnerKind,
    pub label: String,
    pub placement: Placement,
    pub context: LinkContext,
}

/// Everything shown on one module or declaration page.
#[derive(Debug, Default)]
pub(crate) struct PageModel<'a> {
    pub header: Option<Entry<'a>>,
    pub members: Vec<Entry<'a>>,
    pub bindings: Vec<Entry<'a>>,
    pub implementations: Vec<Entry<'a>>,
}

/// All pages of a site, keyed canonically.
#[derive(Debug)]
pub(crate) struct SiteModel<'a> {
    pub pages: BTreeMap<PageKey, PageModel<'a>>,
}

impl<'a> SiteModel<'a> {
    /// Groups `records` by placement.
    ///
    /// A module page is synthesised for every module that owns a declaration
    /// page, so navigation is total. Two records for one owner are an error: a
    /// valid section never has them.
    pub fn build(records: &'a [PortableDocumentationRecordV1], limits: &SiteLimits) -> Result<Self, SiteError> {
        let mut pages: BTreeMap<PageKey, PageModel<'a>> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for record in records {
            if !seen.insert(&record.owner) {
                return Err(SiteError::Render {
                    page: SitePath::new("index.html", 200)?,
                    reason: format!("two documentation records for owner `{}`", owner_label(&record.owner).1),
                });
            }
            let (kind, label) = owner_label(&record.owner);
            let placement = place(&record.owner);
            if let Some(anchor) = &placement.anchor {
                check("max_anchor_bytes", anchor.len(), limits.max_anchor_bytes)?;
            }
            let context = LinkContext::of(&record.owner);
            let page = pages.entry(placement.page.clone()).or_default();
            let entry = Entry {
                record,
                kind,
                label,
                placement: placement.clone(),
                context,
            };
            match placement.section {
                Section::Header => page.header = Some(entry),
                Section::Member(_) => page.members.push(entry),
                Section::Binding => page.bindings.push(entry),
                Section::Implementation => page.implementations.push(entry),
            }
        }
        let modules: BTreeSet<Vec<String>> = pages.keys().map(|key| key.module().to_vec()).collect();
        for module in modules {
            pages.entry(PageKey::Module(module)).or_default();
        }
        for page in pages.values_mut() {
            page.members
                .sort_by(|a, b| group_of(a).cmp(&group_of(b)).then_with(|| a.placement.anchor.cmp(&b.placement.anchor)));
            page.bindings.sort_by(|a, b| a.placement.anchor.cmp(&b.placement.anchor));
            page.implementations.sort_by(|a, b| a.placement.anchor.cmp(&b.placement.anchor));
        }
        Ok(Self { pages })
    }
}

pub(crate) fn group_of(entry: &Entry<'_>) -> MemberGroup {
    match entry.placement.section {
        Section::Member(group) => group,
        // Only members are grouped; other sections are never asked.
        Section::Header | Section::Binding | Section::Implementation => MemberGroup::TypeMember,
    }
}
