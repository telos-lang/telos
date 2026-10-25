//! The `archon` command line.

use crate::build::{BuildError, Builder, ProjectGraph, RootRequest};
use crate::discovery::{self, DiscoveryError};
use crate::manifest::ManifestError;
use crate::target::{self, TargetError};
use crate::toolchain::{Toolchain, ToolchainError};
use clap::{Args, Parser, Subcommand};
use phalcom_core::modules::load_package_telosc;
use phalcom_core::toolchain::BuildAction;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use thiserror::Error;

/// Environment variable naming the toolchain directory.
pub const TOOLCHAIN_ENV: &str = "ARCHON_TOOLCHAIN";

/// `archon`: the Telos package manager.
#[derive(Debug, Parser)]
#[command(name = "archon", version, about)]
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
    /// Build the package and run the selected binary.
    Run(Common),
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
    /// Where build outputs go (default: `target/archon` beside the manifest).
    #[arg(long, value_name = "DIR")]
    pub target_dir: Option<PathBuf>,
    /// Select the binary target by name.
    #[arg(long, value_name = "NAME")]
    pub bin: Option<String>,
}

/// Any failure of an Archon command.
#[derive(Debug, Error)]
pub enum ArchonError {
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
    }
}

fn act(common: &Common, action: BuildAction) -> Result<(), ArchonError> {
    let current_dir = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let manifest_path = discovery::locate(common.manifest_path.as_deref(), &current_dir)?;
    let graph = ProjectGraph::load(&manifest_path)?;
    let root = &graph.nodes[graph.root()];

    let target = match action {
        BuildAction::Run => target::select_run_target(&root.manifest, common.bin.as_deref())?,
        _ => target::select_build_target(&root.manifest, common.bin.as_deref())?,
    };
    let toolchain_dir = Toolchain::select(common.toolchain.as_deref(), std::env::var_os(TOOLCHAIN_ENV).map(PathBuf::from))?;
    let toolchain = Toolchain::load(&toolchain_dir)?;
    let output_dir = common.target_dir.clone().unwrap_or_else(|| root.root_dir.join("target").join("archon"));

    let mut builder = Builder::new(&toolchain, &graph, output_dir);
    let outcome = builder.run(&RootRequest { action, target })?;
    let name = &root.manifest.package.name;
    match (action, &outcome.artifact) {
        (BuildAction::Check, _) => println!("checked {name} {}: no errors", root.manifest.package.version),
        (BuildAction::Run, Some(artifact)) => {
            let loaded = load_package_telosc(artifact, &toolchain.universe, &outcome.dependency_artifacts, &toolchain.limits)
                .map_err(|error| ArchonError::Run(error.to_string()))?;
            let mut vm = toolchain.universe.new_vm().map_err(|error| ArchonError::Run(format!("{error:?}")))?;
            loaded.install_into(&mut vm).map_err(|error| ArchonError::Run(format!("{error:?}")))?;
        }
        (_, Some(artifact)) => println!("built {name} {} -> {}", root.manifest.package.version, artifact.display()),
        (_, None) => {}
    }
    Ok(())
}
