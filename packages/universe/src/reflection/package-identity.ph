//! Opaque durable package artifact identity.
//!
//! [`PackageIdentity`] uniquely identifies a package artifact across
//! publishing and distribution boundaries.

/// Opaque durable identity for a package artifact.
native class PackageIdentity is Object {
  /// Formats the package identity as a string.
  native toString -> String
}

export PackageIdentity
