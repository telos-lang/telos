//! Cryptographically secure host entropy source.
//!
//! Provides [`SecureRandom`] backed by the host operating system's CSPRNG,
//! along with [`EntropyError`] raised when the host system fails to yield entropy.

/// Failure to acquire cryptographically suitable entropy from the host operating system.
class EntropyError is Error {}

/// Host-backed cryptographically secure random number generator.
///
/// Uses operating system facilities (such as `getrandom` or `/dev/urandom`) to
/// generate cryptographically secure bytes suitable for secrets, nonces, and keys.
/// Does not implement [`Generator`] and never falls back to pseudo-random generators.
class SecureRandom {
  @class mut _instance

  @constructor
  private create() { self }

  /// Returns the shared system [`SecureRandom`] capability.
  @class
  system -> SecureRandom {
    if _instance == None { _instance = SecureRandom.create() }
    _instance
  }

  internal native primitive rawFill(_ bytes: Bytes) -> Option<String>

  /// Fills `bytes` with cryptographically secure random octets from the operating system.
  ///
  /// @param bytes — Destination [`Bytes`] buffer.
  /// @raises EntropyError — When the host operating system fails to generate random bytes.
  fill(_ bytes: Bytes) -> Unit {
    self.rawFill(bytes).match(
      some: |message| { EntropyError.new(message).raise() },
      none: || { () }
    )
    ()
  }

  /// Generates a new [`Bytes`] buffer filled with cryptographically secure random bytes.
  ///
  /// @param count — Number of bytes to generate.
  /// @returns A new [`Bytes`] buffer with random content.
  /// @raises ArgumentError — When `count` is negative.
  /// @raises EntropyError — When the host operating system fails to yield entropy.
  bytes(_ count: Int) -> Bytes {
    if count < 0 { ArgumentError.new("SecureRandom.bytes: count must be non-negative").raise() }
    let out = Bytes.new(count)
    self.fill(out)
    out
  }
}

export SecureRandom, EntropyError
