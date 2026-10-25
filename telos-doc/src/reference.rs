//! Semantic documentation reference syntax.

use phalcom_common::range::SourceRange;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DocMemberSide {
    /// Instance side member access (`#method(_)`, `Receiver#method(_)`).
    Instance,
    /// Class/type side static member access (`::factory(_)`, `Receiver::factory(_)`).
    Class,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocReferenceSyntax {
    /// A bare type, module, or declaration name: `[`String`]`, `[`collections.Vector`]`.
    LexicalDeclaration {
        path: Box<str>,
        range: SourceRange,
    },
    /// A member reference: `[`Object#methodFor(_)`]`, `[`Number::new(_)`]`, `[`#at(_)`]`.
    Member {
        owner: Option<Box<str>>,
        side: DocMemberSide,
        selector: Box<str>,
        range: SourceRange,
    },
    /// An external Markdown URL link: `[label](https://...)`.
    ExternalUrl {
        label: Box<str>,
        url: Box<str>,
        range: SourceRange,
    },
}

impl DocReferenceSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::LexicalDeclaration { range, .. } => *range,
            Self::Member { range, .. } => *range,
            Self::ExternalUrl { range, .. } => *range,
        }
    }
}
