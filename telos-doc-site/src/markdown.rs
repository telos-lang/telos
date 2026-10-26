//! Inert Markdown rendering (contract §7).
//!
//! Markdown is parsed to events and each event is mapped to HTML by a single
//! `match` with no wildcard arm, so adding an event kind upstream is a compile
//! error here. Authored raw HTML is escaped, images are never loaded, and a link
//! becomes an `href` only when its scheme is on the allowlist (`SITE-I2`).

use crate::html::{escape, push_escaped};
use pulldown_cmark::{Alignment, BrokenLink, CodeBlockKind, CowStr, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};

/// Prefix that marks a destination the broken-link callback produced for a
/// `` [`target`] `` semantic link. It is trusted only on the callback's own
/// `*Unknown` link types, never on an authored link.
const SEMANTIC_MARKER: &str = "telosdoc-ref:";

/// Maximum container nesting before a document is shown as preformatted text instead.
pub const MAX_DEPTH: usize = 48;

/// How a semantic link target resolved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LinkResolution {
    /// Exactly one target; `href` is a relative URL the generator produced.
    Resolved {
        /// Relative URL, possibly with a fragment.
        href: String,
    },
    /// No single target; the text is shown as inert code.
    Unresolved {
        /// Why, for the tooltip and the site diagnostic.
        reason: String,
    },
}

/// Resolves the text of `` [`target`] `` links.
pub trait SemanticLinks {
    /// Resolves one authored target.
    fn resolve(&self, target: &str) -> LinkResolution;
}

/// A resolver that resolves nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLinks;

impl SemanticLinks for NoLinks {
    fn resolve(&self, _target: &str) -> LinkResolution {
        LinkResolution::Unresolved {
            reason: "links are not resolved here".to_owned(),
        }
    }
}

/// Block output (paragraphs, lists, …) or inline output (paragraph tags dropped).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Full block structure.
    Block,
    /// A single flowing line: used for summaries inside lists.
    Inline,
}

/// One semantic link found while rendering.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticUse {
    /// The authored target text.
    pub target: String,
    /// `Some(reason)` when the link did not resolve.
    pub unresolved: Option<String>,
}

/// The result of rendering one Markdown text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rendered {
    /// Escaped HTML, safe to splice into a page.
    pub html: String,
    /// Semantic links in document order.
    pub semantic: Vec<SemanticUse>,
    /// `true` when nesting exceeded [`MAX_DEPTH`] and the text was shown preformatted.
    pub flattened: bool,
}

/// What a link destination is allowed to become.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum UrlClass {
    /// `http`, `https`, or `mailto`.
    External(String),
    /// `#fragment` on the same page.
    Fragment(String),
    /// Anything else, including every relative or scheme-relative URL.
    Denied,
}

/// Classifies an authored link destination.
///
/// ASCII control characters and spaces are removed first, anywhere in the
/// string, because browsers ignore tabs and newlines inside a scheme
/// (`java\tscript:`). Percent-encoding is not decoded: a percent-encoded scheme
/// is not a scheme to a browser, so it classifies as relative and is denied.
pub(crate) fn classify_url(url: &str) -> UrlClass {
    let probe: String = url.chars().filter(|c| !c.is_ascii_control() && *c != ' ').collect();
    if let Some(fragment) = probe.strip_prefix('#') {
        return if fragment.chars().all(|c| !matches!(c, '"' | '<' | '>' | '\\')) {
            UrlClass::Fragment(probe)
        } else {
            UrlClass::Denied
        };
    }
    let Some((scheme, rest)) = probe.split_once(':') else {
        return UrlClass::Denied;
    };
    let mut characters = scheme.chars();
    let valid_scheme =
        characters.next().is_some_and(|c| c.is_ascii_alphabetic()) && characters.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    if !valid_scheme || rest.is_empty() {
        return UrlClass::Denied;
    }
    match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" | "mailto" => UrlClass::External(probe),
        _ => UrlClass::Denied,
    }
}

pub(crate) fn code_class(info: &str) -> Option<String> {
    let word = info.split_whitespace().next()?;
    let valid = !word.is_empty()
        && word.len() <= 32
        && word
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'+' | b'-'));
    valid.then(|| format!("language-{word}"))
}

fn heading_tag(level: HeadingLevel) -> (&'static str, &'static str) {
    match level {
        HeadingLevel::H1 => ("<h3>", "</h3>"),
        HeadingLevel::H2 => ("<h4>", "</h4>"),
        HeadingLevel::H3 => ("<h5>", "</h5>"),
        HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => ("<h6>", "</h6>"),
    }
}

fn alignment_class(alignment: Option<&Alignment>) -> &'static str {
    match alignment {
        Some(Alignment::Left) => " class=\"al\"",
        Some(Alignment::Center) => " class=\"ac\"",
        Some(Alignment::Right) => " class=\"ar\"",
        Some(Alignment::None) | None => "",
    }
}

fn parser_options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
}

/// Turns the shortcut reference ``[`Name`]`` into a link carrying the semantic marker.
fn semantic_reference<'i>(link: BrokenLink<'i>) -> Option<(CowStr<'i>, CowStr<'i>)> {
    let inner = link.reference.strip_prefix('`')?.strip_suffix('`')?;
    (!inner.trim().is_empty() && !inner.contains('`')).then(|| (CowStr::from(format!("{SEMANTIC_MARKER}{}", inner.trim())), CowStr::from("")))
}

/// The readable text of Markdown `text`, on one line and at most `max_bytes` long.
///
/// Markup contributes nothing: emphasis, links, images, and headings keep only their text, and raw
/// HTML is dropped. Whitespace runs become one space. A longer result is cut on a character
/// boundary and ends in `…`, which counts toward `max_bytes`. The scan stops early on very long
/// input, so the cost does not grow with the size of a body.
pub fn plain_text(text: &str, max_bytes: usize) -> String {
    let mut callback = semantic_reference;
    let parser = Parser::new_with_broken_link_callback(text, parser_options(), Some(&mut callback));
    let budget = max_bytes.saturating_mul(4).saturating_add(64);
    let mut out = String::new();
    for event in parser {
        match event {
            Event::Text(part) | Event::Code(part) => out.push_str(&part),
            Event::SoftBreak | Event::HardBreak | Event::Rule | Event::End(_) => out.push(' '),
            _ => {}
        }
        if out.len() > budget {
            break;
        }
    }
    let words = out.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate_with_ellipsis(words, max_bytes)
}

fn truncate_with_ellipsis(mut text: String, max_bytes: usize) -> String {
    const ELLIPSIS: char = '…';
    if text.len() <= max_bytes {
        return text;
    }
    let keep = max_bytes.saturating_sub(ELLIPSIS.len_utf8());
    let mut cut = keep.min(text.len());
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    text.truncate(cut);
    text.truncate(text.trim_end().len());
    if max_bytes >= ELLIPSIS.len_utf8() {
        text.push(ELLIPSIS);
    }
    text
}

/// Rewrites every semantic reference ``[`Name`]`` in `text` to an ordinary Markdown link.
///
/// `resolve` maps the authored target to a destination; a reference it cannot resolve becomes
/// inert inline code. Everything else, including authored links and raw HTML, is copied
/// unchanged, so the result is still inert Markdown for a consumer that renders it.
pub fn link_semantic_references(text: &str, resolve: &dyn Fn(&str) -> Option<String>) -> String {
    let mut callback = semantic_reference;
    let parser = Parser::new_with_broken_link_callback(text, parser_options(), Some(&mut callback));
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    let mut depth = 0usize;
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::Link {
                link_type: LinkType::ReferenceUnknown | LinkType::CollapsedUnknown | LinkType::ShortcutUnknown,
                dest_url,
                ..
            }) if depth == 0 && dest_url.starts_with(SEMANTIC_MARKER) => {
                let target = &dest_url[SEMANTIC_MARKER.len()..];
                out.push_str(&text[copied..range.start]);
                match resolve(target) {
                    Some(destination) => out.push_str(&format!("[`{target}`]({destination})")),
                    None => out.push_str(&format!("`{target}`")),
                }
                copied = range.end;
                depth = 1;
            }
            Event::Start(_) if depth > 0 => depth += 1,
            Event::End(_) if depth > 0 => depth -= 1,
            _ => {}
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// Renders `text` as inert HTML.
pub fn render(text: &str, links: &dyn SemanticLinks, mode: Mode) -> Rendered {
    let mut callback = semantic_reference;
    let parser = Parser::new_with_broken_link_callback(text, parser_options(), Some(&mut callback));

    let mut out = String::with_capacity(text.len() * 2);
    let mut semantic = Vec::new();
    let mut stack: Vec<&'static str> = Vec::new();
    let mut alignments: Vec<Alignment> = Vec::new();
    let mut in_head = false;
    // Source of a fenced block whose language is highlighted; flushed when the block ends.
    let mut code_source: Option<String> = None;
    let mut column = 0usize;
    let mut first_paragraph = true;

    for event in parser {
        match event {
            Event::Start(tag) => {
                if stack.len() >= MAX_DEPTH {
                    return flattened(text, mode);
                }
                match tag {
                    Tag::Paragraph => match mode {
                        Mode::Block => {
                            out.push_str("<p>");
                            stack.push("</p>\n");
                        }
                        Mode::Inline => {
                            if !first_paragraph {
                                out.push(' ');
                            }
                            first_paragraph = false;
                            stack.push("");
                        }
                    },
                    Tag::Heading { level, .. } => {
                        let (open, close) = heading_tag(level);
                        out.push_str(open);
                        stack.push(close);
                    }
                    Tag::BlockQuote(_) => {
                        out.push_str("<blockquote>\n");
                        stack.push("</blockquote>\n");
                    }
                    Tag::CodeBlock(kind) => {
                        out.push_str("<pre><code");
                        if let CodeBlockKind::Fenced(info) = &kind
                            && info.split_whitespace().next().is_some_and(crate::highlight::is_phalcom_language)
                        {
                            code_source = Some(String::new());
                        }
                        if let CodeBlockKind::Fenced(info) = &kind
                            && let Some(class) = code_class(info)
                        {
                            out.push_str(" class=\"");
                            out.push_str(&class);
                            out.push('"');
                        }
                        out.push('>');
                        stack.push("</code></pre>\n");
                    }
                    Tag::HtmlBlock => {
                        out.push_str("<pre class=\"raw-html\">");
                        stack.push("</pre>\n");
                    }
                    Tag::List(None) => {
                        out.push_str("<ul>\n");
                        stack.push("</ul>\n");
                    }
                    Tag::List(Some(start)) => {
                        if start == 1 {
                            out.push_str("<ol>\n");
                        } else {
                            out.push_str(&format!("<ol start=\"{start}\">\n"));
                        }
                        stack.push("</ol>\n");
                    }
                    Tag::Item => {
                        out.push_str("<li>");
                        stack.push("</li>\n");
                    }
                    Tag::Table(columns) => {
                        alignments = columns;
                        out.push_str("<table>\n");
                        stack.push("</tbody></table>\n");
                    }
                    Tag::TableHead => {
                        in_head = true;
                        column = 0;
                        out.push_str("<thead><tr>");
                        stack.push("</tr></thead><tbody>\n");
                    }
                    Tag::TableRow => {
                        column = 0;
                        out.push_str("<tr>");
                        stack.push("</tr>\n");
                    }
                    Tag::TableCell => {
                        let class = alignment_class(alignments.get(column));
                        column += 1;
                        if in_head {
                            out.push_str(&format!("<th{class}>"));
                            stack.push("</th>");
                        } else {
                            out.push_str(&format!("<td{class}>"));
                            stack.push("</td>");
                        }
                    }
                    Tag::Emphasis => {
                        out.push_str("<em>");
                        stack.push("</em>");
                    }
                    Tag::Strong => {
                        out.push_str("<strong>");
                        stack.push("</strong>");
                    }
                    Tag::Strikethrough => {
                        out.push_str("<del>");
                        stack.push("</del>");
                    }
                    Tag::Link { link_type, dest_url, .. } => {
                        let from_callback = matches!(link_type, LinkType::ShortcutUnknown | LinkType::ReferenceUnknown | LinkType::CollapsedUnknown);
                        match dest_url.strip_prefix(SEMANTIC_MARKER).filter(|_| from_callback) {
                            Some(target) => match links.resolve(target) {
                                LinkResolution::Resolved { href } => {
                                    out.push_str("<a class=\"semantic\" href=\"");
                                    push_escaped(&mut out, &href);
                                    out.push_str("\">");
                                    stack.push("</a>");
                                    semantic.push(SemanticUse {
                                        target: target.to_owned(),
                                        unresolved: None,
                                    });
                                }
                                LinkResolution::Unresolved { reason } => {
                                    out.push_str("<span class=\"unresolved\" title=\"");
                                    push_escaped(&mut out, &reason);
                                    out.push_str("\">");
                                    stack.push("</span>");
                                    semantic.push(SemanticUse {
                                        target: target.to_owned(),
                                        unresolved: Some(reason),
                                    });
                                }
                            },
                            None => {
                                let destination = if link_type == LinkType::Email && !dest_url.starts_with("mailto:") {
                                    format!("mailto:{dest_url}")
                                } else {
                                    dest_url.to_string()
                                };
                                match classify_url(&destination) {
                                    UrlClass::External(url) => {
                                        out.push_str("<a rel=\"noopener noreferrer nofollow\" href=\"");
                                        push_escaped(&mut out, &url);
                                        out.push_str("\">");
                                        stack.push("</a>");
                                    }
                                    UrlClass::Fragment(url) => {
                                        out.push_str("<a href=\"");
                                        push_escaped(&mut out, &url);
                                        out.push_str("\">");
                                        stack.push("</a>");
                                    }
                                    UrlClass::Denied => {
                                        out.push_str("<span class=\"denied-link\" title=\"link target not allowed\">");
                                        stack.push("</span>");
                                    }
                                }
                            }
                        }
                    }
                    Tag::Image { .. } => {
                        out.push_str("<span class=\"img-alt\">");
                        stack.push("</span>");
                    }
                    Tag::FootnoteDefinition(_)
                    | Tag::DefinitionList
                    | Tag::DefinitionListTitle
                    | Tag::DefinitionListDefinition
                    | Tag::Superscript
                    | Tag::Subscript
                    | Tag::MetadataBlock(_) => {
                        stack.push("");
                    }
                }
            }
            Event::End(end) => {
                if let TagEnd::TableHead = end {
                    in_head = false;
                }
                if let TagEnd::CodeBlock = end
                    && let Some(source) = code_source.take()
                {
                    match crate::highlight::highlight(&source) {
                        Some(html) => out.push_str(&html),
                        None => push_escaped(&mut out, &source),
                    }
                }
                if let Some(close) = stack.pop() {
                    out.push_str(close);
                }
            }
            Event::Text(text) if code_source.is_some() => {
                if let Some(source) = code_source.as_mut() {
                    source.push_str(&text);
                }
            }
            Event::Text(text) => push_escaped(&mut out, &text),
            Event::Code(code) | Event::InlineMath(code) | Event::DisplayMath(code) => {
                out.push_str("<code>");
                push_escaped(&mut out, &code);
                out.push_str("</code>");
            }
            Event::Html(html) | Event::InlineHtml(html) => push_escaped(&mut out, &html),
            Event::FootnoteReference(label) => {
                out.push_str("[^");
                push_escaped(&mut out, &label);
                out.push(']');
            }
            Event::SoftBreak => out.push('\n'),
            Event::HardBreak => out.push_str("<br>\n"),
            Event::Rule => out.push_str("<hr>\n"),
            Event::TaskListMarker(checked) => out.push_str(if checked {
                "<input type=\"checkbox\" disabled checked> "
            } else {
                "<input type=\"checkbox\" disabled> "
            }),
        }
    }
    Rendered {
        html: out,
        semantic,
        flattened: false,
    }
}

fn flattened(text: &str, mode: Mode) -> Rendered {
    let html = match mode {
        Mode::Block => format!("<pre class=\"raw-markdown\">{}</pre>\n", escape(text)),
        Mode::Inline => escape(text),
    };
    Rendered {
        html,
        semantic: Vec::new(),
        flattened: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed;
    impl SemanticLinks for Fixed {
        fn resolve(&self, target: &str) -> LinkResolution {
            match target {
                "Counter" => LinkResolution::Resolved {
                    href: "../types/counter.Counter.html".to_owned(),
                },
                other => LinkResolution::Unresolved {
                    reason: format!("no declaration named {other}"),
                },
            }
        }
    }

    fn html(text: &str) -> String {
        render(text, &Fixed, Mode::Block).html
    }

    #[test]
    fn plain_markdown_renders_structure() {
        assert_eq!(html("a *b* **c** `d`"), "<p>a <em>b</em> <strong>c</strong> <code>d</code></p>\n");
        assert_eq!(html("# H"), "<h3>H</h3>");
        assert_eq!(html("###### H"), "<h6>H</h6>");
        assert_eq!(html("- x\n- y"), "<ul>\n<li>x</li>\n<li>y</li>\n</ul>\n");
        assert!(html("1. a\n2. b").starts_with("<ol>"));
        assert!(html("3. a").starts_with("<ol start=\"3\">"));
        assert!(html("| a | b |\n|:-:|--:|\n| 1 | 2 |").contains("<th class=\"ac\">a</th><th class=\"ar\">b</th>"));
    }

    #[test]
    fn semantic_links_resolve_or_degrade() {
        let rendered = render("see [`Counter`] and [`Missing`]", &Fixed, Mode::Block);
        assert!(
            rendered
                .html
                .contains("<a class=\"semantic\" href=\"../types/counter.Counter.html\"><code>Counter</code></a>"),
            "{}",
            rendered.html
        );
        assert!(
            rendered
                .html
                .contains("<span class=\"unresolved\" title=\"no declaration named Missing\"><code>Missing</code></span>"),
            "{}",
            rendered.html
        );
        assert_eq!(
            rendered.semantic,
            vec![
                SemanticUse {
                    target: "Counter".into(),
                    unresolved: None
                },
                SemanticUse {
                    target: "Missing".into(),
                    unresolved: Some("no declaration named Missing".into())
                },
            ]
        );
    }

    #[test]
    fn an_authored_link_cannot_forge_a_semantic_link() {
        let rendered = render("[x](telosdoc-ref:Counter)", &Fixed, Mode::Block);
        assert!(!rendered.html.contains("semantic"), "{}", rendered.html);
        assert!(rendered.html.contains("denied-link"), "{}", rendered.html);
        assert!(rendered.semantic.is_empty());
        // A reference definition is a `Shortcut`, not a callback link.
        let rendered = render("[`Counter`]\n\n[`Counter`]: telosdoc-ref:Counter", &Fixed, Mode::Block);
        assert!(!rendered.html.contains("class=\"semantic\""), "{}", rendered.html);
    }

    #[test]
    fn other_broken_references_stay_literal() {
        assert_eq!(html("[nothing here]"), "<p>[nothing here]</p>\n");
        assert_eq!(html("[`a`b`]"), "<p>[<code>a</code>b`]</p>\n");
    }

    #[test]
    fn inline_mode_drops_paragraph_tags() {
        assert_eq!(render("one *two*\n\nthree", &Fixed, Mode::Inline).html, "one <em>two</em> three");
    }

    #[test]
    fn code_fence_class_is_allowlisted() {
        assert!(html("```telos\nx\n```").contains("<code class=\"language-telos\">"));
        assert!(html("```\"><script>\nx\n```").contains("<pre><code>"));
        assert!(!html("```\"><script>\nx\n```").contains("script>"));
        assert!(html("```Telos\nx\n```").contains("<pre><code>"), "upper-case info word is not on the allowlist");
    }

    #[test]
    fn url_classification() {
        use UrlClass::*;
        assert_eq!(classify_url("https://example.com/a?b=c#d"), External("https://example.com/a?b=c#d".into()));
        assert_eq!(classify_url("HTTP://EXAMPLE.COM"), External("HTTP://EXAMPLE.COM".into()));
        assert_eq!(classify_url("mailto:a@b.c"), External("mailto:a@b.c".into()));
        assert_eq!(classify_url("#anchor"), Fragment("#anchor".into()));
        for denied in [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(1)",
            "java\tscript:alert(1)",
            "java\nscript:alert(1)",
            " javascript:alert(1)",
            "\u{1}javascript:alert(1)",
            "data:text/html,<script>",
            "vbscript:x",
            "file:///etc/passwd",
            "//evil.example",
            "\\\\evil.example",
            "/abs",
            "relative/path",
            "../up",
            "%6Aavascript:alert(1)",
            "http:",
            ":x",
            "1http://x",
            "",
            "#\"onclick=\"x",
        ] {
            assert_eq!(classify_url(denied), Denied, "{denied:?}");
        }
    }

    #[test]
    fn nesting_beyond_the_limit_degrades_to_preformatted_text() {
        let deep = format!("{}x", "> ".repeat(MAX_DEPTH + 8));
        let rendered = render(&deep, &Fixed, Mode::Block);
        assert!(rendered.flattened);
        assert!(rendered.html.starts_with("<pre class=\"raw-markdown\">"));
        assert!(!render("> > > x", &Fixed, Mode::Block).flattened);
    }
    #[test]
    fn semantic_references_become_links_or_inert_code() {
        let resolve = |target: &str| (target == "Counter").then(|| "m.Counter".to_owned());
        assert_eq!(
            link_semantic_references("See [`Counter`] and [`Nope`], plus [a](https://x.y).", &resolve),
            "See [`Counter`](m.Counter) and `Nope`, plus [a](https://x.y)."
        );
        assert_eq!(link_semantic_references("no refs <b>", &resolve), "no refs <b>");
    }

    #[test]
    fn plain_text_keeps_only_readable_text() {
        assert_eq!(plain_text("**b** <b>x</b> [l](u)", 240), "b x l");
        assert_eq!(plain_text("See [`Name`] now", 240), "See Name now");
        assert_eq!(plain_text("# Title\n\nline one\nline two", 240), "Title line one line two");
        assert!(!plain_text("<script>alert(1)</script> [x](javascript:alert(1))", 240).contains('<'));
    }

    #[test]
    fn plain_text_truncates_on_character_boundaries() {
        let text = "é".repeat(200);
        for max in 0..40 {
            let out = plain_text(&text, max);
            assert!(out.len() <= max, "{max}: {}", out.len());
        }
        let out = plain_text(&text, 11);
        assert!(out.ends_with('…') && out.len() <= 11);
        assert_eq!(plain_text("short", 240), "short");
    }

    #[test]
    fn plain_text_survives_deep_nesting_and_long_input() {
        let nested = format!("{}x", "> ".repeat(5_000));
        assert!(plain_text(&nested, 240).len() <= 240);
        let long = "word ".repeat(1_000_000);
        assert!(plain_text(&long, 240).len() <= 240);
    }
}
