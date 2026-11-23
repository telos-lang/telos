use super::marker::{MarkerPosition, parse_marked_source};
use crate::test_identity::TestIdentity;
use telos_compiler_artifact::test_catalog_v2::StableTestId;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Expected compilation mode of a source fixture.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FixtureMode {
    Pass,
    Fail,
}

/// Expected diagnostic severity.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExpectedSeverity {
    #[default]
    Error,
    Warning,
}

/// Expected related evidence label inside `DiagnosticLabel`s.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExpectedRelated {
    pub at: String,
}

/// Expected diagnostic in `fixture.toml`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExpectedDiagnostic {
    pub code: String,
    #[serde(default)]
    pub severity: ExpectedSeverity,
    pub at: String,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub related: Vec<ExpectedRelated>,
}

/// Raw `fixture.toml` schema.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawFixtureDescriptor {
    pub mode: FixtureMode,
    #[serde(default)]
    pub allow_extra_errors: Vec<String>,
    #[serde(default)]
    pub forbid_warnings: bool,
    #[serde(default)]
    pub expect: Vec<ExpectedDiagnostic>,
    #[serde(default)]
    pub assert: Option<toml::Value>,
}

/// Resolved anchor coordinates in a fixture-relative source file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedAnchor {
    pub file: String,
    pub start: MarkerPosition,
    pub end: Option<MarkerPosition>,
}

/// Resolved expectation ready for pure matching.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedExpectation {
    pub code: String,
    pub severity: ExpectedSeverity,
    pub primary: ExpectedAnchor,
    pub related: Vec<ExpectedAnchor>,
}

/// Validated fixture ready for materialization and execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatedFixture {
    pub mode: FixtureMode,
    pub allow_extra_errors: Vec<String>,
    pub forbid_warnings: bool,
    pub expect: Vec<ResolvedExpectation>,
    /// Map from fixture-relative path (e.g. `src/main.telos`) to stripped source text.
    pub stripped_sources: BTreeMap<String, String>,
    /// Extra non-`.telos` files inside `src/` (e.g. `src/.telos`).
    pub extra_files: BTreeMap<String, String>,
}

/// Interim structural identity for a source fixture.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct SourceTestId {
    pub package: String,
    pub path: Vec<String>,
    pub stable_id: StableTestId,
}

impl SourceTestId {
    pub fn new(package: &str, version: &str, path: Vec<String>) -> Self {
        let stable_id = StableTestId::derive_source(package, version, &path);
        Self {
            package: package.to_string(),
            path,
            stable_id,
        }
    }

    /// Lane-neutral identity this fixture normalizes into.
    pub fn identity(&self) -> TestIdentity {
        TestIdentity::source(&self.package, self.path.clone())
    }

    /// Canonical filterable name: `<package>::source::<group>/<name>`.
    pub fn filter_name(&self) -> String {
        self.identity().filter_name()
    }

    /// Legacy suite name: `source:<group>` (or `source` if ungrouped).
    pub fn suite_name(&self) -> String {
        self.identity().suite_name()
    }

    /// Legacy case name: `<name>`.
    pub fn case_name(&self) -> String {
        self.identity().case_name()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SourceDiscoveryError {
    #[error("cannot read source fixture directory `{path}`: {source}")]
    ReadDirectory {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot inspect source fixture entry `{path}`: {source}")]
    InspectEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// A discovered source fixture prior to any compiler invocation.
#[derive(Clone, Debug)]
pub struct DiscoveredFixture {
    pub test_id: SourceTestId,
    pub root: PathBuf,
    pub validated: Result<ValidatedFixture, String>,
}

/// Discovers all `<package_root>/tests/source/**/fixture.toml` fixtures without invoking the compiler.
///
/// Discovery failures are infrastructure errors. They are not converted into an
/// empty fixture set, because doing so could make an unreadable test tree look
/// like a successful run with zero tests.
pub fn discover_fixtures(package_name: &str, package_version: &str, package_root: &Path) -> Result<Vec<DiscoveredFixture>, SourceDiscoveryError> {
    let source_root = package_root.join("tests").join("source");
    let mut fixture_dirs = Vec::new();
    collect_fixture_dirs(&source_root, &mut fixture_dirs)?;
    fixture_dirs.sort();

    Ok(fixture_dirs
        .into_iter()
        .map(|dir| {
            let rel = dir.strip_prefix(&source_root).unwrap_or(&dir);
            let path_segments: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
            let test_id = SourceTestId::new(package_name, package_version, path_segments);
            let validated = load_and_validate_fixture(&dir);
            DiscoveredFixture { test_id, root: dir, validated }
        })
        .collect())
}

fn collect_fixture_dirs(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), SourceDiscoveryError> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(SourceDiscoveryError::ReadDirectory {
                path: dir.to_path_buf(),
                source,
            });
        }
    };

    match std::fs::metadata(dir.join("fixture.toml")) {
        Ok(metadata) if metadata.is_file() => {
            out.push(dir.to_path_buf());
            return Ok(());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(SourceDiscoveryError::InspectEntry {
                path: dir.join("fixture.toml"),
                source,
            });
        }
    }

    let mut child_dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| SourceDiscoveryError::ReadDirectory {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|source| SourceDiscoveryError::InspectEntry {
            path: path.clone(),
            source,
        })?;
        if kind.is_dir() {
            child_dirs.push(path);
        }
    }
    child_dirs.sort();
    for path in child_dirs {
        collect_fixture_dirs(&path, out)?;
    }
    Ok(())
}

fn collect_files(root: &Path, current: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let entries = std::fs::read_dir(current).map_err(|e| format!("cannot read {}: {e}", current.display()))?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read directory entry in {}: {e}", current.display()))?;
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        let metadata = std::fs::metadata(&path).map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
        if metadata.is_dir() {
            collect_files(root, &path, out)?;
        } else if metadata.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("strip prefix: {e}"))?
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, path));
        }
    }
    Ok(())
}

fn load_and_validate_fixture(dir: &Path) -> Result<ValidatedFixture, String> {
    let toml_path = dir.join("fixture.toml");
    let raw_toml = std::fs::read_to_string(&toml_path).map_err(|e| format!("cannot read {}: {e}", toml_path.display()))?;
    let raw: RawFixtureDescriptor = toml::from_str(&raw_toml).map_err(|e| format!("invalid fixture.toml: {e}"))?;

    if raw.assert.is_some() {
        return Err("`[[assert]]` is not yet supported in P0".to_string());
    }

    let src_dir = dir.join("src");
    if !src_dir.is_dir() {
        return Err("fixture is missing `src/` directory".to_string());
    }

    let mut files = Vec::new();
    collect_files(dir, &src_dir, &mut files)?;

    let mut stripped_sources = BTreeMap::new();
    let mut extra_files = BTreeMap::new();
    let mut file_anchors: BTreeMap<String, BTreeMap<String, MarkerPosition>> = BTreeMap::new();

    for (rel, abs) in files {
        let content = std::fs::read_to_string(&abs).map_err(|e| format!("cannot read {rel}: {e}"))?;
        if rel.ends_with(".telos") && !rel.ends_with("/.telos") && rel != "src/.telos" {
            let marked = parse_marked_source(&content).map_err(|e| format!("{rel}: {e}"))?;
            stripped_sources.insert(rel.clone(), marked.stripped_text);
            file_anchors.insert(rel, marked.anchors);
        } else {
            extra_files.insert(rel, content);
        }
    }

    let mut expect = Vec::with_capacity(raw.expect.len());
    for exp in raw.expect {
        let (file, start) = resolve_anchor(&exp.at, &file_anchors)?;
        let end = match exp.to {
            Some(ref to_spec) => {
                let (end_file, end_pos) = resolve_anchor(to_spec, &file_anchors)?;
                if end_file != file {
                    return Err(format!("`to` marker `{to_spec}` is in `{end_file}`, expected `{file}`"));
                }
                Some(end_pos)
            }
            None => None,
        };
        let mut related = Vec::with_capacity(exp.related.len());
        for rel in exp.related {
            let (rel_file, rel_pos) = resolve_anchor(&rel.at, &file_anchors)?;
            related.push(ExpectedAnchor {
                file: rel_file,
                start: rel_pos,
                end: None,
            });
        }
        expect.push(ResolvedExpectation {
            code: exp.code,
            severity: exp.severity,
            primary: ExpectedAnchor { file, start, end },
            related,
        });
    }

    Ok(ValidatedFixture {
        mode: raw.mode,
        allow_extra_errors: raw.allow_extra_errors,
        forbid_warnings: raw.forbid_warnings,
        expect,
        stripped_sources,
        extra_files,
    })
}

fn resolve_anchor(spec: &str, file_anchors: &BTreeMap<String, BTreeMap<String, MarkerPosition>>) -> Result<(String, MarkerPosition), String> {
    if let Some((file_part, marker_name)) = spec.split_once('#') {
        let normalized = if file_part.starts_with("src/") {
            file_part.to_string()
        } else {
            format!("src/{file_part}")
        };
        let anchors = file_anchors
            .get(&normalized)
            .ok_or_else(|| format!("unknown file `{normalized}` in anchor `{spec}`"))?;
        let pos = anchors
            .get(marker_name)
            .copied()
            .ok_or_else(|| format!("unknown marker `{marker_name}` in `{normalized}`"))?;
        return Ok((normalized, pos));
    }

    let mut matches = Vec::new();
    for (file, anchors) in file_anchors {
        if let Some(pos) = anchors.get(spec) {
            matches.push((file.clone(), *pos));
        }
    }
    match matches.len() {
        0 => Err(format!("unknown marker `{spec}`")),
        1 => Ok(matches.remove(0)),
        _ => Err(format!("ambiguous marker `{spec}` (qualify with `file#{spec}`)")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_identity_changes_only_with_logical_package_or_fixture_path() {
        let a = SourceTestId::new("pkg", "1.0.0", vec!["group".into(), "case".into()]);
        let same = SourceTestId::new("pkg", "1.0.0", vec!["group".into(), "case".into()]);
        let version = SourceTestId::new("pkg", "1.0.1", vec!["group".into(), "case".into()]);
        let path = SourceTestId::new("pkg", "1.0.0", vec!["group".into(), "other".into()]);
        assert_eq!(a.stable_id, same.stable_id);
        assert_ne!(a.stable_id, version.stable_id);
        assert_ne!(a.stable_id, path.stable_id);
    }

    #[test]
    fn rejects_unknown_fields_and_unsupported_assert() {
        let dir = tempfile::tempdir().expect("tempdir");
        let fix = dir.path().join("tests/source/grp/bad_key");
        std::fs::create_dir_all(fix.join("src")).unwrap();
        std::fs::write(fix.join("src/main.telos"), "const x = 1\n").unwrap();
        std::fs::write(fix.join("fixture.toml"), "mode = \"pass\"\nbogus = 1\n").unwrap();

        let discovered = discover_fixtures("pkg", "0.1.0", dir.path()).unwrap();
        assert_eq!(discovered.len(), 1);
        assert!(discovered[0].validated.is_err());

        std::fs::write(fix.join("fixture.toml"), "mode = \"pass\"\n[[assert]]\nkind = \"x\"\n").unwrap();
        let discovered = discover_fixtures("pkg", "0.1.0", dir.path()).unwrap();
        assert!(discovered[0].validated.as_ref().unwrap_err().contains("not yet supported"));
    }

    #[test]
    fn rejects_unknown_and_ambiguous_markers() {
        let dir = tempfile::tempdir().expect("tempdir");
        let fix = dir.path().join("tests/source/grp/ambig");
        std::fs::create_dir_all(fix.join("src")).unwrap();
        std::fs::write(fix.join("src/a.telos"), "/*@m*/const a = 1\n").unwrap();
        std::fs::write(fix.join("src/b.telos"), "/*@m*/const b = 2\n").unwrap();
        std::fs::write(fix.join("fixture.toml"), "mode = \"fail\"\n[[expect]]\ncode = \"c\"\nat = \"m\"\n").unwrap();
        let d = discover_fixtures("pkg", "0.1.0", dir.path()).unwrap();
        assert!(d[0].validated.as_ref().unwrap_err().contains("ambiguous"));

        // Qualifying with file#marker resolves ambiguity.
        std::fs::write(fix.join("fixture.toml"), "mode = \"fail\"\n[[expect]]\ncode = \"c\"\nat = \"a.telos#m\"\n").unwrap();
        let d2 = discover_fixtures("pkg", "0.1.0", dir.path()).unwrap();
        assert!(d2[0].validated.is_ok());

        // Unknown marker fails validation.
        std::fs::write(fix.join("fixture.toml"), "mode = \"fail\"\n[[expect]]\ncode = \"c\"\nat = \"missing\"\n").unwrap();
        let d3 = discover_fixtures("pkg", "0.1.0", dir.path()).unwrap();
        assert!(d3[0].validated.as_ref().unwrap_err().contains("unknown marker"));
    }
}
