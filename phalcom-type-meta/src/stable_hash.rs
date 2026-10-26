//! A pinned, platform-independent [`Hasher`] for durable fingerprints.
//!
//! Query fingerprints are serialized into `.telosc` artifacts and compared
//! across processes, machines and toolchain upgrades. The standard library's
//! `DefaultHasher` documents its algorithm as unspecified ("should not be
//! relied upon over releases"), writes integers in native byte order, and
//! hashes `usize` at the platform width. None of those are acceptable for an
//! identity that outlives the process that computed it.
//!
//! [`StableHasher`] fixes every one of those choices in this crate:
//!
//! - **Algorithm:** SipHash-1-3 with an all-zero key. This is the algorithm
//!   and key `DefaultHasher::new()` used when the artifact format was
//!   designed, so on 64-bit little-endian hosts the digests are bit-identical
//!   to the fingerprints produced before the hasher was pinned.
//! - **Integers:** always little-endian; `usize`/`isize` are widened to
//!   64 bits, so 32-bit and wasm hosts agree with 64-bit hosts.
//! - **Prefix-freedom:** `write_str` appends a `0xff` terminator and
//!   `write_length_prefix` writes a 64-bit length — the same encoding the
//!   standard library uses today, but owned here so a future change to the
//!   standard library's defaults cannot silently alter durable identity.
//!
//! Changing anything in this file changes every durable query fingerprint and
//! requires a `QUERY_FINGERPRINT_ABI` bump in `phalcom-compiler-artifact`.

use std::hash::Hasher;

/// Pinned SipHash-1-3 hasher for fingerprints that leave the process.
///
/// Use it anywhere a hash is persisted, shipped in an artifact, or compared
/// across sessions. In-process hash tables may keep using the standard
/// library's randomized hashers.
#[derive(Clone, Debug)]
pub struct StableHasher {
    v0: u64,
    v1: u64,
    v2: u64,
    v3: u64,
    /// Bytes not yet absorbed into a full 64-bit word, packed little-endian.
    tail: u64,
    /// Number of valid bytes in `tail` (0..8).
    ntail: usize,
    /// Total number of message bytes written.
    length: usize,
}

impl Default for StableHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl StableHasher {
    /// Creates a hasher with the pinned all-zero SipHash key.
    pub const fn new() -> Self {
        // SipHash initialization constants XORed with key k0 = k1 = 0.
        Self {
            v0: 0x736f_6d65_7073_6575,
            v1: 0x646f_7261_6e64_6f6d,
            v2: 0x6c79_6765_6e65_7261,
            v3: 0x7465_6462_7974_6573,
            tail: 0,
            ntail: 0,
            length: 0,
        }
    }

    #[inline]
    fn sip_round(&mut self) {
        self.v0 = self.v0.wrapping_add(self.v1);
        self.v1 = self.v1.rotate_left(13);
        self.v1 ^= self.v0;
        self.v0 = self.v0.rotate_left(32);
        self.v2 = self.v2.wrapping_add(self.v3);
        self.v3 = self.v3.rotate_left(16);
        self.v3 ^= self.v2;
        self.v0 = self.v0.wrapping_add(self.v3);
        self.v3 = self.v3.rotate_left(21);
        self.v3 ^= self.v0;
        self.v2 = self.v2.wrapping_add(self.v1);
        self.v1 = self.v1.rotate_left(17);
        self.v1 ^= self.v2;
        self.v2 = self.v2.rotate_left(32);
    }

    /// Absorbs one full message word (one compression round: SipHash-1-x).
    #[inline]
    fn compress(&mut self, word: u64) {
        self.v3 ^= word;
        self.sip_round();
        self.v0 ^= word;
    }

    /// Produces a deterministic 128-bit hash from the current hasher state.
    pub fn finish128(&self) -> [u8; 16] {
        let mut state = self.clone();
        let last = ((self.length as u64 & 0xff) << 56) | self.tail;
        state.compress(last);
        state.v2 ^= 0xee;
        for _ in 0..3 {
            state.sip_round();
        }
        let b0 = state.v0 ^ state.v1 ^ state.v2 ^ state.v3;
        state.v1 ^= 0xdd;
        for _ in 0..3 {
            state.sip_round();
        }
        let b1 = state.v0 ^ state.v1 ^ state.v2 ^ state.v3;
        let mut bytes = [0u8; 16];
        bytes[0..8].copy_from_slice(&b0.to_be_bytes());
        bytes[8..16].copy_from_slice(&b1.to_be_bytes());
        bytes
    }
}

impl Hasher for StableHasher {
    fn write(&mut self, mut bytes: &[u8]) {
        self.length = self.length.wrapping_add(bytes.len());
        if self.ntail != 0 {
            let fill = (8 - self.ntail).min(bytes.len());
            for (offset, &byte) in bytes[..fill].iter().enumerate() {
                self.tail |= u64::from(byte) << (8 * (self.ntail + offset));
            }
            self.ntail += fill;
            bytes = &bytes[fill..];
            if self.ntail < 8 {
                return;
            }
            let word = self.tail;
            self.compress(word);
            self.tail = 0;
            self.ntail = 0;
        }
        let mut words = bytes.chunks_exact(8);
        for chunk in &mut words {
            self.compress(u64::from_le_bytes(chunk.try_into().expect("chunk of eight bytes")));
        }
        for (offset, &byte) in words.remainder().iter().enumerate() {
            self.tail |= u64::from(byte) << (8 * offset);
        }
        self.ntail = words.remainder().len();
    }

    fn finish(&self) -> u64 {
        let mut state = self.clone();
        let last = ((self.length as u64 & 0xff) << 56) | self.tail;
        state.compress(last);
        state.v2 ^= 0xff;
        for _ in 0..3 {
            state.sip_round();
        }
        state.v0 ^ state.v1 ^ state.v2 ^ state.v3
    }

    #[inline]
    fn write_u8(&mut self, value: u8) {
        self.write(&[value]);
    }

    #[inline]
    fn write_u16(&mut self, value: u16) {
        self.write(&value.to_le_bytes());
    }

    #[inline]
    fn write_u32(&mut self, value: u32) {
        self.write(&value.to_le_bytes());
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }

    #[inline]
    fn write_u128(&mut self, value: u128) {
        self.write(&value.to_le_bytes());
    }

    #[inline]
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }

    #[inline]
    fn write_i8(&mut self, value: i8) {
        self.write_u8(value as u8);
    }

    #[inline]
    fn write_i16(&mut self, value: i16) {
        self.write_u16(value as u16);
    }

    #[inline]
    fn write_i32(&mut self, value: i32) {
        self.write_u32(value as u32);
    }

    #[inline]
    fn write_i64(&mut self, value: i64) {
        self.write_u64(value as u64);
    }

    #[inline]
    fn write_i128(&mut self, value: i128) {
        self.write_u128(value as u128);
    }

    #[inline]
    fn write_isize(&mut self, value: isize) {
        self.write_i64(value as i64);
    }

    #[inline]
    fn write_length_prefix(&mut self, len: usize) {
        self.write_u64(len as u64);
    }

    #[inline]
    fn write_str(&mut self, text: &str) {
        self.write(text.as_bytes());
        self.write_u8(0xff);
    }
}

#[cfg(test)]
mod tests {
    use super::StableHasher;
    use std::hash::{Hash, Hasher};

    fn digest(value: &impl Hash) -> u64 {
        let mut hasher = StableHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    fn raw(bytes: &[u8]) -> u64 {
        let mut hasher = StableHasher::new();
        hasher.write(bytes);
        hasher.finish()
    }

    /// Golden digests pin the algorithm itself. If any of these change, every
    /// durable fingerprint changed: bump `QUERY_FINGERPRINT_ABI`.
    #[test]
    fn golden_digests_are_pinned() {
        assert_eq!(raw(b""), GOLDEN_EMPTY);
        assert_eq!(raw(b"phalcom"), GOLDEN_PHALCOM);
        assert_eq!(raw(b"0123456789abcdef-telos"), GOLDEN_MULTI_WORD);
        assert_eq!(digest(&("parse", 7u32, vec![1usize, 2, 3])), GOLDEN_COMPOSITE);
    }

    const GOLDEN_EMPTY: u64 = 15130871412783076140;
    const GOLDEN_PHALCOM: u64 = 1213326416428110680;
    const GOLDEN_MULTI_WORD: u64 = 13591174247533321948;
    const GOLDEN_COMPOSITE: u64 = 1636328561599604119;

    #[test]
    fn chunking_does_not_change_the_digest() {
        let message = b"0123456789abcdef-telos-stable-hasher";
        let whole = raw(message);
        for split in 0..message.len() {
            let mut hasher = StableHasher::new();
            hasher.write(&message[..split]);
            hasher.write(&message[split..]);
            assert_eq!(hasher.finish(), whole, "split at {split}");
        }
    }

    #[test]
    fn usize_is_hashed_as_u64() {
        let mut wide = StableHasher::new();
        wide.write_u64(42);
        assert_eq!(digest(&42usize), wide.finish());
        assert_eq!(digest(&-3isize), digest(&-3i64));
    }

    #[test]
    fn strings_are_prefix_free() {
        assert_ne!(digest(&("ab", "c")), digest(&("a", "bc")));
        assert_ne!(digest(&vec![vec![1u8], vec![]]), digest(&vec![vec![], vec![1u8]]));
    }

    /// On the toolchain the artifact format was built with, the pinned hasher
    /// reproduces `DefaultHasher::new()` exactly on 64-bit little-endian
    /// hosts, so pinning did not perturb existing fingerprints. A future std
    /// may change `DefaultHasher`; then this test — not the golden digests —
    /// is the one to delete.
    #[test]
    #[cfg(all(target_endian = "little", target_pointer_width = "64"))]
    #[allow(clippy::disallowed_types)]
    fn matches_the_historical_default_hasher() {
        type HashSample = dyn Fn(&mut dyn Hasher);
        let samples: [&HashSample; 4] = [
            &|hasher| hasher.write(b""),
            &|hasher| hasher.write(b"phalcom"),
            &|hasher| ("parse", 7u32, vec![1usize, 2, 3]).hash(&mut HasherRef(hasher)),
            &|hasher| (u128::MAX, -9i16, 'x', true, Some("é")).hash(&mut HasherRef(hasher)),
        ];
        for (index, sample) in samples.iter().enumerate() {
            let mut pinned = StableHasher::new();
            sample(&mut pinned);
            let mut standard = std::collections::hash_map::DefaultHasher::new();
            sample(&mut standard);
            assert_eq!(pinned.finish(), standard.finish(), "sample {index}");
        }
    }

    /// Forwards every `Hasher` method so derived `Hash` impls exercise the
    /// pinned overrides through a trait object.
    struct HasherRef<'a>(&'a mut dyn Hasher);

    impl Hasher for HasherRef<'_> {
        fn finish(&self) -> u64 {
            self.0.finish()
        }
        fn write(&mut self, bytes: &[u8]) {
            self.0.write(bytes);
        }
        fn write_u8(&mut self, value: u8) {
            self.0.write_u8(value);
        }
        fn write_u16(&mut self, value: u16) {
            self.0.write_u16(value);
        }
        fn write_u32(&mut self, value: u32) {
            self.0.write_u32(value);
        }
        fn write_u64(&mut self, value: u64) {
            self.0.write_u64(value);
        }
        fn write_u128(&mut self, value: u128) {
            self.0.write_u128(value);
        }
        fn write_usize(&mut self, value: usize) {
            self.0.write_usize(value);
        }
        fn write_length_prefix(&mut self, len: usize) {
            self.0.write_length_prefix(len);
        }
        fn write_str(&mut self, text: &str) {
            self.0.write_str(text);
        }
    }
}
