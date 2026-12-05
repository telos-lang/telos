//! Public export surface reflection table.
//!
//! [`ExportTable`] encapsulates the complete set of public exports
//! declared by a module or package.

from .export import Export

/// Public export surface reflection table for a module.
native class ExportTable is Object {
  /// Returns a stream of exported symbol names.
  native names -> (*: Symbol)

  /// Returns a stream of exported symbol keys.
  native keys -> (*: Symbol)

  /// Returns the number of distinct exports in this table.
  native size -> Int

  /// Determines whether this export table contains an export named `name`.
  ///
  /// @param name — The export symbol to check.
  /// @returns `true` if an export with `name` exists; otherwise `false`.
  native contains(_ name: Symbol) -> Bool

  /// Returns the full export descriptor for `name`, if present.
  ///
  /// @param name — The export symbol to look up.
  /// @returns An [`Option`] containing the [`Export`] descriptor, or `None`.
  native descriptor(_ name: Symbol) -> Option<Export>

  /// Returns the exported value for `name`, if present.
  ///
  /// @param name — The export symbol to look up.
  /// @returns An [`Option`] containing the exported value, or `None`.
  native get(_ name: Symbol) -> Option<Dynamic>
}

export ExportTable
