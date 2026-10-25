//! Cryptographic primitives and secure host services.
//!
//! Exposes security-sensitive operations such as OS-backed entropy
//! ([`SecureRandom`]) and standard hash algorithms ([`SHA1`]).
//! Does not expose deterministic pseudorandom generators.

expose .random
expose .sha1

from .random import SecureRandom, EntropyError
from .sha1 import SHA1

export SecureRandom, EntropyError, SHA1
