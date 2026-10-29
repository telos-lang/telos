//! Argument, key, index, and slice validation errors.
//!
//! Provides specialized error types raised when function arguments, collection keys,
//! sequence indices, or range slices violate operational bounds.

/// Raised when an invalid argument value is passed to a callable.
class ArgumentError is Error {}

/// Raised by strict Map subscript lookup when no equal key is present.
class KeyError is Error {}

/// Raised when a sequence index is out of bounds.
class IndexError is Error {}

/// Raised when a Range cannot describe a sequence slice or replacement.
class SliceError is Error {}

/// Raised while building an association Map literal when a duplicate key is encountered.
class DuplicateKeyError is Error {
  mut _key
  /// Creates a duplicate key error for `key`.
  ///
  /// @param key — The duplicated key.
  @constructor
  new(_ key) {
    super.new("Duplicate key: " + key.toString)
    _key = key
  }
  /// Returns the duplicate key that caused this error.
  key { _key }
}

/// Raised when associating a pair in a Bijection conflicts with an existing mapping.
class BijectionConflictError is Error {}

/// Raised when an interval is invalid, empty where non-empty required, or unordered.
class InvalidIntervalError is ArgumentError {}

/// Raised when an interval overlaps an existing range during strict RangeMap insertion.
class RangeOverlapError is ArgumentError {}

export ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError
