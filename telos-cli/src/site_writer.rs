//! Writes a generated documentation site to a directory (site contract §12, `SITE-I6`).
//!
//! The generator is pure; this is the only place a site touches the file
//! system. A directory is written only when it is absent, empty, or already a
//! `telos doc` site (it holds the marker file); nothing else is overwritten, and
//! every file is replaced atomically by rename.

use crate::error::CliError;
use std::fs;
use std::path::{Path, PathBuf};
use telos_doc_site::SiteFiles;

/// Marker (and manifest) file that proves a directory is a generated site.
pub const MARKER: &str = ".telosdoc-site";

/// The generator name recorded in the marker.
const GENERATOR: &str = "telos-doc-site";

/// Current marker schema.
const SCHEMA: u64 = 1;

fn io_error(path: &Path, error: impl std::fmt::Display) -> CliError {
    CliError::io(format!("{}: {error}", path.display()))
}

/// Fails when `path` exists and is a symbolic link.
fn refuse_symlink(path: &Path) -> Result<(), CliError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(CliError::usage(format!(
            "{} is a symbolic link; refusing to write a site through it",
            path.display()
        ))),
        Ok(_) | Err(_) => Ok(()),
    }
}

/// Checks that `dir` may receive a site.
fn check_target(dir: &Path) -> Result<(), CliError> {
    refuse_symlink(dir)?;
    let metadata = match fs::metadata(dir) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_error(dir, error)),
    };
    if !metadata.is_dir() {
        return Err(CliError::usage(format!("{} exists and is not a directory", dir.display())));
    }
    let mut entries = fs::read_dir(dir).map_err(|error| io_error(dir, error))?;
    if entries.next().is_none() {
        return Ok(());
    }
    let marker = dir.join(MARKER);
    let text = fs::read_to_string(&marker).map_err(|_| {
        CliError::usage(format!(
            "{} is not empty and was not created by `telos doc`; choose an empty or new directory",
            dir.display()
        ))
    })?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| CliError::usage(format!("{} is not a valid site marker", marker.display())))?;
    if value["generator"] != GENERATOR {
        return Err(CliError::usage(format!("{} is not a `telos doc` site marker", marker.display())));
    }
    Ok(())
}

/// Creates `dir` and its parents, refusing to pass through a symbolic link below `root`.
fn ensure_dir(root: &Path, dir: &Path) -> Result<(), CliError> {
    let relative = dir
        .strip_prefix(root)
        .map_err(|_| CliError::io(format!("{} escapes {}", dir.display(), root.display())))?;
    let mut current = root.to_path_buf();
    for component in relative.components() {
        current.push(component);
        refuse_symlink(&current)?;
        match fs::create_dir(&current) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if !current.is_dir() {
                    return Err(CliError::io(format!("{} exists and is not a directory", current.display())));
                }
            }
            Err(error) => return Err(io_error(&current, error)),
        }
    }
    Ok(())
}

/// Writes `bytes` to `target` through a sibling temporary file and a rename.
fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), CliError> {
    let mut temporary: PathBuf = target.to_path_buf();
    let name = target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    temporary.set_file_name(format!("{name}.telosdoc-tmp"));
    fs::write(&temporary, bytes).map_err(|error| io_error(&temporary, error))?;
    fs::rename(&temporary, target).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        io_error(target, error)
    })
}

/// Writes `site` into `dir` and returns the number of generated files written
/// (the marker is not counted).
pub fn write(dir: &Path, site: &SiteFiles) -> Result<usize, CliError> {
    check_target(dir)?;
    fs::create_dir_all(dir).map_err(|error| io_error(dir, error))?;
    let root = dir.canonicalize().map_err(|error| io_error(dir, error))?;
    for (path, body) in &site.files {
        let target = root.join(path.as_str());
        if let Some(parent) = target.parent() {
            ensure_dir(&root, parent)?;
        }
        write_atomic(&target, body)?;
    }
    let files = site.files.keys().map(|path| path.as_str()).collect::<Vec<_>>();
    let marker = serde_json::json!({ "generator": GENERATOR, "schema": SCHEMA, "files": files });
    let mut text = serde_json::to_string_pretty(&marker).expect("marker is serializable");
    text.push('\n');
    write_atomic(&root.join(MARKER), text.as_bytes())?;
    Ok(site.files.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalcom_compiler_artifact::presentation::{DocumentationCoverageV1, DocumentationRetentionV1, PresentationSectionV1};
    use telos_doc_site::{PackageLabel, SiteInput, SiteLimits};

    fn site() -> SiteFiles {
        let section = PresentationSectionV1::new(
            DocumentationRetentionV1::Public,
            DocumentationCoverageV1 {
                documented_symbols: 0,
                total_symbols: 0,
            },
            Vec::new(),
        );
        telos_doc_site::generate(&SiteInput {
            package: PackageLabel {
                name: "p".into(),
                version: "1".into(),
            },
            section: &section,
            diagnostics: &[],
            limits: SiteLimits::default(),
        })
        .expect("site")
    }

    #[test]
    fn writes_a_new_directory_and_rewrites_an_owned_one_identically() {
        let scratch = tempfile::tempdir().unwrap();
        let target = scratch.path().join("out").join("site");
        assert_eq!(write(&target, &site()).unwrap(), 6);
        let first = fs::read(target.join("index.html")).unwrap();
        assert!(target.join("assets/site.css").is_file() && target.join("assets/nav.js").is_file() && target.join("assets/site.js").is_file());
        assert!(fs::read_to_string(target.join(MARKER)).unwrap().contains("\"telos-doc-site\""));
        assert_eq!(write(&target, &site()).unwrap(), 6);
        assert_eq!(fs::read(target.join("index.html")).unwrap(), first);
        assert!(
            fs::read_dir(&target)
                .unwrap()
                .all(|entry| !entry.unwrap().file_name().to_string_lossy().ends_with(".telosdoc-tmp"))
        );
    }

    #[test]
    fn an_empty_existing_directory_is_accepted() {
        let scratch = tempfile::tempdir().unwrap();
        assert!(write(scratch.path(), &site()).is_ok());
    }

    #[test]
    fn a_foreign_directory_is_refused_and_left_untouched() {
        let scratch = tempfile::tempdir().unwrap();
        fs::write(scratch.path().join("precious.txt"), "keep").unwrap();
        fs::write(scratch.path().join("index.html"), "mine").unwrap();
        let error = write(scratch.path(), &site()).unwrap_err();
        assert_eq!(error.class(), crate::error::ExitClass::Usage);
        assert_eq!(fs::read_to_string(scratch.path().join("precious.txt")).unwrap(), "keep");
        assert_eq!(fs::read_to_string(scratch.path().join("index.html")).unwrap(), "mine");
        assert!(!scratch.path().join(MARKER).exists());
    }

    #[test]
    fn a_foreign_marker_is_refused() {
        let scratch = tempfile::tempdir().unwrap();
        fs::write(scratch.path().join(MARKER), "{\"generator\": \"someone-else\"}").unwrap();
        assert!(write(scratch.path(), &site()).is_err());
        fs::write(scratch.path().join(MARKER), "not json").unwrap();
        assert!(write(scratch.path(), &site()).is_err());
    }

    #[test]
    fn a_file_target_is_refused() {
        let scratch = tempfile::tempdir().unwrap();
        let file = scratch.path().join("file");
        fs::write(&file, "x").unwrap();
        assert_eq!(write(&file, &site()).unwrap_err().class(), crate::error::ExitClass::Usage);
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_never_followed() {
        use std::os::unix::fs::symlink;
        let scratch = tempfile::tempdir().unwrap();
        let outside = scratch.path().join("outside");
        fs::create_dir(&outside).unwrap();
        // The target directory itself is a link.
        let link = scratch.path().join("link");
        symlink(&outside, &link).unwrap();
        assert!(write(&link, &site()).is_err());
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
        // A subdirectory of an owned site is a link.
        let owned = scratch.path().join("owned");
        write(&owned, &site()).unwrap();
        fs::remove_dir_all(owned.join("assets")).unwrap();
        symlink(&outside, owned.join("assets")).unwrap();
        assert!(write(&owned, &site()).is_err());
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0, "nothing was written through the link");
    }
}
