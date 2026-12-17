//! Diagnostic types for Telosdoc syntax and validation.

use telos_common::range::SourceRange;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DocDiagnosticSeverity {
    Error,
    Warning,
    Info,
    Hint,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DocDiagnosticCode {
    Dangling,
    MisplacedInnerDoc,
    DuplicateModuleDoc,
    MissingSummary,
    UnknownDirective,
    InvalidDirective,
    DuplicateParam,
    UnknownParameter,
    DuplicateTypeParam,
    UnknownTypeParam,
    InvalidReturns,
    UnresolvedReference,
    AmbiguousReference,
    RaisesNotDeclared,
    UnclosedFence,
    InvalidExampleMode,
    LegacyDirective,
    LegacyModuleDocumentation,
    LegacyModuleDocumentationShadowed,
    UnknownExpectationNamespace,
}

impl DocDiagnosticCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dangling => "telosdoc.dangling",
            Self::MisplacedInnerDoc => "telosdoc.misplaced_inner_doc",
            Self::DuplicateModuleDoc => "telosdoc.duplicate_module_doc",
            Self::MissingSummary => "telosdoc.missing_summary",
            Self::UnknownDirective => "telosdoc.unknown_directive",
            Self::InvalidDirective => "telosdoc.invalid_directive",
            Self::DuplicateParam => "telosdoc.duplicate_param",
            Self::UnknownParameter => "telosdoc.unknown_parameter",
            Self::DuplicateTypeParam => "telosdoc.duplicate_typeparam",
            Self::UnknownTypeParam => "telosdoc.unknown_typeparam",
            Self::InvalidReturns => "telosdoc.invalid_returns",
            Self::UnresolvedReference => "telosdoc.unresolved_reference",
            Self::AmbiguousReference => "telosdoc.ambiguous_reference",
            Self::RaisesNotDeclared => "telosdoc.raises_not_declared",
            Self::UnclosedFence => "telosdoc.unclosed_fence",
            Self::InvalidExampleMode => "telosdoc.invalid_example_mode",
            Self::LegacyDirective => "telosdoc.legacy_directive",
            Self::LegacyModuleDocumentation => "telosdoc.legacy_module_documentation",
            Self::LegacyModuleDocumentationShadowed => "telosdoc.legacy_module_documentation_shadowed",
            Self::UnknownExpectationNamespace => "telosdoc.unknown_expectation_namespace",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocDiagnosticLabel {
    pub range: SourceRange,
    pub message: Box<str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocDiagnostic {
    pub code: DocDiagnosticCode,
    pub severity: DocDiagnosticSeverity,
    pub range: SourceRange,
    pub message: Box<str>,
    pub labels: Box<[DocDiagnosticLabel]>,
}
