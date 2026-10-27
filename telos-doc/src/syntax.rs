//! Parsed documentation document syntax representation.

use crate::directive::DocDirectiveSyntax;
use crate::example::DocExampleSyntax;
use crate::reference::DocReferenceSyntax;
use phalcom_common::range::SourceRange;

/// A slice of Markdown prose retaining its source range mapping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocMarkdownFragment {
    pub text: Box<str>,
    pub source_range: SourceRange,
}

/// A parsed Telosdoc document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocDocumentSyntax {
    /// Initial summary paragraph, if present.
    pub summary: Option<DocMarkdownFragment>,
    /// Markdown body with recognized directive lines removed (including headings and prose).
    pub body: DocMarkdownFragment,
    /// Structured directives (@param, @typeparam, @returns, @raises, @see).
    pub directives: Box<[DocDirectiveSyntax]>,
    /// Semantic links detected within prose.
    pub references: Box<[DocReferenceSyntax]>,
    /// Code examples detected within fenced code blocks.
    pub examples: Box<[DocExampleSyntax]>,
    /// Full source range of the documentation.
    pub source_range: SourceRange,
}
