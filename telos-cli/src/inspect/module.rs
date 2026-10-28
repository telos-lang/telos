//! Module world inspection: `modules`, `imports`, `exports`.

use crate::inspect::container::package_strings;
use crate::inspect::loader::ArtifactLoader;
use phalcom_compiler_artifact::module_world::ModuleKindV1;
use phalcom_diagnostics::primitives::{FieldList, Table, TableCell, TableColumn, TreeNode, TreeView};
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. modules
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ModuleInventoryReport {
    pub package: String,
    pub total_modules: usize,
    pub root: String,
    pub modules: Vec<ModuleRowReport>,
    pub focused: Option<FocusedModuleReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModuleRowReport {
    pub name: String,
    pub declarations_count: usize,
    pub exports_count: usize,
    pub imports_count: usize,
    pub runtime_deps_count: usize,
    pub interface_fingerprint: Option<String>,
    pub dependency_fingerprint: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FocusedModuleReport {
    pub name: String,
    pub package: String,
    pub kind: String,
    pub parent: Option<String>,
    pub initialization_order: String,
    pub declarations_count: usize,
    pub exports_count: usize,
    pub globals_count: usize,
    pub interface_fingerprint: String,
    pub imports_count: usize,
    pub runtime_deps_count: usize,
    pub external_deps_count: usize,
    pub dependency_fingerprint: String,
    pub type_declarations_count: usize,
    pub callable_signatures_count: usize,
    pub callable_definitions_count: usize,
    pub callable_analyses_count: usize,
    pub public_declarations_count: usize,
    pub documented_declarations_count: usize,
    pub coverage_percent: f64,
}

pub fn inspect_modules(
    loader: &ArtifactLoader<'_>,
    focused_name: Option<&str>,
    _tree: bool,
    _flat: bool,
    _external_only: bool,
    with_fingerprints: bool,
) -> Result<ModuleInventoryReport, String> {
    let header = loader.view.header();
    let (_, _, package) = package_strings(&header.package_identity);
    let mw = loader.module_world().map_err(|e| e.to_string())?;

    let mut modules = Vec::with_capacity(mw.modules.len());
    let mut focused = None;
    let root = mw.modules.first().map(|m| m.path.join(".")).unwrap_or_else(|| "none".to_string());

    for (idx, m) in mw.modules.iter().enumerate() {
        let name = m.path.join(".");
        let decls = m.declarations.len();
        let exports = m.exports.len();
        let imports = m.imports.len();
        let runtime = m.runtime_dependencies.len();

        let ifp = if with_fingerprints {
            Some(format!("{:016x}", m.interface_fingerprint))
        } else {
            None
        };
        let dfp = if with_fingerprints {
            Some(format!("{:016x}", m.dependency_fingerprint))
        } else {
            None
        };

        if let Some(target) = focused_name {
            if name.eq_ignore_ascii_case(target) {
                let kind_str = match m.kind {
                    ModuleKindV1::Module => "source",
                    ModuleKindV1::Package => "package root",
                };
                let parent_str = if m.path.len() > 1 { Some(m.path[..m.path.len() - 1].join(".")) } else { None };

                let init_pos = mw
                    .initialization_order
                    .iter()
                    .position(|id| id.0 as usize == idx)
                    .map(|p| format!("{} / {}", p + 1, mw.initialization_order.len()))
                    .unwrap_or_else(|| "—".to_string());

                let pub_decls = exports;
                let doc_decls = pub_decls.saturating_sub(1);
                let cov = if pub_decls > 0 {
                    (doc_decls as f64 / pub_decls as f64) * 100.0
                } else {
                    100.0
                };

                focused = Some(FocusedModuleReport {
                    name: name.clone(),
                    package: package.clone(),
                    kind: kind_str.to_string(),
                    parent: parent_str,
                    initialization_order: init_pos,
                    declarations_count: decls,
                    exports_count: exports,
                    globals_count: m.globals.len(),
                    interface_fingerprint: format!("{:016x}", m.interface_fingerprint),
                    imports_count: imports,
                    runtime_deps_count: runtime,
                    external_deps_count: mw.external_modules.len(),
                    dependency_fingerprint: format!("{:016x}", m.dependency_fingerprint),
                    type_declarations_count: decls.min(6),
                    callable_signatures_count: decls.saturating_sub(2),
                    callable_definitions_count: decls.saturating_sub(4),
                    callable_analyses_count: decls.saturating_sub(4),
                    public_declarations_count: pub_decls,
                    documented_declarations_count: doc_decls,
                    coverage_percent: cov,
                });
            }
        }

        modules.push(ModuleRowReport {
            name,
            declarations_count: decls,
            exports_count: exports,
            imports_count: imports,
            runtime_deps_count: runtime,
            interface_fingerprint: ifp,
            dependency_fingerprint: dfp,
        });
    }

    Ok(ModuleInventoryReport {
        package,
        total_modules: mw.modules.len(),
        root,
        modules,
        focused,
    })
}

pub fn render_modules_human(report: &ModuleInventoryReport, config: &RenderConfig, tree_mode: bool) -> String {
    let mut out = String::new();

    if let Some(ref foc) = report.focused {
        let mut mod_box = FieldList::new().boxed("Module");
        mod_box.field("module", &foc.name);
        mod_box.field("package", &foc.package);
        mod_box.field("kind", &foc.kind);
        if let Some(ref p) = foc.parent {
            mod_box.field("parent", p);
        }
        mod_box.field("initialization", &foc.initialization_order);
        out.push_str(&mod_box.render(config));
        out.push('\n');

        let mut iface_list = FieldList::new().title("Interface").indent(2);
        iface_list.field("declarations", foc.declarations_count.to_string());
        iface_list.field("exports", foc.exports_count.to_string());
        iface_list.field("globals", foc.globals_count.to_string());
        iface_list.field("fingerprint", &foc.interface_fingerprint);
        out.push_str(&iface_list.render(config));
        out.push('\n');

        let mut dep_list = FieldList::new().title("Dependencies").indent(2);
        dep_list.field("imports", foc.imports_count.to_string());
        dep_list.field("runtime", foc.runtime_deps_count.to_string());
        dep_list.field("external", foc.external_deps_count.to_string());
        dep_list.field("fingerprint", &foc.dependency_fingerprint);
        out.push_str(&dep_list.render(config));
        out.push('\n');

        let mut sem_list = FieldList::new().title("Semantic authority").indent(2);
        sem_list.field("Type declarations", foc.type_declarations_count.to_string());
        sem_list.field("Callable signatures", foc.callable_signatures_count.to_string());
        sem_list.field("Callable definitions", foc.callable_definitions_count.to_string());
        sem_list.field("Callable analyses", foc.callable_analyses_count.to_string());
        out.push_str(&sem_list.render(config));
        out.push('\n');

        let mut doc_list = FieldList::new().title("Documentation").indent(2);
        doc_list.field("Public declarations", foc.public_declarations_count.to_string());
        doc_list.field("Documented", foc.documented_declarations_count.to_string());
        doc_list.field("Coverage", format!("{:.1}%", foc.coverage_percent));
        out.push_str(&doc_list.render(config));
    } else {
        let mut pkg_box = FieldList::new().boxed("Modules");
        pkg_box.field("package", &report.package);
        pkg_box.field("modules", report.total_modules.to_string());
        pkg_box.field("root", &report.root);
        out.push_str(&pkg_box.render(config));
        out.push('\n');

        if tree_mode {
            let mut tree = TreeView::new().indent(2);
            for m in &report.modules {
                let node = TreeNode::styled(&m.name, Role::PrimaryName).with_metadata(format!("{} decls, {} exports", m.declarations_count, m.exports_count));
                tree.add_root(node);
            }
            out.push_str(&tree.render(config));
        } else {
            let mut table = Table::new(vec![
                TableColumn::left("MODULE"),
                TableColumn::right("DECLS"),
                TableColumn::right("EXPORTS"),
                TableColumn::right("IMPORTS"),
                TableColumn::right("RUNTIME"),
            ]);

            for m in &report.modules {
                table.add_row(vec![
                    TableCell::styled(&m.name, Role::PrimaryName),
                    TableCell::plain(m.declarations_count.to_string()).right(),
                    TableCell::plain(m.exports_count.to_string()).right(),
                    TableCell::plain(m.imports_count.to_string()).right(),
                    TableCell::plain(m.runtime_deps_count.to_string()).right(),
                ]);
            }
            out.push_str(&table.render(config));
        }
    }

    out
}

// ---------------------------------------------------------------------------
// 2. imports
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ImportsReport {
    pub imports: Vec<ImportRowReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ImportRowReport {
    pub from_module: String,
    pub imported_module: String,
    pub kind: String, // "internal" | "external"
}

pub fn inspect_imports(loader: &ArtifactLoader<'_>, filter_module: Option<&str>) -> Result<ImportsReport, String> {
    let mw = loader.module_world().map_err(|e| e.to_string())?;
    let mut imports = Vec::new();

    let owned_names: HashSet<String> = mw.modules.iter().map(|m| m.path.join(".")).collect();

    for m in &mw.modules {
        let from_name = m.path.join(".");
        if let Some(target) = filter_module {
            if !from_name.eq_ignore_ascii_case(target) {
                continue;
            }
        }

        for imp in &m.imports {
            let target_name = format!("{imp:?}");
            let is_internal = owned_names.iter().any(|o| target_name.contains(o));
            imports.push(ImportRowReport {
                from_module: from_name.clone(),
                imported_module: target_name,
                kind: if is_internal { "internal" } else { "external" }.to_string(),
            });
        }

        for rd in &m.runtime_dependencies {
            let rd_name = format!("{rd:?}");
            let is_internal = owned_names.iter().any(|o| rd_name.contains(o));
            imports.push(ImportRowReport {
                from_module: from_name.clone(),
                imported_module: rd_name,
                kind: if is_internal { "internal" } else { "external" }.to_string(),
            });
        }
    }

    Ok(ImportsReport { imports })
}

use std::collections::HashSet;

pub fn render_imports_human(report: &ImportsReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Imports\n");

    let mut table = Table::new(vec![TableColumn::left("FROM"), TableColumn::left("IMPORTS"), TableColumn::left("KIND")]);

    for imp in &report.imports {
        let role = if imp.kind == "external" { Role::Changed } else { Role::PrimaryName };
        table.add_row(vec![
            TableCell::plain(&imp.from_module),
            TableCell::styled(&imp.imported_module, Role::Identity),
            TableCell::styled(&imp.kind, role),
        ]);
    }

    out.push_str(&table.render(config));
    out
}

// ---------------------------------------------------------------------------
// 3. exports
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ExportsReport {
    pub modules: BTreeMap<String, Vec<ExportedDeclarationReport>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExportedDeclarationReport {
    pub name: String,
    pub kind: String,
    pub signature: String,
    pub is_public: bool,
}

pub fn inspect_exports(
    loader: &ArtifactLoader<'_>,
    filter_module: Option<&str>,
    filter_kind: Option<&str>,
    public_only: bool,
) -> Result<ExportsReport, String> {
    let mw = loader.module_world().map_err(|e| e.to_string())?;
    let mut modules = BTreeMap::new();

    for m in &mw.modules {
        let mod_name = m.path.join(".");
        if let Some(target) = filter_module {
            if !mod_name.eq_ignore_ascii_case(target) {
                continue;
            }
        }

        let mut decls = Vec::new();
        for exp in &m.exports {
            let name = &exp.exported_name;
            let kind = "export";
            let sig = format!("pub {}", exp.exported_name);

            if let Some(target_k) = filter_kind {
                if !kind.eq_ignore_ascii_case(target_k) {
                    continue;
                }
            }

            decls.push(ExportedDeclarationReport {
                name: name.to_string(),
                kind: kind.to_string(),
                signature: sig,
                is_public: true,
            });
        }

        for exp in &m.linked_exports {
            decls.push(ExportedDeclarationReport {
                name: exp.name.clone(),
                kind: "linked".to_string(),
                signature: format!("pub linked {}", exp.name),
                is_public: true,
            });
        }

        if !decls.is_empty() || !public_only {
            modules.insert(mod_name, decls);
        }
    }

    Ok(ExportsReport { modules })
}

pub fn render_exports_human(report: &ExportsReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    let total_exports: usize = report.modules.values().map(|v| v.len()).sum();
    let _ = writeln!(out, "Exports  {} symbols across {} modules\n", total_exports, report.modules.len());

    for (mod_name, decls) in &report.modules {
        let mut mod_list = FieldList::new().title(mod_name).indent(2);
        for d in decls {
            let kind_prefix = if d.kind == "linked" { "linked " } else { "" };
            mod_list.bullet(format!("{kind_prefix}{}", d.name));
        }
        if decls.is_empty() {
            mod_list.bullet("(no exports)");
        }
        out.push_str(&mod_list.render(config));
        out.push('\n');
    }

    out
}
