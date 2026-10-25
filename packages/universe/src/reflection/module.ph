//! Module reflection and execution boundary object.
//!
//! [`Module`] represents an individual compiled module, providing reflective access
//! to its namespace, parent package, export table, dependencies, and metadata.

from .message import Message
from .package_info import PackageInfo
from .uri import Uri
from .module_identity import ModuleIdentity
from .module_dependency import ModuleDependency
from .export_table import ExportTable
from .package_object import Package

/// Reflected runtime module object.
native primitive class Module is Object {
  /// Allocates a new empty module instance.
  @class
  native new() -> Module

  /// Fallback handler for unhandled message sends on this module.
  ///
  /// @param message — The unhandled invocation message.
  native doesNotUnderstand(_ message: Message) -> Dynamic

  /// The unqualified logical name of this module.
  native name -> Symbol

  /// The root namespace symbol owning this module.
  native namespace -> Symbol

  /// The immediate parent [`Package`] enclosing this module, if any.
  native package -> Option<Package>

  /// The root [`Package`] of the package hierarchy enclosing this module.
  native rootPackage -> Option<Package>

  /// Package metadata for the enclosing package artifact.
  native packageInfo -> Option<PackageInfo>

  /// The public export table exposed by this module.
  native exports -> ExportTable

  /// The compile-time metadata dictionary attached to this module.
  native metadata -> Map

  /// Stream of runtime module dependencies declared by this module.
  native dependencies -> (*: ModuleDependency)

  /// The canonical URI identifying this module in the module graph.
  native uri -> Uri

  /// The logical module identity object for this module.
  native identity -> ModuleIdentity

  /// Internal access to the export table.
  native __exports__ -> ExportTable

  /// Looks up an export by symbol name.
  ///
  /// @param name — The export symbol to look up.
  native __export__(_ name: Symbol) -> Option<Dynamic>

  /// Determines whether this module understands the specified selector.
  ///
  /// @param selector — The selector to inspect.
  native __understands__(_ selector: Selector) -> Bool

  /// Internal access to module metadata.
  native __metadata__ -> Map

  /// Internal stream of module dependencies.
  native __dependencies__ -> (*: ModuleDependency)

  /// Internal canonical URI.
  native __uri__ -> Uri

  /// Internal module symbol name.
  native __name__ -> Symbol

  /// Internal module identity.
  native __id__ -> ModuleIdentity

  /// Filesystem or logical source path for this module.
  native __path__ -> String

  /// Human-readable representation of this module.
  native toString -> String
}

export Module
