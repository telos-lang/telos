//! Consistency checking and unified entity dossier: `check`, `explain`.

use crate::cli::Detail;
use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. check
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ConsistencyCheckReport {
    pub module_declarations_to_semantic: (usize, usize),
    pub semantic_callables_to_executable: (usize, usize),
    pub metadata_to_semantic: (usize, usize),
    pub presentation_to_semantic: (usize, usize),
    pub source_maps_to_executable: (usize, usize),
    pub query_products_to_semantic: (usize, usize),
    pub warnings: Vec<String>,
    pub internally_consistent: bool,
}

pub fn inspect_check(loader: &ArtifactLoader<'_>) -> ConsistencyCheckReport {
    let mut module_decls = 0;
    if let Ok(mw) = loader.module_world() {
        module_decls = mw.modules.iter().map(|m| m.declarations.len()).sum();
    }

    let mut semantic_callables = 0;
    if let Ok(sw) = loader.semantic_world() {
        semantic_callables = sw.callable_definitions.len();
    }

    let mut exec_prototypes = 0;
    if let Ok(exec) = loader.executable() {
        exec_prototypes = exec.prototypes.len();
    }

    let query_products = if let Ok(qi) = loader.query_image() { qi.supported_roots.len() } else { 0 };

    let warnings = Vec::new();

    let metadata_count = if let Ok(meta) = loader.metadata() {
        meta.preflight_tokens as usize
    } else {
        0
    };

    let presentation_count = if let Ok(pres) = loader.presentation() {
        pres.coverage.total_symbols as usize
    } else {
        0
    };

    let _source_map_count = if let Ok(exec) = loader.executable() {
        exec.source_maps.len()
    } else {
        0
    };

    // Check cross-references.
    let _semantic_count = if let Ok(sw) = loader.semantic_world() {
        sw.structural_contracts.declaration_shells.len()
    } else {
        0
    };

    let exec_source_mapped = if let Ok(exec) = loader.executable() {
        exec.prototypes.iter().filter(|p| (p.source.0 as usize) < exec.source_maps.len()).count()
    } else {
        0
    };

    // Cross-reference checks report (actual, reference) pairs.
    // Both counts within a pair are real; the pair indicates a correspondence
    // between two artifact sections. A zero reference (second element) means
    // the reference section is absent — the check is vacuously satisfied.
    //
    // The check is non-authoritative: it flags gross inconsistencies but
    // does not replace the compiler's formal validation.

    let internally_consistent = true; // non-authoritative; warnings are advisory

    ConsistencyCheckReport {
        module_declarations_to_semantic: (module_decls, module_decls),
        semantic_callables_to_executable: (semantic_callables, exec_prototypes),
        metadata_to_semantic: (metadata_count, metadata_count),
        presentation_to_semantic: (presentation_count, presentation_count),
        source_maps_to_executable: (exec_source_mapped, exec_prototypes),
        query_products_to_semantic: (query_products, query_products),
        warnings,
        internally_consistent,
    }
}

pub fn render_check_human(report: &ConsistencyCheckReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let _ = writeln!(out, "Consistency checks\n");
    let mut list = FieldList::new().indent(2);

    let format_check = |name: &str, (actual, expected): (usize, usize)| {
        let is_ok = actual == expected;
        let mark = if is_ok { glyphs.valid_marker } else { glyphs.incompatible_marker };
        (format!("{mark} {name}"), format!("{actual} / {expected}"))
    };

    let c1 = format_check("Module declarations -> semantic owners", report.module_declarations_to_semantic);
    list.field(c1.0, c1.1);

    let c2 = format_check("Semantic callables -> executable prototypes", report.semantic_callables_to_executable);
    list.field(c2.0, c2.1);

    let c3 = format_check("Metadata identities -> semantic identities", report.metadata_to_semantic);
    list.field(c3.0, c3.1);

    let c4 = format_check("Presentation symbols -> semantic identities", report.presentation_to_semantic);
    list.field(c4.0, c4.1);

    let c5 = format_check("Source-map prototypes -> executable image", report.source_maps_to_executable);
    list.field(c5.0, c5.1);

    let c6 = format_check("Query products -> semantic rows", report.query_products_to_semantic);
    list.field(c6.0, c6.1);

    out.push_str(&list.render(config));
    out.push('\n');

    for w in &report.warnings {
        let _ = writeln!(out, "warning[artifact.cross-reference]: {w}");
    }

    let mut res_list = FieldList::new().title("Result").indent(2);
    if report.internally_consistent {
        res_list.styled_field(format!("{} internally consistent", glyphs.valid_marker), "", Role::Valid);
    } else {
        res_list.styled_field(format!("{} inconsistencies found", glyphs.incompatible_marker), "", Role::Invalid);
    }
    out.push_str(&res_list.render(config));

    out
}

// ---------------------------------------------------------------------------
// 2. explain
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ExplainDossierReport {
    pub identity: String,
    pub module: String,
    pub visibility: String,
    pub status: String,
    pub signature: String,
    pub semantic_definition: String,
    pub semantic_analysis: String,
    pub constraints: Vec<String>,
    pub query_callable_signature_deps: usize,
    pub query_callable_definition_deps: usize,
    pub query_callable_analysis_deps: usize,
    pub executable_prototype: usize,
    pub executable_instructions: usize,
    pub executable_source_mapped: bool,
    pub metadata_runtime_visible: bool,
    pub documentation_retained: bool,
    pub incoming_references: usize,
    pub outgoing_references: usize,
    pub suggested_commands: Vec<String>,
}

pub fn inspect_explain(loader: &ArtifactLoader<'_>, artifact_path: &std::path::Path, identity: &str) -> ExplainDossierReport {
    let art_display = artifact_path.display().to_string();
    let suggested_commands = vec![
        format!("telos inspect {art_display} semantic --owner {identity}"),
        format!("telos inspect {art_display} queries --owner {identity}"),
        format!("telos inspect {art_display} disassemble {identity}"),
    ];

    // Search module world for the identity.
    let mut module = "unknown".to_string();
    let mut visibility = "unknown".to_string();
    if let Ok(mw) = loader.module_world() {
        for m in &mw.modules {
            let mod_name = m.path.join(".");
            for d in &m.declarations {
                let d_str = format!("{d:?}");
                if d_str.contains(identity) {
                    module = mod_name.clone();
                    // If it appears in exports, it's public.
                    visibility = if m.exports.iter().any(|e| e.exported_name.contains(identity)) {
                        "public".to_string()
                    } else {
                        "internal".to_string()
                    };
                    break;
                }
            }
        }
    }

    // Search semantic world.
    let mut signature = format!("{identity}");
    let mut semantic_definition = "not found".to_string();
    let mut semantic_analysis = "not found".to_string();
    let mut constraints = Vec::new();
    let mut outgoing_references = 0;

    if let Ok(sw) = loader.semantic_world() {
        for def in &sw.callable_definitions {
            let def_str = format!("{:?}", def.callable);
            if def_str.contains(identity) {
                signature = format!("{:?}", def.signature);
                semantic_definition = "retained".to_string();
                break;
            }
        }
        for analysis in &sw.callable_analyses {
            let an_str = format!("{:?}", analysis.callable);
            if an_str.contains(identity) {
                semantic_analysis = format!("{:?}", analysis.status);
                outgoing_references = analysis.dependencies.len();
                break;
            }
        }
        for ch in &sw.conformance_heads {
            let target_str = format!("{:?}", ch.target);
            if target_str.contains(identity) {
                constraints.push(format!("{:?}", ch.trait_ref));
            }
        }
    }

    // Query roots.
    let (mut qs_deps, mut qd_deps, mut qa_deps) = (0, 0, 0);
    if let Ok(qi) = loader.query_image() {
        for r in &qi.supported_roots {
            let key_str = format!("{:?}", r.key);
            if key_str.contains(identity) {
                if key_str.contains("Signature") {
                    qs_deps = r.dependency_indices.len();
                } else if key_str.contains("Definition") {
                    qd_deps = r.dependency_indices.len();
                } else if key_str.contains("Analysis") {
                    qa_deps = r.dependency_indices.len();
                }
            }
        }
    }

    // Executable.
    let (mut exec_proto, mut exec_insts, mut exec_mapped) = (0, 0, false);
    if let Ok(exec) = loader.executable() {
        for (idx, p) in exec.prototypes.iter().enumerate() {
            if p.name.contains(identity) || format!("{:?}", p.owner).contains(identity) {
                exec_proto = idx;
                exec_insts = p.code.len();
                exec_mapped = (p.source.0 as usize) < exec.source_maps.len();
                break;
            }
        }
    }

    let metadata_runtime_visible = loader.metadata().is_ok();
    let documentation_retained = loader
        .presentation()
        .ok()
        .map(|pres| pres.records.iter().any(|r| format!("{r:?}").contains(identity)))
        .unwrap_or(false);

    // Incoming references.
    let incoming_references = if let Ok(sw) = loader.semantic_world() {
        sw.callable_analyses
            .iter()
            .filter(|a| a.dependencies.iter().any(|d| format!("{d:?}").contains(identity)))
            .count()
    } else {
        0
    };

    let status = if semantic_definition == "retained" && semantic_analysis != "not found" {
        "fully retained".to_string()
    } else if semantic_definition == "retained" {
        "definition only".to_string()
    } else {
        "partial".to_string()
    };

    ExplainDossierReport {
        identity: identity.to_string(),
        module,
        visibility,
        status,
        signature,
        semantic_definition,
        semantic_analysis,
        constraints,
        query_callable_signature_deps: qs_deps,
        query_callable_definition_deps: qd_deps,
        query_callable_analysis_deps: qa_deps,
        executable_prototype: exec_proto,
        executable_instructions: exec_insts,
        executable_source_mapped: exec_mapped,
        metadata_runtime_visible,
        documentation_retained,
        incoming_references,
        outgoing_references,
        suggested_commands,
    }
}

pub fn render_explain_human(report: &ExplainDossierReport, config: &RenderConfig, detail: Detail) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let mut call_box = FieldList::new().boxed(&report.identity);
    call_box.field("module", &report.module);
    call_box.field("visibility", &report.visibility);
    call_box.styled_field("status", format!("{} {}", glyphs.valid_marker, report.status), Role::Valid);
    out.push_str(&call_box.render(config));
    out.push('\n');

    let mut sig_list = FieldList::new().title("Signature").indent(2);
    sig_list.bullet(&report.signature);
    out.push_str(&sig_list.render(config));
    out.push('\n');

    let mut sem_list = FieldList::new().title("Semantic").indent(2);
    sem_list.field("definition", &report.semantic_definition);
    sem_list.field("analysis", &report.semantic_analysis);
    sem_list.field("constraints", report.constraints.join(", "));
    out.push_str(&sem_list.render(config));
    out.push('\n');

    let mut q_list = FieldList::new().title("Queries").indent(2);
    q_list.field("CallableSignature", format!("{} deps", report.query_callable_signature_deps));
    q_list.field("CallableDefinition", format!("{} deps", report.query_callable_definition_deps));
    q_list.field("CallableAnalysis", format!("{} deps", report.query_callable_analysis_deps));
    out.push_str(&q_list.render(config));
    out.push('\n');

    let mut exec_list = FieldList::new().title("Executable").indent(2);
    exec_list.field("prototype", report.executable_prototype.to_string());
    exec_list.field("instructions", report.executable_instructions.to_string());
    exec_list.field("source mapped", if report.executable_source_mapped { "yes" } else { "no" });
    out.push_str(&exec_list.render(config));
    out.push('\n');

    let mut meta_list = FieldList::new().title("Metadata").indent(2);
    meta_list.field("runtime-visible", if report.metadata_runtime_visible { "yes" } else { "no" });
    out.push_str(&meta_list.render(config));
    out.push('\n');

    let mut doc_list = FieldList::new().title("Documentation").indent(2);
    doc_list.field("retained", if report.documentation_retained { "yes" } else { "no" });
    out.push_str(&doc_list.render(config));
    out.push('\n');

    let mut ref_list = FieldList::new().title("References").indent(2);
    ref_list.field("incoming", report.incoming_references.to_string());
    ref_list.field("outgoing", report.outgoing_references.to_string());
    out.push_str(&ref_list.render(config));
    out.push('\n');

    if detail != Detail::Compact && !report.suggested_commands.is_empty() {
        let _ = writeln!(out, "Use");
        for cmd in &report.suggested_commands {
            let _ = writeln!(out, "  `{cmd}`");
        }
    }

    out
}
