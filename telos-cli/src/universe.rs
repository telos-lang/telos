//! Universe artifact commands: `ensure` and `build`.

use crate::cli::{UniverseArgs, UniverseCommand};
use crate::error::CliError;
use phalcom_core::incremental::engine::{BuildReport, BuildStats};
use phalcom_core::modules::universe_artifact_store::{build_universe_artifact, ensure_universe_artifact};
use std::collections::BTreeMap;

/// Dispatches a `telos universe` command.
pub fn universe(args: &UniverseArgs) -> Result<(), CliError> {
    match &args.command {
        UniverseCommand::Ensure(build_args) => {
            let report = ensure_universe_artifact(&build_args.state, &build_args.output, build_args.explain)
                .map_err(|error| CliError::artifact(error.to_string()))?;
            if build_args.explain {
                explain(&report);
            }
            Ok(())
        }
        UniverseCommand::Build(build_args) => {
            let report = build_universe_artifact(&build_args.state, &build_args.output, build_args.fresh, build_args.explain)
                .map_err(|error| CliError::artifact(error.to_string()))?;
            if build_args.explain {
                explain(&report);
            }
            Ok(())
        }
    }
}

/// Renders per-kind work counts, one `key: value` per line.
///
/// The engine already printed the disposition line under `--explain`.
fn explain(report: &BuildReport) {
    let BuildStats {
        queries_recomputed,
        queries_revalidated,
        queries_reused,
        queries_retired,
        executable_modules_rebuilt,
        executable_modules_reused,
        sources_changed,
        sources_added,
        sources_deleted,
        ..
    } = &report.stats;
    eprintln!("sources: changed={sources_changed} added={sources_added} deleted={sources_deleted}");
    eprintln!("executable modules: rebuilt={executable_modules_rebuilt} reused={executable_modules_reused}");
    for (label, counts) in [
        ("recomputed", queries_recomputed),
        ("revalidated", queries_revalidated),
        ("reused", queries_reused),
        ("retired", queries_retired),
    ] {
        eprintln!("queries {label}: {} {}", counts.values().sum::<usize>(), render_kinds(counts));
    }
}

fn render_kinds<K: std::fmt::Debug>(counts: &BTreeMap<K, usize>) -> String {
    counts.iter().map(|(kind, count)| format!("{kind:?}={count}")).collect::<Vec<_>>().join(" ")
}
