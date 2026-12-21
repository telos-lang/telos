//! Telos documentation parser, AST, normalization, and diagnostics.

pub mod diagnostic;
pub mod directive;
pub mod example;
pub mod normalize;
pub mod parser;
pub mod raw;
pub mod reference;
pub mod syntax;

pub use diagnostic::{DocDiagnostic, DocDiagnosticCode, DocDiagnosticLabel, DocDiagnosticSeverity};
pub use directive::{DocDirectiveSyntax, ExpectationNamespace, ExpectationOption};
pub use example::{DocExampleMode, DocExampleSyntax};
pub use normalize::form_doc_blocks;
pub use parser::{
    DocParseResult, decode_expectation_string_payload, extract_first_negative_expectation,
    extract_module_stdout_expectation, parse_documentation,
};
pub use raw::{DocCommentKind, RawDocBlock, RawDocLine};
pub use reference::{DocMemberSide, DocReferenceSyntax, ReferenceTarget, parse_reference_target};
pub use syntax::{DocDocumentSyntax, DocMarkdownFragment};
