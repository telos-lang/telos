use telos_common::selector::{SelectorKind, SelectorSlot};

use super::id::TypeId;

/// Compact identifier for an interned canonical associated family type.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FamilyTypeId(pub u32);

impl FamilyTypeId {
    #[inline]
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Base-erased operation shape identifying a member within an associated family.
/// Does not contain the selector base name (which is denotation/provenance).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FamilyOperationShape {
    pub kind: SelectorKind,
    pub slots: Box<[SelectorSlot]>,
}

impl FamilyOperationShape {
    pub fn new(kind: SelectorKind, slots: impl Into<Box<[SelectorSlot]>>) -> Self {
        Self { kind, slots: slots.into() }
    }

    pub fn method(slots: impl Into<Box<[SelectorSlot]>>) -> Self {
        Self::new(SelectorKind::Method, slots)
    }

    pub fn getter() -> Self {
        Self::new(SelectorKind::Getter, Box::new([]) as Box<[SelectorSlot]>)
    }

    pub fn setter() -> Self {
        Self::new(SelectorKind::Setter, Box::new([]) as Box<[SelectorSlot]>)
    }
}

/// Kind of member contained within an associated family.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FamilyMemberTypeKind {
    /// Member is a materialized/stored value.
    Value,
    /// Member is an invocable callable.
    Callable,
}

/// Canonical type entry for a single member of an associated family.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FamilyMemberType {
    pub operation: FamilyOperationShape,
    pub member_kind: FamilyMemberTypeKind,
    pub ty: TypeId,
}

impl FamilyMemberType {
    pub fn value(operation: FamilyOperationShape, ty: TypeId) -> Self {
        Self {
            operation,
            member_kind: FamilyMemberTypeKind::Value,
            ty,
        }
    }

    pub fn callable(operation: FamilyOperationShape, callable_ty: TypeId) -> Self {
        Self {
            operation,
            member_kind: FamilyMemberTypeKind::Callable,
            ty: callable_ty,
        }
    }
}

/// Structural family type definition holding canonically ordered member shapes.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FamilyType {
    pub members: Box<[FamilyMemberType]>,
}

impl FamilyType {
    pub fn new(members: Box<[FamilyMemberType]>) -> Self {
        Self { members }
    }

    pub fn find_operation(&self, shape: &FamilyOperationShape) -> Option<&FamilyMemberType> {
        self.members.iter().find(|m| &m.operation == shape)
    }
}

/// Error encountered when canonicalizing or constructing a family type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FamilyTypeError {
    CallableMemberNotCallable { operation: FamilyOperationShape, ty: TypeId },
    DuplicateOperationShape { operation: FamilyOperationShape },
}

/// Extract the selector-keyed fragment from the canonical Universe Family
/// application. Never identify a user declaration by its spelling alone.
pub fn bound_family_fragment(store: &super::store::TypeStore, ty: TypeId) -> Option<TypeId> {
    use super::store::{StaticArgument, TypeData};
    let TypeData::Applied { origin, arguments } = store.try_get(ty)? else {
        return None;
    };
    let owner = store.nominal_origin_declaration(*origin)?;
    if *owner != crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Family) {
        return None;
    }
    let [StaticArgument::Term(fragment)] = arguments.as_ref() else {
        return None;
    };
    Some(*fragment)
}

/// One exact route retained by a certified Family restriction.
///
/// The source fragment is deliberately repeated in each proof row: the row is
/// independently meaningful when restriction evidence is later transported to
/// an executable call site. The promised arms are the closed callable contracts
/// that the coverage proof established for this exact selector.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetainedFamilyRouteProof {
    selector: telos_common::selector::Selector,
    source_fragment: TypeId,
    promised_arms: Box<[super::row::SurfaceRouteArm]>,
}

impl RetainedFamilyRouteProof {
    pub fn selector(&self) -> &telos_common::selector::Selector {
        &self.selector
    }
    pub fn source_fragment(&self) -> TypeId {
        self.source_fragment
    }
    pub fn promised_arms(&self) -> &[super::row::SurfaceRouteArm] {
        &self.promised_arms
    }
}

/// Semantic proof product for a Family capability restriction. This contains
/// only the caller's visible fragment, never the hidden receiver or its
/// nominal surface. The runtime must additionally authenticate containment
/// in the source value's actual acquisition inventory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FamilyRestrictionEvidence {
    source_fragment: TypeId,
    promised_fragment: TypeId,
    effective_fragment: TypeId,
    scope: telos_common::selector::SelectorScope,
    retained_routes: Box<[RetainedFamilyRouteProof]>,
}

impl FamilyRestrictionEvidence {
    pub fn source_fragment(&self) -> TypeId {
        self.source_fragment
    }
    pub fn promised_fragment(&self) -> TypeId {
        self.promised_fragment
    }
    pub fn effective_fragment(&self) -> TypeId {
        self.effective_fragment
    }
    pub fn scope(&self) -> &telos_common::selector::SelectorScope {
        &self.scope
    }
    pub fn retained_routes(&self) -> &[RetainedFamilyRouteProof] {
        &self.retained_routes
    }
}

/// Compatibility name for callers of the original exact-only certification
/// entry point. The proof product itself is now shaped for generalization.
pub type ExactFamilyRestriction = FamilyRestrictionEvidence;

/// Certify the exact-only slice of FAM-RESTRICT-COVERAGE and
/// FAM-RESTRICT-RESULT. A future call-site evidence product must retain this
/// result (or a checked symbolic instantiation), rather than reconstructing
/// it from the receiver in the compiler or VM.
///
/// Rest-bearing targets are not silently approximated by their minimum
/// selectors. This function is not yet a source-visible restriction API.
pub fn certify_exact_family_restriction(
    store: &mut super::store::TypeStore,
    hierarchy: &dyn super::relation::TypeHierarchy,
    family: TypeId,
    requested: TypeId,
    budget: &mut super::outcome::QueryBudget,
    cancellation: &super::outcome::CancellationToken,
) -> Result<ExactFamilyRestriction, super::outcome::RelationOutcome> {
    use super::outcome::{BlockReason, RelationFailure, RelationOutcome};
    use super::row::SurfaceRowTail;
    use super::store::TypeData;
    use telos_common::selector::{SelectorDomain, SelectorScope};

    let Some(source_fragment) = bound_family_fragment(store, family) else {
        return Err(RelationOutcome::Refuted(RelationFailure::Custom(
            "restriction requires a canonical bound Family<P>".into(),
        )));
    };
    let Some(TypeData::Surface(row_id)) = store.try_get(requested) else {
        return Err(RelationOutcome::Refuted(RelationFailure::Custom(
            "Family restriction target must be a normalized protocol surface".into(),
        )));
    };
    let row = store.surface_row(*row_id).clone();
    let Some(confined) = row.confined_requirements() else {
        return Err(RelationOutcome::Blocked(BlockReason::OpaqueNative(
            "Family restriction requirements cannot yet be confined without losing optional/rest overlap information".into(),
        )));
    };
    if !confined.rest_entries.is_empty() || confined.entries.iter().any(|entry| entry.arms.iter().any(|arm|
        !matches!(store.try_get(arm.signature), Some(TypeData::Callable(signature)) if signature.parameters.iter().all(|parameter| parameter.rest == telos_ast::ast::RestMode::None))))
    {
        return Err(RelationOutcome::Blocked(BlockReason::OpaqueNative(
            "symbolic-rest Family restriction evidence is not yet representable".into(),
        )));
    }
    let proof = super::relation::check_family_fragment_attenuation(store, hierarchy, source_fragment, requested, budget, cancellation);
    if !proof.is_proven() {
        return Err(proof);
    }
    let scope = SelectorScope::new(confined.entries.iter().map(|entry| SelectorDomain::exact(entry.selector.clone())).collect());
    let retained_routes = confined
        .entries
        .iter()
        .map(|entry| RetainedFamilyRouteProof {
            selector: entry.selector.clone(),
            source_fragment,
            promised_arms: entry.arms.clone(),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let effective_fragment = store.surface(confined);
    let promised_fragment = store.surface(row.with_tail(SurfaceRowTail::Closed));
    Ok(FamilyRestrictionEvidence {
        source_fragment,
        promised_fragment,
        effective_fragment,
        scope,
        retained_routes,
    })
}
