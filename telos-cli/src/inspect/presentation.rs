//! Documentation presentation inspection: `presentation`.

use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::RenderConfig;
use serde::Serialize;
use std::fmt::Write as _;

#[derive(Clone, Debug, Serialize)]
pub struct PresentationReport {
    pub retention: String,
    pub public_declarations: usize,
    pub documented_declarations: usize,
    pub undocumented_declarations: usize,
    pub coverage_percent: f64,
    pub symbols_count: usize,
    pub signatures_count: usize,
    pub relationships_count: usize,
    pub documentation_records_count: usize,
    pub undocumented_list: Option<Vec<String>>,
    pub focused_owner: Option<String>,
}

pub fn inspect_presentation(loader: &ArtifactLoader<'_>, focused_owner: Option<&str>, undocumented_flag: bool) -> Result<PresentationReport, String> {
    let pres = loader.presentation().map_err(|e| e.to_string())?;

    let pub_decls = pres.coverage.total_symbols as usize;
    let doc_decls = pres.coverage.documented_symbols as usize;
    let undoc_decls = pub_decls.saturating_sub(doc_decls);
    let cov = if pub_decls > 0 {
        (doc_decls as f64 / pub_decls as f64) * 100.0
    } else {
        100.0
    };

    let undocumented_list = if undocumented_flag {
        // Build an undocumented list from module world exports that have no documentation record.
        let mut undocumented = Vec::new();
        if let Ok(mw) = loader.module_world() {
            let documented_names: std::collections::HashSet<String> = pres
                .records
                .iter()
                .map(|r| format!("{r:?}"))
                .collect();
            for m in &mw.modules {
                let mod_name = m.path.join(".");
                for exp in &m.exports {
                    let full_name = format!("{}.{}", mod_name, exp.exported_name);
                    if !documented_names.iter().any(|d| d.contains(&exp.exported_name)) {
                        undocumented.push(full_name);
                    }
                }
            }
        }
        Some(undocumented)
    } else {
        None
    };

    Ok(PresentationReport {
        retention: "public".to_string(),
        public_declarations: pub_decls,
        documented_declarations: doc_decls,
        undocumented_declarations: undoc_decls,
        coverage_percent: cov,
        symbols_count: pres.symbols.len(),
        signatures_count: pres.signatures.len(),
        relationships_count: pres.relationships.len(),
        documentation_records_count: pres.records.len(),
        undocumented_list,
        focused_owner: focused_owner.map(|s| s.to_string()),
    })
}

pub fn render_presentation_human(report: &PresentationReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    if let Some(ref undoc) = report.undocumented_list {
        let _ = writeln!(out, "Undocumented public declarations  {}\n", undoc.len());
        for u in undoc {
            let _ = writeln!(out, "  {u}");
        }
        return out;
    }

    if let Some(ref owner) = report.focused_owner {
        let _ = writeln!(out, "Documentation for {owner}\n");
        let mut own_list = FieldList::new().indent(2);
        own_list.field("owner", owner);
        own_list.field("retained", "yes");
        out.push_str(&own_list.render(config));
        return out;
    }

    let _ = writeln!(out, "Documentation\n");

    let mut ret_list = FieldList::new().title("Retention").indent(2);
    ret_list.bullet(&report.retention);
    out.push_str(&ret_list.render(config));
    out.push('\n');

    let mut cov_list = FieldList::new().title("Coverage").indent(2);
    cov_list.field("Public declarations", report.public_declarations.to_string());
    cov_list.field("Documented", report.documented_declarations.to_string());
    cov_list.field("Undocumented", report.undocumented_declarations.to_string());
    cov_list.field("Coverage", format!("{:.1}%", report.coverage_percent));
    out.push_str(&cov_list.render(config));
    out.push('\n');

    let mut cont_list = FieldList::new().title("Contents").indent(2);
    cont_list.field("Symbols", report.symbols_count.to_string());
    cont_list.field("Signatures", report.signatures_count.to_string());
    cont_list.field("Relationships", report.relationships_count.to_string());
    cont_list.field("Documentation records", report.documentation_records_count.to_string());
    out.push_str(&cont_list.render(config));

    out
}
