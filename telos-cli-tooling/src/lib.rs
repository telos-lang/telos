//! Source-free static tooling over persisted `CLI_SCHEMA` `.telosc` sections.
//!
//! Shared library consumed by `telos`, `archon`, and `telos-lsp` so no tool
//! duplicates binary schema decoding or executes guest `Self.cli` code.

pub mod completions;
pub mod diff;
pub mod doc;
pub mod lsp;

use telos_compiler_artifact::cli_schema::{CliSchemaLimitsV1, CliSchemaSectionV2};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;
use telos_type_meta::allocation::AllocationBudget;

/// Loads and validates an optional `CLI_SCHEMA` section directly from `.telosc`
/// artifact bytes without touching source files or initializing any VM.
pub fn load_cli_schema_from_bytes(bytes: &[u8]) -> Result<Option<CliSchemaSectionV2>, String> {
    let container_limits = ValidationLimits::default();
    let view = TeloscContainerView::parse(bytes, &container_limits).map_err(|e| e.to_string())?;
    let Some(section_bytes) = view.get_section(SectionKind::CliSchema) else {
        return Ok(None);
    };
    let entry = view
        .directory()
        .iter()
        .find(|e| e.kind == SectionKind::CliSchema)
        .ok_or("missing CLI_SCHEMA directory entry")?;
    if !section_bytes.starts_with(&entry.schema_version.to_le_bytes()) {
        return Err("CLI_SCHEMA directory and payload versions disagree".into());
    }
    let limits = CliSchemaLimitsV1::default();
    let mut budget = AllocationBudget::new(32 * 1024 * 1024);
    CliSchemaSectionV2::decode(section_bytes, &limits, &mut budget)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// A hidden group hides its entire subtree from generated user interfaces.
fn visible_path(
    target: &telos_compiler_artifact::cli_schema::CliTargetSchemaV2,
    cmd: &telos_compiler_artifact::cli_schema::CliCommandNodeV2,
) -> Option<String> {
    let mut names = Vec::new();
    let mut cursor = cmd;
    for _ in 0..=target.commands.len() {
        if cursor.hidden {
            return None;
        }
        names.push(cursor.name.as_str());
        let Some(id) = cursor.parent else {
            names.reverse();
            return Some(names.join(" "));
        };
        cursor = target.commands.iter().find(|c| c.id == id)?;
    }
    None
}
