//! Builds the React documentation site from a projected `ApiDocBundle` (`telos doc --format web`).
//!
//! The bundle is written beneath the requested documentation output, the
//! `apps/telos-docs` build reads it through `TELOS_DOCS_BUNDLE`, and the prerendered output is
//! copied into the output directory. The output is written only when it is absent, empty, or a
//! previous web build (it holds the marker file); the app never inspects source (spec §4).

use crate::error::CliError;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use telos_doc_site::PackageLabel;

/// Marker file proving a directory is a generated web site.
pub const MARKER: &str = ".telosdoc-web";

fn io_error(path: &Path, error: impl std::fmt::Display) -> CliError {
    CliError::io(format!("{}: {error}", path.display()))
}

/// A path component that cannot escape the build directory.
fn safe_component(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect()
}

fn check_target(dir: &Path) -> Result<(), CliError> {
    if fs::symlink_metadata(dir).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(CliError::usage(format!(
            "{} is a symbolic link; refusing to write a site through it",
            dir.display()
        )));
    }
    match fs::read_dir(dir) {
        Ok(mut entries) => {
            if entries.next().is_some() && !dir.join(MARKER).is_file() {
                return Err(CliError::usage(format!(
                    "{} is not empty and was not created by `telos doc --format web`",
                    dir.display()
                )));
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error(dir, error)),
    }
}

fn copy_tree(from: &Path, to: &Path) -> Result<usize, CliError> {
    fs::create_dir_all(to).map_err(|error| io_error(to, error))?;
    let mut count = 0;
    let mut entries: Vec<_> = fs::read_dir(from)
        .map_err(|error| io_error(from, error))?
        .collect::<Result<_, _>>()
        .map_err(|error| io_error(from, error))?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|error| io_error(&entry.path(), error))?;
        if kind.is_dir() {
            count += copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target).map_err(|error| io_error(&target, error))?;
            count += 1;
        }
    }
    Ok(count)
}

/// Builds the site and returns the number of files written to `output`.
pub fn build(app: &Path, output: &Path, package: &PackageLabel, bundle: &str) -> Result<usize, CliError> {
    if !app.join("package.json").is_file() {
        return Err(CliError::usage(format!(
            "{} is not the telos-docs app (no package.json); pass --web-app",
            app.display()
        )));
    }
    check_target(output)?;
    let input_dir: PathBuf = output
        .parent()
        .ok_or_else(|| CliError::usage(format!("{} has no parent documentation directory", output.display())))?
        .join(".build")
        .join(safe_component(&package.name))
        .join(safe_component(&package.version));
    fs::create_dir_all(&input_dir).map_err(|error| io_error(&input_dir, error))?;
    let bundle_file = input_dir.join("api-docs.json");
    fs::write(&bundle_file, bundle).map_err(|error| io_error(&bundle_file, error))?;
    let bundle_abs = fs::canonicalize(&bundle_file).map_err(|error| io_error(&bundle_file, error))?;
    let status = Command::new("pnpm")
        .arg("--dir")
        .arg(app)
        .arg("build")
        .env("TELOS_DOCS_BUNDLE", &bundle_abs)
        .status()
        .map_err(|error| {
            CliError::io(format!(
                "cannot run `pnpm` (is it installed, and did you run `pnpm install` in {}?): {error}",
                app.display()
            ))
        })?;
    if !status.success() {
        return Err(CliError::documentation(format!("the telos-docs build failed ({status})")));
    }
    let built = app.join("dist/client");
    if !built.is_dir() {
        return Err(CliError::documentation(format!("{} was not produced by the build", built.display())));
    }
    if output.exists() {
        fs::remove_dir_all(output).map_err(|error| io_error(output, error))?;
    }
    let mut written = copy_tree(&built, output)?;
    let copy = output.join("api-docs.json");
    fs::write(&copy, bundle).map_err(|error| io_error(&copy, error))?;
    fs::write(
        output.join(MARKER),
        format!(
            "{{\"generator\":\"telos-docs\",\"schema\":1,\"package\":{:?},\"version\":{:?}}}\n",
            package.name, package.version
        ),
    )
    .map_err(|error| io_error(output, error))?;
    written += 2;
    Ok(written)
}
