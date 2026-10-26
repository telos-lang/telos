//! Writes a generated documentation site to a directory (site contract §17, `SITE-I6`).
//!
//! The generator is pure; this is the only place a site touches the file
//! system. A directory is written only when it is absent, empty, or already a
//! `telos doc` site (it holds the marker file); nothing else is overwritten, and
//! every file is replaced atomically by rename.
//!
//! The marker doubles as a manifest (schema 2): every generated file with its
//! BLAKE3 digest. A rewrite touches only files that are new or whose digest
//! changed, removes files the previous manifest listed and the new site omits,
//! and never touches anything the manifest does not list.

use crate::error::CliError;
use std::fs;
use std::path::{Path, PathBuf};
use telos_doc_site::SiteFiles;

/// Marker (and manifest) file that proves a directory is a generated site.
pub const MARKER: &str = ".telosdoc-site";

/// The generator name recorded in the marker.
const GENERATOR: &str = "telos-doc-site";

/// Current marker schema.
const SCHEMA: u64 = 2;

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

/// What a [`write`] did.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WriteReport {
    /// Files created or replaced.
    pub written: usize,
    /// Files already up to date.
    pub unchanged: usize,
    /// Files of the previous site that the new one omits.
    pub removed: usize,
}

impl WriteReport {
    /// The number of files in the site.
    pub fn total(&self) -> usize {
        self.written + self.unchanged
    }
}

fn digest_of(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// A manifest path is a relative path of plain components, never `..`, absolute, or the marker.
fn safe_relative(path: &str) -> bool {
    !path.is_empty()
        && path != MARKER
        && !path.contains('\\')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != ".." && !part.ends_with(".telosdoc-tmp"))
}

/// The files the marker in `dir` lists, with their digests (`None` for a schema 1 marker).
fn read_manifest(dir: &Path) -> Result<Vec<(String, Option<String>)>, CliError> {
    let marker = dir.join(MARKER);
    let Ok(text) = fs::read_to_string(&marker) else {
        return Ok(Vec::new());
    };
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| CliError::usage(format!("{} is not a valid site marker", marker.display())))?;
    let mut files = Vec::new();
    match &value["files"] {
        serde_json::Value::Array(paths) => {
            for path in paths {
                files.push((path.as_str().unwrap_or_default().to_owned(), None));
            }
        }
        serde_json::Value::Object(map) => {
            for (path, digest) in map {
                files.push((path.clone(), digest.as_str().map(str::to_owned)));
            }
        }
        _ => {}
    }
    if let Some((path, _)) = files.iter().find(|(path, _)| !safe_relative(path)) {
        return Err(CliError::usage(format!(
            "{}: manifest path `{path}` is not a plain relative path",
            marker.display()
        )));
    }
    Ok(files)
}

/// Writes `site` into `dir`.
///
/// Only new or changed files are written; files the previous manifest listed and `site` omits are
/// removed, with the directories that empties; files the manifest does not list are never touched.
/// The manifest is rewritten last.
pub fn write(dir: &Path, site: &SiteFiles) -> Result<WriteReport, CliError> {
    check_target(dir)?;
    // Validate the previous manifest before anything is written.
    let previous = read_manifest(dir)?;
    fs::create_dir_all(dir).map_err(|error| io_error(dir, error))?;
    let root = dir.canonicalize().map_err(|error| io_error(dir, error))?;
    let previous_digest: std::collections::BTreeMap<&str, Option<&str>> = previous.iter().map(|(path, digest)| (path.as_str(), digest.as_deref())).collect();
    let mut report = WriteReport::default();
    let mut manifest = serde_json::Map::new();
    for (path, body) in &site.files {
        let digest = digest_of(body);
        let target = root.join(path.as_str());
        let current = previous_digest.get(path.as_str()).copied().flatten() == Some(digest.as_str()) && target.is_file();
        if current {
            report.unchanged += 1;
        } else {
            if let Some(parent) = target.parent() {
                ensure_dir(&root, parent)?;
            }
            write_atomic(&target, body)?;
            report.written += 1;
        }
        manifest.insert(path.as_str().to_owned(), serde_json::Value::String(digest));
    }
    for (path, _) in &previous {
        if manifest.contains_key(path) {
            continue;
        }
        let target = root.join(path);
        // A listed path below a symbolic link is left alone.
        let mut parent = target.parent();
        let mut linked = false;
        while let Some(directory) = parent.filter(|directory| directory.starts_with(&root) && *directory != root) {
            linked |= fs::symlink_metadata(directory).is_ok_and(|metadata| metadata.file_type().is_symlink());
            parent = directory.parent();
        }
        if linked {
            continue;
        }
        if fs::remove_file(&target).is_ok() {
            report.removed += 1;
        }
        let mut parent = target.parent();
        while let Some(directory) = parent.filter(|directory| directory.starts_with(&root) && *directory != root) {
            if fs::remove_dir(directory).is_err() {
                break;
            }
            parent = directory.parent();
        }
    }
    let marker = serde_json::json!({ "generator": GENERATOR, "schema": SCHEMA, "files": manifest });
    let mut text = serde_json::to_string_pretty(&marker).expect("marker is serializable");
    text.push('\n');
    write_atomic(&root.join(MARKER), text.as_bytes())?;
    Ok(report)
}

/// Verifies a generated site in `dir` using its manifest: every listed file exists with its recorded
/// digest, and every relative `href`/`src` in a listed page resolves to a listed file and, with a
/// fragment, to an `id` in it. Returns the problems found.
pub fn check(dir: &Path) -> Result<Vec<String>, CliError> {
    refuse_symlink(dir)?;
    let files = read_manifest(dir)?;
    if files.is_empty() {
        return Err(CliError::usage(format!("{} holds no `telos doc` site manifest", dir.display())));
    }
    let listed: std::collections::BTreeSet<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    let mut problems = Vec::new();
    let mut ids: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    let mut pages: Vec<(String, String)> = Vec::new();
    for (path, digest) in &files {
        let Ok(bytes) = fs::read(dir.join(path)) else {
            problems.push(format!("{path}: listed in the manifest but missing"));
            continue;
        };
        if let Some(digest) = digest
            && digest_of(&bytes) != *digest
        {
            problems.push(format!("{path}: content differs from the manifest digest"));
        }
        if path.ends_with(".html") {
            let html = String::from_utf8_lossy(&bytes).into_owned();
            ids.insert(path.clone(), attribute_values(&html, "id").into_iter().map(str::to_owned).collect());
            pages.push((path.clone(), html));
        }
    }
    for (path, html) in &pages {
        for attribute in ["href", "src"] {
            for value in attribute_values(html, attribute) {
                if value.contains(':') || value.starts_with("//") {
                    continue;
                }
                let (target, fragment) = resolve(path, value);
                let Some(target) = target else {
                    problems.push(format!("{path}: {attribute}=\"{value}\" escapes the site"));
                    continue;
                };
                if !listed.contains(target.as_str()) {
                    problems.push(format!("{path}: {attribute}=\"{value}\" -> missing {target}"));
                } else if let Some(fragment) = fragment
                    && let Some(set) = ids.get(&target)
                    && !set.contains(&fragment)
                {
                    problems.push(format!("{path}: {attribute}=\"{value}\" -> no id `{fragment}` in {target}"));
                }
            }
        }
    }
    Ok(problems)
}

fn attribute_values<'a>(html: &'a str, attribute: &str) -> Vec<&'a str> {
    let needle = format!(" {attribute}=\"");
    let mut values = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(&needle) {
        let after = &rest[start + needle.len()..];
        let Some(end) = after.find('"') else { break };
        values.push(&after[..end]);
        rest = &after[end..];
    }
    values
}

/// Resolves `reference` against the page at `from`; `None` when it climbs out of the site.
fn resolve(from: &str, reference: &str) -> (Option<String>, Option<String>) {
    let (path, fragment) = match reference.split_once('#') {
        Some((path, fragment)) => (path, Some(fragment.to_owned())),
        None => (reference, None),
    };
    if path.is_empty() {
        return (Some(from.to_owned()), fragment);
    }
    let mut segments: Vec<&str> = from.split('/').collect();
    segments.pop();
    for part in path.split('/') {
        match part {
            ".." => {
                if segments.pop().is_none() {
                    return (None, fragment);
                }
            }
            "." | "" => {}
            other => segments.push(other),
        }
    }
    (Some(segments.join("/")), fragment)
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
        let first_report = write(&target, &site()).unwrap();
        assert_eq!(first_report.total(), site().files.len());
        let first = fs::read(target.join("index.html")).unwrap();
        assert!(target.join("assets/site.css").is_file() && target.join("assets/nav.js").is_file() && target.join("assets/site.js").is_file());
        assert!(fs::read_to_string(target.join(MARKER)).unwrap().contains("\"telos-doc-site\""));
        let again = write(&target, &site()).unwrap();
        assert_eq!((again.written, again.removed), (0, 0), "a no-op regeneration writes nothing");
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

    #[test]
    fn regeneration_rewrites_changed_files_removes_omitted_ones_and_spares_user_files() {
        let scratch = tempfile::tempdir().unwrap();
        let target = scratch.path().join("site");
        let mut first = site();
        let extra = telos_doc_site::SitePath::new("deep/dir/page.html", 200).unwrap();
        first.files.insert(extra.clone(), b"<p>x</p>".to_vec());
        write(&target, &first).unwrap();
        fs::write(target.join("mine.txt"), "keep").unwrap();
        let mut second = site();
        let index = telos_doc_site::SitePath::new("index.html", 200).unwrap();
        second.files.get_mut(&index).unwrap().extend_from_slice(b"<!-- changed -->");
        let report = write(&target, &second).unwrap();
        assert_eq!((report.written, report.removed), (1, 1));
        assert!(!target.join("deep").exists(), "emptied directories go too");
        assert_eq!(fs::read_to_string(target.join("mine.txt")).unwrap(), "keep");
        assert!(check(&target).unwrap().is_empty());
        fs::write(target.join("assets/site.css"), "tampered").unwrap();
        assert_eq!(check(&target).unwrap().len(), 1);
    }

    #[test]
    fn a_manifest_path_escaping_the_directory_is_rejected_before_any_write() {
        let scratch = tempfile::tempdir().unwrap();
        let target = scratch.path().join("site");
        write(&target, &site()).unwrap();
        fs::write(scratch.path().join("outside.txt"), "keep").unwrap();
        let marker = fs::read_to_string(target.join(MARKER)).unwrap();
        let mut value: serde_json::Value = serde_json::from_str(&marker).unwrap();
        value["files"]["../outside.txt"] = serde_json::Value::String("00".into());
        fs::write(target.join(MARKER), value.to_string()).unwrap();
        let mut changed = site();
        changed.files.clear();
        assert!(write(&target, &changed).is_err());
        assert_eq!(fs::read_to_string(scratch.path().join("outside.txt")).unwrap(), "keep");
        assert!(target.join("index.html").is_file(), "nothing was removed");
    }
}
