//! Canonical record-row domain and representation.

use super::id::{KindId, TypeId, TypeParameterId};
use crate::field_key::FieldKey;
use telos_common::selector::{Selector, SelectorDomainRestriction, SelectorKindPattern, SelectorPattern, SelectorPatternIntersection, SurfaceRestDomain};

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
    pub domain: SurfaceRestDomain,
    pub optional: bool,
    pub arms: Box<[SurfaceRouteArm]>,
}

/// Constructs the declaration envelope from the actual structural formal
/// parameters. The shape never substitutes for the arm's value contract.
pub fn declared_rest_domain(fixed: Selector, parameters: &[super::store::CallableParameterType]) -> Option<SurfaceRestDomain> {
    use telos_ast::ast::RestMode as M;
    use telos_common::selector::{RestParameterShape as S, SelectorDomain};
    let pos = parameters.iter().any(|p| matches!(p.rest, M::Positional | M::Complete));
    let lab = parameters.iter().any(|p| matches!(p.rest, M::Labeled | M::Complete));
    let domain = SelectorDomain::try_with_rest(fixed, pos, lab).ok()?;
    if !domain.matches_parameter_layout(parameters.iter().map(|p| {
        let shape = match (p.rest, p.rest_value) {
            (M::None, None) => Some(S::Fixed),
            (M::Positional, Some(_)) => Some(S::Positional),
            (M::Labeled, Some(_)) => Some(S::Labeled),
            (M::Complete, Some(_)) => Some(S::Complete),
            _ => None,
        };
        (p.label.as_deref(), shape)
    })) {
        return None;
    }
    SurfaceRestDomain::declared(domain).ok()
}

/// Resolution of the explicitly represented row, not a proof of the
/// argument value contract or of absence from an unknown extension tail.
#[derive(Clone, Copy, Debug)]
pub enum EffectiveSurfaceRoute<'a> {
    Exact(&'a SurfaceRowEntry),
    Declared(&'a SurfaceRestEntry),
    Absent,
    Unresolved,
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
        for entry in &rest_entries {
            if let SurfaceRestDomain::Declared(domain) = &entry.domain {
                if entry.arms.is_empty() || SurfaceRestDomain::declared(domain.clone()).is_err() {
                    return Err(DuplicateSurfaceSelectorError(entry.domain.encode()));
                }
            }
        }
        for pair in rest_entries.windows(2) {
            if matches!(pair[0].domain, SurfaceRestDomain::Declared(_)) && pair[0].domain == pair[1].domain {
                return Err(DuplicateSurfaceSelectorError(pair[0].domain.encode()));
            }
        }
        Ok(Self {
            entries: entries.into_boxed_slice(),
            rest_entries: rest_entries.into_boxed_slice(),
            tail,
        })
    }

    /// Rebuild the canonical row with a different extension tail, preserving
    /// every explicit route contract and its presence.
    pub fn with_tail(&self, tail: SurfaceRowTail) -> Self {
        Self {
            entries: self.entries.clone(),
            rest_entries: self.rest_entries.clone(),
            tail,
        }
    }

    /// The shallow Requirements projection; retain the captured tail and
    /// required contracts without altering nested argument/result types.
    pub fn requirements(&self) -> Self {
        Self {
            entries: self.entries.iter().filter(|entry| !entry.optional).cloned().collect(),
            rest_entries: self.rest_entries.iter().filter(|entry| !entry.optional).cloned().collect(),
            tail: self.tail,
        }
    }

    /// Required-only closed result for capability formation. Unlike the
    /// transparent Requirements projection, formation must prove that omitted
    /// optional declarations do not still admit shapes through a retained
    /// exact/rest domain. Until overlap route specialization is implemented,
    /// conservatively reject such formations.
    pub fn confined_requirements(&self) -> Option<Self> {
        let required = self.requirements();
        if self
            .entries
            .iter()
            .filter(|entry| entry.optional)
            .any(|entry| required.rest_entries.iter().any(|rest| rest.domain.contains(&entry.selector)))
            || self.rest_entries.iter().filter(|rest| rest.optional).any(|rest| {
                required.entries.iter().any(|entry| rest.domain.contains(&entry.selector))
                    || required.rest_entries.iter().any(|required| rest.domain.overlaps(&required.domain))
            })
        {
            return None;
        }
        Some(required.with_tail(SurfaceRowTail::Closed))
    }

    /// Exact entries shadow every symbolic entry, even when optional.
    /// Legacy patterns and ambiguous symbolic matches establish no route.
    pub fn effective_route(&self, selector: &Selector) -> EffectiveSurfaceRoute<'_> {
        if let Some(entry) = self.find_entry(selector) {
            return EffectiveSurfaceRoute::Exact(entry);
        }
        let mut matching = self.rest_entries.iter().filter(|entry| entry.domain.contains(selector));
        match (matching.next(), matching.next()) {
            (Some(entry), None) if matches!(entry.domain, SurfaceRestDomain::Declared(_)) => EffectiveSurfaceRoute::Declared(entry),
            (None, None) if self.tail == SurfaceRowTail::Closed => EffectiveSurfaceRoute::Absent,
            _ => EffectiveSurfaceRoute::Unresolved,
        }
    }

    pub fn find_entry(&self, selector: &Selector) -> Option<&SurfaceRowEntry> {
        self.entries
            .binary_search_by(|entry| entry.selector.cmp(selector))
            .ok()
            .map(|idx| &self.entries[idx])
    }
}

/// Selects a protocol fragment when the row and pattern contain enough
/// information to represent it exactly. `None` means that selection needs
/// additional resolution; it must not be interpreted as an empty fragment.
///
/// Exact rest-backed routes require the route specializer, and a partially
/// overlapping rest pattern requires a representable pattern intersection.
/// Neither can be approximated safely by copying the original rest entry.
pub fn pick_surface_fragment(row: &SurfaceRowData, pattern: &SelectorPattern) -> Option<SurfaceRowData> {
    if !pattern.has_gap
        && let SelectorKindPattern::Exact(kind) = &pattern.kind
    {
        let mut slots = pattern.prefix.to_vec();
        slots.extend_from_slice(&pattern.suffix);
        let selector = Selector::new(pattern.base.clone(), *kind, slots.into_boxed_slice()).ok()?;
        if let Some(entry) = row.find_entry(&selector) {
            // An optional entry alone does not establish the required route.
            if entry.optional {
                return None;
            }
            return SurfaceRowData::closed(vec![entry.clone()]).ok();
        }
        if row.tail != SurfaceRowTail::Closed || row.rest_entries.iter().any(|rest| rest.domain.contains(&selector)) {
            return None;
        }
        return SurfaceRowData::closed(Vec::new()).ok();
    }

    // An unknown row tail may contribute routes in the selected domain.
    if row.tail != SurfaceRowTail::Closed {
        return None;
    }
    let entries = row.entries.iter().filter(|entry| pattern.matches(&entry.selector)).cloned().collect();
    let mut rest_entries = Vec::new();
    for rest in row.rest_entries.iter() {
        match &rest.domain {
            SurfaceRestDomain::LegacyPattern(original) => match pattern.intersection(original) {
                SelectorPatternIntersection::Empty => {}
                SelectorPatternIntersection::Pattern(intersection) => {
                    let mut retained = rest.clone();
                    retained.domain = SurfaceRestDomain::LegacyPattern(intersection);
                    rest_entries.push(retained);
                }
                SelectorPatternIntersection::Unrepresentable => return None,
            },
            SurfaceRestDomain::Declared(domain) => match domain.restrict(pattern) {
                SelectorDomainRestriction::Empty => {}
                SelectorDomainRestriction::Domain(retained) if retained == *domain => rest_entries.push(rest.clone()),
                // Narrowing the shape without specializing the callable would
                // lose declaration-owned layout and whole-lane constraints.
                _ => return None,
            },
        }
    }
    SurfaceRowData::new(entries, rest_entries, SurfaceRowTail::Closed).ok()
}

#[cfg(test)]
#[path = "row_pick_tests.rs"]
mod pick_tests;
