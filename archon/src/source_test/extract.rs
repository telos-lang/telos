use super::fixture::ValidatedFixture;
use super::marker::offset_to_position;
use super::matcher::{ActualDiagnostic, ActualLocation, ActualResult, ActualSeverity};
use super::materialize::MaterializedFixture;
use crate::build::{BuildError, Builder, RootRequest};
use crate::graph::ProjectGraph;
use crate::manifest::TargetKind;
use crate::toolchain::Toolchain;
use std::collections::BTreeMap;
use telos_core::error::PhError;
use telos_core::modules::canonical_artifact::TeloscArtifactError;
use telos_core::modules::compile::{ProgramCompileError, ProgramSemanticDiagnostics};
use telos_core::modules::package_image::PackageCompilerImageError;
use telos_core::toolchain::{BuildAction, PlanExecutionError};
use telos_modules::ModuleId;
use telos_semantic::diagnostic::DiagnosticSeverity;

/// Runs in-process `BuildAction::Check` on a materialized fixture and extracts
/// structured semantic diagnostics from the compiler's typed error tree.
pub fn check_materialized(toolchain: &Toolchain, materialized: &MaterializedFixture, fixture: &ValidatedFixture) -> ActualResult {
    let graph = match ProjectGraph::load(&materialized.manifest_path) {
        Ok(g) => g,
        Err(e) => return ActualResult::ToolFailure(format!("graph load failed: {e}")),
    };
    let manifest = &graph.nodes[graph.root()].manifest;
    let kind = if materialized.is_bin { TargetKind::Bin } else { TargetKind::Lib };
    let target = match crate::target::select_named_target(manifest, kind, &materialized.slug) {
        Ok(t) => t,
        Err(e) => return ActualResult::ToolFailure(format!("target selection failed: {e}")),
    };

    let target_dir = materialized.package_dir.join(".telos/build/debug");
    let mut builder = Builder::new(toolchain, &graph, target_dir);
    let outcome = builder.run(&RootRequest {
        action: BuildAction::Check,
        target,
    });

    match outcome {
        Ok(_) => ActualResult::Success,
        Err(BuildError::Compile { error, .. }) => extract_plan_error(&error, &materialized.slug, &fixture.stripped_sources),
        Err(other) => ActualResult::ToolFailure(other.to_string()),
    }
}

fn extract_plan_error(error: &PlanExecutionError, slug: &str, stripped_sources: &BTreeMap<String, String>) -> ActualResult {
    let artifact_err = match error {
        PlanExecutionError::Build(err) => err,
        PlanExecutionError::Incremental(inc_err) => match inc_err {
            telos_core::incremental::BuildError::Compilation(err) => err,
            other => return ActualResult::ToolFailure(other.to_string()),
        },
        other => return ActualResult::ToolFailure(other.to_string()),
    };

    match artifact_err {
        TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(compile_err)) => {
            extract_program_compile_error(compile_err, slug, stripped_sources)
        }
        TeloscArtifactError::ProgramExecution(PhError::ProgramCompile(compile_err)) => extract_program_compile_error(compile_err, slug, stripped_sources),
        other => ActualResult::ToolFailure(other.to_string()),
    }
}

fn extract_program_compile_error(compile_err: &ProgramCompileError, slug: &str, stripped_sources: &BTreeMap<String, String>) -> ActualResult {
    match compile_err {
        ProgramCompileError::Semantic(sem_diags) => ActualResult::Failure(flatten_semantic_diagnostics(sem_diags, slug, stripped_sources)),
        other => ActualResult::ToolFailure(other.to_string()),
    }
}

fn flatten_semantic_diagnostics(sem_diags: &ProgramSemanticDiagnostics, slug: &str, stripped_sources: &BTreeMap<String, String>) -> Vec<ActualDiagnostic> {
    let mut out = Vec::new();
    for (module_id, diags) in &sem_diags.by_module {
        let default_file = module_id_to_rel_path(module_id, slug, stripped_sources);
        for diag in diags {
            let primary_file = module_id_to_rel_path(&diag.primary.module, slug, stripped_sources);
            let src_text = stripped_sources.get(&primary_file).map(String::as_str).unwrap_or("");
            let start = offset_to_position(src_text, diag.primary_range.start);
            let end = offset_to_position(src_text, diag.primary_range.end);

            let labels = diag
                .labels
                .iter()
                .map(|lbl| {
                    let lbl_file = module_id_to_rel_path(&lbl.span.module, slug, stripped_sources);
                    let lbl_src = stripped_sources.get(&lbl_file).map(String::as_str).unwrap_or("");
                    ActualLocation {
                        file: lbl_file,
                        start: offset_to_position(lbl_src, lbl.span.range.start),
                        end: offset_to_position(lbl_src, lbl.span.range.end),
                    }
                })
                .collect();

            let severity = match diag.severity {
                DiagnosticSeverity::Error => ActualSeverity::Error,
                DiagnosticSeverity::Warning => ActualSeverity::Warning,
                DiagnosticSeverity::Information => ActualSeverity::Information,
                DiagnosticSeverity::Hint => ActualSeverity::Hint,
            };

            out.push(ActualDiagnostic {
                code: diag.code.as_str().to_string(),
                severity,
                primary: ActualLocation {
                    file: if primary_file.is_empty() { default_file.clone() } else { primary_file },
                    start,
                    end,
                },
                labels,
            });
        }
    }

    out.sort_by(|a, b| a.primary.cmp(&b.primary).then_with(|| a.code.cmp(&b.code)));
    out
}

fn module_id_to_rel_path(module_id: &ModuleId, slug: &str, stripped_sources: &BTreeMap<String, String>) -> String {
    let raw = module_id.path.to_string();
    let trimmed = raw.strip_prefix(&format!("{slug}.")).unwrap_or(&raw);
    let segments: Vec<&str> = trimmed.split('.').collect();
    let candidate = format!("src/{}.telos", segments.join("/"));
    if stripped_sources.contains_key(&candidate) {
        return candidate;
    }
    let kebab = format!("src/{}.telos", segments.iter().map(|s| s.replace('_', "-")).collect::<Vec<_>>().join("/"));
    if stripped_sources.contains_key(&kebab) {
        return kebab;
    }
    candidate
}
