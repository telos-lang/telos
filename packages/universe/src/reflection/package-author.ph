//! Structured package authorship metadata.
//!
//! [`PackageAuthor`] represents individual authors or contributors declared
//! in a package manifest.

from .uri import Uri

/// Author metadata declared in a package manifest.
native class PackageAuthor is Object {
  /// Author name.
  native name -> String

  /// Author contact email address, if provided.
  native email -> Option<String>

  /// Author homepage or profile URI, if provided.
  native url -> Option<Uri>
}

export PackageAuthor
