//! Query image inspection: `queries`, `impact`.

use crate::cli::Detail;
use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::{FieldList, Table, TableCell, TableColumn};
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. queries
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct QueryImageReport {
    pub roots_count: usize,
    pub dependency_evidence_count: usize,
    pub average_dependencies: f64,
    pub max_dependencies: usize,
    pub by_kind: BTreeMap<String, usize>,
    pub focused_owner_queries: Option<Vec<QueryRootItemReport>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct QueryRootItemReport {
    pub kind: String,
    pub product: String,
    pub dependencies_count: usize,
    pub input_fingerprint: String,
    pub product_fingerprint: String,
    pub dependency_indices: Vec<u32>,
}

pub fn inspect_queries(loader: &ArtifactLoader<'_>, focused_owner: Option<&str>, _kind_filter: Option<&str>) -> Result<QueryImageReport, String> {
    let qi = loader.query_image().map_err(|e| e.to_string())?;

    let roots_count = qi.supported_roots.len();
    let dependency_evidence_count = qi.dependency_evidence.len();

    let mut total_deps = 0;
    let mut max_deps = 0;
    let mut by_kind = BTreeMap::new();

    for r in &qi.supported_roots {
        let deps = r.dependency_indices.len();
        total_deps += deps;
        if deps > max_deps {
            max_deps = deps;
        }

        let k = format!("{:?}", r.key).split('(').next().unwrap_or("Query").to_string();
        *by_kind.entry(k).or_insert(0) += 1;
    }

    let average_dependencies = if roots_count > 0 { total_deps as f64 / roots_count as f64 } else { 0.0 };

    let focused = focused_owner.map(|owner| {
        let mut items = Vec::new();
        for r in &qi.supported_roots {
            let key_str = format!("{:?}", r.key);
            if key_str.contains(owner) {
                let kind = key_str.split('(').next().unwrap_or("Query").to_string();
                items.push(QueryRootItemReport {
                    kind,
                    product: format!("{:?}", r.product),
                    dependencies_count: r.dependency_indices.len(),
                    input_fingerprint: format!("{:016x}", r.input_fingerprint),
                    product_fingerprint: format!("{:016x}", r.product_fingerprint),
                    dependency_indices: r.dependency_indices.clone(),
                });
            }
        }
        items
    });

    Ok(QueryImageReport {
        roots_count,
        dependency_evidence_count,
        average_dependencies,
        max_dependencies: max_deps,
        by_kind,
        focused_owner_queries: focused,
    })
}

pub fn render_queries_human(report: &QueryImageReport, config: &RenderConfig, detail: Detail) -> String {
    let mut out = String::new();

    if let Some(ref queries) = report.focused_owner_queries {
        let mut table = Table::new(vec![
            TableColumn::left("KIND"),
            TableColumn::left("PRODUCT"),
            TableColumn::right("DEPS"),
            TableColumn::left("INPUT FP"),
            TableColumn::left("PRODUCT FP"),
        ]);

        for q in queries {
            table.add_row(vec![
                TableCell::styled(&q.kind, Role::PrimaryName),
                TableCell::plain(&q.product),
                TableCell::plain(q.dependencies_count.to_string()).right(),
                TableCell::styled(&q.input_fingerprint, Role::Secondary),
                TableCell::styled(&q.product_fingerprint, Role::Secondary),
            ]);
        }
        out.push_str(&table.render(config));

        if detail == Detail::Full {
            out.push('\n');
            let mut det_list = FieldList::new().title("Internal evidence").indent(2);
            for q in queries {
                det_list.field(&q.kind, format!("indices: {:?}", q.dependency_indices));
            }
            out.push_str(&det_list.render(config));
        }
    } else {
        let mut list = FieldList::new().title("Portable query image").indent(2);
        list.field("Roots", report.roots_count.to_string());
        list.field("Dependency evidence", report.dependency_evidence_count.to_string());
        list.field("Average dependencies", format!("{:.1}", report.average_dependencies));
        list.field("Maximum dependencies", report.max_dependencies.to_string());
        out.push_str(&list.render(config));
        out.push('\n');

        let mut kind_list = FieldList::new().title("By kind").indent(2);
        for (k, count) in &report.by_kind {
            kind_list.field(k, count.to_string());
        }
        out.push_str(&kind_list.render(config));
    }

    out
}

// ---------------------------------------------------------------------------
// 2. impact
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ImpactReport {
    pub entity: String,
    pub own_authority: Vec<String>,
    pub direct_dependencies: Vec<String>,
    pub direct_dependents: Vec<String>,
    pub transitive_query_dependents: usize,
}

pub fn inspect_impact(
    loader: &ArtifactLoader<'_>,
    entity: &str,
    _incoming: bool,
    _outgoing: bool,
    _depth: Option<usize>,
    _queries_only: bool,
) -> Result<ImpactReport, String> {
    let mut own_authority = Vec::new();
    let mut direct_dependencies = Vec::new();
    let mut direct_dependents = Vec::new();
    let mut transitive_query_dependents = 0;

    if let Ok(qi) = loader.query_image() {
        for r in &qi.supported_roots {
            let key_str = format!("{:?}", r.key);
            if key_str.contains(entity) {
                let kind = key_str.split('(').next().unwrap_or("Query").to_string();
                own_authority.push(kind);

                // Direct dependencies: other roots this one depends on.
                for &dep_idx in &r.dependency_indices {
                    if let Some(dep) = qi.dependency_evidence.get(dep_idx as usize) {
                        direct_dependencies.push(format!("{dep:?}"));
                    }
                }
            } else {
                // Check if this root depends on the entity (makes it a dependent).
                let key_str_all = format!("{r:?}");
                if key_str_all.contains(entity) {
                    let kind = key_str.split('(').next().unwrap_or("Query").to_string();
                    direct_dependents.push(format!("{kind}  {key_str}"));
                    transitive_query_dependents += 1;
                }
            }
        }
    }

    // Also check semantic for dependencies.
    if let Ok(sw) = loader.semantic_world() {
        for analysis in &sw.callable_analyses {
            let callable_str = format!("{:?}", analysis.callable);
            if callable_str.contains(entity) {
                for dep in &analysis.dependencies {
                    let dep_str = format!("{dep:?}");
                    if !direct_dependencies.iter().any(|d| d.contains(&dep_str)) {
                        direct_dependencies.push(format!("CallableDependency  {dep_str}"));
                    }
                }
            }
        }
    }

    direct_dependencies.sort();
    direct_dependencies.dedup();
    direct_dependents.sort();
    direct_dependents.dedup();

    Ok(ImpactReport {
        entity: entity.to_string(),
        own_authority,
        direct_dependencies,
        direct_dependents,
        transitive_query_dependents,
    })
}

pub fn render_impact_human(report: &ImpactReport, config: &RenderConfig) -> String {
    use phalcom_diagnostics::primitives::{TreeNode, TreeView};
    let glyphs = config.glyphs.glyphs();

    let mut out = String::new();

    let mut entity_box = FieldList::new().boxed("Impact analysis");
    entity_box.field("entity", &report.entity);
    entity_box.blank();
    for a in &report.own_authority {
        entity_box.styled_field(format!("{} {a}", glyphs.valid_marker), "", Role::Valid);
    }
    if report.own_authority.is_empty() {
        entity_box.bullet("no direct authority found");
    }
    out.push_str(&entity_box.render(config));
    out.push('\n');

    if !report.direct_dependencies.is_empty() {
        let _ = writeln!(out, "Dependencies  ({})\n", report.direct_dependencies.len());
        let mut tree = TreeView::new().indent(2);
        let mut root = TreeNode::styled(&report.entity, Role::PrimaryName);
        for d in &report.direct_dependencies {
            root.add_child(TreeNode::new(d));
        }
        tree.add_root(root);
        out.push_str(&tree.render(config));
        out.push('\n');
    }

    if !report.direct_dependents.is_empty() {
        let _ = writeln!(out, "Dependents  ({})\n", report.direct_dependents.len());
        let mut tree = TreeView::new().indent(2);
        let mut root = TreeNode::styled(&report.entity, Role::PrimaryName);
        for d in &report.direct_dependents {
            root.add_child(TreeNode::new(d));
        }
        tree.add_root(root);
        out.push_str(&tree.render(config));
        out.push('\n');
    }

    let mut reach_list = FieldList::new().title("Query reachability").indent(2);
    reach_list.field("direct dependents", report.direct_dependents.len().to_string());
    reach_list.field("transitive dependents", report.transitive_query_dependents.to_string());
    out.push_str(&reach_list.render(config));

    out
}
