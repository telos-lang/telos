//! Documentation comment normalization and block grouping.

use crate::raw::{DocCommentKind, RawDocBlock, RawDocLine};
use phalcom_ast::CommentTrivia;
use phalcom_common::range::SourceRange;

/// Normalizes and groups a sequence of comment trivia from a source file into contiguous `RawDocBlock`s.
///
/// Rules:
/// 1. Only contiguous `OuterDoc` or `InnerDoc` comments of the same kind form a block.
/// 2. An intervening ordinary comment or blank line (detected via source offset gaps) detaches blocks.
/// 3. Markers (`///` or `//!`) are stripped.
/// 4. At most one ASCII space (`0x20`) after the marker is removed.
/// 5. Remaining indentation and Unicode are preserved verbatim.
pub fn form_doc_blocks(source: &str, comments: &[CommentTrivia]) -> Vec<RawDocBlock> {
    let mut blocks = Vec::new();
    let mut current_lines: Vec<RawDocLine> = Vec::new();
    let mut current_kind: Option<DocCommentKind> = None;
    let mut normalized_text = String::new();
    let mut last_comment_end: Option<usize> = None;

    for comment in comments {
        let doc_kind = DocCommentKind::from_trivia_kind(comment.kind);

        if let Some(kind) = doc_kind {
            // Check if contiguous with previous line
            let is_contiguous = match last_comment_end {
                Some(prev_end) => {
                    // Check if between prev_end and comment.range.start there is at most one newline and whitespace
                    is_contiguous_line(source, prev_end, comment.range.start)
                }
                None => true,
            };

            if !is_contiguous || current_kind != Some(kind) {
                // Flush previous block
                if let (Some(k), false) = (current_kind, current_lines.is_empty()) {
                    let first = current_lines.first().unwrap().source_range;
                    let last = current_lines.last().unwrap().source_range;
                    blocks.push(RawDocBlock {
                        kind: k,
                        text: normalized_text.into_boxed_str(),
                        source_range: SourceRange::new(first.start, last.end),
                        lines: current_lines.into_boxed_slice(),
                    });
                    current_lines = Vec::new();
                    normalized_text = String::new();
                }
                current_kind = Some(kind);
            }

            // Normalize this line
            let raw_content = &source[comment.content_range.start..comment.content_range.end];
            let (stripped_content, offset) = if let Some(stripped) = raw_content.strip_prefix(' ') {
                (stripped, 1)
            } else {
                (raw_content, 0)
            };

            let content_start = comment.content_range.start + offset;
            let content_range = SourceRange::new(content_start, comment.content_range.end);

            if !normalized_text.is_empty() {
                normalized_text.push('\n');
            }
            let norm_start = normalized_text.len();
            normalized_text.push_str(stripped_content);
            let norm_end = normalized_text.len();

            current_lines.push(RawDocLine {
                source_range: comment.range,
                content_range,
                normalized_range: SourceRange::new(norm_start, norm_end),
            });

            last_comment_end = Some(comment.range.end);
        } else {
            // Non-doc comment (ordinary line or block): detaches any pending block
            if let (Some(k), false) = (current_kind, current_lines.is_empty()) {
                let first = current_lines.first().unwrap().source_range;
                let last = current_lines.last().unwrap().source_range;
                blocks.push(RawDocBlock {
                    kind: k,
                    text: normalized_text.into_boxed_str(),
                    source_range: SourceRange::new(first.start, last.end),
                    lines: current_lines.into_boxed_slice(),
                });
                current_lines = Vec::new();
                normalized_text = String::new();
            }
            current_kind = None;
            last_comment_end = Some(comment.range.end);
        }
    }

    // Flush trailing block
    if let (Some(k), false) = (current_kind, current_lines.is_empty()) {
        let first = current_lines.first().unwrap().source_range;
        let last = current_lines.last().unwrap().source_range;
        blocks.push(RawDocBlock {
            kind: k,
            text: normalized_text.into_boxed_str(),
            source_range: SourceRange::new(first.start, last.end),
            lines: current_lines.into_boxed_slice(),
        });
    }

    blocks
}

/// Checks if two comments are on consecutive lines without intervening blank lines or code.
fn is_contiguous_line(source: &str, prev_end: usize, next_start: usize) -> bool {
    if prev_end > next_start || next_start > source.len() {
        return false;
    }
    let gap = &source[prev_end..next_start];
    // Gap must contain at most one newline sequence (e.g. "\n" or "\r\n") followed only by horizontal spaces/tabs
    let mut newline_count = 0;
    let mut chars = gap.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            newline_count += 1;
        } else if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            newline_count += 1;
        } else if c != ' ' && c != '\t' {
            // Any other character means non-whitespace gap
            return false;
        }
    }
    // Exactly 1 newline means the next comment is on the immediate next line.
    // 0 newlines means on the same line (rare/illegal for line comments, but contiguous).
    // > 1 newlines means at least one blank line exists between them!
    newline_count <= 1
}
