//! Presentation-neutral cell failure representation and plain-text diagnostics.

use telos_ast::error::SyntaxError;
use telos_common::range::SourceRange;
use telos_core::diagnostics::line_col;
use telos_core::error::{FatalVmFault, PhError, VmResourceTermination};
use telos_core::heap::ModuleObject;
use telos_diagnostics::style::{ColorMode, RenderConfig};

/// Phase at which interactive cell evaluation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellDiagnosticPhase {
    Parse,
    Dependency,
    Compile,
    Runtime,
    Resource,
    Fatal,
}

/// Structured, terminal-agnostic diagnostic emitted for a failed cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellDiagnostic {
    pub phase: CellDiagnosticPhase,
    pub message: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub span: Option<SourceRange>,
}

/// Exact typed failure produced by evaluating an interactive Telos cell.
#[derive(Debug, Clone)]
pub enum InteractiveFailure {
    Syntax(SyntaxError),
    Dependency(PhError),
    Compile {
        error: PhError,
        source_id: u32,
    },
    Runtime(PhError),
    Resource(VmResourceTermination),
    Fatal(FatalVmFault),
}

impl InteractiveFailure {
    /// Phase at which this failure occurred.
    pub fn phase(&self) -> CellDiagnosticPhase {
        match self {
            Self::Syntax(_) => CellDiagnosticPhase::Parse,
            Self::Dependency(_) => CellDiagnosticPhase::Dependency,
            Self::Compile { .. } => CellDiagnosticPhase::Compile,
            Self::Runtime(_) => CellDiagnosticPhase::Runtime,
            Self::Resource(_) => CellDiagnosticPhase::Resource,
            Self::Fatal(_) => CellDiagnosticPhase::Fatal,
        }
    }

    /// Formats this failure as a structured plain-text diagnostic without ANSI escapes.
    pub fn to_diagnostic(&self, src: &str, module: Option<&ModuleObject>) -> CellDiagnostic {
        let plain = RenderConfig::from_env(ColorMode::Never, false);
        match self {
            Self::Syntax(err) => {
                let (line, col) = line_col(src, err.range.start);
                let source = telos_core::diagnostics::syntax::SyntaxDiagnosticSource {
                    path: None,
                    text: src,
                };
                let message = telos_core::diagnostics::syntax::render_syntax_diagnostic(
                    err,
                    Some(source),
                    &plain,
                );
                CellDiagnostic {
                    phase: CellDiagnosticPhase::Parse,
                    message,
                    line: Some(line),
                    column: Some(col),
                    span: Some(SourceRange::from(err.range.clone())),
                }
            }
            Self::Dependency(err) => CellDiagnostic {
                phase: CellDiagnosticPhase::Dependency,
                message: format!("Dependency resolution error: {err}"),
                line: None,
                column: None,
                span: None,
            },
            Self::Compile { error, source_id } => {
                let source_text = module.and_then(|m| m.source_at(*source_id)).map(|s| s.as_str());
                let path = module.map(|m| m.path.as_str());
                let source = source_text.map(|text| telos_core::diagnostics::compiler::DiagnosticSource {
                    path,
                    text,
                });
                let message =
                    telos_core::diagnostics::compiler::render_compile_failure(error, source, &plain);
                CellDiagnostic {
                    phase: CellDiagnosticPhase::Compile,
                    message,
                    line: None,
                    column: None,
                    span: None,
                }
            }
            Self::Runtime(err) => CellDiagnostic {
                phase: CellDiagnosticPhase::Runtime,
                message: err.to_string(),
                line: None,
                column: None,
                span: None,
            },
            Self::Resource(termination) => CellDiagnostic {
                phase: CellDiagnosticPhase::Resource,
                message: termination.to_string(),
                line: None,
                column: None,
                span: None,
            },
            Self::Fatal(fault) => CellDiagnostic {
                phase: CellDiagnosticPhase::Fatal,
                message: fault.to_string(),
                line: None,
                column: None,
                span: None,
            },
        }
    }
}
