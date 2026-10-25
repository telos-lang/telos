//! Iteration failure and length mismatch errors.
//!
//! Provides errors raised during sequence iteration or zipping operations.

/// Raised when zipping iterables of unequal length.
class ZipLengthMismatchError is Error {}
