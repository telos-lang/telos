//! Validated development project manifest representation.
//!
//! [`ProjectManifest`] contains project configuration, metadata, source URIs,
//! and declared dependencies.

from .package_author import PackageAuthor
from .package_requirement import PackageRequirement
from .uri import Uri

/// Validated project manifest descriptor.
native class ProjectManifest is Object {
  /// Project name.
  native name -> String

  /// Namespace symbol.
  native namespace -> Symbol

  /// Semantic version string.
  native version -> Option<String>

  /// Authors declared in this project manifest.
  native authors -> (*: PackageAuthor)

  /// Human-readable project description.
  native description -> Option<String>

  /// Project license identifier.
  native license -> Option<String>

  /// Project homepage URI.
  native homepage -> Option<Uri>

  /// Project source repository URI.
  native repository -> Option<Uri>

  /// Root source URI for this project.
  native source -> Uri

  /// Main entry module path.
  native entry -> Option<String>

  /// Default entry module path.
  native defaultEntry -> Option<String>

  /// Declared package requirements.
  native dependencyDeclarations -> (*: PackageRequirement)

  /// Effective package requirements.
  native dependencies -> (*: PackageRequirement)

  /// String representation of this project manifest.
  native toString -> String
}

export ProjectManifest
