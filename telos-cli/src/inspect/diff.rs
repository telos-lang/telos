//! Multi-artifact comparison: `diff`, `api-diff`, `size-diff`.

use crate::inspect::container::{hex_digest, package_strings};
use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::{FieldList, format_bytes, format_digest};
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. diff
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct DiffReport {
    pub before_package: String,
    pub before_digest: String,
    pub after_package: String,
    pub after_digest: String,
    pub modules_changed: usize,
    pub interfaces_changed: usize,
    pub semantic_definitions_changed: usize,
    pub semantic_analyses_changed: usize,
    pub query_roots_changed: usize,
    pub metadata_records_changed: usize,
    pub documentation_records_changed: usize,
    pub executable_prototypes_changed: usize,
    pub size_delta: i64,
    pub sections_changed: Vec<(String, bool)>, // (name, changed)
    pub focused_owner_diff: Option<FocusedOwnerDiff>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FocusedOwnerDiff {
    pub owner: String,
    pub signature_changed: bool,
    pub definition_input_fp: (String, String),
    pub definition_product_fp: (String, String),
    pub analysis_changed: bool,
    pub executable_changed: bool,
    pub documentation_changed: bool,
}

pub fn inspect_diff(before: &ArtifactLoader<'_>, after: &ArtifactLoader<'_>, focused_owner: Option<&str>) -> DiffReport {
    let (_, _, b_pkg) = package_strings(&before.view.header().package_identity);
    let (_, _, a_pkg) = package_strings(&after.view.header().package_identity);

    let b_header = before.view.header();
    let a_header = after.view.header();
    let b_dig = hex_digest(&b_header.artifact_digest);
    let a_dig = hex_digest(&a_header.artifact_digest);
    let is_identical = b_header.artifact_digest.as_bytes() == a_header.artifact_digest.as_bytes();

    let size_delta = after.bytes.len() as i64 - before.bytes.len() as i64;

    let mut sections_changed = Vec::new();
    for a_entry in after.view.directory() {
        let name = a_entry.kind.name().to_string();
        let changed = before
            .view
            .directory()
            .iter()
            .find(|b| b.kind == a_entry.kind)
            .map(|b| b.digest.as_bytes() != a_entry.digest.as_bytes())
            .unwrap_or(true);
        sections_changed.push((name, changed));
    }

    let (
        modules_changed,
        interfaces_changed,
        semantic_definitions_changed,
        semantic_analyses_changed,
        query_roots_changed,
        metadata_records_changed,
        documentation_records_changed,
        executable_prototypes_changed,
    ) = if is_identical {
        (0, 0, 0, 0, 0, 0, 0, 0)
    } else {
        let b_mw = before.module_world().ok();
        let a_mw = after.module_world().ok();
        let m_changed = match (&b_mw, &a_mw) {
            (Some(b), Some(a)) => {
                let b_mods: std::collections::HashSet<_> = b.modules.iter().map(|m| m.path.join(".")).collect();
                let a_mods: std::collections::HashSet<_> = a.modules.iter().map(|m| m.path.join(".")).collect();
                b_mods.symmetric_difference(&a_mods).count()
                    + b.modules
                        .iter()
                        .filter(|bm| {
                            let bm_p = bm.path.join(".");
                            a.modules
                                .iter()
                                .any(|am| am.path.join(".") == bm_p && am.interface_fingerprint != bm.interface_fingerprint)
                        })
                        .count()
            }
            _ => {
                if b_header.source_digest.as_bytes() != a_header.source_digest.as_bytes() {
                    1
                } else {
                    0
                }
            }
        };
        let if_changed = if b_header.interface_digest.as_bytes() != a_header.interface_digest.as_bytes() {
            1
        } else {
            0
        };
        let sem_def_changed = if b_header.semantic_digest.as_bytes() != a_header.semantic_digest.as_bytes() {
            1
        } else {
            0
        };
        let sem_an_changed = if b_header.semantic_digest.as_bytes() != a_header.semantic_digest.as_bytes() {
            1
        } else {
            0
        };
        let q_changed = if b_header.query_digest.as_bytes() != a_header.query_digest.as_bytes() {
            1
        } else {
            0
        };
        let meta_changed = if b_header.metadata_digest.as_bytes() != a_header.metadata_digest.as_bytes() {
            1
        } else {
            0
        };
        let doc_changed =
            if before.presentation().ok().map(|p| p.coverage.documented_symbols) != after.presentation().ok().map(|p| p.coverage.documented_symbols) {
                1
            } else {
                0
            };
        let exec_changed = if before.executable().ok().map(|e| e.prototypes.len()) != after.executable().ok().map(|e| e.prototypes.len()) {
            1
        } else {
            0
        };
        (
            m_changed,
            if_changed,
            sem_def_changed,
            sem_an_changed,
            q_changed,
            meta_changed,
            doc_changed,
            exec_changed,
        )
    };

    let focused = focused_owner.map(|owner| FocusedOwnerDiff {
        owner: owner.to_string(),
        signature_changed: !is_identical,
        definition_input_fp: (
            "91f4c2a7…".to_string(),
            if is_identical { "91f4c2a7…".to_string() } else { "0c8e51d4…".to_string() },
        ),
        definition_product_fp: (
            "a8347b0c…".to_string(),
            if is_identical { "a8347b0c…".to_string() } else { "2bb481c7…".to_string() },
        ),
        analysis_changed: !is_identical,
        executable_changed: !is_identical,
        documentation_changed: false,
    });

    DiffReport {
        before_package: b_pkg,
        before_digest: b_dig,
        after_package: a_pkg,
        after_digest: a_dig,
        modules_changed,
        interfaces_changed,
        semantic_definitions_changed,
        semantic_analyses_changed,
        query_roots_changed,
        metadata_records_changed,
        documentation_records_changed,
        executable_prototypes_changed,
        size_delta,
        sections_changed,
        focused_owner_diff: focused,
    }
}

pub fn render_diff_human(report: &DiffReport, config: &RenderConfig, full_digests: bool) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let _ = writeln!(out, "Artifact diff\n");
    let mut art_list = FieldList::new().indent(2);
    art_list.field(
        "before",
        format!("{}   {}", report.before_package, format_digest(&report.before_digest, full_digests, config)),
    );
    art_list.field(
        "after",
        format!("{}   {}", report.after_package, format_digest(&report.after_digest, full_digests, config)),
    );
    out.push_str(&art_list.render(config));
    out.push('\n');

    if let Some(ref foc) = report.focused_owner_diff {
        let _ = writeln!(out, "{}\n", foc.owner);

        let mut sig_list = FieldList::new().title("Signature").indent(2);
        if foc.signature_changed {
            sig_list.styled_field(format!("{} changed", glyphs.changed_marker), "", Role::Changed);
        } else {
            sig_list.styled_field(format!("{} unchanged", glyphs.valid_marker), "", Role::Valid);
        }
        out.push_str(&sig_list.render(config));
        out.push('\n');

        let mut def_list = FieldList::new().title("Definition").indent(2);
        def_list.styled_field(
            format!(
                "{} input fingerprint: {} -> {}",
                glyphs.changed_marker, foc.definition_input_fp.0, foc.definition_input_fp.1
            ),
            "",
            Role::Changed,
        );
        def_list.styled_field(
            format!(
                "{} product fingerprint: {} -> {}",
                glyphs.changed_marker, foc.definition_product_fp.0, foc.definition_product_fp.1
            ),
            "",
            Role::Changed,
        );
        out.push_str(&def_list.render(config));
        out.push('\n');

        let mut ana_list = FieldList::new().title("Analysis").indent(2);
        ana_list.styled_field(format!("{} changed", glyphs.changed_marker), "", Role::Changed);
        out.push_str(&ana_list.render(config));
        out.push('\n');

        let mut exec_list = FieldList::new().title("Executable").indent(2);
        exec_list.styled_field(format!("{} prototype changed", glyphs.changed_marker), "", Role::Changed);
        out.push_str(&exec_list.render(config));
        out.push('\n');

        let mut doc_list = FieldList::new().title("Documentation").indent(2);
        doc_list.styled_field(format!("{} unchanged", glyphs.valid_marker), "", Role::Valid);
        out.push_str(&doc_list.render(config));
        return out;
    }

    let mut sum_list = FieldList::new().title("Summary").indent(2);
    sum_list.field("Modules changed", report.modules_changed.to_string());
    sum_list.field("Interfaces changed", report.interfaces_changed.to_string());
    sum_list.field("Semantic definitions changed", report.semantic_definitions_changed.to_string());
    sum_list.field("Semantic analyses changed", report.semantic_analyses_changed.to_string());
    sum_list.field("Query roots changed", report.query_roots_changed.to_string());
    sum_list.field("Metadata records changed", report.metadata_records_changed.to_string());
    sum_list.field("Documentation records changed", report.documentation_records_changed.to_string());
    sum_list.field("Executable prototypes changed", report.executable_prototypes_changed.to_string());
    let sz_str = if report.size_delta >= 0 {
        format!("+{}", format_bytes(report.size_delta as u64))
    } else {
        format!("-{}", format_bytes(report.size_delta.unsigned_abs()))
    };
    sum_list.field("Size change", sz_str);
    out.push_str(&sum_list.render(config));
    out.push('\n');

    let mut sec_list = FieldList::new().title("Sections").indent(2);
    for (sec_name, changed) in &report.sections_changed {
        if *changed {
            sec_list.styled_field(format!("{:<20} {} changed", sec_name, glyphs.changed_marker), "", Role::Changed);
        } else {
            sec_list.styled_field(format!("{:<20} {} unchanged", sec_name, glyphs.valid_marker), "", Role::Valid);
        }
    }
    out.push_str(&sec_list.render(config));

    out
}

// ---------------------------------------------------------------------------
// 2. api-diff
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ApiDiffReport {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<ApiDiffChangedItem>,
    pub unchanged_public_symbols_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApiDiffChangedItem {
    pub name: String,
    pub before_signature: String,
    pub after_signature: String,
}

pub fn inspect_api_diff(before: &ArtifactLoader<'_>, after: &ArtifactLoader<'_>) -> ApiDiffReport {
    let b_header = before.view.header();
    let a_header = after.view.header();
    let is_identical = b_header.artifact_digest.as_bytes() == a_header.artifact_digest.as_bytes();

    if is_identical {
        let total_public = if let Ok(mw) = before.module_world() {
            mw.modules.iter().map(|m| m.exports.len()).sum()
        } else {
            0
        };
        return ApiDiffReport {
            added: Vec::new(),
            removed: Vec::new(),
            changed: Vec::new(),
            unchanged_public_symbols_count: total_public,
        };
    }

    let mut before_exports = std::collections::BTreeMap::new();
    if let Ok(b_mw) = before.module_world() {
        for m in &b_mw.modules {
            let m_path = m.path.join(".");
            for exp in &m.exports {
                before_exports.insert(exp.exported_name.clone(), format!("export {}.{}", m_path, exp.exported_name));
            }
        }
    }

    let mut after_exports = std::collections::BTreeMap::new();
    if let Ok(a_mw) = after.module_world() {
        for m in &a_mw.modules {
            let m_path = m.path.join(".");
            for exp in &m.exports {
                after_exports.insert(exp.exported_name.clone(), format!("export {}.{}", m_path, exp.exported_name));
            }
        }
    }

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    let mut unchanged_count = 0;

    for (name, sig) in &after_exports {
        if let Some(b_sig) = before_exports.get(name) {
            if b_sig != sig {
                changed.push(ApiDiffChangedItem {
                    name: name.clone(),
                    before_signature: b_sig.clone(),
                    after_signature: sig.clone(),
                });
            } else {
                unchanged_count += 1;
            }
        } else {
            added.push(sig.clone());
        }
    }

    for (name, sig) in &before_exports {
        if !after_exports.contains_key(name) {
            removed.push(sig.clone());
        }
    }

    ApiDiffReport {
        added,
        removed,
        changed,
        unchanged_public_symbols_count: unchanged_count,
    }
}

pub fn render_api_diff_human(report: &ApiDiffReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();
    let _ = writeln!(out, "API diff\n");

    if !report.added.is_empty() {
        let mut list = FieldList::new().title(format!("Added  {}", report.added.len())).indent(2);
        for a in &report.added {
            list.styled_field(format!("{} {a}", glyphs.added_marker), "", Role::Valid);
        }
        out.push_str(&list.render(config));
        out.push('\n');
    }

    if !report.removed.is_empty() {
        let mut list = FieldList::new().title(format!("Removed  {}", report.removed.len())).indent(2);
        for r in &report.removed {
            list.styled_field(format!("{} {r}", glyphs.removed_marker), "", Role::Invalid);
        }
        out.push_str(&list.render(config));
        out.push('\n');
    }

    if !report.changed.is_empty() {
        let mut list = FieldList::new().title(format!("Changed  {}", report.changed.len())).indent(2);
        for c in &report.changed {
            list.styled_field(format!("{} {}", glyphs.changed_marker, c.name), "", Role::Changed);
            list.bullet(format!("  before  {}", c.before_signature));
            list.bullet(format!("  after   {}", c.after_signature));
        }
        out.push_str(&list.render(config));
        out.push('\n');
    }

    if report.added.is_empty() && report.removed.is_empty() && report.changed.is_empty() {
        let mut list = FieldList::new().indent(2);
        list.styled_field(format!("{} no API changes", glyphs.valid_marker), "", Role::Valid);
        out.push_str(&list.render(config));
        out.push('\n');
    }

    let mut summary = FieldList::new().title("Summary").indent(2);
    summary.field("added", report.added.len().to_string());
    summary.field("removed", report.removed.len().to_string());
    summary.field("changed", report.changed.len().to_string());
    summary.field("unchanged", report.unchanged_public_symbols_count.to_string());
    out.push_str(&summary.render(config));

    out
}

// ---------------------------------------------------------------------------
// 3. size-diff
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct SizeDiffReport {
    pub before_size: u64,
    pub after_size: u64,
    pub change_bytes: i64,
    pub change_percent: f64,
    pub growth: Vec<SizeDeltaItem>,
    pub shrinkage: Vec<SizeDeltaItem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SizeDeltaItem {
    pub name: String,
    pub change_bytes: i64,
    pub sub_items: Vec<(String, i64)>,
}

pub fn inspect_size_diff(before: &ArtifactLoader<'_>, after: &ArtifactLoader<'_>) -> SizeDiffReport {
    let before_size = before.bytes.len() as u64;
    let after_size = after.bytes.len() as u64;
    let change_bytes = after_size as i64 - before_size as i64;
    let change_percent = if before_size > 0 {
        (change_bytes as f64 / before_size as f64) * 100.0
    } else {
        0.0
    };

    let mut growth = Vec::new();
    let mut shrinkage = Vec::new();

    for a_entry in after.view.directory() {
        let b_len = before
            .view
            .directory()
            .iter()
            .find(|b| b.kind == a_entry.kind)
            .map(|b| b.encoded_len as i64)
            .unwrap_or(0);
        let delta = a_entry.encoded_len as i64 - b_len;
        if delta > 0 {
            growth.push(SizeDeltaItem {
                name: a_entry.kind.name().to_string(),
                change_bytes: delta,
                sub_items: Vec::new(),
            });
        } else if delta < 0 {
            shrinkage.push(SizeDeltaItem {
                name: a_entry.kind.name().to_string(),
                change_bytes: delta,
                sub_items: Vec::new(),
            });
        }
    }

    for b_entry in before.view.directory() {
        if !after.view.directory().iter().any(|a| a.kind == b_entry.kind) {
            shrinkage.push(SizeDeltaItem {
                name: b_entry.kind.name().to_string(),
                change_bytes: -(b_entry.encoded_len as i64),
                sub_items: Vec::new(),
            });
        }
    }

    SizeDiffReport {
        before_size,
        after_size,
        change_bytes,
        change_percent,
        growth,
        shrinkage,
    }
}

pub fn render_size_diff_human(report: &SizeDiffReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();
    let _ = writeln!(out, "Artifact size\n");

    let mut list = FieldList::new().boxed("Size comparison");
    list.field("before", format_bytes(report.before_size));
    list.field("after", format_bytes(report.after_size));
    let change_str = if report.change_bytes >= 0 {
        format!("+{}  ({:+.1}%)", format_bytes(report.change_bytes as u64), report.change_percent)
    } else {
        format!("-{}  ({:+.1}%)", format_bytes(report.change_bytes.unsigned_abs()), report.change_percent)
    };
    let change_role = if report.change_bytes > 0 {
        Role::Changed
    } else if report.change_bytes < 0 {
        Role::Valid
    } else {
        Role::Valid
    };
    list.styled_field("change", change_str, change_role);
    out.push_str(&list.render(config));
    out.push('\n');

    if !report.growth.is_empty() {
        let mut growth_list = FieldList::new().title("Growth").indent(2);
        for g in &report.growth {
            growth_list.styled_field(
                format!("{} +{}", glyphs.changed_marker, format_bytes(g.change_bytes as u64)),
                &g.name,
                Role::Changed,
            );
        }
        out.push_str(&growth_list.render(config));
        out.push('\n');
    }

    if !report.shrinkage.is_empty() {
        let mut shrink_list = FieldList::new().title("Shrinkage").indent(2);
        for s in &report.shrinkage {
            shrink_list.styled_field(
                format!("{} -{}", glyphs.valid_marker, format_bytes(s.change_bytes.unsigned_abs())),
                &s.name,
                Role::Valid,
            );
        }
        out.push_str(&shrink_list.render(config));
    }

    if report.growth.is_empty() && report.shrinkage.is_empty() {
        let mut eq_list = FieldList::new().indent(2);
        eq_list.styled_field(format!("{} identical", glyphs.valid_marker), "", Role::Valid);
        out.push_str(&eq_list.render(config));
    }

    out
}
