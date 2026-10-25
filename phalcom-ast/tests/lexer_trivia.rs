use phalcom_ast::{CommentTriviaKind, scan_comment_trivia};

#[test]
fn scans_outer_doc_comment() {
    let source = "/// Outer doc comment\nclass Example {}";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 1);
    let doc = &trivia[0];
    assert_eq!(doc.kind, CommentTriviaKind::OuterDoc);
    assert_eq!(&source[doc.range.start..doc.range.end], "/// Outer doc comment");
    assert_eq!(&source[doc.content_range.start..doc.content_range.end], " Outer doc comment");
}

#[test]
fn scans_inner_doc_comment() {
    let source = "//! Inner module documentation\nfrom .foo import bar";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 1);
    let doc = &trivia[0];
    assert_eq!(doc.kind, CommentTriviaKind::InnerDoc);
    assert_eq!(&source[doc.range.start..doc.range.end], "//! Inner module documentation");
    assert_eq!(&source[doc.content_range.start..doc.content_range.end], " Inner module documentation");
}

#[test]
fn distinguishes_ordinary_and_quad_slash_comments() {
    let source = "// regular comment\n//// four slashes is regular\n// ! space before bang\n/// genuine doc";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 4);
    assert_eq!(trivia[0].kind, CommentTriviaKind::OrdinaryLine);
    assert_eq!(trivia[1].kind, CommentTriviaKind::OrdinaryLine);
    assert_eq!(trivia[2].kind, CommentTriviaKind::OrdinaryLine);
    assert_eq!(trivia[3].kind, CommentTriviaKind::OuterDoc);
}

#[test]
fn ignores_doc_sigils_inside_strings_and_chars() {
    let source = "let s = \"/// not a comment\";\nlet m = \"\"\"\n    //! also not a comment\n\"\"\"\nlet c = '/';\n/// genuine doc\nlet x = 42;";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 1);
    assert_eq!(trivia[0].kind, CommentTriviaKind::OuterDoc);
    assert_eq!(&source[trivia[0].range.start..trivia[0].range.end], "/// genuine doc");
}

#[test]
fn scans_block_comments() {
    let source = "/* block comment */\n/// doc comment";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 2);
    assert_eq!(trivia[0].kind, CommentTriviaKind::OrdinaryBlock);
    assert_eq!(&source[trivia[0].range.start..trivia[0].range.end], "/* block comment */");
    assert_eq!(&source[trivia[0].content_range.start..trivia[0].content_range.end], " block comment ");
    assert_eq!(trivia[1].kind, CommentTriviaKind::OuterDoc);
}

#[test]
fn handles_shebang_and_trailing_comments() {
    let source = "#!/usr/bin/env phalcom\nclass A {}\n/// trailing at EOF";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 2);
    assert_eq!(trivia[0].kind, CommentTriviaKind::OrdinaryLine);
    assert_eq!(&source[trivia[0].range.start..trivia[0].range.end], "#!/usr/bin/env phalcom");
    assert_eq!(trivia[1].kind, CommentTriviaKind::OuterDoc);
    assert_eq!(&source[trivia[1].range.start..trivia[1].range.end], "/// trailing at EOF");
}

#[test]
fn handles_empty_doc_lines() {
    let source = "///\n/// Second line\n//!\n";
    let trivia = scan_comment_trivia(source).expect("scan succeeds");
    assert_eq!(trivia.len(), 3);
    assert_eq!(trivia[0].kind, CommentTriviaKind::OuterDoc);
    assert_eq!(trivia[0].content_range.len(), 0);
    assert_eq!(trivia[1].kind, CommentTriviaKind::OuterDoc);
    assert_eq!(&source[trivia[1].content_range.start..trivia[1].content_range.end], " Second line");
    assert_eq!(trivia[2].kind, CommentTriviaKind::InnerDoc);
    assert_eq!(trivia[2].content_range.len(), 0);
}
