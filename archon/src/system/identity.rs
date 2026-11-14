//! Opaque host-issued static and session-scoped runtime identity registries.
//!
//! No raw compiler/VM handle (`ObjRef`, `ClassId`, `NodeId`, filesystem path)
//! is serialized onto the HTTP wire. Each domain exposes a typed key and bimap.

use std::collections::HashMap;
use std::hash::Hash;
use telos_core::heap::ObjRef;
use telos_modules::{ModuleId, ProjectIdentity};
use telos_semantic::identity::{CallableId, DeclarationId};

/// Generates a cryptographically random 128-bit hex token.
pub fn generate_random_token(prefix: &str) -> String {
    let mut bytes = [0u8; 16];
    let _ = getrandom::getrandom(&mut bytes);
    let mut out = String::with_capacity(prefix.len() + 33);
    out.push_str(prefix);
    out.push('-');
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Validates a single-segment opaque session identifier (defense in depth).
pub fn is_valid_session_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value != "."
        && value != ".."
        && !value
            .chars()
            .any(|c| c == '/' || c == '\\' || c.is_control())
}

/// Validates an RFC 4122 hyphenated UUID string without needing an extra crate.
pub fn is_valid_uuid(value: &str) -> bool {
    if value.len() != 36 {
        return false;
    }
    for (idx, b) in value.bytes().enumerate() {
        let expect_hyphen = matches!(idx, 8 | 13 | 18 | 23);
        if expect_hyphen {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// Canonical bidirectional map between opaque wire keys and internal identities.
#[derive(Debug, Clone)]
pub struct IdentityBimap<T: Eq + Hash + Clone> {
    to_key: HashMap<T, String>,
    to_value: HashMap<String, T>,
    prefix: &'static str,
    nonce: u64,
}

impl<T: Eq + Hash + Clone> IdentityBimap<T> {
    pub fn new(prefix: &'static str) -> Self {
        let mut seed = [0u8; 8];
        let _ = getrandom::getrandom(&mut seed);
        Self {
            to_key: HashMap::new(),
            to_value: HashMap::new(),
            prefix,
            nonce: u64::from_le_bytes(seed),
        }
    }

    pub fn get_or_insert(&mut self, value: T) -> String {
        if let Some(existing) = self.to_key.get(&value) {
            return existing.clone();
        }
        let seq = self.to_key.len() + 1;
        let tag = blake3::hash(format!("{}:{}:{seq}", self.prefix, self.nonce).as_bytes());
        let short = &tag.to_hex()[..16];
        let key = format!("{}_{short}_{seq}", self.prefix);
        self.to_key.insert(value.clone(), key.clone());
        self.to_value.insert(key.clone(), value);
        key
    }

    pub fn lookup_key(&self, value: &T) -> Option<&str> {
        self.to_key.get(value).map(String::as_str)
    }

    pub fn resolve(&self, key: &str) -> Option<&T> {
        self.to_value.get(key)
    }
}

/// Internal semantic member identity anchored cleanly inside its owning declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StaticMemberTarget {
    pub owner: DeclarationId,
    pub stable_member_id: String,
    pub package: ProjectIdentity,
    pub module: ModuleId,
}

/// Internal artifact product identifier owned by a package.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArtifactProductTarget {
    pub package: ProjectIdentity,
    pub kind: String,
}

/// Session-wide static identity bimap namespace anchored to one `SnapshotVersion`.
pub struct StaticIdentityRegistry {
    pub packages: IdentityBimap<ProjectIdentity>,
    pub modules: IdentityBimap<ModuleId>,
    pub declarations: IdentityBimap<DeclarationId>,
    pub callables: IdentityBimap<CallableId>,
    pub constants: IdentityBimap<(ModuleId, String)>,
    pub members: IdentityBimap<StaticMemberTarget>,
    pub artifact_products: IdentityBimap<ArtifactProductTarget>,
}

impl StaticIdentityRegistry {
    pub fn new() -> Self {
        Self {
            packages: IdentityBimap::new("pkg"),
            modules: IdentityBimap::new("mod"),
            declarations: IdentityBimap::new("decl"),
            callables: IdentityBimap::new("fn"),
            constants: IdentityBimap::new("const"),
            members: IdentityBimap::new("mem"),
            artifact_products: IdentityBimap::new("prod"),
        }
    }
}

impl Default for StaticIdentityRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Per-session live/tombstoned mapping between opaque `RuntimeIdentityKey`s and `ObjRef`s.
pub struct RuntimeIdentityTable {
    epoch: u64,
    next_seq: u64,
    obj_to_key: HashMap<ObjRef, String>,
    key_to_obj: HashMap<String, Option<ObjRef>>,
}

impl RuntimeIdentityTable {
    pub fn new() -> Self {
        let mut seed = [0u8; 8];
        let _ = getrandom::getrandom(&mut seed);
        Self {
            epoch: u64::from_le_bytes(seed),
            next_seq: 0,
            obj_to_key: HashMap::new(),
            key_to_obj: HashMap::new(),
        }
    }

    pub fn key_for_obj(&mut self, obj: ObjRef) -> String {
        if let Some(existing) = self.obj_to_key.get(&obj) {
            return existing.clone();
        }
        self.next_seq += 1;
        let key = format!("rt_{:08x}_{}", self.epoch & 0xffff_ffff, self.next_seq);
        self.obj_to_key.insert(obj, key.clone());
        self.key_to_obj.insert(key.clone(), Some(obj));
        key
    }

    /// Retires keys whose underlying heap object was collected by GC (keeping tombstone).
    pub fn prune_collected(&mut self, is_alive: impl Fn(ObjRef) -> bool) {
        let mut dead = Vec::new();
        for (&obj, key) in &self.obj_to_key {
            if !is_alive(obj) {
                dead.push((obj, key.clone()));
            }
        }
        for (obj, key) in dead {
            self.obj_to_key.remove(&obj);
            if let Some(slot) = self.key_to_obj.get_mut(&key) {
                *slot = None;
            }
        }
    }

    pub fn clear(&mut self) {
        self.obj_to_key.clear();
        for slot in self.key_to_obj.values_mut() {
            *slot = None;
        }
    }
}

impl Default for RuntimeIdentityTable {
    fn default() -> Self {
        Self::new()
    }
}
