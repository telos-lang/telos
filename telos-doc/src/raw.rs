//! Raw documentation blocks and line trivia.

use phalcom_ast::CommentTriviaKind;
use phalcom_common::range::SourceRange;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DocCommentKind {
    Outer,
    Inner,
}

impl DocCommentKind {
    pub fn from_trivia_kind(kind: CommentTriviaKind) -> Option<Self> {
        match kind {
            CommentTriviaKind::OuterDoc => Some(DocCommentKind::Outer),
            CommentTriviaKind::InnerDoc => Some(DocCommentKind::Inner),
            _ => None,
        }
    }
}

/// A single documentation line mapped back to original source spans.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RawDocLine {
    /// Full byte span of this line in the source file (including marker `///` or `//!`).
    pub source_range: SourceRange,
    /// Byte span of the content in the source file (excluding marker and at most one leading ASCII space).
    pub content_range: SourceRange,
    /// Byte span of this line's content inside the normalized documentation string.
    pub normalized_range: SourceRange,
}

/// A contiguous block of documentation comment trivia.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawDocBlock {
    pub kind: DocCommentKind,
    /// Normalized Markdown text for the documentation block.
    pub text: Box<str>,
    /// Full span covering all lines in the documentation block.
    pub source_range: SourceRange,
    /// Mappings for each individual line in the block.
    pub lines: Box<[RawDocLine]>,
}
