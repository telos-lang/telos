//! The `telos` compiler driver.
//!
//! Telos compiles an already-resolved package world. It owns no package
//! management: it never reads `Archon.toml` or a lockfile, never contacts a
//! registry, never scans a cache, never chooses a target, and never searches
//! for a Universe. Every input arrives as an explicit argument and is turned
//! into the same [`telos_core::toolchain::ResolvedBuildPlan`] that Archon
//! builds in-process, so the compiler has exactly one entry contract.
//!
//! The one exception is [`dev`], the unstable development interpreter, which
//! compiles the Universe from source to run or inspect loose source.

pub mod cli;
pub mod cli_tool;
pub mod dev;
pub mod doc;
pub mod error;
pub mod input;
pub mod inspect;
pub mod site_writer;
pub mod universe;
pub mod web_build;

use clap::{CommandFactory, Parser as _, error::ErrorKind};
use cli::{Cli, Command, DiagnosticFormatArg};
use error::CliError;
use std::ffi::OsString;
use std::process::ExitCode;
use telos_core::diagnostics::style::RenderConfig;
use telos_core::diagnostics::toolchain::{DiagnosticFormat, ToolchainDiagnosticContext};
use telos_semantic::DiagnosticDetail;

/// Parses `args` and runs the selected command, returning the process status.
///
/// Usage errors, help, and version are handled by the argument parser with
/// its own status; every other failure maps to its [`error::ExitClass`].
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    ExitCode::from(execute(args))
}

/// Like [`run`], but returns the numeric status so callers can inspect it.
pub fn execute(args: impl IntoIterator<Item = OsString>) -> u8 {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            let code = error.exit_code();
            let _ = error.print();
            return u8::try_from(code).unwrap_or(error::ExitClass::Usage as u8);
        }
    };
    if cli.version && cli.command.is_some() {
        let error = Cli::command().error(ErrorKind::ArgumentConflict, "--version cannot be used with a subcommand");
        let code = error.exit_code();
        let _ = error.print();
        return u8::try_from(code).unwrap_or(error::ExitClass::Usage as u8);
    }
    if cli.version {
        match cli::version_report(cli.verbose) {
            Ok(report) => {
                print!("{report}");
                return 0;
            }
            Err(error) => {
                eprintln!("telos version provenance is invalid: {error}");
                return 1;
            }
        }
    }
    let Some(command) = cli.command else {
        let error = Cli::command().error(ErrorKind::MissingSubcommand, "a subcommand is required");
        let code = error.exit_code();
        let _ = error.print();
        return u8::try_from(code).unwrap_or(error::ExitClass::Usage as u8);
    };
    let config = RenderConfig::from_env(cli.color, cli.plain);
    let detail: DiagnosticDetail = cli.diagnostic_detail.into();
    let format = match cli.diagnostic_format {
        DiagnosticFormatArg::Text => DiagnosticFormat::Text,
        DiagnosticFormatArg::Json => DiagnosticFormat::Json,
    };
    if let Command::Dev(args) = command {
        return dev::dev(args, config, detail, format);
    }
    match dispatch(command) {
        Ok(code) => code,
        Err(error) => {
            if error.is_broken_pipe() {
                return 0;
            }
            let context = ToolchainDiagnosticContext::default();
            eprint!("{}", error.render(&context, &config, detail, format));
            error.class() as u8
        }
    }
}

fn dispatch(command: Command) -> Result<u8, CliError> {
    match command {
        Command::Universe(args) => universe::universe(&args).map(|()| 0),
        Command::Compile(args) => input::compile(&args).map(|()| 0),
        Command::Check(args) => input::check(&args).map(|()| 0),
        Command::Run(args) => input::run_package(&args),
        Command::Repl => telos_repl::interactive::run().map(|()| 0).map_err(|error| CliError::io(error.to_string())),
        Command::Inspect(args) => inspect::inspect(&args).map(|()| 0),
        Command::Cli(args) => cli_tool::run(&args),
        Command::Verify(args) => input::verify(&args).map(|()| 0),
        Command::Doc(args) => doc::doc(&args).map(|()| 0),
        Command::Dev(_) => unreachable!("`telos dev` reports its own status before dispatch"),
    }
}
