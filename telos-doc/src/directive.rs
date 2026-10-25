//! Structured documentation directives (@param, @typeparam, @returns, @raises, @see).

use crate::reference::DocReferenceSyntax;
use crate::syntax::DocMarkdownFragment;
use phalcom_common::range::SourceRange;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocDirectiveSyntax {
    Param {
        name: Box<str>,
        description: DocMarkdownFragment,
        range: SourceRange,
    },
    TypeParam {
        name: Box<str>,
        description: DocMarkdownFragment,
        range: SourceRange,
    },
    Returns {
        description: DocMarkdownFragment,
        range: SourceRange,
    },
    Raises {
        target: DocReferenceSyntax,
        description: DocMarkdownFragment,
        range: SourceRange,
    },
    See {
        targets: Box<[DocReferenceSyntax]>,
        range: SourceRange,
    },
}

impl DocDirectiveSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Param { range, .. } => *range,
            Self::TypeParam { range, .. } => *range,
            Self::Returns { range, .. } => *range,
            Self::Raises { range, .. } => *range,
            Self::See { range, .. } => *range,
        }
    }
}
