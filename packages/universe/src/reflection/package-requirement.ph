//! Durable package dependency requirement descriptor.
//!
//! [`PackageRequirement`] specifies a versioned dependency on another package.

/// Declarative package dependency requirement.
native class PackageRequirement is Object {
  /// Local alias used to reference the required package.
  native alias -> Symbol

  /// Qualified package name required.
  native package -> String

  /// SemVer version requirement string.
  native versionRequirement -> String

  /// Indicates whether this dependency is optional.
  native optional -> Bool
}

export PackageRequirement
