//! Pure presentation of canonical module diagnostics.

use phalcom_diagnostics::{Label, LabelKind, LabelRole, RenderConfig, ReportSection, ReportSectionKind, Severity, SourceSnippet, format_diagnostic};
use phalcom_modules::diagnostic::{ModuleDiagnostic, ModuleDiagnosticKind};
use phalcom_modules::{identity::ModuleId, source::ParsedModuleUnit};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Source units already available to a module diagnostic consumer.
pub struct ModuleDiagnosticSources<'a> {
    pub sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
}

/// Renders a module diagnostic from its canonical code, fields, and source range.
pub fn render_module_diagnostic(diagnostic: &ModuleDiagnostic, sources: &ModuleDiagnosticSources<'_>, config: &RenderConfig) -> String {
    let mut labels_by_module = BTreeMap::<ModuleId, Vec<Label<'_>>>::new();
    if sources.sources.contains_key(&diagnostic.module) {
        labels_by_module.entry(diagnostic.module.clone()).or_default().push(Label {
            span: diagnostic.range,
            text: diagnostic.message.as_str(),
            kind: LabelKind::Primary,
        });
    }
    if let ModuleDiagnosticKind::RuntimeCycle { path, .. } = &diagnostic.kind {
        for edge in path {
            if sources.sources.contains_key(&edge.importer) {
                labels_by_module.entry(edge.importer.clone()).or_default().push(Label {
                    span: edge.range,
                    text: "runtime dependency",
                    kind: LabelKind::Secondary(LabelRole::Origin),
                });
            }
        }
    }
    let snippets = labels_by_module
        .into_iter()
        .filter_map(|(module, labels)| {
            let unit = sources.sources.get(&module)?;
            let path = unit.source.as_ref().map(|source| source.display_path.display().to_string());
            Some(SourceSnippet {
                file: path,
                source: unit.text.as_ref(),
                labels,
            })
        })
        .collect::<Vec<_>>();
    let sections = structured_sections(&diagnostic.kind);
    format_diagnostic(
        Some(diagnostic.code().as_str()),
        Severity::Error,
        &diagnostic.message,
        &snippets,
        &[],
        &sections,
        config,
    )
}

fn structured_sections(kind: &ModuleDiagnosticKind) -> Vec<ReportSection> {
    match kind {
        ModuleDiagnosticKind::RuntimeCycle { cycle, components, path } => vec![ReportSection {
            kind: ReportSectionKind::Context,
            lines: std::iter::once("cycle:".to_string())
                .chain(cycle.iter().map(|module| format!("  {module}")))
                .chain(
                    components
                        .iter()
                        .flat_map(|component| std::iter::once("cycle component:".to_string()).chain(component.iter().map(|module| format!("  {module}")))),
                )
                .chain(path.iter().map(|edge| {
                    format!(
                        "edge: {} -> {} ({:?}, bytes {}..{})",
                        edge.importer, edge.dependency, edge.reason, edge.range.start, edge.range.end
                    )
                }))
                .collect(),
        }],
        ModuleDiagnosticKind::NonExportedImport { module, name } => vec![ReportSection {
            kind: ReportSectionKind::Context,
            lines: vec![format!("name: `{name}`"), format!("target module: `{module}`")],
        }],
        ModuleDiagnosticKind::UnknownImportName { module, name } => vec![ReportSection {
            kind: ReportSectionKind::Context,
            lines: vec![format!("name: `{name}`"), format!("target module: `{module}`")],
        }],
        ModuleDiagnosticKind::ModulePathNotExposed { path, project } => vec![ReportSection {
            kind: ReportSectionKind::Context,
            lines: vec![format!("module path: `{path}`"), format!("project: `{project}`")],
        }],
        ModuleDiagnosticKind::RelativeImportBeyondRoot { dots, depth } => vec![ReportSection {
            kind: ReportSectionKind::Context,
            lines: vec![format!("relative levels: {dots}"), format!("package depth: {depth}")],
        }],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalcom_common::range::SourceRange;
    use phalcom_modules::graph::{RuntimeDependencyEdge, RuntimeDependencyReason};
    use phalcom_modules::identity::SourceId;
    use phalcom_modules::source::ModuleKind;
    use std::path::PathBuf;

    #[test]
    fn module_import_report_shows_source_and_relationship_fields() {
        let module = ModuleId::universe_root();
        let source_text: Arc<str> = "from parser.core import Token\n".into();
        let parsed = Arc::new(ParsedModuleUnit::new(
            module.clone(),
            ModuleKind::Module,
            Some(phalcom_modules::identity::SourceLocation {
                source_id: SourceId("test-source".into()),
                display_path: PathBuf::from("app/main.ph"),
            }),
            Arc::clone(&source_text),
            Arc::new(phalcom_ast::parse_source(&source_text, 0).expect("valid import source")),
        ));
        let sources = BTreeMap::from([(module.clone(), parsed)]);
        let diagnostic = ModuleDiagnostic::new(
            module,
            ModuleDiagnosticKind::NonExportedImport {
                module: "parser.core".into(),
                name: "Token".into(),
            },
            SourceRange::new(24, 29),
            "`Token` is not exported by `parser.core`",
        );
        let config = RenderConfig::from_env(phalcom_diagnostics::style::ColorMode::Never, true);

        let rendered = render_module_diagnostic(&diagnostic, &ModuleDiagnosticSources { sources: &sources }, &config);
        assert!(rendered.contains("error[module.export.missing]"));
        assert!(rendered.contains("app/main.ph"));
        assert!(rendered.contains("from parser.core import Token"));
        assert!(rendered.contains("name: `Token`"));
        assert!(rendered.contains("target module: `parser.core`"));
    }

    #[test]
    fn runtime_cycle_report_preserves_components_and_dependency_edges() {
        let root = ModuleId::universe_root();
        let child = ModuleId::universe(
            phalcom_modules::identity::ModulePath::root()
                .join(phalcom_modules::identity::ModuleComponent::from_identifier("parser").expect("valid module component")),
        );
        let edge = RuntimeDependencyEdge {
            importer: root.clone(),
            dependency: child.clone(),
            range: SourceRange::new(3, 9),
            reason: RuntimeDependencyReason::WholeModuleImport,
            provenance: None,
        };
        let diagnostic = ModuleDiagnostic::new(
            root.clone(),
            ModuleDiagnosticKind::RuntimeCycle {
                cycle: vec![root.clone(), child.clone()],
                components: vec![vec![root.clone(), child.clone()]],
                path: vec![edge],
            },
            SourceRange::new(3, 9),
            "cyclic module initialization",
        );
        let config = RenderConfig::from_env(phalcom_diagnostics::style::ColorMode::Never, true);
        let rendered = render_module_diagnostic(&diagnostic, &ModuleDiagnosticSources { sources: &BTreeMap::new() }, &config);

        assert!(rendered.contains("error[module.runtime_cycle]"));
        assert!(rendered.contains("cycle component:"));
        assert!(rendered.contains(&format!("edge: {root} -> {child} (WholeModuleImport, bytes 3..9)")));
    }
}
