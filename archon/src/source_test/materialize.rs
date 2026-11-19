use super::fixture::ValidatedFixture;
use std::path::{Path, PathBuf};

/// Materialized temporary package for a single source fixture.
pub struct MaterializedFixture {
    pub _temp_dir: tempfile::TempDir,
    pub package_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub slug: String,
    pub is_bin: bool,
}

/// Writes stripped sources, extra files, and a synthetic `Archon.toml` into a `TempDir`.
pub fn materialize_fixture(slug: &str, fixture: &ValidatedFixture) -> Result<MaterializedFixture, String> {
    let temp_dir = tempfile::tempdir().map_err(|e| format!("cannot create tempdir: {e}"))?;
    let package_dir = temp_dir.path().join(slug);
    std::fs::create_dir_all(package_dir.join("src")).map_err(|e| format!("cannot create src dir: {e}"))?;

    for (rel, content) in &fixture.stripped_sources {
        write_rel_file(&package_dir, rel, content)?;
    }
    for (rel, content) in &fixture.extra_files {
        write_rel_file(&package_dir, rel, content)?;
    }

    let has_main = fixture.stripped_sources.contains_key("src/main.telos");
    let manifest = if has_main {
        format!(
            "[package]\nname = \"{slug}\"\nnamespace = \"{slug}\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"{slug}\"\nentry = \"{slug}.main\"\n"
        )
    } else {
        format!(
            "[package]\nname = \"{slug}\"\nnamespace = \"{slug}\"\nversion = \"0.1.0\"\n\n[lib]\nroot = \"{slug}\"\n"
        )
    };
    let manifest_path = package_dir.join("Archon.toml");
    std::fs::write(&manifest_path, manifest).map_err(|e| format!("cannot write Archon.toml: {e}"))?;

    Ok(MaterializedFixture {
        _temp_dir: temp_dir,
        package_dir,
        manifest_path,
        slug: slug.to_string(),
        is_bin: has_main,
    })
}

fn write_rel_file(root: &Path, rel: &str, content: &str) -> Result<(), String> {
    let dest = root.join(rel);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(&dest, content).map_err(|e| format!("cannot write {}: {e}", dest.display()))
}
