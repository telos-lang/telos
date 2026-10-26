//! Hostile-input corpus and a seeded fuzz for the Markdown renderer (`SITE-I2`).
//!
//! The renderer's output is scanned by an independent tag reader: every tag and
//! attribute must be on the allowlist, every attribute value must be a quoted
//! string without raw `<`, `>`, or `"`, and every `href` must be an allowed form.

use telos_doc_site::markdown::{LinkResolution, Mode, SemanticLinks, render};

struct Links;

impl SemanticLinks for Links {
    fn resolve(&self, target: &str) -> LinkResolution {
        if target == "A" {
            LinkResolution::Resolved {
                href: "../types/m.A.html#x".to_owned(),
            }
        } else {
            LinkResolution::Unresolved {
                reason: format!("no {target}"),
            }
        }
    }
}

const TAGS: &[&str] = &[
    "p",
    "a",
    "code",
    "pre",
    "em",
    "strong",
    "ul",
    "ol",
    "li",
    "blockquote",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "table",
    "thead",
    "tbody",
    "tr",
    "th",
    "td",
    "del",
    "span",
    "br",
    "input",
];
const ATTRIBUTES: &[&str] = &["href", "rel", "class", "title", "checked", "disabled", "type", "start"];
const VOID: &[&str] = &["hr", "br", "input"];

/// Scans `html` and panics with context on any construct outside the allowlist.
fn assert_inert(html: &str, source: &str) {
    let bytes = html.as_bytes();
    let mut index = 0;
    let mut depth: Vec<String> = Vec::new();
    while index < bytes.len() {
        if bytes[index] != b'<' {
            index += 1;
            continue;
        }
        let end = html[index..]
            .find('>')
            .unwrap_or_else(|| panic!("unterminated tag in {html:?} from {source:?}"))
            + index;
        let inner = &html[index + 1..end];
        let (closing, inner) = match inner.strip_prefix('/') {
            Some(rest) => (true, rest),
            None => (false, inner),
        };
        let name_end = inner.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(inner.len());
        let name = &inner[..name_end];
        assert!(TAGS.contains(&name), "tag `{name}` not allowed in {html:?} from {source:?}");
        if closing {
            assert_eq!(inner.len(), name.len(), "closing tag has attributes: {html:?}");
            assert_eq!(depth.pop().as_deref(), Some(name), "mismatched close in {html:?} from {source:?}");
        } else {
            check_attributes(&inner[name_end..], html, source);
            if !VOID.contains(&name) {
                depth.push(name.to_owned());
            }
        }
        index = end + 1;
    }
    assert!(depth.is_empty(), "unclosed {depth:?} in {html:?} from {source:?}");
}

fn check_attributes(mut rest: &str, html: &str, source: &str) {
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return;
        }
        let name_end = rest.find(|c: char| !(c.is_ascii_lowercase() || c == '-')).unwrap_or(rest.len());
        let name = &rest[..name_end];
        assert!(ATTRIBUTES.contains(&name), "attribute `{name}` not allowed in {html:?} from {source:?}");
        rest = &rest[name_end..];
        let Some(after) = rest.strip_prefix("=\"") else {
            assert!(matches!(name, "checked" | "disabled"), "valued attribute `{name}` without quotes in {html:?}");
            continue;
        };
        let close = after.find('"').unwrap_or_else(|| panic!("unterminated attribute value in {html:?}"));
        let value = &after[..close];
        assert!(!value.contains(['<', '>']), "raw angle bracket in attribute value {value:?}");
        if name == "href" {
            let lower = value.to_ascii_lowercase();
            let allowed = lower.starts_with("http://")
                || lower.starts_with("https://")
                || lower.starts_with("mailto:")
                || value.starts_with('#')
                || value.starts_with("../types/");
            assert!(allowed, "href `{value}` not allowed in {html:?} from {source:?}");
        }
        rest = &after[close + 1..];
    }
}

const HOSTILE: &[&str] = &[
    "<script>alert(1)</script>",
    "<SCRIPT SRC=//evil.example/x.js></SCRIPT>",
    "<img src=x onerror=alert(1)>",
    "<svg onload=alert(1)>",
    "<iframe src=javascript:alert(1)></iframe>",
    "<a href=\"javascript:alert(1)\">x</a>",
    "<div style=\"background:url(javascript:alert(1))\">x</div>",
    "<!-- --><script>alert(1)</script>",
    "<style>*{display:none}</style>",
    "<form action=//evil.example><input></form>",
    "[x](javascript:alert(1))",
    "[x](JaVaScRiPt:alert(1))",
    "[x](java\tscript:alert(1))",
    "[x](&#106;avascript:alert(1))",
    "[x](&#x6A;avascript:alert(1))",
    "[x](<javascript:alert(1)>)",
    "[x](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)",
    "[x](vbscript:msgbox(1))",
    "[x](file:///etc/passwd)",
    "[x](//evil.example/x)",
    "[x](\\\\evil.example\\x)",
    "[x](relative/path.html)",
    "[x](https://example.com \"t\" onclick=\"alert(1)\")",
    "[x](https://example.com \"\"><script>alert(1)</script>\")",
    "[x]: javascript:alert(1)\n\n[x]",
    "[x][r]\n\n[r]: javascript:alert(1)",
    "<javascript:alert(1)>",
    "<https://example.com/\"onmouseover=\"alert(1)>",
    "<a@b.c>",
    "![x](javascript:alert(1))",
    "![\"><script>alert(1)</script>](x.png)",
    "![x](https://tracker.example/pixel.gif)",
    "```\"><script>alert(1)</script>\nx\n```",
    "``` js onclick=alert(1)\nx\n```",
    "~~~<script>\nx\n~~~",
    "    <script>alert(1)</script>",
    "# <script>alert(1)</script>",
    "| <script> | b |\n|---|---|\n| <img src=x onerror=1> | 2 |",
    "- [ ] <script>\n- [x] <img src=x>",
    "[`A`] [`<script>alert(1)</script>`] [`\"onmouseover=\"x`]",
    "[\"><script>alert(1)</script>](https://example.com)",
    "> <script>alert(1)</script>",
    "&lt;script&gt;alert(1)&lt;/script&gt;",
    "<<script>script>alert(1)<</script>/script>",
    "\u{0}<script>\u{0}alert(1)",
    "[x](https://example.com/\u{2028}\"onclick=\"y)",
    "[a](#\"onclick=\"x)",
];

#[test]
fn hostile_corpus_is_inert() {
    for source in HOSTILE {
        for mode in [Mode::Block, Mode::Inline] {
            let rendered = render(source, &Links, mode);
            assert_inert(&rendered.html, source);
            let lower = rendered.html.to_ascii_lowercase();
            assert!(!lower.contains("<script"), "{source:?} -> {}", rendered.html);
            assert!(!lower.contains("href=\"javascript"), "{source:?} -> {}", rendered.html);
        }
    }
}

#[test]
fn authored_html_is_visible_text_not_markup() {
    let rendered = render("<b onclick=x>bold</b>", &Links, Mode::Block);
    assert!(rendered.html.contains("&lt;b onclick=x&gt;"), "{}", rendered.html);
    assert!(!rendered.html.contains("<b"));
}

#[test]
fn images_are_never_loaded() {
    let rendered = render("![alt text](https://tracker.example/p.gif)", &Links, Mode::Block);
    assert!(!rendered.html.contains("<img"), "{}", rendered.html);
    assert!(!rendered.html.contains("tracker.example"), "{}", rendered.html);
    assert!(rendered.html.contains("alt text"));
}

#[test]
fn external_links_carry_rel_and_nothing_else_dangerous() {
    let rendered = render("[x](https://example.com/a?b=\"c\")", &Links, Mode::Block);
    assert!(rendered.html.contains("rel=\"noopener noreferrer nofollow\""), "{}", rendered.html);
    assert!(!rendered.html.contains("target="));
}

/// A small deterministic generator; the fuzz must be reproducible.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn seeded_fuzz_never_escapes_the_allowlist() {
    const FRAGMENTS: &[&str] = &[
        "<script>",
        "</script>",
        "<img src=x onerror=1>",
        "[x](javascript:1)",
        "[x](https://e.com)",
        "![a](x)",
        "`",
        "``",
        "```",
        "~~~",
        "> ",
        "- ",
        "1. ",
        "10. ",
        "# ",
        "## ",
        "| a | b |\n|-|-|\n",
        "| c |\n",
        "[`A`]",
        "[`B`]",
        "[r]: javascript:x\n",
        "[r]",
        "\n",
        "\n\n",
        "  ",
        "&#106;avascript:",
        "<a href=\"x\">",
        "*",
        "**",
        "_",
        "~~",
        "<!--",
        "-->",
        "&lt;",
        "&",
        "\"",
        "'",
        "<",
        ">",
        "<<",
        "\\",
        "\t",
        "- [ ] ",
        "- [x] ",
        "<https://e.com>",
        "<a@b.c>",
        "word",
        "日本",
        "\u{0}",
        "[",
        "]",
        "(",
        ")",
        "!",
    ];
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    for _ in 0..4000 {
        let count = 1 + (rng.next() % 14) as usize;
        let source: String = (0..count).map(|_| FRAGMENTS[(rng.next() % FRAGMENTS.len() as u64) as usize]).collect();
        for mode in [Mode::Block, Mode::Inline] {
            let rendered = render(&source, &Links, mode);
            assert_inert(&rendered.html, &source);
        }
    }
}

#[test]
fn very_long_lines_and_deep_structures_do_not_overflow() {
    let long = "a".repeat(2_000_000);
    assert_eq!(render(&long, &Links, Mode::Inline).html.len(), long.len());
    for deep in [
        "> ".repeat(5000) + "x",
        "- ".repeat(5000) + "x",
        "*".repeat(5000) + "x" + &"*".repeat(5000),
        "[".repeat(5000) + &"]".repeat(5000),
    ] {
        let rendered = render(&deep, &Links, Mode::Block);
        assert_inert(&rendered.html, "deep");
    }
}

#[test]
fn the_scanner_itself_rejects_forbidden_constructs() {
    for bad in [
        "<script>x</script>",
        "<img src=\"x\">",
        "<a onclick=\"x\">y</a>",
        "<a href=\"javascript:1\">y</a>",
        "<p>unclosed",
        "<a href=\"x<y\">z</a>",
        "<a href=x>z</a>",
    ] {
        let outcome = std::panic::catch_unwind(|| assert_inert(bad, "self-test"));
        assert!(outcome.is_err(), "scanner accepted {bad:?}");
    }
    assert_inert("<p>ok <a rel=\"noopener\" href=\"#x\">y</a></p>", "self-test");
}
