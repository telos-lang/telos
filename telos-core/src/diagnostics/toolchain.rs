//! Shared presentation for package, artifact, and plan-execution failures.

use super::compiler::{DiagnosticSource, compiler_diagnostic_json, render_compiler_diagnostic};
use super::semantic::{
    SemanticDiagnosticSources, render_semantic_diagnostic, render_semantic_fallback, semantic_diagnostic_fallback_json, semantic_diagnostic_json,
};
use super::syntax::{SyntaxDiagnosticSource, render_syntax_diagnostic, syntax_diagnostic_json};
use crate::error::PhError;
use crate::incremental::BuildError;
use crate::modules::canonical_artifact::TeloscArtifactError;
use crate::modules::compile::{ProgramCompileError, ProgramSemanticDiagnostics};
use crate::modules::package_image::PackageCompilerImageError;
use crate::toolchain::PlanExecutionError;
use serde_json::{Value, json};
use std::path::Path;
use telos_compiler_artifact::error::{ArtifactError, ContainerError, ValidationError};
use telos_diagnostics::{RenderConfig, ReportNote, ReportSection, ReportSectionKind, Severity, format_diagnostic};
use telos_semantic::DiagnosticDetail;

/// Stable phase of a toolchain operation, retained as subordinate context.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolchainPhase {
    Resolve,
    Parse,
    Link,
    Semantic,
    Lower,
    CaptureExecutable,
    ValidateArtifact,
    Publish,
    Execute,
}

impl ToolchainPhase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Resolve => "resolve",
            Self::Parse => "parse",
            Self::Link => "link",
            Self::Semantic => "semantic analysis",
            Self::Lower => "lowering",
            Self::CaptureExecutable => "executable capture",
            Self::ValidateArtifact => "artifact validation",
            Self::Publish => "publication",
            Self::Execute => "execution",
        }
    }
}

/// Context supplied by an owning frontend without embedding frontend types in core.
#[derive(Default)]
pub struct ToolchainDiagnosticContext<'a> {
    pub package: Option<&'a str>,
    pub target: Option<&'a str>,
    pub phase: Option<ToolchainPhase>,
    pub source: Option<&'a Path>,
    pub artifact: Option<&'a Path>,
}

/// Whether a frontend wants terminal text or one JSON value per diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticFormat {
    Text,
    Json,
}

/// Purely presents a plan execution error, preserving its typed root cause.
pub fn render_plan_execution_error(
    error: &PlanExecutionError,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    detail: DiagnosticDetail,
    format: DiagnosticFormat,
) -> String {
    match error {
        PlanExecutionError::Build(error) => render_telosc_artifact_error(error, context, config, detail, format),
        PlanExecutionError::Incremental(BuildError::Compilation(error)) => render_telosc_artifact_error(error, context, config, detail, format),
        PlanExecutionError::Incremental(error) => {
            let (code, family) = match error {
                BuildError::State(_) => ("toolchain.incremental.state", "toolchain"),
                BuildError::Io(_) => ("toolchain.io", "toolchain"),
                BuildError::Validation(_) => ("artifact.invalid", "artifact"),
                BuildError::InjectedCrash(_) => ("toolchain.incremental.injected_failure", "toolchain"),
                BuildError::Compilation(_) => unreachable!("typed compilation errors are handled above"),
            };
            render_generic_error(code, family, &error.to_string(), context, config, format)
        }
        PlanExecutionError::ArtifactRead { package, path, error } => {
            let mut child = child_context(context);
            child.package = Some(package);
            child.artifact = Some(path);
            render_generic_error("artifact.read", "artifact", &error.to_string(), &child, config, format)
        }
        PlanExecutionError::ArtifactDigestMismatch { package } => {
            let mut child = child_context(context);
            child.package = Some(package);
            render_generic_error(
                "artifact.digest_mismatch",
                "artifact",
                "artifact digest differs from the authorized digest",
                &child,
                config,
                format,
            )
        }
        PlanExecutionError::UniverseDigestMismatch => render_generic_error(
            "artifact.universe.digest_mismatch",
            "artifact",
            "loaded Universe digest differs from the plan authority",
            context,
            config,
            format,
        ),
        PlanExecutionError::SourceDependencyUnsupported { package } => {
            let mut child = child_context(context);
            child.package = Some(package);
            render_generic_error(
                "toolchain.source_dependency.unsupported",
                "toolchain",
                &error.to_string(),
                &child,
                config,
                format,
            )
        }
        PlanExecutionError::NoPackageArtifactRequested => {
            render_generic_error("toolchain.package_artifact.required", "toolchain", &error.to_string(), context, config, format)
        }
        PlanExecutionError::NoExecutableRequested => {
            render_generic_error("toolchain.executable.required", "toolchain", &error.to_string(), context, config, format)
        }
        PlanExecutionError::BootstrapNotSupported => {
            render_generic_error("toolchain.bootstrap.unsupported", "toolchain", &error.to_string(), context, config, format)
        }
    }
}

/// Purely presents a package/artifact failure, preserving nested semantic and compiler facts.
pub fn render_telosc_artifact_error(
    error: &TeloscArtifactError,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    detail: DiagnosticDetail,
    format: DiagnosticFormat,
) -> String {
    match error {
        TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(error)) => {
            render_program_compile_error(error, context, config, detail, format)
        }
        TeloscArtifactError::ProgramCompilation(failure) => render_source_compiler_failure(
            &failure.error,
            &failure.module,
            &failure.source_text,
            failure.source_path.as_deref(),
            context,
            config,
            format,
        ),
        TeloscArtifactError::ProgramExecution(PhError::ProgramCompile(error)) => render_program_compile_error(error, context, config, detail, format),
        TeloscArtifactError::ProgramExecution(PhError::Compile(error)) => {
            let rendered = match format {
                DiagnosticFormat::Text => render_compiler_diagnostic(error, None::<DiagnosticSource<'_>>, config),
                DiagnosticFormat::Json => json_line(compiler_diagnostic_json(error, None, None)),
            };
            finish_output(rendered, context, config, format)
        }
        TeloscArtifactError::ProgramExecution(PhError::Parse(error)) => {
            let rendered = match format {
                DiagnosticFormat::Text => render_syntax_diagnostic(error, None, config),
                DiagnosticFormat::Json => json_line(syntax_diagnostic_json(error, None, None)),
            };
            finish_output(rendered, context, config, format)
        }
        TeloscArtifactError::GeneratedExecutableValidation(error) => render_generic_error_with_note(
            "compiler.executable.invalid",
            "compiler",
            &error.to_string(),
            "this is a compiler defect: the compiler generated an executable image that failed validation",
            context,
            config,
            format,
        ),
        TeloscArtifactError::ExecutableValidation(error) => {
            render_generic_error("artifact.executable.invalid", "artifact", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::Artifact(error) => render_artifact_error(error, context, config, format),
        TeloscArtifactError::Io(error) => render_generic_error("artifact.io", "artifact", &error.to_string(), context, config, format),
        TeloscArtifactError::Metadata(error) => render_generic_error("artifact.metadata.invalid", "artifact", &error.to_string(), context, config, format),
        TeloscArtifactError::CanonicalImage(error) => {
            render_generic_error("artifact.canonical_image.invalid", "artifact", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::Capability(message) => render_generic_error("artifact.capability.missing", "artifact", message, context, config, format),
        TeloscArtifactError::CompilerOnlyUnsupported(message) => {
            render_generic_error("artifact.compiler_only.unsupported", "artifact", message, context, config, format)
        }
        TeloscArtifactError::BudgetExceeded { limit_bytes } => render_generic_error(
            "artifact.allocation_budget.exceeded",
            "artifact",
            &format!("artifact processing exceeded the allocation budget of {limit_bytes} bytes"),
            context,
            config,
            format,
        ),
        TeloscArtifactError::VmBootstrap(error) => {
            render_generic_error("compiler.vm_bootstrap.failed", "compiler", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::ProgramExecution(error) => {
            render_generic_error("compiler.program_execution.failed", "compiler", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::DriveExecution(error) => {
            render_generic_error("compiler.program_execution.failed", "compiler", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::ExecutableCapture(error) => {
            render_generic_error("compiler.executable.capture_failed", "compiler", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::Staging(error) => render_generic_error("artifact.staging.invalid", "artifact", &error.to_string(), context, config, format),
        TeloscArtifactError::Project(error) => render_generic_error("toolchain.project.invalid", "toolchain", &error.to_string(), context, config, format),
        TeloscArtifactError::PackageAuthority(error) => {
            render_generic_error("toolchain.package_authority.invalid", "toolchain", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::ExecutableInvariant(message) => render_generic_error_with_note(
            "compiler.executable.invariant",
            "compiler",
            message,
            "this is a compiler defect, not invalid Telos source",
            context,
            config,
            format,
        ),
        TeloscArtifactError::CanonicalUniverse(error) => {
            render_generic_error("compiler.universe.build_failed", "compiler", &error.to_string(), context, config, format)
        }
        TeloscArtifactError::PackageCompilerImage(error) => {
            render_generic_error("compiler.package_image.failed", "compiler", &error.to_string(), context, config, format)
        }
    }
}

fn render_source_compiler_failure(
    error: &crate::compiler::lib::CompilerError,
    module: &telos_modules::ModuleId,
    source: &str,
    source_path: Option<&Path>,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    format: DiagnosticFormat,
) -> String {
    let source_path = source_path.map(|path| path.display().to_string());
    match format {
        DiagnosticFormat::Text => {
            let rendered = match error {
                crate::compiler::lib::CompilerError::Parse(error) => render_syntax_diagnostic(
                    error,
                    Some(SyntaxDiagnosticSource {
                        path: source_path.as_deref(),
                        text: source,
                    }),
                    config,
                ),
                error => render_compiler_diagnostic(
                    error,
                    Some(DiagnosticSource {
                        path: source_path.as_deref(),
                        text: source,
                    }),
                    config,
                ),
            };
            finish_output(rendered, context, config, format)
        }
        DiagnosticFormat::Json => {
            let mut diagnostic = match error {
                crate::compiler::lib::CompilerError::Parse(error) => syntax_diagnostic_json(error, Some(source), source_path.as_deref()),
                error => compiler_diagnostic_json(error, Some(source), source_path.as_deref()),
            };
            diagnostic["module"] = json!(module.to_string());
            add_context_json(&mut diagnostic, context);
            json_line(diagnostic)
        }
    }
}

fn render_artifact_error(error: &ArtifactError, context: &ToolchainDiagnosticContext<'_>, config: &RenderConfig, format: DiagnosticFormat) -> String {
    let (code, headline, mut fields) = artifact_error_evidence(error);
    let mut presentation_context = child_context(context);
    if let Some(path) = context.artifact {
        fields.insert(0, ("artifact", path.display().to_string()));
        presentation_context.artifact = None;
    }

    match format {
        DiagnosticFormat::Text => {
            let sections = if fields.is_empty() {
                Vec::new()
            } else {
                vec![ReportSection {
                    kind: ReportSectionKind::Context,
                    lines: fields.iter().map(|(name, value)| format!("{name}: {value}")).collect(),
                }]
            };
            let rendered = format_diagnostic(Some(code), Severity::Error, &headline, &[], &[], &sections, config);
            finish_output(rendered, &presentation_context, config, format)
        }
        DiagnosticFormat::Json => {
            let mut details = Value::Object(serde_json::Map::new());
            for (name, value) in &fields {
                details[name] = json!(value);
            }
            let mut value = json!({
                "severity": "error",
                "code": code,
                "message": headline,
                "family": "artifact",
                "primary": Value::Null,
                "related": [],
                "details": details,
            });
            if let Some(path) = context.artifact {
                value["artifact"] = json!(path.display().to_string());
            }
            add_context_json(&mut value, &presentation_context);
            json_line(value)
        }
    }
}

fn artifact_error_evidence(error: &ArtifactError) -> (&'static str, String, Vec<(&'static str, String)>) {
    match error {
        ArtifactError::Container(ContainerError::UnsupportedContainerSchema { found, supported }) => (
            "artifact.container.schema",
            "artifact container schema is not supported".into(),
            vec![("supported schema", supported.to_string()), ("found schema", found.to_string())],
        ),
        ArtifactError::Container(ContainerError::UnsupportedReaderSchema { found, supported }) => (
            "artifact.reader.schema",
            "artifact requires a newer reader schema".into(),
            vec![("supported reader schema", supported.to_string()), ("found reader schema", found.to_string())],
        ),
        ArtifactError::Container(ContainerError::UnsupportedSectionSchema { section, schema }) => (
            "artifact.section.schema",
            "artifact section schema is not supported".into(),
            vec![("section", section.to_string()), ("found schema", schema.to_string())],
        ),
        ArtifactError::Container(ContainerError::SectionDigestMismatch { section, expected, actual }) => (
            "artifact.section.digest_mismatch",
            "artifact section digest does not match its contents".into(),
            vec![
                ("section", section.to_string()),
                ("expected digest", expected.to_string()),
                ("actual digest", actual.to_string()),
            ],
        ),
        ArtifactError::Container(ContainerError::ArtifactDigestMismatch { expected, actual }) => (
            "artifact.digest_mismatch",
            "artifact digest does not match its contents".into(),
            vec![("expected digest", expected.to_string()), ("actual digest", actual.to_string())],
        ),
        ArtifactError::Container(ContainerError::SectionBudgetViolation { section, size, budget }) => (
            "artifact.section.budget_exceeded",
            "artifact section exceeds the configured size budget".into(),
            vec![("section", section.to_string()), ("size", size.to_string()), ("budget", budget.to_string())],
        ),
        ArtifactError::Validation(ValidationError::IncompatibleAbi { kind, found, expected }) => (
            "artifact.abi.mismatch",
            format!("artifact {kind} ABI is incompatible"),
            vec![("expected ABI", expected.to_string()), ("found ABI", found.to_string())],
        ),
        ArtifactError::Validation(ValidationError::IncompatibleModelVersion { found, expected }) => (
            "artifact.model_version.mismatch",
            "artifact semantic model version is incompatible".into(),
            vec![("expected version", expected.to_string()), ("found version", found.to_string())],
        ),
        ArtifactError::Validation(ValidationError::TypeMetadataSchemaMismatch { found, expected }) => (
            "artifact.type_metadata.schema_mismatch",
            "artifact type metadata schema is incompatible".into(),
            vec![("expected schema", expected.to_string()), ("found schema", found.to_string())],
        ),
        ArtifactError::Validation(ValidationError::NativeSurfaceSchemaMismatch { found, expected }) => (
            "artifact.native_surface.schema_mismatch",
            "artifact native surface schema is incompatible".into(),
            vec![("expected schema", expected.to_string()), ("found schema", found.to_string())],
        ),
        ArtifactError::LimitExceeded(message) => ("artifact.limit.exceeded", message.clone(), Vec::new()),
        _ => ("artifact.invalid", error.to_string(), Vec::new()),
    }
}

fn render_program_compile_error(
    error: &ProgramCompileError,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    detail: DiagnosticDetail,
    format: DiagnosticFormat,
) -> String {
    match error {
        ProgramCompileError::Semantic(diagnostics) => render_semantic_diagnostics(diagnostics, context, config, detail, format),
        ProgramCompileError::Parse(error) => {
            let rendered = match format {
                DiagnosticFormat::Text => render_syntax_diagnostic(error, None, config),
                DiagnosticFormat::Json => json_line(syntax_diagnostic_json(error, None, None)),
            };
            finish_output(rendered, context, config, format)
        }
        ProgramCompileError::ModuleLoad(telos_modules::ModuleLoadError::Parse { source, error, .. }) => {
            let rendered = match format {
                DiagnosticFormat::Text => render_syntax_diagnostic(error, None, config),
                DiagnosticFormat::Json => json_line(syntax_diagnostic_json(error, None, Some(&source.display().to_string()))),
            };
            let mut child = child_context(context);
            child.source = Some(source);
            finish_output(rendered, &child, config, format)
        }
        ProgramCompileError::Link(error) => render_generic_error("module.link.failed", "module", &error.to_string(), context, config, format),
        ProgramCompileError::Interface(error) => render_generic_error("module.interface.failed", "module", &error.to_string(), context, config, format),
        ProgramCompileError::Project(error) => render_generic_error("toolchain.project.invalid", "toolchain", &error.to_string(), context, config, format),
        ProgramCompileError::Resolution(error) => render_generic_error("module.import.unresolved", "module", &error.to_string(), context, config, format),
        ProgramCompileError::Source(error) => render_generic_error("toolchain.source.read_failed", "toolchain", &error.to_string(), context, config, format),
        _ => render_generic_error("compiler.program_compile.failed", "compiler", &error.to_string(), context, config, format),
    }
}

fn render_semantic_diagnostics(
    diagnostics: &ProgramSemanticDiagnostics,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    detail: DiagnosticDetail,
    format: DiagnosticFormat,
) -> String {
    let Some(snapshot) = diagnostics.snapshot.as_deref() else {
        let sources = std::collections::BTreeMap::new();
        let sources = SemanticDiagnosticSources::new(&sources);
        return diagnostics
            .iter()
            .flat_map(|(_, diagnostics)| diagnostics.iter())
            .map(|diagnostic| match format {
                DiagnosticFormat::Text => finish_output(render_semantic_fallback(diagnostic, &sources, config), context, config, format),
                DiagnosticFormat::Json => {
                    let mut value = semantic_diagnostic_fallback_json(diagnostic, &sources);
                    add_context_json(&mut value, context);
                    json_line(value)
                }
            })
            .collect::<Vec<_>>()
            .join("");
    };
    let sources = SemanticDiagnosticSources::new(snapshot.sources.as_ref());
    diagnostics
        .iter()
        .flat_map(|(_, diagnostics)| diagnostics.iter())
        .map(|diagnostic| match format {
            DiagnosticFormat::Text => finish_output(
                render_semantic_diagnostic(diagnostic, snapshot, &sources, detail, config),
                context,
                config,
                format,
            ),
            DiagnosticFormat::Json => {
                let mut value = semantic_diagnostic_json(diagnostic, snapshot, &sources, detail);
                add_context_json(&mut value, context);
                json_line(value)
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

fn render_generic_error(
    code: &str,
    family: &str,
    message: &str,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    format: DiagnosticFormat,
) -> String {
    render_generic_error_with_note(code, family, message, "", context, config, format)
}

fn render_generic_error_with_note(
    code: &str,
    family: &str,
    message: &str,
    note: &str,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    format: DiagnosticFormat,
) -> String {
    match format {
        DiagnosticFormat::Text => {
            let notes = if note.is_empty() {
                Vec::new()
            } else {
                vec![ReportNote {
                    message: note.into(),
                    is_help: false,
                }]
            };
            let rendered = format_diagnostic(Some(code), Severity::Error, message, &[], &notes, &[], config);
            finish_output(rendered, context, config, format)
        }
        DiagnosticFormat::Json => {
            let mut value = json!({
                "severity": "error",
                "code": code,
                "message": message,
                "family": family,
                "primary": Value::Null,
                "related": [],
            });
            if !note.is_empty() {
                value["notes"] = json!([note]);
            }
            add_context_json(&mut value, context);
            json_line(value)
        }
    }
}

fn finish_output(mut rendered: String, context: &ToolchainDiagnosticContext<'_>, config: &RenderConfig, format: DiagnosticFormat) -> String {
    match format {
        DiagnosticFormat::Text => {
            let lines = context_lines(context);
            if !lines.is_empty() {
                rendered.push_str("  context: ");
                rendered.push_str(&lines.join("; "));
                rendered.push('\n');
            }
            let _ = config;
            rendered
        }
        DiagnosticFormat::Json => {
            if let Ok(mut value) = serde_json::from_str::<Value>(&rendered) {
                add_context_json(&mut value, context);
                json_line(value)
            } else {
                rendered
            }
        }
    }
}

fn context_lines(context: &ToolchainDiagnosticContext<'_>) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(package) = context.package {
        lines.push(format!("while building `{package}`"));
    }
    if let Some(target) = context.target {
        lines.push(format!("target: {target}"));
    }
    if let Some(phase) = context.phase {
        lines.push(format!("phase: {}", phase.as_str()));
    }
    if let Some(source) = context.source {
        lines.push(format!("source: {}", source.display()));
    }
    if let Some(artifact) = context.artifact {
        lines.push(format!("artifact: {}", artifact.display()));
    }
    lines
}

fn add_context_json(value: &mut Value, context: &ToolchainDiagnosticContext<'_>) {
    let lines = context_lines(context);
    if !lines.is_empty() {
        value["context"] = json!(lines);
    }
}

fn json_line(value: Value) -> String {
    format!("{value}\n")
}

fn child_context<'a>(context: &ToolchainDiagnosticContext<'a>) -> ToolchainDiagnosticContext<'a> {
    ToolchainDiagnosticContext {
        package: context.package,
        target: context.target,
        phase: context.phase,
        source: context.source,
        artifact: context.artifact,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use telos_compiler_artifact::section::SectionKind;

    #[test]
    fn artifact_schema_errors_keep_section_and_schema_fields_in_text_and_json() {
        let error = TeloscArtifactError::Artifact(ArtifactError::Container(ContainerError::UnsupportedSectionSchema {
            section: SectionKind::Executable,
            schema: 1,
        }));
        let path = PathBuf::from("deps/uuid.telosc");
        let context = ToolchainDiagnosticContext {
            package: Some("uuid"),
            artifact: Some(&path),
            ..ToolchainDiagnosticContext::default()
        };
        let config = RenderConfig::from_env(telos_diagnostics::style::ColorMode::Never, true);

        let text = render_telosc_artifact_error(&error, &context, &config, DiagnosticDetail::Explain, DiagnosticFormat::Text);
        assert!(text.contains("error[artifact.section.schema]"));
        assert!(text.contains("section: EXECUTABLE"));
        assert!(text.contains("found schema: 1"));
        assert!(text.contains("artifact: deps/uuid.telosc"));
        assert!(text.contains("while building `uuid`"));

        let json: Value = serde_json::from_str(&render_telosc_artifact_error(
            &error,
            &context,
            &config,
            DiagnosticDetail::Explain,
            DiagnosticFormat::Json,
        ))
        .expect("artifact JSON");
        assert_eq!(json["code"], "artifact.section.schema");
        assert_eq!(json["artifact"], "deps/uuid.telosc");
        assert_eq!(json["details"]["section"], "EXECUTABLE");
        assert_eq!(json["details"]["found schema"], "1");
        assert_eq!(json["context"], json!(["while building `uuid`"]));
    }
}
