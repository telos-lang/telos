//! Unsupported operation sentinel error.
//!
//! [`Unsupported`] indicates an operation that is intentionally unsupported
//! by the receiver's type or configuration.

/// Sentinel error indicating an operation is unsupported by the receiver.
@sealed
class Unsupported is Error {
  @class mut _instance

  /// Returns the canonical singleton instance of [`Unsupported`].
  @class
  instance {
    if (_instance == None) {
      _instance = Unsupported.create()
    }

    _instance
  }

  @constructor
  private create() {
    super.new()
    super.initialize(
      with: "unsupported",
      of: #unsupported,
      from: None,
      displaced: None
    )
  }

  /// Enforces singleton uniqueness.
  ///
  /// @raises Error — Always raised to disallow secondary instantiation.
  @class new() {
    Error.new("There can be only one Unsupported instance").raise()
  }

  /// Callable invocation returning the canonical singleton instance.
  @class call() {
    Unsupported.instance
  }
}

/// Canonical singleton instance of [`Unsupported`].
let unsupported = Unsupported.instance

export unsupported
