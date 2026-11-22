//! Pure syntax diagnostic presentation shared by the compiler and frontends.

use serde_json::{Value, json};
use telos_ast::error::{SyntaxError, SyntaxErrorKind};
use telos_common::range::SourceRange;
use telos_diagnostics::{Label, LabelKind, RenderConfig, ReportNote, ReportSection, ReportSectionKind, Severity, SourceSnippet, format_diagnostic};

/// Source text and display path for a syntax error.
pub struct SyntaxDiagnosticSource<'a> {
    pub path: Option<&'a str>,
    pub text: &'a str,
}

/// Renders one syntax error with its stable code and parser expectations.
pub fn render_syntax_diagnostic(error: &SyntaxError, source: Option<SyntaxDiagnosticSource<'_>>, config: &RenderConfig) -> String {
    let title = syntax_headline(&error.kind);
    let range = SourceRange::from(error.range.clone());
    let snippets = source.map_or_else(Vec::new, |source| {
        vec![SourceSnippet {
            file: source.path.map(str::to_string),
            source: source.text,
            labels: vec![Label {
                span: range,
                text: title.as_str(),
                kind: LabelKind::Primary,
            }],
        }]
    });
    let mut sections = Vec::new();
    match &error.kind {
        SyntaxErrorKind::UnrecognizedToken { token, expected } => {
            sections.push(ReportSection {
                kind: ReportSectionKind::Context,
                lines: vec![format!("found: `{token}`"), format!("expected: {}", expected.join(", "))],
            });
        }
        SyntaxErrorKind::UnrecognizedEof { expected } => sections.push(ReportSection {
            kind: ReportSectionKind::Context,
            lines: vec!["found: end of file".into(), format!("expected: {}", expected.join(", "))],
        }),
        SyntaxErrorKind::ExtraToken { token } | SyntaxErrorKind::UnexpectedInput { token } => sections.push(ReportSection {
            kind: ReportSectionKind::Context,
            lines: vec![format!("found: `{token}`")],
        }),
        _ => {}
    }
    let notes = syntax_fix(error)
        .map(|(message, _)| {
            vec![ReportNote {
                message: message.to_string(),
                is_help: true,
            }]
        })
        .unwrap_or_default();
    format_diagnostic(Some(error.code()), Severity::Error, &title, &snippets, &notes, &sections, config)
}

/// Returns a protocol-neutral JSON object for a syntax error.
pub fn syntax_diagnostic_json(error: &SyntaxError, source: Option<&str>, path: Option<&str>) -> Value {
    let mut result = json!({
        "severity": "error",
        "code": error.code(),
        "message": syntax_headline(&error.kind),
        "family": "syntax",
        "primary": {
            "source": path,
            "range": {
                "start": json_position(source, error.range.start),
                "end": json_position(source, error.range.end),
            },
        },
        "related": [],
        "context": syntax_fields(&error.kind),
    });
    if let Some(expected) = syntax_expected(&error.kind) {
        result["expected"] = json!(expected);
    }
    if let Some(found) = syntax_found(&error.kind) {
        result["found"] = json!(found);
    }
    if let Some((message, range)) = syntax_fix(error) {
        result["fixes"] = json!([{
            "message": message,
            "range": {
                "start": json_position(source, range.start),
                "end": json_position(source, range.end),
            },
            "replacement": "",
        }]);
    }
    result
}

fn syntax_headline(kind: &SyntaxErrorKind) -> String {
    match kind {
        SyntaxErrorKind::UnrecognizedToken { expected, .. } if !expected.is_empty() => {
            format!("expected {} before the unexpected token", expected.join(" or "))
        }
        SyntaxErrorKind::UnrecognizedEof { expected } if !expected.is_empty() => {
            format!("expected {} before end of file", expected.join(" or "))
        }
        SyntaxErrorKind::ExtraToken { .. } => "unexpected extra input after the program".into(),
        SyntaxErrorKind::UnexpectedInput { .. } => "unexpected input".into(),
        _ => kind.to_string(),
    }
}

fn syntax_fix(error: &SyntaxError) -> Option<(&'static str, std::ops::Range<usize>)> {
    match &error.kind {
        SyntaxErrorKind::RetiredTypeData { fix_range } => Some(("Delete the `type ` prefix to declare ordinary `data`.", fix_range.clone())),
        _ => None,
    }
}

fn syntax_expected(kind: &SyntaxErrorKind) -> Option<&[String]> {
    match kind {
        SyntaxErrorKind::UnrecognizedToken { expected, .. } | SyntaxErrorKind::UnrecognizedEof { expected } => Some(expected),
        _ => None,
    }
}

fn syntax_found(kind: &SyntaxErrorKind) -> Option<&str> {
    match kind {
        SyntaxErrorKind::UnrecognizedToken { token, .. } | SyntaxErrorKind::ExtraToken { token } | SyntaxErrorKind::UnexpectedInput { token } => Some(token),
        SyntaxErrorKind::UnrecognizedEof { .. } => Some("end of file"),
        _ => None,
    }
}

fn syntax_fields(kind: &SyntaxErrorKind) -> Vec<String> {
    let mut fields = Vec::new();
    if let Some(found) = syntax_found(kind) {
        fields.push(format!("found: `{found}`"));
    }
    if let Some(expected) = syntax_expected(kind) {
        fields.push(format!("expected: {}", expected.join(", ")));
    }
    fields
}

fn json_position(source: Option<&str>, offset: usize) -> Value {
    match source {
        Some(source) => {
            let (line, column) = byte_offset_to_line_col(source, offset);
            json!({ "line": line, "column": column })
        }
        None => json!({ "byte": offset }),
    }
}

fn byte_offset_to_line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut end = offset.min(source.len());
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    let mut line = 1;
    let mut column = 1;
    for ch in source[..end].chars() {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_diagnostics::style::ColorMode;

    #[test]
    fn syntax_text_and_json_retain_expected_and_found_tokens() {
        let text = "let value = )\n";
        let error = telos_ast::parse_source(text, 0).expect_err("source has an unexpected token");
        let config = RenderConfig::from_env(ColorMode::Never, true);

        let rendered = render_syntax_diagnostic(
            &error,
            Some(SyntaxDiagnosticSource {
                path: Some("main.telos"),
                text,
            }),
            &config,
        );
        assert!(rendered.contains(&format!("error[{}]", error.code())));
        assert!(rendered.contains("main.telos"));
        assert!(rendered.contains("found: `)`"));
        assert!(rendered.contains("expected:"));

        let diagnostic = syntax_diagnostic_json(&error, Some(text), Some("main.telos"));
        assert_eq!(diagnostic["code"], error.code());
        assert_eq!(diagnostic["found"], ")");
        assert!(diagnostic["expected"].as_array().is_some_and(|expected| !expected.is_empty()));
        assert_eq!(diagnostic["primary"]["source"], "main.telos");

        let source_less = syntax_diagnostic_json(&error, None, None);
        assert_eq!(source_less["primary"]["range"]["start"]["byte"], error.range.start);
        assert!(source_less["primary"]["range"]["start"]["line"].is_null());

        let eof = telos_ast::parse_source("let value = ", 0).expect_err("source ends before the initializer");
        let eof_text = render_syntax_diagnostic(&eof, None, &config);
        assert!(eof_text.contains("found: end of file"));
        assert!(eof_text.contains("expected:"));
        let eof_json = syntax_diagnostic_json(&eof, None, None);
        assert_eq!(eof_json["found"], "end of file");
        assert!(eof_json["expected"].as_array().is_some_and(|expected| !expected.is_empty()));
    }

    #[test]
    fn retired_type_data_renders_stable_code_help_and_delete_fix() {
        let source = "type data Shape { Scalar }\n";
        let error = telos_ast::parse_source(source, 0).expect_err("retired type data is rejected");
        assert_eq!(error.code(), "data.retired-type-data");
        let SyntaxErrorKind::RetiredTypeData { fix_range } = &error.kind else {
            panic!("expected typed retired type-data diagnostic, got {:?}", error.kind);
        };
        assert_eq!(&source[fix_range.clone()], "type ");

        let config = RenderConfig::from_env(ColorMode::Never, true);
        let rendered = render_syntax_diagnostic(
            &error,
            Some(SyntaxDiagnosticSource {
                path: Some("main.telos"),
                text: source,
            }),
            &config,
        );
        assert!(rendered.contains("error[data.retired-type-data]"));
        assert!(rendered.contains("help: Delete the `type ` prefix to declare ordinary `data`."));

        let diagnostic = syntax_diagnostic_json(&error, Some(source), Some("main.telos"));
        assert_eq!(diagnostic["code"], "data.retired-type-data");
        assert_eq!(diagnostic["fixes"][0]["message"], "Delete the `type ` prefix to declare ordinary `data`.");
        assert_eq!(diagnostic["fixes"][0]["range"]["start"]["line"], 1);
        assert_eq!(diagnostic["fixes"][0]["range"]["start"]["column"], 1);
        assert_eq!(diagnostic["fixes"][0]["range"]["end"]["line"], 1);
        assert_eq!(diagnostic["fixes"][0]["range"]["end"]["column"], 6);
        assert_eq!(diagnostic["fixes"][0]["replacement"], "");

        let source_less = syntax_diagnostic_json(&error, None, None);
        assert_eq!(source_less["fixes"][0]["range"]["start"]["byte"], 0);
        assert_eq!(source_less["fixes"][0]["range"]["end"]["byte"], 5);
    }
}
