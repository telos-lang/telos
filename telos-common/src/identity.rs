//! Compiler-owned package identities shared across toolchain layers.

/// Stable manifest identity for a compiler-owned builtin package.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuiltinPackageDescriptor {
    pub name: &'static str,
    pub namespace: &'static str,
    pub version: &'static str,
}

impl BuiltinPackageDescriptor {
    /// Returns whether the supplied manifest or serialized identity matches
    /// this exact builtin package identity.
    pub fn matches(&self, name: &str, namespace: &str, version: &str) -> bool {
        self.name == name && self.namespace == namespace && self.version == version
    }

    /// Returns whether the supplied serialized builtin identity matches this
    /// descriptor's namespace and version.
    pub fn matches_identity(&self, namespace: &str, version: &str) -> bool {
        self.namespace == namespace && self.version == version
    }
}

/// Canonical identity of the builtin Universe package.
pub const BUILTIN_UNIVERSE: BuiltinPackageDescriptor = BuiltinPackageDescriptor {
    name: "universe",
    namespace: "universe",
    version: "0.1.0",
};
