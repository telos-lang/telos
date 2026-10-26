//! The `archon` command line.

use crate::build::{BuildError, Builder, ProjectGraph, RootRequest};
use crate::discovery::{self, DiscoveryError};
use crate::harness::{HarnessSink, TargetReport};
use crate::manifest::{Manifest, ManifestError, TargetKind};
use crate::target::{self, TargetError};
use crate::toolchain::{Toolchain, ToolchainError};
use clap::{Args, Parser, Subcommand};
use phalcom_core::modules::load_package_telosc;
use phalcom_core::toolchain::BuildAction;
use phalcom_core::vm::RuntimeOutput;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use thiserror::Error;

/// Environment variable naming the toolchain directory.
pub const TOOLCHAIN_ENV: &str = "ARCHON_TOOLCHAIN";

fn version_string() -> &'static str {
    static VERSION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mode = phalcom_modules::builtin::universe_source_mode();
        format!("{} (universe: {mode})", env!("CARGO_PKG_VERSION"))
    });
    &VERSION
}

/// `archon`: the Telos package manager.
#[derive(Debug, Parser)]
#[command(name = "archon", version = version_string(), about)]
pub struct Cli {
    /// The operation to perform.
    #[command(subcommand)]
    pub command: Command,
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
    /// Remove the selected package's local build and incremental state.
    Clean(CleanArgs),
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
}

/// Parses `args` and runs the command; failures print to stderr and exit 1.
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
    match dispatch(cli.command) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("archon: {error}");
            1
        }
    }
}

fn dispatch(command: Command) -> Result<(), ArchonError> {
    match command {
        Command::Check(common) => act(&common, BuildAction::Check),
        Command::Build(common) => act(&common, BuildAction::Build),
        Command::Run(common) => act(&common, BuildAction::Run),
        Command::Test(args) => test(&args),
        Command::Bench(common) => bench(&common),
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
    let named = [(TargetKind::Test, &common.test), (TargetKind::Example, &common.example), (TargetKind::Bench, &common.bench)]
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
        let output_dir = common.target_dir.clone().unwrap_or_else(|| root.root_dir.join(".telos").join("build").join("debug"));
        Ok(Self { graph, toolchain, output_dir })
    }

    fn manifest(&self) -> &Manifest {
        &self.graph.nodes[self.graph.root()].manifest
    }

    fn builder(&self) -> Builder<'_> {
        Builder::new(&self.toolchain, &self.graph, self.output_dir.clone())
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
        None => manifest.tests.iter().map(|declared| target::select_named_target(manifest, TargetKind::Test, &declared.name)).collect::<Result<Vec<_>, _>>()?,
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
        println!("  {name}: {} passed, {} failed, {} skipped, {} filtered out", report.passed, report.failed.len(), report.skipped.len(), report.filtered);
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
        None => manifest.benches.iter().map(|declared| target::select_named_target(manifest, TargetKind::Bench, &declared.name)).collect::<Result<Vec<_>, _>>()?,
    };
    if targets.is_empty() {
        println!("no bench targets in {}", manifest.package.name);
        return Ok(());
    }
    let mut builder = session.builder();
    for target in targets {
        println!("running bench `{}`", target.id.name);
        let outcome = builder.run(&RootRequest { action: BuildAction::Bench, target })?;
        if let Some(artifact) = &outcome.artifact {
            run_program(&session.toolchain, artifact, &outcome.dependency_artifacts, None)?;
        }
    }
    Ok(())
}
