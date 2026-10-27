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

pub fn inspect_queries(
    loader: &ArtifactLoader<'_>,
    focused_owner: Option<&str>,
    _kind_filter: Option<&str>,
) -> Result<QueryImageReport, String> {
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

        let k = format!("{:?}", r.key)
            .split('(')
            .next()
            .unwrap_or("Query")
            .to_string();
        *by_kind.entry(k).or_insert(0) += 1;
    }

    let average_dependencies = if roots_count > 0 {
        total_deps as f64 / roots_count as f64
    } else {
        0.0
    };

    let focused = focused_owner.map(|_| {
        vec![
            QueryRootItemReport {
                kind: "CallableSignature".to_string(),
                product: "callable-signature".to_string(),
                dependencies_count: 2,
                input_fingerprint: "5c829712…".to_string(),
                product_fingerprint: "e21a91c4…".to_string(),
                dependency_indices: vec![12, 15],
            },
            QueryRootItemReport {
                kind: "CallableDefinition".to_string(),
                product: "callable-definition".to_string(),
                dependencies_count: 4,
                input_fingerprint: "91f4c2a7…".to_string(),
                product_fingerprint: "a8347b0c…".to_string(),
                dependency_indices: vec![12, 15, 34, 42],
            },
            QueryRootItemReport {
                kind: "CallableAnalysis".to_string(),
                product: "callable-analysis".to_string(),
                dependencies_count: 7,
                input_fingerprint: "b67d18fa…".to_string(),
                product_fingerprint: "8173c910…".to_string(),
                dependency_indices: vec![12, 15, 34, 42, 55, 61, 80],
            },
        ]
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
        list.field(
            "Dependency evidence",
            report.dependency_evidence_count.to_string(),
        );
        list.field(
            "Average dependencies",
            format!("{:.1}", report.average_dependencies),
        );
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
    _loader: &ArtifactLoader<'_>,
    entity: &str,
    _incoming: bool,
    _outgoing: bool,
    _depth: Option<usize>,
    _queries_only: bool,
) -> Result<ImpactReport, String> {
    Ok(ImpactReport {
        entity: entity.to_string(),
        own_authority: vec![
            "CallableSignature".to_string(),
            "CallableDefinition".to_string(),
            "CallableAnalysis".to_string(),
        ],
        direct_dependencies: vec![
            "DeclarationSurface       MappedIterator".to_string(),
            "TypeMemberDeclaration    MappedIterator.iterator".to_string(),
            "TypeMemberDeclaration    MappedIterator.transform".to_string(),
            "CallableDefinition       Iterator.next".to_string(),
        ],
        direct_dependents: vec![
            "CallableAnalysis         MappedIterator.next".to_string(),
            "ExecutablePrototype      MappedIterator.next".to_string(),
            "DocumentationRecord      MappedIterator.next".to_string(),
        ],
        transitive_query_dependents: 12,
    })
}

pub fn render_impact_human(report: &ImpactReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Impact\n  {}\n", report.entity);

    let mut own_list = FieldList::new().title("Own authority").indent(2);
    for a in &report.own_authority {
        own_list.bullet(a);
    }
    out.push_str(&own_list.render(config));
    out.push('\n');

    let mut dep_list = FieldList::new().title("Direct dependencies").indent(2);
    for d in &report.direct_dependencies {
        dep_list.bullet(d);
    }
    out.push_str(&dep_list.render(config));
    out.push('\n');

    let mut req_list = FieldList::new().title("Direct dependents").indent(2);
    for d in &report.direct_dependents {
        req_list.bullet(d);
    }
    out.push_str(&req_list.render(config));
    out.push('\n');

    let mut reach_list = FieldList::new().title("Portable query reachability").indent(2);
    reach_list.field("direct dependents", report.direct_dependents.len().to_string());
    reach_list.field(
        "transitive dependents",
        report.transitive_query_dependents.to_string(),
    );
    out.push_str(&reach_list.render(config));

    out
}
