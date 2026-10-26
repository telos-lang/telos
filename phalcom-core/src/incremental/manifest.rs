//! Deterministic, versioned binary encoding for generation manifests.

use phalcom_compiler_artifact::codec::{BinaryReader, BinaryWriter};
use phalcom_compiler_artifact::digest::ArtifactDigest;
use phalcom_compiler_artifact::error::CodecError;
use std::collections::BTreeMap;
use telos_producer_fingerprint::ProducerFingerprints;
use thiserror::Error;

/// Current schema version for generation manifests.
///
/// Version 2 appends the optional incremental evidence graph digest. Version 1
/// manifests still decode, with no graph.
pub const MANIFEST_SCHEMA_VERSION: u32 = 2;

/// Oldest manifest schema this decoder accepts.
pub const MANIFEST_MIN_SCHEMA_VERSION: u32 = 1;

/// Magic header bytes identifying a generation manifest (`"TELOSGNM"`).
pub const MANIFEST_MAGIC: &[u8; 8] = b"TELOSGNM";

/// Manifest error during encoding or decoding.
#[derive(Debug, Error)]
pub enum ManifestError {
    /// Invalid magic bytes at file header.
    #[error("invalid manifest magic bytes")]
    InvalidMagic,
    /// Schema version mismatch.
    #[error("manifest schema mismatch: expected {expected}, found {found}")]
    SchemaMismatch {
        /// Expected schema version.
        expected: u32,
        /// Actual schema version recorded.
        found: u32,
    },
    /// Low-level binary codec failure.
    #[error("codec error: {0}")]
    Codec(#[from] CodecError),
}

/// A dependency artifact recorded in a generation manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyManifestEntry {
    /// Dependency package name.
    pub name: String,
    /// Exact artifact digest.
    pub artifact_digest: ArtifactDigest,
    /// Interface digest.
    pub interface_digest: ArtifactDigest,
}

/// A generation manifest recording the inputs, producer identity, and outputs of one build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenerationManifest {
    /// Manifest schema version.
    pub schema_version: u32,
    /// Package name.
    pub package_name: String,
    /// Optional package namespace.
    pub package_namespace: Option<String>,
    /// Package version string.
    pub package_version: String,
    /// Build profile name.
    pub profile: String,
    /// The input BuildKey satisfied by this generation.
    pub build_key: ArtifactDigest,
    /// Digest of the produced `.telosc` artifact object.
    pub artifact_digest: ArtifactDigest,
    /// Whole-package source digest.
    pub source_digest: ArtifactDigest,
    /// Per-module source fingerprints (module path string -> content digest).
    pub module_fingerprints: BTreeMap<String, ArtifactDigest>,
    /// Producer fingerprints for compiler families.
    pub producer_fingerprints: ProducerFingerprints,
    /// Direct dependency artifact identities.
    pub dependencies: Vec<DependencyManifestEntry>,
    /// Digests of objects referenced in `objects/`.
    pub objects: Vec<ArtifactDigest>,
    /// Digest of the incremental evidence graph under `query-graphs/`, if one
    /// was published. Advisory: a missing or invalid graph means a cold build.
    pub incremental_graph_digest: Option<ArtifactDigest>,
}

impl GenerationManifest {
    /// Encodes the manifest into deterministic binary format.
    pub fn encode(&self) -> Vec<u8> {
        let mut writer = BinaryWriter::new();
        writer.write_bytes(MANIFEST_MAGIC);
        writer.write_u32(self.schema_version);
        write_string(&mut writer, &self.package_name);
        writer.write_optional(self.package_namespace.as_ref(), |w, ns| write_string(w, ns));
        write_string(&mut writer, &self.package_version);
        write_string(&mut writer, &self.profile);

        writer.write_bytes(&self.build_key.0);
        writer.write_bytes(&self.artifact_digest.0);
        writer.write_bytes(&self.source_digest.0);

        // Modules sorted deterministically
        writer.write_u32(self.module_fingerprints.len() as u32);
        for (module_id, digest) in &self.module_fingerprints {
            write_string(&mut writer, module_id);
            writer.write_bytes(&digest.0);
        }

        // Producer fingerprints
        writer.write_bytes(&self.producer_fingerprints.frontend.0);
        writer.write_bytes(&self.producer_fingerprints.semantic.0);
        writer.write_bytes(&self.producer_fingerprints.lowering.0);
        writer.write_bytes(&self.producer_fingerprints.container.0);
        writer.write_bytes(&self.producer_fingerprints.shared.0);

        // Dependencies sorted deterministically by name
        let mut sorted_deps = self.dependencies.clone();
        sorted_deps.sort_by(|a, b| a.name.cmp(&b.name));
        writer.write_u32(sorted_deps.len() as u32);
        for dep in &sorted_deps {
            write_string(&mut writer, &dep.name);
            writer.write_bytes(&dep.artifact_digest.0);
            writer.write_bytes(&dep.interface_digest.0);
        }

        // Objects sorted deterministically
        let mut sorted_objects = self.objects.clone();
        sorted_objects.sort();
        writer.write_u32(sorted_objects.len() as u32);
        for obj in &sorted_objects {
            writer.write_bytes(&obj.0);
        }

        writer.write_optional(self.incremental_graph_digest.as_ref(), |w, digest| w.write_bytes(&digest.0));

        writer.into_vec()
    }

    /// Decodes a manifest from deterministic binary format.
    pub fn decode(bytes: &[u8]) -> Result<Self, ManifestError> {
        let mut reader = BinaryReader::new(bytes);
        let magic = reader.read_fixed::<8>()?;
        if &magic != MANIFEST_MAGIC {
            return Err(ManifestError::InvalidMagic);
        }
        let schema_version = reader.read_u32()?;
        if !(MANIFEST_MIN_SCHEMA_VERSION..=MANIFEST_SCHEMA_VERSION).contains(&schema_version) {
            return Err(ManifestError::SchemaMismatch {
                expected: MANIFEST_SCHEMA_VERSION,
                found: schema_version,
            });
        }

        let package_name = read_string(&mut reader)?;
        let has_namespace = reader.read_bool()?;
        let package_namespace = if has_namespace {
            Some(read_string(&mut reader)?)
        } else {
            None
        };
        let package_version = read_string(&mut reader)?;
        let profile = read_string(&mut reader)?;

        let build_key = ArtifactDigest(reader.read_fixed::<32>()?);
        let artifact_digest = ArtifactDigest(reader.read_fixed::<32>()?);
        let source_digest = ArtifactDigest(reader.read_fixed::<32>()?);

        let module_count = reader.read_u32()? as usize;
        let mut module_fingerprints = BTreeMap::new();
        for _ in 0..module_count {
            let path = read_string(&mut reader)?;
            let digest = ArtifactDigest(reader.read_fixed::<32>()?);
            module_fingerprints.insert(path, digest);
        }

        let frontend = ArtifactDigest(reader.read_fixed::<32>()?);
        let semantic = ArtifactDigest(reader.read_fixed::<32>()?);
        let lowering = ArtifactDigest(reader.read_fixed::<32>()?);
        let container = ArtifactDigest(reader.read_fixed::<32>()?);
        let shared = ArtifactDigest(reader.read_fixed::<32>()?);
        let producer_fingerprints = ProducerFingerprints {
            frontend,
            semantic,
            lowering,
            container,
            shared,
        };

        let dep_count = reader.read_u32()? as usize;
        let mut dependencies = Vec::with_capacity(dep_count);
        for _ in 0..dep_count {
            let name = read_string(&mut reader)?;
            let dep_art = ArtifactDigest(reader.read_fixed::<32>()?);
            let dep_iface = ArtifactDigest(reader.read_fixed::<32>()?);
            dependencies.push(DependencyManifestEntry {
                name,
                artifact_digest: dep_art,
                interface_digest: dep_iface,
            });
        }

        let obj_count = reader.read_u32()? as usize;
        let mut objects = Vec::with_capacity(obj_count);
        for _ in 0..obj_count {
            let obj = ArtifactDigest(reader.read_fixed::<32>()?);
            objects.push(obj);
        }

        let incremental_graph_digest = if schema_version >= 2 {
            reader.read_optional(|r| r.read_fixed::<32>())?.map(ArtifactDigest)
        } else {
            None
        };

        Ok(Self {
            schema_version,
            package_name,
            package_namespace,
            package_version,
            profile,
            build_key,
            artifact_digest,
            source_digest,
            module_fingerprints,
            producer_fingerprints,
            dependencies,
            objects,
            incremental_graph_digest,
        })
    }
}

fn write_string(writer: &mut BinaryWriter, s: &str) {
    writer.write_str(s);
}

fn read_string(reader: &mut BinaryReader) -> Result<String, CodecError> {
    const MAX_STR_LEN: usize = 64 * 1024;
    let s = reader.read_str(MAX_STR_LEN)?;
    Ok(s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_producer_fingerprint::PRODUCER;

    fn manifest(graph: Option<ArtifactDigest>) -> GenerationManifest {
        GenerationManifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            package_name: "pkg".into(),
            package_namespace: None,
            package_version: "1.0.0".into(),
            profile: "debug".into(),
            build_key: ArtifactDigest([1; 32]),
            artifact_digest: ArtifactDigest([2; 32]),
            source_digest: ArtifactDigest([3; 32]),
            module_fingerprints: BTreeMap::new(),
            producer_fingerprints: PRODUCER,
            dependencies: Vec::new(),
            objects: Vec::new(),
            incremental_graph_digest: graph,
        }
    }

    #[test]
    fn v2_round_trips_graph_digest() {
        let with_graph = manifest(Some(ArtifactDigest([9; 32])));
        assert_eq!(GenerationManifest::decode(&with_graph.encode()).unwrap(), with_graph);
    }

    #[test]
    fn v1_manifest_decodes_without_graph() {
        let mut bytes = manifest(None).encode();
        // A v1 manifest is the v2 encoding without the trailing optional digest.
        assert_eq!(bytes.pop(), Some(0));
        bytes[8..12].copy_from_slice(&1_u32.to_le_bytes());
        let decoded = GenerationManifest::decode(&bytes).unwrap();
        assert_eq!(decoded.schema_version, 1);
        assert_eq!(decoded.incremental_graph_digest, None);
    }
}
