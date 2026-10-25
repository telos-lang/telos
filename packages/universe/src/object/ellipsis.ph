//! Ellipsis singleton value and type.
//!
//! Provides [`Ellipsis`] and its canonical singleton instance [`ellipsis`],
//! commonly used in pattern matching, omitted arguments, or slice boundaries.

/// Singleton sentinel representing an ellipsis (`...`).
@sealed
class Ellipsis {
  @class mut _instance

  /// Returns the canonical singleton instance of [`Ellipsis`].
  @class
  instance {
    if (_instance == None) {
      _instance = Ellipsis.create()
    }
    _instance
  }

  @constructor
  private create() { self }

  /// Disallows secondary instantiation of [`Ellipsis`].
  ///
  /// @raises Error — Always raised to enforce singleton uniqueness.
  @class
  new() { Error.new("There can be only one Ellipsis instance").raise() }

  /// Callable invocation returning the canonical singleton instance.
  @class
  call() { Ellipsis.instance }

  /// Exact identity comparison with `other`.
  ///
  /// @param other — The value to compare against.
  ==(_ other) { self === other }

  /// Returns the constant hash code for [`Ellipsis`].
  hash { #ellipsis.hash }

  /// Returns `"..."`.
  toString { "..." }

  /// Returns `"..."`.
  toRepr { "..." }
}

/// The canonical singleton instance of [`Ellipsis`].
let ellipsis = Ellipsis.instance

export Ellipsis, ellipsis
