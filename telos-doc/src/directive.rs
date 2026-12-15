//! Structured documentation directives (@param, @typeparam, @returns, @raises, @see, @expect.*, @msg, @issue, @note).

use crate::reference::DocReferenceSyntax;
use crate::syntax::DocMarkdownFragment;
use telos_common::range::SourceRange;

/// Canonical namespace of an `@expect` directive.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum ExpectationNamespace {
    Value,
    ValueStatic,
    Type,
    TypeRuntime,
    TypeBinding,
    Class,
    Diagnostic,
    Error,
    Stdout,
    Stderr,
    TupleLookupPresence,
    TupleLookupSlot,
    Unknown(Box<str>),
}

impl ExpectationNamespace {
    /// Parses a dotted suffix after `@expect` (empty string aliases `Value`).
    pub fn parse(suffix: &str) -> Self {
        match suffix {
            "" | "value" => Self::Value,
            "value.static" => Self::ValueStatic,
            "type" => Self::Type,
            "type.runtime" => Self::TypeRuntime,
            "type.binding" => Self::TypeBinding,
            "class" => Self::Class,
            "diagnostic" => Self::Diagnostic,
            "error" => Self::Error,
            "stdout" => Self::Stdout,
            "stderr" => Self::Stderr,
            "tuple.lookup.presence" => Self::TupleLookupPresence,
            "tuple.lookup.slot" => Self::TupleLookupSlot,
            other => Self::Unknown(other.into()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Value => "value",
            Self::ValueStatic => "value.static",
            Self::Type => "type",
            Self::TypeRuntime => "type.runtime",
            Self::TypeBinding => "type.binding",
            Self::Class => "class",
            Self::Diagnostic => "diagnostic",
            Self::Error => "error",
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
            Self::TupleLookupPresence => "tuple.lookup.presence",
            Self::TupleLookupSlot => "tuple.lookup.slot",
            Self::Unknown(raw) => raw.as_ref(),
        }
    }

    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown(_))
    }
}

/// A single labeled option inside `@expect.*(name: value, ...)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectationOption {
    pub name: Box<str>,
    pub name_range: SourceRange,
    pub value: Box<str>,
    pub value_range: SourceRange,
    pub range: SourceRange,
}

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
    Expect {
        namespace: ExpectationNamespace,
        namespace_range: SourceRange,
        options: Box<[ExpectationOption]>,
        payload: Box<str>,
        payload_range: SourceRange,
        is_multiline_literal: bool,
        range: SourceRange,
    },
    Msg {
        message: DocMarkdownFragment,
        range: SourceRange,
    },
    Issue {
        label: Box<str>,
        destination: Box<str>,
        raw: DocMarkdownFragment,
        range: SourceRange,
    },
    Note {
        note: DocMarkdownFragment,
        range: SourceRange,
    },
}

impl DocDirectiveSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Param { range, .. }
            | Self::TypeParam { range, .. }
            | Self::Returns { range, .. }
            | Self::Raises { range, .. }
            | Self::See { range, .. }
            | Self::Expect { range, .. }
            | Self::Msg { range, .. }
            | Self::Issue { range, .. }
            | Self::Note { range, .. } => *range,
        }
    }
}
