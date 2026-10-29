//! Shared filename rules for Telos source discovery.

/// The only source extension recognized by the Telos toolchain.
pub const SOURCE_EXTENSION: &str = "telos";
/// The complete suffix used by ordinary Telos source files.
pub const SOURCE_SUFFIX: &str = ".telos";
/// The source file representing the namespace of its containing directory.
pub const PACKAGE_ROOT_FILE: &str = ".telos";
/// The conventional executable entry source at a package source root.
pub const MAIN_SOURCE_FILE: &str = "main.telos";
/// The project-local directory reserved for generated state.
pub const PROJECT_STATE_DIRECTORY: &str = ".telos";

/// Classification of a filename under the Telos source-layout rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceFileName<'a> {
    /// The zero-component source for the containing directory.
    PackageRoot,
    /// The conventional executable entry filename.
    Main,
    /// An ordinary source filename and its physical stem.
    Module(&'a str),
    /// A retired or forbidden package-root spelling.
    ForbiddenPackageRoot(&'a str),
    /// A filename that does not name Telos source.
    NotSource,
}

/// Classifies one UTF-8 filename without interpreting its filesystem type.
///
/// Callers must distinguish the .telos source file from a .telos state
/// directory by checking the entry type and source-root context.
pub fn classify_source_file_name(name: &str) -> SourceFileName<'_> {
    if name == PACKAGE_ROOT_FILE {
        return SourceFileName::PackageRoot;
    }
    if name == "package.telos" || name == ".package.telos" {
        return SourceFileName::ForbiddenPackageRoot(name);
    }
    if name == MAIN_SOURCE_FILE {
        return SourceFileName::Main;
    }
    match name.strip_suffix(SOURCE_SUFFIX) {
        Some(stem) => SourceFileName::Module(stem),
        None => SourceFileName::NotSource,
    }
}

/// Returns whether a UTF-8 filename is a Telos source file under the active layout.
pub fn is_telos_source_file_name(name: &str) -> bool {
    matches!(
        classify_source_file_name(name),
        SourceFileName::PackageRoot | SourceFileName::Main | SourceFileName::Module(_)
    )
}
