//! Fresh identity tokens and tagged identifiers.
//! Names are display labels; token identity determines logical identity.

/// A reference-identity token with an allocation key for ordering and hashing.
class IdentityToken {
  @class mut _next: Int = 0
  _id: Int

  /// Stores the fresh ordering key.
  @constructor
  private new(id uniqueId: Int) -> Self {
    _id = uniqueId
  }

  /// Allocates a fresh token or tagged identifier.
  @class
  fresh -> Self {
    _next = _next + 1
    Self.new(_next)
  }

  /// Compares logical identity rather than the display label.
  ==(_ other: Dynamic) -> Bool { self === other }

  /// Returns the allocation order used for deterministic identity ordering.
  orderKey -> Int { _id }

  /// Hashes the identity used by equality.
  hash -> Int { _id.hash }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(_id)" }
}

/// An identity token distinguished at the type level by its tag.
data Id<Tag> private(
  token: IdentityToken,
)

impl<Tag> Id<Tag> {
  /// Allocates a fresh token or tagged identifier.
  @class
  fresh -> Self {
    Id<Tag>(token: IdentityToken.fresh)
  }

  /// Compares logical identity rather than the display label.
  ==(_ other: Dynamic) -> Bool { token == other.token }

  /// Returns the allocation order used for deterministic identity ordering.
  orderKey -> Int { token.orderKey }

  /// Hashes the identity used by equality.
  hash -> Int { token.hash }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(token)" }
}

export IdentityToken, Id
