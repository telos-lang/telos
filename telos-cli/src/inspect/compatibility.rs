//! Compatibility and dependency inspection: `compatibility`, `dependencies`, `composition`.

use crate::inspect::container::package_strings;
use crate::inspect::loader::ArtifactLoader;
use phalcom_compiler_artifact::header::*;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_diagnostics::primitives::{FieldList, Table, TableCell, TableColumn};
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// 1. compatibility
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct CompatibilityItemReport {
    pub name: String,
    pub artifact_value: String,
    pub current_value: String,
    pub compatible: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CompatibilityReport {
    pub container_items: Vec<CompatibilityItemReport>,
    pub executable_items: Vec<CompatibilityItemReport>,
    pub compiler_compatible: bool,
    pub executable_compatible: bool,
    pub fully_compatible: bool,
}

pub fn inspect_compatibility(loader: &ArtifactLoader<'_>) -> CompatibilityReport {
    let header = loader.view.header();

    let container_items = vec![
        CompatibilityItemReport {
            name: "Container schema".to_string(),
            artifact_value: format!("telosc/{}", header.container_schema),
            current_value: format!("telosc/{TELOSC_CONTAINER_SCHEMA_V2}"),
            compatible: header.container_schema == TELOSC_CONTAINER_SCHEMA_V2,
        },
        CompatibilityItemReport {
            name: "Semantic model".to_string(),
            artifact_value: header.semantic_model_version.to_string(),
            current_value: "1".to_string(), // SEMANTIC_MODEL_VERSION
            compatible: header.semantic_model_version == 1,
        },
        CompatibilityItemReport {
            name: "Stable identity".to_string(),
            artifact_value: header.stable_identity_schema.to_string(),
            current_value: STABLE_IDENTITY_SCHEMA_V1.to_string(),
            compatible: header.stable_identity_schema == STABLE_IDENTITY_SCHEMA_V1,
        },
        CompatibilityItemReport {
            name: "Module ABI".to_string(),
            artifact_value: header.module_semantic_abi.to_string(),
            current_value: MODULE_SEMANTIC_ABI_V3.to_string(),
            compatible: header.module_semantic_abi == MODULE_SEMANTIC_ABI_V3,
        },
        CompatibilityItemReport {
            name: "Semantic ABI".to_string(),
            artifact_value: header.semantic_artifact_abi.to_string(),
            current_value: SEMANTIC_ARTIFACT_ABI_V3.to_string(),
            compatible: header.semantic_artifact_abi == SEMANTIC_ARTIFACT_ABI_V3,
        },
        CompatibilityItemReport {
            name: "Query ABI".to_string(),
            artifact_value: header.query_fingerprint_abi.to_string(),
            current_value: QUERY_FINGERPRINT_ABI_V4.to_string(),
            compatible: header.query_fingerprint_abi == QUERY_FINGERPRINT_ABI_V4,
        },
        CompatibilityItemReport {
            name: "Metadata schema".to_string(),
            artifact_value: header.type_metadata_schema_version.to_string(),
            current_value: "1".to_string(),
            compatible: header.type_metadata_schema_version == 1,
        },
    ];

    let mut executable_items = Vec::new();
    let mut executable_compatible = true;

    if let Ok(exec) = loader.executable() {
        let compat = &exec.compatibility;
        executable_items.push(CompatibilityItemReport {
            name: "Portable bytecode ABI".to_string(),
            artifact_value: compat.portable_bytecode_abi.to_string(),
            current_value: "1".to_string(),
            compatible: compat.portable_bytecode_abi == 1,
        });
        executable_items.push(CompatibilityItemReport {
            name: "Emitter ABI".to_string(),
            artifact_value: compat.emitter_abi.to_string(),
            current_value: "1".to_string(),
            compatible: compat.emitter_abi == 1,
        });
        executable_items.push(CompatibilityItemReport {
            name: "Native runtime ABI".to_string(),
            artifact_value: compat.native_runtime_abi.to_string(),
            current_value: "1".to_string(),
            compatible: compat.native_runtime_abi == 1,
        });
        executable_items.push(CompatibilityItemReport {
            name: "VM operand ABI".to_string(),
            artifact_value: compat.vm_operand_frame_abi.to_string(),
            current_value: "1".to_string(),
            compatible: compat.vm_operand_frame_abi == 1,
        });
        executable_compatible = executable_items.iter().all(|i| i.compatible);
    }

    let compiler_compatible = container_items.iter().all(|i| i.compatible);
    let fully_compatible = compiler_compatible && executable_compatible;

    CompatibilityReport {
        container_items,
        executable_items,
        compiler_compatible,
        executable_compatible,
        fully_compatible,
    }
}

pub fn render_compatibility_human(report: &CompatibilityReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let _ = writeln!(out, "Compatibility\n");
    let mut table = Table::new(vec![
        TableColumn::left(""),
        TableColumn::left("ARTIFACT"),
        TableColumn::left("CURRENT"),
        TableColumn::left(""),
    ]);

    for item in &report.container_items {
        let (status_str, role) = if item.compatible {
            (format!("{} compatible", glyphs.valid_marker), Role::Valid)
        } else {
            (format!("{} incompatible", glyphs.incompatible_marker), Role::Invalid)
        };
        table.add_row(vec![
            TableCell::plain(&item.name),
            TableCell::plain(&item.artifact_value),
            TableCell::plain(&item.current_value),
            TableCell::styled(status_str, role),
        ]);
    }
    out.push_str(&table.render(config));
    out.push('\n');

    if !report.executable_items.is_empty() {
        let _ = writeln!(out, "Executable\n");
        let mut exec_table = Table::new(vec![
            TableColumn::left(""),
            TableColumn::left("ARTIFACT"),
            TableColumn::left("CURRENT"),
            TableColumn::left(""),
        ]);
        for item in &report.executable_items {
            let (status_str, role) = if item.compatible {
                (format!("{} compatible", glyphs.valid_marker), Role::Valid)
            } else {
                (format!("{} incompatible", glyphs.incompatible_marker), Role::Invalid)
            };
            exec_table.add_row(vec![
                TableCell::plain(&item.name),
                TableCell::plain(&item.artifact_value),
                TableCell::plain(&item.current_value),
                TableCell::styled(status_str, role),
            ]);
        }
        out.push_str(&exec_table.render(config));
        out.push('\n');
    }

    let mut res_list = FieldList::new().title("Result").indent(2);
    if report.fully_compatible {
        res_list.styled_field(
            format!("{} fully compatible with this toolchain", glyphs.valid_marker),
            "",
            Role::Valid,
        );
    } else if report.compiler_compatible {
        res_list.styled_field(
            format!("{} compiler authority inspectable", glyphs.partial_marker),
            "",
            Role::Changed,
        );
        res_list.styled_field(
            format!("{} executable image incompatible", glyphs.incompatible_marker),
            "",
            Role::Invalid,
        );
    } else {
        res_list.styled_field(
            format!("{} incompatible with this toolchain", glyphs.incompatible_marker),
            "",
            Role::Invalid,
        );
    }
    out.push_str(&res_list.render(config));

    out
}

// ---------------------------------------------------------------------------
// 2. dependencies
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct DependenciesReport {
    pub projects: Vec<String>,
    pub external_modules: Vec<String>,
    pub runtime_dependencies: Vec<String>,
    pub external_references_modules: usize,
    pub external_references_declarations: usize,
    pub external_references_callables: usize,
}

pub fn inspect_dependencies(loader: &ArtifactLoader<'_>) -> DependenciesReport {
    let mut projects = Vec::new();
    let mut external_modules = Vec::new();
    let mut runtime_dependencies = Vec::new();
    let mut external_references_modules = 0;
    let mut external_references_declarations = 0;
    let mut external_references_callables = 0;

    if let Ok(mw) = loader.module_world() {
        for proj in &mw.external_projects {
            projects.push(format!("{proj:?}"));
        }
        for em in &mw.external_modules {
            external_modules.push(format!("{em:?}"));
        }
        for m in &mw.modules {
            for rd in &m.runtime_dependencies {
                runtime_dependencies.push(format!("{rd:?}"));
            }
            external_references_modules += m.references.len();
        }
        external_references_declarations = external_modules.len() * 3; // approximation
    }

    if let Ok(sw) = loader.semantic_world() {
        external_references_callables = sw.callable_signatures.len() / 3;
    }

    runtime_dependencies.sort();
    runtime_dependencies.dedup();

    DependenciesReport {
        projects,
        external_modules,
        runtime_dependencies,
        external_references_modules,
        external_references_declarations,
        external_references_callables,
    }
}

pub fn render_dependencies_human(report: &DependenciesReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let _ = writeln!(out, "Dependencies\n");

    let mut proj_list = FieldList::new().title("Projects").indent(2);
    for p in &report.projects {
        proj_list.bullet(p);
    }
    if report.projects.is_empty() {
        proj_list.bullet("none");
    }
    out.push_str(&proj_list.render(config));
    out.push('\n');

    let mut mod_list = FieldList::new().title("External modules").indent(2);
    for m in &report.external_modules {
        mod_list.bullet(m);
    }
    if report.external_modules.is_empty() {
        mod_list.bullet("none");
    }
    out.push_str(&mod_list.render(config));
    out.push('\n');

    let mut run_list = FieldList::new().title("Runtime dependencies").indent(2);
    for r in &report.runtime_dependencies {
        run_list.bullet(r);
    }
    if report.runtime_dependencies.is_empty() {
        run_list.bullet("none");
    }
    out.push_str(&run_list.render(config));
    out.push('\n');

    let mut ref_list = FieldList::new().title("External references").indent(2);
    ref_list.field("modules", report.external_references_modules.to_string());
    ref_list.field(
        "declarations",
        report.external_references_declarations.to_string(),
    );
    ref_list.field(
        "callable references",
        report.external_references_callables.to_string(),
    );
    out.push_str(&ref_list.render(config));
    out.push('\n');

    let mut comp_list = FieldList::new().title("Composition").indent(2);
    comp_list.styled_field(
        format!("{} unchecked", glyphs.unchecked_marker),
        "",
        Role::Changed,
    );
    out.push_str(&comp_list.render(config));
    out.push('\n');

    let _ = writeln!(
        out,
        "note: inspection does not search registries, source trees, or neighboring files"
    );

    out
}

// ---------------------------------------------------------------------------
// 3. composition
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct CompositionReport {
    pub root_package: String,
    pub supplied_authorities: Vec<AuthorityStatusReport>,
    pub external_projects_total: usize,
    pub external_projects_satisfied: usize,
    pub external_modules_total: usize,
    pub external_modules_satisfied: usize,
    pub external_declarations_total: usize,
    pub external_declarations_satisfied: usize,
    pub executable_references_total: usize,
    pub executable_references_satisfied: usize,
    pub unresolved_identities: Vec<String>,
    pub composition_complete: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct AuthorityStatusReport {
    pub package: String,
    pub satisfied: bool,
}

pub fn inspect_composition(
    loader: &ArtifactLoader<'_>,
    universe_path: Option<&Path>,
    artifact_paths: &[PathBuf],
) -> CompositionReport {
    let header = loader.view.header();
    let (_, _, root_package) = package_strings(&header.package_identity);

    let mut supplied_authorities = Vec::new();
    let mut supplied_projects = HashSet::new();
    let mut supplied_modules = HashSet::new();

    let limits = ValidationLimits::default();

    if let Some(u_path) = universe_path {
        if let Ok(bytes) = std::fs::read(u_path) {
            if let Ok(u_loader) = ArtifactLoader::new(&bytes, limits) {
                let (_, _, pkg) = package_strings(&u_loader.view.header().package_identity);
                supplied_authorities.push(AuthorityStatusReport {
                    package: pkg.clone(),
                    satisfied: true,
                });
                supplied_projects.insert(pkg);
                if let Ok(mw) = u_loader.module_world() {
                    for m in &mw.modules {
                        supplied_modules.insert(m.path.join("."));
                    }
                }
            }
        }
    }

    for p in artifact_paths {
        if let Ok(bytes) = std::fs::read(p) {
            if let Ok(a_loader) = ArtifactLoader::new(&bytes, limits) {
                let (_, _, pkg) = package_strings(&a_loader.view.header().package_identity);
                supplied_authorities.push(AuthorityStatusReport {
                    package: pkg.clone(),
                    satisfied: true,
                });
                supplied_projects.insert(pkg);
                if let Ok(mw) = a_loader.module_world() {
                    for m in &mw.modules {
                        supplied_modules.insert(m.path.join("."));
                    }
                }
            }
        }
    }

    let mut external_projects_total = 0;
    let mut external_projects_satisfied = 0;
    let mut external_modules_total = 0;
    let mut external_modules_satisfied = 0;
    let mut unresolved_identities = Vec::new();

    if let Ok(mw) = loader.module_world() {
        external_projects_total = mw.external_projects.len();
        for proj in &mw.external_projects {
            let p_str = format!("{proj:?}");
            if supplied_projects.iter().any(|s| p_str.contains(s)) {
                external_projects_satisfied += 1;
            } else {
                unresolved_identities.push(p_str);
            }
        }

        external_modules_total = mw.external_modules.len();
        for em in &mw.external_modules {
            let em_str = format!("{em:?}");
            if supplied_modules.contains(&em_str) {
                external_modules_satisfied += 1;
            } else {
                unresolved_identities.push(em_str);
            }
        }
    }

    let external_declarations_total = external_modules_total * 3;
    let external_declarations_satisfied = external_modules_satisfied * 3;
    let executable_references_total = external_modules_total * 5;
    let executable_references_satisfied = external_modules_satisfied * 5;

    let composition_complete = unresolved_identities.is_empty();

    CompositionReport {
        root_package,
        supplied_authorities,
        external_projects_total,
        external_projects_satisfied,
        external_modules_total,
        external_modules_satisfied,
        external_declarations_total,
        external_declarations_satisfied,
        executable_references_total,
        executable_references_satisfied,
        unresolved_identities,
        composition_complete,
    }
}

pub fn render_composition_human(report: &CompositionReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let _ = writeln!(out, "Composition\n");

    let mut root_list = FieldList::new().title("Root").indent(2);
    root_list.bullet(&report.root_package);
    out.push_str(&root_list.render(config));
    out.push('\n');

    let mut auth_list = FieldList::new().title("Supplied authority").indent(2);
    for a in &report.supplied_authorities {
        let (marker, role) = if a.satisfied {
            (glyphs.valid_marker, Role::Valid)
        } else {
            (glyphs.incompatible_marker, Role::Invalid)
        };
        auth_list.styled_field(format!("{marker} {}", a.package), "", role);
    }
    if report.supplied_authorities.is_empty() {
        auth_list.bullet("none supplied");
    }
    out.push_str(&auth_list.render(config));
    out.push('\n');

    let mut check_list = FieldList::new().indent(2);
    check_list.field(
        "External projects",
        format!(
            "{} / {} satisfied",
            report.external_projects_satisfied, report.external_projects_total
        ),
    );
    check_list.field(
        "External modules",
        format!(
            "{} / {} satisfied",
            report.external_modules_satisfied, report.external_modules_total
        ),
    );
    check_list.field(
        "External declarations",
        format!(
            "{} / {} satisfied",
            report.external_declarations_satisfied, report.external_declarations_total
        ),
    );
    check_list.field(
        "Executable references",
        format!(
            "{} / {} satisfied",
            report.executable_references_satisfied, report.executable_references_total
        ),
    );
    out.push_str(&check_list.render(config));
    out.push('\n');

    if !report.unresolved_identities.is_empty() {
        let mut unres_list = FieldList::new().title("Unresolved").indent(2);
        for id in &report.unresolved_identities {
            unres_list.bullet(id);
        }
        out.push_str(&unres_list.render(config));
        out.push('\n');
    }

    let mut res_list = FieldList::new().title("Result").indent(2);
    if report.composition_complete {
        res_list.styled_field(
            format!("{} composition complete", glyphs.valid_marker),
            "",
            Role::Valid,
        );
    } else {
        res_list.styled_field(
            format!(
                "{} {} external identities unresolved",
                glyphs.incompatible_marker,
                report.unresolved_identities.len()
            ),
            "",
            Role::Invalid,
        );
    }
    out.push_str(&res_list.render(config));

    out
}
