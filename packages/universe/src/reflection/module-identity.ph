//! Opaque logical module identity.
//!
//! [`ModuleIdentity`] encapsulates unique identification of a compiled
//! module within a package hierarchy or runtime system.

from .uri import Uri

/// Opaque logical identity of a module.
native class ModuleIdentity is Object {
  /// The canonical URI identifying this module.
  native uri -> Uri

  /// Formats this module identity as a string.
  native toString -> String
}

export ModuleIdentity
