//! Driver errors and the exit-status classes they map to.

use phalcom_core::modules::canonical_artifact::TeloscArtifactError;
use phalcom_core::toolchain::{PlanExecutionError, PlanValidationError};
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
}

impl CliError {
    /// Documentation diagnostics found by `telos doc --check`.
    pub fn documentation(message: impl Into<String>) -> Self {
        Self { class: ExitClass::Documentation, message: message.into() }
    }

    /// A usage error.
    pub fn usage(message: impl Into<String>) -> Self {
        Self { class: ExitClass::Usage, message: message.into() }
    }

    /// An input/output failure.
    pub fn io(message: impl Into<String>) -> Self {
        Self { class: ExitClass::Io, message: message.into() }
    }

    /// An artifact failure.
    pub fn artifact(message: impl Into<String>) -> Self {
        Self { class: ExitClass::Artifact, message: message.into() }
    }

    /// A failure while running a program.
    pub fn runtime(message: impl Into<String>) -> Self {
        Self { class: ExitClass::Runtime, message: message.into() }
    }

    /// The exit class of this failure.
    pub fn class(&self) -> ExitClass {
        self.class
    }
}

impl From<TeloscArtifactError> for CliError {
    fn from(error: TeloscArtifactError) -> Self {
        match error {
            TeloscArtifactError::Io(error) => Self::io(error.to_string()),
            // Executable-validation text carries compiler diagnostics for source
            // problems and artifact problems alike; only I/O is distinguished.
            other => Self { class: ExitClass::SourceCompilation, message: other.to_string() },
        }
    }
}

impl From<PlanExecutionError> for CliError {
    fn from(error: PlanExecutionError) -> Self {
        match error {
            PlanExecutionError::ArtifactRead { .. } => Self::io(error.to_string()),
            PlanExecutionError::ArtifactDigestMismatch { .. }
            | PlanExecutionError::UniverseDigestMismatch
            | PlanExecutionError::SourceDependencyUnsupported { .. }
            | PlanExecutionError::BootstrapNotSupported
            | PlanExecutionError::NoPackageArtifactRequested
            | PlanExecutionError::NoExecutableRequested => Self::artifact(error.to_string()),
            PlanExecutionError::Build(inner) => inner.into(),
            PlanExecutionError::Incremental(inner) => match inner {
                phalcom_core::incremental::BuildError::Io(error) => Self::io(error.to_string()),
                other => Self { class: ExitClass::SourceCompilation, message: other.to_string() },
            },
        }
    }
}

impl From<PlanValidationError> for CliError {
    fn from(error: PlanValidationError) -> Self {
        Self::usage(format!("the request is not a consistent build plan: {error}"))
    }
}
