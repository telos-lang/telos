//! Universe artifact commands: `ensure` and `build`.

use crate::cli::{UniverseArgs, UniverseCommand};
use crate::error::CliError;
use phalcom_core::modules::universe_artifact_store::{build_universe_artifact, ensure_universe_artifact};

/// Dispatches a `telos universe` command.
pub fn universe(args: &UniverseArgs) -> Result<(), CliError> {
    match &args.command {
        UniverseCommand::Ensure(build_args) => {
            let report = ensure_universe_artifact(&build_args.state, &build_args.output, build_args.explain)
                .map_err(|error| CliError::artifact(error.to_string()))?;
            if build_args.explain {
                eprintln!("universe: {:?} (generation {})", report.disposition, report.generation);
            }
            Ok(())
        }
        UniverseCommand::Build(build_args) => {
            let report = build_universe_artifact(&build_args.state, &build_args.output, build_args.fresh, build_args.explain)
                .map_err(|error| CliError::artifact(error.to_string()))?;
            if build_args.explain {
                eprintln!("universe: {:?} (generation {})", report.disposition, report.generation);
            }
            Ok(())
        }
    }
}
