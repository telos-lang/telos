//! Driver errors and the exit-status classes they map to.

use phalcom_core::diagnostics::toolchain::{DiagnosticFormat, ToolchainDiagnosticContext, render_plan_execution_error, render_telosc_artifact_error};
use phalcom_core::error::PhError;
use phalcom_core::modules::canonical_artifact::TeloscArtifactError;
use phalcom_core::modules::compile::ProgramCompileError;
use phalcom_core::toolchain::{PlanExecutionError, PlanValidationError};
use phalcom_diagnostics::{RenderConfig, ReportNote, Severity, format_diagnostic};
use phalcom_semantic::DiagnosticDetail;
use serde_json::json;
use thiserror::Error;

/// Distinguishable exit statuses of the driver.
///
/// A program's own exit is separate from these: [`ExitClass::Runtime`] means
/// the driver ran the program and it failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ExitClass {
    /// `telos doc --check` found documentation diagnostics.
    Documentation = 1,
    /// Bad arguments or an inconsistent request.
    Usage = 2,
    /// The package source did not compile.
    SourceCompilation = 3,
    /// An artifact is corrupt, incompatible, or not the one the request named.
    Artifact = 4,
    /// The program ran and failed.
    Runtime = 5,
    /// An input or output could not be read or written.
    Io = 6,
    /// The compiler failed in a way that is a bug.
    Internal = 70,
}

/// A failed driver command.
#[derive(Debug, Error)]
#[error("{message}")]
pub struct CliError {
    class: ExitClass,
    message: String,
    #[source]
    cause: Option<Box<DiagnosticCause>>,
}

#[derive(Debug, Error)]
pub enum DiagnosticCause {
    #[error(transparent)]
    Artifact(#[from] TeloscArtifactError),
    #[error(transparent)]
    Plan(#[from] PlanExecutionError),
}

impl CliError {
    /// Documentation diagnostics found by `telos doc --check`.
    pub fn documentation(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Documentation,
            message: message.into(),
            cause: None,
        }
    }

    /// A usage error.
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Usage,
            message: message.into(),
            cause: None,
        }
    }

    /// Artifact consistency check failure when success is required.
    pub fn consistency(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Artifact,
            message: message.into(),
            cause: None,
        }
    }

    /// An input artifact could not be found.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Io,
            message: message.into(),
            cause: None,
        }
    }

    /// An input/output failure.
    pub fn io(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Io,
            message: message.into(),
            cause: None,
        }
    }

    /// An artifact failure.
    pub fn artifact(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Artifact,
            message: message.into(),
            cause: None,
        }
    }

    /// A failure while running a program.
    pub fn runtime(message: impl Into<String>) -> Self {
        Self {
            class: ExitClass::Runtime,
            message: message.into(),
            cause: None,
        }
    }

    /// The exit class of this failure.
    pub fn class(&self) -> ExitClass {
        self.class
    }

    /// Renders this failure once at the CLI boundary.
    pub fn render(&self, context: &ToolchainDiagnosticContext<'_>, config: &RenderConfig, detail: DiagnosticDetail, format: DiagnosticFormat) -> String {
        match self.cause.as_deref() {
            Some(DiagnosticCause::Artifact(error)) => render_telosc_artifact_error(error, context, config, detail, format),
            Some(DiagnosticCause::Plan(error)) => render_plan_execution_error(error, context, config, detail, format),
            None => match format {
                DiagnosticFormat::Text => format_diagnostic(
                    Some("toolchain.error"),
                    Severity::Error,
                    &self.message,
                    &[],
                    &[ReportNote {
                        message: format!("exit class: {:?}", self.class),
                        is_help: false,
                    }],
                    &[],
                    config,
                ),
                DiagnosticFormat::Json => format!(
                    "{}\n",
                    json!({
                        "severity": "error",
                        "code": "toolchain.error",
                        "message": self.message,
                        "family": "toolchain",
                        "primary": null,
                        "related": [],
                        "context": [format!("exit class: {:?}", self.class)],
                    })
                ),
            },
        }
    }
}

impl From<TeloscArtifactError> for CliError {
    fn from(error: TeloscArtifactError) -> Self {
        let class = telosc_exit_class(&error);
        let message = error.to_string();
        Self {
            class,
            message,
            cause: Some(Box::new(DiagnosticCause::Artifact(error))),
        }
    }
}

impl From<PlanExecutionError> for CliError {
    fn from(error: PlanExecutionError) -> Self {
        let class = plan_exit_class(&error);
        let message = error.to_string();
        Self {
            class,
            message,
            cause: Some(Box::new(DiagnosticCause::Plan(error))),
        }
    }
}

impl From<PlanValidationError> for CliError {
    fn from(error: PlanValidationError) -> Self {
        Self::usage(format!("the request is not a consistent build plan: {error}"))
    }
}

fn telosc_exit_class(error: &TeloscArtifactError) -> ExitClass {
    use phalcom_core::modules::package_image::PackageCompilerImageError;
    match error {
        TeloscArtifactError::Io(_) => ExitClass::Io,
        TeloscArtifactError::GeneratedExecutableValidation(_) | TeloscArtifactError::VmBootstrap(_) => ExitClass::Internal,
        TeloscArtifactError::ProgramExecution(PhError::Compile(error)) => match error.diagnostic_class() {
            phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::InternalCompiler => ExitClass::Internal,
            phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::UserSource
            | phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::UnsupportedLowering
            | phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::RepresentationLimit => ExitClass::SourceCompilation,
        },
        TeloscArtifactError::ProgramCompilation(failure) => match failure.error.diagnostic_class() {
            phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::InternalCompiler => ExitClass::Internal,
            phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::UserSource
            | phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::UnsupportedLowering
            | phalcom_core::diagnostics::compiler::CompilerDiagnosticClass::RepresentationLimit => ExitClass::SourceCompilation,
        },
        TeloscArtifactError::ProgramExecution(PhError::ProgramCompile(error)) => program_compile_exit_class(error),
        TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(error)) => program_compile_exit_class(error),
        TeloscArtifactError::ProgramExecution(PhError::Parse(_)) => ExitClass::SourceCompilation,
        TeloscArtifactError::ExecutableValidation(_)
        | TeloscArtifactError::Artifact(_)
        | TeloscArtifactError::Metadata(_)
        | TeloscArtifactError::CanonicalImage(_)
        | TeloscArtifactError::Staging(_)
        | TeloscArtifactError::BudgetExceeded { .. } => ExitClass::Artifact,
        _ => ExitClass::Internal,
    }
}

fn plan_exit_class(error: &PlanExecutionError) -> ExitClass {
    use phalcom_core::incremental::BuildError;
    match error {
        PlanExecutionError::ArtifactRead { .. } => ExitClass::Io,
        PlanExecutionError::Build(error) => telosc_exit_class(error),
        PlanExecutionError::Incremental(BuildError::Compilation(error)) => telosc_exit_class(error),
        PlanExecutionError::Incremental(BuildError::Io(_) | BuildError::State(_)) => ExitClass::Io,
        PlanExecutionError::Incremental(BuildError::Validation(_)) => ExitClass::Artifact,
        PlanExecutionError::ArtifactDigestMismatch { .. }
        | PlanExecutionError::UniverseDigestMismatch
        | PlanExecutionError::SourceDependencyUnsupported { .. }
        | PlanExecutionError::BootstrapNotSupported
        | PlanExecutionError::NoPackageArtifactRequested
        | PlanExecutionError::NoExecutableRequested
        | PlanExecutionError::Incremental(BuildError::InjectedCrash(_)) => ExitClass::Artifact,
    }
}

fn program_compile_exit_class(error: &ProgramCompileError) -> ExitClass {
    match error {
        ProgramCompileError::Semantic(_) | ProgramCompileError::Parse(_) => ExitClass::SourceCompilation,
        ProgramCompileError::ModuleLoad(phalcom_modules::ModuleLoadError::Parse { .. }) => ExitClass::SourceCompilation,
        ProgramCompileError::Link(_) | ProgramCompileError::Interface(_) | ProgramCompileError::Resolution(_) | ProgramCompileError::Project(_) => {
            ExitClass::Artifact
        }
        _ => ExitClass::Internal,
    }
}
