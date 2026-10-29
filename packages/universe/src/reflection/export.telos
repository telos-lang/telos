//! Individual reflected module export descriptor.
//!
//! [`Export`] provides metadata regarding an exported symbol, including its
//! owning module, classification ([`ExportKind`]), and runtime value.

from .export_kind import ExportKind
from .module import Module

/// Individual reflected module export descriptor.
native class Export is Object {
  /// The symbol name of this exported binding.
  native name -> Symbol

  /// The export classification ([`ExportKind`]).
  native kind -> ExportKind

  /// The module defining or exposing this export.
  native module -> Module

  /// The resolved runtime value associated with this export.
  native value -> Dynamic

  /// Indicates whether this export represents an exposed submodule.
  native isModule -> Bool

  /// Indicates whether this export represents a regular value or type binding.
  native isBinding -> Bool
}

export Export
