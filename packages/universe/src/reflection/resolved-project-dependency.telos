//! Resolved dependency inside an active development project.
//!
//! [`ResolvedProjectDependency`] represents a dependency requirement that has
//! been located, downloaded, and resolved into concrete package artifacts.

from .package_requirement import PackageRequirement
from .package_info import PackageInfo
from .package_object import Package
from .uri import Uri

/// Concrete resolved dependency in a project.
native class ResolvedProjectDependency is Object {
  /// Local alias bound to this dependency.
  native alias -> Symbol

  /// The declarative package requirement that resulted in this resolution.
  native requirement -> Option<PackageRequirement>

  /// Package manifest information for the resolved artifact.
  native packageInfo -> PackageInfo

  /// Root package namespace object for the resolved artifact.
  native rootPackage -> Package

  /// Physical origin URI where the package artifact was retrieved.
  native origin -> Uri
}

export ResolvedProjectDependency
