//! Compiler-owned identities for reserved bottom-producing source calls.
//!
//! These identities are independent of callable declarations and must only be
//! applied to unqualified calls. A receiver send remains ordinary dispatch.

/// The complete set of reserved bottom intrinsic names.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BottomIntrinsic {
    Unimplemented,
    Unsupported,
    Unreachable,
}

impl BottomIntrinsic {
    /// Resolve the exact source spelling, without performing binding lookup.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "unimplemented" => Some(Self::Unimplemented),
            "unsupported" => Some(Self::Unsupported),
            "unreachable" => Some(Self::Unreachable),
            _ => None,
        }
    }

    /// Return the reserved spelling of this intrinsic.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unimplemented => "unimplemented",
            Self::Unsupported => "unsupported",
            Self::Unreachable => "unreachable",
        }
    }

    /// All bottom intrinsic calls require zero explicit arguments.
    pub const fn accepts_arity(self, arity: usize) -> bool {
        arity == 0
    }

    /// Whether this intrinsic requires an enclosing lexical member context
    /// from which its structured error fields (`holder`/`receiver` and `selector`)
    /// can be derived.
    pub const fn requires_member_context(self) -> bool {
        match self {
            Self::Unimplemented | Self::Unsupported => true,
            Self::Unreachable => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BottomIntrinsic;

    #[test]
    fn registry_contains_only_exact_reserved_spellings() {
        for intrinsic in [BottomIntrinsic::Unimplemented, BottomIntrinsic::Unsupported, BottomIntrinsic::Unreachable] {
            assert_eq!(BottomIntrinsic::from_name(intrinsic.name()), Some(intrinsic));
            assert!(intrinsic.accepts_arity(0));
            assert!(!intrinsic.accepts_arity(1));
        }
        for spelling in ["Unsupported", "unsupported_", "receiver.unsupported", ""] {
            assert_eq!(BottomIntrinsic::from_name(spelling), None);
        }
    }
}
