//! Package reflection and namespace object.
//!
//! [`Package`] specializes [`universe.reflection.module.Module`] to represent a container
//! module that encapsulates child modules, package metadata, and namespace boundaries.

from .module import Module
from .package_info import PackageInfo
from .child_module_table import ChildModuleTable

/// Reflected package namespace object.
native primitive class Package is Module {
  /// Self-reference as a package.
  native package -> Package

  /// Immediate enclosing parent package, or `None` if this is the root package.
  native parentPackage -> Option<Package>

  /// Root package of the owning package hierarchy.
  native rootPackage -> Package

  /// Metadata descriptor for this package.
  native packageInfo -> PackageInfo

  /// Table of child submodules exposed by this package.
  native children -> ChildModuleTable

  /// Indicates whether this package is the root package of its artifact.
  native isRoot -> Bool

  /// Internal access to the parent package.
  native __parent__ -> Option<Package>

  /// Internal access to the child module table.
  native __children__ -> ChildModuleTable

  /// Semantic version string of this package.
  native __version__ -> String

  /// Namespace symbol owning this package.
  native __namespace__ -> Symbol

  /// Human-readable string representation of this package.
  native toString -> String
}

export Package
