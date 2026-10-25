//! Exposed child modules table for a package.
//!
//! [`ChildModuleTable`] manages the collection of submodules directly
//! contained within or exposed by a [`universe.reflection.package_object.Package`].

from .module import Module

/// Table of child submodules contained in a package.
native class ChildModuleTable is Object {
  /// Stream of child submodule names.
  native names -> (*: Symbol)

  /// Number of child modules registered in this table.
  native size -> Int

  /// Checks whether a child module named `name` exists.
  ///
  /// @param name — The submodule name to check.
  native contains(_ name: Symbol) -> Bool

  /// Retrieves the child module named `name`, if present.
  ///
  /// @param name — The submodule name to retrieve.
  native get(_ name: Symbol) -> Option<Module>
}

export ChildModuleTable
