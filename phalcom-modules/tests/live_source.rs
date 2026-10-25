//! Tests for Universe live source mode (LS-01 through LS-04).

use phalcom_compiler_artifact::digest::{ArtifactHasher, DOMAIN_SOURCE};
use phalcom_modules::builtin::{
    ToolchainPublicationModeError, UniverseSourceMode, UniverseSourceProvider, universe_source_mode,
    validate_toolchain_publication_source_mode,
};
use phalcom_modules::identity::{ModuleComponent, ModuleId, ModulePath};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn universe_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../packages/universe/src")
        .canonicalize()
        .expect("canonical universe root")
}

/// Computes the source digest for a given provider.
fn compute_source_digest(provider: &UniverseSourceProvider) -> [u8; 32] {
    let mut sources = BTreeMap::new();
    for node in provider.nodes() {
        let path = ModulePath::from_components(
            node.path
                .iter()
                .map(|p| ModuleComponent::from_identifier(p).expect("valid component"))
                .collect::<Vec<_>>(),
        );
        let id = ModuleId::universe(path);
        if let Ok(text) = provider.source_text(&id) {
            sources.insert(id, text);
        }
    }
    let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
    for (module, source) in &sources {
        let module_str = module.to_string();
        hasher.write_u64(module_str.len() as u64);
        hasher.write(module_str.as_bytes());
        hasher.write_u64(source.len() as u64);
        hasher.write(source.as_bytes());
    }
    hasher.finalize().0
}

/// LS-02: adding a Universe module to a live tree is discovered at runtime.
#[test]
fn ls_02_add_universe_module_discovered_at_runtime() {
    let temp = tempfile::tempdir().expect("tempdir");
    let temp_root = temp.path().join("universe_src");
    fs::create_dir_all(&temp_root).expect("create temp universe root");

    // Copy root package.ph
    let real_root = universe_root();
    fs::copy(real_root.join("package.ph"), temp_root.join("package.ph")).expect("copy package.ph");

    // Add a new module file: custom_module.ph
    let custom_file = temp_root.join("custom_module.ph");
    fs::write(&custom_file, "class CustomModule {}\n").expect("write custom_module.ph");

    // Discover via with_live_root
    let provider = UniverseSourceProvider::with_live_root(temp_root.clone());
    let custom_path = ModulePath::from_components(vec![ModuleComponent::from_identifier("custom_module").unwrap()]);
    let custom_id = ModuleId::universe(custom_path.clone());

    assert!(provider.contains(&custom_path), "live provider must contain newly added module");
    let text = provider.source_text(&custom_id).expect("must read source text of added module");
    assert_eq!(&*text, "class CustomModule {}\n");

    let found_node = provider.nodes().iter().find(|n| n.path == ["custom_module"]);
    assert!(found_node.is_some(), "newly added module must be present in provider.nodes()");
}

/// LS-03: live tree and embedded provider compute identical source digests on the same tree.
#[test]
fn ls_03_live_and_embedded_digest_parity() {
    let live_provider = UniverseSourceProvider::with_live_root(universe_root());
    let default_provider = UniverseSourceProvider::new();

    let live_digest = compute_source_digest(&live_provider);
    let default_digest = compute_source_digest(&default_provider);

    assert_eq!(
        live_digest, default_digest,
        "live provider on canonical Universe tree must produce identical digest to default provider"
    );
}

/// LS-04: toolchain publication is refused when the binary is built with live mode.
#[test]
fn ls_04_toolchain_publication_refuses_live_mode() {
    let current_mode = universe_source_mode();
    let result = validate_toolchain_publication_source_mode();

    match current_mode {
        UniverseSourceMode::Live => {
            assert_eq!(
                result,
                Err(ToolchainPublicationModeError::LiveModeForbidden),
                "publication must be refused when built with live mode"
            );
        }
        UniverseSourceMode::Embedded => {
            assert!(
                result.is_ok(),
                "publication must succeed when built with embedded mode"
            );
        }
    }
}
