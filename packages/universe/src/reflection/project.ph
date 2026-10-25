//! Project reflection and build boundary object.
//!
//! [`Project`] represents an active development workspace or compilation project,
//! containing manifest details, dependencies, and root packages.

from .project_manifest import ProjectManifest
from .package_object import Package
from .module_identity import ModuleIdentity
from .project_identity import ProjectIdentity
from .resolved_project_dependency import ResolvedProjectDependency

/// Active development project representation.
native class Project is Object {
  /// Project name.
  native name -> String

  /// Namespace symbol for the project.
  native namespace -> Symbol

  /// Validated project manifest.
  native manifest -> ProjectManifest

  /// Root package of the project.
  native rootPackage -> Package

  /// Stream of resolved project dependencies.
  native dependencies -> (*: ResolvedProjectDependency)

  /// Entry module identity configured for development.
  native developmentEntry -> Option<ModuleIdentity>

  /// Opaque project identity.
  native identity -> ProjectIdentity

  /// String representation of this project.
  native toString -> String
}
