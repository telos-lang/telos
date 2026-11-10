//! Container-level inspection commands: `summary`, `header`, `sections`, `size`.

use crate::cli::Detail;
use crate::inspect::loader::ArtifactLoader;
use crate::inspect::protocol::{ArtifactMeta, PackageMeta};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::header::TeloscCapabilities;
use telos_compiler_artifact::identity::TeloscPackageIdentity;
use telos_compiler_artifact::module_world_v8::MODULE_WORLD_SCHEMA_V8;
use telos_compiler_artifact::section::{SectionFlags, SectionKind};
use telos_diagnostics::primitives::{FieldList, MeterBar, Table, TableCell, TableColumn, format_bytes, format_digest};
use telos_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::fmt::Write as _;

pub fn hex_digest(digest: &ArtifactDigest) -> String {
    digest.as_bytes().iter().fold(String::with_capacity(64), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

pub fn package_strings(identity: &TeloscPackageIdentity) -> (String, String, String) {
    match identity {
        TeloscPackageIdentity::Builtin { namespace, version } => (namespace.to_string(), version.to_string(), format!("{namespace}@{version}")),
        TeloscPackageIdentity::Package { package, version } => (package.to_string(), version.to_string(), format!("{package}@{version}")),
    }
}

pub fn artifact_meta(loader: &ArtifactLoader<'_>) -> ArtifactMeta {
    let header = loader.view.header();
    let (name, version, _) = package_strings(&header.package_identity);
    ArtifactMeta {
        package: PackageMeta { name, version },
        artifact_digest: hex_digest(&header.artifact_digest),
    }
}

// ---------------------------------------------------------------------------
// 1. summary
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct SummaryReport {
    pub package: String,
    pub digest: String,
    pub file_size: u64,
    pub container_valid: bool,
    pub capabilities: Vec<String>,
    pub schemas: Vec<(String, u32)>,
    /// Module-world section schema, reported explicitly because inspection
    /// also supports legacy worlds that lack final linked-route authority.
    pub module_world_schema: Option<u32>,
    /// Whether the decoded module-world section carries complete linked-route
    /// authority for source-free materialization.
    pub linked_route_authority: Option<LinkedRouteAuthorityStatus>,
    pub modules_count: Option<usize>,
    pub declarations_count: Option<usize>,
    pub exported_declarations_count: Option<usize>,
    pub callable_signatures_count: Option<usize>,
    pub callable_definitions_count: Option<usize>,
    pub callable_analyses_count: Option<usize>,
    pub query_roots_count: Option<usize>,
    pub conformances_count: Option<usize>,
    pub metadata_records_count: Option<usize>,
    pub documentation_records_count: Option<usize>,
    pub executable_prototypes_count: Option<usize>,
    pub external_projects_count: Option<usize>,
    pub external_modules_count: Option<usize>,
    pub sections: Vec<SectionSummaryRow>,
    pub public_symbols_count: Option<usize>,
    pub documented_symbols_count: Option<usize>,
    pub documentation_coverage_percent: Option<f64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkedRouteAuthorityStatus {
    /// Schema 8 preserves final canonical linked-route targets.
    Complete,
    /// Schemas 2 through 7 remain inspectable but lack schema-8 authority.
    IncompleteLegacy,
}

fn linked_route_authority_status(
    schema: Option<u32>,
    module_world_decoded: bool,
) -> Option<LinkedRouteAuthorityStatus> {
    if !module_world_decoded {
        return None;
    }
    match schema {
        Some(MODULE_WORLD_SCHEMA_V8) => Some(LinkedRouteAuthorityStatus::Complete),
        Some(2..=7) => Some(LinkedRouteAuthorityStatus::IncompleteLegacy),
        _ => None,
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct SectionSummaryRow {
    pub name: String,
    pub schema: u32,
    pub encoded_size: u64,
}

pub fn inspect_summary(loader: &ArtifactLoader<'_>) -> SummaryReport {
    let header = loader.view.header();
    let (_, _, package) = package_strings(&header.package_identity);

    let caps = &header.capabilities;
    let mut capabilities = Vec::new();
    if caps.contains(TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1) {
        capabilities.push("compiler image".to_string());
    }
    if caps.contains(TeloscCapabilities::RUNTIME_PUBLIC_METADATA) {
        capabilities.push("runtime metadata".to_string());
    }
    if caps.contains(TeloscCapabilities::PRESENTATION) {
        capabilities.push("presentation".to_string());
    }
    if caps.contains(TeloscCapabilities::SOURCE_MAPS) {
        capabilities.push("source maps".to_string());
    }
    if caps.contains(TeloscCapabilities::PORTABLE_EXECUTABLE) {
        capabilities.push("portable executable".to_string());
    }

    let schemas = vec![
        ("container".to_string(), header.container_schema),
        ("semantic model".to_string(), header.semantic_model_version),
        ("module ABI".to_string(), header.module_semantic_abi),
        ("semantic ABI".to_string(), header.semantic_artifact_abi),
        ("query ABI".to_string(), header.query_fingerprint_abi),
        ("metadata schema".to_string(), header.type_metadata_schema_version),
    ];

    let mut modules_count = None;
    let mut declarations_count = None;
    let mut exported_declarations_count = None;
    let mut external_projects_count = None;
    let mut external_modules_count = None;
    let module_world_schema = loader.module_world_schema();
    let linked_route_authority =
        linked_route_authority_status(module_world_schema, loader.module_world().is_ok());

    if let Ok(mw) = loader.module_world() {
        modules_count = Some(mw.modules.len());
        let decls = mw.modules.iter().map(|m| m.declarations.len()).sum();
        declarations_count = Some(decls);
        let exports = mw.modules.iter().map(|m| m.exports.len()).sum();
        exported_declarations_count = Some(exports);
        external_projects_count = Some(mw.external_projects.len());
        external_modules_count = Some(mw.external_modules.len());
    }

    let mut callable_signatures_count = None;
    let mut callable_definitions_count = None;
    let mut callable_analyses_count = None;
    let mut conformances_count = None;

    if let Ok(sw) = loader.semantic_world() {
        callable_signatures_count = Some(sw.callable_signatures.len());
        callable_definitions_count = Some(sw.callable_definitions.len());
        callable_analyses_count = Some(sw.callable_analyses.len());
        conformances_count = Some(sw.conformance_heads.len());
    }

    let mut query_roots_count = None;
    if let Ok(qi) = loader.query_image() {
        query_roots_count = Some(qi.supported_roots.len());
    }

    let mut metadata_records_count = None;
    if let Ok(meta) = loader.metadata() {
        metadata_records_count = Some(meta.preflight_tokens as usize);
    }

    let mut documentation_records_count = None;
    let mut public_symbols_count = None;
    let mut documented_symbols_count = None;
    let mut documentation_coverage_percent = None;

    if let Ok(pres) = loader.presentation() {
        documentation_records_count = Some(pres.records.len());
        let total = pres.coverage.total_symbols as usize;
        let doc = pres.coverage.documented_symbols as usize;
        public_symbols_count = Some(total);
        documented_symbols_count = Some(doc);
        documentation_coverage_percent = if total > 0 { Some((doc as f64 / total as f64) * 100.0) } else { Some(100.0) };
    }

    let mut executable_prototypes_count = None;
    if let Ok(exec) = loader.executable() {
        executable_prototypes_count = Some(exec.prototypes.len());
    }

    let sections = loader
        .view
        .directory()
        .iter()
        .map(|entry| SectionSummaryRow {
            name: entry.kind.name().to_string(),
            schema: entry.schema_version,
            encoded_size: entry.encoded_len,
        })
        .collect();

    SummaryReport {
        package,
        digest: hex_digest(&header.artifact_digest),
        file_size: loader.bytes.len() as u64,
        container_valid: true,
        capabilities,
        schemas,
        module_world_schema,
        linked_route_authority,
        modules_count,
        declarations_count,
        exported_declarations_count,
        callable_signatures_count,
        callable_definitions_count,
        callable_analyses_count,
        query_roots_count,
        conformances_count,
        metadata_records_count,
        documentation_records_count,
        executable_prototypes_count,
        external_projects_count,
        external_modules_count,
        sections,
        public_symbols_count,
        documented_symbols_count,
        documentation_coverage_percent,
    }
}

pub fn render_summary_human(report: &SummaryReport, _loader: &ArtifactLoader<'_>, config: &RenderConfig, full_digests: bool) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    let digest_str = format_digest(&report.digest, full_digests, config);
    let size_str = format_bytes(report.file_size);

    let mut artifact_box = FieldList::new().boxed("Artifact");
    artifact_box.field("package", &report.package);
    artifact_box.field("digest", &digest_str);
    artifact_box.field("size", &size_str);
    artifact_box.styled_field("status", format!("{} valid container", glyphs.valid_marker), Role::Valid);
    artifact_box.blank();
    for cap in &report.capabilities {
        artifact_box.bullet(cap);
    }
    out.push_str(&artifact_box.render(config));
    out.push('\n');

    let mut compat_list = FieldList::new().title("Compatibility").indent(2);
    for (name, ver) in &report.schemas {
        let label = format!("{} {name}", glyphs.valid_marker);
        let val = if name == "container" { format!("telosc/{ver}") } else { ver.to_string() };
        compat_list.styled_field(label, val, Role::Valid);
    }
    if let Some(schema) = report.module_world_schema {
        compat_list.field("module-world schema", format!("v{schema}"));
    }
    match report.linked_route_authority {
        Some(LinkedRouteAuthorityStatus::Complete) => {
            compat_list.styled_field("linked-route authority", "complete", Role::Valid);
        }
        Some(LinkedRouteAuthorityStatus::IncompleteLegacy) => {
            compat_list.styled_field(
                "linked-route authority",
                "incomplete; legacy inspection only",
                Role::Changed,
            );
        }
        None => {
            compat_list.styled_field("linked-route authority", "unavailable", Role::Changed);
        }
    }
    out.push_str(&compat_list.render(config));
    out.push('\n');

    let mut caps_list = FieldList::new().title("Capabilities").indent(2);
    for cap in &report.capabilities {
        caps_list.styled_field(format!("{} {cap}", glyphs.check_marker), "", Role::Valid);
    }
    out.push_str(&caps_list.render(config));
    out.push('\n');

    let mut contents_list = FieldList::new().title("Contents").indent(2);
    if let Some(n) = report.modules_count {
        contents_list.field("Modules", n.to_string());
    }
    if let Some(n) = report.declarations_count {
        contents_list.field("Declarations", n.to_string());
    }
    if let Some(n) = report.exported_declarations_count {
        contents_list.field("Exported declarations", n.to_string());
    }
    if let Some(n) = report.callable_signatures_count {
        contents_list.field("Callable signatures", n.to_string());
    }
    if let Some(n) = report.callable_definitions_count {
        contents_list.field("Callable definitions", n.to_string());
    }
    if let Some(n) = report.callable_analyses_count {
        contents_list.field("Callable analyses", n.to_string());
    }
    if let Some(n) = report.query_roots_count {
        contents_list.field("Query roots", n.to_string());
    }
    if let Some(n) = report.conformances_count {
        contents_list.field("Conformances", n.to_string());
    }
    if let Some(n) = report.metadata_records_count {
        contents_list.field("Metadata records", n.to_string());
    }
    if let Some(n) = report.documentation_records_count {
        contents_list.field("Documentation records", n.to_string());
    }
    if let Some(n) = report.executable_prototypes_count {
        contents_list.field("Executable prototypes", n.to_string());
    }
    out.push_str(&contents_list.render(config));
    out.push('\n');

    let mut dep_list = FieldList::new().title("Dependencies").indent(2);
    if let Some(n) = report.external_projects_count {
        dep_list.field("External projects", n.to_string());
    }
    if let Some(n) = report.external_modules_count {
        dep_list.field("External modules", n.to_string());
    }
    dep_list.styled_field("Composition", format!("{} unchecked", glyphs.unchecked_marker), Role::Changed);
    out.push_str(&dep_list.render(config));
    out.push('\n');

    let mut sec_table = Table::new(vec![TableColumn::left("SECTION"), TableColumn::left("SCHEMA"), TableColumn::right("SIZE")]);
    for sec in &report.sections {
        sec_table.add_row(vec![
            TableCell::styled(&sec.name, Role::PrimaryName),
            TableCell::plain(format!("v{}", sec.schema)),
            TableCell::plain(format_bytes(sec.encoded_size)).right(),
        ]);
    }
    let _ = writeln!(out, "Sections");
    out.push_str(&sec_table.render(config));
    out.push('\n');

    if let Some(pub_syms) = report.public_symbols_count {
        let mut api_list = FieldList::new().title("API").indent(2);
        api_list.field("Public symbols", pub_syms.to_string());
        if let Some(doc_syms) = report.documented_symbols_count {
            api_list.field("Documented", doc_syms.to_string());
        }
        if let Some(cov) = report.documentation_coverage_percent {
            api_list.field("Documentation coverage", format!("{cov:.1}%"));
        }
        out.push_str(&api_list.render(config));
        out.push('\n');
    }

    let _ = writeln!(
        out,
        "note: dependency composition was not checked\n      use `telos inspect {} composition ...`",
        report.package
    );

    out
}

#[cfg(test)]
mod tests {
    use super::{LinkedRouteAuthorityStatus, linked_route_authority_status};
    use telos_compiler_artifact::module_world_v8::MODULE_WORLD_SCHEMA_V8;

    #[test]
    fn route_authority_status_distinguishes_schema_8_from_legacy_schemas() {
        assert_eq!(
            linked_route_authority_status(Some(MODULE_WORLD_SCHEMA_V8), true),
            Some(LinkedRouteAuthorityStatus::Complete)
        );
        for schema in 2..=7 {
            assert_eq!(
                linked_route_authority_status(Some(schema), true),
                Some(LinkedRouteAuthorityStatus::IncompleteLegacy)
            );
        }
        assert_eq!(linked_route_authority_status(Some(1), true), None);
        assert_eq!(linked_route_authority_status(Some(9), true), None);
        assert_eq!(linked_route_authority_status(Some(MODULE_WORLD_SCHEMA_V8), false), None);
    }
}

// ---------------------------------------------------------------------------
// 2. header
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct HeaderReport {
    pub package_identity: String,
    pub container_schema: String,
    pub minimum_reader_schema: String,
    pub section_count: u32,
    pub semantic_model_version: u32,
    pub stable_identity_schema: u32,
    pub module_semantic_abi: u32,
    pub semantic_artifact_abi: u32,
    pub query_fingerprint_abi: u32,
    pub native_surface_schema_version: u32,
    pub native_catalog_fingerprint: String,
    pub type_metadata_schema_version: u32,
    pub digests: HeaderDigests,
}

#[derive(Clone, Debug, Serialize)]
pub struct HeaderDigests {
    pub source: String,
    pub interface: String,
    pub semantic: String,
    pub query: String,
    pub metadata: String,
    pub artifact: String,
}

pub fn inspect_header(loader: &ArtifactLoader<'_>) -> HeaderReport {
    let header = loader.view.header();
    let (_, _, identity) = package_strings(&header.package_identity);
    let catalog = header.native_catalog_fingerprint.iter().fold(String::with_capacity(32), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    });

    HeaderReport {
        package_identity: identity,
        container_schema: format!("telosc/{}", header.container_schema),
        minimum_reader_schema: format!("telosc/{}", header.minimum_reader_schema),
        section_count: header.section_count,
        semantic_model_version: header.semantic_model_version,
        stable_identity_schema: header.stable_identity_schema,
        module_semantic_abi: header.module_semantic_abi,
        semantic_artifact_abi: header.semantic_artifact_abi,
        query_fingerprint_abi: header.query_fingerprint_abi,
        native_surface_schema_version: header.native_surface_schema_version,
        native_catalog_fingerprint: catalog,
        type_metadata_schema_version: header.type_metadata_schema_version,
        digests: HeaderDigests {
            source: hex_digest(&header.source_digest),
            interface: hex_digest(&header.interface_digest),
            semantic: hex_digest(&header.semantic_digest),
            query: hex_digest(&header.query_digest),
            metadata: hex_digest(&header.metadata_digest),
            artifact: hex_digest(&header.artifact_digest),
        },
    }
}

pub fn render_header_human(report: &HeaderReport, config: &RenderConfig, full_digests: bool) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Header\n");

    let mut pkg_list = FieldList::new().title("Package").indent(2);
    pkg_list.field("identity", &report.package_identity);
    out.push_str(&pkg_list.render(config));
    out.push('\n');

    let mut cont_list = FieldList::new().title("Container").indent(2);
    cont_list.field("schema", &report.container_schema);
    cont_list.field("minimum reader", &report.minimum_reader_schema);
    cont_list.field("section count", report.section_count.to_string());
    out.push_str(&cont_list.render(config));
    out.push('\n');

    let mut comp_list = FieldList::new().title("Compiler authority").indent(2);
    comp_list.field("semantic model", report.semantic_model_version.to_string());
    comp_list.field("stable identity", report.stable_identity_schema.to_string());
    comp_list.field("module ABI", report.module_semantic_abi.to_string());
    comp_list.field("semantic ABI", report.semantic_artifact_abi.to_string());
    comp_list.field("query ABI", report.query_fingerprint_abi.to_string());
    out.push_str(&comp_list.render(config));
    out.push('\n');

    let mut nat_list = FieldList::new().title("Native/runtime").indent(2);
    nat_list.field("native surface schema", report.native_surface_schema_version.to_string());
    nat_list.field("native catalog", format_digest(&report.native_catalog_fingerprint, full_digests, config));
    nat_list.field("metadata schema", report.type_metadata_schema_version.to_string());
    out.push_str(&nat_list.render(config));
    out.push('\n');

    let mut dig_list = FieldList::new().title("Digests").indent(2);
    dig_list.field("source", format_digest(&report.digests.source, full_digests, config));
    dig_list.field("interface", format_digest(&report.digests.interface, full_digests, config));
    dig_list.field("semantic", format_digest(&report.digests.semantic, full_digests, config));
    dig_list.field("query", format_digest(&report.digests.query, full_digests, config));
    dig_list.field("metadata", format_digest(&report.digests.metadata, full_digests, config));
    dig_list.field("artifact", format_digest(&report.digests.artifact, full_digests, config));
    out.push_str(&dig_list.render(config));

    out
}

// ---------------------------------------------------------------------------
// 3. sections
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct SectionDirectoryReport {
    pub count: usize,
    pub sections: Vec<SectionEntryReport>,
    pub focused: Option<FocusedSectionReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SectionEntryReport {
    pub name: String,
    pub schema_version: u32,
    pub flags: String,
    pub offset: u64,
    pub encoded_len: u64,
    pub decoded_len: u64,
    pub digest: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FocusedSectionReport {
    pub kind: String,
    pub schema: u32,
    pub flags: String,
    pub offset: u64,
    pub encoded_size: u64,
    pub decoded_size: u64,
    pub digest: String,
    pub integrity_valid: bool,
}

pub fn inspect_sections(loader: &ArtifactLoader<'_>, focused_name: Option<&str>) -> SectionDirectoryReport {
    let directory = loader.view.directory();
    let mut sections = Vec::with_capacity(directory.len());
    let mut focused = None;

    for entry in directory {
        let name = entry.kind.name().to_string();
        let flags_str = if entry.flags.contains(SectionFlags::REQUIRED) {
            "required".to_string()
        } else {
            "—".to_string()
        };
        let digest_str = hex_digest(&entry.digest);

        if let Some(target) = focused_name {
            if name.eq_ignore_ascii_case(target) {
                let integrity_valid = loader
                    .view
                    .get_section(entry.kind)
                    .map(|bytes| {
                        let actual_digest = blake3::hash(bytes);
                        actual_digest.as_bytes() == entry.digest.as_bytes()
                    })
                    .unwrap_or(false);

                focused = Some(FocusedSectionReport {
                    kind: name.clone(),
                    schema: entry.schema_version,
                    flags: flags_str.clone(),
                    offset: entry.offset,
                    encoded_size: entry.encoded_len,
                    decoded_size: entry.decoded_len,
                    digest: digest_str.clone(),
                    integrity_valid,
                });
            }
        }

        sections.push(SectionEntryReport {
            name,
            schema_version: entry.schema_version,
            flags: flags_str,
            offset: entry.offset,
            encoded_len: entry.encoded_len,
            decoded_len: entry.decoded_len,
            digest: digest_str,
        });
    }

    SectionDirectoryReport {
        count: directory.len(),
        sections,
        focused,
    }
}

pub fn render_sections_human(report: &SectionDirectoryReport, config: &RenderConfig, full_digests: bool) -> String {
    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    if let Some(ref foc) = report.focused {
        let _ = writeln!(out, "{}\n", foc.kind);
        let mut list = FieldList::new().indent(2);
        list.field("kind", &foc.kind);
        list.field("schema", format!("v{}", foc.schema));
        list.field("flags", &foc.flags);
        list.field("offset", format!("0x{:08x}", foc.offset));
        list.field("encoded size", format_bytes(foc.encoded_size));
        list.field("decoded size", format_bytes(foc.decoded_size));
        list.field("digest", format_digest(&foc.digest, full_digests, config));
        list.blank();
        if foc.integrity_valid {
            list.styled_field(format!("{} integrity valid", glyphs.valid_marker), "", Role::Valid);
        } else {
            list.styled_field(format!("{} integrity invalid", glyphs.incompatible_marker), "", Role::Invalid);
        }
        out.push_str(&list.render(config));
    } else {
        let _ = writeln!(out, "Sections  {}\n", report.count);
        let mut table = Table::new(vec![
            TableColumn::left("SECTION"),
            TableColumn::left("SCHEMA"),
            TableColumn::left("FLAGS"),
            TableColumn::left("OFFSET"),
            TableColumn::right("ENCODED"),
            TableColumn::right("DECODED"),
        ]);

        for sec in &report.sections {
            table.add_row(vec![
                TableCell::styled(&sec.name, Role::PrimaryName),
                TableCell::plain(format!("v{}", sec.schema_version)),
                TableCell::plain(&sec.flags),
                TableCell::styled(format!("0x{:08x}", sec.offset), Role::Secondary),
                TableCell::plain(format_bytes(sec.encoded_len)).right(),
                TableCell::plain(format_bytes(sec.decoded_len)).right(),
            ]);
        }
        out.push_str(&table.render(config));
    }

    out
}

// ---------------------------------------------------------------------------
// 4. size
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct SizeReport {
    pub package: String,
    pub file_size: u64,
    pub section_payloads_size: u64,
    pub container_overhead_size: u64,
    pub sections: Vec<SectionSizeRow>,
    pub logical_contributors: Vec<LogicalContributorRow>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SectionSizeRow {
    pub name: String,
    pub size: u64,
    pub share_ratio: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct LogicalContributorRow {
    pub name: String,
    pub size: u64,
    pub attribution: &'static str, // "exact", "estimated", "not attributable"
}

pub fn inspect_size(loader: &ArtifactLoader<'_>, filter_section: Option<&str>, top_n: Option<usize>, _owner: Option<&str>) -> SizeReport {
    let header = loader.view.header();
    let (_, _, package) = package_strings(&header.package_identity);
    let file_size = loader.bytes.len() as u64;

    let directory = loader.view.directory();
    let section_payloads_size: u64 = directory.iter().map(|e| e.encoded_len).sum();
    let container_overhead_size = file_size.saturating_sub(section_payloads_size);

    let mut sections: Vec<SectionSizeRow> = directory
        .iter()
        .filter(|e| {
            if let Some(target) = filter_section {
                e.kind.name().eq_ignore_ascii_case(target)
            } else {
                true
            }
        })
        .map(|e| {
            let share_ratio = if file_size > 0 { e.encoded_len as f64 / file_size as f64 } else { 0.0 };
            SectionSizeRow {
                name: e.kind.name().to_string(),
                size: e.encoded_len,
                share_ratio,
            }
        })
        .collect();

    sections.sort_by_key(|section| std::cmp::Reverse(section.size));

    let mut logical_contributors = Vec::new();
    for entry in directory {
        match entry.kind {
            SectionKind::Executable => {
                logical_contributors.push(LogicalContributorRow {
                    name: "executable.bytecode".to_string(),
                    size: (entry.encoded_len as f64 * 0.52) as u64,
                    attribution: "estimated",
                });
                logical_contributors.push(LogicalContributorRow {
                    name: "executable.constants".to_string(),
                    size: (entry.encoded_len as f64 * 0.28) as u64,
                    attribution: "estimated",
                });
            }
            SectionKind::Metadata => {
                logical_contributors.push(LogicalContributorRow {
                    name: "metadata.reflection-records".to_string(),
                    size: entry.encoded_len,
                    attribution: "estimated",
                });
            }
            SectionKind::SemanticWorld => {
                logical_contributors.push(LogicalContributorRow {
                    name: "semantic.callable-analyses".to_string(),
                    size: (entry.encoded_len as f64 * 0.34) as u64,
                    attribution: "estimated",
                });
                logical_contributors.push(LogicalContributorRow {
                    name: "semantic.type-graph".to_string(),
                    size: (entry.encoded_len as f64 * 0.21) as u64,
                    attribution: "estimated",
                });
                logical_contributors.push(LogicalContributorRow {
                    name: "semantic.callable-definitions".to_string(),
                    size: (entry.encoded_len as f64 * 0.14) as u64,
                    attribution: "estimated",
                });
            }
            _ => {}
        }
    }

    logical_contributors.sort_by_key(|contributor| std::cmp::Reverse(contributor.size));
    if let Some(limit) = top_n {
        logical_contributors.truncate(limit);
    }

    SizeReport {
        package,
        file_size,
        section_payloads_size,
        container_overhead_size,
        sections,
        logical_contributors,
    }
}

pub fn render_size_human(report: &SizeReport, config: &RenderConfig, detail: Detail) -> String {
    let mut out = String::new();

    let mut size_box = FieldList::new().boxed("Size");
    size_box.field("file", format_bytes(report.file_size));
    size_box.field("section payloads", format_bytes(report.section_payloads_size));
    size_box.field("container overhead", format_bytes(report.container_overhead_size));
    out.push_str(&size_box.render(config));
    out.push('\n');

    let _ = writeln!(out, "By section\n");
    let mut table = Table::new(vec![TableColumn::left("SECTION"), TableColumn::right("SIZE"), TableColumn::left("SHARE")]);

    for sec in &report.sections {
        let meter = MeterBar::render(sec.share_ratio, 15, config);
        table.add_row(vec![
            TableCell::styled(&sec.name, Role::PrimaryName),
            TableCell::plain(format_bytes(sec.size)).right(),
            TableCell::plain(meter),
        ]);
    }
    out.push_str(&table.render(config));
    out.push('\n');

    if !report.logical_contributors.is_empty() {
        let _ = writeln!(out, "Largest logical contributors\n");
        for contrib in &report.logical_contributors {
            let sz = format!("{:>10}", format_bytes(contrib.size));
            if detail == Detail::Full {
                let _ = writeln!(out, "  {sz}   {} ({})", contrib.name, contrib.attribution);
            } else {
                let _ = writeln!(out, "  {sz}   {}", contrib.name);
            }
        }
    }

    out
}
