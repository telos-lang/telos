//! Module runtime dependency reference.
//!
//! [`ModuleDependency`] captures an individual dependency edge between
//! modules in the loaded dependency graph.

from .module import Module

/// Reflected module dependency edge.
native class ModuleDependency is Object {
  /// The dependent target module.
  native module -> Module

  /// The compilation or loading phase requiring this dependency.
  native phase -> Symbol

  /// Human-readable explanation or import context for this dependency.
  native reason -> String
}

export ModuleDependency
