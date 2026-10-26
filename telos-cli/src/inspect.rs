//! `telos inspect`: a structured description of a `.telosc` artifact.
//!
//! The report is built as data first and rendered second, so human and JSON
//! output cannot disagree and neither parses the other.

use crate::cli::{Format, InspectArgs, Topic};
use crate::error::CliError;
use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::digest::ArtifactDigest;
use phalcom_compiler_artifact::limits::ValidationLimits;
use std::fmt::Write as _;

/// Header facts of an artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderReport {
    /// Package identity as recorded in the header.
    pub package: String,
    /// Header-declared capability flags.
    pub capabilities: String,
    /// `(name, value)` schema and ABI numbers.
    pub schemas: Vec<(&'static str, u32)>,
    /// `(name, hex digest)` content digests.
    pub digests: Vec<(&'static str, String)>,
}

/// One entry of the section directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionReport {
    /// Section kind.
    pub kind: String,
    /// Section schema version.
    pub schema_version: u32,
    /// Encoded length in bytes.
    pub encoded_len: u64,
    /// Decoded length in bytes.
    pub decoded_len: u64,
    /// Hex section digest.
    pub digest: String,
}

/// A full inspection result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectReport {
    /// Header facts.
    pub header: HeaderReport,
    /// Section directory in file order.
    pub sections: Vec<SectionReport>,
}

fn hex(digest: &ArtifactDigest) -> String {
    digest.as_bytes().iter().fold(String::with_capacity(64), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// Builds the report for the container in `bytes`.
///
/// # Errors
///
/// Fails when `bytes` is not a valid container.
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
    /// Renders the selected `topic` for people.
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

    /// Renders the selected `topic` as a JSON object.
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

/// `telos inspect`.
pub fn inspect(args: &InspectArgs) -> Result<(), CliError> {
    if !matches!(args.topic, Topic::All | Topic::Header | Topic::Sections) {
        return Err(CliError::usage(format!(
            "`{:?}` inspection needs a decoded package world and is not available yet; use `header` or `sections`",
            args.topic
        )));
    }
    let bytes = std::fs::read(&args.artifact).map_err(|error| CliError::io(format!("{}: {error}", args.artifact.display())))?;
    let report = report(&bytes, &ValidationLimits::default())?;
    match args.format {
        Format::Human => print!("{}", report.render_human(args.topic)),
        Format::Json => print!("{}", report.render_json(args.topic)),
    }
    Ok(())
}
