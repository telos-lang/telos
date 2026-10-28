use jiff::Timestamp;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

/// Build-time details embedded in Archon and Telos binaries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildMetadata {
    pub built_at: String,
    pub source_revision: String,
    pub host: String,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum BuildMetadataError {
    #[error("SOURCE_DATE_EPOCH must be an integer number of seconds: {0}")]
    InvalidSourceDateEpoch(String),
    #[error("build timestamp is outside the supported range")]
    TimestampOutOfRange,
    #[error("system clock is before the Unix epoch")]
    ClockBeforeEpoch,
}

/// Formats Unix seconds as an RFC 3339 UTC timestamp with second precision.
pub fn format_epoch_utc(seconds: i64) -> Result<String, BuildMetadataError> {
    Timestamp::from_second(seconds)
        .map(|timestamp| timestamp.to_string())
        .map_err(|_| BuildMetadataError::TimestampOutOfRange)
}

/// Resolves a reproducible build instant when `SOURCE_DATE_EPOCH` is set.
pub fn resolve_build_metadata(
    source_date_epoch: Option<&str>,
    current_epoch: i64,
    revision: impl Into<String>,
    host: impl Into<String>,
) -> Result<BuildMetadata, BuildMetadataError> {
    let seconds = match source_date_epoch {
        Some(value) => value.parse::<i64>().map_err(|_| BuildMetadataError::InvalidSourceDateEpoch(value.into()))?,
        None => current_epoch,
    };
    Ok(BuildMetadata {
        built_at: format_epoch_utc(seconds)?,
        source_revision: revision.into(),
        host: host.into(),
    })
}

/// Resolves a source revision from an explicit override or the checkout's Git HEAD.
pub fn source_revision(override_value: Option<&str>, repository: &Path) -> String {
    if let Some(revision) = override_value.map(str::trim).filter(|revision| is_revision(revision)) {
        return revision.to_ascii_lowercase();
    }
    Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|revision| revision.trim().to_owned())
        .filter(|revision| is_revision(revision))
        .unwrap_or_else(|| "unknown".into())
}

fn is_revision(revision: &str) -> bool {
    matches!(revision.len(), 40 | 64) && revision.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Emits Cargo build metadata for the calling package's build script.
pub fn emit_cargo_build_metadata(package_dir: &Path) {
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    println!("cargo:rerun-if-env-changed=PHALCOM_SOURCE_REVISION");
    println!("cargo:rerun-if-env-changed=TARGET");
    println!("cargo:rerun-if-changed={}", package_dir.join("Cargo.toml").display());
    println!("cargo:rerun-if-changed={}", package_dir.join("src").display());

    let repository = workspace_root(package_dir);
    emit_git_rerun_paths(&repository);

    let current_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or_else(|_| panic!("{}", BuildMetadataError::ClockBeforeEpoch));
    let source_date_epoch = optional_build_env("SOURCE_DATE_EPOCH");
    let revision_override = optional_build_env("PHALCOM_SOURCE_REVISION");
    let revision = source_revision(revision_override.as_deref(), &repository);
    let host = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    let metadata = resolve_build_metadata(source_date_epoch.as_deref(), current_epoch, revision, host).unwrap_or_else(|error| panic!("{error}"));

    println!("cargo:rustc-env=PHALCOM_BUILD_TIMESTAMP={}", metadata.built_at);
    println!("cargo:rustc-env=PHALCOM_SOURCE_REVISION={}", metadata.source_revision);
    println!("cargo:rustc-env=PHALCOM_BUILD_HOST={}", metadata.host);
}

fn optional_build_env(name: &str) -> Option<String> {
    match std::env::var(name) {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => panic!("cannot read {name}: {error}"),
    }
}

fn workspace_root(package_dir: &Path) -> PathBuf {
    package_dir
        .ancestors()
        .find(|directory| {
            directory.join("Cargo.toml").is_file() && std::fs::read_to_string(directory.join("Cargo.toml")).is_ok_and(|text| text.contains("[workspace]"))
        })
        .unwrap_or(package_dir)
        .to_path_buf()
}

fn emit_git_rerun_paths(repository: &Path) {
    let git_path = |name: &str| {
        Command::new("git")
            .arg("-C")
            .arg(repository)
            .args(["rev-parse", "--git-path", name])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|path| path.trim().to_owned())
            .filter(|path| !path.is_empty())
            .map(|path| {
                if Path::new(&path).is_absolute() {
                    PathBuf::from(path)
                } else {
                    repository.join(path)
                }
            })
    };
    if let Some(head) = git_path("HEAD") {
        println!("cargo:rerun-if-changed={}", head.display());
        if let Ok(contents) = std::fs::read_to_string(&head) {
            if let Some(reference) = contents.trim().strip_prefix("ref: ") {
                if let Some(reference_path) = git_path(reference) {
                    println!("cargo:rerun-if-changed={}", reference_path.display());
                }
            }
        }
    }
    if let Some(packed_refs) = git_path("packed-refs") {
        println!("cargo:rerun-if-changed={}", packed_refs.display());
    }
}

#[cfg(test)]
mod tests {
    use super::{BuildMetadataError, format_epoch_utc, resolve_build_metadata, source_revision};

    #[test]
    fn source_date_epoch_formats_in_utc() {
        assert_eq!(format_epoch_utc(0).unwrap(), "1970-01-01T00:00:00Z");
        assert_eq!(format_epoch_utc(1_798_761_600).unwrap(), "2027-01-01T00:00:00Z");
        assert_eq!(resolve_build_metadata(Some("0"), 123, "rev", "host").unwrap().built_at, "1970-01-01T00:00:00Z");
        assert_eq!(
            resolve_build_metadata(None, 1_798_761_600, "rev", "host").unwrap().built_at,
            "2027-01-01T00:00:00Z"
        );
        assert!(matches!(
            resolve_build_metadata(Some("not-an-epoch"), 123, "rev", "host"),
            Err(BuildMetadataError::InvalidSourceDateEpoch(_))
        ));
    }

    #[test]
    fn source_revision_uses_override_and_reports_unknown_without_git() {
        let temp = tempfile::tempdir().unwrap();
        let revision = "A".repeat(40);
        assert_eq!(source_revision(Some(&format!(" {revision} \n")), temp.path()), revision.to_ascii_lowercase());
        assert_eq!(source_revision(Some("abc123"), temp.path()), "unknown");
        assert_eq!(source_revision(None, temp.path()), "unknown");
    }

    #[test]
    fn epoch_out_of_range_is_reported() {
        assert_eq!(format_epoch_utc(i64::MAX), Err(BuildMetadataError::TimestampOutOfRange));
    }
}
