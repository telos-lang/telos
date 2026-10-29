//! Durable package artifact metadata.
//!
//! [`PackageInfo`] provides declarative manifest metadata for a package,
//! including author, license, version, repository, and dependency requirements.

from .package_author import PackageAuthor
from .package_identity import PackageIdentity
from .package_requirement import PackageRequirement
from .uri import Uri

/// Reflected package manifest metadata.
native class PackageInfo is Object {
  /// The package name.
  native name -> String

  /// Root namespace symbol for this package.
  native namespace -> Symbol

  /// Semantic version string, if specified.
  native version -> Option<String>

  /// Stream of author descriptors for this package.
  native authors -> (*: PackageAuthor)

  /// Human-readable description of this package.
  native description -> Option<String>

  /// Software license identifier (e.g. SPDX identifier).
  native license -> Option<String>

  /// Homepage URI for this package.
  native homepage -> Option<Uri>

  /// Source code repository URI.
  native repository -> Option<Uri>

  /// Stream of dependency requirements.
  native requirements -> (*: PackageRequirement)

  /// Default entry module path, if configured.
  native defaultEntry -> Option<String>

  /// Opaque durable package identity.
  native identity -> PackageIdentity

  /// Formats this package metadata as a string.
  native toString -> String
}

export PackageInfo
