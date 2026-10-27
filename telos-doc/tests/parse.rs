use phalcom_ast::scan_comment_trivia;
use telos_doc::{
    DocCommentKind, DocDiagnosticCode, DocDirectiveSyntax, DocExampleMode, DocMemberSide, DocReferenceSyntax, form_doc_blocks, parse_documentation,
};

#[test]
fn normalizes_and_extracts_summary_and_body() {
    let source = r#"
/// First line of summary.
/// Second line of summary.
///
/// Detailed body paragraph.
///
///     Indented code block in markdown.
///
/// ## Complexity
/// O(1).
"#;
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].kind, DocCommentKind::Outer);

    let parsed = parse_documentation(&blocks[0]);
    assert!(parsed.diagnostics.is_empty());

    let summary = parsed.document.summary.expect("has summary");
    assert_eq!(summary.text.as_ref(), "First line of summary. Second line of summary.");
    assert!(parsed.document.body.text.contains("Detailed body paragraph."));
    assert!(parsed.document.body.text.contains("    Indented code block in markdown."));
}

#[test]
fn parses_directives_with_whitespace_and_em_dash() {
    let source = r#"
/// Transforms the element.
///
/// @typeparam U The type of successful value produced.
/// @param f A callback that transforms the value.
///     Continuation line for param description.
/// @param other — Another target with em-dash.
/// @returns The transformed result.
/// @raises IndexError — If the index is out of bounds.
/// @see [`String`] [`Object#methodFor(_)`]
"#;
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    assert_eq!(blocks.len(), 1);

    let parsed = parse_documentation(&blocks[0]);
    assert!(parsed.diagnostics.is_empty());
    assert_eq!(parsed.document.directives.len(), 6);

    // 1. @typeparam U
    match &parsed.document.directives[0] {
        DocDirectiveSyntax::TypeParam { name, description, .. } => {
            assert_eq!(name.as_ref(), "U");
            assert_eq!(description.text.as_ref(), "The type of successful value produced.");
        }
        other => panic!("expected TypeParam, got {other:?}"),
    }

    // 2. @param f (multiline)
    match &parsed.document.directives[1] {
        DocDirectiveSyntax::Param { name, description, .. } => {
            assert_eq!(name.as_ref(), "f");
            assert_eq!(
                description.text.as_ref(),
                "A callback that transforms the value. Continuation line for param description."
            );
        }
        other => panic!("expected Param, got {other:?}"),
    }

    // 3. @param other with em dash
    match &parsed.document.directives[2] {
        DocDirectiveSyntax::Param { name, description, .. } => {
            assert_eq!(name.as_ref(), "other");
            assert_eq!(description.text.as_ref(), "Another target with em-dash.");
        }
        other => panic!("expected Param, got {other:?}"),
    }

    // 4. @returns
    match &parsed.document.directives[3] {
        DocDirectiveSyntax::Returns { description, .. } => {
            assert_eq!(description.text.as_ref(), "The transformed result.");
        }
        other => panic!("expected Returns, got {other:?}"),
    }

    // 5. @raises IndexError
    match &parsed.document.directives[4] {
        DocDirectiveSyntax::Raises { target, description, .. } => {
            assert_eq!(
                target,
                &DocReferenceSyntax::LexicalDeclaration {
                    path: "IndexError".into(),
                    range: target.range(),
                }
            );
            assert_eq!(description.text.as_ref(), "If the index is out of bounds.");
        }
        other => panic!("expected Raises, got {other:?}"),
    }

    // 6. @see [`String`] [`Object#methodFor(_)`]
    match &parsed.document.directives[5] {
        DocDirectiveSyntax::See { targets, .. } => {
            assert_eq!(targets.len(), 2);
            assert_eq!(
                targets[0],
                DocReferenceSyntax::LexicalDeclaration {
                    path: "String".into(),
                    range: targets[0].range(),
                }
            );
            assert_eq!(
                targets[1],
                DocReferenceSyntax::Member {
                    owner: Some("Object".into()),
                    side: DocMemberSide::Instance,
                    selector: "methodFor(_)".into(),
                    range: targets[1].range(),
                }
            );
        }
        other => panic!("expected See, got {other:?}"),
    }
}

#[test]
fn parses_multiple_inline_directives_and_removes_them_from_markdown_body() {
    let source = "/// Draws a sample.\n///\n/// @typeparam G — A concrete [Generator] type. @param generator — Supplies entropy. @returns A sampled value. @raises RandomError — When entropy is unavailable. @see [`Distribution`]";
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    let parsed = parse_documentation(&blocks[0]);

    assert!(parsed.diagnostics.is_empty());
    assert_eq!(parsed.document.directives.len(), 5);
    assert!(parsed.document.body.text.contains("Draws a sample."));
    assert!(!parsed.document.body.text.contains("@typeparam"));
    assert!(!parsed.document.body.text.contains("@param"));
    assert!(!parsed.document.body.text.contains("@returns"));

    match &parsed.document.directives[0] {
        DocDirectiveSyntax::TypeParam { name, description, .. } => {
            assert_eq!(name.as_ref(), "G");
            assert_eq!(description.text.as_ref(), "A concrete [Generator] type.");
        }
        other => panic!("expected TypeParam, got {other:?}"),
    }
    match &parsed.document.directives[1] {
        DocDirectiveSyntax::Param { name, description, .. } => {
            assert_eq!(name.as_ref(), "generator");
            assert_eq!(description.text.as_ref(), "Supplies entropy.");
        }
        other => panic!("expected Param, got {other:?}"),
    }
    match &parsed.document.directives[2] {
        DocDirectiveSyntax::Returns { description, .. } => {
            assert_eq!(description.text.as_ref(), "A sampled value.");
        }
        other => panic!("expected Returns, got {other:?}"),
    }
    assert!(matches!(parsed.document.directives[3], DocDirectiveSyntax::Raises { .. }));
    assert!(matches!(parsed.document.directives[4], DocDirectiveSyntax::See { .. }));
}

#[test]
fn inert_directives_inside_code_fences() {
    let source = r#"
/// Demonstrates doc directive syntax.
///
/// ```telos no_run
/// @param x This should not be a directive!
/// let y = 10;
/// ```
"#;
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    assert_eq!(blocks.len(), 1);

    let parsed = parse_documentation(&blocks[0]);
    assert!(parsed.diagnostics.is_empty());
    assert_eq!(parsed.document.directives.len(), 0);
    assert_eq!(parsed.document.examples.len(), 1);

    let example = &parsed.document.examples[0];
    assert_eq!(example.language.as_ref(), "telos");
    assert_eq!(example.mode, Some(DocExampleMode::NoRun));
    assert!(example.source.contains("@param x This should not be a directive!"));
}

#[test]
fn detaches_on_intervening_comment_or_blank_line() {
    let source = "/// First block\n\n/// Second block\n// ordinary comment\n/// Third block";
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0].text.as_ref(), "First block");
    assert_eq!(blocks[1].text.as_ref(), "Second block");
    assert_eq!(blocks[2].text.as_ref(), "Third block");
}

#[test]
fn reports_unclosed_fence_diagnostic() {
    let source = "/// Summary\n/// ```telos\n/// let x = 1;\n";
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    let parsed = parse_documentation(&blocks[0]);
    assert_eq!(parsed.diagnostics.len(), 1);
    assert_eq!(parsed.diagnostics[0].code, DocDiagnosticCode::UnclosedFence);
}

#[test]
fn extracts_semantic_links() {
    let source = "/// See [`collections.Vector`] and [`Number::new(_)`] and [`#size`].";
    let trivia = scan_comment_trivia(source).expect("lexes trivia");
    let blocks = form_doc_blocks(source, &trivia);
    let parsed = parse_documentation(&blocks[0]);
    assert_eq!(parsed.document.references.len(), 3);

    assert_eq!(
        parsed.document.references[0],
        DocReferenceSyntax::LexicalDeclaration {
            path: "collections.Vector".into(),
            range: parsed.document.references[0].range(),
        }
    );
    assert_eq!(
        parsed.document.references[1],
        DocReferenceSyntax::Member {
            owner: Some("Number".into()),
            side: DocMemberSide::Class,
            selector: "new(_)".into(),
            range: parsed.document.references[1].range(),
        }
    );
    assert_eq!(
        parsed.document.references[2],
        DocReferenceSyntax::Member {
            owner: None,
            side: DocMemberSide::Instance,
            selector: "size".into(),
            range: parsed.document.references[2].range(),
        }
    );
}
