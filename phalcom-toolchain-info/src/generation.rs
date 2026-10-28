use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::executable::{EMITTER_ABI_V1, EXECUTABLE_SCHEMA_V1, NATIVE_RUNTIME_ABI_V1, PORTABLE_BYTECODE_ABI_V1, VM_OPERAND_FRAME_ABI_V1};
use phalcom_compiler_artifact::limits::ValidationLimits;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

pub const GENERATION_MANIFEST_FILE: &str = "manifest.json";
pub const GENERATION_MANIFEST_SCHEMA: u32 = 1;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentPaths {
    pub archon: String,
    pub telos: String,
    pub universe: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationVersions {
    pub toolchain: String,
    pub archon: String,
    pub telos: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationDigests {
    pub archon: String,
    pub telos: String,
    pub universe_component: String,
    pub universe_artifact: String,
    pub compatibility: String,
    pub generation: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationManifest {
    pub schema: u32,
    pub versions: GenerationVersions,
    pub host: String,
    pub source_revision: String,
    pub components: ComponentPaths,
    pub digests: GenerationDigests,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstalledGeneration {
    pub root: PathBuf,
    pub manifest: GenerationManifest,
}

#[derive(Debug, Error)]
pub enum GenerationError {
    #[error("cannot read toolchain generation file {path}: {error}")]
    Io { path: PathBuf, error: String },
    #[error("invalid toolchain generation manifest {path}: {error}")]
    Manifest { path: PathBuf, error: String },
    #[error("toolchain generation component {path} has an unsafe path")]
    UnsafeComponentPath { path: String },
    #[error("toolchain generation digest mismatch for {component}: expected {expected}, computed {actual}")]
    DigestMismatch {
        component: &'static str,
        expected: String,
        actual: String,
    },
    #[error("toolchain generation executable does not match the manifest component: {0}")]
    ExecutableMismatch(PathBuf),
}

/// Computes generation provenance from actual component files and a validated Universe artifact.
pub fn build_manifest(
    root: &Path,
    versions: GenerationVersions,
    host: String,
    source_revision: String,
    components: ComponentPaths,
) -> Result<GenerationManifest, GenerationError> {
    let archon_path = component_path(root, &components.archon)?;
    let telos_path = component_path(root, &components.telos)?;
    let universe_path = component_path(root, &components.universe)?;
    let archon_digest = file_digest(&archon_path)?;
    let telos_digest = file_digest(&telos_path)?;
    let universe_bytes = read_file(&universe_path)?;
    let universe_component_digest = digest(&universe_bytes);
    let view = TeloscContainerView::parse(&universe_bytes, &ValidationLimits::default()).map_err(|error| GenerationError::Manifest {
        path: universe_path.clone(),
        error: format!("invalid Universe artifact: {error}"),
    })?;
    let universe_artifact_digest = hex(view.header().artifact_digest.as_bytes());
    let compatibility_digest = compatibility_digest(view.header());
    let generation_digest = generation_digest(
        &versions,
        &host,
        &source_revision,
        &archon_digest,
        &telos_digest,
        &universe_component_digest,
        &compatibility_digest,
    );

    Ok(GenerationManifest {
        schema: GENERATION_MANIFEST_SCHEMA,
        versions,
        host,
        source_revision,
        components,
        digests: GenerationDigests {
            archon: format_digest(&archon_digest),
            telos: format_digest(&telos_digest),
            universe_component: format_digest(&universe_component_digest),
            universe_artifact: format_digest(&universe_artifact_digest),
            compatibility: format_digest(&compatibility_digest),
            generation: format_digest(&generation_digest),
        },
    })
}

/// Writes the manifest atomically after all fields have been derived from staged files.
pub fn write_generation_manifest(root: &Path, manifest: &GenerationManifest) -> Result<(), GenerationError> {
    validate_manifest(root, manifest)?;
    let path = root.join(GENERATION_MANIFEST_FILE);
    let temporary = root.join(format!(".{GENERATION_MANIFEST_FILE}.{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(manifest).map_err(|error| GenerationError::Manifest {
        path: path.clone(),
        error: error.to_string(),
    })?;
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| io_error(&temporary, error))?;
        file.write_all(&bytes).map_err(|error| io_error(&temporary, error))?;
        file.write_all(b"\n").map_err(|error| io_error(&temporary, error))?;
        file.sync_all().map_err(|error| io_error(&temporary, error))?;
        fs::rename(&temporary, &path).map_err(|error| io_error(&path, error))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Loads and verifies every manifest digest against the files in `root`.
pub fn load_generation(root: &Path) -> Result<GenerationManifest, GenerationError> {
    let path = root.join(GENERATION_MANIFEST_FILE);
    let bytes = read_file(&path)?;
    let manifest: GenerationManifest = serde_json::from_slice(&bytes).map_err(|error| GenerationError::Manifest {
        path: path.clone(),
        error: error.to_string(),
    })?;
    validate_manifest(root, &manifest)?;
    Ok(manifest)
}

/// Finds provenance only in the standard `<generation>/bin/<tool>` installation layout.
/// A manifest that exists but fails validation is an error; an unmanaged binary returns `Ok(None)`.
pub fn discover_generation_for_executable(executable: &Path) -> Result<Option<InstalledGeneration>, GenerationError> {
    let canonical_executable = fs::canonicalize(executable).map_err(|error| io_error(executable, error))?;
    let bin_dir = canonical_executable
        .parent()
        .ok_or_else(|| GenerationError::ExecutableMismatch(canonical_executable.clone()))?;
    if bin_dir.file_name().is_none_or(|name| name != "bin") {
        return Ok(None);
    }
    let root = bin_dir
        .parent()
        .ok_or_else(|| GenerationError::ExecutableMismatch(canonical_executable.clone()))?;
    let manifest_path = root.join(GENERATION_MANIFEST_FILE);
    if !manifest_path.is_file() {
        return Ok(None);
    }
    let manifest = load_generation(root)?;
    let executable_component = match canonical_executable.file_name().and_then(|name| name.to_str()) {
        Some("archon") | Some("archon.exe") => &manifest.components.archon,
        Some("telos") | Some("telos.exe") => &manifest.components.telos,
        _ => return Err(GenerationError::ExecutableMismatch(canonical_executable)),
    };
    let expected_path = component_path(root, executable_component)?;
    let expected = fs::canonicalize(&expected_path).map_err(|error| io_error(&expected_path, error))?;
    if expected != canonical_executable {
        return Err(GenerationError::ExecutableMismatch(canonical_executable));
    }
    Ok(Some(InstalledGeneration {
        root: root.to_path_buf(),
        manifest,
    }))
}

fn validate_manifest(root: &Path, manifest: &GenerationManifest) -> Result<(), GenerationError> {
    if manifest.schema != GENERATION_MANIFEST_SCHEMA {
        return Err(GenerationError::Manifest {
            path: root.join(GENERATION_MANIFEST_FILE),
            error: format!("unsupported schema {}", manifest.schema),
        });
    }
    for (name, value) in [
        ("toolchain version", &manifest.versions.toolchain),
        ("Archon version", &manifest.versions.archon),
        ("Telos version", &manifest.versions.telos),
        ("host", &manifest.host),
        ("source revision", &manifest.source_revision),
    ] {
        if value.trim().is_empty() {
            return Err(GenerationError::Manifest {
                path: root.join(GENERATION_MANIFEST_FILE),
                error: format!("{name} must not be empty"),
            });
        }
    }
    if !matches!(manifest.source_revision.len(), 40 | 64) || !manifest.source_revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(GenerationError::Manifest {
            path: root.join(GENERATION_MANIFEST_FILE),
            error: "source_revision must be a full 40- or 64-character hexadecimal commit ID".into(),
        });
    }
    let recomputed = build_manifest(
        root,
        manifest.versions.clone(),
        manifest.host.clone(),
        manifest.source_revision.clone(),
        manifest.components.clone(),
    )?;
    for (component, expected, actual) in [
        ("Archon binary", &manifest.digests.archon, &recomputed.digests.archon),
        ("Telos binary", &manifest.digests.telos, &recomputed.digests.telos),
        ("Universe bytes", &manifest.digests.universe_component, &recomputed.digests.universe_component),
        ("Universe artifact", &manifest.digests.universe_artifact, &recomputed.digests.universe_artifact),
        ("compatibility", &manifest.digests.compatibility, &recomputed.digests.compatibility),
        ("generation", &manifest.digests.generation, &recomputed.digests.generation),
    ] {
        if expected != actual {
            return Err(GenerationError::DigestMismatch {
                component,
                expected: expected.clone(),
                actual: actual.clone(),
            });
        }
    }
    validate_toolchain_descriptor(root, manifest)?;
    Ok(())
}

fn validate_toolchain_descriptor(root: &Path, manifest: &GenerationManifest) -> Result<(), GenerationError> {
    let path = root.join("toolchain.toml");
    let text = fs::read_to_string(&path).map_err(|error| io_error(&path, error))?;
    let value: toml::Value = text.parse().map_err(|error: toml::de::Error| GenerationError::Manifest {
        path: path.clone(),
        error: error.to_string(),
    })?;
    let field = |name: &str| value.get(name).and_then(toml::Value::as_str);
    let expected = [
        ("id", manifest.versions.toolchain.as_str()),
        ("compatibility", manifest.digests.compatibility.as_str()),
        ("universe", manifest.components.universe.as_str()),
    ];
    for (name, expected_value) in expected {
        if field(name) != Some(expected_value) {
            return Err(GenerationError::Manifest {
                path,
                error: format!("toolchain.toml `{name}` does not match the generation manifest"),
            });
        }
    }
    Ok(())
}

fn component_path(root: &Path, relative: &str) -> Result<PathBuf, GenerationError> {
    let path = Path::new(relative);
    if path.as_os_str().is_empty() || path.components().any(|component| !matches!(component, Component::Normal(_))) {
        return Err(GenerationError::UnsafeComponentPath { path: relative.into() });
    }
    let joined = root.join(path);
    let canonical_root = fs::canonicalize(root).map_err(|error| io_error(root, error))?;
    let canonical_file = fs::canonicalize(&joined).map_err(|error| io_error(&joined, error))?;
    if !canonical_file.starts_with(&canonical_root) {
        return Err(GenerationError::UnsafeComponentPath { path: relative.into() });
    }
    Ok(canonical_file)
}

fn file_digest(path: &Path) -> Result<String, GenerationError> {
    read_file(path).map(|bytes| digest(&bytes))
}

fn read_file(path: &Path) -> Result<Vec<u8>, GenerationError> {
    fs::read(path).map_err(|error| io_error(path, error))
}

fn io_error(path: &Path, error: std::io::Error) -> GenerationError {
    GenerationError::Io {
        path: path.to_path_buf(),
        error: error.to_string(),
    }
}

fn digest(bytes: &[u8]) -> String {
    hex(blake3::hash(bytes).as_bytes())
}

fn compatibility_digest(header: &phalcom_compiler_artifact::header::TeloscHeaderV2) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"phalcom.toolchain.compatibility.v1\0");
    for value in [
        header.container_schema,
        header.minimum_reader_schema,
        header.semantic_model_version,
        header.stable_identity_schema,
        header.module_semantic_abi,
        header.semantic_artifact_abi,
        header.query_fingerprint_abi,
        header.native_surface_schema_version,
        header.type_metadata_schema_version,
        header.capabilities.bits(),
        EXECUTABLE_SCHEMA_V1,
        PORTABLE_BYTECODE_ABI_V1,
        EMITTER_ABI_V1,
        VM_OPERAND_FRAME_ABI_V1,
        NATIVE_RUNTIME_ABI_V1,
    ] {
        hasher.update(&value.to_le_bytes());
    }
    hasher.update(&header.native_catalog_fingerprint);
    hex(hasher.finalize().as_bytes())
}

fn generation_digest(
    versions: &GenerationVersions,
    host: &str,
    source_revision: &str,
    archon_digest: &str,
    telos_digest: &str,
    universe_component_digest: &str,
    compatibility_digest: &str,
) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"phalcom.toolchain.generation.v1\0");
    for value in [&versions.toolchain, &versions.archon, &versions.telos] {
        write_string(&mut hasher, value);
    }
    write_string(&mut hasher, host);
    write_string(&mut hasher, source_revision);
    for value in [archon_digest, telos_digest, universe_component_digest, compatibility_digest] {
        hasher.update(value.as_bytes());
    }
    hex(hasher.finalize().as_bytes())
}

fn write_string(hasher: &mut blake3::Hasher, value: &str) {
    hasher.update(&u64::try_from(value.len()).unwrap_or(u64::MAX).to_le_bytes());
    hasher.update(value.as_bytes());
}

fn format_digest(value: &str) -> String {
    format!("blake3:{value}")
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(HEX[usize::from(byte >> 4)]));
        result.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{
        ComponentPaths, GenerationError, GenerationVersions, build_manifest, discover_generation_for_executable, load_generation, write_generation_manifest,
    };
    use phalcom_compiler_artifact::limits::ValidationLimits;
    use phalcom_core::modules::canonical_artifact::{build_full_universe_telosc, write_full_universe_telosc};
    use phalcom_core::modules::canonical_universe::canonical_universe_program;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    fn universe_path() -> &'static Path {
        static UNIVERSE: OnceLock<PathBuf> = OnceLock::new();
        UNIVERSE.get_or_init(|| {
            let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("workspace root");
            let path = std::env::var_os("PHALCOM_TEST_FULL_TELOSC_PATH")
                .map(PathBuf::from)
                .unwrap_or_else(|| workspace.join("target/test-artifacts/full-universe.telosc"));
            if path.is_file() {
                return path;
            }
            fs::create_dir_all(path.parent().expect("Universe artifact parent")).expect("create Universe fixture directory");
            let program = canonical_universe_program().expect("canonical Universe program");
            let built = build_full_universe_telosc(program, &ValidationLimits::default()).expect("build Universe fixture");
            write_full_universe_telosc(&path, &built).expect("write Universe fixture");
            path
        })
    }

    fn generation(root: &Path) -> super::GenerationManifest {
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("lib/telos")).unwrap();
        fs::write(root.join("bin/archon"), b"archon bytes").unwrap();
        fs::write(root.join("bin/telos"), b"telos bytes").unwrap();
        fs::copy(universe_path(), root.join("lib/telos/universe.telosc")).unwrap();
        let manifest = build_manifest(
            root,
            GenerationVersions {
                toolchain: "0.1.0-dev.1".into(),
                archon: "0.1.0".into(),
                telos: "0.1.0".into(),
            },
            "aarch64-apple-darwin".into(),
            "a".repeat(40),
            ComponentPaths {
                archon: "bin/archon".into(),
                telos: "bin/telos".into(),
                universe: "lib/telos/universe.telosc".into(),
            },
        )
        .unwrap();
        fs::write(
            root.join("toolchain.toml"),
            format!(
                "id = \"{}\"\ncompatibility = \"{}\"\nuniverse = \"{}\"\n",
                manifest.versions.toolchain, manifest.digests.compatibility, manifest.components.universe
            ),
        )
        .unwrap();
        manifest
    }

    #[test]
    fn generation_manifest_is_stable_and_detects_component_changes() {
        let temp = tempfile::tempdir().unwrap();
        let manifest = generation(temp.path());
        write_generation_manifest(temp.path(), &manifest).unwrap();
        assert_eq!(load_generation(temp.path()).unwrap(), manifest);
        assert_eq!(generation_digest_again(temp.path(), &manifest), manifest.digests.generation);

        let mut different_revision = manifest.clone();
        different_revision.source_revision = "b".repeat(40);
        assert_ne!(generation_digest_again(temp.path(), &different_revision), manifest.digests.generation);

        fs::write(temp.path().join("bin/archon"), b"changed archon bytes").unwrap();
        assert!(matches!(
            load_generation(temp.path()),
            Err(GenerationError::DigestMismatch {
                component: "Archon binary",
                ..
            })
        ));
    }

    #[test]
    fn generation_manifest_rejects_universe_digest_tampering_and_unsafe_paths() {
        let temp = tempfile::tempdir().unwrap();
        let mut manifest = generation(temp.path());
        manifest.components.universe = "../outside.telosc".into();
        assert!(matches!(
            write_generation_manifest(temp.path(), &manifest),
            Err(GenerationError::UnsafeComponentPath { .. })
        ));

        let mut manifest = generation(temp.path());
        manifest.digests.universe_artifact = format!("blake3:{}", "0".repeat(64));
        let path = temp.path().join("manifest.json");
        fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        assert!(matches!(
            load_generation(temp.path()),
            Err(GenerationError::DigestMismatch {
                component: "Universe artifact",
                ..
            })
        ));
    }

    #[test]
    fn executable_discovery_requires_its_published_generation_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("generation");
        let manifest = generation(&root);
        write_generation_manifest(&root, &manifest).unwrap();
        let discovered = discover_generation_for_executable(&root.join("bin/archon")).unwrap().unwrap();
        assert_eq!(discovered.root, fs::canonicalize(&root).unwrap());

        fs::write(root.join("manifest.json"), b"{ not json }").unwrap();
        assert!(matches!(
            discover_generation_for_executable(&root.join("bin/archon")),
            Err(GenerationError::Manifest { .. })
        ));

        let legacy = temp.path().join("legacy/bin");
        fs::create_dir_all(&legacy).unwrap();
        let executable = legacy.join("archon");
        fs::write(&executable, b"legacy archon").unwrap();
        assert!(discover_generation_for_executable(&executable).unwrap().is_none());
    }

    fn generation_digest_again(root: &Path, manifest: &super::GenerationManifest) -> String {
        build_manifest(
            root,
            manifest.versions.clone(),
            manifest.host.clone(),
            manifest.source_revision.clone(),
            manifest.components.clone(),
        )
        .unwrap()
        .digests
        .generation
    }
}
