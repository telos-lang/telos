//! Stable JSON protocol types for `telos inspect`.
//!
//! Conforms to schema `"telos.artifact-inspection/v1"`.

use serde::Serialize;

/// Stable schema version string for the inspection protocol.
pub const INSPECTION_SCHEMA_V1: &str = "telos.artifact-inspection/v1";

/// Outer envelope wrapping all machine inspection results.
#[derive(Clone, Debug, Serialize)]
pub struct InspectionEnvelope<T: Serialize> {
    pub schema: &'static str,
    pub topic: String,
    pub artifact: ArtifactMeta,
    pub data: T,
}

impl<T: Serialize> InspectionEnvelope<T> {
    #[must_use]
    pub fn new(topic: impl Into<String>, artifact: ArtifactMeta, data: T) -> Self {
        Self {
            schema: INSPECTION_SCHEMA_V1,
            topic: topic.into(),
            artifact,
            data,
        }
    }
}

/// Identifying metadata of the inspected artifact.
#[derive(Clone, Debug, Serialize)]
pub struct ArtifactMeta {
    pub package: PackageMeta,
    pub artifact_digest: String,
}

/// Package identity as recorded in the container header.
#[derive(Clone, Debug, Serialize)]
pub struct PackageMeta {
    pub name: String,
    pub version: String,
}
