//! Opaque project development environment identity.
//!
//! [`ProjectIdentity`] uniquely identifies an active development workspace
//! across builds and tooling sessions.

/// Opaque project development environment identity.
native class ProjectIdentity is Object {
  /// String representation of this project identity.
  native toString -> String
}

export ProjectIdentity
