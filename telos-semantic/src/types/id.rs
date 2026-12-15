//! Compact identities for type forms, kinds, auxiliary arenas and variables.
//!
//! Raw coordinates are meaningful only in the establishing store or local
//! analysis arena. Numeric equality across independent stores does not prove
//! denotational equivalence. Reserved kind coordinates are an explicit
//! representation convention, not a blanket portability guarantee.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.

/// Store/snapshot-local canonical identifier for a type-level form.
///
/// A `TypeId` may identify a proper type (`kind == Type`) or an unsaturated
/// type constructor/higher-kinded form. The associated `KindId` determines
/// which. The integer is meaningful only with the `TypeStore` that allocated it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeId(pub u32);

impl TypeId {
    /// Sentinel, not an interned type coordinate or validated handle.
    pub const DUMMY: Self = Self(u32::MAX);

    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Store/snapshot-local compact handle for an interned [`crate::identity::VariantId`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VariantTypeId(pub u32);

impl VariantTypeId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Identity of a type-store namespace, not a revision or immutable store state.
/// A raw coordinate does not allocate uniqueness; baseline forks allocate a
/// fresh identity even when inherited arena indices are preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeStoreId(pub u64);

impl TypeStoreId {
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Type coordinate with an established kind-`Type` invariant.
///
/// [`crate::types::store::TypeStore::proper_type`] checks the kind of an
/// existing coordinate. Direct construction is public and assumes that the
/// caller has already established the invariant in the relevant store.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProperTypeId(pub TypeId);

impl ProperTypeId {
    #[inline]
    pub const fn raw(self) -> TypeId {
        self.0
    }

    #[inline]
    pub const fn type_id(self) -> TypeId {
        self.0
    }

    #[inline]
    pub fn index(self) -> usize {
        self.0.index()
    }
}

impl From<ProperTypeId> for TypeId {
    #[inline]
    fn from(proper: ProperTypeId) -> Self {
        proper.0
    }
}

/// Store/snapshot-local interned kind identifier.
///
/// The integer is meaningful only with the `TypeStore` that allocated it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct KindId(pub u32);

impl KindId {
    /// `Kind::Type`: proper types.
    pub const TYPE: Self = Self(0);
    /// `Kind::Row(field)` where field is `Type`: Record field rows whose values are proper types.
    pub const ROW_OF_TYPE: Self = Self(1);
    /// `Kind::PackRepr { lane: Positional, element: Type }`.
    pub const POSITIONAL_TYPE_PACK: Self = Self(2);
    /// `Kind::PackRepr { lane: Labeled, element: Type }`.
    pub const LABELED_TYPE_PACK: Self = Self(3);
    /// `Kind::PackRepr { lane: Complete, element: Type }`.
    pub const COMPLETE_TYPE_PACK: Self = Self(4);
    /// `Kind::SelectorRow`: structural protocol selector rows.
    pub const SELECTOR_ROW: Self = Self(5);

    /// Legacy alias for [`Self::ROW_OF_TYPE`].
    pub const RECORD_ROW: Self = Self::ROW_OF_TYPE;
    /// Legacy alias for [`Self::POSITIONAL_TYPE_PACK`].
    pub const TYPE_PACK: Self = Self::POSITIONAL_TYPE_PACK;

    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Store/snapshot-local interned record row identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RecordRowId(pub u32);

impl RecordRowId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Store/snapshot-local interned structural surface row identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SurfaceRowId(pub u32);

impl SurfaceRowId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Store-local identity of an interned generic binder representation.
///
/// A logical owner/index coordinate can select different IDs as binder meaning
/// changes, or reselect a historical meaning. Source-only movement need not
/// change the identity. See [`crate::types::store::TypeStore::intern_type_parameter`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeParameterId(pub u32);

impl TypeParameterId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Store/snapshot-local identifier for an alpha-normalized type lambda.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeLambdaId(pub u32);

impl TypeLambdaId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Scoped type identifier within a type lambda body arena.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ScopedTypeId(pub u32);

impl ScopedTypeId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Scope coordinate in the owning rigid environment for existential variables.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RigidScopeId(pub u32);

impl RigidScopeId {
    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }

    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Coordinate of a fixed-but-unknown existential type in its rigid environment.
/// Its scope is established by the environment's records.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RigidTypeVariableId(pub u32);

impl RigidTypeVariableId {
    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }

    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Variable coordinate in an inference context, distinct from canonical
/// [`TypeId`] and from fixed-but-unknown rigid variables.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InferVarId(pub u32);

impl InferVarId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Store/snapshot-local identity for a nominal static algebraic domain.
///
/// Each top-level `type data` declaration registers one `StaticDomainId` in the
/// `TypeStore`. The identifier is valid only within the store that allocated it;
/// stable cross-store identity uses declaration references, not this raw integer.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticDomainId(pub u32);

impl StaticDomainId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// Store/snapshot-local identity for one static constructor or case within a
/// nominal static domain.
///
/// Each product-shaped `type data` has one primary constructor; each case in a
/// sum-shaped `type data` has its own constructor identity. The integer is valid
/// only within the store that allocated it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AlgebraicStaticConstructorId(pub u32);

impl AlgebraicStaticConstructorId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}
