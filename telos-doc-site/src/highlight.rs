//! Server-side token-class highlighting of example code (contract §12).
//!
//! Classes come from the language's own lexer, so the keyword set cannot drift
//! from the language. Only token-class `<span>`s are produced; every byte of the
//! source is emitted exactly once, escaped. A snippet the lexer rejects is not
//! highlighted: [`highlight`] returns `None` and the caller shows escaped text.

use crate::html::push_escaped;
use phalcom_ast::lexer::Lexer;
use phalcom_ast::token::Token;

/// Whether a fence or example language word selects highlighting.
pub(crate) fn is_phalcom_language(word: &str) -> bool {
    matches!(word, "telos" | "phalcom" | "ph")
}

fn class_of(token: &Token) -> Option<&'static str> {
    use Token::*;
    match token {
        Let | Const | Fn | Class | Data | Trait | Impl | Return | True | False | If | Else | While | For | Break | Continue | Import | From | Export
        | Expose | SelfKw | Super | In | As | Is | And | Or | Not | Static | Construct | Throw | Try | Where | TypeKw | Match | Native | Internal | Private
        | Protected | Module | Package | Foreign | Intrinsic | Primitive => Some("tok-kw"),
        String(_) | Char(_) | StringInterp(_) | QuotedSymbol(_) => Some("tok-str"),
        Int { .. } | Float(_) | Imaginary { .. } => Some("tok-num"),
        _ => None,
    }
}

/// Returns `source` as escaped HTML with token-class spans, or `None` when it cannot be tokenised.
pub(crate) fn highlight(source: &str) -> Option<String> {
    let mut lexer = Lexer::with_comment_capture(source);
    let mut spans: Vec<(usize, usize, &'static str)> = Vec::new();
    for item in lexer.by_ref() {
        let (start, token, end) = item.ok()?;
        if start < end
            && let Some(class) = class_of(&token)
        {
            spans.push((start, end, class));
        }
    }
    for comment in lexer.into_comments()? {
        spans.push((comment.range.start, comment.range.end, "tok-com"));
    }
    spans.sort_unstable();
    let mut out = String::with_capacity(source.len() * 2);
    let mut at = 0;
    for (start, end, class) in spans {
        if start < at || end > source.len() {
            continue;
        }
        push_escaped(&mut out, source.get(at..start)?);
        out.push_str("<span class=\"");
        out.push_str(class);
        out.push_str("\">");
        push_escaped(&mut out, source.get(start..end)?);
        out.push_str("</span>");
        at = end;
    }
    push_escaped(&mut out, source.get(at..)?);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(html: &str) -> String {
        let mut out = String::new();
        let mut in_tag = false;
        for c in html.chars() {
            match c {
                '<' => in_tag = true,
                '>' if in_tag => in_tag = false,
                c if !in_tag => out.push(c),
                _ => {}
            }
        }
        out.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&")
    }

    #[test]
    fn classes_cover_keywords_strings_numbers_and_comments() {
        let source = "let x = 42 // note\nlet s = \"a<b&c\"\n";
        let html = highlight(source).expect("lexes");
        assert!(html.contains("<span class=\"tok-kw\">let</span>"), "{html}");
        assert!(html.contains("<span class=\"tok-num\">42</span>"), "{html}");
        assert!(html.contains("<span class=\"tok-com\">// note</span>"), "{html}");
        assert!(html.contains("<span class=\"tok-str\">&quot;a&lt;b&amp;c&quot;</span>"), "{html}");
        assert!(!html.contains("<b"), "{html}");
    }

    #[test]
    fn output_without_spans_is_the_source() {
        for source in ["let x = 1", "fn f() { return \"<script>\" }", "// only a comment\n", ""] {
            if let Some(html) = highlight(source) {
                assert_eq!(strip(&html), source);
            }
        }
    }

    #[test]
    fn untokenisable_input_is_not_highlighted() {
        assert!(highlight("\"unterminated").is_none());
    }
}
