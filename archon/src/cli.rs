//! The `archon` command line.

use crate::build::{BuildError, Builder, ProjectGraph, RootRequest};
use crate::discovery::{self, DiscoveryError};
use crate::harness::{HarnessSink, TargetReport};
use crate::manifest::{Manifest, ManifestError, TargetKind};
use crate::target::{self, TargetError};
use crate::toolchain::{Toolchain, ToolchainError};
use clap::{ArgAction, Args, CommandFactory, Parser, Subcommand, ValueEnum, error::ErrorKind};
use phalcom_core::modules::{ArtifactPresentationPolicy, PackageDocumentation, load_artifact_presentation, load_package_telosc};
use phalcom_core::toolchain::BuildAction;
use phalcom_core::vm::RuntimeOutput;
use phalcom_diagnostics::style::{ColorMode, RenderConfig};
use phalcom_semantic::DiagnosticDetail;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime};
use telos_doc_site::{CompilerDiagnostic, PackageLabel, SiteInput, SiteLimits, generate_bundle};
use thiserror::Error;

/// Environment variable naming the toolchain directory.
pub const TOOLCHAIN_ENV: &str = "ARCHON_TOOLCHAIN";

fn version_report(verbose: bool) -> Result<String, String> {
    let build = phalcom_toolchain_info::BuildMetadata {
        built_at: env!("PHALCOM_BUILD_TIMESTAMP").into(),
        source_revision: env!("PHALCOM_SOURCE_REVISION").into(),
        host: env!("PHALCOM_BUILD_HOST").into(),
    };
    let generation = if verbose {
        std::env::current_exe()
            .ok()
            .map(|path| phalcom_toolchain_info::discover_generation_for_executable(&path))
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
    } else {
        None
    };
    Ok(phalcom_toolchain_info::render_version_report(
        "archon",
        env!("CARGO_PKG_VERSION"),
        &phalcom_modules::builtin::universe_source_mode().to_string(),
        &build,
        generation.as_ref(),
        verbose,
    ))
}

/// `archon`: the Telos package manager.
#[derive(Debug, Parser)]
#[command(name = "archon", disable_version_flag = true, about)]
pub struct Cli {
    /// Show version and build information.
    #[arg(short = 'V', long, action = ArgAction::SetTrue)]
    pub version: bool,
    /// Include toolchain generation provenance with `--version`.
    #[arg(long, requires = "version")]
    pub verbose: bool,
    /// Resolve terminal color automatically, always, or never.
    #[arg(long, value_enum, default_value_t = ColorMode::Auto, global = true)]
    pub color: ColorMode,
    /// Use ASCII-only source borders and disable color unless `--color=always` is set.
    #[arg(long, global = true)]
    pub plain: bool,
    /// Amount of semantic evidence to include.
    #[arg(long, value_enum, default_value_t = DiagnosticDetailArg::Explain, global = true)]
    pub diagnostic_detail: DiagnosticDetailArg,
    /// Emit terminal text or newline-delimited JSON diagnostics.
    #[arg(long, value_enum, default_value_t = DiagnosticFormatArg::Text, global = true)]
    pub diagnostic_format: DiagnosticFormatArg,
    /// The operation to perform.
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum DiagnosticDetailArg {
    Compact,
    #[default]
    Explain,
    Trace,
}

impl From<DiagnosticDetailArg> for DiagnosticDetail {
    fn from(value: DiagnosticDetailArg) -> Self {
        match value {
            DiagnosticDetailArg::Compact => Self::Compact,
            DiagnosticDetailArg::Explain => Self::Explain,
            DiagnosticDetailArg::Trace => Self::Trace,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum DiagnosticFormatArg {
    #[default]
    Text,
    Json,
}

struct DiagnosticOptions {
    config: RenderConfig,
    detail: DiagnosticDetail,
    format: phalcom_core::diagnostics::toolchain::DiagnosticFormat,
}

/// Archon's commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Semantically check the package.
    Check(Common),
    /// Build the package artifact.
    Build(Common),
    /// Build the package and run the selected binary (or `--example`).
    Run(Common),
    /// Build and run the package's integration tests under the Archon harness.
    Test(TestArgs),
    /// Build and run the package's benchmark targets.
    Bench(Common),
    /// Build, serve, or remove modern package documentation.
    Doc(DocArgs),
    /// Remove the selected package's local build and incremental state.
    Clean(CleanArgs),
}

/// Project-selection options shared by commands which do not select an executable target.
#[derive(Debug, Args)]
pub struct ProjectCommon {
    /// Use this `Archon.toml` instead of discovering the nearest one.
    #[arg(long, value_name = "FILE", global = true)]
    pub manifest_path: Option<PathBuf>,
    /// Toolchain directory (default: $ARCHON_TOOLCHAIN).
    #[arg(long, value_name = "DIR", global = true)]
    pub toolchain: Option<PathBuf>,
    /// Where this package's generated products go (default: package-local `.telos`).
    #[arg(long, value_name = "DIR", global = true)]
    pub target_dir: Option<PathBuf>,
}

/// Arguments of `archon doc`.
#[derive(Debug, Args)]
pub struct DocArgs {
    /// Package and toolchain authority.
    #[command(flatten)]
    pub common: ProjectCommon,
    /// Documentation operation. Omitting it means `build`.
    #[command(subcommand)]
    pub command: Option<DocCommand>,
    /// Open the generated documentation in the default browser.
    #[arg(long, global = true)]
    pub open: bool,
    /// Include every resolved package in the documentation collection.
    #[arg(long, global = true)]
    pub dependencies: bool,
    /// Do not automatically include the built-in Universe package in documentation.
    #[arg(long, global = true)]
    pub no_universe: bool,
}

/// Documentation operations.
#[derive(Debug, Subcommand)]
pub enum DocCommand {
    /// Generate the current package's documentation website.
    Build,
    /// Generate and locally serve the documentation website.
    Serve(DocServeArgs),
    /// Remove only generated documentation products.
    Clean,
}

/// Local-server options for `archon doc serve`.
#[derive(Debug, Args)]
pub struct DocServeArgs {
    /// Interface to bind (defaults to loopback only).
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
    /// TCP port to bind.
    #[arg(long, default_value_t = 4000)]
    pub port: u16,
    /// Do not watch and regenerate documentation when sources change.
    #[arg(long)]
    pub no_watch: bool,
}

/// Cleanup does not need an installed toolchain or dependency resolution.
#[derive(Debug, Args)]
pub struct CleanArgs {
    /// Use this `Archon.toml` instead of discovering the nearest one.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,
}

/// Options of `archon test`.
#[derive(Debug, Args)]
pub struct TestArgs {
    /// Shared options; `--test <name>` selects one test target.
    #[command(flatten)]
    pub common: Common,
    /// Only report cases whose `<target>::<suite>::<case>` name contains this text.
    #[arg(value_name = "FILTER")]
    pub filter: Option<String>,
    /// Build the test targets without running them.
    #[arg(long)]
    pub no_run: bool,
}

/// Options shared by every command.
#[derive(Debug, Args)]
pub struct Common {
    /// Use this `Archon.toml` instead of discovering the nearest one.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,
    /// Toolchain directory (default: $ARCHON_TOOLCHAIN).
    #[arg(long, value_name = "DIR")]
    pub toolchain: Option<PathBuf>,
    /// Where this package's build outputs go (default: `.telos/build/debug`).
    #[arg(long, value_name = "DIR")]
    pub target_dir: Option<PathBuf>,
    /// Select the binary target by name.
    #[arg(long, value_name = "NAME", conflicts_with_all = ["test", "example", "bench"])]
    pub bin: Option<String>,
    /// Select the `[[test]]` target by name.
    #[arg(long, value_name = "NAME", conflicts_with_all = ["example", "bench"])]
    pub test: Option<String>,
    /// Select the `[[example]]` target by name.
    #[arg(long, value_name = "NAME", conflicts_with = "bench")]
    pub example: Option<String>,
    /// Select the `[[bench]]` target by name.
    #[arg(long, value_name = "NAME")]
    pub bench: Option<String>,
}

/// Any failure of an Archon command.
#[derive(Debug, Error)]
pub enum ArchonError {
    /// Package-local state could not be removed.
    #[error("cannot clean {path}: {error}")]
    Clean { path: PathBuf, error: std::io::Error },
    /// No manifest.
    #[error(transparent)]
    Discovery(#[from] DiscoveryError),
    /// Toolchain selection or loading failed.
    #[error(transparent)]
    Toolchain(#[from] ToolchainError),
    /// The manifest is invalid.
    #[error("{path}: {error}")]
    Manifest {
        /// The manifest.
        path: PathBuf,
        /// What is wrong.
        error: ManifestError,
    },
    /// Target selection failed.
    #[error(transparent)]
    Target(#[from] TargetError),
    /// Resolution or building failed.
    #[error(transparent)]
    Build(#[from] BuildError),
    /// The built package could not be loaded or run.
    #[error("run failed: {0}")]
    Run(String),
    /// At least one test case or test binary failed.
    #[error("test run failed: {failed} failed case(s), {crashed} binary crash(es)")]
    TestsFailed {
        /// Failed cases.
        failed: usize,
        /// Test binaries that raised before reporting every case.
        crashed: usize,
    },
    /// Documentation generation or rendering failed.
    #[error("documentation failed: {0}")]
    Documentation(String),
    /// Canonical built-in Universe source operation failed.
    #[error("canonical Universe operation failed: {0}")]
    CanonicalUniverse(String),
}

/// Parses `args` and runs the command; failures render once to stderr and map by root cause.
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    ExitCode::from(execute(args))
}

/// Like [`run`], but returns the numeric status.
pub fn execute(args: impl IntoIterator<Item = OsString>) -> u8 {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            let code = error.exit_code();
            let _ = error.print();
            return u8::try_from(code).unwrap_or(2);
        }
    };
    if cli.version && cli.command.is_some() {
        let error = Cli::command().error(ErrorKind::ArgumentConflict, "--version cannot be used with a subcommand");
        let code = error.exit_code();
        let _ = error.print();
        return u8::try_from(code).unwrap_or(2);
    }
    if cli.version {
        match version_report(cli.verbose) {
            Ok(report) => {
                print!("{report}");
                return 0;
            }
            Err(error) => {
                eprintln!("archon version provenance is invalid: {error}");
                return 1;
            }
        }
    }
    let Some(command) = cli.command else {
        let error = Cli::command().error(ErrorKind::MissingSubcommand, "a subcommand is required");
        let code = error.exit_code();
        let _ = error.print();
        return u8::try_from(code).unwrap_or(2);
    };
    let diagnostic_options = DiagnosticOptions {
        config: RenderConfig::from_env(cli.color, cli.plain),
        detail: cli.diagnostic_detail.into(),
        format: match cli.diagnostic_format {
            DiagnosticFormatArg::Text => phalcom_core::diagnostics::toolchain::DiagnosticFormat::Text,
            DiagnosticFormatArg::Json => phalcom_core::diagnostics::toolchain::DiagnosticFormat::Json,
        },
    };
    match dispatch(command) {
        Ok(()) => 0,
        Err(error) => {
            eprint!("{}", render_archon_error(&error, &diagnostic_options));
            archon_error_exit_code(&error)
        }
    }
}

fn render_archon_error(error: &ArchonError, options: &DiagnosticOptions) -> String {
    use phalcom_core::diagnostics::toolchain::{ToolchainDiagnosticContext, render_plan_execution_error};

    match error {
        ArchonError::Build(BuildError::Compile { package, error }) => {
            let context = ToolchainDiagnosticContext {
                package: Some(package),
                target: None,
                phase: Some(archon_phase(error)),
                source: None,
                artifact: None,
            };
            render_plan_execution_error(error, &context, &options.config, options.detail, options.format)
        }
        ArchonError::Build(error) => render_archon_generic("toolchain.build.failed", &error.to_string(), options),
        ArchonError::Run(message) => render_archon_generic("toolchain.run.failed", message, options),
        ArchonError::Documentation(message) => render_archon_generic("toolchain.documentation.failed", message, options),
        ArchonError::CanonicalUniverse(message) => render_archon_generic("toolchain.universe.failed", message, options),
        ArchonError::Toolchain(error) => render_archon_generic("toolchain.selection.failed", &error.to_string(), options),
        ArchonError::Discovery(error) => render_archon_generic("toolchain.project.not_found", &error.to_string(), options),
        ArchonError::Manifest { path, error } => render_archon_generic("toolchain.manifest.invalid", &format!("{}: {error}", path.display()), options),
        ArchonError::Target(error) => render_archon_generic("toolchain.target.invalid", &error.to_string(), options),
        ArchonError::Clean { path, error } => render_archon_generic("toolchain.clean.failed", &format!("cannot clean {}: {error}", path.display()), options),
        ArchonError::TestsFailed { .. } => render_archon_generic("toolchain.tests.failed", &error.to_string(), options),
    }
}

fn archon_phase(error: &phalcom_core::toolchain::PlanExecutionError) -> phalcom_core::diagnostics::toolchain::ToolchainPhase {
    use phalcom_core::diagnostics::toolchain::ToolchainPhase;
    use phalcom_core::error::PhError;
    use phalcom_core::incremental::BuildError;
    use phalcom_core::modules::canonical_artifact::TeloscArtifactError;
    use phalcom_core::modules::compile::ProgramCompileError;
    use phalcom_core::modules::package_image::PackageCompilerImageError;
    use phalcom_core::toolchain::PlanExecutionError;

    let root = match error {
        PlanExecutionError::Build(error) | PlanExecutionError::Incremental(BuildError::Compilation(error)) => error,
        PlanExecutionError::ArtifactRead { .. } => return ToolchainPhase::Resolve,
        PlanExecutionError::Incremental(_) => return ToolchainPhase::Publish,
        _ => return ToolchainPhase::Resolve,
    };
    let compile_error = match root {
        TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(error)) => Some(error),
        TeloscArtifactError::ProgramExecution(PhError::ProgramCompile(error)) => Some(error.as_ref()),
        _ => None,
    };
    if let Some(error) = compile_error {
        return match error {
            ProgramCompileError::Semantic(_) => ToolchainPhase::Semantic,
            ProgramCompileError::Parse(_) | ProgramCompileError::ModuleLoad(phalcom_modules::ModuleLoadError::Parse { .. }) => ToolchainPhase::Parse,
            ProgramCompileError::Link(_) => ToolchainPhase::Link,
            ProgramCompileError::Resolution(_) | ProgramCompileError::Project(_) | ProgramCompileError::Source(_) => ToolchainPhase::Resolve,
            _ => ToolchainPhase::Lower,
        };
    }
    match root {
        TeloscArtifactError::ProgramCompilation(_) => ToolchainPhase::Lower,
        TeloscArtifactError::ProgramExecution(PhError::Compile(_)) | TeloscArtifactError::ExecutableCapture(_) => ToolchainPhase::Lower,
        TeloscArtifactError::GeneratedExecutableValidation(_) => ToolchainPhase::ValidateArtifact,
        TeloscArtifactError::ExecutableValidation(_) | TeloscArtifactError::Artifact(_) | TeloscArtifactError::Io(_) => ToolchainPhase::ValidateArtifact,
        _ => ToolchainPhase::Resolve,
    }
}

fn render_archon_generic(code: &str, message: &str, options: &DiagnosticOptions) -> String {
    match options.format {
        phalcom_core::diagnostics::toolchain::DiagnosticFormat::Text => {
            phalcom_diagnostics::format_diagnostic(Some(code), phalcom_diagnostics::Severity::Error, message, &[], &[], &[], &options.config)
        }
        phalcom_core::diagnostics::toolchain::DiagnosticFormat::Json => format!(
            "{}\n",
            serde_json::json!({
                "severity": "error",
                "code": code,
                "message": message,
                "family": "toolchain",
                "primary": null,
                "related": [],
                "context": [],
            })
        ),
    }
}

fn archon_error_exit_code(error: &ArchonError) -> u8 {
    use phalcom_core::diagnostics::compiler::CompilerDiagnosticClass;
    use phalcom_core::error::PhError;
    use phalcom_core::modules::canonical_artifact::TeloscArtifactError;
    use phalcom_core::modules::compile::ProgramCompileError;
    use phalcom_core::toolchain::PlanExecutionError;

    fn plan_code(error: &PlanExecutionError) -> u8 {
        let root = match error {
            PlanExecutionError::Build(error) => Some(error),
            PlanExecutionError::Incremental(phalcom_core::incremental::BuildError::Compilation(error)) => Some(error),
            PlanExecutionError::Incremental(phalcom_core::incremental::BuildError::Io(_))
            | PlanExecutionError::Incremental(phalcom_core::incremental::BuildError::State(_)) => return 74,
            _ => return 1,
        };
        match root.expect("root error present") {
            TeloscArtifactError::Io(_) => 74,
            TeloscArtifactError::GeneratedExecutableValidation(_) | TeloscArtifactError::VmBootstrap(_) => 1,
            TeloscArtifactError::ProgramExecution(PhError::Compile(error)) => match error.diagnostic_class() {
                CompilerDiagnosticClass::InternalCompiler => 1,
                CompilerDiagnosticClass::UserSource | CompilerDiagnosticClass::UnsupportedLowering | CompilerDiagnosticClass::RepresentationLimit => 65,
            },
            TeloscArtifactError::ProgramCompilation(failure) => match failure.error.diagnostic_class() {
                CompilerDiagnosticClass::InternalCompiler => 1,
                CompilerDiagnosticClass::UserSource | CompilerDiagnosticClass::UnsupportedLowering | CompilerDiagnosticClass::RepresentationLimit => 65,
            },
            TeloscArtifactError::ProgramExecution(PhError::ProgramCompile(error)) => match error.as_ref() {
                ProgramCompileError::Semantic(_)
                | ProgramCompileError::Parse(_)
                | ProgramCompileError::ModuleLoad(phalcom_modules::ModuleLoadError::Parse { .. }) => 65,
                _ => 1,
            },
            TeloscArtifactError::PackageCompilerImage(phalcom_core::modules::package_image::PackageCompilerImageError::Compile(
                ProgramCompileError::Semantic(_)
                | ProgramCompileError::Parse(_)
                | ProgramCompileError::ModuleLoad(phalcom_modules::ModuleLoadError::Parse { .. }),
            )) => 65,
            TeloscArtifactError::PackageCompilerImage(phalcom_core::modules::package_image::PackageCompilerImageError::Compile(_)) => 1,
            TeloscArtifactError::ProgramExecution(PhError::Parse(_)) => 65,
            TeloscArtifactError::ExecutableValidation(_) | TeloscArtifactError::Artifact(_) => 65,
            _ => 1,
        }
    }

    match error {
        ArchonError::Build(BuildError::Compile { error, .. }) => plan_code(error),
        _ => 1,
    }
}

fn dispatch(command: Command) -> Result<(), ArchonError> {
    match command {
        Command::Check(common) => act(&common, BuildAction::Check),
        Command::Build(common) => act(&common, BuildAction::Build),
        Command::Run(common) => act(&common, BuildAction::Run),
        Command::Test(args) => test(&args),
        Command::Bench(common) => bench(&common),
        Command::Doc(args) => doc(&args),
        Command::Clean(args) => clean(&args),
    }
}

fn clean(args: &CleanArgs) -> Result<(), ArchonError> {
    let current = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let manifest = discovery::locate(args.manifest_path.as_deref(), &current)?;
    let manifest = manifest.canonicalize().map_err(|error| ArchonError::Clean { path: manifest, error })?;
    let state = manifest.parent().expect("a manifest file has a parent").join(".telos");
    match std::fs::symlink_metadata(&state) {
        Ok(metadata) => {
            let removed = if metadata.is_dir() && !metadata.file_type().is_symlink() {
                std::fs::remove_dir_all(&state)
            } else {
                std::fs::remove_file(&state)
            };
            removed.map_err(|error| ArchonError::Clean { path: state.clone(), error })?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(ArchonError::Clean { path: state, error }),
    }
    println!("cleaned {}", state.display());
    Ok(())
}

/// The target a `--test/--example/--bench` flag names, if one was given.
fn explicit_target(manifest: &Manifest, common: &Common) -> Result<Option<target::SelectedBuildTarget>, TargetError> {
    let named = [
        (TargetKind::Test, &common.test),
        (TargetKind::Example, &common.example),
        (TargetKind::Bench, &common.bench),
    ]
    .into_iter()
    .find_map(|(kind, name)| name.as_deref().map(|name| (kind, name)));
    named.map(|(kind, name)| target::select_named_target(manifest, kind, name)).transpose()
}

/// Everything one command needs: the resolved graph and the loaded toolchain.
struct Session {
    graph: ProjectGraph,
    toolchain: Toolchain,
    output_dir: PathBuf,
}

impl Session {
    fn open(common: &Common) -> Result<Self, ArchonError> {
        let current_dir = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
        let manifest_path = discovery::locate(common.manifest_path.as_deref(), &current_dir)?;
        let graph = ProjectGraph::load(&manifest_path)?;
        let toolchain_dir = Toolchain::select(common.toolchain.as_deref(), std::env::var_os(TOOLCHAIN_ENV).map(PathBuf::from))?;
        let toolchain = Toolchain::load(&toolchain_dir)?;
        let root = &graph.nodes[graph.root()];
        let output_dir = common
            .target_dir
            .clone()
            .unwrap_or_else(|| root.root_dir.join(".telos").join("build").join("debug"));
        Ok(Self { graph, toolchain, output_dir })
    }

    fn open_project(common: &ProjectCommon) -> Result<Self, ArchonError> {
        let current_dir = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
        let manifest_path = discovery::locate(common.manifest_path.as_deref(), &current_dir)?;
        let graph = ProjectGraph::load(&manifest_path)?;
        let toolchain_dir = Toolchain::select(common.toolchain.as_deref(), std::env::var_os(TOOLCHAIN_ENV).map(PathBuf::from))?;
        let toolchain = Toolchain::load(&toolchain_dir)?;
        let root = &graph.nodes[graph.root()];
        let output_dir = common
            .target_dir
            .clone()
            .unwrap_or_else(|| root.root_dir.join(".telos").join("build").join("debug"));
        Ok(Self { graph, toolchain, output_dir })
    }

    fn manifest(&self) -> &Manifest {
        &self.graph.nodes[self.graph.root()].manifest
    }

    fn builder(&self) -> Builder<'_> {
        Builder::new(&self.toolchain, &self.graph, self.output_dir.clone())
    }
}

/// Returns the documentation root controlled by the selected package output policy.
fn doc_root(session: &Session, common: &ProjectCommon) -> PathBuf {
    common
        .target_dir
        .clone()
        .unwrap_or_else(|| session.graph.nodes[session.graph.root()].root_dir.join(".telos"))
        .join("doc")
}

fn is_canonical_universe_manifest(root_manifest: &Path) -> bool {
    phalcom_modules::manifest_authority_for(root_manifest) == phalcom_modules::ManifestAuthority::CompilerBuiltin
}

fn should_include_toolchain_universe(root_manifest: &Path, no_universe: bool, bundles: &[serde_json::Value]) -> bool {
    if no_universe || is_canonical_universe_manifest(root_manifest) {
        return false;
    }
    // The current renderer routes bundles by package name and version, so it cannot host two entries with the same route key.
    let universe_version = phalcom_common::identity::BUILTIN_UNIVERSE.version;
    !bundles
        .iter()
        .any(|bundle| bundle["package"]["name"] == "universe" && bundle["package"]["version"] == universe_version)
}

fn build_canonical_universe_artifact(session: &Session) -> Result<PathBuf, ArchonError> {
    let root = &session.graph.nodes[session.graph.root()];
    let artifact = session
        .output_dir
        .join(format!("{}-{}.telosc", root.manifest.package.name, root.manifest.package.version));
    phalcom_core::modules::universe_artifact_store::build_universe_artifact(&root.root_dir.join(".telos"), &artifact, false, false)
        .map_err(|error| ArchonError::CanonicalUniverse(error.to_string()))?;
    Ok(artifact)
}

fn canonical_universe_documentation(session: &Session) -> Result<PackageDocumentation, ArchonError> {
    let artifact = build_canonical_universe_artifact(session)?;
    let bytes = std::fs::read(&artifact).map_err(|error| ArchonError::Documentation(format!("{}: {error}", artifact.display())))?;
    let section = load_artifact_presentation(&bytes, ArtifactPresentationPolicy::Documentation, &session.toolchain.limits)
        .map_err(|error| ArchonError::Documentation(error.to_string()))?
        .ok_or_else(|| ArchonError::Documentation("canonical Universe artifact has no documentation presentation".into()))?;
    Ok(PackageDocumentation {
        section,
        diagnostics: Vec::new(),
    })
}

/// Builds the current package's modern static documentation website.
fn doc_build(args: &DocArgs) -> Result<PathBuf, ArchonError> {
    let session = Session::open_project(&args.common)?;
    let renderer = session.toolchain.docsite.as_deref().ok_or_else(|| {
        ArchonError::Documentation("the selected toolchain has no `docsite` renderer; configure `docsite = \"share/telos/docsite\"` in toolchain.toml".into())
    })?;
    let package = session.manifest().package.name.to_string();
    let version = session.manifest().package.version.to_string();
    let root_manifest = session.graph.nodes[session.graph.root()].root_dir.join(discovery::MANIFEST_NAME);
    let documents = if is_canonical_universe_manifest(&root_manifest) {
        vec![(package.clone(), version.clone(), canonical_universe_documentation(&session)?)]
    } else {
        let target = target::select_build_target(session.manifest(), None)?;
        let mut builder = session.builder();
        if args.dependencies {
            builder.document_all()?
        } else {
            vec![(package.clone(), version.clone(), builder.document(&target)?)]
        }
    };
    let mut bundles = Vec::with_capacity(documents.len());
    for (name, version, documentation) in documents {
        bundles.push(bundle_json(name, version, documentation)?);
    }
    if should_include_toolchain_universe(&root_manifest, args.no_universe, &bundles) {
        match universe_bundle(&session)? {
            Some(bundle) => bundles.push(bundle),
            None => eprintln!(
                "warning: the toolchain Universe carries no documentation section, so Universe is left out of this site; rebuild the toolchain or pass `--no-universe` to silence this"
            ),
        }
    }
    let bundle = bundles
        .iter()
        .find(|bundle| bundle["package"]["name"] == package && bundle["package"]["version"] == version)
        .expect("root is documented")
        .clone();
    let root = doc_root(&session, &args.common);
    let bundle_directory = root.join("bundles");
    std::fs::create_dir_all(&bundle_directory).map_err(|error| ArchonError::Documentation(format!("{}: {error}", bundle_directory.display())))?;
    for entry in &bundles {
        let name = entry["package"]["name"].as_str().expect("name");
        let version = entry["package"]["version"].as_str().expect("version");
        let path = bundle_directory.join(format!("{name}-{version}.json"));
        std::fs::write(&path, serde_json::to_vec_pretty(entry).expect("JSON"))
            .map_err(|error| ArchonError::Documentation(format!("{}: {error}", path.display())))?;
    }
    let rendered = if args.dependencies || bundles.len() > 1 {
        serde_json::json!({"schema": 2, "defaultPackage": {"name": package, "version": version}, "packages": bundles})
    } else {
        bundle
    };
    let site = root.join("site");
    telos_cli::web_build::build(
        renderer,
        &site,
        &PackageLabel { name: package, version },
        &serde_json::to_string(&rendered).expect("JSON"),
    )
    .map_err(|error| ArchonError::Documentation(error.to_string()))?;
    println!("documentation: {}", site.display());
    Ok(site)
}

/// Loads the selected toolchain's built-in Universe documentation as a bundle.
///
/// The bundle comes from the toolchain's compiled artifact, so a documentation
/// command never recompiles Universe. Returns `None` when the artifact carries
/// no documentation section; the caller reports that rather than failing the
/// whole site. Unreadable or malformed artifacts are errors.
fn universe_bundle(session: &Session) -> Result<Option<serde_json::Value>, ArchonError> {
    let path = &session.toolchain.universe_authority.path;
    let bytes = std::fs::read(path).map_err(|error| ArchonError::Documentation(format!("{}: {error}", path.display())))?;
    let section = phalcom_core::modules::load_artifact_presentation(
        &bytes,
        phalcom_core::modules::ArtifactPresentationPolicy::Documentation,
        &session.toolchain.limits,
    )
    .map_err(|error| ArchonError::Documentation(format!("{}: {error}", path.display())))?;
    let Some(section) = section else {
        return Ok(None);
    };
    let version = phalcom_common::identity::BUILTIN_UNIVERSE.version.to_owned();
    bundle_json("universe".into(), version, PackageDocumentation { section, diagnostics: vec![] }).map(Some)
}

fn bundle_json(package: String, version: String, documentation: PackageDocumentation) -> Result<serde_json::Value, ArchonError> {
    let diagnostics = documentation
        .diagnostics
        .iter()
        .map(|diagnostic| CompilerDiagnostic {
            module: diagnostic.module.clone(),
            line: diagnostic.line,
            column: diagnostic.column,
            code: diagnostic.code.clone(),
            severity: diagnostic.severity.clone(),
            message: diagnostic.message.clone(),
        })
        .collect::<Vec<_>>();
    let input = SiteInput {
        package: PackageLabel { name: package, version },
        section: &documentation.section,
        diagnostics: &diagnostics,
        limits: SiteLimits::default(),
    };
    let bundle = generate_bundle(&input).map_err(|error| ArchonError::Documentation(error.to_string()))?;
    serde_json::from_str(&bundle.json).map_err(|error| ArchonError::Documentation(format!("invalid generated bundle: {error}")))
}

/// Runs one Archon documentation operation.
fn doc(args: &DocArgs) -> Result<(), ArchonError> {
    let implied_serve = DocCommand::Serve(DocServeArgs {
        host: "127.0.0.1".into(),
        port: 4000,
        no_watch: false,
    });
    let command = args.command.as_ref().unwrap_or(if args.open { &implied_serve } else { &DocCommand::Build });
    match command {
        DocCommand::Build => {
            doc_build(args)?;
            Ok(())
        }
        DocCommand::Clean => {
            let current = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
            let manifest = discovery::locate(args.common.manifest_path.as_deref(), &current)?;
            let package_root = manifest.parent().expect("a manifest file has a parent");
            let root = args.common.target_dir.clone().unwrap_or_else(|| package_root.join(".telos")).join("doc");
            if root.exists() {
                std::fs::remove_dir_all(&root).map_err(|error| ArchonError::Documentation(format!("{}: {error}", root.display())))?;
            }
            println!("cleaned {}", root.display());
            Ok(())
        }
        DocCommand::Serve(options) => {
            let root = doc_build(args)?;
            serve_docs(args, &root, options, args.open)
        }
    }
}

/// Serves generated files from `root` without following a request outside it.
fn serve_docs(args: &DocArgs, root: &std::path::Path, options: &DocServeArgs, open: bool) -> Result<(), ArchonError> {
    let address = format!("{}:{}", options.host, options.port);
    let listener = TcpListener::bind(&address).map_err(|error| ArchonError::Documentation(format!("cannot bind {address}: {error}")))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| ArchonError::Documentation(format!("cannot configure server: {error}")))?;
    let url = format!("http://{address}/");
    println!("serving documentation at {url}");
    if open {
        open_browser(&url)?;
    }
    let mut watched = if options.no_watch { None } else { Some(source_stamp(args)?) };
    if watched.is_some() {
        eprintln!("watching package source; pass --no-watch to disable rebuilds");
    }
    loop {
        if let Some(previous) = watched.as_mut() {
            let current = source_stamp(args)?;
            if current > *previous {
                eprintln!("source changed; rebuilding documentation");
                doc_build(args)?;
                *previous = current;
            }
        }
        let Ok((mut stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(150));
            continue;
        };
        // Accepted streams inherit the listener's nonblocking mode. A browser may
        // preconnect before it sends an HTTP request, so use a bounded blocking
        // read instead of turning that normal `WouldBlock` into a server failure.
        stream
            .set_nonblocking(false)
            .map_err(|error| ArchonError::Documentation(format!("cannot configure client: {error}")))?;
        stream
            .set_read_timeout(Some(Duration::from_millis(250)))
            .map_err(|error| ArchonError::Documentation(format!("cannot configure client: {error}")))?;
        let mut request = [0_u8; 4096];
        let Some(read) = read_request(&mut stream, &mut request).map_err(|error| ArchonError::Documentation(format!("server read failed: {error}")))? else {
            continue;
        };
        let target = std::str::from_utf8(&request[..read])
            .ok()
            .and_then(|text| text.lines().next())
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/");
        let file = resolve_site_file(root, target);
        let response = if let Some(file) = file.filter(|file| file.is_file()) {
            let body = std::fs::read(&file).map_err(|error| ArchonError::Documentation(format!("{}: {error}", file.display())))?;
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
                body.len(),
                content_type(&file)
            )
            .into_bytes()
            .into_iter()
            .chain(body)
            .collect::<Vec<_>>()
        } else {
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
        };
        stream
            .write_all(&response)
            .map_err(|error| ArchonError::Documentation(format!("server write failed: {error}")))?;
    }
}

/// Reads one HTTP request, accepting browser preconnections that close or time out before sending one.
fn read_request(stream: &mut std::net::TcpStream, request: &mut [u8]) -> std::io::Result<Option<usize>> {
    match stream.read(request) {
        Ok(0) => Ok(None),
        Ok(read) => Ok(Some(read)),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::Interrupted | std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// Latest modification time among package manifests and source trees. Generated `.telos` state is excluded.
fn source_stamp(args: &DocArgs) -> Result<SystemTime, ArchonError> {
    let current = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let manifest = discovery::locate(args.common.manifest_path.as_deref(), &current)?;
    let mut latest = std::fs::metadata(&manifest).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
    fn walk(dir: &Path, latest: &mut SystemTime) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.file_name().is_some_and(|name| name == ".telos") {
                continue;
            }
            if path.is_dir() {
                walk(&path, latest);
            } else if let Ok(modified) = entry.metadata().and_then(|m| m.modified()) {
                *latest = (*latest).max(modified);
            }
        }
    }
    if let Some(root) = manifest.parent() {
        walk(&root.join("src"), &mut latest);
    }
    Ok(latest)
}

/// Resolves a request to a generated static file without permitting traversal.
/// Directories map to their prerendered `index.html`, including package/version routes.
fn resolve_site_file(root: &std::path::Path, target: &str) -> Option<PathBuf> {
    let relative = target.split('?').next().unwrap_or("/").trim_start_matches('/');
    let relative = if relative.is_empty() { "index.html" } else { relative };
    let path = std::path::Path::new(relative);
    if !path.components().all(|part| matches!(part, std::path::Component::Normal(_))) {
        return None;
    }
    let file = root.join(path);
    Some(if file.is_dir() { file.join("index.html") } else { file })
}

fn content_type(path: &std::path::Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Opens a verified local documentation URL with the platform's default browser.
fn open_browser(url: &str) -> Result<(), ArchonError> {
    #[cfg(target_os = "macos")]
    let command = ("open", Vec::<&str>::new());
    #[cfg(target_os = "windows")]
    let command = ("cmd", vec!["/C", "start"]);
    #[cfg(all(unix, not(target_os = "macos")))]
    let command = ("xdg-open", Vec::<&str>::new());
    let status = std::process::Command::new(command.0)
        .args(command.1)
        .arg(url)
        .status()
        .map_err(|error| ArchonError::Documentation(format!("cannot open {url}: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(ArchonError::Documentation(format!("cannot open {url}: {status}")))
    }
}

/// Loads `artifact` into a fresh VM (optionally routing its output) and runs it.
fn run_program(toolchain: &Toolchain, artifact: &std::path::Path, dependencies: &[PathBuf], output: Option<Box<dyn RuntimeOutput>>) -> Result<(), ArchonError> {
    let loaded = load_package_telosc(artifact, &toolchain.universe, dependencies, &toolchain.limits).map_err(|error| ArchonError::Run(error.to_string()))?;
    let mut vm = toolchain.universe.new_vm().map_err(|error| ArchonError::Run(format!("{error:?}")))?;
    if let Some(output) = output {
        vm.set_output(output);
    }
    loaded.install_into(&mut vm).map_err(|error| ArchonError::Run(format!("{error:?}")))
}

fn act(common: &Common, action: BuildAction) -> Result<(), ArchonError> {
    let session = Session::open(common)?;
    let manifest = session.manifest();
    let root_manifest = session.graph.nodes[session.graph.root()].root_dir.join(discovery::MANIFEST_NAME);
    if is_canonical_universe_manifest(&root_manifest) {
        match action {
            BuildAction::Check => {
                phalcom_core::modules::canonical_universe_program().map_err(|error| ArchonError::CanonicalUniverse(error.to_string()))?;
                println!("checked {} {}: no errors", manifest.package.name, manifest.package.version);
                return Ok(());
            }
            BuildAction::Build => {
                let artifact = build_canonical_universe_artifact(&session)?;
                println!("built {} {} -> {}", manifest.package.name, manifest.package.version, artifact.display());
                return Ok(());
            }
            BuildAction::Run | BuildAction::Test | BuildAction::Bench => {}
        }
    }
    let target = match explicit_target(manifest, common)? {
        Some(target) => target,
        None => match action {
            BuildAction::Run => target::select_run_target(manifest, common.bin.as_deref())?,
            _ => target::select_build_target(manifest, common.bin.as_deref())?,
        },
    };
    let mut builder = session.builder();
    let outcome = builder.run(&RootRequest { action, target })?;
    let name = &manifest.package.name;
    match (action, &outcome.artifact) {
        (BuildAction::Check, _) => println!("checked {name} {}: no errors", manifest.package.version),
        (BuildAction::Run, Some(artifact)) => run_program(&session.toolchain, artifact, &outcome.dependency_artifacts, None)?,
        (_, Some(artifact)) => println!("built {name} {} -> {}", manifest.package.version, artifact.display()),
        (_, None) => {}
    }
    Ok(())
}

/// `archon test`: builds each selected test overlay, runs it under the harness, and aggregates the reported cases.
fn test(args: &TestArgs) -> Result<(), ArchonError> {
    let session = Session::open(&args.common)?;
    let manifest = session.manifest();
    let targets = match &args.common.test {
        Some(name) => vec![target::select_named_target(manifest, TargetKind::Test, name)?],
        None => manifest
            .tests
            .iter()
            .map(|declared| target::select_named_target(manifest, TargetKind::Test, &declared.name))
            .collect::<Result<Vec<_>, _>>()?,
    };
    if targets.is_empty() {
        println!("no test targets in {}", manifest.package.name);
        return Ok(());
    }
    let mut builder = session.builder();
    let (mut failed, mut crashed, mut passed) = (0, 0, 0);
    for target in targets {
        let name = target.id.name.clone();
        let action = if args.no_run { BuildAction::Build } else { BuildAction::Test };
        let outcome = builder.run(&RootRequest { action, target })?;
        let Some(artifact) = outcome.artifact else { continue };
        if args.no_run {
            println!("built test `{name}` -> {}", artifact.display());
            continue;
        }
        println!("running test target `{name}`");
        let sink = HarnessSink::new(std::io::stdout());
        let handle = sink.handle();
        let run = run_program(&session.toolchain, &artifact, &outcome.dependency_artifacts, Some(Box::new(sink)));
        let report = TargetReport::aggregate(&name, &handle.records(), args.filter.as_deref());
        for (case, message) in &report.failed {
            println!("  FAIL {case}: {message}");
        }
        for (case, reason) in &report.skipped {
            println!("  skip {case}: {reason}");
        }
        match run {
            Err(error) => {
                crashed += 1;
                println!("  CRASH test target `{name}` stopped before reporting every case: {error}");
            }
            Ok(()) if handle.records().is_empty() => {
                crashed += 1;
                println!("  CRASH test target `{name}` reported no cases; does its entry call `Harness.run`?");
            }
            Ok(()) => {}
        }
        println!(
            "  {name}: {} passed, {} failed, {} skipped, {} filtered out",
            report.passed,
            report.failed.len(),
            report.skipped.len(),
            report.filtered
        );
        passed += report.passed;
        failed += report.failed.len();
    }
    if failed > 0 || crashed > 0 {
        return Err(ArchonError::TestsFailed { failed, crashed });
    }
    if !args.no_run {
        println!("test result: ok. {passed} passed");
    }
    Ok(())
}

/// `archon bench`: builds and runs each selected benchmark target; output goes straight through.
fn bench(common: &Common) -> Result<(), ArchonError> {
    let session = Session::open(common)?;
    let manifest = session.manifest();
    let targets = match &common.bench {
        Some(name) => vec![target::select_named_target(manifest, TargetKind::Bench, name)?],
        None => manifest
            .benches
            .iter()
            .map(|declared| target::select_named_target(manifest, TargetKind::Bench, &declared.name))
            .collect::<Result<Vec<_>, _>>()?,
    };
    if targets.is_empty() {
        println!("no bench targets in {}", manifest.package.name);
        return Ok(());
    }
    let mut builder = session.builder();
    for target in targets {
        println!("running bench `{}`", target.id.name);
        let outcome = builder.run(&RootRequest {
            action: BuildAction::Bench,
            target,
        })?;
        if let Some(artifact) = &outcome.artifact {
            run_program(&session.toolchain, artifact, &outcome.dependency_artifacts, None)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod documentation_server_tests {
    use super::{is_canonical_universe_manifest, read_request, resolve_site_file, should_include_toolchain_universe};

    #[test]
    fn universe_documentation_composition_uses_authority_and_renderer_key() {
        let root = tempfile::tempdir().expect("root");
        let ordinary_manifest = root.path().join("Archon.toml");
        std::fs::write(
            &ordinary_manifest,
            "[package]\nname = \"universe\"\nnamespace = \"example_universe\"\nversion = \"0.2.0\"\n\n[lib]\n",
        )
        .expect("ordinary manifest");
        let ordinary_bundle = serde_json::json!({"package": {"name": "universe", "version": "0.2.0"}});
        let builtin_bundle = serde_json::json!({
            "package": {
                "name": "universe",
                "version": phalcom_common::identity::BUILTIN_UNIVERSE.version
            }
        });

        assert!(should_include_toolchain_universe(&ordinary_manifest, false, &[ordinary_bundle]));
        assert!(!is_canonical_universe_manifest(&ordinary_manifest));
        assert!(!should_include_toolchain_universe(&ordinary_manifest, false, &[builtin_bundle]));
        assert!(!should_include_toolchain_universe(&ordinary_manifest, true, &[]));

        let builtin_manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/universe/Archon.toml");
        assert!(is_canonical_universe_manifest(&builtin_manifest));
        assert!(!should_include_toolchain_universe(&builtin_manifest, false, &[]));
    }

    #[test]
    fn static_server_resolves_prerendered_directory_routes_without_traversal() {
        let root = tempfile::tempdir().expect("root");
        let route = root.path().join("packages/app/0.1.0");
        std::fs::create_dir_all(&route).expect("route directory");
        std::fs::write(route.join("index.html"), "site").expect("index");
        assert_eq!(
            resolve_site_file(root.path(), "/packages/app/0.1.0/").as_deref(),
            Some(route.join("index.html").as_path())
        );
        assert!(resolve_site_file(root.path(), "/../secret").is_none());
        assert!(resolve_site_file(root.path(), "/packages/../../secret").is_none());
    }

    #[test]
    fn static_server_marks_modules_and_styles_with_browser_safe_types() {
        assert_eq!(super::content_type(std::path::Path::new("site.js")), "text/javascript; charset=utf-8");
        assert_eq!(super::content_type(std::path::Path::new("site.css")), "text/css; charset=utf-8");
    }

    #[test]
    fn static_server_ignores_a_nonblocking_preconnection_without_a_request() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind listener");
        listener.set_nonblocking(true).expect("make listener nonblocking");
        let address = listener.local_addr().expect("listener address");
        let _client = std::net::TcpStream::connect(address).expect("connect client");
        let (mut stream, _) = loop {
            match listener.accept() {
                Ok(connection) => break connection,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => std::thread::yield_now(),
                Err(error) => panic!("accept connection: {error}"),
            }
        };
        let mut request = [0_u8; 16];
        assert_eq!(read_request(&mut stream, &mut request).expect("ignore preconnection"), None);
    }
}
