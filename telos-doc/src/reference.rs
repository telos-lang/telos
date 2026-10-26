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
    LexicalDeclaration { path: Box<str>, range: SourceRange },
    /// A member reference: `[`Object#methodFor(_)`]`, `[`Number::new(_)`]`, `[`#at(_)`]`.
    Member {
        owner: Option<Box<str>>,
        side: DocMemberSide,
        selector: Box<str>,
        range: SourceRange,
    },
    /// An external Markdown URL link: `[label](https://...)`.
    ExternalUrl { label: Box<str>, url: Box<str>, range: SourceRange },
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

/// The target of a semantic reference, without any source position.
///
/// This is the one grammar for the text between the backticks of
/// `` [`target`] ``; consumers that only hold the text (renderers resolving
/// links in stored Markdown) use it instead of re-implementing the syntax.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceTarget {
    /// A bare type, module, or declaration path.
    LexicalDeclaration {
        /// Dot-separated path as authored.
        path: Box<str>,
    },
    /// A member reference, optionally relative to the enclosing owner.
    Member {
        /// Receiver as authored, or `None` for a relative member.
        owner: Option<Box<str>>,
        /// Instance (`#`) or class (`::`) side.
        side: DocMemberSide,
        /// Member selector as authored.
        selector: Box<str>,
    },
}

/// Parses the text between the backticks of a semantic reference.
///
/// Surrounding `[`, `]`, and backtick characters are ignored. `#` selects the
/// instance side and is tried before `::`, matching the documentation parser.
pub fn parse_reference_target(raw: &str) -> ReferenceTarget {
    let clean = raw.trim_matches(|c| c == '[' || c == ']' || c == '`');
    if let Some((owner, selector)) = clean.split_once('#') {
        ReferenceTarget::Member {
            owner: (!owner.is_empty()).then(|| owner.into()),
            side: DocMemberSide::Instance,
            selector: selector.into(),
        }
    } else if let Some((owner, selector)) = clean.split_once("::") {
        ReferenceTarget::Member {
            owner: (!owner.is_empty()).then(|| owner.into()),
            side: DocMemberSide::Class,
            selector: selector.into(),
        }
    } else {
        ReferenceTarget::LexicalDeclaration { path: clean.into() }
    }
}
