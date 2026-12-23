//! `telos inspect`: a structured observability interface for `.telosc` artifacts.
//!
//! The report is built as typed data first and rendered second, so human and JSON
//! output derive from the identical underlying facts.

pub mod check;
pub mod cli;
pub mod compatibility;
pub mod container;
pub mod diff;
pub mod executable;
pub mod loader;
pub mod metadata;
pub mod module;
pub mod presentation;
pub mod protocol;
pub mod query;
pub mod semantic;
pub mod source_maps;
pub mod symbol;

use crate::cli::{Format, InspectArgs, InspectCommand, Topic};
use crate::error::CliError;
use container::artifact_meta;
use loader::ArtifactLoader;
use protocol::InspectionEnvelope;
use std::fmt::Write as _;
use std::path::Path;
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_diagnostics::style::RenderConfig;

// ---------------------------------------------------------------------------
// Legacy inspection interface (retained for backward compatibility)
// ---------------------------------------------------------------------------

/// Header facts of an artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderReport {
    pub package: String,
    pub capabilities: String,
    pub schemas: Vec<(&'static str, u32)>,
    pub digests: Vec<(&'static str, String)>,
}

/// One entry of the section directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionReport {
    pub kind: String,
    pub schema_version: u32,
    pub encoded_len: u64,
    pub decoded_len: u64,
    pub digest: String,
}

/// A full legacy inspection result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectReport {
    pub header: HeaderReport,
    pub sections: Vec<SectionReport>,
}

fn hex(digest: &ArtifactDigest) -> String {
    digest.as_bytes().iter().fold(String::with_capacity(64), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// Builds the legacy report for the container in `bytes`.
pub fn report(bytes: &[u8], limits: &ValidationLimits) -> Result<InspectReport, CliError> {
    let view = TeloscContainerView::parse(bytes, limits).map_err(|error| CliError::artifact(error.to_string()))?;
    let header = view.header();
    Ok(InspectReport {
        header: HeaderReport {
            package: format!("{:?}", header.package_identity),
            capabilities: format!("{:?}", header.capabilities),
            schemas: vec![
                ("container_schema", header.container_schema),
                ("minimum_reader_schema", header.minimum_reader_schema),
                ("semantic_model_version", header.semantic_model_version),
                ("stable_identity_schema", header.stable_identity_schema),
                ("module_semantic_abi", header.module_semantic_abi),
                ("semantic_artifact_abi", header.semantic_artifact_abi),
                ("query_fingerprint_abi", header.query_fingerprint_abi),
                ("native_surface_schema_version", header.native_surface_schema_version),
                ("type_metadata_schema_version", header.type_metadata_schema_version),
            ],
            digests: vec![
                ("source", hex(&header.source_digest)),
                ("interface", hex(&header.interface_digest)),
                ("semantic", hex(&header.semantic_digest)),
                ("query", hex(&header.query_digest)),
                ("metadata", hex(&header.metadata_digest)),
                ("artifact", hex(&header.artifact_digest)),
            ],
        },
        sections: view
            .directory()
            .iter()
            .map(|entry| SectionReport {
                kind: format!("{:?}", entry.kind).trim_start_matches("SectionKind::").to_ascii_lowercase(),
                schema_version: entry.schema_version,
                encoded_len: entry.encoded_len,
                decoded_len: entry.decoded_len,
                digest: hex(&entry.digest),
            })
            .collect(),
    })
}

impl InspectReport {
    pub fn render_human(&self, topic: Topic) -> String {
        let mut out = String::new();
        if matches!(topic, Topic::All | Topic::Header) {
            let _ = writeln!(out, "package: {}", self.header.package);
            let _ = writeln!(out, "capabilities: {}", self.header.capabilities);
            for (name, value) in &self.header.schemas {
                let _ = writeln!(out, "{name}: {value}");
            }
            for (name, digest) in &self.header.digests {
                let _ = writeln!(out, "{name}_digest: {digest}");
            }
        }
        if matches!(topic, Topic::All | Topic::Sections) {
            let _ = writeln!(out, "sections: {}", self.sections.len());
            for section in &self.sections {
                let _ = writeln!(
                    out,
                    "  {} v{} {} bytes ({} decoded) {}",
                    section.kind, section.schema_version, section.encoded_len, section.decoded_len, section.digest
                );
            }
        }
        out
    }

    pub fn render_json(&self, topic: Topic) -> String {
        let quote = |text: &str| format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""));
        let mut members = Vec::new();
        if matches!(topic, Topic::All | Topic::Header) {
            let schemas = self
                .header
                .schemas
                .iter()
                .map(|(name, value)| format!("{}:{value}", quote(name)))
                .collect::<Vec<_>>()
                .join(",");
            let digests = self
                .header
                .digests
                .iter()
                .map(|(name, digest)| format!("{}:{}", quote(name), quote(digest)))
                .collect::<Vec<_>>()
                .join(",");
            members.push(format!(
                "\"header\":{{\"package\":{},\"capabilities\":{},\"schemas\":{{{schemas}}},\"digests\":{{{digests}}}}}",
                quote(&self.header.package),
                quote(&self.header.capabilities)
            ));
        }
        if matches!(topic, Topic::All | Topic::Sections) {
            let sections = self
                .sections
                .iter()
                .map(|section| {
                    format!(
                        "{{\"kind\":{},\"schema_version\":{},\"encoded_len\":{},\"decoded_len\":{},\"digest\":{}}}",
                        quote(&section.kind),
                        section.schema_version,
                        section.encoded_len,
                        section.decoded_len,
                        quote(&section.digest)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            members.push(format!("\"sections\":[{sections}]"));
        }
        format!("{{{}}}\n", members.join(","))
    }
}

// ---------------------------------------------------------------------------
// Main inspection driver entry point
// ---------------------------------------------------------------------------

fn load_other(path: &Path, limits: ValidationLimits) -> Result<(Vec<u8>, ArtifactLoader<'static>), CliError> {
    if !path.exists() {
        return Err(CliError::not_found(format!("input artifact not found: {}", path.display())));
    }
    let bytes = std::fs::read(path).map_err(|e| CliError::io(format!("{}: {e}", path.display())))?;
    let static_bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let loader = ArtifactLoader::new(static_bytes, limits).map_err(CliError::artifact)?;
    Ok((Vec::new(), loader))
}

/// Executes `telos inspect`.
pub fn inspect(args: &InspectArgs) -> Result<(), CliError> {
    if !args.artifact.exists() {
        return Err(CliError::not_found(format!("input artifact not found: {}", args.artifact.display())));
    }

    let bytes = std::fs::read(&args.artifact).map_err(|e| CliError::io(format!("{}: {e}", args.artifact.display())))?;
    let limits = ValidationLimits::default();
    let loader = ArtifactLoader::new(&bytes, limits).map_err(CliError::artifact)?;

    let config = RenderConfig::from_env(args.color, args.plain);
    let full_digests = args.full_digests;
    let detail = args.detail;

    let cmd = args.command.clone().unwrap_or(InspectCommand::Summary);

    macro_rules! output {
        ($topic:expr, $report:expr, $human_render:expr) => {
            match args.format {
                Format::Human => {
                    let text = $human_render;
                    print!("{text}");
                }
                Format::Json => {
                    let meta = artifact_meta(&loader);
                    let env = InspectionEnvelope::new($topic, meta, $report);
                    let json = serde_json::to_string_pretty(&env).map_err(|e| CliError::artifact(e.to_string()))?;
                    println!("{json}");
                }
            }
        };
    }

    match cmd {
        InspectCommand::Summary => {
            let r = container::inspect_summary(&loader);
            output!("summary", &r, container::render_summary_human(&r, &loader, &config, full_digests));
        }
        InspectCommand::Header => {
            let r = container::inspect_header(&loader);
            output!("header", &r, container::render_header_human(&r, &config, full_digests));
        }
        InspectCommand::Sections { section } => {
            let r = container::inspect_sections(&loader, section.as_deref());
            output!("sections", &r, container::render_sections_human(&r, &config, full_digests));
        }
        InspectCommand::Size { section, top, owner } => {
            let r = container::inspect_size(&loader, section.as_deref(), top, owner.as_deref());
            output!("size", &r, container::render_size_human(&r, &config, detail));
        }
        InspectCommand::Compatibility => {
            let r = compatibility::inspect_compatibility(&loader);
            output!("compatibility", &r, compatibility::render_compatibility_human(&r, &config));
        }
        InspectCommand::Dependencies => {
            let r = compatibility::inspect_dependencies(&loader);
            output!("dependencies", &r, compatibility::render_dependencies_human(&r, &config));
        }
        InspectCommand::Composition { universe, with_artifact } => {
            let r = compatibility::inspect_composition(&loader, universe.as_deref(), &with_artifact);
            if !r.composition_complete {
                output!("composition", &r, compatibility::render_composition_human(&r, &config));
                return Err(CliError::consistency("composition check found unresolved identities"));
            }
            output!("composition", &r, compatibility::render_composition_human(&r, &config));
        }
        InspectCommand::Modules {
            module,
            tree,
            flat,
            external_only,
            with_fingerprints,
        } => {
            let r = module::inspect_modules(&loader, module.as_deref(), tree, flat, external_only, with_fingerprints).map_err(CliError::artifact)?;
            output!("modules", &r, module::render_modules_human(&r, &config, tree));
        }
        InspectCommand::Imports { module } => {
            let r = module::inspect_imports(&loader, module.as_deref()).map_err(CliError::artifact)?;
            output!("imports", &r, module::render_imports_human(&r, &config));
        }
        InspectCommand::Exports { module, kind, public_only } => {
            let r = module::inspect_exports(&loader, module.as_deref(), kind.as_deref(), public_only).map_err(CliError::artifact)?;
            output!("exports", &r, module::render_exports_human(&r, &config));
        }
        InspectCommand::Symbols { symbol } => {
            let r = symbol::inspect_symbols(&loader, &symbol);
            output!("symbols", &r, symbol::render_symbols_human(&r, &config));
        }
        InspectCommand::References {
            identity,
            incoming,
            outgoing,
            kind,
        } => {
            let r = symbol::inspect_references(&loader, &identity, incoming, outgoing, kind.as_deref());
            output!("references", &r, symbol::render_references_human(&r, &config));
        }
        InspectCommand::Find {
            query,
            exact,
            kind,
            module,
            limit,
        } => {
            let r = symbol::inspect_find(&loader, &query, exact, kind.as_deref(), module.as_deref(), limit);
            output!("find", &r, symbol::render_find_human(&r, &config));
        }
        InspectCommand::Semantic { owner } => {
            let r = semantic::inspect_semantic(&loader, owner.as_deref()).map_err(CliError::artifact)?;
            output!("semantic", &r, semantic::render_semantic_human(&r, &config));
        }
        InspectCommand::Types { r#type } => {
            let r = semantic::inspect_types(&loader, r#type.as_deref()).map_err(CliError::artifact)?;
            output!("types", &r, semantic::render_types_human(&r, &config));
        }
        InspectCommand::Conformances { target, r#trait } => {
            let r = semantic::inspect_conformances(&loader, target.as_deref(), r#trait.as_deref()).map_err(CliError::artifact)?;
            output!("conformances", &r, semantic::render_conformances_human(&r, &config));
        }
        InspectCommand::Statics { target } => {
            let r = semantic::inspect_statics(&loader, target.as_deref()).map_err(CliError::artifact)?;
            output!("statics", &r, semantic::render_statics_human(&r, &config));
        }
        InspectCommand::Queries { owner, kind } => {
            let r = query::inspect_queries(&loader, owner.as_deref(), kind.as_deref()).map_err(CliError::artifact)?;
            output!("queries", &r, query::render_queries_human(&r, &config, detail));
        }
        InspectCommand::Impact {
            entity,
            incoming,
            outgoing,
            depth,
            queries_only,
        } => {
            let r = query::inspect_impact(&loader, &entity, incoming, outgoing, depth, queries_only).map_err(CliError::artifact)?;
            output!("impact", &r, query::render_impact_human(&r, &config));
        }
        InspectCommand::Metadata { owner } => {
            let r = metadata::inspect_metadata(&loader, owner.as_deref()).map_err(CliError::artifact)?;
            output!("metadata", &r, metadata::render_metadata_human(&r, &config));
        }
        InspectCommand::Presentation { owner, undocumented } => {
            let r = presentation::inspect_presentation(&loader, owner.as_deref(), undocumented).map_err(CliError::artifact)?;
            output!("presentation", &r, presentation::render_presentation_human(&r, &config));
        }
        InspectCommand::Cli => {
            let r = cli::inspect_cli_schema(&loader).map_err(CliError::artifact)?;
            output!("cli", &r, cli::render_cli_schema_human(&r));
        }
        InspectCommand::SourceMaps { callable } => {
            let r = source_maps::inspect_source_maps(&loader, callable.as_deref()).map_err(CliError::artifact)?;
            output!("source-maps", &r, source_maps::render_source_maps_human(&r, &config));
        }
        InspectCommand::Executable { callable } => {
            let r = executable::inspect_executable(&loader, callable.as_deref()).map_err(CliError::artifact)?;
            output!("executable", &r, executable::render_executable_human(&r, &config));
        }
        InspectCommand::Disassemble {
            callable,
            offsets,
            source,
            constants,
            raw_operands,
        } => {
            let r = executable::inspect_disassemble(&loader, &callable, offsets, source, constants, raw_operands).map_err(CliError::artifact)?;
            output!("disassemble", &r, executable::render_disassemble_human(&r, &config));
        }
        InspectCommand::Callgraph {
            callable,
            incoming,
            outgoing,
            depth,
            semantic,
            executable,
        } => {
            let r = executable::inspect_callgraph(&loader, &callable, incoming, outgoing, depth, semantic, executable).map_err(CliError::artifact)?;
            output!("callgraph", &r, executable::render_callgraph_human(&r, &config));
        }
        InspectCommand::Diff { other, owner } => {
            let (_guard, other_loader) = load_other(&other, limits)?;
            let r = diff::inspect_diff(&loader, &other_loader, owner.as_deref());
            output!("diff", &r, diff::render_diff_human(&r, &config, full_digests));
        }
        InspectCommand::ApiDiff { other } => {
            let (_guard, other_loader) = load_other(&other, limits)?;
            let r = diff::inspect_api_diff(&loader, &other_loader);
            output!("api-diff", &r, diff::render_api_diff_human(&r, &config));
        }
        InspectCommand::SizeDiff { other } => {
            let (_guard, other_loader) = load_other(&other, limits)?;
            let r = diff::inspect_size_diff(&loader, &other_loader);
            output!("size-diff", &r, diff::render_size_diff_human(&r, &config));
        }
        InspectCommand::Check => {
            let r = check::inspect_check(&loader);
            if !r.internally_consistent {
                output!("check", &r, check::render_check_human(&r, &config));
                return Err(CliError::consistency("artifact check found inconsistencies"));
            }
            output!("check", &r, check::render_check_human(&r, &config));
        }
        InspectCommand::Explain { identity } => {
            let r = check::inspect_explain(&loader, &args.artifact, &identity);
            output!("explain", &r, check::render_explain_human(&r, &config, detail));
        }
    }

    Ok(())
}
