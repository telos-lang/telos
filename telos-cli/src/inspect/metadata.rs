//! Runtime metadata inspection: `metadata`.

use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::RenderConfig;
use serde::Serialize;
use std::fmt::Write as _;

#[derive(Clone, Debug, Serialize)]
pub struct MetadataReport {
    pub wrapper_schema: u16,
    pub inner_schema: u16,
    pub profile: String,
    pub identity_mode: String,
    pub preflight_tokens: u32,
    pub preflight_containers: u32,
    pub preflight_max_nesting: u16,
    pub types_count: usize,
    pub callables_count: usize,
    pub fields_count: usize,
    pub static_members_count: usize,
    pub conformances_count: usize,
    pub records_count: usize,
    pub focused_owner: Option<String>,
}

pub fn inspect_metadata(loader: &ArtifactLoader<'_>, focused_owner: Option<&str>) -> Result<MetadataReport, String> {
    let meta = loader.metadata().map_err(|e| e.to_string())?;

    // Derive content counts from semantic world when available.
    let (types_count, callables_count, conformances_count) = if let Ok(sw) = loader.semantic_world() {
        (
            sw.structural_contracts.declaration_shells.len(),
            sw.callable_signatures.len(),
            sw.conformance_heads.len(),
        )
    } else {
        (0, 0, 0)
    };

    let fields_count = if let Ok(sw) = loader.semantic_world() {
        sw.type_member_declarations.len()
    } else {
        0
    };

    let static_members_count = if let Ok(sw) = loader.semantic_world() {
        sw.static_definitions.len()
    } else {
        0
    };

    Ok(MetadataReport {
        wrapper_schema: meta.wrapper_version,
        inner_schema: meta.inner_schema_version,
        profile: format!("{:?}", meta.profile),
        identity_mode: format!("{:?}", meta.identity_mode),
        preflight_tokens: meta.preflight_tokens,
        preflight_containers: meta.preflight_containers,
        preflight_max_nesting: meta.preflight_nesting,
        types_count,
        callables_count,
        fields_count,
        static_members_count,
        conformances_count,
        records_count: meta.preflight_tokens as usize,
        focused_owner: focused_owner.map(|s| s.to_string()),
    })
}

pub fn render_metadata_human(report: &MetadataReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Runtime metadata\n");

    if let Some(ref owner) = report.focused_owner {
        let mut own_list = FieldList::new().title("Owner").indent(2);
        own_list.bullet(owner);
        own_list.field("records", "retained");
        out.push_str(&own_list.render(config));
        return out;
    }

    let mut env_list = FieldList::new().title("Envelope").indent(2);
    env_list.field("wrapper schema", format!("v{}", report.wrapper_schema));
    env_list.field("inner schema", format!("v{}", report.inner_schema));
    env_list.field("profile", &report.profile);
    env_list.field("identity mode", &report.identity_mode);
    out.push_str(&env_list.render(config));
    out.push('\n');

    let mut pre_list = FieldList::new().title("Preflight").indent(2);
    pre_list.field("tokens", report.preflight_tokens.to_string());
    pre_list.field("containers", report.preflight_containers.to_string());
    pre_list.field("max nesting", report.preflight_max_nesting.to_string());
    out.push_str(&pre_list.render(config));
    out.push('\n');

    let mut cont_list = FieldList::new().title("Contents").indent(2);
    cont_list.field("Types", report.types_count.to_string());
    cont_list.field("Callables", report.callables_count.to_string());
    cont_list.field("Fields", report.fields_count.to_string());
    cont_list.field("Static members", report.static_members_count.to_string());
    cont_list.field("Conformances", report.conformances_count.to_string());
    cont_list.field("Records", report.records_count.to_string());
    out.push_str(&cont_list.render(config));

    out
}
