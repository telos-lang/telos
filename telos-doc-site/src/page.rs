//! Page templates (contract §9, §10).

use crate::html::HtmlWriter;
use crate::label::{OwnerKind, reference_label};
use crate::links::{LinkIndex, PageLinks, Resolution, href};
use crate::markdown::{self, Mode};
use crate::model::{Entry, PageModel, group_of};
use crate::nav::Nav;
use crate::path::SitePath;
use crate::placement::{MemberGroup, PageKey};
use crate::route::Router;
use crate::{CompilerDiagnostic, PackageLabel, SiteDiagnostic};
use phalcom_compiler_artifact::presentation::{
    DocumentationCoverageV1, DocumentationRetentionV1, PortableDocDirectiveV1, PortableDocExampleModeV1, PortableDocReferenceV1,
};
use std::collections::BTreeMap;

const CSP: &str = "default-src 'none'; style-src 'self'; script-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'";

/// Picks the directives of one kind.
type DirectiveSelector = fn(&PortableDocDirectiveV1) -> bool;

/// What a page needs while rendering: the shared lookups and the diagnostic sink.
pub(crate) struct PageCtx<'a> {
    pub router: &'a Router,
    pub index: &'a LinkIndex,
    pub nav: &'a Nav,
    pub from: &'a SitePath,
    pub cross: &'a crate::compose::Cross,
    pub diagnostics: &'a mut Vec<SiteDiagnostic>,
}

impl<'a> PageCtx<'a> {
    /// The read-only view the shared layout needs, detached from the diagnostic sink.
    fn frame<'b>(&self, module: Option<&'b [String]>) -> Frame<'b>
    where
        'a: 'b,
    {
        Frame {
            router: self.router,
            nav: self.nav,
            from: self.from,
            module,
        }
    }
}

/// What the document layout needs: where the page is and which module it belongs to.
#[derive(Clone, Copy)]
struct Frame<'a> {
    router: &'a Router,
    nav: &'a Nav,
    from: &'a SitePath,
    /// The module whose page or declaration is shown; `None` for the overview and diagnostics.
    module: Option<&'a [String]>,
}

fn retention_name(retention: DocumentationRetentionV1) -> &'static str {
    match retention {
        DocumentationRetentionV1::None => "none",
        DocumentationRetentionV1::Public => "public",
        DocumentationRetentionV1::All => "all",
    }
}

pub(crate) fn module_name(module: &[String]) -> String {
    if module.is_empty() { "<root>".to_owned() } else { module.join(".") }
}

fn declaration_name(module: &[String], path: &[String]) -> String {
    if module.is_empty() {
        path.join(".")
    } else {
        format!("{}.{}", module.join("."), path.join("."))
    }
}

pub(crate) fn page_label(key: &PageKey) -> String {
    match key {
        PageKey::Module(module) => module_name(module),
        PageKey::Declaration { module, path } => declaration_name(module, path),
    }
}

/// The no-script sidebar: a bounded module list that the loader replaces with the full tree.
fn sidebar(w: &mut HtmlWriter, frame: Frame<'_>) {
    let fallback = frame.nav.fallback(frame.module);
    let shown = fallback.shown.len();
    let root = frame.from.root_prefix();
    w.open("nav", &[("class", "sidebar"), ("aria-label", "Modules")]);
    w.open("details", &[("class", "sidebar-details"), ("open", "")]);
    w.open("summary", &[]).text("Modules").close();
    w.open("div", &[("id", "sidebar-tree"), ("data-root", &root), ("data-current", frame.from.as_str())]);
    w.open("p", &[("class", "sidebar-title")]).text("Modules").close();
    w.open("ul", &[("class", "tree")]).newline();
    for module in fallback.shown {
        let url = href(
            frame.router,
            frame.from,
            &crate::links::Target {
                page: PageKey::Module(module.to_vec()),
                anchor: None,
                kind: OwnerKind::Module,
            },
        );
        w.open("li", &[]);
        if frame.module == Some(module) {
            w.open("a", &[("href", &url), ("aria-current", "page")]);
        } else {
            w.open("a", &[("href", &url)]);
        }
        w.text(&module_name(module)).close().close().newline();
    }
    w.close().newline();
    if fallback.total > shown {
        let home = format!("{root}index.html");
        w.open("p", &[("class", "sidebar-more")])
            .open("a", &[("href", &home)])
            .text(&format!("All {} modules", fallback.total))
            .close()
            .close()
            .newline();
    }
    w.close().close().close().newline();
}

/// Wraps `body` in the shared document layout.
fn layout(package: &PackageLabel, retention: DocumentationRetentionV1, frame: Frame<'_>, title: &str, body: impl FnOnce(&mut HtmlWriter)) -> String {
    let from = frame.from;
    let prefix = from.root_prefix();
    let stylesheet = format!("{prefix}assets/site.css");
    let nav_data = format!("{prefix}assets/nav.js");
    let index_data = format!("{prefix}assets/search-index.js");
    let search = format!("{prefix}assets/search.js");
    let loader = format!("{prefix}assets/site.js");
    let home = format!("{prefix}index.html");
    let diagnostics = format!("{prefix}diagnostics.html");
    let mut w = HtmlWriter::new();
    w.trusted("<!doctype html>\n");
    w.open("html", &[("lang", "en")]).newline();
    w.open("head", &[]).newline();
    w.void("meta", &[("charset", "utf-8")]).newline();
    w.void("meta", &[("name", "viewport"), ("content", "width=device-width, initial-scale=1")])
        .newline();
    w.void("meta", &[("http-equiv", "Content-Security-Policy"), ("content", CSP)]).newline();
    w.open("title", &[]).text(title).close().newline();
    w.void("link", &[("rel", "stylesheet"), ("href", &stylesheet)]).newline();
    w.open("script", &[("src", &nav_data), ("defer", "")]).close().newline();
    w.open("script", &[("src", &loader), ("defer", "")]).close().newline();
    w.open("script", &[("src", &index_data), ("defer", "")]).close().newline();
    w.open("script", &[("src", &search), ("defer", "")]).close().newline();
    w.close().newline();
    w.open("body", &[]).newline();
    w.open("a", &[("class", "skip-link"), ("href", "#main")])
        .text("Skip to content")
        .close()
        .newline();
    w.open("header", &[("class", "site-header")]);
    w.open("a", &[("class", "site-title"), ("href", &home)])
        .text(&format!("{} {}", package.name, package.version))
        .close();
    w.open("nav", &[("aria-label", "Site")]);
    w.open("a", &[("href", &home)]).text("Overview").close();
    w.open("a", &[("href", &diagnostics)]).text("Diagnostics").close();
    w.close();
    w.close().newline();
    w.open("div", &[("class", "layout")]).newline();
    sidebar(&mut w, frame);
    w.open("main", &[("id", "main")]).newline();
    body(&mut w);
    w.close().newline();
    w.close().newline();
    w.open("footer", &[("class", "site-footer")]);
    w.text(&format!("Documentation retention: {}. Generated by telos doc.", retention_name(retention)));
    w.close().newline();
    w.close().newline();
    w.close().newline();
    w.finish()
}

fn breadcrumbs(w: &mut HtmlWriter, ctx: &PageCtx<'_>, trail: &[(String, Option<String>)]) {
    w.open("nav", &[("class", "breadcrumbs"), ("aria-label", "Breadcrumbs")]);
    let home = format!("{}index.html", ctx.from.root_prefix());
    w.open("a", &[("href", &home)]).text("Overview").close();
    for (label, target) in trail {
        w.text(" › ");
        match target {
            Some(url) => {
                w.open("a", &[("href", url)]).text(label).close();
            }
            None => {
                w.open("span", &[("aria-current", "page")]).text(label).close();
            }
        }
    }
    w.close().newline();
}

fn heading(w: &mut HtmlWriter, level: u8) -> &mut HtmlWriter {
    let tag = match level {
        1 => "h1",
        2 => "h2",
        3 => "h3",
        _ => "h4",
    };
    w.open(tag, &[])
}

fn render_markdown(ctx: &mut PageCtx<'_>, entry: &Entry<'_>, text: &str, mode: Mode) -> String {
    let links = PageLinks {
        index: ctx.index,
        router: ctx.router,
        from: ctx.from,
        context: &entry.context,
        cross: ctx.cross,
    };
    let rendered = markdown::render(text, &links, mode);
    for used in &rendered.semantic {
        if let Some(reason) = &used.unresolved {
            let code = if reason.starts_with("ambiguous") {
                "site.link.ambiguous"
            } else {
                "site.link.unresolved"
            };
            ctx.diagnostics.push(SiteDiagnostic {
                code,
                owner: entry.label.clone(),
                message: format!("`{}`: {reason}", used.target),
            });
        }
    }
    if rendered.flattened {
        ctx.diagnostics.push(SiteDiagnostic {
            code: "site.markdown.too_deep",
            owner: entry.label.clone(),
            message: "nesting too deep; shown as preformatted text".to_owned(),
        });
    }
    rendered.html
}

fn reference_html(w: &mut HtmlWriter, ctx: &mut PageCtx<'_>, entry: &Entry<'_>, reference: &PortableDocReferenceV1) {
    let label = reference_label_text(reference);
    match ctx.index.resolve_reference(&entry.context, reference) {
        Resolution::Target(target) => {
            let url = href(ctx.router, ctx.from, &target);
            w.open("a", &[("class", "semantic"), ("href", &url)])
                .open("code", &[])
                .text(&label)
                .close()
                .close();
        }
        Resolution::External(url) => {
            w.open("a", &[("rel", "noopener noreferrer nofollow"), ("href", &url)]).text(&label).close();
        }
        Resolution::Unresolved(reason)
            if let Some(Ok(url)) = crate::compose::reference_text(reference).and_then(|text| ctx.cross.resolve_text(ctx.from, &text)) =>
        {
            let _ = reason;
            w.open("a", &[("class", "semantic"), ("href", &url)])
                .open("code", &[])
                .text(&label)
                .close()
                .close();
        }
        Resolution::Unresolved(reason) => {
            ctx.diagnostics.push(SiteDiagnostic {
                code: "site.link.unresolved",
                owner: entry.label.clone(),
                message: format!("`{label}`: {reason}"),
            });
            w.open("code", &[("class", "unresolved"), ("title", &reason)]).text(&label).close();
        }
        Resolution::Ambiguous(count) => {
            let reason = format!("ambiguous: {count} declarations match; qualify the name");
            ctx.diagnostics.push(SiteDiagnostic {
                code: "site.link.ambiguous",
                owner: entry.label.clone(),
                message: format!("`{label}`: {reason}"),
            });
            w.open("code", &[("class", "unresolved"), ("title", &reason)]).text(&label).close();
        }
    }
}

/// The authored text of a reference, without the `<url>` suffix `reference_label` adds.
fn reference_label_text(reference: &PortableDocReferenceV1) -> String {
    match reference {
        PortableDocReferenceV1::ExternalUrl { label, .. } => label.to_string(),
        other => reference_label(other),
    }
}

fn mode_name(mode: PortableDocExampleModeV1) -> &'static str {
    match mode {
        PortableDocExampleModeV1::Run => "run",
        PortableDocExampleModeV1::NoRun => "no_run",
        PortableDocExampleModeV1::CompileFail => "compile_fail",
        PortableDocExampleModeV1::Ignore => "ignore",
    }
}

fn render_directives(w: &mut HtmlWriter, ctx: &mut PageCtx<'_>, entry: &Entry<'_>) {
    let directives = &entry.record.directives;
    if directives.is_empty() {
        return;
    }
    w.open("dl", &[("class", "directives")]).newline();
    let sections: [(&str, DirectiveSelector); 5] = [
        ("Parameters", |d| matches!(d, PortableDocDirectiveV1::Param { .. })),
        ("Type parameters", |d| matches!(d, PortableDocDirectiveV1::TypeParam { .. })),
        ("Returns", |d| matches!(d, PortableDocDirectiveV1::Returns { .. })),
        ("Raises", |d| matches!(d, PortableDocDirectiveV1::Raises { .. })),
        ("See also", |d| matches!(d, PortableDocDirectiveV1::See { .. })),
    ];
    for (title, selects) in sections {
        let chosen = directives.iter().filter(|directive| selects(directive)).collect::<Vec<_>>();
        if chosen.is_empty() {
            continue;
        }
        w.open("dt", &[]).text(title).close().newline();
        for directive in chosen {
            w.open("dd", &[]);
            match directive {
                PortableDocDirectiveV1::Param { authored_name, description } | PortableDocDirectiveV1::TypeParam { authored_name, description } => {
                    w.open("code", &[]).text(authored_name).close();
                    if !description.is_empty() {
                        w.text(" — ");
                        let html = render_markdown(ctx, entry, description, Mode::Inline);
                        w.trusted(&html);
                    }
                }
                PortableDocDirectiveV1::Returns { description } => {
                    let html = render_markdown(ctx, entry, description, Mode::Inline);
                    w.trusted(&html);
                }
                PortableDocDirectiveV1::Raises { target, description } => {
                    reference_html(w, ctx, entry, target);
                    if !description.is_empty() {
                        w.text(" — ");
                        let html = render_markdown(ctx, entry, description, Mode::Inline);
                        w.trusted(&html);
                    }
                }
                PortableDocDirectiveV1::See { targets } => {
                    for (position, target) in targets.iter().enumerate() {
                        if position > 0 {
                            w.text(", ");
                        }
                        reference_html(w, ctx, entry, target);
                    }
                }
            }
            w.close().newline();
        }
    }
    w.close().newline();
}

fn render_examples(w: &mut HtmlWriter, entry: &Entry<'_>) {
    for example in entry.record.examples.iter() {
        w.open("figure", &[("class", "example")]);
        if let Some(mode) = example.mode {
            w.open("figcaption", &[]).text(mode_name(mode)).close();
        }
        let class = markdown::code_class(&example.language);
        match &class {
            Some(class) => w.open("pre", &[]).open("code", &[("class", class)]),
            None => w.open("pre", &[]).open("code", &[]),
        };
        let lexed = if example.language.is_empty() || crate::highlight::is_phalcom_language(&example.language) {
            crate::highlight::highlight(&example.source)
        } else {
            None
        };
        match lexed {
            Some(html) => w.trusted(&html),
            None => w.text(&example.source),
        };
        w.close().close().close().newline();
    }
}

/// Removes a leading copy of `summary` from `body`, comparing words so that line breaks inside
/// the summary paragraph do not defeat the match.
pub(crate) fn strip_summary<'a>(body: &'a str, summary: &str) -> &'a str {
    let mut rest = body;
    for word in summary.split_whitespace() {
        rest = rest.trim_start();
        match rest.strip_prefix(word) {
            Some(after) if after.is_empty() || after.starts_with(char::is_whitespace) => rest = after,
            Some(_) | None => return body,
        }
    }
    rest.trim_start()
}

/// The documentation of one entry: summary, body, directives, examples.
fn render_documentation(w: &mut HtmlWriter, ctx: &mut PageCtx<'_>, entry: &Entry<'_>) {
    let summary = entry.record.summary.as_deref().filter(|summary| !summary.is_empty());
    if let Some(summary) = summary {
        let html = render_markdown(ctx, entry, summary, Mode::Inline);
        w.open("p", &[("class", "summary")]).trusted(&html).close().newline();
    }
    // A body that repeats its own summary is shown once.
    let body = entry.record.body_markdown.trim();
    let body = match summary {
        Some(summary) => strip_summary(body, summary),
        None => body,
    };
    if !body.is_empty() {
        let html = render_markdown(ctx, entry, body, Mode::Block);
        w.open("div", &[("class", "body")]).newline().trusted(&html).close().newline();
    }
    render_directives(w, ctx, entry);
    render_examples(w, entry);
}

/// The member's label relative to the page that holds it.
fn member_display<'e>(entry: &'e Entry<'_>, container_label: &str) -> &'e str {
    entry
        .label
        .strip_prefix(container_label)
        .map(|rest| rest.trim_start_matches('.'))
        .filter(|rest| !rest.is_empty())
        .unwrap_or(&entry.label)
}

/// One group of the "on this page" list: a heading and its anchored members.
struct TocGroup<'e, 'r> {
    heading: &'static str,
    entries: Vec<&'e Entry<'r>>,
}

/// The "on this page" member list. Links are same-page fragments of the anchors
/// the member sections carry, so they cannot drift from the page body.
fn on_this_page(w: &mut HtmlWriter, groups: &[TocGroup<'_, '_>], container_label: &str) {
    if groups.iter().all(|group| group.entries.is_empty()) {
        return;
    }
    w.open("nav", &[("class", "page-toc"), ("aria-label", "On this page")]);
    w.open("p", &[("class", "toc-title")]).text("On this page").close().newline();
    w.open("ul", &[]).newline();
    for group in groups.iter().filter(|group| !group.entries.is_empty()) {
        w.open("li", &[]).open("span", &[("class", "toc-group")]).text(group.heading).close();
        w.open("ul", &[]);
        for entry in &group.entries {
            let link = format!("#{}", entry.placement.anchor.as_deref().unwrap_or_default());
            w.open("li", &[])
                .open("a", &[("href", &link)])
                .open("code", &[])
                .text(member_display(entry, container_label))
                .close()
                .close()
                .close();
        }
        w.close().close().newline();
    }
    w.close().close().newline();
}

/// Previous and next declaration of the same module, in canonical order.
fn pager(w: &mut HtmlWriter, ctx: &PageCtx<'_>, key: &PageKey) {
    let neighbors = ctx.nav.neighbors(key);
    if neighbors.previous.is_none() && neighbors.next.is_none() {
        return;
    }
    let link = |w: &mut HtmlWriter, relation: &'static str, target: &PageKey, arrow_first: bool| {
        let PageKey::Declaration { module, path } = target else { return };
        let url = href(
            ctx.router,
            ctx.from,
            &crate::links::Target {
                page: target.clone(),
                anchor: None,
                kind: OwnerKind::Declaration,
            },
        );
        let name = declaration_name(module, path);
        w.open("a", &[("rel", relation), ("href", &url)]);
        if arrow_first {
            w.text("← ").open("code", &[]).text(&name).close();
        } else {
            w.open("code", &[]).text(&name).close().text(" →");
        }
        w.close();
    };
    w.open("nav", &[("class", "pager"), ("aria-label", "Neighbouring declarations")]);
    if let Some(previous) = &neighbors.previous {
        link(w, "prev", previous, true);
    }
    if let Some(next) = &neighbors.next {
        link(w, "next", next, false);
    }
    w.close().newline();
}

fn render_member(w: &mut HtmlWriter, ctx: &mut PageCtx<'_>, entry: &Entry<'_>, container_label: &str) {
    let anchor = entry.placement.anchor.clone().unwrap_or_default();
    let display = member_display(entry, container_label);
    w.open("section", &[("class", "entry"), ("id", &anchor)]).newline();
    let link = format!("#{anchor}");
    heading(w, 3)
        .open("a", &[("class", "anchor"), ("href", &link), ("aria-label", "Link to this item")])
        .text("#")
        .close()
        .text(" ");
    w.open("code", &[])
        .text(display)
        .close()
        .text(" ")
        .open("span", &[("class", "kind")])
        .text(entry.kind.as_str())
        .close()
        .close()
        .newline();
    render_documentation(w, ctx, entry);
    w.close().newline();
}

fn coverage_text(coverage: &DocumentationCoverageV1) -> String {
    match coverage.total_symbols {
        0 => format!("{} documented (no documentable symbols counted)", coverage.documented_symbols),
        total => format!(
            "{} of {} symbols documented ({}%)",
            coverage.documented_symbols,
            total,
            u64::from(coverage.documented_symbols) * 100 / u64::from(total)
        ),
    }
}

/// A meter of documented against total symbols; omitted when nothing was counted.
fn coverage_meter(w: &mut HtmlWriter, coverage: &DocumentationCoverageV1) {
    if coverage.total_symbols == 0 {
        return;
    }
    let total = coverage.total_symbols.to_string();
    let documented = coverage.documented_symbols.min(coverage.total_symbols).to_string();
    w.open("p", &[("class", "coverage")])
        .open(
            "meter",
            &[("min", "0"), ("max", &total), ("value", &documented), ("aria-label", "Documentation coverage")],
        )
        .text(&coverage_text(coverage))
        .close()
        .close()
        .newline();
}

pub(crate) fn render_index(
    package: &PackageLabel,
    retention: DocumentationRetentionV1,
    coverage: &DocumentationCoverageV1,
    pages: &BTreeMap<PageKey, PageModel<'_>>,
    ctx: &PageCtx<'_>,
    diagnostic_count: usize,
    dependencies: &[(PackageLabel, String, bool)],
) -> String {
    let title = format!("{} {} documentation", package.name, package.version);
    layout(package, retention, ctx.frame(None), &title, |w| {
        heading(w, 1).text(&format!("{} {}", package.name, package.version)).close().newline();
        w.open("p", &[("class", "meta")])
            .text(&format!("Retention: {}. Coverage: {}.", retention_name(retention), coverage_text(coverage)))
            .close()
            .newline();
        coverage_meter(w, coverage);
        let diagnostics = format!("{}diagnostics.html", ctx.from.root_prefix());
        w.open("p", &[])
            .text("Documentation diagnostics: ")
            .open("a", &[("href", &diagnostics)])
            .text(&diagnostic_count.to_string())
            .close()
            .close()
            .newline();
        heading(w, 2).text("Modules").close().newline();
        w.open("ul", &[("class", "toc")]).newline();
        for (key, page) in pages {
            let PageKey::Module(module) = key else { continue };
            let url = href(
                ctx.router,
                ctx.from,
                &crate::links::Target {
                    page: key.clone(),
                    anchor: None,
                    kind: OwnerKind::Module,
                },
            );
            w.open("li", &[])
                .open("a", &[("href", &url)])
                .open("code", &[])
                .text(&module_name(module))
                .close()
                .close();
            if let Some(summary) = page
                .header
                .as_ref()
                .and_then(|header| header.record.summary.as_deref())
                .filter(|summary| !summary.is_empty())
            {
                let html = markdown::render(summary, &markdown::NoLinks, Mode::Inline).html;
                w.text(" — ").trusted(&html);
            }
            w.close().newline();
        }
        w.close().newline();
        if !dependencies.is_empty() {
            heading(w, 2).text("Dependencies").close().newline();
            w.open("ul", &[("class", "toc")]).newline();
            for (dependency, directory, documented) in dependencies {
                let label = format!("{} {}", dependency.name, dependency.version);
                w.open("li", &[]);
                if *documented {
                    let url = format!("{}{directory}/index.html", ctx.from.root_prefix());
                    w.open("a", &[("href", &url)]).text(&label).close();
                } else {
                    w.text(&label).text(" — no documentation retained");
                }
                w.close().newline();
            }
            w.close().newline();
        }
    })
}

pub(crate) fn render_module(
    package: &PackageLabel,
    retention: DocumentationRetentionV1,
    module: &[String],
    pages: &BTreeMap<PageKey, PageModel<'_>>,
    ctx: &mut PageCtx<'_>,
) -> String {
    let key = PageKey::Module(module.to_vec());
    let page = &pages[&key];
    let name = module_name(module);
    let title = format!("module {name} — {} {}", package.name, package.version);
    layout(package, retention, ctx.frame(Some(module)), &title, |w| {
        breadcrumbs(w, ctx, &[(name.clone(), None)]);
        heading(w, 1)
            .open("span", &[("class", "kind")])
            .text("module")
            .close()
            .text(" ")
            .open("code", &[])
            .text(&name)
            .close()
            .close()
            .newline();
        if let Some(header) = &page.header {
            render_documentation(w, ctx, header);
        }
        on_this_page(
            w,
            &[
                TocGroup {
                    heading: "Bindings",
                    entries: page.bindings.iter().collect(),
                },
                TocGroup {
                    heading: "Implementations",
                    entries: page.implementations.iter().collect(),
                },
            ],
            &name,
        );
        let declarations = pages
            .iter()
            .filter(|(candidate, _)| matches!(candidate, PageKey::Declaration { module: owner, .. } if owner == module))
            .collect::<Vec<_>>();
        if !declarations.is_empty() {
            heading(w, 2).text("Declarations").close().newline();
            w.open("ul", &[("class", "toc")]).newline();
            for (candidate, declaration) in declarations {
                let PageKey::Declaration { path, .. } = candidate else { continue };
                let url = href(
                    ctx.router,
                    ctx.from,
                    &crate::links::Target {
                        page: candidate.clone(),
                        anchor: None,
                        kind: OwnerKind::Declaration,
                    },
                );
                w.open("li", &[])
                    .open("a", &[("href", &url)])
                    .open("code", &[])
                    .text(&path.join("."))
                    .close()
                    .close();
                if let Some(header) = &declaration.header {
                    w.text(" ").open("span", &[("class", "kind")]).text(header.kind.as_str()).close();
                }
                if let Some(summary) = declaration
                    .header
                    .as_ref()
                    .and_then(|header| header.record.summary.as_deref())
                    .filter(|summary| !summary.is_empty())
                {
                    let html = markdown::render(summary, &markdown::NoLinks, Mode::Inline).html;
                    w.text(" — ").trusted(&html);
                }
                w.close().newline();
            }
            w.close().newline();
        }
        if !page.bindings.is_empty() {
            heading(w, 2).text("Bindings").close().newline();
            for entry in &page.bindings {
                render_member(w, ctx, entry, &name);
            }
        }
        if !page.implementations.is_empty() {
            heading(w, 2).text("Implementations").close().newline();
            for entry in &page.implementations {
                render_member(w, ctx, entry, &name);
            }
        }
    })
}

pub(crate) fn render_declaration(
    package: &PackageLabel,
    retention: DocumentationRetentionV1,
    key: &PageKey,
    pages: &BTreeMap<PageKey, PageModel<'_>>,
    ctx: &mut PageCtx<'_>,
) -> String {
    let PageKey::Declaration { module, .. } = key else {
        unreachable!("render_declaration is only called with declaration keys")
    };
    let page = &pages[key];
    let name = page_label(key);
    let title = format!("{name} — {} {}", package.name, package.version);
    layout(package, retention, ctx.frame(Some(module.as_slice())), &title, |w| {
        let module_url = href(
            ctx.router,
            ctx.from,
            &crate::links::Target {
                page: PageKey::Module(module.clone()),
                anchor: None,
                kind: OwnerKind::Module,
            },
        );
        breadcrumbs(w, ctx, &[(module_name(module), Some(module_url)), (name.clone(), None)]);
        let kind = page.header.as_ref().map(|header| header.kind.as_str()).unwrap_or("declaration");
        heading(w, 1)
            .open("span", &[("class", "kind")])
            .text(kind)
            .close()
            .text(" ")
            .open("code", &[])
            .text(&name)
            .close()
            .close()
            .newline();
        if let Some(header) = &page.header {
            render_documentation(w, ctx, header);
        }
        let mut groups: Vec<TocGroup<'_, '_>> = Vec::new();
        for entry in &page.members {
            let group = group_of(entry);
            match groups.last_mut() {
                Some(last) if last.heading == group.heading() => last.entries.push(entry),
                _ => groups.push(TocGroup {
                    heading: group.heading(),
                    entries: vec![entry],
                }),
            }
        }
        on_this_page(w, &groups, &name);
        let mut current: Option<MemberGroup> = None;
        for entry in &page.members {
            let group = group_of(entry);
            if current != Some(group) {
                heading(w, 2).text(group.heading()).close().newline();
                current = Some(group);
            }
            render_member(w, ctx, entry, &name);
        }
        pager(w, ctx, key);
    })
}

pub(crate) fn render_diagnostics(
    package: &PackageLabel,
    retention: DocumentationRetentionV1,
    compiler: &[CompilerDiagnostic],
    site: &[SiteDiagnostic],
    ctx: &mut PageCtx<'_>,
) -> String {
    let title = format!("Diagnostics — {} {}", package.name, package.version);
    layout(package, retention, ctx.frame(None), &title, |w| {
        breadcrumbs(w, ctx, &[("Diagnostics".to_owned(), None)]);
        heading(w, 1).text("Diagnostics").close().newline();
        heading(w, 2).text("Documentation diagnostics").close().newline();
        if compiler.is_empty() {
            w.open("p", &[]).text("None.").close().newline();
        } else {
            w.open("table", &[("class", "diagnostics")]).newline();
            w.open("thead", &[]).open("tr", &[]);
            for column in ["Severity", "Location", "Code", "Message"] {
                w.open("th", &[("scope", "col")]).text(column).close();
            }
            w.close().close().newline();
            w.open("tbody", &[]).newline();
            for diagnostic in compiler {
                w.open("tr", &[]);
                w.open("td", &[]).text(&diagnostic.severity).close();
                w.open("td", &[])
                    .open("code", &[])
                    .text(&format!("{}:{}:{}", diagnostic.module, diagnostic.line, diagnostic.column))
                    .close()
                    .close();
                w.open("td", &[]).open("code", &[]).text(&diagnostic.code).close().close();
                w.open("td", &[]).text(&diagnostic.message).close();
                w.close().newline();
            }
            w.close().close().newline();
        }
        heading(w, 2).text("Site diagnostics").close().newline();
        if site.is_empty() {
            w.open("p", &[]).text("None.").close().newline();
        } else {
            w.open("ul", &[]).newline();
            for diagnostic in site {
                w.open("li", &[])
                    .open("code", &[])
                    .text(diagnostic.code)
                    .close()
                    .text(" ")
                    .open("code", &[])
                    .text(&diagnostic.owner)
                    .close()
                    .text(&format!(": {}", diagnostic.message))
                    .close()
                    .newline();
            }
            w.close().newline();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::strip_summary;

    #[test]
    fn a_summary_repeated_across_line_breaks_is_stripped_once() {
        assert_eq!(
            strip_summary(
                "Ordered choice over\nalternatives, folded.\n\nMore.",
                "Ordered choice over alternatives, folded."
            ),
            "More."
        );
        assert_eq!(strip_summary("Same words.", "Same words."), "");
    }

    #[test]
    fn a_body_that_only_starts_like_the_summary_is_kept() {
        assert_eq!(
            strip_summary("Ordered choice differs here.", "Ordered choice over"),
            "Ordered choice differs here."
        );
        assert_eq!(strip_summary("Unrelated body.", "Summary"), "Unrelated body.");
        assert_eq!(strip_summary("Orderedx more", "Ordered"), "Orderedx more", "a word prefix is not a word match");
    }
}
