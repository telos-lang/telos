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
            let report =
                ensure_universe_artifact(&build_args.state, &build_args.output, build_args.explain).map_err(|error| CliError::artifact(error.to_string()))?;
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
        provider_invocations,
        provider_wall_time_ns,
        time_before_reuse_ns,
        invalidation_reasons,
        phase_timings,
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
    eprintln!(
        "invalidations: input_changed={} dependency_changed={} no_prior={} incompatible={}",
        invalidation_reasons.input_changed, invalidation_reasons.dependency_changed, invalidation_reasons.no_prior, invalidation_reasons.incompatible
    );
    eprintln!(
        "phases: parse={:.2}ms link={:.2}ms semantic={:.2}ms freeze={:.2}ms lower={:.2}ms encode={:.2}ms validate={:.2}ms",
        phase_timings.parse_ns as f64 / 1_000_000.0,
        phase_timings.link_ns as f64 / 1_000_000.0,
        phase_timings.semantic_ns as f64 / 1_000_000.0,
        phase_timings.freeze_ns as f64 / 1_000_000.0,
        phase_timings.lower_ns as f64 / 1_000_000.0,
        phase_timings.encode_ns as f64 / 1_000_000.0,
        phase_timings.validate_ns as f64 / 1_000_000.0,
    );
    if !provider_invocations.is_empty() {
        eprintln!(
            "provider invocations: {} {}",
            provider_invocations.values().sum::<u64>(),
            render_kinds(provider_invocations)
        );
    }
    if !provider_wall_time_ns.is_empty() {
        eprintln!(
            "provider wall time: {:.2}ms {}",
            provider_wall_time_ns.values().sum::<u64>() as f64 / 1_000_000.0,
            render_ms_kinds(provider_wall_time_ns)
        );
    }
    if !time_before_reuse_ns.is_empty() {
        eprintln!(
            "time before reuse: {:.2}ms {}",
            time_before_reuse_ns.values().sum::<u64>() as f64 / 1_000_000.0,
            render_ms_kinds(time_before_reuse_ns)
        );
    }
}

fn render_kinds<K: std::fmt::Debug, V: std::fmt::Display>(counts: &BTreeMap<K, V>) -> String {
    counts.iter().map(|(kind, count)| format!("{kind:?}={count}")).collect::<Vec<_>>().join(" ")
}

fn render_ms_kinds<K: std::fmt::Debug>(times_ns: &BTreeMap<K, u64>) -> String {
    times_ns
        .iter()
        .map(|(kind, ns)| format!("{kind:?}={:.2}ms", *ns as f64 / 1_000_000.0))
        .collect::<Vec<_>>()
        .join(" ")
}
