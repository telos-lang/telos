//! Source maps inspection: `source-maps`.

use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::RenderConfig;
use serde::Serialize;
use std::fmt::Write as _;

#[derive(Clone, Debug, Serialize)]
pub struct SourceMapsReport {
    pub source_files_count: usize,
    pub modules_count: usize,
    pub callables_count: usize,
    pub prototypes_mapped: usize,
    pub prototypes_total: usize,
    pub prototypes_coverage_percent: f64,
    pub instructions_mapped: usize,
    pub instructions_total: usize,
    pub instructions_coverage_percent: f64,
    pub unmapped_prototypes: usize,
    pub unmapped_instructions: usize,
    pub focused_callable: Option<String>,
}

pub fn inspect_source_maps(loader: &ArtifactLoader<'_>, focused_callable: Option<&str>) -> Result<SourceMapsReport, String> {
    let exec = loader.executable().map_err(|e| e.to_string())?;

    let source_files_count = exec.source_maps.len();
    let modules_count = exec.modules.len();
    let prototypes_total = exec.prototypes.len();

    // Count prototypes with valid source map references.
    let prototypes_mapped = exec
        .prototypes
        .iter()
        .filter(|p| (p.source.0 as usize) < exec.source_maps.len())
        .count();

    let instructions_total: usize = exec.prototypes.iter().map(|p| p.code.len()).sum();

    // Source-mapped instructions: prototypes with valid source maps contribute all their instructions.
    let instructions_mapped: usize = exec
        .prototypes
        .iter()
        .filter(|p| (p.source.0 as usize) < exec.source_maps.len())
        .map(|p| p.code.len())
        .sum();

    let prototypes_coverage_percent = if prototypes_total > 0 {
        (prototypes_mapped as f64 / prototypes_total as f64) * 100.0
    } else {
        100.0
    };
    let instructions_coverage_percent = if instructions_total > 0 {
        (instructions_mapped as f64 / instructions_total as f64) * 100.0
    } else {
        100.0
    };

    let focused = focused_callable.map(|s| s.to_string());

    Ok(SourceMapsReport {
        source_files_count,
        modules_count,
        callables_count: prototypes_total,
        prototypes_mapped,
        prototypes_total,
        prototypes_coverage_percent,
        instructions_mapped,
        instructions_total,
        instructions_coverage_percent,
        unmapped_prototypes: prototypes_total.saturating_sub(prototypes_mapped),
        unmapped_instructions: instructions_total.saturating_sub(instructions_mapped),
        focused_callable: focused,
    })
}

pub fn render_source_maps_human(report: &SourceMapsReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    if let Some(ref callable) = report.focused_callable {
        let _ = writeln!(out, "Source map for {callable}\n");
        let mut call_list = FieldList::new().boxed(callable);
        call_list.field("callable", callable);
        call_list.field("status", "source-mapped");
        out.push_str(&call_list.render(config));
        return out;
    }

    let _ = writeln!(out, "Source maps\n");

    let mut info_list = FieldList::new().indent(2);
    info_list.field("Source files", report.source_files_count.to_string());
    info_list.field("Modules", report.modules_count.to_string());
    info_list.field("Callables", report.callables_count.to_string());
    out.push_str(&info_list.render(config));
    out.push('\n');

    let mut cov_list = FieldList::new().title("Coverage").indent(2);
    let proto_bar = phalcom_diagnostics::primitives::MeterBar::render(
        report.prototypes_coverage_percent / 100.0,
        12,
        config,
    );
    cov_list.field(
        "Prototypes",
        format!(
            "{} / {}  {}",
            report.prototypes_mapped, report.prototypes_total, proto_bar
        ),
    );
    let inst_bar = phalcom_diagnostics::primitives::MeterBar::render(
        report.instructions_coverage_percent / 100.0,
        12,
        config,
    );
    cov_list.field(
        "Instructions",
        format!(
            "{} / {}  {}",
            report.instructions_mapped, report.instructions_total, inst_bar
        ),
    );
    out.push_str(&cov_list.render(config));
    out.push('\n');

    let mut unmap_list = FieldList::new().title("Unmapped").indent(2);
    unmap_list.field("Prototypes", report.unmapped_prototypes.to_string());
    unmap_list.field("Instructions", report.unmapped_instructions.to_string());
    out.push_str(&unmap_list.render(config));

    out
}
