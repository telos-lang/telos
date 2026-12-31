//! The `archon` command line.

use crate::build::{BuildError, Builder, RootRequest};
use crate::discovery::{self, DiscoveryError};
use crate::graph::ProjectGraph;
use crate::harness::{CaseRecord, CaseStatus, EventKind, EventRecord, HarnessSink, TargetReport};
use crate::manifest::{Manifest, ManifestError, TargetKind};
use crate::target::{self, TargetError};
use crate::toolchain::{Toolchain, ToolchainError};
use clap::{ArgAction, Args, CommandFactory, Parser, Subcommand, ValueEnum, error::ErrorKind};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime};
use telos_core::modules::{ArtifactPresentationPolicy, PackageDocumentation, load_artifact_presentation, load_package_telosc};
use telos_core::toolchain::BuildAction;
use telos_core::vm::RuntimeOutput;
use telos_diagnostics::style::{ColorMode, RenderConfig};
use telos_doc_site::{CompilerDiagnostic, PackageLabel, SiteInput, SiteLimits, generate_bundle};
use telos_modules::PackageName;
use telos_semantic::DiagnosticDetail;
use thiserror::Error;

/// Environment variable naming the toolchain directory.
pub const TOOLCHAIN_ENV: &str = "ARCHON_TOOLCHAIN";

fn version_report(verbose: bool) -> Result<String, String> {
    let build = telos_toolchain_info::BuildMetadata {
        built_at: env!("TELOS_BUILD_TIMESTAMP").into(),
        source_revision: env!("TELOS_SOURCE_REVISION").into(),
        host: env!("TELOS_BUILD_HOST").into(),
    };
    let generation = if verbose {
        std::env::current_exe()
            .ok()
            .map(|path| telos_toolchain_info::discover_generation_for_executable(&path))
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
    } else {
        None
    };
    Ok(telos_toolchain_info::render_version_report(
        "archon",
        env!("CARGO_PKG_VERSION"),
        &telos_modules::builtin::universe_source_mode().to_string(),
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
    /// Write one machine-readable performance report for the command.
    ///
    /// Requires an Archon binary built with the `perf-observability` feature.
    #[arg(long, value_name = "FILE", global = true)]
    pub perf_report: Option<PathBuf>,
    /// Performance collection detail. Defaults to `detailed` when --perf-report is used.
    #[arg(long, value_enum, requires = "perf_report", global = true)]
    pub perf_level: Option<PerfLevelArg>,
    /// Stable run identifier stored in the performance report.
    #[arg(long, value_name = "ID", requires = "perf_report", global = true)]
    pub perf_run_id: Option<String>,
    /// Override the semantic query step budget for package compilation (also via `TELOS_SEMANTIC_BUDGET`).
    #[arg(long, value_name = "N", global = true)]
    pub semantic_budget: Option<u64>,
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

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum PerfLevelArg {
    Summary,
    #[default]
    Detailed,
    Trace,
}

#[cfg(feature = "perf-observability")]
impl From<PerfLevelArg> for telos_observability::ObservabilityLevel {
    fn from(value: PerfLevelArg) -> Self {
        match value {
            PerfLevelArg::Summary => Self::Summary,
            PerfLevelArg::Detailed => Self::Detailed,
            PerfLevelArg::Trace => Self::Trace,
        }
    }
}

struct DiagnosticOptions {
    config: RenderConfig,
    detail: DiagnosticDetail,
    format: telos_core::diagnostics::toolchain::DiagnosticFormat,
}

/// Arguments for `archon run`.
#[derive(Debug, Args)]
pub struct RunArgs {
    #[command(flatten)]
    pub common: Common,

    /// Program arguments (after `--`), passed verbatim to the guest VM.
    #[arg(last = true, value_name = "ARGS")]
    pub program_args: Vec<std::ffi::OsString>,
}

/// Archon's commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new Telos package in a new directory.
    New(NewArgs),
    /// Initialize a Telos package in an existing directory.
    Init(InitArgs),
    /// Add dependencies to Archon.toml.
    Add(AddArgs),
    /// Remove dependencies from Archon.toml.
    #[command(visible_alias = "rm")]
    Remove(RemoveArgs),
    /// Fetch and materialize dependencies into local cache.
    Fetch(FetchArgs),
    /// Update dependencies in Archon.lock.
    Update(UpdateArgs),
    /// Display the dependency tree.
    Tree(TreeArgs),
    /// Display package metadata and dependencies.
    Info(InfoArgs),
    /// Output low-level machine-readable package metadata.
    Metadata(MetadataArgs),
    /// Semantically check the package.
    Check(Common),
    /// Build the package artifact.
    Build(Common),
    /// Build the package and run the selected binary (or `--example`).
    Run(RunArgs),
    /// Source-free CLI tooling (completions, docs, compatibility diff) over `CLI_SCHEMA`.
    Cli(telos_cli::cli::CliToolArgs),
    /// Build and run the package's integration tests under the Archon harness.
    Test(TestArgs),
    /// Run `@bench` registrations; `--bench <name>` selects a declared package bench target.
    Bench(BenchArgs),
    /// Build, serve, or remove modern package documentation.
    Doc(DocArgs),
    /// Remove the selected package's local build and incremental state.
    Clean(CleanArgs),
    /// Manage multi-package workspaces.
    Workspace(WorkspaceArgs),
    /// Start the local Telos System browser and interactive workspace server.
    System(SystemArgs),
    /// Internal single-entry runner used by `@isolate(Subprocess)`.
    #[command(name = "__run-v2-entry", hide = true)]
    InternalRunV2Entry(InternalRunV2EntryArgs),
}

/// Arguments for internal subprocess execution of one V2 test entry.
#[derive(Debug, Args)]
pub struct InternalRunV2EntryArgs {
    #[arg(long)]
    pub universe: PathBuf,
    #[arg(long)]
    pub artifact: PathBuf,
    #[arg(long = "dep")]
    pub dependencies: Vec<PathBuf>,
    #[arg(long)]
    pub artifact_identity: String,
    #[arg(long)]
    pub test_id: String,
    #[arg(long)]
    pub entry_id: String,
    #[arg(long)]
    pub run: String,
    #[arg(long, default_value_t = 0)]
    pub seed: i64,
    #[arg(long, default_value_t = 0)]
    pub ordinal: u64,
}

/// Arguments for `archon new`.
#[derive(Debug, Args)]
pub struct NewArgs {
    /// Target directory to create.
    #[arg(value_name = "PATH")]
    pub path: PathBuf,

    /// Create an executable package template.
    #[arg(long, group = "template")]
    pub bin: bool,

    /// Create a library package template.
    #[arg(long, group = "template")]
    pub lib: bool,

    /// Set the package name (defaults to final directory component).
    #[arg(long, value_name = "NAME")]
    pub name: Option<String>,

    /// Set the root module namespace (defaults to snake_case package name).
    #[arg(long, value_name = "IDENT")]
    pub namespace: Option<String>,

    /// Initialize a git repository.
    #[arg(long, group = "git_control")]
    pub git: bool,

    /// Do not initialize a git repository.
    #[arg(long, group = "git_control")]
    pub no_git: bool,

    /// Suppress status output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Show verbose output.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}

/// Arguments for `archon init`.
#[derive(Debug, Args)]
pub struct InitArgs {
    /// Directory to initialize (defaults to current directory).
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,

    /// Create an executable package template.
    #[arg(long, group = "template")]
    pub bin: bool,

    /// Create a library package template.
    #[arg(long, group = "template")]
    pub lib: bool,

    /// Set the package name (defaults to directory name).
    #[arg(long, value_name = "NAME")]
    pub name: Option<String>,

    /// Set the root module namespace (defaults to snake_case package name).
    #[arg(long, value_name = "IDENT")]
    pub namespace: Option<String>,

    /// Initialize a git repository.
    #[arg(long, group = "git_control")]
    pub git: bool,

    /// Do not initialize a git repository.
    #[arg(long, group = "git_control")]
    pub no_git: bool,

    /// Suppress status output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Show verbose output.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}

/// Arguments for `archon add`.
#[derive(Debug, Args)]
pub struct AddArgs {
    /// Dependency specifications (e.g. `collections`, `json@1.4`, `../geometry`).
    #[arg(value_name = "SPEC")]
    pub specs: Vec<String>,

    /// Add to [dev-dependencies] instead of [dependencies].
    #[arg(long)]
    pub dev: bool,

    /// Filesystem path to a local dependency package.
    #[arg(long, value_name = "DIR")]
    pub path: Option<PathBuf>,

    /// Override the dependency key / import binding name.
    #[arg(long, value_name = "ALIAS")]
    pub rename: Option<String>,

    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR")]
    pub registry: Option<PathBuf>,

    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,

    /// Specific workspace member package to modify.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Suppress status output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Show verbose output.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}

/// Arguments for `archon remove`.
#[derive(Debug, Args)]
pub struct RemoveArgs {
    /// Dependencies to remove from manifest.
    #[arg(value_name = "DEPENDENCY", required = true)]
    pub dependencies: Vec<String>,

    /// Remove from [dev-dependencies] instead of [dependencies].
    #[arg(long)]
    pub dev: bool,

    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Specific workspace member package to modify.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Suppress status output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Show verbose output.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}

/// Arguments for `archon fetch`.
#[derive(Debug, Args)]
pub struct FetchArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Require Archon.lock is up to date.
    #[arg(long)]
    pub locked: bool,

    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,

    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR")]
    pub registry: Option<PathBuf>,

    /// Specific workspace member package.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Apply to all packages in the workspace.
    #[arg(long, conflicts_with = "package")]
    pub workspace: bool,

    /// Exclude packages from the workspace operation.
    #[arg(long, value_name = "SPEC")]
    pub exclude: Vec<String>,

    /// Suppress status output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Show verbose output.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}

/// Arguments for `archon update`.
#[derive(Debug, Args)]
pub struct UpdateArgs {
    /// Specific dependencies to update.
    #[arg(value_name = "DEPENDENCY")]
    pub dependencies: Vec<String>,

    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Specific workspace member package to update dependencies for.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Update all packages in the workspace.
    #[arg(long, conflicts_with = "package")]
    pub workspace: bool,

    /// Exclude packages from the workspace update.
    #[arg(long, value_name = "SPEC")]
    pub exclude: Vec<String>,

    /// Preview updates without writing Archon.lock.
    #[arg(long)]
    pub dry_run: bool,

    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,

    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR")]
    pub registry: Option<PathBuf>,

    /// Suppress status output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Show verbose output.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}

/// Arguments for `archon tree`.
#[derive(Debug, Args)]
pub struct TreeArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Specific workspace member package.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Maximum display depth of the dependency tree.
    #[arg(short = 'd', long, value_name = "NUM")]
    pub depth: Option<usize>,

    /// Invert the tree direction (show dependents of dependencies).
    #[arg(short = 'i', long, value_name = "PACKAGE")]
    pub invert: Option<String>,

    /// Show duplicate dependencies that have already been displayed.
    #[arg(short = 'D', long)]
    pub duplicates: bool,

    /// Do not display dev-dependencies.
    #[arg(long)]
    pub no_dev: bool,

    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR")]
    pub registry: Option<PathBuf>,

    /// Output format: text or json.
    #[arg(long, default_value = "text")]
    pub format: String,
}

/// Arguments for `archon info`.
#[derive(Debug, Args)]
pub struct InfoArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Specific workspace member package.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Emit JSON representation.
    #[arg(long)]
    pub json: bool,

    /// Output format: text or json.
    #[arg(long, value_name = "FORMAT")]
    pub format: Option<String>,
}

/// Arguments for `archon metadata`.
#[derive(Debug, Args)]
pub struct MetadataArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Format version (default: 2).
    #[arg(long, default_value_t = 2)]
    pub format_version: u32,

    /// Do not include dependency graph information.
    #[arg(long)]
    pub no_deps: bool,

    /// Specific workspace member package.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Inspect all packages in the workspace.
    #[arg(long, conflicts_with = "package")]
    pub workspace: bool,

    /// Exclude packages from the workspace metadata.
    #[arg(long, value_name = "SPEC")]
    pub exclude: Vec<String>,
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
    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR", global = true)]
    pub registry: Option<PathBuf>,
    /// Require Archon.lock is up to date.
    #[arg(long, global = true)]
    pub locked: bool,
    /// Run without accessing network.
    #[arg(long, global = true)]
    pub offline: bool,
    /// Specific workspace member package.
    #[arg(short = 'p', long, value_name = "SPEC", global = true)]
    pub package: Option<String>,
    /// Apply to all packages in the workspace.
    #[arg(long, conflicts_with = "package", global = true)]
    pub workspace: bool,
    /// Exclude packages from the workspace operation.
    #[arg(long, value_name = "SPEC", global = true)]
    pub exclude: Vec<String>,
    /// Number of parallel jobs, defaults to # of logical CPUs.
    #[arg(short = 'j', long, value_name = "N", global = true)]
    pub jobs: Option<usize>,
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

    /// Specific workspace member package to clean.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,

    /// Clean all packages in the workspace.
    #[arg(long, conflicts_with = "package")]
    pub workspace: bool,

    /// Exclude packages from the workspace clean.
    #[arg(long, value_name = "SPEC")]
    pub exclude: Vec<String>,

    /// Clean only root disposable workspace state.
    #[arg(long)]
    pub workspace_state: bool,
}

/// Execution lane selector for `archon test`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, clap::ValueEnum)]
pub enum TestLaneArg {
    Runtime,
    Source,
    #[default]
    All,
}

/// Options of `archon test`.
#[derive(Debug, Args)]
pub struct TestArgs {
    /// Shared options; `--test <name>` selects one test target.
    #[command(flatten)]
    pub common: Common,
    /// Only report cases whose `<target>::<suite>::<case>` name contains this text.
    #[arg(value_name = "FILTER", conflicts_with = "filter_flag")]
    pub filter: Option<String>,
    /// Only report cases whose `<target>::<suite>::<case>` name contains this text.
    #[arg(long = "filter", value_name = "FILTER", conflicts_with = "filter")]
    pub filter_flag: Option<String>,
    /// Run only the package library's synthesized unit-test variant.
    #[arg(long, conflicts_with_all = ["tests", "test", "bin"])]
    pub lib: bool,
    /// Run only integration test targets (excluding synthesized unit-test variants).
    #[arg(long, conflicts_with_all = ["lib", "test", "bin"])]
    pub tests: bool,
    /// Select which test lane to run. Runtime-only selectors narrow `all` to
    /// the runtime lane; they are rejected with an explicit `--lane source`.
    #[arg(long, value_enum, default_value_t = TestLaneArg::All)]
    pub lane: TestLaneArg,
    /// Build the test targets without running them.
    #[arg(long)]
    pub no_run: bool,
    /// Root seed handed to runtime test targets as `ARCHON_TEST_SEED`.
    #[arg(long, value_name = "SEED")]
    pub seed: Option<i64>,
    /// Per-case time limit in seconds for runtime tests; defaults to 120 and
    /// `0` disables it. Supplying this option selects the runtime lane.
    #[arg(long, value_name = "SECS")]
    pub timeout: Option<u64>,
    /// List runtime test cases (`<suite>::<case>`, one per line) without running them.
    #[arg(long, conflicts_with = "no_run")]
    pub list: bool,
    /// List the compiler-issued test catalog of each built test target without loading or running the program.
    #[arg(long, conflicts_with_all = ["no_run", "list"])]
    pub catalog: bool,
    /// Run or inspect only the catalog test with this id (as printed by `--catalog`); repeatable.
    #[arg(long = "id", value_name = "TEST_ID")]
    pub ids: Vec<String>,
    /// Require a static test to carry this tag; repeatable tags are intersected.
    #[arg(long = "tag", value_name = "TAG")]
    pub tags: Vec<String>,
    /// Select only registrations of this kind (`test`, `example`, `property`, `bench`); repeatable.
    #[arg(long = "kind", value_enum, value_name = "KIND")]
    pub kinds: Vec<TestKindArg>,
    /// Replay one falsified property counterexample token (`hyp-v1-...`).
    #[arg(long = "replay", value_name = "TOKEN", conflicts_with_all = ["list", "catalog", "no_run"])]
    pub replay: Option<String>,
    /// Run or inspect only tests that failed in the previous run.
    #[arg(long = "failed", conflicts_with = "no_run")]
    pub failed: bool,
    /// Skip targets whose compiled artifact identity has not changed since the last passing run.
    #[arg(long = "changed", conflicts_with = "no_run")]
    pub changed: bool,
    /// Run or inspect deterministic partition `INDEX/TOTAL` (`1 <= INDEX <= TOTAL`) of selected tests.
    #[arg(long = "shard", value_name = "INDEX/TOTAL")]
    pub shard: Option<String>,
}

/// Options of `archon bench`.
///
/// Positional/--filter selection is registration-level. The package-target
/// selector remains `--bench <name>`; the two concepts are intentionally
/// distinct.
#[derive(Debug, Args)]
pub struct BenchArgs {
    #[command(flatten)]
    pub common: Common,
    /// Only run `@bench` registrations whose canonical target/module/callable identity contains this text.
    #[arg(value_name = "FILTER", conflicts_with = "filter_flag")]
    pub filter: Option<String>,
    /// Only run `@bench` registrations whose canonical target/module/callable identity contains this text.
    #[arg(long = "filter", value_name = "FILTER", conflicts_with = "filter")]
    pub filter_flag: Option<String>,
    /// Run only the package library's synthesized unit-test variant.
    #[arg(long, conflicts_with_all = ["tests", "test", "bin", "bench"])]
    pub lib: bool,
    /// Run only integration test targets that contain benchmark registrations.
    #[arg(long, conflicts_with_all = ["lib", "test", "bin", "bench"])]
    pub tests: bool,
    /// Per-benchmark time limit in seconds; `0` disables it.
    #[arg(long, value_name = "SECS", default_value_t = 120)]
    pub timeout: u64,
}

/// Registration kind selector for `--kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum TestKindArg {
    Test,
    Example,
    Property,
    Bench,
}

impl TestKindArg {
    fn to_catalog_kind(self) -> telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2 {
        match self {
            Self::Test => telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test,
            Self::Example => telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Example,
            Self::Property => telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property,
            Self::Bench => telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench,
        }
    }
}

const DEFAULT_TEST_REGISTRATION_KINDS: [telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2; 3] = [
    telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test,
    telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Example,
    telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property,
];

/// Options shared by every command.
#[derive(Debug, Args, Clone)]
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
    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR")]
    pub registry: Option<PathBuf>,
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
    /// Require Archon.lock is up to date.
    #[arg(long)]
    pub locked: bool,
    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,
    /// Specific workspace member package.
    #[arg(short = 'p', long, value_name = "SPEC")]
    pub package: Option<String>,
    /// Apply to all packages in the workspace.
    #[arg(long, conflicts_with = "package")]
    pub workspace: bool,
    /// Exclude packages from the workspace operation.
    #[arg(long, value_name = "SPEC")]
    pub exclude: Vec<String>,
    /// Number of parallel jobs, defaults to # of logical CPUs.
    #[arg(short = 'j', long, value_name = "N")]
    pub jobs: Option<usize>,
}

/// Arguments for `archon workspace`.
#[derive(Debug, Args)]
pub struct WorkspaceArgs {
    #[command(subcommand)]
    pub command: WorkspaceSubcommand,
}

/// Workspace operations.
#[derive(Debug, Subcommand)]
pub enum WorkspaceSubcommand {
    /// List all packages in the workspace.
    List(WorkspaceListArgs),
    /// Display workspace metadata and membership.
    Info(WorkspaceInfoArgs),
    /// Render the multi-root dependency graph.
    Graph(WorkspaceGraphArgs),
    /// Add a new member directory to the workspace.
    Add(WorkspaceAddArgs),
    /// Remove a member package from the workspace.
    Remove(WorkspaceRemoveArgs),
}

/// Arguments for `archon workspace list`.
#[derive(Debug, Args)]
pub struct WorkspaceListArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Emit JSON representation.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `archon workspace info`.
#[derive(Debug, Args)]
pub struct WorkspaceInfoArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Emit JSON representation.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `archon workspace graph`.
#[derive(Debug, Args)]
pub struct WorkspaceGraphArgs {
    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Emit JSON representation.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `archon workspace add`.
#[derive(Debug, Args)]
pub struct WorkspaceAddArgs {
    /// Path to the package directory to add as a workspace member.
    #[arg(value_name = "PATH")]
    pub path: PathBuf,

    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,

    /// Require Archon.lock is up to date.
    #[arg(long)]
    pub locked: bool,

    /// Emit JSON representation.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `archon workspace remove`.
#[derive(Debug, Args)]
pub struct WorkspaceRemoveArgs {
    /// Name of the package to remove from the workspace.
    #[arg(value_name = "PACKAGE")]
    pub package: String,

    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,

    /// Require Archon.lock is up to date.
    #[arg(long)]
    pub locked: bool,

    /// Emit JSON representation.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `archon system`.
#[derive(Debug, Args)]
pub struct SystemArgs {
    /// Port to bind on loopback 127.0.0.1 (0 picks an available ephemeral port).
    #[arg(long, default_value_t = 43120, value_name = "PORT")]
    pub port: u16,

    /// Path to Archon.toml.
    #[arg(long, value_name = "FILE")]
    pub manifest_path: Option<PathBuf>,

    /// Path to toolchain home (defaults to TELOS_HOME or active installation).
    #[arg(long, value_name = "DIR")]
    pub toolchain: Option<PathBuf>,

    /// Target artifact directory override.
    #[arg(long, value_name = "DIR")]
    pub target_dir: Option<PathBuf>,

    /// Path to local registry root (default: $ARCHON_REGISTRY).
    #[arg(long, value_name = "DIR")]
    pub registry: Option<PathBuf>,

    /// Require Archon.lock to be up to date.
    #[arg(long)]
    pub locked: bool,

    /// Run without accessing network.
    #[arg(long)]
    pub offline: bool,

    /// Override path to the built `apps/telos-system/dist` directory.
    #[arg(long, value_name = "DIR")]
    pub ui_dist: Option<PathBuf>,

    /// Extra allowed browser origins (e.g. dev Vite server).
    #[arg(long, value_name = "ORIGIN")]
    pub allow_origin: Vec<String>,

    /// Open the Telos System URL in the default browser after binding.
    #[arg(long)]
    pub open: bool,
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
    /// Package scaffolding failed.
    #[error(transparent)]
    Scaffold(#[from] crate::scaffold::ScaffoldError),
    /// Dependency operation failed.
    #[error(transparent)]
    DepSpec(#[from] crate::dep_spec::DepSpecError),
    /// A structured diagnostic report.
    #[error("{0:?}")]
    Custom(Box<crate::diagnostics::ArchonDiagnostic>),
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

impl ArchonError {
    pub fn custom(diag: crate::diagnostics::ArchonDiagnostic) -> Self {
        ArchonError::Custom(Box::new(diag))
    }
}

impl From<crate::diagnostics::ArchonDiagnostic> for ArchonError {
    fn from(diag: crate::diagnostics::ArchonDiagnostic) -> Self {
        ArchonError::Custom(Box::new(diag))
    }
}

impl From<crate::discovery::SelectionError> for ArchonError {
    fn from(error: crate::discovery::SelectionError) -> Self {
        ArchonError::Discovery(crate::discovery::DiscoveryError::Selection(error))
    }
}

impl From<crate::workspace::WorkspaceError> for ArchonError {
    fn from(error: crate::workspace::WorkspaceError) -> Self {
        ArchonError::Discovery(crate::discovery::DiscoveryError::Workspace(error))
    }
}

impl From<crate::resolve::ResolveError> for ArchonError {
    fn from(error: crate::resolve::ResolveError) -> Self {
        match error {
            crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
            other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
        }
    }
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
    if let Some(budget) = cli.semantic_budget.filter(|budget| *budget > 0) {
        telos_core::modules::compile::set_package_semantic_budget_override(budget);
    }
    let diagnostic_options = DiagnosticOptions {
        config: RenderConfig::from_env(cli.color, cli.plain),
        detail: cli.diagnostic_detail.into(),
        format: match cli.diagnostic_format {
            DiagnosticFormatArg::Text => telos_core::diagnostics::toolchain::DiagnosticFormat::Text,
            DiagnosticFormatArg::Json => telos_core::diagnostics::toolchain::DiagnosticFormat::Json,
        },
    };
    #[cfg(not(feature = "perf-observability"))]
    if cli.perf_report.is_some() {
        eprintln!("archon: --perf-report requires a binary built with --features perf-observability");
        return 2;
    }

    #[cfg(feature = "perf-observability")]
    if let Some(path) = cli.perf_report.as_ref() {
        let workload = command_perf_name(&command);
        let level = cli.perf_level.unwrap_or_default().into();
        let run_id = cli.perf_run_id.clone().unwrap_or_else(|| format!("archon.{workload}"));
        let metadata = telos_observability::PerfRunMetadata::new(run_id, level)
            .with_source_revision(env!("TELOS_SOURCE_REVISION"))
            .with_workload(workload);
        let recorder = telos_observability::PerfRecorder::new(metadata);
        let result = recorder.context().with_span_result(
            telos_observability::PerfPhase::ArchonCommand,
            |_| dispatch(command, &diagnostic_options),
            |_| telos_observability::PerfOutcome::OtherFailure,
        );
        let report = recorder.report();
        if let Err(error) = write_perf_report(path, &report) {
            eprintln!("archon: failed to write performance report {}: {error}", path.display());
            if result.is_ok() {
                return 74;
            }
        }
        return finish_dispatch_result(result, &diagnostic_options);
    }

    finish_dispatch_result(dispatch(command, &diagnostic_options), &diagnostic_options)
}

fn finish_dispatch_result(result: Result<u8, ArchonError>, diagnostic_options: &DiagnosticOptions) -> u8 {
    match result {
        Ok(code) => code,
        Err(error) => {
            eprint!("{}", render_archon_error(&error, diagnostic_options));
            archon_error_exit_code(&error)
        }
    }
}

#[cfg(feature = "perf-observability")]
fn write_perf_report(path: &Path, report: &telos_observability::PerfReport) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| error.to_string())?;
    std::fs::write(path, bytes).map_err(|error| error.to_string())
}

#[cfg(feature = "perf-observability")]
fn command_perf_name(command: &Command) -> &'static str {
    match command {
        Command::Check(_) => "check",
        Command::Build(_) => "build",
        Command::Run(_) => "run",
        Command::Test(_) => "test",
        Command::Bench(_) => "bench",
        Command::Doc(_) => "doc",
        Command::Workspace(_) => "workspace",
        _ => "other",
    }
}

fn render_archon_error(error: &ArchonError, options: &DiagnosticOptions) -> String {
    use telos_core::diagnostics::toolchain::{ToolchainDiagnosticContext, render_plan_execution_error};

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
        ArchonError::Build(BuildError::Cycle(cycle)) => {
            let diag = crate::diagnostics::ArchonDiagnostic::new("ARCHON-DEP-CYCLE", format!("dependency graph contains a cycle: {cycle}"));
            diag.render(
                matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json),
                &options.config,
            )
        }
        ArchonError::Build(BuildError::DependencyWithoutLibrary { package, alias }) => {
            let diag = crate::diagnostics::ArchonDiagnostic::new(
                "ARCHON-DEP-NO-LIBRARY",
                format!("dependency `{alias}` of `{package}` has no `[lib]` target to import"),
            )
            .with_help("add `[lib]` to the dependency's Archon.toml so it can be imported");
            diag.render(
                matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json),
                &options.config,
            )
        }
        ArchonError::Build(error) => render_archon_generic("toolchain.build.failed", &error.to_string(), options),
        ArchonError::Custom(diag) => diag.render(
            matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json),
            &options.config,
        ),
        ArchonError::DepSpec(error) => {
            use crate::diagnostics::ArchonDiagnostic;
            let diag = match error {
                crate::dep_spec::DepSpecError::UnsupportedGit(raw) => {
                    ArchonDiagnostic::new("ARCHON-DEP-GIT-UNSUPPORTED", format!("git dependency `{raw}` is not supported in Archon v1"))
                        .with_help("git dependencies are not supported in Archon v1; clone the repository locally and use 'archon add <path>'")
                }
                crate::dep_spec::DepSpecError::SelfDependency => ArchonDiagnostic::new("ARCHON-DEP-SELF", "package cannot depend on itself"),
                crate::dep_spec::DepSpecError::PathNotFound(path) => {
                    ArchonDiagnostic::new("ARCHON-DEP-PATH-NOT-FOUND", format!("dependency path `{}` does not exist", path.display()))
                }
                crate::dep_spec::DepSpecError::PathNotPackage(path) => ArchonDiagnostic::new(
                    "ARCHON-DEP-PATH-NOT-PACKAGE",
                    format!("dependency path `{}` is not a package directory (missing `Archon.toml`)", path.display()),
                )
                .with_help(format!("run 'archon init {}' to initialize it as a Telos package first", path.display())),
                crate::dep_spec::DepSpecError::NoLibraryTarget(path) => ArchonDiagnostic::new(
                    "ARCHON-DEP-NO-LIBRARY",
                    format!("dependency package at `{}` has no `[lib]` target to import", path.display()),
                )
                .with_help("add `[lib]` to its Archon.toml so it can be imported as a dependency"),
                other => ArchonDiagnostic::new(other.code(), other.to_string()),
            };
            diag.render(
                matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json),
                &options.config,
            )
        }
        ArchonError::Run(message) => render_archon_generic("toolchain.run.failed", message, options),
        ArchonError::Documentation(message) => render_archon_generic("toolchain.documentation.failed", message, options),
        ArchonError::CanonicalUniverse(message) => render_archon_generic("toolchain.universe.failed", message, options),
        ArchonError::Toolchain(error) => render_archon_generic("toolchain.selection.failed", &error.to_string(), options),
        ArchonError::Discovery(error) => {
            use crate::diagnostics::ArchonDiagnostic;
            let diag = match error {
                DiscoveryError::ExplicitPathMissing(path) => {
                    let mut d = ArchonDiagnostic::new("ARCHON-DISCOVERY-INVALID-MANIFEST-PATH", error.to_string());
                    if path.is_dir() && path.join(discovery::MANIFEST_NAME).is_file() {
                        d = d.with_help(format!("pass '{}/{}'", path.display(), discovery::MANIFEST_NAME));
                    }
                    d
                }
                DiscoveryError::InvalidManifestPath(_) => ArchonDiagnostic::new("ARCHON-DISCOVERY-INVALID-MANIFEST-PATH", error.to_string()),
                DiscoveryError::NotFound(_) => ArchonDiagnostic::new("ARCHON-DISCOVERY-NOT-FOUND", error.to_string())
                    .with_help("run 'archon init' to initialize a package here, or pass '--manifest-path <path>'"),
                DiscoveryError::Workspace(w) => w.to_diagnostic(),
                DiscoveryError::Selection(crate::discovery::SelectionError::UnknownMember(pkg, sugg)) => {
                    let mut d = ArchonDiagnostic::new("ARCHON-WORKSPACE-MEMBER-NOT-FOUND", format!("package `{pkg}` was not found in the workspace"));
                    if let Some(s) = sugg {
                        d = d.with_help(format!("did you mean `{s}`?"));
                    }
                    d
                }
                DiscoveryError::Selection(crate::discovery::SelectionError::PackageRequired) => {
                    ArchonDiagnostic::new("ARCHON-WORKSPACE-PACKAGE-REQUIRED", error.to_string())
                }
                DiscoveryError::Selection(crate::discovery::SelectionError::ConflictingSelection) => {
                    ArchonDiagnostic::new("ARCHON-CLI-CONFLICTING-ARGUMENTS", error.to_string())
                }
                other => ArchonDiagnostic::new(other.code(), other.to_string()),
            };
            diag.render(
                matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json),
                &options.config,
            )
        }
        ArchonError::Manifest { path, error } => render_archon_generic("toolchain.manifest.invalid", &format!("{}: {error}", path.display()), options),
        ArchonError::Target(error) => render_archon_generic("toolchain.target.invalid", &error.to_string(), options),
        ArchonError::Clean { path, error } => render_archon_generic("toolchain.clean.failed", &format!("cannot clean {}: {error}", path.display()), options),
        ArchonError::TestsFailed { .. } => render_archon_generic("toolchain.tests.failed", &error.to_string(), options),
        ArchonError::Scaffold(error) => {
            use crate::diagnostics::ArchonDiagnostic;
            use crate::scaffold::ScaffoldError;
            let diag = match error {
                ScaffoldError::PathExists(path) => {
                    ArchonDiagnostic::new("ARCHON-NEW-PATH-EXISTS", format!("target path `{}` already exists as a file", path.display()))
                        .with_help("choose a new directory path")
                }
                ScaffoldError::ProjectAlreadyExists { path, name } => ArchonDiagnostic::new(
                    "ARCHON-PROJECT-ALREADY-EXISTS",
                    format!("cannot initialize package: Archon.toml already exists at `{}`", path.display()),
                )
                .with_manifest(path)
                .with_package(name)
                .with_note("existing package was left unmodified"),
                ScaffoldError::DirNotEmpty { path } => {
                    ArchonDiagnostic::new("ARCHON-NEW-DIR-NOT-EMPTY", format!("destination `{}` is not empty", path.display()))
                        .with_help(format!("run 'archon init {}' to initialize an existing directory", path.display()))
                }
                ScaffoldError::InvalidName(name, reason) => {
                    ArchonDiagnostic::new("ARCHON-MANIFEST-INVALID-NAME", format!("`{name}` is not a valid package name: {reason}"))
                }
                ScaffoldError::InvalidNamespace(ns, reason) => {
                    ArchonDiagnostic::new("ARCHON-MANIFEST-INVALID-NAME", format!("`{ns}` is not a valid namespace identifier: {reason}"))
                }
                ScaffoldError::ReservedNamespace(ns) => {
                    ArchonDiagnostic::new("ARCHON-MANIFEST-RESERVED-NAMESPACE", format!("`{ns}` is a reserved import root"))
                        .with_note("'core', 'universe', and 'std' are reserved for toolchain packages")
                }
                ScaffoldError::Io(io_err) => ArchonDiagnostic::new("ARCHON-MANIFEST-IO", format!("I/O error during scaffolding: {io_err}")),
                ScaffoldError::InvalidManifest(msg) => ArchonDiagnostic::new("ARCHON-MANIFEST-INVALID", format!("generated manifest is invalid: {msg}")),
                ScaffoldError::GitInitFailed(msg) => ArchonDiagnostic::new("ARCHON-INIT-GIT", format!("failed to initialize git repository: {msg}")),
            };
            diag.render(
                matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json),
                &options.config,
            )
        }
    }
}

fn archon_phase(error: &telos_core::toolchain::PlanExecutionError) -> telos_core::diagnostics::toolchain::ToolchainPhase {
    use telos_core::diagnostics::toolchain::ToolchainPhase;
    use telos_core::error::PhError;
    use telos_core::incremental::BuildError;
    use telos_core::modules::canonical_artifact::TeloscArtifactError;
    use telos_core::modules::compile::ProgramCompileError;
    use telos_core::modules::package_image::PackageCompilerImageError;
    use telos_core::toolchain::PlanExecutionError;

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
            ProgramCompileError::Parse(_) | ProgramCompileError::ModuleLoad(telos_modules::ModuleLoadError::Parse { .. }) => ToolchainPhase::Parse,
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
        telos_core::diagnostics::toolchain::DiagnosticFormat::Text => {
            telos_diagnostics::format_diagnostic(Some(code), telos_diagnostics::Severity::Error, message, &[], &[], &[], &options.config)
        }
        telos_core::diagnostics::toolchain::DiagnosticFormat::Json => format!(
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
    use telos_core::diagnostics::compiler::CompilerDiagnosticClass;
    use telos_core::error::PhError;
    use telos_core::modules::canonical_artifact::TeloscArtifactError;
    use telos_core::modules::compile::ProgramCompileError;
    use telos_core::toolchain::PlanExecutionError;

    fn plan_code(error: &PlanExecutionError) -> u8 {
        let root = match error {
            PlanExecutionError::Build(error) => Some(error),
            PlanExecutionError::Incremental(telos_core::incremental::BuildError::Compilation(error)) => Some(error),
            PlanExecutionError::Incremental(telos_core::incremental::BuildError::Io(_))
            | PlanExecutionError::Incremental(telos_core::incremental::BuildError::State(_)) => return 74,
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
                | ProgramCompileError::ModuleLoad(telos_modules::ModuleLoadError::Parse { .. }) => 65,
                _ => 1,
            },
            TeloscArtifactError::PackageCompilerImage(telos_core::modules::package_image::PackageCompilerImageError::Compile(
                ProgramCompileError::Semantic(_)
                | ProgramCompileError::Parse(_)
                | ProgramCompileError::ModuleLoad(telos_modules::ModuleLoadError::Parse { .. }),
            )) => 65,
            TeloscArtifactError::PackageCompilerImage(telos_core::modules::package_image::PackageCompilerImageError::Compile(_)) => 1,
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

fn dispatch(command: Command, options: &DiagnosticOptions) -> Result<u8, ArchonError> {
    match command {
        Command::New(args) => dispatch_new(args, options).map(|()| 0),
        Command::Init(args) => dispatch_init(args, options).map(|()| 0),
        Command::Add(args) => dispatch_add(args, options).map(|()| 0),
        Command::Remove(args) => dispatch_remove(args, options).map(|()| 0),
        Command::Fetch(args) => dispatch_fetch(args, options).map(|()| 0),
        Command::Update(args) => dispatch_update(args, options).map(|()| 0),
        Command::Tree(args) => dispatch_tree(args, options).map(|()| 0),
        Command::Info(args) => dispatch_info(args, options).map(|()| 0),
        Command::Metadata(args) => dispatch_metadata(args, options).map(|()| 0),
        Command::Check(common) => act(&common, ExecutionIntent::Check),
        Command::Build(common) => act(&common, ExecutionIntent::Build),
        Command::Run(args) => act(
            &args.common,
            ExecutionIntent::Run {
                program_args: &args.program_args,
            },
        ),
        Command::Cli(args) => telos_cli::cli_tool::run(&args).map_err(|e| ArchonError::Run(e.to_string())),
        Command::Test(args) => test(&args).map(|()| 0),
        Command::Bench(args) => bench(&args).map(|()| 0),
        Command::Doc(args) => doc(&args).map(|()| 0),
        Command::Clean(args) => clean(&args).map(|()| 0),
        Command::Workspace(args) => dispatch_workspace(args, options).map(|()| 0),
        Command::System(args) => crate::system::run_system_command(args, open_browser).map(|()| 0),
        Command::InternalRunV2Entry(args) => dispatch_internal_run_v2_entry(args).map(|()| 0),
    }
}

fn dispatch_new(args: NewArgs, options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use crate::scaffold::{GitMode, PackageTemplateKind, ScaffoldMode, ScaffoldOptions};
    let template = if args.lib {
        Some(PackageTemplateKind::Lib)
    } else if args.bin {
        Some(PackageTemplateKind::Bin)
    } else {
        None
    };
    let git = if args.no_git {
        GitMode::Disable
    } else if args.git {
        GitMode::Force
    } else {
        GitMode::Auto
    };
    let scaffold_opts = ScaffoldOptions {
        path: args.path,
        mode: ScaffoldMode::New,
        template,
        name: args.name,
        namespace: args.namespace,
        git,
        quiet: args.quiet,
        verbose: args.verbose,
    };
    let report = crate::scaffold::scaffold_package(&scaffold_opts)?;
    if matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json) {
        println!(
            "{}",
            serde_json::json!({
                "schema_version": 1,
                "command": "new",
                "package": {
                    "name": report.package_name,
                    "namespace": report.namespace,
                    "version": "0.1.0",
                    "kind": report.template.to_string(),
                },
                "root": report.root_dir.display().to_string(),
                "manifest_path": report.manifest_path.display().to_string(),
                "created_files": report.created_files,
            })
        );
    } else if !args.quiet {
        println!(
            "{:>12} {} package `{}` v0.1.0 ({})",
            "Created",
            report.template,
            report.package_name,
            report.root_dir.display()
        );
        for f in &report.created_files {
            println!("{:>12} {}", "Created", f);
        }
    }
    Ok(())
}

fn dispatch_init(args: InitArgs, options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use crate::scaffold::{GitMode, PackageTemplateKind, ScaffoldMode, ScaffoldOptions};
    let template = if args.lib {
        Some(PackageTemplateKind::Lib)
    } else if args.bin {
        Some(PackageTemplateKind::Bin)
    } else {
        None
    };
    let git = if args.no_git {
        GitMode::Disable
    } else if args.git {
        GitMode::Force
    } else {
        GitMode::Auto
    };
    let scaffold_opts = ScaffoldOptions {
        path: args.path,
        mode: ScaffoldMode::Init,
        template,
        name: args.name,
        namespace: args.namespace,
        git,
        quiet: args.quiet,
        verbose: args.verbose,
    };
    let report = crate::scaffold::scaffold_package(&scaffold_opts)?;
    if matches!(options.format, telos_core::diagnostics::toolchain::DiagnosticFormat::Json) {
        println!(
            "{}",
            serde_json::json!({
                "schema_version": 1,
                "command": "init",
                "package": {
                    "name": report.package_name,
                    "namespace": report.namespace,
                    "version": "0.1.0",
                    "kind": report.template.to_string(),
                },
                "root": report.root_dir.display().to_string(),
                "manifest_path": report.manifest_path.display().to_string(),
                "created_files": report.created_files,
            })
        );
    } else if !args.quiet {
        println!(
            "{:>12} {} package `{}` v0.1.0 ({})",
            "Initialized",
            report.template,
            report.package_name,
            report.root_dir.display()
        );
        for f in &report.created_files {
            println!("{:>12} {}", "Created", f);
        }
    }
    Ok(())
}

use crate::project_session::{ProjectContext as Session, build_registry_manager};

fn dispatch_add_workspace(workspace: &crate::workspace::Workspace, context: &crate::discovery::InvocationContext, args: AddArgs) -> Result<(), ArchonError> {
    use crate::dep_spec::{DependencyRequest, DependencySourceRequest, normalize_relative_dep_path};
    use telos_modules::ManifestDocument;

    let selected = crate::discovery::resolve_selection(context, args.package.as_deref(), false, &[], true)?;
    let member_id = selected[0];
    let member = &workspace.members[member_id.0 as usize];
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;

    let orig_bytes = std::fs::read(&member.manifest_path).map_err(|e| ArchonError::Manifest {
        path: member.manifest_path.clone(),
        error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
    })?;
    let orig_manifest_str = std::str::from_utf8(&orig_bytes).map_err(|e| ArchonError::Run(e.to_string()))?;
    let mut doc = ManifestDocument::parse(orig_manifest_str).map_err(|e| ArchonError::Manifest {
        path: member.manifest_path.clone(),
        error: e,
    })?;

    let reg_manager = build_registry_manager(args.registry.as_deref())?;

    let mut requests = Vec::new();
    if let Some(path) = &args.path {
        let spec_name = args.specs.first().map(|s| s.as_str());
        let req = DependencyRequest::parse(spec_name, Some(path), args.rename.as_deref(), args.dev)?;
        requests.push(req);
    } else {
        if args.specs.is_empty() {
            return Err(ArchonError::Run("expected at least one dependency specification to add".into()));
        }
        for spec in &args.specs {
            let req = DependencyRequest::parse(Some(spec), None, args.rename.as_deref(), args.dev)?;
            requests.push(req);
        }
    }

    let mut added_reports = Vec::new();
    for req in requests {
        match req.source {
            DependencySourceRequest::UnsupportedGit { raw } => {
                return Err(crate::dep_spec::DepSpecError::UnsupportedGit(raw).into());
            }
            DependencySourceRequest::Path { raw_path } => {
                let resolved_path = if raw_path.is_relative() {
                    current_dir.join(&raw_path)
                } else {
                    raw_path.clone()
                };

                if !resolved_path.exists() {
                    return Err(crate::dep_spec::DepSpecError::PathNotFound(resolved_path).into());
                }
                let target_manifest_path = resolved_path.join(crate::discovery::MANIFEST_NAME);
                if !target_manifest_path.is_file() {
                    return Err(crate::dep_spec::DepSpecError::PathNotPackage(resolved_path).into());
                }

                let target_canon = resolved_path
                    .canonicalize()
                    .map_err(|_| crate::dep_spec::DepSpecError::PathNotFound(resolved_path.clone()))?;
                let root_canon = member.canonical_root.clone();
                if target_canon == root_canon {
                    return Err(crate::dep_spec::DepSpecError::SelfDependency.into());
                }

                let target_manifest = telos_modules::manifest::Manifest::load_file(&target_manifest_path).map_err(|e| ArchonError::Manifest {
                    path: target_manifest_path.clone(),
                    error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
                })?;
                if target_manifest.lib.is_none() {
                    return Err(crate::dep_spec::DepSpecError::NoLibraryTarget(resolved_path).into());
                }

                let alias_key = match req.alias_override {
                    Some(key) => key.spelling.to_string(),
                    None => target_manifest.package.name.spelling().to_string(),
                };

                let rel_path = normalize_relative_dep_path(&member.canonical_root, &resolved_path)?;
                let formatted_value = format!("{{ path = \"{rel_path}\" }}");
                let outcome = doc
                    .upsert_dependency(req.section.table_name(), &alias_key, &formatted_value)
                    .map_err(|e| ArchonError::Manifest {
                        path: member.manifest_path.clone(),
                        error: e,
                    })?;
                added_reports.push((alias_key, target_manifest.package.version.to_string(), rel_path, req.section, outcome));
            }
            DependencySourceRequest::Registry { package, requirement } => {
                let is_renamed = req.alias_override.is_some();
                let alias_key = match req.alias_override {
                    Some(key) => key.spelling.to_string(),
                    None => package.spelling().to_string(),
                };
                let (resolved_ver_str, req_str) = if !reg_manager.is_empty() {
                    let reg = reg_manager.default_registry().ok_or_else(|| {
                        ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(
                            "ARCHON-REGISTRY-UNAVAILABLE",
                            "default registry is not configured",
                        ))
                    })?;
                    let pkg_name = crate::registry::PackageName::new(package.as_str());
                    let releases = reg.query_releases(&pkg_name).map_err(|e| match e {
                        crate::registry::RegistryError::PackageNotFound(pkg, reg_id) => {
                            let all_pkgs = reg.all_package_names().unwrap_or_default();
                            let all_str: Vec<&str> = all_pkgs.iter().map(|p| p.as_str()).collect();
                            let hint = crate::diagnostics::suggest_closest_name(&pkg, all_str);
                            let mut diag = crate::diagnostics::ArchonDiagnostic::new(
                                "ARCHON-DEP-NOT-FOUND",
                                format!("package `{pkg}` was not found in registry `{reg_id}`"),
                            )
                            .with_package(doc.manifest().package.name.spelling())
                            .with_manifest(&member.manifest_path);
                            if current_dir.join(&pkg).join(crate::discovery::MANIFEST_NAME).is_file() {
                                diag = diag.with_help(format!(
                                    "a local package exists at './{pkg}'; run 'archon add ./{pkg}' to add it as a path dependency"
                                ));
                            } else if let Some(h) = hint {
                                diag = diag.with_help(format!("did you mean `{h}`?"));
                            }
                            ArchonError::custom(diag)
                        }
                        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
                    })?;
                    let matched = if let Some(req) = &requirement {
                        releases
                            .iter()
                            .filter(|r| !r.yanked && req.matches(&r.coordinate.version))
                            .max_by_key(|r| &r.coordinate.version)
                    } else {
                        releases.iter().filter(|r| !r.yanked).max_by_key(|r| &r.coordinate.version)
                    };
                    let chosen = matched.ok_or_else(|| {
                        ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(
                            "ARCHON-DEP-VERSION-NOT-FOUND",
                            format!(
                                "no version matching `{}` found for package `{}`",
                                requirement.as_ref().map(|r| r.to_string()).unwrap_or_default(),
                                package
                            ),
                        ))
                    })?;
                    let r_str = match &requirement {
                        Some(r) => r.to_string(),
                        None => format!("^{}", chosen.coordinate.version),
                    };
                    (chosen.coordinate.version.to_string(), r_str)
                } else {
                    let pkg_str = package.spelling();
                    if requirement.is_none() {
                        let mut diag = crate::diagnostics::ArchonDiagnostic::new(
                            "ARCHON-REGISTRY-UNAVAILABLE",
                            format!("cannot select a version requirement for `{pkg_str}` because no registry is configured"),
                        )
                        .with_package(doc.manifest().package.name.spelling())
                        .with_manifest(&member.manifest_path);
                        if current_dir.join(pkg_str).join(crate::discovery::MANIFEST_NAME).is_file() {
                            diag = diag.with_help(format!(
                                "a local package exists at './{pkg_str}'; run 'archon add ./{pkg_str}' to add it as a path dependency"
                            ));
                        }
                        return Err(ArchonError::custom(diag));
                    }
                    let r_str = requirement.as_ref().map(|r| r.to_string()).unwrap_or_else(|| "^1.0.0".to_string());
                    (r_str.clone(), r_str)
                };

                let formatted_value = if is_renamed {
                    format!("{{ package = \"{}\", version = \"{req_str}\" }}", package.spelling())
                } else {
                    format!("\"{req_str}\"")
                };
                let outcome = doc
                    .upsert_dependency(req.section.table_name(), &alias_key, &formatted_value)
                    .map_err(|e| ArchonError::Manifest {
                        path: member.manifest_path.clone(),
                        error: e,
                    })?;
                added_reports.push((alias_key, resolved_ver_str, req_str, req.section, outcome));
            }
        }
    }

    let mut updated_workspace = workspace.clone();
    let updated_manifest = telos_modules::manifest::Manifest::parse(doc.source()).map_err(|e| ArchonError::Manifest {
        path: member.manifest_path.clone(),
        error: e,
    })?;
    updated_workspace.members[member_id.0 as usize].manifest = updated_manifest;

    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir)
        .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;
    let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
    let policy = crate::resolve::ResolvePolicy {
        locked: false,
        offline: args.offline,
        unlock: std::collections::BTreeSet::new(),
    };
    let root_manifest_ref = &updated_workspace.members[0].manifest;
    let resolve_req = crate::resolve::ResolveRequest {
        root_dir: &workspace.root_dir,
        manifest_path: &workspace.manifest_path,
        root_manifest: root_manifest_ref,
        workspace: Some(&updated_workspace),
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
        crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
    })?;

    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
    tx.replace_file(member.manifest_path.clone(), doc.source().as_bytes().to_vec());
    let lock_str = res.lockfile.as_ref().map(|l| l.render());
    let lock_commit = match &lock_str {
        Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
        None => crate::tx::LockfileCommit::Unchanged,
    };
    tx.apply_lockfile_commit(workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME), lock_commit);
    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;

    if !args.quiet {
        for (alias, ver, path_or_req, section, outcome) in added_reports {
            match outcome {
                telos_modules::MutationOutcome::Added { .. } | telos_modules::MutationOutcome::Updated { .. } => {
                    println!("{:>12} {} v{} ({}) to {}", "Adding", alias, ver, path_or_req, section.table_name());
                    println!("{:>12} Archon.toml", "Updated");
                    println!("{:>12} Archon.lock", "Updated");
                }
                telos_modules::MutationOutcome::Unchanged { .. } => {
                    println!("{:>12} {} is already declared in [{}]", "Note", alias, section.table_name());
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn dispatch_add(args: AddArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use crate::dep_spec::{DependencyRequest, DependencySourceRequest, normalize_relative_dep_path};
    use crate::discovery::locate_project;
    use telos_modules::ManifestDocument;

    if args.rename.is_some() && (args.specs.len() > 1 || (args.specs.is_empty() && args.path.is_none())) {
        return Err(ArchonError::Run("--rename requires exactly one dependency request".into()));
    }
    if args.path.is_some() && args.specs.len() > 1 {
        return Err(ArchonError::Run("--path accepts zero or one positional alias, not multiple specs".into()));
    }

    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    if let crate::discovery::InvocationContext::Workspace { ref workspace, .. } = context {
        return dispatch_add_workspace(workspace, &context, args);
    }

    let project = locate_project(args.manifest_path.as_deref(), &current_dir)?;
    let mutation = crate::tx::ProjectMutation::begin(&project.root_dir, &project.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
    let orig_manifest_str = std::str::from_utf8(&mutation.original().manifest_bytes).map_err(|e| ArchonError::Run(e.to_string()))?;
    let mut doc = ManifestDocument::parse(orig_manifest_str).map_err(|e| ArchonError::Manifest {
        path: project.manifest_path.clone(),
        error: e,
    })?;

    let reg_manager = build_registry_manager(args.registry.as_deref())?;

    let mut requests = Vec::new();
    if let Some(path) = &args.path {
        let spec_name = args.specs.first().map(|s| s.as_str());
        let req = DependencyRequest::parse(spec_name, Some(path), args.rename.as_deref(), args.dev)?;
        requests.push(req);
    } else {
        if args.specs.is_empty() {
            return Err(ArchonError::Run("expected at least one dependency specification to add".into()));
        }
        for spec in &args.specs {
            let req = DependencyRequest::parse(Some(spec), None, args.rename.as_deref(), args.dev)?;
            requests.push(req);
        }
    }

    let mut added_reports = Vec::new();

    for req in requests {
        match req.source {
            DependencySourceRequest::UnsupportedGit { raw } => {
                return Err(crate::dep_spec::DepSpecError::UnsupportedGit(raw).into());
            }
            DependencySourceRequest::Path { raw_path } => {
                let resolved_path = if raw_path.is_relative() {
                    project.invoked_dir.join(&raw_path)
                } else {
                    raw_path.clone()
                };

                if !resolved_path.exists() {
                    return Err(crate::dep_spec::DepSpecError::PathNotFound(resolved_path).into());
                }
                let target_manifest_path = resolved_path.join(crate::discovery::MANIFEST_NAME);
                if !target_manifest_path.is_file() {
                    return Err(crate::dep_spec::DepSpecError::PathNotPackage(resolved_path).into());
                }

                let target_canon = resolved_path
                    .canonicalize()
                    .map_err(|_| crate::dep_spec::DepSpecError::PathNotFound(resolved_path.clone()))?;
                let root_canon = project
                    .root_dir
                    .canonicalize()
                    .map_err(|_| crate::dep_spec::DepSpecError::PathNotFound(project.root_dir.clone()))?;
                if target_canon == root_canon {
                    return Err(crate::dep_spec::DepSpecError::SelfDependency.into());
                }

                let target_manifest = telos_modules::manifest::Manifest::load_file(&target_manifest_path).map_err(|e| ArchonError::Manifest {
                    path: target_manifest_path.clone(),
                    error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
                })?;
                if target_manifest.lib.is_none() {
                    return Err(crate::dep_spec::DepSpecError::NoLibraryTarget(resolved_path).into());
                }

                let alias_key = match req.alias_override {
                    Some(key) => key.spelling.to_string(),
                    None => target_manifest.package.name.spelling().to_string(),
                };

                let rel_path = normalize_relative_dep_path(&project.root_dir, &resolved_path)?;
                let formatted_value = format!("{{ path = \"{rel_path}\" }}");
                let outcome = doc
                    .upsert_dependency(req.section.table_name(), &alias_key, &formatted_value)
                    .map_err(|e| ArchonError::Manifest {
                        path: project.manifest_path.clone(),
                        error: e,
                    })?;

                added_reports.push((alias_key, target_manifest.package.version.to_string(), rel_path, req.section, outcome));
            }
            DependencySourceRequest::Registry { package, requirement } => {
                let is_renamed = req.alias_override.is_some();
                let alias_key = match req.alias_override {
                    Some(key) => key.spelling.to_string(),
                    None => package.spelling().to_string(),
                };

                let (resolved_ver_str, req_str) = if !reg_manager.is_empty() {
                    let reg = reg_manager.default_registry().ok_or_else(|| {
                        ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(
                            "ARCHON-REGISTRY-UNAVAILABLE",
                            "default registry is not configured",
                        ))
                    })?;
                    let pkg_name = crate::registry::PackageName::new(package.as_str());
                    let releases = reg.query_releases(&pkg_name).map_err(|e| match e {
                        crate::registry::RegistryError::PackageNotFound(pkg, reg_id) => {
                            let all_pkgs = reg.all_package_names().unwrap_or_default();
                            let all_str: Vec<&str> = all_pkgs.iter().map(|p| p.as_str()).collect();
                            let hint = crate::diagnostics::suggest_closest_name(&pkg, all_str);
                            let mut diag = crate::diagnostics::ArchonDiagnostic::new(
                                "ARCHON-DEP-NOT-FOUND",
                                format!("package `{pkg}` was not found in registry `{reg_id}`"),
                            )
                            .with_package(doc.manifest().package.name.spelling())
                            .with_manifest(&project.manifest_path);
                            if project.invoked_dir.join(&pkg).join(crate::discovery::MANIFEST_NAME).is_file() {
                                diag = diag.with_help(format!(
                                    "a local package exists at './{pkg}'; run 'archon add ./{pkg}' to add it as a path dependency"
                                ));
                            } else if let Some(h) = hint {
                                diag = diag.with_help(format!("did you mean `{h}`?"));
                            }
                            ArchonError::custom(diag)
                        }
                        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
                    })?;
                    let matched = if let Some(req) = &requirement {
                        releases
                            .iter()
                            .filter(|r| !r.yanked && req.matches(&r.coordinate.version))
                            .max_by_key(|r| &r.coordinate.version)
                    } else {
                        releases.iter().filter(|r| !r.yanked).max_by_key(|r| &r.coordinate.version)
                    };
                    let chosen = matched.ok_or_else(|| {
                        ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(
                            "ARCHON-DEP-VERSION-NOT-FOUND",
                            format!(
                                "no version matching `{}` found for package `{}`",
                                requirement.as_ref().map(|r| r.to_string()).unwrap_or_default(),
                                package
                            ),
                        ))
                    })?;
                    let r_str = match &requirement {
                        Some(r) => r.to_string(),
                        None => format!("^{}", chosen.coordinate.version),
                    };
                    (chosen.coordinate.version.to_string(), r_str)
                } else {
                    let pkg_str = package.spelling();
                    if requirement.is_none() {
                        let mut diag = crate::diagnostics::ArchonDiagnostic::new(
                            "ARCHON-REGISTRY-UNAVAILABLE",
                            format!("cannot select a version requirement for `{pkg_str}` because no registry is configured"),
                        )
                        .with_package(doc.manifest().package.name.spelling())
                        .with_manifest(&project.manifest_path);
                        if project.invoked_dir.join(pkg_str).join(crate::discovery::MANIFEST_NAME).is_file() {
                            diag = diag.with_help(format!(
                                "a local package exists at './{pkg_str}'; run 'archon add ./{pkg_str}' to add it as a path dependency"
                            ));
                        }
                        return Err(ArchonError::custom(diag));
                    }
                    let r_str = requirement.as_ref().map(|r| r.to_string()).unwrap_or_else(|| "^1.0.0".to_string());
                    (r_str.clone(), r_str)
                };

                let formatted_value = if is_renamed {
                    format!("{{ package = \"{}\", version = \"{req_str}\" }}", package.spelling())
                } else {
                    format!("\"{req_str}\"")
                };
                let outcome = doc
                    .upsert_dependency(req.section.table_name(), &alias_key, &formatted_value)
                    .map_err(|e| ArchonError::Manifest {
                        path: project.manifest_path.clone(),
                        error: e,
                    })?;
                added_reports.push((alias_key, resolved_ver_str, req_str, req.section, outcome));
            }
        }
    }

    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir)
        .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;
    let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));
    let policy = crate::resolve::ResolvePolicy {
        locked: false,
        offline: args.offline,
        unlock: std::collections::BTreeSet::new(),
    };
    let resolve_req = crate::resolve::ResolveRequest {
        root_dir: &project.root_dir,
        manifest_path: &project.manifest_path,
        root_manifest: doc.manifest(),
        workspace: None,
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
        crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
    })?;

    let doc_source = doc.source().as_bytes();
    let manifest_commit = crate::tx::ManifestCommit::Modified(doc_source);
    let lock_str = res.lockfile.as_ref().map(|l| l.render());
    let lock_commit = match &lock_str {
        Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
        None => {
            if existing_lock.is_some() {
                crate::tx::LockfileCommit::Remove
            } else {
                crate::tx::LockfileCommit::Unchanged
            }
        }
    };
    mutation.commit(manifest_commit, lock_commit).map_err(|e| ArchonError::Run(e.to_string()))?;

    let all_nodes: Vec<crate::graph::NodeId> = (0..res.graph.nodes.len()).map(|i| crate::graph::NodeId(i as u32)).collect();
    let _ = crate::realize::realize_nodes(&res.graph.resolved, &all_nodes, &reg_manager, &cache, args.offline)?;

    if !args.quiet {
        for (alias, ver, path_or_req, section, outcome) in added_reports {
            match outcome {
                telos_modules::MutationOutcome::Added { .. } | telos_modules::MutationOutcome::Updated { .. } => {
                    println!("{:>12} {} v{} ({}) to {}", "Adding", alias, ver, path_or_req, section.table_name());
                    println!("{:>12} Archon.toml", "Updated");
                    println!("{:>12} Archon.lock", "Updated");
                }
                telos_modules::MutationOutcome::Unchanged { .. } => {
                    println!("{:>12} {} is already declared in [{}]", "Note", alias, section.table_name());
                }
                _ => {}
            }
        }
    }

    Ok(())
}

fn dispatch_remove_workspace(
    workspace: &crate::workspace::Workspace,
    context: &crate::discovery::InvocationContext,
    args: RemoveArgs,
) -> Result<(), ArchonError> {
    use crate::diagnostics::{ArchonDiagnostic, suggest_closest_name};
    use telos_modules::ManifestDocument;
    use telos_modules::identity::ModuleComponent;

    let selected = crate::discovery::resolve_selection(context, args.package.as_deref(), false, &[], true)?;
    let member_id = selected[0];
    let member = &workspace.members[member_id.0 as usize];

    let orig_bytes = std::fs::read(&member.manifest_path).map_err(|e| ArchonError::Manifest {
        path: member.manifest_path.clone(),
        error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
    })?;
    let orig_manifest_str = std::str::from_utf8(&orig_bytes).map_err(|e| ArchonError::Run(e.to_string()))?;
    let mut doc = ManifestDocument::parse(orig_manifest_str).map_err(|e| ArchonError::Manifest {
        path: member.manifest_path.clone(),
        error: e,
    })?;

    let mut removed_entries = Vec::new();
    for dep in &args.dependencies {
        let component = ModuleComponent::from_physical(dep).map_err(|e| ArchonError::Manifest {
            path: member.manifest_path.clone(),
            error: telos_modules::manifest::ManifestError::Syntax(format!("`{dep}` is not a valid dependency name: {e}")),
        })?;

        let in_prod = doc.manifest().dependencies.contains_key(&component);
        let in_dev = doc.manifest().dev_dependencies.contains_key(&component);

        if args.dev {
            if !in_dev {
                if in_prod {
                    return Err(ArchonError::custom(
                        ArchonDiagnostic::new(
                            "ARCHON-DEP-NOT-DECLARED",
                            format!("dependency `{dep}` is declared in [dependencies], not [dev-dependencies]"),
                        )
                        .with_package(doc.manifest().package.name.spelling())
                        .with_manifest(&member.manifest_path)
                        .with_help(format!("run 'archon remove {dep}' without '--dev'")),
                    ));
                }
                let all_names: Vec<&str> = doc.manifest().dev_dependency_entries().iter().map(|e| e.raw_key.as_ref()).collect();
                let hint = suggest_closest_name(dep, all_names);
                let mut diag = ArchonDiagnostic::new(
                    "ARCHON-DEP-NOT-DECLARED",
                    format!("dependency `{dep}` is not declared in [dev-dependencies] in `{}`", doc.manifest().package.name),
                )
                .with_package(doc.manifest().package.name.spelling())
                .with_manifest(&member.manifest_path);
                if let Some(h) = hint {
                    diag = diag.with_help(format!("did you mean `{h}`?"));
                }
                return Err(ArchonError::custom(diag));
            }
            let raw_key = doc
                .manifest()
                .dev_dependency_entries()
                .iter()
                .find(|e| e.binding == component)
                .map(|e| e.raw_key.to_string())
                .unwrap_or_else(|| dep.clone());

            doc.remove_dependency("dev-dependencies", &raw_key).map_err(|e| ArchonError::Manifest {
                path: member.manifest_path.clone(),
                error: e,
            })?;
            removed_entries.push((raw_key, "dev-dependencies"));
        } else if in_prod {
            let raw_key = doc
                .manifest()
                .dependency_entries()
                .iter()
                .find(|e| e.binding == component)
                .map(|e| e.raw_key.to_string())
                .unwrap_or_else(|| dep.clone());

            doc.remove_dependency("dependencies", &raw_key).map_err(|e| ArchonError::Manifest {
                path: member.manifest_path.clone(),
                error: e,
            })?;
            removed_entries.push((raw_key, "dependencies"));
        } else {
            if in_dev {
                return Err(ArchonError::custom(
                    ArchonDiagnostic::new(
                        "ARCHON-DEP-NOT-DECLARED",
                        format!("dependency `{dep}` is declared in [dev-dependencies], not [dependencies]"),
                    )
                    .with_package(doc.manifest().package.name.spelling())
                    .with_manifest(&member.manifest_path)
                    .with_help(format!("run 'archon remove {dep} --dev' to remove it from development dependencies")),
                ));
            }

            let all_names: Vec<&str> = doc
                .manifest()
                .dependency_entries()
                .iter()
                .chain(doc.manifest().dev_dependency_entries().iter())
                .map(|e| e.raw_key.as_ref())
                .collect();
            let hint = suggest_closest_name(dep, all_names);
            let mut diag = ArchonDiagnostic::new(
                "ARCHON-DEP-NOT-DECLARED",
                format!("dependency `{dep}` is not declared in `{}`", doc.manifest().package.name),
            )
            .with_package(doc.manifest().package.name.spelling())
            .with_manifest(&member.manifest_path);
            if let Some(h) = hint {
                diag = diag.with_help(format!("did you mean `{h}`?"));
            }
            return Err(ArchonError::custom(diag));
        }
    }

    let mut updated_workspace = workspace.clone();
    let updated_manifest = telos_modules::manifest::Manifest::parse(doc.source()).map_err(|e| ArchonError::Manifest {
        path: member.manifest_path.clone(),
        error: e,
    })?;
    updated_workspace.members[member_id.0 as usize].manifest = updated_manifest;

    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir)
        .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;
    let reg_manager = build_registry_manager(None)?;
    let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
    let policy = crate::resolve::ResolvePolicy {
        locked: false,
        offline: false,
        unlock: std::collections::BTreeSet::new(),
    };
    let root_manifest_ref = &updated_workspace.members[0].manifest;
    let resolve_req = crate::resolve::ResolveRequest {
        root_dir: &workspace.root_dir,
        manifest_path: &workspace.manifest_path,
        root_manifest: root_manifest_ref,
        workspace: Some(&updated_workspace),
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
        crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
    })?;

    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
    tx.replace_file(member.manifest_path.clone(), doc.source().as_bytes().to_vec());
    let lock_str = res.lockfile.as_ref().map(|l| l.render());
    let lock_commit = match &lock_str {
        Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
        None => crate::tx::LockfileCommit::Unchanged,
    };
    tx.apply_lockfile_commit(workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME), lock_commit);
    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;

    if !args.quiet {
        for (dep, sec) in removed_entries {
            println!("{:>12} {} from {}", "Removing", dep, sec);
            println!("{:>12} Archon.toml", "Updated");
            println!("{:>12} Archon.lock", "Updated");
        }
    }
    Ok(())
}

fn dispatch_remove(args: RemoveArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use crate::diagnostics::{ArchonDiagnostic, suggest_closest_name};
    use crate::discovery::locate_project;
    use telos_modules::ManifestDocument;
    use telos_modules::identity::ModuleComponent;

    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    if let crate::discovery::InvocationContext::Workspace { ref workspace, .. } = context {
        return dispatch_remove_workspace(workspace, &context, args);
    }

    let project = locate_project(args.manifest_path.as_deref(), &current_dir)?;
    let mutation = crate::tx::ProjectMutation::begin(&project.root_dir, &project.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
    let orig_manifest_str = std::str::from_utf8(&mutation.original().manifest_bytes).map_err(|e| ArchonError::Run(e.to_string()))?;
    let mut doc = ManifestDocument::parse(orig_manifest_str).map_err(|e| ArchonError::Manifest {
        path: project.manifest_path.clone(),
        error: e,
    })?;

    let mut removed_entries = Vec::new();

    for dep in &args.dependencies {
        let component = ModuleComponent::from_physical(dep).map_err(|e| ArchonError::Manifest {
            path: project.manifest_path.clone(),
            error: telos_modules::manifest::ManifestError::Syntax(format!("`{dep}` is not a valid dependency name: {e}")),
        })?;

        let in_prod = doc.manifest().dependencies.contains_key(&component);
        let in_dev = doc.manifest().dev_dependencies.contains_key(&component);

        if args.dev {
            if !in_dev {
                if in_prod {
                    return Err(ArchonError::custom(
                        ArchonDiagnostic::new(
                            "ARCHON-DEP-NOT-DECLARED",
                            format!("dependency `{dep}` is declared in [dependencies], not [dev-dependencies]"),
                        )
                        .with_package(doc.manifest().package.name.spelling())
                        .with_manifest(&project.manifest_path)
                        .with_help(format!("run 'archon remove {dep}' without '--dev'")),
                    ));
                }
                let all_names: Vec<&str> = doc.manifest().dev_dependency_entries().iter().map(|e| e.raw_key.as_ref()).collect();
                let hint = suggest_closest_name(dep, all_names);
                let mut diag = ArchonDiagnostic::new(
                    "ARCHON-DEP-NOT-DECLARED",
                    format!("dependency `{dep}` is not declared in [dev-dependencies] in `{}`", doc.manifest().package.name),
                )
                .with_package(doc.manifest().package.name.spelling())
                .with_manifest(&project.manifest_path);
                if let Some(h) = hint {
                    diag = diag.with_help(format!("did you mean `{h}`?"));
                }
                return Err(ArchonError::custom(diag));
            }
            let raw_key = doc
                .manifest()
                .dev_dependency_entries()
                .iter()
                .find(|e| e.binding == component)
                .map(|e| e.raw_key.to_string())
                .unwrap_or_else(|| dep.clone());
            doc.remove_dependency("dev-dependencies", &raw_key).map_err(|e| ArchonError::Manifest {
                path: project.manifest_path.clone(),
                error: e,
            })?;
            removed_entries.push((dep.clone(), "dev-dependencies"));
        } else {
            if in_prod {
                let raw_key = doc
                    .manifest()
                    .dependency_entries()
                    .iter()
                    .find(|e| e.binding == component)
                    .map(|e| e.raw_key.to_string())
                    .unwrap_or_else(|| dep.clone());
                doc.remove_dependency("dependencies", &raw_key).map_err(|e| ArchonError::Manifest {
                    path: project.manifest_path.clone(),
                    error: e,
                })?;
                removed_entries.push((dep.clone(), "dependencies"));
            } else if in_dev {
                let raw_key = doc
                    .manifest()
                    .dev_dependency_entries()
                    .iter()
                    .find(|e| e.binding == component)
                    .map(|e| e.raw_key.to_string())
                    .unwrap_or_else(|| dep.clone());
                doc.remove_dependency("dev-dependencies", &raw_key).map_err(|e| ArchonError::Manifest {
                    path: project.manifest_path.clone(),
                    error: e,
                })?;
                removed_entries.push((dep.clone(), "dev-dependencies (from dev-dependencies)"));
            } else {
                let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir).ok().flatten();
                let reg_manager = build_registry_manager(None)?;
                let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));
                let policy = crate::resolve::ResolvePolicy {
                    locked: false,
                    offline: false,
                    unlock: std::collections::BTreeSet::new(),
                };
                let req = crate::resolve::ResolveRequest {
                    root_dir: &project.root_dir,
                    manifest_path: &project.manifest_path,
                    root_manifest: doc.manifest(),
                    workspace: None,
                    existing_lock: existing_lock.as_ref(),
                    policy: &policy,
                    registries: &reg_manager,
                    cache: &cache,
                };
                if let Ok(res) = crate::resolve::resolve_project_graph(&req) {
                    let is_transitive = res
                        .graph
                        .nodes
                        .iter()
                        .any(|node| node.manifest.package.name.identity() == &component && node.root_dir != project.root_dir);
                    if is_transitive {
                        return Err(ArchonError::custom(
                            ArchonDiagnostic::new(
                                "ARCHON-DEP-NOT-DIRECT",
                                format!(
                                    "`{dep}` is a transitive dependency, not a direct dependency of `{}`",
                                    doc.manifest().package.name
                                ),
                            )
                            .with_package(doc.manifest().package.name.spelling())
                            .with_manifest(&project.manifest_path)
                            .with_note(format!("`{dep}` is required transitively by a dependency, not declared in Archon.toml")),
                        ));
                    }
                }

                let all_names: Vec<&str> = doc
                    .manifest()
                    .dependency_entries()
                    .iter()
                    .chain(doc.manifest().dev_dependency_entries().iter())
                    .map(|e| e.raw_key.as_ref())
                    .collect();
                let hint = suggest_closest_name(dep, all_names);
                let mut diag = ArchonDiagnostic::new(
                    "ARCHON-DEP-NOT-DECLARED",
                    format!("dependency `{dep}` is not declared in `{}`", doc.manifest().package.name),
                )
                .with_package(doc.manifest().package.name.spelling())
                .with_manifest(&project.manifest_path);
                if let Some(h) = hint {
                    diag = diag.with_help(format!("did you mean `{h}`?"));
                }
                return Err(ArchonError::custom(diag));
            }
        }
    }

    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir)
        .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;
    let reg_manager = build_registry_manager(None)?;
    let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));
    let policy = crate::resolve::ResolvePolicy {
        locked: false,
        offline: false,
        unlock: std::collections::BTreeSet::new(),
    };
    let resolve_req = crate::resolve::ResolveRequest {
        root_dir: &project.root_dir,
        manifest_path: &project.manifest_path,
        root_manifest: doc.manifest(),
        workspace: None,
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
        crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
    })?;

    let doc_source = doc.source().as_bytes();
    let manifest_commit = crate::tx::ManifestCommit::Modified(doc_source);
    let lock_str = res.lockfile.as_ref().map(|l| l.render());
    let lock_commit = match &lock_str {
        Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
        None => {
            if existing_lock.is_some() {
                crate::tx::LockfileCommit::Remove
            } else {
                crate::tx::LockfileCommit::Unchanged
            }
        }
    };
    mutation.commit(manifest_commit, lock_commit).map_err(|e| ArchonError::Run(e.to_string()))?;

    if !args.quiet {
        for (dep, sec) in removed_entries {
            println!("{:>12} {} from {}", "Removing", dep, sec);
            println!("{:>12} Archon.toml", "Updated");
            println!("{:>12} Archon.lock", "Updated");
        }
    }

    Ok(())
}

fn dispatch_fetch(args: FetchArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;

    match context {
        crate::discovery::InvocationContext::Standalone(ref project) => {
            let reg_manager = build_registry_manager(args.registry.as_deref())?;
            let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));

            let root_manifest = telos_modules::manifest::Manifest::load_file(&project.manifest_path).map_err(|e| ArchonError::Manifest {
                path: project.manifest_path.clone(),
                error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
            })?;
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir)
                .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;

            let policy = crate::resolve::ResolvePolicy {
                locked: args.locked,
                offline: args.offline,
                unlock: std::collections::BTreeSet::new(),
            };
            let resolve_req = crate::resolve::ResolveRequest {
                root_dir: &project.root_dir,
                manifest_path: &project.manifest_path,
                root_manifest: &root_manifest,
                workspace: None,
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;

            if !args.locked && res.changes.lockfile_changed {
                if let Some(candidate_lock) = &res.lockfile {
                    let mutation = crate::tx::ProjectMutation::begin(&project.root_dir, &project.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
                    let s = candidate_lock.render();
                    mutation
                        .commit(crate::tx::ManifestCommit::Unchanged, crate::tx::LockfileCommit::Modified(s.as_bytes()))
                        .map_err(|e| ArchonError::Run(e.to_string()))?;
                }
            }

            let all_nodes: Vec<crate::graph::NodeId> = (0..res.graph.nodes.len()).map(|i| crate::graph::NodeId(i as u32)).collect();
            let _ = crate::realize::realize_nodes(&res.graph.resolved, &all_nodes, &reg_manager, &cache, args.offline)?;

            if !args.quiet {
                let count = res.graph.nodes.len().saturating_sub(1);
                println!("{:>12} {} package(s)", "Fetched", count);
            }
            Ok(())
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let selected_member_ids = crate::discovery::resolve_selection(&context, args.package.as_deref(), args.workspace, &args.exclude, false)?;
            let reg_manager = build_registry_manager(args.registry.as_deref())?;
            let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir)
                .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;

            let policy = crate::resolve::ResolvePolicy {
                locked: args.locked,
                offline: args.offline,
                unlock: std::collections::BTreeSet::new(),
            };
            let root_manifest_ref = &workspace.members[0].manifest;
            let resolve_req = crate::resolve::ResolveRequest {
                root_dir: &workspace.root_dir,
                manifest_path: &workspace.manifest_path,
                root_manifest: root_manifest_ref,
                workspace: Some(workspace),
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;

            if !args.locked && res.changes.lockfile_changed {
                if let Some(candidate_lock) = &res.lockfile {
                    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
                    let s = candidate_lock.render();
                    tx.apply_lockfile_commit(
                        workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME),
                        crate::tx::LockfileCommit::Modified(s.as_bytes()),
                    );
                    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;
                }
            }

            let mut nodes_to_realize = Vec::new();
            for &m_id in &selected_member_ids {
                let node_id = res.graph.resolved.member_roots[&m_id];
                for id in res.graph.resolved.dev_overlay_closure(node_id) {
                    if !nodes_to_realize.contains(&id) {
                        nodes_to_realize.push(id);
                    }
                }
            }
            let _ = crate::realize::realize_nodes(&res.graph.resolved, &nodes_to_realize, &reg_manager, &cache, args.offline)?;

            if !args.quiet {
                let count = res.graph.nodes.len().saturating_sub(workspace.members.len());
                println!("{:>12} {} package(s)", "Fetched", count);
            }
            Ok(())
        }
    }
}

fn dispatch_update(args: UpdateArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;

    match context {
        crate::discovery::InvocationContext::Standalone(ref project) => {
            let reg_manager = build_registry_manager(args.registry.as_deref())?;
            let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));

            let root_manifest = telos_modules::manifest::Manifest::load_file(&project.manifest_path).map_err(|e| ArchonError::Manifest {
                path: project.manifest_path.clone(),
                error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
            })?;
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir)
                .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;

            let mut unlock = std::collections::BTreeSet::new();
            let mut target_names = args.dependencies.clone();
            if let Some(pkg) = &args.package {
                target_names.push(pkg.clone());
            }

            if target_names.is_empty() {
                if let Some(lock) = &existing_lock {
                    for pkg in &lock.packages {
                        if pkg.source.starts_with("registry") {
                            unlock.insert(crate::registry::PackageName::new(&pkg.name));
                        }
                    }
                }
                for (_alias, spec) in root_manifest.dependencies.iter().chain(root_manifest.dev_dependencies.iter()) {
                    if let telos_modules::manifest::DependencySpec::Registry { package, .. } = spec {
                        unlock.insert(crate::registry::PackageName::new(package.as_str()));
                    }
                }
            } else {
                for name in &target_names {
                    let mut matched = false;
                    for (alias, spec) in root_manifest.dependencies.iter().chain(root_manifest.dev_dependencies.iter()) {
                        if alias.as_str() == name {
                            if let telos_modules::manifest::DependencySpec::Registry { package, .. } = spec {
                                unlock.insert(crate::registry::PackageName::new(package.as_str()));
                                matched = true;
                            }
                        }
                    }
                    if !matched {
                        unlock.insert(crate::registry::PackageName::new(name));
                    }
                }
            }

            let policy = crate::resolve::ResolvePolicy {
                locked: false,
                offline: args.offline,
                unlock,
            };
            let resolve_req = crate::resolve::ResolveRequest {
                root_dir: &project.root_dir,
                manifest_path: &project.manifest_path,
                root_manifest: &root_manifest,
                workspace: None,
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;

            if !args.dry_run {
                let mutation = crate::tx::ProjectMutation::begin(&project.root_dir, &project.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
                let lock_str = res.lockfile.as_ref().map(|l| l.render());
                let lock_commit = match &lock_str {
                    Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
                    None => {
                        if existing_lock.is_some() {
                            crate::tx::LockfileCommit::Remove
                        } else {
                            crate::tx::LockfileCommit::Unchanged
                        }
                    }
                };
                mutation
                    .commit(crate::tx::ManifestCommit::Unchanged, lock_commit)
                    .map_err(|e| ArchonError::Run(e.to_string()))?;
            }

            if !args.quiet {
                let count = res.graph.nodes.len().saturating_sub(1);
                println!("{:>12} lockfile for {} package(s)", "Updated", count);
            }
            Ok(())
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let selected_member_ids = crate::discovery::resolve_selection(&context, args.package.as_deref(), args.workspace, &args.exclude, false)?;
            let reg_manager = build_registry_manager(args.registry.as_deref())?;
            let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir)
                .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;

            let mut unlock = std::collections::BTreeSet::new();
            let target_names = args.dependencies.clone();

            if target_names.is_empty() {
                if let Some(lock) = &existing_lock {
                    for pkg in &lock.packages {
                        if pkg.source.starts_with("registry") {
                            unlock.insert(crate::registry::PackageName::new(&pkg.name));
                        }
                    }
                }
                for m in &workspace.members {
                    for (_alias, spec) in m.manifest.dependencies.iter().chain(m.manifest.dev_dependencies.iter()) {
                        if let telos_modules::manifest::DependencySpec::Registry { package, .. } = spec {
                            unlock.insert(crate::registry::PackageName::new(package.as_str()));
                        }
                    }
                }
            } else {
                for name in &target_names {
                    let mut matched = false;
                    for m in &workspace.members {
                        for (alias, spec) in m.manifest.dependencies.iter().chain(m.manifest.dev_dependencies.iter()) {
                            if alias.as_str() == name {
                                if let telos_modules::manifest::DependencySpec::Registry { package, .. } = spec {
                                    unlock.insert(crate::registry::PackageName::new(package.as_str()));
                                    matched = true;
                                }
                            }
                        }
                    }
                    if !matched {
                        unlock.insert(crate::registry::PackageName::new(name));
                    }
                }
            }

            let policy = crate::resolve::ResolvePolicy {
                locked: false,
                offline: args.offline,
                unlock,
            };
            let root_manifest_ref = &workspace.members[0].manifest;
            let resolve_req = crate::resolve::ResolveRequest {
                root_dir: &workspace.root_dir,
                manifest_path: &workspace.manifest_path,
                root_manifest: root_manifest_ref,
                workspace: Some(workspace),
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;

            if !args.dry_run && res.changes.lockfile_changed {
                if let Some(candidate_lock) = &res.lockfile {
                    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
                    let s = candidate_lock.render();
                    tx.apply_lockfile_commit(
                        workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME),
                        crate::tx::LockfileCommit::Modified(s.as_bytes()),
                    );
                    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;
                }
            }

            if !args.dry_run {
                let mut nodes_to_realize = Vec::new();
                for &m_id in &selected_member_ids {
                    let node_id = res.graph.resolved.member_roots[&m_id];
                    for id in res.graph.resolved.dev_overlay_closure(node_id) {
                        if !nodes_to_realize.contains(&id) {
                            nodes_to_realize.push(id);
                        }
                    }
                }
                let _ = crate::realize::realize_nodes(&res.graph.resolved, &nodes_to_realize, &reg_manager, &cache, args.offline)?;
            }

            if !args.quiet {
                if args.dry_run {
                    println!("Dry run: lockfile would be updated");
                } else {
                    println!("{:>12} dependencies", "Updated");
                }
            }
            Ok(())
        }
    }
}

fn dispatch_tree(args: TreeArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    let reg_manager = build_registry_manager(args.registry.as_deref())?;

    let (graph, root_manifest_path) = match context {
        crate::discovery::InvocationContext::Standalone(ref project) => {
            let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));
            let root_manifest = telos_modules::manifest::Manifest::load_file(&project.manifest_path).map_err(|e| ArchonError::Manifest {
                path: project.manifest_path.clone(),
                error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
            })?;
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir).ok().flatten();
            let policy = crate::resolve::ResolvePolicy {
                locked: false,
                offline: false,
                unlock: std::collections::BTreeSet::new(),
            };
            let resolve_req = crate::resolve::ResolveRequest {
                root_dir: &project.root_dir,
                manifest_path: &project.manifest_path,
                root_manifest: &root_manifest,
                workspace: None,
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;
            (res.graph, project.manifest_path.clone())
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let selected_member_ids = crate::discovery::resolve_selection(&context, args.package.as_deref(), false, &[], true)?;
            let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir).ok().flatten();
            let policy = crate::resolve::ResolvePolicy {
                locked: false,
                offline: false,
                unlock: std::collections::BTreeSet::new(),
            };
            let root_manifest_ref = &workspace.members[0].manifest;
            let resolve_req = crate::resolve::ResolveRequest {
                root_dir: &workspace.root_dir,
                manifest_path: &workspace.manifest_path,
                root_manifest: root_manifest_ref,
                workspace: Some(workspace),
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;
            let selected_id = selected_member_ids[0];
            let root_node_id = res.graph.resolved.member_roots[&selected_id];
            let member = &workspace.members[selected_id.0 as usize];
            (res.graph.with_root(root_node_id.index()), member.manifest_path.clone())
        }
    };
    let root_idx = graph.root();
    let root_node = &graph.nodes[root_idx];

    if args.format == "json" {
        let val = serde_json::json!({
            "name": root_node.manifest.package.name.spelling(),
            "version": root_node.manifest.package.version.to_string(),
            "dependencies": render_tree_json(&graph, root_idx, args.no_dev),
        });
        println!("{}", serde_json::to_string_pretty(&val).unwrap_or_default());
        return Ok(());
    }

    if let Some(target_pkg) = &args.invert {
        let target_idx = graph
            .nodes
            .iter()
            .position(|n| n.manifest.package.name.spelling() == target_pkg || n.manifest.package.name.identity().as_str() == target_pkg)
            .ok_or_else(|| {
                ArchonError::custom(
                    crate::diagnostics::ArchonDiagnostic::new("ARCHON-DEP-NOT-FOUND", format!("package `{target_pkg}` was not found in the dependency graph"))
                        .with_package(root_node.manifest.package.name.spelling())
                        .with_manifest(&root_manifest_path),
                )
            })?;
        let target_node = &graph.nodes[target_idx];
        println!(
            "{} v{} ({})",
            target_node.manifest.package.name.spelling(),
            target_node.manifest.package.version,
            target_node.root_dir.display()
        );
        let graph_index = graph.index();
        let mut visited = std::collections::HashSet::new();
        visited.insert(target_idx);
        render_inverted_tree_text(&graph, &graph_index, target_idx, "", 1, args.depth, args.no_dev, args.duplicates, &mut visited);
        return Ok(());
    }

    // Text format
    println!(
        "{} v{} ({})",
        root_node.manifest.package.name.spelling(),
        root_node.manifest.package.version,
        root_node.root_dir.display()
    );
    let mut visited = std::collections::HashSet::new();
    visited.insert(root_idx);
    render_tree_text(&graph, root_idx, "", 1, args.depth, args.no_dev, args.duplicates, &mut visited);
    Ok(())
}

fn render_tree_json(graph: &ProjectGraph, node_idx: usize, no_dev: bool) -> Vec<serde_json::Value> {
    let node = &graph.nodes[node_idx];
    let mut deps = Vec::new();
    for (_alias, child_idx) in &node.dependencies {
        let child = &graph.nodes[*child_idx];
        deps.push(serde_json::json!({
            "name": child.manifest.package.name.spelling(),
            "version": child.manifest.package.version.to_string(),
            "kind": "normal",
            "dependencies": render_tree_json(graph, *child_idx, true),
        }));
    }
    if !no_dev {
        for (_alias, child_idx) in &node.dev_dependencies {
            let child = &graph.nodes[*child_idx];
            deps.push(serde_json::json!({
                "name": child.manifest.package.name.spelling(),
                "version": child.manifest.package.version.to_string(),
                "kind": "dev",
                "dependencies": render_tree_json(graph, *child_idx, true),
            }));
        }
    }
    deps
}

#[allow(clippy::too_many_arguments)]
fn render_tree_text(
    graph: &ProjectGraph,
    node_idx: usize,
    prefix: &str,
    current_depth: usize,
    max_depth: Option<usize>,
    no_dev: bool,
    show_duplicates: bool,
    visited: &mut std::collections::HashSet<usize>,
) {
    if let Some(max) = max_depth {
        if current_depth > max {
            return;
        }
    }

    let node = &graph.nodes[node_idx];
    let mut edges = Vec::new();
    for (alias, child_idx) in &node.dependencies {
        edges.push((alias, *child_idx, "normal"));
    }
    if !no_dev {
        for (alias, child_idx) in &node.dev_dependencies {
            edges.push((alias, *child_idx, "dev"));
        }
    }

    let total = edges.len();
    for (i, (_alias, child_idx, kind)) in edges.into_iter().enumerate() {
        let is_last = i + 1 == total;
        let branch = if is_last { "└── " } else { "├── " };
        let next_prefix = if is_last { format!("{prefix}    ") } else { format!("{prefix}│   ") };

        let child = &graph.nodes[child_idx];
        let is_dup = visited.contains(&child_idx);
        let tag = if kind == "dev" { " [dev-dependencies]" } else { "" };
        let dup_tag = if is_dup { " (*)" } else { "" };

        println!(
            "{}{}{} v{}{}{}",
            prefix,
            branch,
            child.manifest.package.name.spelling(),
            child.manifest.package.version,
            tag,
            dup_tag
        );

        if !is_dup || show_duplicates {
            visited.insert(child_idx);
            render_tree_text(graph, child_idx, &next_prefix, current_depth + 1, max_depth, true, show_duplicates, visited);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_inverted_tree_text(
    graph: &ProjectGraph,
    index: &crate::graph::GraphIndex,
    node_idx: usize,
    prefix: &str,
    current_depth: usize,
    max_depth: Option<usize>,
    no_dev: bool,
    show_duplicates: bool,
    visited: &mut std::collections::HashSet<usize>,
) {
    if let Some(max) = max_depth {
        if current_depth > max {
            return;
        }
    }

    let edges = if node_idx < index.parents.len() { &index.parents[node_idx] } else { &[][..] };
    let parents: Vec<_> = edges
        .iter()
        .filter(|e| !e.is_dev || !no_dev)
        .map(|e| (e.parent, if e.is_dev { "dev" } else { "normal" }))
        .collect();

    let total = parents.len();
    for (i, (parent_idx, kind)) in parents.into_iter().enumerate() {
        let is_last = i + 1 == total;
        let branch = if is_last { "└── " } else { "├── " };
        let next_prefix = if is_last { format!("{prefix}    ") } else { format!("{prefix}│   ") };

        let parent = &graph.nodes[parent_idx];
        let is_dup = visited.contains(&parent_idx);
        let tag = if kind == "dev" { " [dev-dependencies]" } else { "" };
        let dup_tag = if is_dup { " (*)" } else { "" };

        println!(
            "{}{}{} v{}{}{}",
            prefix,
            branch,
            parent.manifest.package.name.spelling(),
            parent.manifest.package.version,
            tag,
            dup_tag
        );

        if !is_dup || show_duplicates {
            visited.insert(parent_idx);
            render_inverted_tree_text(
                graph,
                index,
                parent_idx,
                &next_prefix,
                current_depth + 1,
                max_depth,
                no_dev,
                show_duplicates,
                visited,
            );
        }
    }
}

fn dispatch_info(args: InfoArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use telos_modules::manifest::Manifest;

    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;

    let (manifest, manifest_path, root_dir) = match context {
        crate::discovery::InvocationContext::Standalone(ref project) => {
            let manifest = Manifest::load_file(&project.manifest_path).map_err(|e| ArchonError::Manifest {
                path: project.manifest_path.clone(),
                error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
            })?;
            (manifest, project.manifest_path.clone(), project.root_dir.clone())
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let selected_member_ids = crate::discovery::resolve_selection(&context, args.package.as_deref(), false, &[], true)?;
            let selected_id = selected_member_ids[0];
            let member = &workspace.members[selected_id.0 as usize];
            (member.manifest.clone(), member.manifest_path.clone(), member.canonical_root.clone())
        }
    };

    if args.json || args.format.as_deref() == Some("json") {
        let deps: Vec<_> = manifest
            .dependencies
            .iter()
            .map(|(k, v)| serde_json::json!({ "name": k.as_str(), "spec": format!("{v:?}") }))
            .collect();
        let dev_deps: Vec<_> = manifest
            .dev_dependencies
            .iter()
            .map(|(k, v)| serde_json::json!({ "name": k.as_str(), "spec": format!("{v:?}") }))
            .collect();
        let val = serde_json::json!({
            "name": manifest.package.name.spelling(),
            "namespace": manifest.package.namespace.as_str(),
            "version": manifest.package.version.to_string(),
            "manifest_path": manifest_path,
            "root_dir": root_dir,
            "has_lib": manifest.lib.is_some(),
            "binaries": manifest.bins.iter().map(|b| &b.name).collect::<Vec<_>>(),
            "dependencies": deps,
            "dev_dependencies": dev_deps,
        });
        println!("{}", serde_json::to_string_pretty(&val).unwrap_or_default());
        return Ok(());
    }

    println!("Package:      {}", manifest.package.name.spelling());
    println!("Namespace:    {}", manifest.package.namespace.as_str());
    println!("Version:      {}", manifest.package.version);
    println!("Root:         {}", root_dir.display());
    println!("Manifest:     {}", manifest_path.display());

    if let Some(lib_root) = &manifest.lib {
        println!("Library:      {} (root = {})", manifest.package.name.spelling(), lib_root.as_str());
    }
    for bin in &manifest.bins {
        println!("Binary:       {} ({})", bin.name, bin.entry);
    }
    for test in &manifest.tests {
        println!("Test:         {} ({})", test.name, test.entry);
    }

    if !manifest.dependencies.is_empty() {
        println!("Dependencies:");
        for (alias, spec) in &manifest.dependencies {
            match spec {
                telos_modules::manifest::DependencySpec::Path { path } => {
                    println!("  {} = {{ path = \"{}\" }}", alias.as_str(), path.display());
                }
                telos_modules::manifest::DependencySpec::Registry { package, requirement } => {
                    println!("  {} = \"{} {}\"", alias.as_str(), package.as_str(), requirement);
                }
            }
        }
    }
    if !manifest.dev_dependencies.is_empty() {
        println!("Dev Dependencies:");
        for (alias, spec) in &manifest.dev_dependencies {
            match spec {
                telos_modules::manifest::DependencySpec::Path { path } => {
                    println!("  {} = {{ path = \"{}\" }}", alias.as_str(), path.display());
                }
                telos_modules::manifest::DependencySpec::Registry { package, requirement } => {
                    println!("  {} = \"{} {}\"", alias.as_str(), package.as_str(), requirement);
                }
            }
        }
    }

    Ok(())
}

fn dispatch_metadata(args: MetadataArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;

    match context {
        crate::discovery::InvocationContext::Standalone(project) => {
            let packages_json: Vec<serde_json::Value>;
            let resolve_json: Option<serde_json::Value>;

            if args.no_deps {
                packages_json = vec![package_to_metadata_json(&project.manifest, &project.root_dir, &project.manifest_path)];
                resolve_json = None;
            } else {
                let reg_manager = build_registry_manager(None)?;
                let cache = crate::cache::PackageSourceCache::new(project.root_dir.join(".telos"));
                let existing_lock = crate::lockfile::Lockfile::load_from_dir(&project.root_dir).ok().flatten();
                let policy = crate::resolve::ResolvePolicy {
                    locked: false,
                    offline: false,
                    unlock: std::collections::BTreeSet::new(),
                };
                let resolve_req = crate::resolve::ResolveRequest {
                    root_dir: &project.root_dir,
                    manifest_path: &project.manifest_path,
                    root_manifest: &project.manifest,
                    workspace: None,
                    existing_lock: existing_lock.as_ref(),
                    policy: &policy,
                    registries: &reg_manager,
                    cache: &cache,
                };
                let res = crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                    crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                    other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
                })?;
                let graph = res.graph;

                packages_json = graph
                    .nodes
                    .iter()
                    .map(|node| package_to_metadata_json(&node.manifest, &node.root_dir, &node.root_dir.join(crate::discovery::MANIFEST_NAME)))
                    .collect();

                let mut nodes_json = Vec::new();
                for node in &graph.nodes {
                    let deps: Vec<_> = node
                        .dependencies
                        .iter()
                        .map(|(alias, idx)| {
                            serde_json::json!({
                                "name": graph.nodes[*idx].manifest.package.name.spelling(),
                                "alias": alias.as_str(),
                            })
                        })
                        .collect();
                    nodes_json.push(serde_json::json!({
                        "id": node.manifest.package.name.spelling(),
                        "dependencies": deps,
                    }));
                }
                resolve_json = Some(serde_json::json!({ "nodes": nodes_json, "root": graph.nodes[graph.root()].manifest.package.name.spelling() }));
            }

            let out = serde_json::json!({
                "packages": packages_json,
                "workspace_root": serde_json::Value::Null,
                "workspace_manifest": serde_json::Value::Null,
                "selected_members": Vec::<String>::new(),
                "workspace_members": Vec::<serde_json::Value>::new(),
                "resolve": resolve_json,
                "target_directory": project.root_dir.join(".telos").join("build"),
                "version": args.format_version,
            });

            println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
            Ok(())
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let selected_members = crate::discovery::resolve_selection(&context, args.package.as_deref(), args.workspace, &args.exclude, false)?;
            let selected_names: Vec<String> = selected_members
                .iter()
                .map(|&id| workspace.members[id.0 as usize].manifest.package.name.as_str().to_string())
                .collect();

            let workspace_members_json: Vec<_> = workspace
                .members
                .iter()
                .map(|m| {
                    serde_json::json!({
                        "name": m.manifest.package.name.as_str(),
                        "manifest_path": m.manifest_path.display().to_string(),
                    })
                })
                .collect();

            let packages_json: Vec<serde_json::Value>;
            let resolve_json: Option<serde_json::Value>;

            if args.no_deps {
                packages_json = workspace
                    .members
                    .iter()
                    .map(|m| package_to_metadata_json(&m.manifest, &m.canonical_root, &m.manifest_path))
                    .collect();
                resolve_json = None;
            } else {
                let reg_manager = build_registry_manager(None)?;
                let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
                let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir).ok().flatten();
                let policy = crate::resolve::ResolvePolicy {
                    locked: false,
                    offline: false,
                    unlock: std::collections::BTreeSet::new(),
                };
                let root_manifest_ref = &workspace.members[0].manifest;
                let req = crate::resolve::ResolveRequest {
                    root_dir: &workspace.root_dir,
                    manifest_path: &workspace.manifest_path,
                    root_manifest: root_manifest_ref,
                    workspace: Some(workspace),
                    existing_lock: existing_lock.as_ref(),
                    policy: &policy,
                    registries: &reg_manager,
                    cache: &cache,
                };
                let res = crate::resolve::resolve_project_graph(&req).map_err(|e| match e {
                    crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                    other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
                })?;
                let graph = res.graph;

                packages_json = graph
                    .nodes
                    .iter()
                    .map(|node| package_to_metadata_json(&node.manifest, &node.root_dir, &node.root_dir.join(crate::discovery::MANIFEST_NAME)))
                    .collect();

                let mut nodes_json = Vec::new();
                for node in &graph.nodes {
                    let deps: Vec<_> = node
                        .dependencies
                        .iter()
                        .map(|(alias, idx)| {
                            serde_json::json!({
                                "name": graph.nodes[*idx].manifest.package.name.spelling(),
                                "alias": alias.as_str(),
                            })
                        })
                        .collect();
                    nodes_json.push(serde_json::json!({
                        "id": node.manifest.package.name.spelling(),
                        "dependencies": deps,
                    }));
                }

                let mut roots_json = serde_json::Map::new();
                for (m_id, node_id) in &graph.resolved.member_roots {
                    let m_name = workspace.members[m_id.0 as usize].manifest.package.name.as_str();
                    roots_json.insert(m_name.to_string(), serde_json::json!(node_id.0));
                }

                resolve_json = Some(serde_json::json!({
                    "nodes": nodes_json,
                    "root": graph.nodes[graph.root()].manifest.package.name.spelling(),
                    "roots": roots_json,
                }));
            }

            let out = serde_json::json!({
                "version": args.format_version,
                "workspace_root": workspace.root_dir.display().to_string(),
                "workspace_manifest": workspace.manifest_path.display().to_string(),
                "selected_members": selected_names,
                "workspace_members": workspace_members_json,
                "packages": packages_json,
                "resolve": resolve_json,
                "target_directory": workspace.root_dir.join(".telos").join("build"),
            });

            println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
            Ok(())
        }
    }
}

fn dispatch_workspace(args: WorkspaceArgs, options: &DiagnosticOptions) -> Result<(), ArchonError> {
    match args.command {
        WorkspaceSubcommand::List(list_args) => dispatch_workspace_list(list_args, options),
        WorkspaceSubcommand::Info(info_args) => dispatch_workspace_info(info_args, options),
        WorkspaceSubcommand::Graph(graph_args) => dispatch_workspace_graph(graph_args, options),
        WorkspaceSubcommand::Add(add_args) => dispatch_workspace_add(add_args, options),
        WorkspaceSubcommand::Remove(rm_args) => dispatch_workspace_remove(rm_args, options),
    }
}

fn dispatch_workspace_list(args: WorkspaceListArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    let workspace = match context {
        crate::discovery::InvocationContext::Workspace { workspace, .. } => workspace,
        crate::discovery::InvocationContext::Standalone(pkg) => {
            return Err(ArchonError::Run(format!("package at `{}` is not part of a workspace", pkg.root_dir.display())));
        }
    };

    if args.json {
        let members: Vec<_> = workspace
            .members
            .iter()
            .map(|m| {
                serde_json::json!({
                    "name": m.manifest.package.name.as_str(),
                    "version": m.manifest.package.version.to_string(),
                    "path": m.relative_root.display().to_string(),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&members).unwrap_or_default());
    } else {
        println!("{:<20} {:<10} PATH", "PACKAGE", "VERSION");
        for m in &workspace.members {
            println!(
                "{:<20} {:<10} {}",
                m.manifest.package.name.as_str(),
                m.manifest.package.version,
                m.relative_root.display()
            );
        }
    }
    Ok(())
}

fn dispatch_workspace_info(args: WorkspaceInfoArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    let workspace = match context {
        crate::discovery::InvocationContext::Workspace { workspace, .. } => workspace,
        crate::discovery::InvocationContext::Standalone(pkg) => {
            return Err(ArchonError::Run(format!("package at `{}` is not part of a workspace", pkg.root_dir.display())));
        }
    };

    if args.json {
        let members: Vec<_> = workspace
            .members
            .iter()
            .map(|m| {
                serde_json::json!({
                    "name": m.manifest.package.name.as_str(),
                    "version": m.manifest.package.version.to_string(),
                    "path": m.relative_root.display().to_string(),
                })
            })
            .collect();
        let default_members: Vec<_> = workspace.manifest.default_members.iter().map(|p| p.as_str()).collect();
        let exclude: Vec<_> = workspace.manifest.exclude.iter().map(|p| p.as_str()).collect();
        let json = serde_json::json!({
            "root": workspace.root_dir.display().to_string(),
            "manifest_path": workspace.manifest_path.display().to_string(),
            "members_count": workspace.members.len(),
            "members": members,
            "default_members": default_members,
            "exclude": exclude,
        });
        println!("{}", serde_json::to_string_pretty(&json).unwrap_or_default());
    } else {
        println!("Workspace root: {}", workspace.root_dir.display());
        println!("Manifest:       {}", workspace.manifest_path.display());
        println!("Members ({}):", workspace.members.len());
        for m in &workspace.members {
            println!(
                "  - {:<18} v{} ({})",
                m.manifest.package.name.as_str(),
                m.manifest.package.version,
                m.relative_root.display()
            );
        }
    }
    Ok(())
}

fn dispatch_workspace_graph(args: WorkspaceGraphArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    let workspace = match context {
        crate::discovery::InvocationContext::Workspace { workspace, .. } => workspace,
        crate::discovery::InvocationContext::Standalone(pkg) => {
            return Err(ArchonError::Run(format!("package at `{}` is not part of a workspace", pkg.root_dir.display())));
        }
    };

    let reg_manager = build_registry_manager(None)?;
    let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir).ok().flatten();
    let policy = crate::resolve::ResolvePolicy {
        locked: false,
        offline: false,
        unlock: std::collections::BTreeSet::new(),
    };
    let root_manifest_ref = &workspace.members[0].manifest;
    let req = crate::resolve::ResolveRequest {
        root_dir: &workspace.root_dir,
        manifest_path: &workspace.manifest_path,
        root_manifest: root_manifest_ref,
        workspace: Some(&workspace),
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = crate::resolve::resolve_project_graph(&req).map_err(|e| match e {
        crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
        other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
    })?;

    if args.json {
        let mut nodes_json = Vec::new();
        for node in &res.graph.nodes {
            let deps: Vec<_> = node
                .dependencies
                .iter()
                .map(|(alias, idx)| {
                    serde_json::json!({
                        "name": res.graph.nodes[*idx].manifest.package.name.spelling(),
                        "alias": alias.as_str(),
                    })
                })
                .collect();
            nodes_json.push(serde_json::json!({
                "id": node.manifest.package.name.spelling(),
                "version": node.manifest.package.version.to_string(),
                "dependencies": deps,
            }));
        }
        let roots: Vec<_> = (0..workspace.members.len())
            .map(|index| {
                let root = res.graph.resolved.member_roots[&crate::workspace::WorkspaceMemberId(index as u32)];
                res.graph.nodes[root.index()].manifest.package.name.spelling().to_string()
            })
            .collect();
        let json = serde_json::json!({
            "nodes": nodes_json,
            "roots": roots,
        });
        println!("{}", serde_json::to_string_pretty(&json).unwrap_or_default());
    } else {
        println!("Workspace dependency graph ({} nodes):", res.graph.nodes.len());
        for node in &res.graph.nodes {
            println!("  {} v{}", node.manifest.package.name, node.manifest.package.version);
            for (alias, idx) in &node.dependencies {
                let dep_node = &res.graph.nodes[*idx];
                println!("    -> {} (as `{}`)", dep_node.manifest.package.name, alias);
            }
        }
    }
    Ok(())
}

fn dispatch_workspace_add(args: WorkspaceAddArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use crate::dep_spec::normalize_relative_dep_path;
    use telos_modules::WorkspaceManifestDocument;

    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    let workspace = match context {
        crate::discovery::InvocationContext::Workspace { workspace, .. } => workspace,
        crate::discovery::InvocationContext::Standalone(pkg) => {
            return Err(ArchonError::Run(format!("package at `{}` is not part of a workspace", pkg.root_dir.display())));
        }
    };

    let cand_dir = if args.path.is_relative() {
        current_dir.join(&args.path)
    } else {
        args.path.clone()
    };
    let cand_canon = cand_dir
        .canonicalize()
        .map_err(|_| crate::dep_spec::DepSpecError::PathNotFound(cand_dir.clone()))?;
    let cand_manifest_path = cand_canon.join(crate::discovery::MANIFEST_NAME);
    if !cand_manifest_path.is_file() {
        return Err(crate::dep_spec::DepSpecError::PathNotPackage(cand_canon).into());
    }
    let cand_manifest = Manifest::load_file(&cand_manifest_path).map_err(|e| ArchonError::Manifest {
        path: cand_manifest_path.clone(),
        error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
    })?;
    if cand_manifest.lib.is_none() {
        return Err(crate::dep_spec::DepSpecError::NoLibraryTarget(cand_canon).into());
    }

    let rel_path = normalize_relative_dep_path(&workspace.root_dir, &cand_canon)?;
    let mut doc = WorkspaceManifestDocument::from_path(&workspace.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
    let _ = doc.remove_exclude_pattern(&rel_path);
    let _ = doc.add_member_pattern(&rel_path);

    let original_bytes = std::fs::read(&workspace.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
    std::fs::write(&workspace.manifest_path, doc.source().as_bytes()).map_err(|e| ArchonError::Run(e.to_string()))?;

    let updated_workspace = match crate::workspace::WorkspaceLoader::load_from_root(&workspace.root_dir) {
        Ok(ws) => ws,
        Err(err) => {
            let _ = std::fs::write(&workspace.manifest_path, &original_bytes);
            return Err(err.into());
        }
    };

    let reg_manager = build_registry_manager(None)?;
    let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir).ok().flatten();
    let policy = crate::resolve::ResolvePolicy {
        locked: args.locked,
        offline: args.offline,
        unlock: std::collections::BTreeSet::new(),
    };
    let req = crate::resolve::ResolveRequest {
        root_dir: &workspace.root_dir,
        manifest_path: &workspace.manifest_path,
        root_manifest: &updated_workspace.members[0].manifest,
        workspace: Some(&updated_workspace),
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = match crate::resolve::resolve_project_graph(&req) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::write(&workspace.manifest_path, &original_bytes);
            return match e {
                crate::resolve::ResolveError::Build(b) => Err(ArchonError::Build(b)),
                other => Err(ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string()))),
            };
        }
    };

    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
    tx.replace_file(workspace.manifest_path.clone(), doc.source().as_bytes().to_vec());
    let lock_bytes = res.lockfile.as_ref().map(|l| l.render());
    let lock_commit = match &lock_bytes {
        Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
        None => crate::tx::LockfileCommit::Unchanged,
    };
    tx.apply_lockfile_commit(workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME), lock_commit);
    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;

    let all_nodes: Vec<crate::graph::NodeId> = (0..res.graph.nodes.len()).map(|i| crate::graph::NodeId(i as u32)).collect();
    let _ = crate::realize::realize_nodes(&res.graph.resolved, &all_nodes, &reg_manager, &cache, args.offline)?;

    if args.json {
        println!(
            "{}",
            serde_json::json!({
                "package": cand_manifest.package.name.as_str(),
                "path": rel_path,
                "status": "added",
            })
        );
    } else {
        println!("{:>12} member `{}` at `{}`", "Added", cand_manifest.package.name, rel_path);
    }
    Ok(())
}

fn dispatch_workspace_remove(args: WorkspaceRemoveArgs, _options: &DiagnosticOptions) -> Result<(), ArchonError> {
    use crate::dep_spec::normalize_relative_dep_path;
    use telos_modules::WorkspaceManifestDocument;

    let current_dir = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.manifest_path.as_deref())?;
    let workspace = match context {
        crate::discovery::InvocationContext::Workspace { workspace, .. } => workspace,
        crate::discovery::InvocationContext::Standalone(pkg) => {
            return Err(ArchonError::Run(format!("package at `{}` is not part of a workspace", pkg.root_dir.display())));
        }
    };

    let name = PackageName::parse(&args.package).map_err(|_| {
        let candidates = workspace.by_name.keys().map(|p| p.as_str());
        let sugg = crate::diagnostics::suggest_closest_name(&args.package, candidates);
        DiscoveryError::Selection(crate::discovery::SelectionError::UnknownMember(args.package.clone(), sugg))
    })?;
    let m_id = workspace.by_name.get(&name).copied().ok_or_else(|| {
        let candidates = workspace.by_name.keys().map(|p| p.as_str());
        let sugg = crate::diagnostics::suggest_closest_name(&args.package, candidates);
        DiscoveryError::Selection(crate::discovery::SelectionError::UnknownMember(args.package.clone(), sugg))
    })?;

    let member = &workspace.members[m_id.0 as usize];
    let rel_path = normalize_relative_dep_path(&workspace.root_dir, &member.canonical_root)?;
    let mut doc = WorkspaceManifestDocument::from_path(&workspace.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;

    let exact_match = doc.manifest().members.iter().any(|m| m.as_str() == rel_path);
    if exact_match {
        let _ = doc.remove_member_pattern(&rel_path);
    } else {
        let _ = doc.add_exclude_pattern(&rel_path);
    }
    let _ = doc.remove_default_member(&name);

    let original_bytes = std::fs::read(&workspace.manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
    std::fs::write(&workspace.manifest_path, doc.source().as_bytes()).map_err(|e| ArchonError::Run(e.to_string()))?;

    let updated_workspace = match crate::workspace::WorkspaceLoader::load_from_root(&workspace.root_dir) {
        Ok(ws) => ws,
        Err(err) => {
            let _ = std::fs::write(&workspace.manifest_path, &original_bytes);
            return Err(err.into());
        }
    };

    let reg_manager = build_registry_manager(None)?;
    let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir).ok().flatten();
    let policy = crate::resolve::ResolvePolicy {
        locked: args.locked,
        offline: args.offline,
        unlock: std::collections::BTreeSet::new(),
    };
    let root_manifest_ref = if !updated_workspace.members.is_empty() {
        &updated_workspace.members[0].manifest
    } else {
        &member.manifest
    };
    let req = crate::resolve::ResolveRequest {
        root_dir: &workspace.root_dir,
        manifest_path: &workspace.manifest_path,
        root_manifest: root_manifest_ref,
        workspace: Some(&updated_workspace),
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = match crate::resolve::resolve_project_graph(&req) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::write(&workspace.manifest_path, &original_bytes);
            return match e {
                crate::resolve::ResolveError::Build(b) => Err(ArchonError::Build(b)),
                other => Err(ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string()))),
            };
        }
    };

    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
    tx.replace_file(workspace.manifest_path.clone(), doc.source().as_bytes().to_vec());
    let lock_bytes = res.lockfile.as_ref().map(|l| l.render());
    let lock_commit = match &lock_bytes {
        Some(s) => crate::tx::LockfileCommit::Modified(s.as_bytes()),
        None => crate::tx::LockfileCommit::Unchanged,
    };
    tx.apply_lockfile_commit(workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME), lock_commit);
    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;

    let all_nodes: Vec<crate::graph::NodeId> = (0..res.graph.nodes.len()).map(|i| crate::graph::NodeId(i as u32)).collect();
    let _ = crate::realize::realize_nodes(&res.graph.resolved, &all_nodes, &reg_manager, &cache, args.offline)?;

    if args.json {
        println!(
            "{}",
            serde_json::json!({
                "package": name.as_str(),
                "path": rel_path,
                "status": "removed",
            })
        );
    } else {
        println!("{:>12} member `{}` from workspace", "Removed", name);
    }
    Ok(())
}

fn package_to_metadata_json(manifest: &telos_modules::manifest::Manifest, _root_dir: &Path, manifest_path: &Path) -> serde_json::Value {
    let mut targets = Vec::new();
    if let Some(lib_root) = &manifest.lib {
        targets.push(serde_json::json!({
            "name": manifest.package.name.spelling(),
            "kind": ["lib"],
            "root": lib_root.as_str(),
        }));
    }
    for bin in &manifest.bins {
        targets.push(serde_json::json!({
            "name": bin.name,
            "kind": ["bin"],
            "entry": bin.entry.to_string(),
        }));
    }
    for test in &manifest.tests {
        targets.push(serde_json::json!({
            "name": test.name,
            "kind": ["test"],
            "entry": test.entry.to_string(),
        }));
    }

    serde_json::json!({
        "name": manifest.package.name.spelling(),
        "version": manifest.package.version.to_string(),
        "id": format!("{} {}", manifest.package.name.spelling(), manifest.package.version),
        "manifest_path": manifest_path.display().to_string(),
        "targets": targets,
    })
}

fn remove_path_if_exists(state: &Path) -> Result<(), ArchonError> {
    match std::fs::symlink_metadata(state) {
        Ok(metadata) => {
            let removed = if metadata.is_dir() && !metadata.file_type().is_symlink() {
                std::fs::remove_dir_all(state)
            } else {
                std::fs::remove_file(state)
            };
            removed.map_err(|error| ArchonError::Clean {
                path: state.to_path_buf(),
                error,
            })?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ArchonError::Clean {
                path: state.to_path_buf(),
                error,
            });
        }
    }
    Ok(())
}

fn clean(args: &CleanArgs) -> Result<(), ArchonError> {
    let current = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let context = crate::discovery::discover_context(&current, args.manifest_path.as_deref())?;
    match context {
        crate::discovery::InvocationContext::Standalone(ref pkg) => {
            let state = pkg.root_dir.join(".telos");
            remove_path_if_exists(&state)?;
            println!("cleaned {}", state.display());
        }
        crate::discovery::InvocationContext::Workspace {
            ref workspace,
            ref selected_member,
            ..
        } => {
            let _ = crate::tx::AuthorityTransaction::recover_pending(&workspace.root_dir);
            if args.workspace_state {
                let ws_telos = workspace.root_dir.join(".telos");
                for sub in &["build-state", "receipts", "explain"] {
                    let sub_path = ws_telos.join(sub);
                    remove_path_if_exists(&sub_path)?;
                }
                println!("cleaned workspace state at {}", ws_telos.display());
            } else if args.workspace {
                let selected = crate::discovery::resolve_selection(&context, None, true, &args.exclude, false)?;
                for m_id in selected {
                    let m = &workspace.members[m_id.0 as usize];
                    let state = m.canonical_root.join(".telos");
                    remove_path_if_exists(&state)?;
                    println!("cleaned {}", state.display());
                }
                let ws_telos = workspace.root_dir.join(".telos");
                for sub in &["build-state", "receipts", "explain"] {
                    let sub_path = ws_telos.join(sub);
                    remove_path_if_exists(&sub_path)?;
                }
            } else if let Some(pkg_name) = &args.package {
                let selected = crate::discovery::resolve_selection(&context, Some(pkg_name), false, &args.exclude, false)?;
                for m_id in selected {
                    let m = &workspace.members[m_id.0 as usize];
                    let state = m.canonical_root.join(".telos");
                    remove_path_if_exists(&state)?;
                    println!("cleaned {}", state.display());
                }
            } else if let Some(id) = selected_member {
                let m = &workspace.members[id.0 as usize];
                let state = m.canonical_root.join(".telos");
                remove_path_if_exists(&state)?;
                println!("cleaned {}", state.display());
            } else {
                return Err(crate::discovery::SelectionError::PackageRequired.into());
            }
        }
    }
    Ok(())
}

/// The target a `--test/--example/--bench` flag names, if one was given.
fn explicit_target(manifest: &Manifest, common: &Common, package_root: &Path) -> Result<Option<target::SelectedBuildTarget>, TargetError> {
    let named = [
        (TargetKind::Test, &common.test),
        (TargetKind::Example, &common.example),
        (TargetKind::Bench, &common.bench),
    ]
    .into_iter()
    .find_map(|(kind, name)| name.as_deref().map(|name| (kind, name)));
    named
        .map(|(kind, name)| target::select_named_target_at(manifest, kind, name, Some(package_root)))
        .transpose()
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
    telos_modules::manifest_authority_for(root_manifest) == telos_modules::ManifestAuthority::CompilerBuiltin
}

/// Returns the selected workspace member only when selection names exactly the
/// compiler-owned canonical Universe package. A package merely named
/// `universe` never acquires this authority.
fn selected_canonical_universe_member<'a>(
    workspace: &'a crate::workspace::Workspace,
    selected: &[crate::workspace::WorkspaceMemberId],
) -> Option<&'a crate::workspace::WorkspaceMember> {
    let [member_id] = selected else {
        return None;
    };
    let member = workspace.get_member(*member_id);
    is_canonical_universe_manifest(&member.manifest_path).then_some(member)
}

fn should_include_toolchain_universe(root_manifest: &Path, no_universe: bool, bundles: &[serde_json::Value]) -> bool {
    if no_universe || is_canonical_universe_manifest(root_manifest) {
        return false;
    }
    // The current renderer routes bundles by package name and version, so it cannot host two entries with the same route key.
    let universe_version = telos_common::identity::BUILTIN_UNIVERSE.version;
    !bundles
        .iter()
        .any(|bundle| bundle["package"]["name"] == "universe" && bundle["package"]["version"] == universe_version)
}

fn build_canonical_universe_artifact_at(package_root: &Path, output_dir: &Path, package_name: &str, package_version: &str) -> Result<PathBuf, ArchonError> {
    std::fs::create_dir_all(output_dir).map_err(|error| ArchonError::Run(error.to_string()))?;
    let artifact = output_dir.join(format!("{package_name}-{package_version}.telosc"));
    telos_core::modules::universe_artifact_store::build_universe_artifact(&package_root.join(".telos"), &artifact, false, false)
        .map_err(|error| ArchonError::CanonicalUniverse(error.to_string()))?;
    Ok(artifact)
}

fn build_canonical_universe_artifact(session: &Session) -> Result<PathBuf, ArchonError> {
    let root = &session.graph.nodes[session.graph.root()];
    let package_name = root.manifest.package.name.to_string();
    let package_version = root.manifest.package.version.to_string();
    build_canonical_universe_artifact_at(&root.root_dir, &session.output_dir, &package_name, &package_version)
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
    let section = telos_core::modules::load_artifact_presentation(
        &bytes,
        telos_core::modules::ArtifactPresentationPolicy::Documentation,
        &session.toolchain.limits,
    )
    .map_err(|error| ArchonError::Documentation(format!("{}: {error}", path.display())))?;
    let Some(section) = section else {
        return Ok(None);
    };
    let version = telos_common::identity::BUILTIN_UNIVERSE.version.to_owned();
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
fn run_program(
    toolchain: &Toolchain,
    artifact: &std::path::Path,
    dependencies: &[PathBuf],
    output: Option<Box<dyn RuntimeOutput>>,
    host_variables: std::collections::BTreeMap<String, String>,
    launch_context: telos_core::vm::ProgramLaunchContext,
) -> Result<telos_core::error::VmExecutionOutcome<()>, ArchonError> {
    run_program_with_events(toolchain, artifact, dependencies, output, host_variables, launch_context, None)
}

/// Why a program run did not complete.
enum ProgramFailure {
    /// Loading the artifact or creating the VM failed before any guest code ran.
    Load(ArchonError),
    /// The VM stopped while driving guest code.
    Drive(telos_core::error::VmDriveError),
}

/// Like [`run_program`], additionally installing the sink for `System.hostEmit` events.
fn run_program_with_events(
    toolchain: &Toolchain,
    artifact: &std::path::Path,
    dependencies: &[PathBuf],
    output: Option<Box<dyn RuntimeOutput>>,
    host_variables: std::collections::BTreeMap<String, String>,
    launch_context: telos_core::vm::ProgramLaunchContext,
    events: Option<Box<dyn telos_core::vm::HostEventSink>>,
) -> Result<telos_core::error::VmExecutionOutcome<()>, ArchonError> {
    run_program_supervised(toolchain, artifact, dependencies, output, host_variables, launch_context, events, None).map_err(|failure| match failure {
        ProgramFailure::Load(error) => error,
        ProgramFailure::Drive(error) => ArchonError::Run(format!("{error:?}")),
    })
}

/// Runs a program with an optional cooperative cancellation token, keeping the
/// typed VM error so the caller can tell a cancellation from a fault.
fn run_program_supervised(
    toolchain: &Toolchain,
    artifact: &std::path::Path,
    dependencies: &[PathBuf],
    output: Option<Box<dyn RuntimeOutput>>,
    host_variables: std::collections::BTreeMap<String, String>,
    launch_context: telos_core::vm::ProgramLaunchContext,
    events: Option<Box<dyn telos_core::vm::HostEventSink>>,
    cancellation: Option<telos_core::vm::execution_control::ExecutionCancellation>,
) -> Result<telos_core::error::VmExecutionOutcome<()>, ProgramFailure> {
    let loaded = load_package_telosc(artifact, &toolchain.universe, dependencies, &toolchain.limits)
        .map_err(|error| ProgramFailure::Load(ArchonError::Run(error.to_string())))?;
    let mut vm = toolchain
        .universe
        .new_vm()
        .map_err(|error| ProgramFailure::Load(ArchonError::Run(format!("{error:?}"))))?;
    vm.set_launch_context(launch_context);
    if let Some(output) = output {
        vm.set_output(output);
    }
    vm.set_host_variables(host_variables);
    if let Some(events) = events {
        vm.set_host_event_sink(events);
    }
    if let Some(cancellation) = cancellation {
        vm.set_execution_control(Default::default(), cancellation);
    }
    loaded.install_into_execution(&mut vm).map_err(ProgramFailure::Drive)
}

#[derive(Clone, Debug)]
struct DirectBenchmarkRecord {
    test_id: String,
    suite: String,
    case: String,
    measurement: telos_core::modules::DirectBenchmarkMeasurement,
}

/// What supervising one runtime test target produced.
struct SupervisedTarget {
    /// Every case record across attempts, in report order.
    records: Vec<crate::harness::CaseRecord>,
    /// Typed measurements emitted by successful direct benchmark entries.
    benchmarks: Vec<DirectBenchmarkRecord>,
    /// Final run result: `Ok` when the last attempt ran to completion.
    run: Result<(), String>,
    /// How many times the target was restarted after a timeout or crash.
    restarts: usize,
}

const SUBPROCESS_V2_EVENT_PREFIX: &str = "##archon-v2-event\t";
const SUBPROCESS_V2_BENCHMARK_PREFIX: &str = "##archon-v2-benchmark\t";

fn encode_subprocess_benchmark(test_id: &str, measurement: telos_core::modules::DirectBenchmarkMeasurement) -> String {
    format!(
        "{test_id}\t{}\t{}\t{}",
        measurement.warmup_iterations, measurement.measured_iterations, measurement.elapsed_nanoseconds
    )
}

fn parse_subprocess_benchmark(payload: &str) -> Result<(String, telos_core::modules::DirectBenchmarkMeasurement), String> {
    let mut fields = payload.split('\t');
    let test_id = fields.next().ok_or_else(|| "benchmark payload is missing TestId".to_string())?;
    if test_id.len() != 32 || !test_id.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err("benchmark payload carries a malformed TestId".to_string());
    }
    let warmup_iterations = fields
        .next()
        .ok_or_else(|| "benchmark payload is missing warmup count".to_string())?
        .parse::<u64>()
        .map_err(|_| "benchmark payload carries an invalid warmup count".to_string())?;
    let measured_iterations = fields
        .next()
        .ok_or_else(|| "benchmark payload is missing measured iteration count".to_string())?
        .parse::<u64>()
        .map_err(|_| "benchmark payload carries an invalid measured iteration count".to_string())?;
    let elapsed_nanoseconds = fields
        .next()
        .ok_or_else(|| "benchmark payload is missing elapsed nanoseconds".to_string())?
        .parse::<u128>()
        .map_err(|_| "benchmark payload carries invalid elapsed nanoseconds".to_string())?;
    if fields.next().is_some() || measured_iterations == 0 {
        return Err("benchmark payload has an invalid shape".to_string());
    }
    Ok((
        test_id.to_ascii_lowercase(),
        telos_core::modules::DirectBenchmarkMeasurement {
            warmup_iterations,
            measured_iterations,
            elapsed_nanoseconds,
        },
    ))
}

#[cfg(test)]
mod direct_benchmark_protocol_tests {
    use super::*;

    #[test]
    fn subprocess_benchmark_payload_roundtrips_and_rejects_invalid_shapes() {
        let measurement = telos_core::modules::DirectBenchmarkMeasurement {
            warmup_iterations: 3,
            measured_iterations: 17,
            elapsed_nanoseconds: 3400,
        };
        let id = "ab".repeat(16);
        let payload = encode_subprocess_benchmark(&id, measurement);
        assert_eq!(parse_subprocess_benchmark(&payload).unwrap(), (id, measurement));
        assert!(parse_subprocess_benchmark("bad\t3\t17\t3400").is_err());
        assert!(parse_subprocess_benchmark(&format!("{}\t3\t0\t3400", "ab".repeat(16))).is_err());
        assert!(parse_subprocess_benchmark(&format!("{}\t3\t17\t3400\textra", "ab".repeat(16))).is_err());
    }
}

fn print_benchmark_records(target: &str, benchmarks: &[DirectBenchmarkRecord]) {
    for benchmark in benchmarks {
        println!(
            "  BENCH {target}::{}::{}: {} ns/iter ({} measured, {} warmup, {} ns total) [{}]",
            benchmark.suite,
            benchmark.case,
            benchmark.measurement.nanoseconds_per_iteration(),
            benchmark.measurement.measured_iterations,
            benchmark.measurement.warmup_iterations,
            benchmark.measurement.elapsed_nanoseconds,
            benchmark.test_id,
        );
    }
}

fn effective_v2_timeout(host: Option<std::time::Duration>, policy_nanoseconds: Option<u64>) -> Option<std::time::Duration> {
    let policy = policy_nanoseconds.map(std::time::Duration::from_nanos);
    match (host, policy) {
        (Some(host), Some(policy)) => Some(host.min(policy)),
        (Some(host), None) => Some(host),
        (None, Some(policy)) => Some(policy),
        (None, None) => None,
    }
}

fn direct_host_variables(
    base_variables: &std::collections::BTreeMap<String, String>,
    prepared: Option<&telos_core::modules::PreparedDirectTestEntry>,
) -> std::collections::BTreeMap<String, String> {
    let mut variables = base_variables.clone();
    variables.insert("ARCHON_TEST_DIRECT".to_string(), "1".to_string());
    if let Some(prepared) = prepared {
        variables.insert("ARCHON_TEST_ID".to_string(), prepared.entry.test_id.to_hex());
        variables.insert("ARCHON_TEST_ORDINAL".to_string(), prepared.ordinal.to_string());
        variables.insert("ARCHON_TEST_INSTANCE_SEED".to_string(), prepared.seed.to_string());
    }
    variables
}

fn invoke_v2_entry_in_vm(
    vm: &mut telos_core::vm::VM,
    loaded: &telos_core::modules::LoadedPackageArtifact,
    prepared: &telos_core::modules::PreparedDirectTestEntry,
    run_identity: &str,
    base_variables: &std::collections::BTreeMap<String, String>,
    effective_timeout: Option<std::time::Duration>,
    on_event: &mut dyn FnMut(&EventRecord),
) -> (Vec<CaseRecord>, CaseStatus, bool, Option<telos_core::modules::DirectBenchmarkMeasurement>) {
    vm.set_host_variables(direct_host_variables(base_variables, Some(prepared)));

    // Direct entries use structured event capture only. Legacy sentinel-shaped
    // stdout must remain ordinary guest output and cannot manufacture cases.
    // One channel is retained by the host for lifecycle boundaries; a sibling
    // is installed in the VM for guest progress/attachment events.
    let sink = HarnessSink::direct(std::io::stdout());
    let handle = sink.handle();
    let clock = crate::supervise::CaseClock::default();
    let mut lifecycle = sink.event_channel().with_clock(clock.clone());
    let guest_events = sink.event_channel();
    vm.set_output(Box::new(sink));
    vm.set_host_event_sink(Box::new(guest_events));

    let cancellation = telos_core::vm::execution_control::ExecutionCancellation::new();
    let entry = &prepared.entry;
    vm.set_execution_control(Default::default(), cancellation.clone());

    // Keep installation and its heap baseline identical in the two arms.
    // Only a fresh VM with no host or registration deadline can opt out.
    #[cfg(feature = "runtime-bench-driver")]
    if entry.kind == telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench
        && effective_timeout.is_none()
        && entry.timeout_nanoseconds.is_none()
        && matches!(
            entry.isolation,
            None | Some(telos_compiler_artifact::test_catalog_v2::TestIsolationV2::VirtualMachine)
        )
    {
        match std::env::var("ARCHON_BENCH_CONTROL").as_deref() {
            Ok("unrestricted") => {
                vm.clear_execution_control();
                eprintln!("BENCH_CONTROL unrestricted {}", entry.test_id.to_hex());
            }
            Ok("supervised") => eprintln!("BENCH_CONTROL supervised {}", entry.test_id.to_hex()),
            _ => {}
        }
    }

    let suite = entry.suite.clone().unwrap_or_else(|| entry.module.clone());
    let case = format!("{}::{}", entry.owner, entry.selector);
    let started = EventRecord {
        kind: EventKind::TestStarted,
        run: run_identity.to_string(),
        test_id: Some(entry.test_id.to_hex()),
        suite: suite.clone(),
        case: case.clone(),
        ordinal: prepared.ordinal,
        detail: String::new(),
    };
    on_event(&started);
    lifecycle.record(started);

    let watchdog = effective_timeout.map(|limit| crate::supervise::Watchdog::spawn(clock.clone(), cancellation, limit));
    let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| loaded.execute_direct_test_entry(vm, prepared)));
    let timed_out = watchdog.is_some_and(crate::supervise::Watchdog::finish);
    let observed_events = handle.events();
    let expected_test_id = entry.test_id.to_hex();
    let protocol_error = handle
        .protocol_errors()
        .into_iter()
        .next()
        .or_else(|| crate::harness::validate_direct_event_prefix(&observed_events, run_identity, &expected_test_id, prepared.ordinal, &suite, &case).err())
        .or_else(|| {
            (observed_events.len() != 1)
                .then(|| "direct test body emitted a test lifecycle event; lifecycle boundaries are owned by the direct-entry host".to_string())
        });

    let (status, benchmark) = if timed_out {
        let detail = effective_timeout
            .map(|limit| format!("body after {}s", limit.as_secs_f64()))
            .unwrap_or_else(|| "body".into());
        (CaseStatus::TimedOut(detail), None)
    } else if let Some(error) = protocol_error {
        (CaseStatus::Crashed(format!("test event protocol failure: {error}")), None)
    } else {
        match attempt {
            Ok(Ok(telos_core::modules::DirectTestExecutionOutput::Completed)) => (CaseStatus::Pass, None),
            Ok(Ok(telos_core::modules::DirectTestExecutionOutput::Benchmark(measurement))) => (CaseStatus::Pass, Some(measurement)),
            Ok(Err(telos_core::error::VmDriveError::Guest(error))) => (CaseStatus::Fail(format!("{error:?}")), None),
            Ok(Err(telos_core::error::VmDriveError::Resource(telos_core::error::VmResourceTermination::Cancelled))) => {
                (CaseStatus::Cancelled("cancelled by host".into()), None)
            }
            Ok(Err(telos_core::error::VmDriveError::Resource(error))) => (CaseStatus::Crashed(format!("host-failure: {error}")), None),
            Ok(Err(telos_core::error::VmDriveError::Fatal(error))) => (CaseStatus::Crashed(format!("abort: {error}")), None),
            Err(payload) => {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|text| text.to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "non-string panic".to_string());
                (CaseStatus::Crashed(format!("panic: {message}")), None)
            }
        }
    };

    let (kind, detail) = match &status {
        CaseStatus::Pass => (EventKind::Passed, String::new()),
        CaseStatus::Fail(detail) => (EventKind::Failed, detail.clone()),
        CaseStatus::Skip(detail) => (EventKind::Skipped, detail.clone()),
        CaseStatus::TimedOut(detail) => (EventKind::TimedOut, detail.clone()),
        CaseStatus::Crashed(detail) => (EventKind::Crashed, detail.clone()),
        CaseStatus::Cancelled(detail) => (EventKind::Cancelled, detail.clone()),
    };
    let terminal = EventRecord {
        kind,
        run: run_identity.to_string(),
        test_id: Some(entry.test_id.to_hex()),
        suite,
        case,
        ordinal: prepared.ordinal,
        detail,
    };
    let terminal_record = terminal.case_record().expect("direct terminal lifecycle event always produces one case record");
    on_event(&terminal);
    lifecycle.record(terminal);
    let vm_healthy = !timed_out && matches!(status, CaseStatus::Pass | CaseStatus::Fail(_));

    // Direct execution has exactly one host-authoritative outcome per planned
    // TestInstance. Guest events may contribute diagnostics/progress, but even
    // a malformed or spoofed guest terminal must never create a second result.
    (vec![terminal_record], status, vm_healthy, benchmark)
}

fn dispatch_internal_run_v2_entry(args: InternalRunV2EntryArgs) -> Result<(), ArchonError> {
    use std::io::Write as _;

    let limits = telos_compiler_artifact::limits::ValidationLimits::default();
    let universe = telos_core::modules::canonical_artifact::load_universe_telosc(&args.universe, &limits)
        .map_err(|error| ArchonError::Run(format!("universe `{}`: {error}", args.universe.display())))?;
    let loaded = load_package_telosc(&args.artifact, &universe, &args.dependencies, &limits)
        .map_err(|error| ArchonError::Run(format!("artifact `{}`: {error}", args.artifact.display())))?;
    let catalog = loaded
        .test_catalog_v2()
        .ok_or_else(|| ArchonError::Run(format!("artifact `{}` has no V2 test catalog", args.artifact.display())))?;
    if catalog.artifact_identity.to_hex() != args.artifact_identity.to_ascii_lowercase() {
        return Err(ArchonError::Run("stale subprocess test entry plan: artifact identity mismatch".into()));
    }
    let entry = catalog
        .registrations
        .iter()
        .find(|row| row.test_id.to_hex() == args.test_id.to_ascii_lowercase() && row.entry_id.to_hex() == args.entry_id.to_ascii_lowercase())
        .cloned()
        .ok_or_else(|| ArchonError::Run("stale subprocess test entry plan: entry missing from artifact".into()))?;
    let request = telos_compiler_artifact::test_catalog_v2::TestExecutionRequestV1 {
        protocol_version: telos_compiler_artifact::test_catalog_v2::TEST_EXECUTION_PROTOCOL_V1,
        run_identity: args.run.clone(),
        artifact_identity: catalog.artifact_identity,
        target_identity: catalog.target.clone(),
        root_seed: args.seed,
        selected: vec![telos_compiler_artifact::test_catalog_v2::SelectedTestEntryRequestV1 {
            stable_test_id: entry.test_id,
            test_entry_id: entry.entry_id,
            ordinal: args.ordinal,
        }],
    };
    let prepared_execution = loaded
        .prepare_direct_test_execution(&request)
        .map_err(|error| ArchonError::Run(format!("test protocol validation failed: {error}")))?;
    let prepared = prepared_execution
        .entries
        .first()
        .ok_or_else(|| ArchonError::Run("test execution request produced no entry".into()))?;

    let base_variables: std::collections::BTreeMap<String, String> = std::env::vars().collect();
    let mut vm = universe
        .new_vm()
        .map_err(|error| ArchonError::Run(format!("subprocess VM initialization failed: {error:?}")))?;
    vm.set_host_variables(direct_host_variables(&base_variables, Some(prepared)));
    loaded
        .install_into(&mut vm)
        .map_err(|error| ArchonError::Run(format!("subprocess artifact installation failed: {error:?}")))?;

    let mut emit = |event: &EventRecord| {
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(stderr, "{SUBPROCESS_V2_EVENT_PREFIX}{}", crate::harness::encode_event(event));
        let _ = stderr.flush();
    };
    let (_, _, _, benchmark) = invoke_v2_entry_in_vm(&mut vm, &loaded, prepared, &args.run, &base_variables, None, &mut emit);
    if let Some(measurement) = benchmark {
        let mut stderr = std::io::stderr().lock();
        let payload = encode_subprocess_benchmark(&prepared.entry.test_id.to_hex(), measurement);
        let _ = writeln!(stderr, "{SUBPROCESS_V2_BENCHMARK_PREFIX}{payload}");
        let _ = stderr.flush();
    }
    Ok(())
}

struct DirectSubprocessResult {
    records: Vec<CaseRecord>,
    benchmark: Option<telos_core::modules::DirectBenchmarkMeasurement>,
}

fn run_v2_entry_subprocess(
    toolchain: &Toolchain,
    artifact: &Path,
    dependencies: &[PathBuf],
    artifact_identity: telos_compiler_artifact::test_catalog_v2::ArtifactIdentity,
    prepared: &telos_core::modules::PreparedDirectTestEntry,
    run_identity: &str,
    root_seed: i64,
    base_variables: &std::collections::BTreeMap<String, String>,
    effective_timeout: Option<std::time::Duration>,
) -> Result<DirectSubprocessResult, String> {
    use std::io::{BufRead as _, BufReader, Read as _, Write as _};
    use std::process::Stdio;

    let entry = &prepared.entry;
    let exe = toolchain.archon_executable()?;
    let mut command = std::process::Command::new(exe);
    command
        .arg("__run-v2-entry")
        .arg("--universe")
        .arg(&toolchain.universe_authority.path)
        .arg("--artifact")
        .arg(artifact)
        .arg("--artifact-identity")
        .arg(artifact_identity.to_hex())
        .arg("--test-id")
        .arg(entry.test_id.to_hex())
        .arg("--entry-id")
        .arg(entry.entry_id.to_hex())
        .arg("--run")
        .arg(run_identity)
        .arg("--seed")
        .arg(root_seed.to_string())
        .arg("--ordinal")
        .arg(prepared.ordinal.to_string());
    for dep in dependencies {
        command.arg("--dep").arg(dep);
    }
    command.envs(base_variables);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = command
        .spawn()
        .map_err(|error| format!("failed to spawn subprocess isolation worker: {error}"))?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let stdout_thread = std::thread::spawn(move || -> Vec<u8> {
        let mut buf = Vec::new();
        if let Some(mut out) = stdout {
            let _ = out.read_to_end(&mut buf);
        }
        buf
    });
    let saw_start_live = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saw_start_reader = std::sync::Arc::clone(&saw_start_live);
    let saw_terminal_live = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saw_terminal_reader = std::sync::Arc::clone(&saw_terminal_live);
    let stderr_thread = std::thread::spawn(
        move || -> (
            Vec<EventRecord>,
            Vec<(String, telos_core::modules::DirectBenchmarkMeasurement)>,
            Vec<String>,
            Vec<String>,
        ) {
        use std::sync::atomic::Ordering;

        let mut events = Vec::new();
        let mut benchmarks = Vec::new();
        let mut lines = Vec::new();
        let mut protocol_errors = Vec::new();
        if let Some(err) = stderr {
            let reader = BufReader::new(err);
            for line in reader.lines() {
                let line = match line {
                    Ok(line) => line,
                    Err(error) => {
                        protocol_errors.push(format!("failed reading subprocess event stream: {error}"));
                        break;
                    }
                };
                if let Some(payload) = line.strip_prefix(SUBPROCESS_V2_BENCHMARK_PREFIX) {
                    match parse_subprocess_benchmark(payload) {
                        Ok(measurement) => benchmarks.push(measurement),
                        Err(error) => protocol_errors.push(error),
                    }
                } else if let Some(payload) = line.strip_prefix(SUBPROCESS_V2_EVENT_PREFIX) {
                    match crate::harness::parse_event(payload) {
                        Some(event) => {
                            if event.kind == EventKind::TestStarted {
                                saw_start_reader.store(true, Ordering::Release);
                            }
                            if event.kind.is_terminal() {
                                saw_terminal_reader.store(true, Ordering::Release);
                            }
                            events.push(event);
                        }
                        None => protocol_errors.push("malformed subprocess test-event payload".to_string()),
                    }
                } else {
                    lines.push(line);
                }
            }
        }
        (events, benchmarks, lines, protocol_errors)
    });

    let worker_started_at = std::time::Instant::now();
    let mut body_started_at = None;
    let mut terminal_seen_at = None;
    let mut body_timed_out = false;
    let mut startup_timed_out = false;
    let mut post_terminal_timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                use std::sync::atomic::Ordering;

                if body_started_at.is_none() && saw_start_live.load(Ordering::Acquire) {
                    body_started_at = Some(std::time::Instant::now());
                }
                if terminal_seen_at.is_none() && saw_terminal_live.load(Ordering::Acquire) {
                    terminal_seen_at = Some(std::time::Instant::now());
                }
                if let Some(limit) = effective_timeout {
                    let expired = if let Some(terminal) = terminal_seen_at {
                        post_terminal_timed_out = terminal.elapsed() >= limit;
                        post_terminal_timed_out
                    } else if let Some(started) = body_started_at {
                        body_timed_out = started.elapsed() >= limit;
                        body_timed_out
                    } else {
                        startup_timed_out = worker_started_at.elapsed() >= limit;
                        startup_timed_out
                    };
                    if expired {
                        let _ = child.kill();
                        break child.wait().map_err(|error| format!("failed waiting for timed out subprocess: {error}"))?;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(error) => return Err(format!("failed polling subprocess isolation worker: {error}")),
        }
    };

    let stdout_bytes = stdout_thread.join().unwrap_or_default();
    if !stdout_bytes.is_empty() {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(&stdout_bytes);
        let _ = out.flush();
    }
    let (events, benchmark_payloads, stderr_lines, protocol_errors) = stderr_thread.join().unwrap_or_default();

    let suite = entry.suite.clone().unwrap_or_else(|| entry.module.clone());
    let case = format!("{}::{}", entry.owner, entry.selector);
    let saw_start = events.iter().any(|event| event.kind == EventKind::TestStarted);
    if !protocol_errors.is_empty() {
        return Err(format!("test event protocol failure: {}", protocol_errors.join("; ")));
    }
    let expected_test_id = entry.test_id.to_hex();
    crate::harness::validate_direct_event_prefix(&events, run_identity, &expected_test_id, prepared.ordinal, &suite, &case)
        .map_err(|error| format!("test event protocol failure: {error}"))?;
    let benchmark = match benchmark_payloads.as_slice() {
        [] => None,
        [(test_id, measurement)] if test_id == &expected_test_id => Some(*measurement),
        [(_, _)] => {
            return Err("benchmark protocol failure: measurement TestId does not match the selected TestInstance".to_string());
        }
        _ => {
            return Err("benchmark protocol failure: direct entry emitted more than one measurement".to_string());
        }
    };
    let is_benchmark = entry.kind == telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench;
    if !is_benchmark && benchmark.is_some() {
        return Err("benchmark protocol failure: non-benchmark entry emitted a measurement".to_string());
    }
    if startup_timed_out {
        let detail = effective_timeout
            .map(|limit| format!("subprocess did not emit TestStarted within {}s", limit.as_secs_f64()))
            .unwrap_or_else(|| "subprocess timed out before TestStarted".into());
        return Err(detail);
    }
    if post_terminal_timed_out {
        let detail = effective_timeout
            .map(|limit| format!("subprocess did not exit within {}s after its terminal test event", limit.as_secs_f64()))
            .unwrap_or_else(|| "subprocess did not exit after its terminal test event".into());
        return Err(detail);
    }
    if body_timed_out {
        let detail = effective_timeout
            .map(|limit| format!("body after {}s", limit.as_secs_f64()))
            .unwrap_or_else(|| "body".into());
        return Ok(DirectSubprocessResult {
            records: vec![CaseRecord {
                test_id: Some(entry.test_id.to_hex()),
                suite,
                case,
                status: CaseStatus::TimedOut(detail),
            }],
            benchmark: None,
        });
    }
    let records: Vec<CaseRecord> = events.iter().filter_map(EventRecord::case_record).collect();
    if !records.is_empty() {
        if !status.success() {
            return Err(format!("subprocess emitted a terminal test event but exited with status {status}"));
        }
        let passed = records.iter().all(|record| matches!(record.status, CaseStatus::Pass));
        if is_benchmark && passed && benchmark.is_none() {
            return Err("benchmark protocol failure: successful benchmark emitted no measurement".to_string());
        }
        if benchmark.is_some() && !passed {
            return Err("benchmark protocol failure: failed benchmark emitted a measurement".to_string());
        }
        return Ok(DirectSubprocessResult { records, benchmark });
    }
    if saw_start {
        return Ok(DirectSubprocessResult {
            records: vec![CaseRecord {
                test_id: Some(entry.test_id.to_hex()),
                suite,
                case,
                status: CaseStatus::Crashed(format!("subprocess exited with status {status}")),
            }],
            benchmark: None,
        });
    }
    let detail = if stderr_lines.is_empty() {
        format!("subprocess exited with status {status} before starting `{case}`")
    } else {
        stderr_lines.join("\n")
    };
    Err(detail)
}

enum V2DirectPlan {
    Absent,
    Ready {
        loaded: telos_core::modules::LoadedPackageArtifact,
        execution: telos_core::modules::PreparedDirectTestExecution,
        total: usize,
    },
}

// hyp-v1 wire integers are decimal ASCII with an optional leading minus.
// The guest validates the same lexical form before invoking Int.parse.
fn parse_replay_integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn replay_hex_byte_len(text: &str) -> Option<i64> {
    if text.len() % 2 != 0 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    i64::try_from(text.len() / 2).ok()
}

fn validate_replay_choice_item(item: &str) -> bool {
    let fields: Vec<&str> = item.split(':').collect();
    match fields.as_slice() {
        ["i", v, mn, mx, t] => {
            let (Some(v), Some(mn), Some(mx), Some(t)) = (
                parse_replay_integer(v),
                parse_replay_integer(mn),
                parse_replay_integer(mx),
                parse_replay_integer(t),
            ) else {
                return false;
            };
            mn <= v && v <= mx && mn <= t && t <= mx
        }
        ["b", v, t] => matches!(*v, "0" | "1") && matches!(*t, "0" | "1"),
        ["x", v, sz, t] => {
            let (Some(v), Some(sz), Some(t)) = (parse_replay_integer(v), parse_replay_integer(sz), parse_replay_integer(t)) else {
                return false;
            };
            0 <= v && v < sz && 0 <= t && t < sz
        }
        ["y", v, mn, mx, t] => {
            let (Some(v), Some(mn), Some(mx), Some(t)) = (
                replay_hex_byte_len(v),
                parse_replay_integer(mn),
                parse_replay_integer(mx),
                replay_hex_byte_len(t),
            ) else {
                return false;
            };
            0 <= mn && mn <= v && v <= mx && mn <= t && t <= mx
        }
        _ => false,
    }
}

fn parse_replay_test_id(token: &str) -> Result<String, ArchonError> {
    let Some(rest) = token.strip_prefix("hyp-v1-") else {
        return Err(ArchonError::Run(format!(
            "invalid `--replay` token `{token}`: expected `hyp-v1-<test-id>-<choices>`"
        )));
    };
    let Some((test_id_hex, choices)) = rest.split_once('-') else {
        return Err(ArchonError::Run(format!(
            "invalid `--replay` token `{token}`: expected `hyp-v1-<test-id>-<choices>`"
        )));
    };
    if test_id_hex.len() != 32 || !test_id_hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ArchonError::Run(format!(
            "invalid `--replay` token `{token}`: malformed test identity `{test_id_hex}`"
        )));
    }
    if !choices.is_empty() {
        for item in choices.split(';') {
            if !validate_replay_choice_item(item) {
                return Err(ArchonError::Run(format!(
                    "invalid `--replay` token `{token}`: malformed choice payload `{item}`"
                )));
            }
        }
    }
    Ok(test_id_hex.to_ascii_lowercase())
}

#[cfg(test)]
mod replay_wire_tests {
    use super::parse_replay_test_id;

    #[test]
    fn hyp_v1_replay_grammar_and_choice_domains() {
        let id = "0123456789abcdef0123456789abcdef";
        for payload in [
            "",
            "i:-9223372036854775808:-9223372036854775808:9223372036854775807:0",
            "i:-3:-5:2:0;b:1:0;x:2:3:0;y:Ab00:0:2:",
        ] {
            let token = format!("hyp-v1-{}-{payload}", id.to_ascii_uppercase());
            assert_eq!(parse_replay_test_id(&token).unwrap(), id);
        }
        for payload in [
            "i:+1:0:2:0",
            "i:9223372036854775808:0:2:0",
            "i:-9223372036854775809:0:2:0",
            "i:3:0:2:0",
            "i:1:2:0:1",
            "i:1:0:2:3",
            "b:2:0",
            "b:1:false",
            "x:0:0:0",
            "x:-1:2:0",
            "x:1:2:2",
            "y:0:0:2:",
            "y:gg:0:2:",
            "y:aa:2:3:aaaa",
            "y:aa:0:1:aaaa",
            "y::-1:1:",
            "b:1:0;",
            ";b:1:0",
        ] {
            assert!(parse_replay_test_id(&format!("hyp-v1-{id}-{payload}")).is_err(), "{payload}");
        }
        for token in [
            "hyp-v2-0123456789abcdef0123456789abcdef-",
            "hyp-v1-abc-",
            "hyp-v1-0123456789abcdef0123456789abcdef",
        ] {
            assert!(parse_replay_test_id(token).is_err(), "{token}");
        }
    }
}

fn prepare_v2_direct_plan(
    target: &str,
    artifact: &Path,
    dependencies: &[PathBuf],
    request: &WorkspaceTestRequest<'_>,
    is_unit: bool,
    shard_cursor: &mut usize,
    toolchain: &Toolchain,
) -> Result<V2DirectPlan, ArchonError> {
    let loaded = load_package_telosc(artifact, &toolchain.universe, dependencies, &toolchain.limits)
        .map_err(|error| ArchonError::Run(format!("test artifact `{target}`: {error}")))?;
    if loaded.execution_capability() != telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::DirectEntriesV2 {
        if !request.allow_legacy {
            return Ok(V2DirectPlan::Absent);
        }
        if is_unit && loaded.execution_capability() == telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::LegacyHarnessV1 {
            return Ok(V2DirectPlan::Absent);
        }
        if !request.tags.is_empty() {
            return Err(ArchonError::Run(format!(
                "target `{target}` has no V2 test catalog; --tag requires typed static test metadata"
            )));
        }
        if !request.kinds.is_empty() {
            return Err(ArchonError::Run(format!(
                "target `{target}` has no V2 test catalog; --kind requires typed static test metadata"
            )));
        }
        if request.only_failed_ids.is_some() {
            return Err(ArchonError::Run(format!(
                "target `{target}` has no V2 test catalog; --failed requires stable static test identities"
            )));
        }
        if request.changed {
            return Err(ArchonError::Run(format!(
                "target `{target}` has no V2 test catalog; --changed requires artifact-bound V2 target identity"
            )));
        }
        if request.shard.is_some() {
            return Err(ArchonError::Run(format!(
                "target `{target}` has no V2 test catalog; --shard requires deterministic V2 catalog ordering"
            )));
        }
        if request.replay.is_some() {
            return Err(ArchonError::Run(format!(
                "target `{target}` has no V2 test catalog; --replay requires a V2 property registration"
            )));
        }
        return Ok(V2DirectPlan::Absent);
    }
    let Some(catalog) = loaded.test_catalog_v2() else {
        return Ok(V2DirectPlan::Absent);
    };
    let options = crate::test_plan::TestPlanOptions {
        filter: request.filter,
        ids: request.ids,
        tags: request.tags,
        kinds: request.effective_kinds(),
        only_failed_ids: request.only_failed_ids,
        shard: request.shard,
    };
    let plan =
        crate::test_plan::TestPlanV2::build_with_options(catalog, target, &options, shard_cursor).map_err(|error| ArchonError::Run(error.to_string()))?;
    plan.verify_against(catalog).map_err(|error| ArchonError::Run(error.to_string()))?;
    let total = plan.selected.len() + plan.deselected.len();

    for entry in &plan.selected {
        if entry.skip_reason.is_some() {
            continue;
        }
        if matches!(
            entry.kind,
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test
                | telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Example
                | telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench
        ) && entry.parameter_count != 0
        {
            return Err(ArchonError::Run(format!(
                "direct entry `{target}::{}::{}::{}` declares {} parameter(s); nullary registration required",
                entry.module, entry.owner, entry.selector, entry.parameter_count
            )));
        }
    }

    let exec_request = telos_compiler_artifact::test_catalog_v2::TestExecutionRequestV1 {
        protocol_version: telos_compiler_artifact::test_catalog_v2::TEST_EXECUTION_PROTOCOL_V1,
        run_identity: format!("archon:{target}"),
        artifact_identity: catalog.artifact_identity,
        target_identity: catalog.target.clone(),
        root_seed: request.seed.unwrap_or(0),
        selected: plan
            .selected
            .iter()
            .map(|entry| telos_compiler_artifact::test_catalog_v2::SelectedTestEntryRequestV1 {
                stable_test_id: entry.test_id,
                test_entry_id: entry.entry_id,
                ordinal: 0,
            })
            .collect(),
    };
    let execution = loaded
        .prepare_direct_test_execution(&exec_request)
        .map_err(|error| ArchonError::Run(format!("test protocol validation failed for `{target}`: {error}")))?;
    Ok(V2DirectPlan::Ready { loaded, execution, total })
}

fn run_v2_direct_target(
    target: &str,
    artifact: &Path,
    dependencies: &[PathBuf],
    toolchain: &Toolchain,
    loaded: &telos_core::modules::LoadedPackageArtifact,
    execution: &telos_core::modules::PreparedDirectTestExecution,
    root_seed: i64,
    base_variables: &std::collections::BTreeMap<String, String>,
    timeout: Option<std::time::Duration>,
) -> SupervisedTarget {
    let mut records = Vec::with_capacity(execution.entries.len());
    let mut benchmarks = Vec::new();
    let run_identity = base_variables.get("ARCHON_TEST_RUN").cloned().unwrap_or_else(|| execution.run_identity.clone());
    let mut in_process_vm: Option<telos_core::vm::VM> = None;

    for prepared in &execution.entries {
        let entry = &prepared.entry;
        let suite = entry.suite.clone().unwrap_or_else(|| entry.module.clone());
        let case = format!("{}::{}", entry.owner, entry.selector);
        if let Some(reason) = &entry.skip_reason {
            records.push(CaseRecord {
                test_id: Some(entry.test_id.to_hex()),
                suite,
                case,
                status: CaseStatus::Skip(reason.clone()),
            });
            continue;
        }

        let effective_timeout = effective_v2_timeout(timeout, entry.timeout_nanoseconds);
        let isolation = entry
            .isolation
            .unwrap_or(telos_compiler_artifact::test_catalog_v2::TestIsolationV2::VirtualMachine);
        match isolation {
            telos_compiler_artifact::test_catalog_v2::TestIsolationV2::Subprocess => {
                match run_v2_entry_subprocess(
                    toolchain,
                    artifact,
                    dependencies,
                    execution.artifact_identity,
                    prepared,
                    &run_identity,
                    root_seed,
                    base_variables,
                    effective_timeout,
                ) {
                    Ok(outcome) => {
                        records.extend(outcome.records);
                        if let Some(measurement) = outcome.benchmark {
                            benchmarks.push(DirectBenchmarkRecord {
                                test_id: entry.test_id.to_hex(),
                                suite: entry.suite.clone().unwrap_or_else(|| entry.module.clone()),
                                case: format!("{}::{}", entry.owner, entry.selector),
                                measurement,
                            });
                        }
                    }
                    Err(error) => {
                        return SupervisedTarget {
                            records,
                            benchmarks,
                            run: Err(error),
                            restarts: 0,
                        };
                    }
                }
            }
            telos_compiler_artifact::test_catalog_v2::TestIsolationV2::InProcess => {
                let mut vm = match in_process_vm.take() {
                    Some(vm) => vm,
                    None => {
                        let mut vm = match toolchain.universe.new_vm() {
                            Ok(vm) => vm,
                            Err(error) => {
                                return SupervisedTarget {
                                    records,
                                    benchmarks,
                                    run: Err(format!("{error:?}")),
                                    restarts: 0,
                                };
                            }
                        };
                        vm.set_host_variables(direct_host_variables(base_variables, None));
                        if let Err(error) = loaded.install_into(&mut vm) {
                            return SupervisedTarget {
                                records,
                                benchmarks,
                                run: Err(format!("{error:?}")),
                                restarts: 0,
                            };
                        }
                        vm
                    }
                };
                let mut noop = |_event: &EventRecord| {};
                let (entry_records, _status, vm_healthy, benchmark) =
                    invoke_v2_entry_in_vm(&mut vm, loaded, prepared, &run_identity, base_variables, effective_timeout, &mut noop);
                records.extend(entry_records);
                if let Some(measurement) = benchmark {
                    benchmarks.push(DirectBenchmarkRecord {
                        test_id: entry.test_id.to_hex(),
                        suite: entry.suite.clone().unwrap_or_else(|| entry.module.clone()),
                        case: format!("{}::{}", entry.owner, entry.selector),
                        measurement,
                    });
                }
                if vm_healthy {
                    in_process_vm = Some(vm);
                }
            }
            telos_compiler_artifact::test_catalog_v2::TestIsolationV2::VirtualMachine => {
                let mut vm = match toolchain.universe.new_vm() {
                    Ok(vm) => vm,
                    Err(error) => {
                        return SupervisedTarget {
                            records,
                            benchmarks,
                            run: Err(format!("{error:?}")),
                            restarts: 0,
                        };
                    }
                };
                vm.set_host_variables(direct_host_variables(base_variables, None));
                if let Err(error) = loaded.install_into(&mut vm) {
                    return SupervisedTarget {
                        records,
                        benchmarks,
                        run: Err(format!("{error:?}")),
                        restarts: 0,
                    };
                }
                let mut noop = |_event: &EventRecord| {};
                let (entry_records, _status, _healthy, benchmark) =
                    invoke_v2_entry_in_vm(&mut vm, loaded, prepared, &run_identity, base_variables, effective_timeout, &mut noop);
                records.extend(entry_records);
                if let Some(measurement) = benchmark {
                    benchmarks.push(DirectBenchmarkRecord {
                        test_id: entry.test_id.to_hex(),
                        suite: entry.suite.clone().unwrap_or_else(|| entry.module.clone()),
                        case: format!("{}::{}", entry.owner, entry.selector),
                        measurement,
                    });
                }
            }
        }
    }

    let _ = target;
    SupervisedTarget {
        records,
        benchmarks,
        run: Ok(()),
        restarts: 0,
    }
}

/// Runs a test target; when a case times out or kills the VM, records that case as
/// `TimedOut`/`Crashed`/`Cancelled`, excludes it and everything already finished, and
/// restarts the target so the remaining cases still run.
fn run_target_supervised(
    toolchain: &Toolchain,
    artifact: &std::path::Path,
    dependencies: &[PathBuf],
    base_variables: &std::collections::BTreeMap<String, String>,
    timeout: Option<std::time::Duration>,
) -> SupervisedTarget {
    use crate::supervise::{CaseClock, RunFailure, Watchdog, encode_exclude, in_flight, terminal_for};
    let mut excluded: Vec<String> = Vec::new();
    let mut records = Vec::new();
    let mut restarts = 0usize;
    loop {
        let mut variables = base_variables.clone();
        if !excluded.is_empty() {
            variables.insert("ARCHON_TEST_EXCLUDE".to_string(), encode_exclude(&excluded));
        }
        let sink = HarnessSink::new(std::io::stdout());
        let handle = sink.handle();
        let clock = CaseClock::default();
        let channel = sink.event_channel().with_clock(clock.clone());
        let cancellation = telos_core::vm::execution_control::ExecutionCancellation::new();
        let watchdog = timeout.map(|limit| Watchdog::spawn(clock.clone(), cancellation.clone(), limit));
        let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_program_supervised(
                toolchain,
                artifact,
                dependencies,
                Some(Box::new(sink)),
                variables,
                telos_core::vm::ProgramLaunchContext::default(),
                Some(Box::new(channel)),
                Some(cancellation),
            )
        }));
        let timed_out = watchdog.is_some_and(Watchdog::finish);
        let protocol_errors = handle.protocol_errors();
        if !protocol_errors.is_empty() {
            records.extend(handle.records());
            return SupervisedTarget {
                records,
                benchmarks: Vec::new(),
                run: Err(format!("test event protocol failure: {}", protocol_errors.join("; "))),
                restarts,
            };
        }
        let failure = match attempt {
            Ok(Ok(_)) => None,
            Ok(Err(ProgramFailure::Load(error))) => {
                records.extend(handle.records());
                return SupervisedTarget {
                    records,
                    benchmarks: Vec::new(),
                    run: Err(error.to_string()),
                    restarts,
                };
            }
            Ok(Err(ProgramFailure::Drive(error))) => Some(RunFailure::Drive(error)),
            Err(payload) => {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|text| text.to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "non-string panic".to_string());
                Some(RunFailure::Panic(message))
            }
        };
        let events = handle.events();
        records.extend(handle.records());
        let Some(failure) = failure else {
            return SupervisedTarget {
                records,
                benchmarks: Vec::new(),
                run: Ok(()),
                restarts,
            };
        };
        let Some(started) = in_flight(&events) else {
            let message = match &failure {
                RunFailure::Drive(error) => format!("{error:?}"),
                RunFailure::Panic(message) => format!("panic: {message}"),
            };
            return SupervisedTarget {
                records,
                benchmarks: Vec::new(),
                run: Err(message),
                restarts,
            };
        };
        let terminal = terminal_for(started, timed_out, timeout, &failure);
        if let Some(record) = terminal.case_record() {
            records.push(record);
        }
        for event in &events {
            if event.case_record().is_some() || std::ptr::eq(event, started) {
                excluded.push(format!("{}::{}", event.suite, event.case));
            }
        }
        restarts += 1;
    }
}

enum ExecutionIntent<'a> {
    Check,
    Build,
    Run { program_args: &'a [std::ffi::OsString] },
}

fn act(common: &Common, intent: ExecutionIntent<'_>) -> Result<u8, ArchonError> {
    let action = match intent {
        ExecutionIntent::Check => BuildAction::Check,
        ExecutionIntent::Build => BuildAction::Build,
        ExecutionIntent::Run { .. } => BuildAction::Run,
    };
    let launch_context = match intent {
        ExecutionIntent::Run { program_args } => telos_core::vm::ProgramLaunchContext::snapshot_host_env(program_args.iter().cloned()),
        _ => telos_core::vm::ProgramLaunchContext::default(),
    };
    let current_dir = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let context = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonProjectDiscovery, || crate::discovery::discover_context(
        &current_dir,
        common.manifest_path.as_deref()
    )
    .map_err(ArchonError::from),)?;

    match context {
        crate::discovery::InvocationContext::Standalone(_) => {
            let session = Session::open(common)?;
            let manifest = session.manifest();
            let root_manifest = session.graph.nodes[session.graph.root()].root_dir.join(discovery::MANIFEST_NAME);
            if is_canonical_universe_manifest(&root_manifest) {
                match action {
                    BuildAction::Check => {
                        telos_core::modules::canonical_universe_program().map_err(|error| ArchonError::CanonicalUniverse(error.to_string()))?;
                        println!("checked {} {}: no errors", manifest.package.name, manifest.package.version);
                        return Ok(0);
                    }
                    BuildAction::Build => {
                        let artifact = build_canonical_universe_artifact(&session)?;
                        println!("built {} {} -> {}", manifest.package.name, manifest.package.version, artifact.display());
                        return Ok(0);
                    }
                    BuildAction::Run | BuildAction::Test | BuildAction::Bench => {}
                }
            }
            let package_root = session.graph.nodes[session.graph.root()].root_dir.clone();
            let target = match explicit_target(manifest, common, &package_root)? {
                Some(target) => target,
                None => match action {
                    BuildAction::Run => target::select_run_target(manifest, common.bin.as_deref())?,
                    _ => target::select_build_target(manifest, common.bin.as_deref())?,
                },
            };
            let mut builder = session.builder();
            let outcome = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonRootAction, || {
                let request = RootRequest { action, target };
                // Experimental: actual executable emission diagnostics are
                // not yet proven equivalent. Never change the default route.
                if action == BuildAction::Check && std::env::var_os("TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS").as_deref() == Some(std::ffi::OsStr::new("1"))
                {
                    builder.run_with_compiler_only_dependencies(&request)
                } else {
                    builder.run(&request)
                }
                .map_err(ArchonError::Build)
            },)?;
            let name = &manifest.package.name;
            match (action, &outcome.artifact) {
                (BuildAction::Check, _) => println!("checked {name} {}: no errors", manifest.package.version),
                (BuildAction::Run, Some(artifact)) => {
                    let status = match run_program(
                        &session.toolchain,
                        artifact,
                        &outcome.dependency_artifacts,
                        None,
                        Default::default(),
                        launch_context,
                    )? {
                        telos_core::error::VmExecutionOutcome::Completed(()) => 0,
                        telos_core::error::VmExecutionOutcome::Exit(status) => status.code(),
                    };
                    return Ok(status);
                }
                (_, Some(artifact)) => println!("built {name} {} -> {}", manifest.package.version, artifact.display()),
                (_, None) => {}
            }
            Ok(0)
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let is_single = matches!(action, BuildAction::Run);
            let selected_member_ids = crate::discovery::resolve_selection(&context, common.package.as_deref(), common.workspace, &common.exclude, is_single)?;
            if selected_member_ids.is_empty() {
                return Ok(0);
            }

            // An explicit canonical Universe member selected from this
            // repository's workspace must take the same compiler-owned path as
            // a standalone Universe checkout. Treating it as an ordinary
            // workspace package would load the toolchain Universe as an
            // external dependency and then analyze the same canonical source a
            // second time, producing self-override and Universe-authority
            // diagnostics.
            if let Some(member) = selected_canonical_universe_member(workspace, &selected_member_ids) {
                match action {
                    BuildAction::Check => {
                        telos_core::modules::canonical_universe_program().map_err(|error| ArchonError::CanonicalUniverse(error.to_string()))?;
                        println!("checked {} {}: no errors", member.manifest.package.name, member.manifest.package.version);
                        return Ok(0);
                    }
                    BuildAction::Build => {
                        let output_dir = common
                            .target_dir
                            .clone()
                            .unwrap_or_else(|| member.canonical_root.join(".telos").join("build").join("debug"));
                        let package_name = member.manifest.package.name.to_string();
                        let package_version = member.manifest.package.version.to_string();
                        let artifact = build_canonical_universe_artifact_at(&member.canonical_root, &output_dir, &package_name, &package_version)?;
                        println!(
                            "built {} {} -> {}",
                            member.manifest.package.name,
                            member.manifest.package.version,
                            artifact.display()
                        );
                        return Ok(0);
                    }
                    BuildAction::Run | BuildAction::Test | BuildAction::Bench => {}
                }
            }

            let reg_manager = build_registry_manager(common.registry.as_deref())?;
            let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir)
                .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;
            let policy = crate::resolve::ResolvePolicy {
                locked: common.locked,
                offline: common.offline,
                unlock: std::collections::BTreeSet::new(),
            };
            let root_manifest_ref = &workspace.members[0].manifest;
            let req = crate::resolve::ResolveRequest {
                root_dir: &workspace.root_dir,
                manifest_path: &workspace.manifest_path,
                root_manifest: root_manifest_ref,
                workspace: Some(workspace),
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonDependencyResolution, || {
                crate::resolve::resolve_project_graph(&req).map_err(|e| match e {
                    crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                    other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
                })
            },)?;

            if !common.locked && res.changes.lockfile_changed {
                if let Some(candidate_lock) = &res.lockfile {
                    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
                    let s = candidate_lock.render();
                    tx.apply_lockfile_commit(
                        workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME),
                        crate::tx::LockfileCommit::Modified(s.as_bytes()),
                    );
                    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;
                }
            }

            let toolchain_dir = Toolchain::select(common.toolchain.as_deref(), std::env::var_os(TOOLCHAIN_ENV).map(PathBuf::from))?;
            let toolchain = Toolchain::load(&toolchain_dir)?;

            let op_mode = match action {
                BuildAction::Check => crate::scheduler::WorkspaceOperation::Check,
                BuildAction::Test => crate::scheduler::WorkspaceOperation::Test,
                BuildAction::Bench => crate::scheduler::WorkspaceOperation::Bench,
                _ => crate::scheduler::WorkspaceOperation::Build,
            };
            let required_libs =
                crate::scheduler::WorkspaceBuildExecutor::compute_required_libraries_for_graph(&res.graph.resolved, &selected_member_ids, op_mode);
            let mut nodes_to_realize = required_libs.clone();
            for &m_id in &selected_member_ids {
                let node_id = res.graph.resolved.member_roots[&m_id];
                if !nodes_to_realize.contains(&node_id) {
                    nodes_to_realize.push(node_id);
                }
            }
            let realized = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonWorkspaceRealization, || crate::realize::realize_nodes(
                &res.graph.resolved,
                &nodes_to_realize,
                &reg_manager,
                &cache,
                common.offline
            )
            .map_err(ArchonError::from),)?;
            // Check needs the same frozen dependencies as build; compiling them
            // here, once, keeps a library shared by several members from being
            // frozen again for each of them.
            let jobs = common.jobs.unwrap_or(0);
            let output_dir = common
                .target_dir
                .clone()
                .unwrap_or_else(|| workspace.root_dir.join(".telos").join("build").join("debug"));
            let scheduler = crate::scheduler::WorkspaceBuildExecutor::new(&toolchain, res.graph.resolved.clone(), realized, workspace, jobs, output_dir);
            let built_libs = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonDependencyBuild, || scheduler
                .compile_libraries(&required_libs),)?;
            for (node_id, built_pkg) in &built_libs {
                let lib = &res.graph.nodes[node_id.index()].manifest.package;
                println!("compiled {} {} -> {}", lib.name, lib.version, built_pkg.artifact.display());
            }

            for &m_id in &selected_member_ids {
                let node_id = res.graph.resolved.member_roots[&m_id];
                let member_graph = res.graph.clone().with_root(node_id.index());
                let member = &workspace.members[m_id.0 as usize];
                let member_output_dir = common
                    .target_dir
                    .clone()
                    .unwrap_or_else(|| member.canonical_root.join(".telos").join("build").join("debug"));
                let mut builder = Builder::new(&toolchain, &member_graph, member_output_dir);
                for (dep_node_id, built_pkg) in &built_libs {
                    builder.inject_built_package(dep_node_id.index(), built_pkg.clone());
                }
                let target = match explicit_target(&member.manifest, common, &member.canonical_root)? {
                    Some(target) => target,
                    None => match action {
                        BuildAction::Run => target::select_run_target(&member.manifest, common.bin.as_deref())?,
                        _ => target::select_build_target(&member.manifest, common.bin.as_deref())?,
                    },
                };
                let outcome = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonRootAction, || builder
                    .run(&RootRequest { action, target })
                    .map_err(ArchonError::Build),)?;
                let name = &member.manifest.package.name;
                match (action, &outcome.artifact) {
                    (BuildAction::Check, _) => println!("checked {name} {}: no errors", member.manifest.package.version),
                    (BuildAction::Run, Some(artifact)) => {
                        let status = match run_program(
                            &toolchain,
                            artifact,
                            &outcome.dependency_artifacts,
                            None,
                            Default::default(),
                            launch_context.clone(),
                        )? {
                            telos_core::error::VmExecutionOutcome::Completed(()) => 0,
                            telos_core::error::VmExecutionOutcome::Exit(status) => status.code(),
                        };
                        if status != 0 {
                            return Ok(status);
                        }
                    }
                    (_, Some(artifact)) => println!("built {name} {} -> {}", member.manifest.package.version, artifact.display()),
                    (_, None) => {}
                }
            }
            Ok(0)
        }
    }
}

#[derive(Clone, Copy)]
struct WorkspaceTestRequest<'a> {
    lane: TestLaneArg,
    lib: bool,
    bin: Option<&'a str>,
    tests: bool,
    target: Option<&'a str>,
    filter: Option<&'a str>,
    no_run: bool,
    seed: Option<i64>,
    list: bool,
    catalog: bool,
    ids: &'a [String],
    tags: &'a [String],
    kinds: &'a [telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2],
    default_kinds: &'a [telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2],
    allow_legacy: bool,
    replay: Option<&'a str>,
    only_failed_ids: Option<&'a std::collections::BTreeSet<String>>,
    changed: bool,
    shard: Option<crate::test_plan::TestShardSpec>,
    timeout: Option<std::time::Duration>,
    operation_label: &'a str,
}

const TEST_STATE_SCHEMA_V2: u32 = 2;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TestStateStore {
    schema_version: u32,
    failed_ids: std::collections::BTreeSet<String>,
    passed_artifacts: std::collections::BTreeMap<String, String>,
}

impl Default for TestStateStore {
    fn default() -> Self {
        Self {
            schema_version: TEST_STATE_SCHEMA_V2,
            failed_ids: std::collections::BTreeSet::new(),
            passed_artifacts: std::collections::BTreeMap::new(),
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyTestStateStoreV1 {
    failed_ids: std::collections::BTreeSet<String>,
    passed_artifacts: std::collections::BTreeMap<String, String>,
}

impl TestStateStore {
    fn load(state_dir: &Path) -> Self {
        let path = state_dir.join("state-v2.json");
        match std::fs::read(&path) {
            Ok(bytes) => {
                return match serde_json::from_slice::<Self>(&bytes) {
                    Ok(state) if state.schema_version == TEST_STATE_SCHEMA_V2 => state,
                    Ok(state) => {
                        eprintln!("warning: ignoring unsupported test state schema {} in {}", state.schema_version, path.display());
                        Self::default()
                    }
                    Err(error) => {
                        eprintln!("warning: ignoring corrupt test state {}: {error}", path.display());
                        Self::default()
                    }
                };
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                eprintln!("warning: cannot read test state {}: {error}", path.display());
                return Self::default();
            }
        }

        // V1 did not version its payload and keyed passed-artifact history by
        // presentation labels. Failed StableTestIds are safe to migrate; the
        // old target cache is deliberately discarded so --changed cannot reuse
        // an ambiguous legacy key.
        let legacy_path = state_dir.join("state-v1.json");
        match std::fs::read(&legacy_path) {
            Ok(bytes) => match serde_json::from_slice::<LegacyTestStateStoreV1>(&bytes) {
                Ok(legacy) => {
                    let _ = legacy.passed_artifacts;
                    Self {
                        failed_ids: legacy.failed_ids,
                        ..Self::default()
                    }
                }
                Err(error) => {
                    eprintln!("warning: ignoring corrupt legacy test state {}: {error}", legacy_path.display());
                    Self::default()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                eprintln!("warning: cannot read legacy test state {}: {error}", legacy_path.display());
                Self::default()
            }
        }
    }

    fn save(&self, state_dir: &Path) {
        if let Err(error) = std::fs::create_dir_all(state_dir) {
            eprintln!("warning: cannot create test state directory {}: {error}", state_dir.display());
            return;
        }
        let bytes = match serde_json::to_vec_pretty(self) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("warning: cannot serialize test state: {error}");
                return;
            }
        };
        let path = state_dir.join("state-v2.json");
        let tmp = state_dir.join("state-v2.json.tmp");
        if let Err(error) = std::fs::write(&tmp, bytes) {
            eprintln!("warning: cannot write test state {}: {error}", tmp.display());
            return;
        }
        if let Err(error) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            eprintln!("warning: cannot atomically publish test state {}: {error}", path.display());
        }
    }
}

impl WorkspaceTestRequest<'_> {
    fn effective_kinds(&self) -> &[telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2] {
        if self.kinds.is_empty() { self.default_kinds } else { self.kinds }
    }

    fn has_runtime_targets(&self, manifest: &Manifest, package_root: &Path) -> Result<bool, ArchonError> {
        matches!(self.lane, TestLaneArg::Runtime | TestLaneArg::All)
            .then(|| {
                if self.target.is_some() || self.lib || self.bin.is_some() {
                    Ok(true)
                } else {
                    manifest
                        .test_topology(package_root)
                        .map(|topology| {
                            if self.tests {
                                !topology.integration_targets.is_empty()
                            } else {
                                !topology.unit_variants.is_empty() || !topology.integration_targets.is_empty()
                            }
                        })
                        .map_err(|error| ArchonError::Run(error.to_string()))
                }
            })
            .unwrap_or(Ok(false))
    }
}

fn test_state_target_key(manifest: &Manifest, target: &target::SelectedBuildTarget, execution_domain: &str) -> String {
    let package = format!("{}@{}", manifest.package.name, manifest.package.version);
    let target_key = match &target.requested {
        telos_core::toolchain::RequestedTarget::LibraryUnit | telos_core::toolchain::RequestedTarget::Library => {
            format!("{package}::lib")
        }
        telos_core::toolchain::RequestedTarget::BinaryUnit(name) | telos_core::toolchain::RequestedTarget::Binary(name) => {
            format!("{package}::bin:{}", name.0)
        }
        telos_core::toolchain::RequestedTarget::Test(name) => format!("{package}::test:{}", name.0),
        telos_core::toolchain::RequestedTarget::Example(name) => format!("{package}::example:{}", name.0),
        telos_core::toolchain::RequestedTarget::Bench(name) => format!("{package}::bench:{}", name.0),
        telos_core::toolchain::RequestedTarget::Package => format!("{package}::package"),
    };
    format!("{target_key}::domain:{execution_domain}")
}

fn test_target_label(target: &target::SelectedBuildTarget) -> String {
    match &target.requested {
        telos_core::toolchain::RequestedTarget::LibraryUnit => "lib".to_string(),
        telos_core::toolchain::RequestedTarget::BinaryUnit(name) => format!("bin:{}", name.0),
        _ => target.id.name.clone(),
    }
}

fn test_target_display_prefix(manifest: &Manifest, target: &target::SelectedBuildTarget) -> String {
    let package = manifest.package.name.spelling();
    match &target.requested {
        telos_core::toolchain::RequestedTarget::LibraryUnit | telos_core::toolchain::RequestedTarget::Library => format!("{package}::lib"),
        telos_core::toolchain::RequestedTarget::BinaryUnit(name) | telos_core::toolchain::RequestedTarget::Binary(name) => {
            format!("{package}::bin:{}", name.0)
        }
        telos_core::toolchain::RequestedTarget::Test(name) => format!("{package}::test:{}", name.0),
        telos_core::toolchain::RequestedTarget::Example(name) => format!("{package}::example:{}", name.0),
        telos_core::toolchain::RequestedTarget::Bench(name) => format!("{package}::bench:{}", name.0),
        telos_core::toolchain::RequestedTarget::Package => format!("{package}::package"),
    }
}

struct CatalogedV1Target {
    target_id: target::TargetId,
    name: String,
    display_prefix: String,
    artifact: PathBuf,
    dependency_artifacts: Vec<PathBuf>,
    is_unit: bool,
    explicit_unit: bool,
    capability: telos_compiler_artifact::test_catalog_v2::TestExecutionCapability,
    v1_catalog: Option<telos_compiler_artifact::test_catalog::TestCatalogSectionV1>,
}

struct CatalogedV2Target {
    package_name: String,
    package_version: String,
    target_id: target::TargetId,
    name: String,
    display_prefix: String,
    state_target: String,
    artifact: PathBuf,
    dependency_artifacts: Vec<PathBuf>,
    loaded: telos_core::modules::LoadedPackageArtifact,
    catalog: telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2,
}

impl CatalogedV2Target {
    fn is_unchanged(&self, request: &WorkspaceTestRequest<'_>, state: &TestStateStore) -> bool {
        request.changed && state.passed_artifacts.get(&self.state_target).map(String::as_str) == Some(self.catalog.artifact_identity.to_hex().as_str())
    }

    fn select(&self, request: &WorkspaceTestRequest<'_>, shard_cursor: &mut usize) -> Result<crate::test_plan::TestPlanV2, ArchonError> {
        let present: std::collections::BTreeSet<String> = self.catalog.registrations.iter().map(|entry| entry.test_id.to_hex()).collect();
        let target_ids: Vec<String> = request.ids.iter().filter(|id| present.contains(&id.to_ascii_lowercase())).cloned().collect();
        if !request.ids.is_empty() && target_ids.is_empty() {
            return Ok(crate::test_plan::TestPlanV2 {
                target: self.catalog.target.clone(),
                artifact_identity: self.catalog.artifact_identity,
                selected: Vec::new(),
                deselected: self.catalog.registrations.clone(),
            });
        }
        let options = crate::test_plan::TestPlanOptions {
            filter: request.filter,
            ids: &target_ids,
            tags: request.tags,
            kinds: request.effective_kinds(),
            only_failed_ids: request.only_failed_ids,
            shard: request.shard,
        };
        let plan = crate::test_plan::TestPlanV2::build_with_options(&self.catalog, &self.display_prefix, &options, shard_cursor)
            .map_err(|error| ArchonError::Run(error.to_string()))?;
        plan.verify_against(&self.catalog).map_err(|error| ArchonError::Run(error.to_string()))?;
        Ok(plan)
    }
}

impl CatalogedV1Target {
    fn is_empty_unit(&self) -> bool {
        self.is_unit && self.capability == telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::LegacyHarnessV1
    }

    // Inspection and execution must reject unsupported legacy selectors before
    // rendering anything or invoking a reflective legacy harness.
    fn validate_selection(&self, request: &WorkspaceTestRequest<'_>) -> Result<(), ArchonError> {
        if !request.allow_legacy || self.is_empty_unit() {
            return Ok(());
        }
        let unsupported = if request.only_failed_ids.is_some() {
            Some("--failed requires stable static test identities")
        } else if !request.tags.is_empty() {
            Some("--tag requires typed static test metadata")
        } else if !request.kinds.is_empty() {
            Some("--kind requires typed static test metadata")
        } else if request.changed {
            Some("--changed requires artifact-bound V2 target identity")
        } else if request.shard.is_some() {
            Some("--shard requires deterministic V2 catalog ordering")
        } else if request.replay.is_some() {
            Some("--replay requires a V2 property registration")
        } else {
            None
        };
        if let Some(reason) = unsupported {
            return Err(ArchonError::Run(format!("target `{}` has no V2 test catalog; {reason}", self.display_prefix)));
        }
        if !request.ids.is_empty() && self.v1_catalog.is_none() {
            return Err(ArchonError::Run(crate::test_plan::PlanError::NoCatalog(self.name.clone()).to_string()));
        }
        Ok(())
    }
}

enum CatalogedRuntimeTarget {
    V2(CatalogedV2Target),
    V1(CatalogedV1Target),
}

#[allow(dead_code)]
struct CatalogedPackage {
    package_name: String,
    package_version: String,
    package_root: PathBuf,
    has_runtime: bool,
    runtime_targets: Vec<CatalogedRuntimeTarget>,
    source_fixtures: Vec<crate::source_test::fixture::DiscoveredFixture>,
}

/// Phase 1 workspace/package test catalog: resolves, builds, and inspects all
/// targets and source fixtures without selecting, filtering, sharding,
/// executing any test bodies, or mutating persistent test history.
#[derive(Default)]
struct WorkspaceTestCatalog {
    packages: Vec<CatalogedPackage>,
    saw_catalog: bool,
    first_uncataloged_target: Option<String>,
    known_ids: std::collections::BTreeSet<String>,
}

#[allow(dead_code)]
struct PlannedV2Target {
    package_name: String,
    package_version: String,
    target_id: target::TargetId,
    name: String,
    display_prefix: String,
    state_target: String,
    artifact: PathBuf,
    dependency_artifacts: Vec<PathBuf>,
    artifact_identity: telos_compiler_artifact::test_catalog_v2::ArtifactIdentity,
    loaded: telos_core::modules::LoadedPackageArtifact,
    execution: telos_core::modules::PreparedDirectTestExecution,
    total: usize,
    base_variables: std::collections::BTreeMap<String, String>,
    record_passed_artifact: bool,
}

#[allow(dead_code)]
struct PlannedLegacyTarget {
    target_id: target::TargetId,
    name: String,
    display_prefix: String,
    artifact: PathBuf,
    dependency_artifacts: Vec<PathBuf>,
    host_variables: std::collections::BTreeMap<String, String>,
    plan_counts: Option<(usize, usize)>,
    allow_empty_without_filter: bool,
}

#[allow(dead_code)]
enum PlannedRuntimeTarget {
    V2(PlannedV2Target),
    Legacy(PlannedLegacyTarget),
    SkippedUnchanged { name: String, total: usize },
    EmptyUnit { name: String },
}

struct PlannedPackage {
    package_name: String,
    has_runtime: bool,
    runtime_targets: Vec<PlannedRuntimeTarget>,
    source: crate::source_test::PlannedSourceSuite,
}

/// Phase 2 immutable execution plan: all selection, `--changed`, `--failed`,
/// `--id`, `--replay`, `--shard`, and legacy capability checks are resolved
/// before any test executes.
#[allow(dead_code)]
struct WorkspaceTestPlan {
    run_identity: String,
    root_seed: i64,
    packages: Vec<PlannedPackage>,
}

#[derive(Default)]
struct TestRunSummary {
    passed: usize,
    failed: usize,
    crashed: usize,
    state: TestStateStore,
    state_dir: Option<PathBuf>,
}

fn build_v2_target_variables(run_identity: &str, display_prefix: &str, seed: Option<i64>, replay: Option<&str>) -> std::collections::BTreeMap<String, String> {
    let mut host_variables = std::collections::BTreeMap::new();
    host_variables.insert("ARCHON_TEST_RUN".to_string(), format!("{run_identity}:{display_prefix}"));
    if let Some(seed) = seed {
        host_variables.insert("ARCHON_TEST_SEED".to_string(), seed.to_string());
    }
    if let Some(replay) = replay {
        host_variables.insert("ARCHON_TEST_REPLAY".to_string(), replay.to_string());
    }
    host_variables
}

impl WorkspaceTestCatalog {
    fn collect_package(
        &mut self,
        request: &WorkspaceTestRequest<'_>,
        manifest: &Manifest,
        package_root: &Path,
        toolchain: &Toolchain,
        builder: &mut Builder<'_>,
    ) -> Result<(), ArchonError> {
        let targets: Vec<(target::SelectedBuildTarget, bool)> = if !request.has_runtime_targets(manifest, package_root)? {
            Vec::new()
        } else if request.lib {
            let unit = target::unit_library_target(manifest)
                .ok_or_else(|| ArchonError::Run(format!("package `{}` has no `[lib]` target for `--lib`", manifest.package.name)))?;
            vec![(unit, true)]
        } else if let Some(bin_name) = request.bin {
            vec![(target::unit_binary_target(manifest, bin_name)?, true)]
        } else if let Some(name) = request.target {
            vec![(target::select_named_target_at(manifest, TargetKind::Test, name, Some(package_root))?, false)]
        } else {
            let topology = manifest.test_topology(package_root).map_err(|error| ArchonError::Run(error.to_string()))?;
            let mut selected = Vec::new();
            if !request.tests {
                for unit in target::unit_test_targets(manifest) {
                    selected.push((unit, false));
                }
            }
            for declared in &topology.integration_targets {
                selected.push((
                    target::select_named_target_at(manifest, TargetKind::Test, &declared.target.name, Some(package_root))?,
                    false,
                ));
            }
            selected
        };
        let package_name = manifest.package.name.spelling().to_string();
        let package_version = manifest.package.version.to_string();
        let mut has_runtime = targets.iter().any(|(target, explicit_unit)| !target.requested.is_unit_test() || *explicit_unit);
        let mut runtime_targets = Vec::new();
        for (target, explicit_unit) in targets {
            let is_unit = target.requested.is_unit_test();
            let target_id = target.id.clone();
            let name = test_target_label(&target);
            let display_prefix = test_target_display_prefix(manifest, &target);
            let state_target = test_state_target_key(manifest, &target, request.operation_label);
            let action = if request.no_run { BuildAction::Build } else { BuildAction::Test };
            let outcome = builder.run(&RootRequest { action, target })?;
            let Some(artifact) = outcome.artifact else { continue };
            if request.no_run {
                println!("built {} target `{name}` -> {}", request.operation_label, artifact.display());
                continue;
            }

            let loaded = load_package_telosc(&artifact, &toolchain.universe, &outcome.dependency_artifacts, &toolchain.limits)
                .map_err(|error| ArchonError::Run(format!("test artifact `{display_prefix}`: {error}")))?;
            let capability = loaded.execution_capability();
            if capability == telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::DirectEntriesV2
                && let Some(catalog) = loaded.test_catalog_v2().cloned()
            {
                self.saw_catalog = true;
                for entry in &catalog.registrations {
                    self.known_ids.insert(entry.test_id.to_hex().to_ascii_lowercase());
                }
                has_runtime = true;
                runtime_targets.push(CatalogedRuntimeTarget::V2(CatalogedV2Target {
                    package_name: package_name.clone(),
                    package_version: package_version.clone(),
                    target_id,
                    name,
                    display_prefix,
                    state_target,
                    artifact,
                    dependency_artifacts: outcome.dependency_artifacts,
                    loaded,
                    catalog,
                }));
            } else {
                let bytes = std::fs::read(&artifact).map_err(|error| ArchonError::Run(format!("{}: {error}", artifact.display())))?;
                let v1_catalog = telos_compiler_artifact::test_catalog::TestCatalogSectionV1::read_from_artifact(&bytes, &toolchain.limits)
                    .map_err(|error| ArchonError::Run(format!("test catalog of `{display_prefix}`: {error}")))?;
                if let Some(catalog) = &v1_catalog {
                    self.saw_catalog = true;
                    for entry in &catalog.tests {
                        self.known_ids.insert(entry.test_id.to_hex().to_ascii_lowercase());
                    }
                } else if !is_unit && request.allow_legacy && self.first_uncataloged_target.is_none() {
                    self.first_uncataloged_target = Some(name.clone());
                }
                runtime_targets.push(CatalogedRuntimeTarget::V1(CatalogedV1Target {
                    target_id,
                    name,
                    display_prefix,
                    artifact,
                    dependency_artifacts: outcome.dependency_artifacts,
                    is_unit,
                    explicit_unit,
                    capability,
                    v1_catalog,
                }));
            }
        }

        let source_fixtures = if !request.no_run && matches!(request.lane, TestLaneArg::Source | TestLaneArg::All) {
            let discovered = crate::source_test::discover_source_tests(&package_name, &package_version, package_root)
                .map_err(|error| ArchonError::Run(error.to_string()))?;
            for fixture in &discovered {
                self.known_ids.insert(fixture.test_id.stable_id.to_hex().to_ascii_lowercase());
            }
            discovered
        } else {
            Vec::new()
        };
        self.packages.push(CatalogedPackage {
            package_name,
            package_version,
            package_root: package_root.to_path_buf(),
            has_runtime,
            runtime_targets,
            source_fixtures,
        });
        Ok(())
    }

    fn plan(
        self,
        request: &WorkspaceTestRequest<'_>,
        state: &TestStateStore,
        validate_ids: bool,
        limits: &telos_compiler_artifact::limits::ValidationLimits,
        toolchain: &Toolchain,
    ) -> Result<WorkspaceTestPlan, ArchonError> {
        if !request.no_run && validate_ids && !request.ids.is_empty() {
            for id in request.ids {
                if !self.known_ids.contains(&id.to_ascii_lowercase()) {
                    if let Some(target) = self.first_uncataloged_target {
                        return Err(ArchonError::Run(crate::test_plan::PlanError::NoCatalog(target).to_string()));
                    }
                    return Err(ArchonError::Run(crate::test_plan::PlanError::UnknownId(id.clone()).to_string()));
                }
            }
        }

        let replay_id = request.replay.map(parse_replay_test_id).transpose()?;
        let mut shard_cursor = 0usize;
        let run_identity = "archon".to_string();
        let root_seed = request.seed.unwrap_or(0);
        let mut planned_packages = Vec::with_capacity(self.packages.len());

        if request.no_run {
            return Ok(WorkspaceTestPlan {
                run_identity,
                root_seed,
                packages: Vec::new(),
            });
        }

        // Preflight the entire catalog before inspection can print or reflect.
        for package in &self.packages {
            for target in &package.runtime_targets {
                if let CatalogedRuntimeTarget::V1(legacy) = target {
                    legacy.validate_selection(request)?;
                }
            }
        }

        if request.list || request.catalog {
            let include_ids = request.catalog;
            for pkg in self.packages {
                for runtime_target in pkg.runtime_targets {
                    match runtime_target {
                        CatalogedRuntimeTarget::V2(v2) => {
                            if v2.is_unchanged(request, state) {
                                continue;
                            }
                            let built = v2.select(request, &mut shard_cursor)?;
                            for entry in &built.selected {
                                let name = format!(
                                    "{}::{}::{}::{}",
                                    v2.display_prefix,
                                    entry.suite.as_deref().unwrap_or(&entry.module),
                                    entry.owner,
                                    entry.selector
                                );
                                if include_ids {
                                    let kind = match entry.kind {
                                        telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test => "test",
                                        telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Example => "example",
                                        telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property => "property",
                                        telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench => "bench",
                                    };
                                    println!("{name}  {}  {kind}", entry.test_id.to_hex());
                                } else {
                                    println!("{name}");
                                }
                            }
                        }
                        CatalogedRuntimeTarget::V1(v1) => {
                            if !request.allow_legacy || v1.is_empty_unit() {
                                continue;
                            }
                            if let Some(catalog) = &v1.v1_catalog {
                                let target_ids: Vec<String> = if request.ids.is_empty() {
                                    Vec::new()
                                } else {
                                    let present: std::collections::BTreeSet<String> = catalog.tests.iter().map(|entry| entry.test_id.to_hex()).collect();
                                    let matched: Vec<String> = request.ids.iter().filter(|id| present.contains(&id.to_ascii_lowercase())).cloned().collect();
                                    if matched.is_empty() {
                                        continue;
                                    }
                                    matched
                                };
                                let plan = crate::test_plan::TestPlan::build(catalog, &v1.display_prefix, request.filter, &target_ids)
                                    .map_err(|error| ArchonError::Run(error.to_string()))?;
                                for entry in &plan.selected {
                                    let name = format!("{}::{}", v1.display_prefix, entry.display_name);
                                    if include_ids {
                                        println!("{name}  {}", entry.test_id.to_hex());
                                    } else {
                                        println!("{name}");
                                    }
                                }
                            } else if request.list && !v1.is_unit {
                                // Explicit legacy compatibility exception: uncataloged V1 harness reflective listing.
                                let mut host_variables = std::collections::BTreeMap::new();
                                host_variables.insert("ARCHON_TEST_RUN".to_string(), format!("{run_identity}:{}", v1.display_prefix));
                                host_variables.insert("ARCHON_TEST_LIST".to_string(), "1".to_string());
                                if let Some(filter) = request.filter.filter(|filter| !v1.display_prefix.contains(*filter)) {
                                    let runtime_filter = filter.strip_prefix(&format!("{}::", v1.display_prefix)).unwrap_or(filter);
                                    host_variables.insert("ARCHON_TEST_FILTER".to_string(), runtime_filter.to_string());
                                }
                                run_program(
                                    toolchain,
                                    &v1.artifact,
                                    &v1.dependency_artifacts,
                                    None,
                                    host_variables,
                                    telos_core::vm::ProgramLaunchContext::default(),
                                )?;
                            }
                        }
                    }
                }
                if matches!(request.lane, TestLaneArg::Source | TestLaneArg::All) {
                    let source_plan = crate::source_test::plan_source_tests(
                        &pkg.package_name,
                        &pkg.source_fixtures,
                        request.filter,
                        request.ids,
                        request.only_failed_ids,
                        request.shard,
                        &mut shard_cursor,
                    );
                    for fixture in &source_plan.selected {
                        if include_ids {
                            println!("{}  {}  source", fixture.test_id.filter_name(), fixture.test_id.stable_id.to_hex());
                        } else {
                            println!("{}", fixture.test_id.filter_name());
                        }
                    }
                }
            }
            return Ok(WorkspaceTestPlan {
                run_identity,
                root_seed,
                packages: Vec::new(),
            });
        }

        let mut replay_matches: Vec<(telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2, Option<String>)> = Vec::new();
        let mut total_selected_entries = 0usize;

        for pkg in self.packages {
            let mut runtime_targets = Vec::new();
            for runtime_target in pkg.runtime_targets {
                match runtime_target {
                    CatalogedRuntimeTarget::V2(v2) => {
                        let total = v2.catalog.registrations.len();
                        if v2.is_unchanged(request, state) {
                            runtime_targets.push(PlannedRuntimeTarget::SkippedUnchanged { name: v2.name, total });
                            continue;
                        }
                        let plan = v2.select(request, &mut shard_cursor)?;
                        if !request.ids.is_empty() && plan.selected.is_empty() {
                            continue;
                        }
                        for entry in &plan.selected {
                            total_selected_entries += 1;
                            if let Some(ref expected_replay_id) = replay_id
                                && entry.test_id.to_hex().eq_ignore_ascii_case(expected_replay_id)
                            {
                                replay_matches.push((entry.kind, entry.skip_reason.clone()));
                            }
                            if entry.skip_reason.is_some() {
                                continue;
                            }
                            if matches!(
                                entry.kind,
                                telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test
                                    | telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Example
                                    | telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench
                            ) && entry.parameter_count != 0
                            {
                                return Err(ArchonError::Run(format!(
                                    "direct entry `{}::{}::{}::{}` declares {} parameter(s); nullary registration required",
                                    v2.display_prefix,
                                    entry.suite.as_deref().unwrap_or(&entry.module),
                                    entry.owner,
                                    entry.selector,
                                    entry.parameter_count
                                )));
                            }
                        }
                        let exec_request = telos_compiler_artifact::test_catalog_v2::TestExecutionRequestV1 {
                            protocol_version: telos_compiler_artifact::test_catalog_v2::TEST_EXECUTION_PROTOCOL_V1,
                            run_identity: format!("{run_identity}:{}", v2.display_prefix),
                            artifact_identity: v2.catalog.artifact_identity,
                            target_identity: v2.catalog.target.clone(),
                            root_seed,
                            selected: plan
                                .selected
                                .iter()
                                .map(|entry| telos_compiler_artifact::test_catalog_v2::SelectedTestEntryRequestV1 {
                                    stable_test_id: entry.test_id,
                                    test_entry_id: entry.entry_id,
                                    ordinal: 0,
                                })
                                .collect(),
                        };
                        let execution = v2
                            .loaded
                            .prepare_direct_test_execution(&exec_request)
                            .map_err(|error| ArchonError::Run(format!("test protocol validation failed for `{}`: {error}", v2.display_prefix)))?;
                        let is_partial = !request.ids.is_empty()
                            || !request.tags.is_empty()
                            || !request.kinds.is_empty()
                            || request.filter.is_some()
                            || request.only_failed_ids.is_some()
                            || request.shard.is_some()
                            || request.replay.is_some();
                        let base_variables = build_v2_target_variables(&run_identity, &v2.display_prefix, request.seed, request.replay);
                        runtime_targets.push(PlannedRuntimeTarget::V2(PlannedV2Target {
                            package_name: v2.package_name,
                            package_version: v2.package_version,
                            target_id: v2.target_id,
                            name: v2.name,
                            display_prefix: v2.display_prefix,
                            state_target: v2.state_target,
                            artifact: v2.artifact,
                            dependency_artifacts: v2.dependency_artifacts,
                            artifact_identity: v2.catalog.artifact_identity,
                            loaded: v2.loaded,
                            execution,
                            total,
                            base_variables,
                            record_passed_artifact: !is_partial,
                        }));
                    }
                    CatalogedRuntimeTarget::V1(v1) => {
                        if !request.allow_legacy {
                            continue;
                        }
                        if v1.is_empty_unit() {
                            if v1.explicit_unit && request.only_failed_ids.is_none() {
                                runtime_targets.push(PlannedRuntimeTarget::EmptyUnit { name: v1.name });
                            }
                            continue;
                        }
                        let target_ids: Vec<String> = if request.ids.is_empty() {
                            Vec::new()
                        } else if let Some(catalog) = &v1.v1_catalog {
                            let present: std::collections::BTreeSet<String> = catalog.tests.iter().map(|entry| entry.test_id.to_hex()).collect();
                            let matched: Vec<String> = request.ids.iter().filter(|id| present.contains(&id.to_ascii_lowercase())).cloned().collect();
                            if matched.is_empty() {
                                continue;
                            }
                            matched
                        } else {
                            return Err(ArchonError::Run(crate::test_plan::PlanError::NoCatalog(v1.name).to_string()));
                        };
                        let mut host_variables = build_v2_target_variables(&run_identity, &v1.display_prefix, request.seed, request.replay);
                        let mut plan_counts = None;
                        if let Some(catalog) = &v1.v1_catalog {
                            let plan = crate::test_plan::TestPlan::build(catalog, &v1.display_prefix, request.filter, &target_ids)
                                .map_err(|error| ArchonError::Run(error.to_string()))?;
                            let launch = std::fs::read(&v1.artifact).map_err(|error| ArchonError::Run(format!("{}: {error}", v1.artifact.display())))?;
                            let current = telos_compiler_artifact::test_catalog::TestCatalogSectionV1::read_from_artifact(&launch, limits)
                                .map_err(|error| ArchonError::Run(format!("test catalog of `{}`: {error}", v1.display_prefix)))?
                                .ok_or_else(|| ArchonError::Run(crate::test_plan::PlanError::Stale(v1.display_prefix.clone()).to_string()))?;
                            plan.verify_against(&current).map_err(|error| ArchonError::Run(error.to_string()))?;
                            if !plan.deselected.is_empty() {
                                plan_counts = Some((plan.selected.len(), plan.selected.len() + plan.deselected.len()));
                            }
                            host_variables.extend(plan.variables());
                        }
                        if let Some(filter) = request.filter.filter(|filter| request.ids.is_empty() && !v1.display_prefix.contains(*filter)) {
                            let runtime_filter = filter.strip_prefix(&format!("{}::", v1.display_prefix)).unwrap_or(filter);
                            host_variables.insert("ARCHON_TEST_FILTER".to_string(), runtime_filter.to_string());
                        }
                        runtime_targets.push(PlannedRuntimeTarget::Legacy(PlannedLegacyTarget {
                            target_id: v1.target_id,
                            name: v1.name,
                            display_prefix: v1.display_prefix,
                            artifact: v1.artifact,
                            dependency_artifacts: v1.dependency_artifacts,
                            host_variables,
                            plan_counts,
                            allow_empty_without_filter: request.filter.is_some(),
                        }));
                    }
                }
            }
            let source = if matches!(request.lane, TestLaneArg::Source | TestLaneArg::All) {
                crate::source_test::plan_source_tests(
                    &pkg.package_name,
                    &pkg.source_fixtures,
                    request.filter,
                    request.ids,
                    request.only_failed_ids,
                    request.shard,
                    &mut shard_cursor,
                )
            } else {
                crate::source_test::PlannedSourceSuite {
                    package_name: pkg.package_name.clone(),
                    total: 0,
                    selected: Vec::new(),
                    matched_ids: std::collections::BTreeSet::new(),
                }
            };
            planned_packages.push(PlannedPackage {
                package_name: pkg.package_name,
                has_runtime: pkg.has_runtime,
                runtime_targets,
                source,
            });
        }
        if let Some(ref expected_replay_id) = replay_id {
            if replay_matches.is_empty() {
                return Err(ArchonError::Run(format!(
                    "`--replay` target `{expected_replay_id}` was excluded by active filters or target selection; replay must select one property"
                )));
            }
            if replay_matches.len() > 1 || total_selected_entries != 1 {
                return Err(ArchonError::Run(format!(
                    "`--replay` target `{expected_replay_id}` must resolve to exactly one property registration"
                )));
            }
            let (kind, skip_reason) = &replay_matches[0];
            if *kind != telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property {
                return Err(ArchonError::Run(format!(
                    "`--replay` target `{expected_replay_id}` is not a `@property` registration"
                )));
            }
            if let Some(reason) = skip_reason {
                return Err(ArchonError::Run(format!(
                    "`--replay` target `{expected_replay_id}` is skipped ({reason}) and cannot be replayed"
                )));
            }
        }
        Ok(WorkspaceTestPlan {
            run_identity,
            root_seed,
            packages: planned_packages,
        })
    }
}

impl TestRunSummary {
    fn execute_plan(
        &mut self,
        plan: WorkspaceTestPlan,
        filter: Option<&str>,
        operation_label: &str,
        timeout: Option<std::time::Duration>,
        toolchain: &Toolchain,
    ) -> Result<(), ArchonError> {
        let root_seed = plan.root_seed;
        for pkg in plan.packages {
            for runtime_target in pkg.runtime_targets {
                match runtime_target {
                    PlannedRuntimeTarget::EmptyUnit { name } => {
                        println!("running {operation_label} target `{name}`");
                        println!("  {name}: 0 passed, 0 failed, 0 skipped, 0 filtered out");
                    }
                    PlannedRuntimeTarget::SkippedUnchanged { name, .. } => {
                        println!("running {operation_label} target `{name}`");
                        println!("  {name}: unchanged (skipped by --changed)");
                    }
                    PlannedRuntimeTarget::V2(v2) => {
                        println!("running {operation_label} target `{}`", v2.name);
                        if v2.execution.entries.len() != v2.total {
                            println!("  plan: {} of {} catalog entries selected", v2.execution.entries.len(), v2.total);
                        }
                        if v2.execution.entries.is_empty() {
                            println!("  {}: 0 passed, 0 failed, 0 skipped, {} filtered out", v2.name, v2.total);
                            continue;
                        }
                        let supervised = run_v2_direct_target(
                            &v2.display_prefix,
                            &v2.artifact,
                            &v2.dependency_artifacts,
                            toolchain,
                            &v2.loaded,
                            &v2.execution,
                            root_seed,
                            &v2.base_variables,
                            timeout,
                        );
                        print_benchmark_records(&v2.display_prefix, &supervised.benchmarks);
                        let run = supervised.run;
                        let report = TargetReport::aggregate(&v2.display_prefix, &supervised.records, None);
                        for (case, message) in &report.failed {
                            println!("  FAIL {case}: {message}");
                        }
                        for (case, label, message) in &report.abnormal {
                            println!("  {label} {case}: {message}");
                        }
                        for (case, reason) in &report.skipped {
                            println!("  skip {case}: {reason}");
                        }
                        for record in &supervised.records {
                            let Some(test_id_hex) = record.test_id.as_ref() else { continue };
                            if matches!(record.status, CaseStatus::Pass | CaseStatus::Skip(_)) {
                                self.state.failed_ids.remove(test_id_hex);
                            } else {
                                self.state.failed_ids.insert(test_id_hex.clone());
                            }
                        }
                        if let Err(error) = &run {
                            self.crashed += 1;
                            println!(
                                "  CRASH {operation_label} target `{}` stopped before reporting every selected V2 entry: {error}",
                                v2.name
                            );
                        }
                        let target_failed = report.failed.len() + report.abnormal.len();
                        let current_hex = v2.artifact_identity.to_hex();
                        if target_failed == 0 && run.is_ok() && v2.record_passed_artifact {
                            self.state.passed_artifacts.insert(v2.state_target.clone(), current_hex);
                        } else if target_failed > 0 || run.is_err() {
                            self.state.passed_artifacts.remove(&v2.state_target);
                        }
                        println!(
                            "  {}: {} passed, {} failed, {} skipped, {} filtered out",
                            v2.name,
                            report.passed,
                            target_failed,
                            report.skipped.len(),
                            v2.total.saturating_sub(v2.execution.entries.len())
                        );
                        self.passed += report.passed;
                        self.failed += target_failed;
                    }
                    PlannedRuntimeTarget::Legacy(v1) => {
                        println!("running {operation_label} target `{}`", v1.name);
                        if let Some((selected, total)) = v1.plan_counts {
                            println!("  plan: {selected} of {total} catalog entries selected");
                        }
                        let supervised = run_target_supervised(toolchain, &v1.artifact, &v1.dependency_artifacts, &v1.host_variables, timeout);
                        let run = supervised.run;
                        if supervised.restarts > 0 {
                            println!("  restarted `{}` {} time(s) after timeouts or crashes", v1.name, supervised.restarts);
                        }
                        let records = supervised.records;
                        let report = TargetReport::aggregate(&v1.display_prefix, &records, filter);
                        for (case, message) in &report.failed {
                            println!("  FAIL {case}: {message}");
                        }
                        for (case, label, message) in &report.abnormal {
                            println!("  {label} {case}: {message}");
                        }
                        for (case, reason) in &report.skipped {
                            println!("  skip {case}: {reason}");
                        }
                        match run {
                            Err(error) => {
                                self.crashed += 1;
                                println!("  CRASH {operation_label} target `{}` stopped before reporting every case: {error}", v1.name);
                            }
                            Ok(()) if records.is_empty() && !v1.allow_empty_without_filter => {
                                self.crashed += 1;
                                println!(
                                    "  CRASH {operation_label} target `{}` reported no cases; does its entry call `Harness.run`?",
                                    v1.name
                                );
                            }
                            Ok(()) => {}
                        }
                        println!(
                            "  {}: {} passed, {} failed, {} skipped, {} filtered out",
                            v1.name,
                            report.passed,
                            report.failed.len() + report.abnormal.len(),
                            report.skipped.len(),
                            report.filtered
                        );
                        self.passed += report.passed;
                        self.failed += report.failed.len() + report.abnormal.len();
                    }
                }
            }

            let source = crate::source_test::execute_source_plan(&pkg.source, toolchain);
            for record in &source.records {
                let Some(test_id) = record.test_id.as_ref() else { continue };
                if matches!(record.status, CaseStatus::Pass | CaseStatus::Skip(_)) {
                    self.state.failed_ids.remove(test_id);
                } else {
                    self.state.failed_ids.insert(test_id.clone());
                }
            }
            if !pkg.has_runtime && source.passed == 0 && source.failed == 0 {
                println!("no {operation_label} targets in {}", pkg.package_name);
            }
            self.passed += source.passed;
            self.failed += source.failed;
        }
        Ok(())
    }

    fn finish(self, no_run: bool, save_state: bool, result_label: &str) -> Result<(), ArchonError> {
        let Self {
            passed,
            failed,
            crashed,
            state,
            state_dir,
        } = self;
        if !no_run
            && save_state
            && let Some(dir) = state_dir.as_deref()
        {
            state.save(dir);
        }
        if failed > 0 || crashed > 0 {
            return Err(ArchonError::TestsFailed { failed, crashed });
        }
        if !no_run {
            println!("{result_label} result: ok. {passed} passed");
        }
        Ok(())
    }
}

/// Builds and runs the chosen test lanes using the same procedure for each package.
fn test(args: &TestArgs) -> Result<(), ArchonError> {
    if let Some(name) = args.common.example.as_deref() {
        return Err(ArchonError::Run(format!(
            "`archon test --example {name}` selects a package [[example]] target; use `archon run --example {name}`, or `archon test --kind example [FILTER]` for executable @example registrations"
        )));
    }
    if let Some(name) = args.common.bench.as_deref() {
        return Err(ArchonError::Run(format!(
            "`archon test --bench {name}` selects a package [[bench]] target; use `archon bench --bench {name}`, or `archon test --kind bench [FILTER]` for @bench registrations"
        )));
    }
    run_test_command(args, &DEFAULT_TEST_REGISTRATION_KINDS, true, "test")
}

fn run_test_command(
    args: &TestArgs,
    default_kinds: &[telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2],
    allow_legacy: bool,
    result_label: &str,
) -> Result<(), ArchonError> {
    let filter = args.filter.as_deref().or(args.filter_flag.as_deref());
    if args.changed
        && (filter.is_some()
            || !args.ids.is_empty()
            || !args.tags.is_empty()
            || !args.kinds.is_empty()
            || args.replay.is_some()
            || args.failed
            || args.shard.is_some())
    {
        return Err(ArchonError::Run(
            "`--changed` is a target-level full-suite selector and cannot be combined with case-level filters, ids, tags, kinds, replay, --failed, or --shard"
                .to_string(),
        ));
    }

    if args.no_run
        && (filter.is_some()
            || !args.ids.is_empty()
            || !args.tags.is_empty()
            || !args.kinds.is_empty()
            || args.shard.is_some()
            || args.seed.is_some()
            || args.timeout.is_some())
    {
        return Err(ArchonError::Run(
            "--no-run builds targets only and cannot be combined with case-level filters/ids/tags/kinds/shards or execution-only seed/timeout policy"
                .to_string(),
        ));
    }
    if (args.list || args.catalog) && (args.seed.is_some() || args.timeout.is_some() || args.replay.is_some()) {
        return Err(ArchonError::Run(
            "--list/--catalog are static inspection modes and cannot be combined with --seed, --timeout, or --replay".to_string(),
        ));
    }

    let runtime_only_selection = args.lib
        || args.tests
        || args.common.bin.is_some()
        || args.common.test.is_some()
        || !args.tags.is_empty()
        || !args.kinds.is_empty()
        || args.replay.is_some()
        || args.changed
        || args.seed.is_some()
        || args.timeout.is_some();
    let lane = match (args.lane, runtime_only_selection) {
        (TestLaneArg::Source, true) => {
            return Err(ArchonError::Run(
                "`--lane source` cannot be combined with runtime target/catalog selectors; use `--lane runtime` or remove the runtime-only selector"
                    .to_string(),
            ));
        }
        (TestLaneArg::All, true) => TestLaneArg::Runtime,
        (lane, _) => lane,
    };

    let timeout_seconds = args.timeout.unwrap_or(120);
    let current_dir = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let context = crate::discovery::discover_context(&current_dir, args.common.manifest_path.as_deref())?;
    let mut ids = args.ids.clone();
    if let Some(token) = args.replay.as_deref() {
        let replay_id = parse_replay_test_id(token)?;
        if args.shard.is_some() {
            return Err(ArchonError::Run(
                "`--replay` targets one exact property registration and cannot be combined with `--shard`".to_string(),
            ));
        }
        if ids.iter().any(|id| !id.eq_ignore_ascii_case(&replay_id)) {
            return Err(ArchonError::Run(format!(
                "`--replay` targets test id `{replay_id}`, which conflicts with explicit `--id`"
            )));
        }
        if ids.is_empty() {
            ids.push(replay_id);
        }
    }
    let kinds = args.kinds.iter().copied().map(TestKindArg::to_catalog_kind).collect::<Vec<_>>();
    if args.replay.is_some() && !kinds.is_empty() && !kinds.contains(&telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property) {
        return Err(ArchonError::Run(
            "`--replay` identifies a property registration and cannot be combined with a --kind selection that excludes `property`".to_string(),
        ));
    }
    let shard = args
        .shard
        .as_deref()
        .map(crate::test_plan::TestShardSpec::parse)
        .transpose()
        .map_err(|error| ArchonError::Run(error.to_string()))?;
    let state_dir = match &context {
        crate::discovery::InvocationContext::Standalone(pkg) => pkg.root_dir.join(".telos").join("test-state"),
        crate::discovery::InvocationContext::Workspace { workspace, .. } => workspace.root_dir.join(".telos").join("test-state"),
    };
    let state = TestStateStore::load(&state_dir);
    let failed_ids_filter = args.failed.then(|| state.failed_ids.clone());
    let request = WorkspaceTestRequest {
        lane,
        lib: args.lib,
        bin: args.common.bin.as_deref(),
        tests: args.tests,
        target: args.common.test.as_deref(),
        filter,
        no_run: args.no_run,
        seed: args.seed,
        list: args.list,
        catalog: args.catalog,
        ids: &ids,
        tags: &args.tags,
        kinds: &kinds,
        default_kinds,
        allow_legacy,
        replay: args.replay.as_deref(),
        only_failed_ids: failed_ids_filter.as_ref(),
        changed: args.changed,
        shard,
        timeout: (timeout_seconds > 0).then(|| std::time::Duration::from_secs(timeout_seconds)),
        operation_label: result_label,
    };
    let mut summary = TestRunSummary {
        state,
        state_dir: Some(state_dir),
        ..TestRunSummary::default()
    };

    let mut catalog = WorkspaceTestCatalog::default();
    let validate_ids = !args.no_run;
    let no_run = args.no_run || args.list || args.catalog;

    let active_toolchain: Toolchain = match context {
        crate::discovery::InvocationContext::Standalone(_) => {
            let session = Session::open(&args.common)?;
            let package_root = &session.graph.nodes[session.graph.root()].root_dir;
            catalog.collect_package(&request, session.manifest(), package_root, &session.toolchain, &mut session.builder())?;
            session.toolchain
        }
        crate::discovery::InvocationContext::Workspace { ref workspace, .. } => {
            let selected_member_ids =
                crate::discovery::resolve_selection(&context, args.common.package.as_deref(), args.common.workspace, &args.common.exclude, false)?;
            if selected_member_ids.is_empty() {
                return Ok(());
            }

            let reg_manager = build_registry_manager(args.common.registry.as_deref())?;
            let cache = crate::cache::PackageSourceCache::new(workspace.root_dir.join(".telos"));
            let existing_lock = crate::lockfile::Lockfile::load_from_dir(&workspace.root_dir)
                .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;
            let policy = crate::resolve::ResolvePolicy {
                locked: args.common.locked,
                offline: args.common.offline,
                unlock: std::collections::BTreeSet::new(),
            };
            let root_manifest_ref = &workspace.members[0].manifest;
            let req = crate::resolve::ResolveRequest {
                root_dir: &workspace.root_dir,
                manifest_path: &workspace.manifest_path,
                root_manifest: root_manifest_ref,
                workspace: Some(workspace),
                existing_lock: existing_lock.as_ref(),
                policy: &policy,
                registries: &reg_manager,
                cache: &cache,
            };
            let res = crate::resolve::resolve_project_graph(&req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })?;

            if !args.common.locked && res.changes.lockfile_changed {
                if let Some(candidate_lock) = &res.lockfile {
                    let mut tx = crate::tx::AuthorityTransaction::begin(&workspace.root_dir).map_err(|e| ArchonError::Run(e.to_string()))?;
                    let s = candidate_lock.render();
                    tx.apply_lockfile_commit(
                        workspace.root_dir.join(crate::lockfile::LOCKFILE_NAME),
                        crate::tx::LockfileCommit::Modified(s.as_bytes()),
                    );
                    tx.commit().map_err(|e| ArchonError::Run(e.to_string()))?;
                }
            }

            let toolchain_dir = Toolchain::select(args.common.toolchain.as_deref(), std::env::var_os(TOOLCHAIN_ENV).map(PathBuf::from))?;
            let toolchain = Toolchain::load(&toolchain_dir)?;

            let mut runtime_members = Vec::new();
            for id in selected_member_ids.iter().copied() {
                let member = &workspace.members[id.0 as usize];
                if request.has_runtime_targets(&member.manifest, &member.canonical_root)? {
                    runtime_members.push(id);
                }
            }
            let required_libs = crate::scheduler::WorkspaceBuildExecutor::compute_required_libraries_for_graph(
                &res.graph.resolved,
                &runtime_members,
                crate::scheduler::WorkspaceOperation::Test,
            );
            let mut nodes_to_realize = required_libs.clone();
            for id in runtime_members {
                let node = res.graph.resolved.member_roots[&id];
                if !nodes_to_realize.contains(&node) {
                    nodes_to_realize.push(node);
                }
            }
            let realized = crate::realize::realize_nodes(&res.graph.resolved, &nodes_to_realize, &reg_manager, &cache, args.common.offline)?;
            let jobs = args.common.jobs.unwrap_or(0);
            let output_dir = args
                .common
                .target_dir
                .clone()
                .unwrap_or_else(|| workspace.root_dir.join(".telos").join("build").join("debug"));
            let scheduler = crate::scheduler::WorkspaceBuildExecutor::new(&toolchain, res.graph.resolved.clone(), realized, workspace, jobs, output_dir);
            let built_libs = scheduler.compile_libraries(&required_libs)?;

            for &m_id in &selected_member_ids {
                let node_id = res.graph.resolved.member_roots[&m_id];
                let member_graph = res.graph.clone().with_root(node_id.index());
                let member = &workspace.members[m_id.0 as usize];
                let member_output_dir = args
                    .common
                    .target_dir
                    .clone()
                    .unwrap_or_else(|| member.canonical_root.join(".telos").join("build").join("debug"));
                let mut builder = Builder::new(&toolchain, &member_graph, member_output_dir);
                for (dep_node_id, built_pkg) in &built_libs {
                    builder.inject_built_package(dep_node_id.index(), built_pkg.clone());
                }

                catalog.collect_package(&request, &member.manifest, &member.canonical_root, &toolchain, &mut builder)?;
            }
            toolchain
        }
    };

    let plan = catalog.plan(&request, &summary.state, validate_ids, &active_toolchain.limits, &active_toolchain)?;
    summary.execute_plan(plan, request.filter, result_label, request.timeout, &active_toolchain)?;
    summary.finish(no_run, validate_ids, result_label)
}

/// `archon bench`: runs standalone `@bench` registrations through the same
/// static catalog/planner as `archon test`.
///
/// A manifest `[[bench]]` is a package executable target, not a registration.
/// It is entered only when explicitly selected with `--bench <name>`; bare
/// `archon bench` never discovers or runs manifest bench targets.
fn bench(args: &BenchArgs) -> Result<(), ArchonError> {
    if let Some(name) = args.common.example.as_deref() {
        return Err(ArchonError::Run(format!(
            "`archon bench --example {name}` selects a package [[example]] target; use `archon run --example {name}` instead"
        )));
    }

    if let Some(name) = args.common.bench.as_deref() {
        if args.common.package.is_some() || args.common.workspace || !args.common.exclude.is_empty() {
            return Err(ArchonError::Run(
                "`archon bench --bench NAME` currently selects one manifest package and cannot be combined with -p/--package, --workspace, or --exclude; use --manifest-path for the intended package"
                    .to_string(),
            ));
        }
        let session = Session::open(&args.common)?;
        let target = target::select_named_target(session.manifest(), TargetKind::Bench, name)?;
        let display_prefix = test_target_display_prefix(session.manifest(), &target);
        println!("running bench target `{name}`");
        let mut builder = session.builder();
        let outcome = builder.run(&RootRequest {
            action: BuildAction::Bench,
            target,
        })?;
        let Some(artifact) = &outcome.artifact else {
            return Ok(());
        };

        let bench_kinds = [telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench];
        let filter = args.filter.as_deref().or(args.filter_flag.as_deref());
        let bench_request = WorkspaceTestRequest {
            lane: TestLaneArg::Runtime,
            lib: false,
            bin: None,
            tests: false,
            target: Some(name),
            filter,
            no_run: false,
            seed: None,
            list: false,
            catalog: false,
            ids: &[],
            tags: &[],
            kinds: &bench_kinds,
            default_kinds: &[],
            allow_legacy: false,
            replay: None,
            only_failed_ids: None,
            changed: false,
            shard: None,
            timeout: (args.timeout > 0).then(|| std::time::Duration::from_secs(args.timeout)),
            operation_label: "bench",
        };
        let mut shard_cursor = 0usize;
        match prepare_v2_direct_plan(
            &display_prefix,
            artifact,
            &outcome.dependency_artifacts,
            &bench_request,
            false,
            &mut shard_cursor,
            &session.toolchain,
        )? {
            V2DirectPlan::Ready { loaded, execution, total } => {
                let has_bench_registration = loaded.test_catalog_v2().is_some_and(|catalog| {
                    catalog
                        .registrations
                        .iter()
                        .any(|entry| entry.kind == telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench)
                });
                if !has_bench_registration {
                    if filter.is_some() {
                        println!("  {name}: 0 passed, 0 failed, 0 skipped, {total} filtered out");
                        return Ok(());
                    }
                    run_program(
                        &session.toolchain,
                        artifact,
                        &outcome.dependency_artifacts,
                        None,
                        Default::default(),
                        telos_core::vm::ProgramLaunchContext::default(),
                    )?;
                    return Ok(());
                }
                if execution.entries.is_empty() {
                    println!("  {name}: 0 passed, 0 failed, 0 skipped, {total} filtered out");
                    return Ok(());
                }
                if execution.entries.len() != total {
                    println!("  plan: {} of {total} catalog entries selected", execution.entries.len());
                }
                let mut host_variables = std::collections::BTreeMap::new();
                host_variables.insert("ARCHON_TEST_RUN".to_string(), execution.run_identity.clone());
                let supervised = run_v2_direct_target(
                    &display_prefix,
                    artifact,
                    &outcome.dependency_artifacts,
                    &session.toolchain,
                    &loaded,
                    &execution,
                    0,
                    &host_variables,
                    bench_request.timeout,
                );
                print_benchmark_records(&display_prefix, &supervised.benchmarks);
                let report = TargetReport::aggregate(&display_prefix, &supervised.records, None);
                if let Err(error) = supervised.run {
                    return Err(ArchonError::Run(format!("bench target `{name}` crashed: {error}")));
                }
                let failed = report.failed.len() + report.abnormal.len();
                println!(
                    "  {name}: {} passed, {} failed, {} skipped, {} filtered out",
                    report.passed,
                    failed,
                    report.skipped.len(),
                    total.saturating_sub(execution.entries.len())
                );
                if failed > 0 {
                    return Err(ArchonError::TestsFailed { failed, crashed: 0 });
                }
                return Ok(());
            }
            V2DirectPlan::Absent => {
                if filter.is_some() {
                    return Err(ArchonError::Run(format!(
                        "bench target `{name}` has no V2 registration catalog; a registration filter cannot be applied to its legacy executable"
                    )));
                }
                run_program(
                    &session.toolchain,
                    artifact,
                    &outcome.dependency_artifacts,
                    None,
                    Default::default(),
                    telos_core::vm::ProgramLaunchContext::default(),
                )?;
                return Ok(());
            }
        }
    }

    let registration_args = TestArgs {
        common: args.common.clone(),
        filter: args.filter.clone(),
        filter_flag: args.filter_flag.clone(),
        lib: args.lib,
        tests: args.tests,
        lane: TestLaneArg::Runtime,
        no_run: false,
        seed: None,
        timeout: Some(args.timeout),
        list: false,
        catalog: false,
        ids: Vec::new(),
        tags: Vec::new(),
        kinds: vec![TestKindArg::Bench],
        replay: None,
        failed: false,
        changed: false,
        shard: None,
    };
    run_test_command(&registration_args, &[], false, "bench")
}

#[cfg(test)]
mod documentation_server_tests {
    use super::{is_canonical_universe_manifest, read_request, resolve_site_file, selected_canonical_universe_member, should_include_toolchain_universe};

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
                "version": telos_common::identity::BUILTIN_UNIVERSE.version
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
    fn workspace_selection_recognizes_only_the_exact_canonical_universe_member() {
        let workspace_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("archon crate lives under workspace root")
            .to_path_buf();
        let workspace = crate::workspace::WorkspaceLoader::load_from_root(&workspace_root).expect("repository workspace loads");
        let universe = workspace
            .members
            .iter()
            .find(|member| is_canonical_universe_manifest(&member.manifest_path))
            .expect("workspace contains canonical Universe member");

        assert_eq!(
            selected_canonical_universe_member(&workspace, &[universe.id]).map(|member| member.id),
            Some(universe.id)
        );
        assert!(selected_canonical_universe_member(&workspace, &[]).is_none());
        let other = workspace
            .members
            .iter()
            .find(|member| member.id != universe.id)
            .expect("workspace has another member");
        assert!(selected_canonical_universe_member(&workspace, &[universe.id, other.id]).is_none());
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
