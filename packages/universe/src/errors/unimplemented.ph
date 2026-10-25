//! Unimplemented functionality sentinel error.
//!
//! [`Unimplemented`] is raised by stub methods or declarations that have not yet
//! been implemented.

/// Sentinel error indicating an operation has not been implemented.
@sealed
class Unimplemented is Error {
  /// Returns the singleton instance of [`Unimplemented`].
  @class
  call() {
    return Unimplemented.instance
  }

  /// Raises an error indicating the operation is unimplemented.
  ///
  /// @raises Error — Always raised.
  @class
  new() {
    Error.new("Not implemented").raise()
  }
}
