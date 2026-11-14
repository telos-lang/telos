//! Canonical record-row domain and representation.

use super::id::{KindId, TypeId, TypeParameterId};
use crate::field_key::FieldKey;
use telos_common::selector::{Selector, SelectorPattern};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StructuralMemberPresence {
    Required,
    Optional,
}

impl StructuralMemberPresence {
    pub fn is_optional(self) -> bool {
        self == Self::Optional
    }

    pub fn is_required(self) -> bool {
        self == Self::Required
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AnonymousRecordRemainder<T = TypeId> {
    Unconstrained { key_type: T },
    Typed { key_type: T, value_type: T },
}

impl<T: Copy> AnonymousRecordRemainder<T> {
    pub fn key_type(self) -> T {
        match self {
            Self::Unconstrained { key_type } | Self::Typed { key_type, .. } => key_type,
        }
    }

    pub fn value_type(self) -> Option<T> {
        match self {
            Self::Unconstrained { .. } => None,
            Self::Typed { value_type, .. } => Some(value_type),
        }
    }
}

impl<T> AnonymousRecordRemainder<T> {
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> AnonymousRecordRemainder<U> {
        match self {
            Self::Unconstrained { key_type } => AnonymousRecordRemainder::Unconstrained { key_type: f(key_type) },
            Self::Typed { key_type, value_type } => AnonymousRecordRemainder::Typed {
                key_type: f(key_type),
                value_type: f(value_type),
            },
        }
    }

    pub fn try_map<U, E>(self, mut f: impl FnMut(T) -> Result<U, E>) -> Result<AnonymousRecordRemainder<U>, E> {
        Ok(match self {
            Self::Unconstrained { key_type } => AnonymousRecordRemainder::Unconstrained { key_type: f(key_type)? },
            Self::Typed { key_type, value_type } => AnonymousRecordRemainder::Typed {
                key_type: f(key_type)?,
                value_type: f(value_type)?,
            },
        })
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RecordRowField<T = TypeId> {
    pub key: FieldKey,
    pub ty: T,
    pub presence: StructuralMemberPresence,
}

impl<T> RecordRowField<T> {
    pub fn new(key: FieldKey, ty: T, presence: StructuralMemberPresence) -> Self {
        Self { key, ty, presence }
    }

    pub fn required(key: FieldKey, ty: T) -> Self {
        Self::new(key, ty, StructuralMemberPresence::Required)
    }

    pub fn optional(key: FieldKey, ty: T) -> Self {
        Self::new(key, ty, StructuralMemberPresence::Optional)
    }

    pub fn symbol_required(name: impl Into<std::sync::Arc<str>>, ty: T) -> Self {
        Self::required(FieldKey::symbol(name), ty)
    }

    pub fn symbol_optional(name: impl Into<std::sync::Arc<str>>, ty: T) -> Self {
        Self::optional(FieldKey::symbol(name), ty)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RecordRowTail {
    Closed,
    Anonymous(AnonymousRecordRemainder),
    Parameter(TypeParameterId), // must have kind RecordRow
    Projection(TypeId),         // must have kind RecordRow
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RecordRowData {
    pub fields: Box<[RecordRowField]>, // sorted by canonical_cmp, unique
    pub tail: RecordRowTail,
}

impl RecordRowData {
    /// Creates a canonical closed row from unsorted fields.
    /// Sorts fields by canonical FieldKey order and checks for duplicates.
    pub fn new_closed(mut fields: Vec<RecordRowField>) -> Result<Self, DuplicateFieldError> {
        fields.sort_by(|a, b| a.key.canonical_cmp(&b.key));
        for i in 1..fields.len() {
            if fields[i - 1].key == fields[i].key {
                return Err(DuplicateFieldError(fields[i].key.clone()));
            }
        }
        Ok(Self {
            fields: fields.into_boxed_slice(),
            tail: RecordRowTail::Closed,
        })
    }

    /// Creates a canonical row with a tail.
    pub fn new_with_tail(mut fields: Vec<RecordRowField>, tail: RecordRowTail) -> Result<Self, DuplicateFieldError> {
        fields.sort_by(|a, b| a.key.canonical_cmp(&b.key));
        for i in 1..fields.len() {
            if fields[i - 1].key == fields[i].key {
                return Err(DuplicateFieldError(fields[i].key.clone()));
            }
        }
        Ok(Self {
            fields: fields.into_boxed_slice(),
            tail,
        })
    }

    pub fn find_field(&self, key: &FieldKey) -> Option<TypeId> {
        self.fields.binary_search_by(|f| f.key.canonical_cmp(key)).ok().map(|idx| self.fields[idx].ty)
    }

    pub fn find_field_entry(&self, key: &FieldKey) -> Option<&RecordRowField> {
        self.fields.binary_search_by(|f| f.key.canonical_cmp(key)).ok().map(|idx| &self.fields[idx])
    }
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("duplicate record field: {0}")]
pub struct DuplicateFieldError(pub FieldKey);

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum RecordRowFormationError {
    #[error("duplicate record field: {0}")]
    DuplicateField(FieldKey),

    #[error("record field `{field}` is not a proper type")]
    FieldNotProperType { field: FieldKey, ty: TypeId },

    #[error("record row tail key domain is not a proper type: {0:?}")]
    TailKeyDomainInvalid(TypeId),

    #[error("record row tail value domain is not a proper type: {0:?}")]
    TailValueNotProperType(TypeId),

    #[error("record row tail parameter is missing")]
    TailParameterMissing(TypeParameterId),

    #[error("record row tail parameter must have kind RecordFields")]
    TailParameterWrongKind { parameter: TypeParameterId, actual: KindId },
}

/// One route arm inside a structural surface selector entry.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SurfaceRouteArm {
    /// Canonical callable signature type (`Callable` or `CallableFromPacks`).
    pub signature: TypeId,
    /// Whether this route arm is `final` (uninterceptable / sealed).
    pub is_final: bool,
    /// Whether this route arm is dynamically routable (`true` for ordinary routes,
    /// `false` for non-routable / fixed intrinsics per `SURF-MAP-SKIPS`).
    pub routable: bool,
}

/// Exact selector entry inside a structural surface row.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SurfaceRowEntry {
    pub selector: Selector,
    pub optional: bool,
    pub arms: Box<[SurfaceRouteArm]>,
}

/// Symbolic rest selector entry inside a structural surface row.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SurfaceRestEntry {
    pub pattern: SelectorPattern,
    pub optional: bool,
    pub arms: Box<[SurfaceRouteArm]>,
}

/// Tail of a canonical structural surface row.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SurfaceRowTail {
    /// No tail marker (e.g. `protocol { ... }`) or closed class surface.
    Closed,
    /// Terminal `...` (e.g. `protocol { member -> T; ... }`), open structural surface allowing unknown extra routes.
    Open,
    /// Symbolic `**R` selector-row tail variable.
    Parameter(TypeParameterId),
    /// Deferred projection tail (e.g. from an unnormalized surface operator).
    Projection(TypeId),
}

/// Canonical interned selector-row representation for structural surfaces and protocols.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SurfaceRowData {
    /// Sorted, deduplicated by exact `Selector`.
    pub entries: Box<[SurfaceRowEntry]>,
    /// Sorted, deduplicated symbolic rest selector clauses.
    pub rest_entries: Box<[SurfaceRestEntry]>,
    pub tail: SurfaceRowTail,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("duplicate protocol member selector: `{0}`")]
pub struct DuplicateSurfaceSelectorError(pub String);

impl SurfaceRowData {
    pub fn closed(entries: Vec<SurfaceRowEntry>) -> Result<Self, DuplicateSurfaceSelectorError> {
        Self::new(entries, Vec::new(), SurfaceRowTail::Closed)
    }

    pub fn open(entries: Vec<SurfaceRowEntry>) -> Result<Self, DuplicateSurfaceSelectorError> {
        Self::new(entries, Vec::new(), SurfaceRowTail::Open)
    }

    pub fn new(
        mut entries: Vec<SurfaceRowEntry>,
        mut rest_entries: Vec<SurfaceRestEntry>,
        tail: SurfaceRowTail,
    ) -> Result<Self, DuplicateSurfaceSelectorError> {
        for entry in &mut entries {
            let mut arms = entry.arms.to_vec();
            arms.sort();
            arms.dedup();
            entry.arms = arms.into_boxed_slice();
        }
        entries.sort_by(|a, b| a.selector.cmp(&b.selector));
        for pair in entries.windows(2) {
            if pair[0].selector == pair[1].selector {
                return Err(DuplicateSurfaceSelectorError(pair[0].selector.encode()));
            }
        }
        for rest in &mut rest_entries {
            let mut arms = rest.arms.to_vec();
            arms.sort();
            arms.dedup();
            rest.arms = arms.into_boxed_slice();
        }
        rest_entries.sort();
        rest_entries.dedup();
        Ok(Self {
            entries: entries.into_boxed_slice(),
            rest_entries: rest_entries.into_boxed_slice(),
            tail,
        })
    }

    pub fn find_entry(&self, selector: &Selector) -> Option<&SurfaceRowEntry> {
        self.entries
            .binary_search_by(|entry| entry.selector.cmp(selector))
            .ok()
            .map(|idx| &self.entries[idx])
    }
}
