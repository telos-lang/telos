//! The search index (contract §9.2).
//!
//! One entry per page and per anchored member, as data only: no ranking, no scores,
//! and no HTML. The file is JSON assigned to `window.TELOSDOC_INDEX`, like the
//! navigation data, so it loads from `file://` and any static host. Paths come from
//! the [`Router`] and anchors from placement; nothing here builds a URL (`SITE-I4`).

use crate::error::SiteError;
use crate::json::push_json_string;
use crate::label::OwnerKind;
use crate::limits::{SiteLimits, check};
use crate::links::{Target, href};
use crate::markdown::plain_text;
use crate::model::{Entry, PageModel};
use crate::page::page_label;
use crate::path::SitePath;
use crate::placement::PageKey;
use crate::route::Router;
use phalcom_compiler_artifact::presentation::PortableDocumentationRecordV1;
use std::collections::BTreeMap;

/// Schema version of the data in `assets/search-index.js`.
pub(crate) const SEARCH_SCHEMA: u32 = 1;

/// The plain-text hint shown under a result: the summary, or the start of the body without one.
fn summary_of(record: Option<&PortableDocumentationRecordV1>, max_bytes: usize) -> String {
    let Some(record) = record else { return String::new() };
    let source = record
        .summary
        .as_deref()
        .filter(|summary| !summary.trim().is_empty())
        .unwrap_or(&record.body_markdown);
    plain_text(source, max_bytes)
}

struct Writer {
    out: String,
    first: bool,
}

impl Writer {
    fn entry(&mut self, title: &str, kind: &str, path: &str, anchor: Option<&str>, summary: &str) {
        if !self.first {
            self.out.push(',');
        }
        self.first = false;
        self.out.push_str("{\"title\":");
        push_json_string(&mut self.out, title);
        self.out.push_str(",\"kind\":");
        push_json_string(&mut self.out, kind);
        self.out.push_str(",\"path\":");
        push_json_string(&mut self.out, path);
        self.out.push_str(",\"anchor\":");
        match anchor {
            Some(anchor) => push_json_string(&mut self.out, anchor),
            None => self.out.push_str("null"),
        }
        self.out.push_str(",\"summary\":");
        push_json_string(&mut self.out, summary);
        self.out.push('}');
    }
}

/// The contents of `assets/search-index.js`.
///
/// Entries follow canonical page order, each page first and then its members in page
/// order, so the file depends only on the records. Fails with
/// [`SiteError::LimitExceeded`] when there would be more than `max_search_entries`.
pub(crate) fn script(pages: &BTreeMap<PageKey, PageModel<'_>>, router: &Router, root: &SitePath, limits: &SiteLimits) -> Result<String, SiteError> {
    let count: usize = pages
        .values()
        .map(|page| 1 + page.members.len() + page.bindings.len() + page.implementations.len())
        .sum();
    check("max_search_entries", count, limits.max_search_entries)?;
    let max = limits.max_search_summary_bytes;
    let mut writer = Writer {
        out: format!("window.TELOSDOC_INDEX={{\"schema\":{SEARCH_SCHEMA},\"entries\":["),
        first: true,
    };
    for (key, page) in pages {
        let (page_kind, owner_kind) = match key {
            PageKey::Module(_) => ("module", OwnerKind::Module),
            PageKey::Declaration { .. } => (
                page.header.as_ref().map_or("declaration", |header| header.kind.as_str()),
                OwnerKind::Declaration,
            ),
        };
        let path = href(
            router,
            root,
            &Target {
                page: key.clone(),
                anchor: None,
                kind: owner_kind,
            },
        );
        writer.entry(
            &page_label(key),
            page_kind,
            &path,
            None,
            &summary_of(page.header.as_ref().map(|header| header.record), max),
        );
        let anchored = page.members.iter().chain(&page.bindings).chain(&page.implementations);
        for member in anchored {
            writer.entry(
                &member.label,
                member.kind.as_str(),
                &path,
                member_anchor(member),
                &summary_of(Some(member.record), max),
            );
        }
    }
    writer.out.push_str("]};\n");
    Ok(writer.out)
}

fn member_anchor<'e>(entry: &'e Entry<'_>) -> Option<&'e str> {
    entry.placement.anchor.as_deref()
}
