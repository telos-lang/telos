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

// Rest specialization consumes the two ordered lanes without changing
// the declaration's value representation or expanding an abstract operand.
fn rest_lane_shape(store: &super::store::TypeStore, ty: crate::identity::TypeId) -> Option<super::store::TupleShapeRef<'_>> {
    if let super::store::TypeData::Pack(pack) = store.try_get(ty)? {
        let split = pack.elements.iter().take_while(|element| element.label.is_none()).count();
        let (positional_fixed, labeled_fixed) = pack.elements.split_at(split);
        return Some(super::store::TupleShapeRef {
            positional_fixed,
            labeled_fixed,
            positional_tail: pack.positional_remainder,
            labeled_tail: pack.labeled_remainder,
        });
    }
    store.tuple_shape(ty)
}

/// Derive the exact shape envelope of one concrete declared rest arm.
/// Abstract Pack products cannot be approximated by open lanes.
pub fn effective_declared_rest_arm_domain(
    store: &super::store::TypeStore,
    original: &SurfaceRestDomain,
    arm: SurfaceRouteArm,
) -> Option<telos_common::selector::SelectorDomain> {
    use super::store::{AnonymousTupleRemainder as Rem, TypeData};
    use telos_ast::ast::RestMode as M;
    use telos_common::selector::{RestCaptureShape, RestParameterShape as S};
    use telos_type_meta::declaration::RestValueKindRef as R;
    let SurfaceRestDomain::Declared(domain) = original else {
        return None;
    };
    let TypeData::Callable(callable) = store.try_get(arm.signature)? else {
        return None;
    };
    if !arm.routable || declared_rest_domain(domain.fixed().clone(), &callable.parameters).as_ref() != Some(original) {
        return None;
    }
    let mut captures = Vec::new();
    for p in callable.parameters.iter() {
        if !store.is_proper_type(p.ty) {
            return None;
        }
        let (mode, pos, lab) = match p.rest {
            M::None => continue,
            M::Positional => (S::Positional, true, false),
            M::Labeled => (S::Labeled, false, true),
            M::Complete => (S::Complete, true, true),
        };
        let shape = match p.rest_value? {
            R::Unconstrained if p.ty != store.any() => return None,
            R::Element | R::Unconstrained => RestCaptureShape {
                positional_open: pos,
                labeled_open: lab,
                ..Default::default()
            },
            R::Lane => {
                let shape = rest_lane_shape(store, p.ty)?;
                RestCaptureShape {
                    positional_count: shape.positional_fixed.len(),
                    labels: shape.labeled_fixed.iter().filter_map(|e| e.label.as_deref().map(str::to_owned)).collect(),
                    positional_open: shape.positional_tail != Rem::None,
                    labeled_open: shape.labeled_tail != Rem::None,
                }
            }
        };
        captures.push((mode, shape));
    }
    domain.effective_capture_domain(captures)
}

/// Result of confining a declaration-owned rest contract to one exact shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestSpecializationError {
    OutsideDomain,
    InvalidDeclaration,
    IncompatibleCapture,
    Unresolved,
}

/// Shared exact specialization for structural application contracts and nominal
/// Family acquisition. Only the requested fixed slots survive the projection.
pub fn specialize_declared_rest_parameters(
    store: &super::store::TypeStore,
    domain: &SurfaceRestDomain,
    parameters: &[super::store::CallableParameterType],
    selector: &Selector,
) -> Result<Vec<super::store::CallableParameterType>, RestSpecializationError> {
    use super::store::CallableParameterType;
    use RestSpecializationError as E;
    use telos_ast::ast::RestMode as M;
    use telos_common::selector::SelectorSlot;
    use telos_type_meta::declaration::RestValueKindRef as R;
    let SurfaceRestDomain::Declared(declared) = domain else {
        return Err(E::InvalidDeclaration);
    };
    if declared_rest_domain(declared.fixed().clone(), parameters).as_ref() != Some(domain) {
        return Err(E::InvalidDeclaration);
    }
    if !declared.contains(selector) {
        return Err(E::OutsideDomain);
    }
    let mut fixed_positionals = Vec::new();
    let mut fixed_labels = std::collections::BTreeMap::new();
    let mut positional_rest = None;
    let mut labeled_rest = None;
    for (i, parameter) in parameters.iter().enumerate() {
        if !store.is_proper_type(parameter.ty) {
            return Err(E::InvalidDeclaration);
        }
        match parameter.rest {
            M::None => {
                if let Some(label) = parameter.label.as_deref() {
                    if fixed_labels.insert(label, i).is_some() {
                        return Err(E::InvalidDeclaration);
                    }
                } else {
                    fixed_positionals.push(i);
                }
            }
            mode => {
                if matches!(mode, M::Positional | M::Complete) && positional_rest.replace(i).is_some() {
                    return Err(E::InvalidDeclaration);
                }
                if matches!(mode, M::Labeled | M::Complete) && labeled_rest.replace(i).is_some() {
                    return Err(E::InvalidDeclaration);
                }
            }
        }
    }
    // Bind by physical formal first, so complete capture remains one product
    // and even empty captures are validated.
    let mut captures = vec![Vec::new(); parameters.len()];
    let mut positional_cursor = 0;
    for (slot_index, slot) in selector.slots.iter().enumerate() {
        let index = match slot {
            SelectorSlot::Positional => {
                let fixed = fixed_positionals.get(positional_cursor).copied();
                positional_cursor += usize::from(fixed.is_some());
                fixed.or(positional_rest)
            }
            SelectorSlot::Label(label) => fixed_labels.get(label.as_str()).copied().or(labeled_rest),
        }
        .ok_or(E::InvalidDeclaration)?;
        captures[index].push(slot_index);
    }
    let mut types = vec![None; selector.slots.len()];
    for (parameter, capture) in parameters.iter().zip(captures.iter()) {
        let slots = capture.iter().map(|&index| &selector.slots[index]).collect::<Vec<_>>();
        let projected = match (parameter.rest, parameter.rest_value) {
            (M::None, None) if capture.len() == 1 => vec![parameter.ty],
            (M::None, _) => return Err(E::InvalidDeclaration),
            (_, Some(R::Element)) => vec![parameter.ty; capture.len()],
            (_, Some(R::Unconstrained)) if parameter.ty == store.any() => vec![store.any(); capture.len()],
            (mode, Some(R::Lane)) => exact_lane_argument_types(store, parameter.ty, mode, &slots)?,
            _ => return Err(E::InvalidDeclaration),
        };
        if projected.len() != capture.len() || projected.iter().any(|ty| !store.is_proper_type(*ty)) {
            return Err(E::InvalidDeclaration);
        }
        for (&index, ty) in capture.iter().zip(projected) {
            types[index] = Some(ty);
        }
    }
    selector
        .slots
        .iter()
        .zip(types)
        .map(|(slot, ty)| {
            Ok(CallableParameterType {
                label: match slot {
                    SelectorSlot::Positional => None,
                    SelectorSlot::Label(label) => Some(label.clone().into()),
                },
                ty: ty.ok_or(E::InvalidDeclaration)?,
                rest: M::None,
                rest_value: None,
            })
        })
        .collect()
}

/// A concrete Pack can be decomposed without losing cross-slot correlation.
/// Abstract or still-symbolic lane products cannot.
fn exact_lane_argument_types(
    store: &super::store::TypeStore,
    lane: TypeId,
    mode: telos_ast::ast::RestMode,
    slots: &[&telos_common::selector::SelectorSlot],
) -> Result<Vec<TypeId>, RestSpecializationError> {
    use super::store::AnonymousTupleRemainder;
    use RestSpecializationError as E;
    use telos_ast::ast::RestMode as M;
    use telos_common::selector::SelectorSlot;
    let pos = slots.iter().take_while(|slot| matches!(slot, SelectorSlot::Positional)).count();
    let labels = &slots[pos..];
    if (pos != 0 && mode == M::Labeled) || (!labels.is_empty() && mode == M::Positional) || mode == M::None {
        return Err(E::InvalidDeclaration);
    }
    let Some(shape) = rest_lane_shape(store, lane) else {
        return Err(if store.is_structural_rest_lane_operand(lane) {
            E::Unresolved
        } else {
            E::InvalidDeclaration
        });
    };
    let fixed_pos = shape.positional_fixed.len();
    let fixed_labels = shape.labeled_fixed;
    // A physical single-lane capture cannot satisfy a contract that also
    // requires or admits the opposite lane. Reject malformed declarations
    // before inspecting this invocation's shape; an empty capture must not
    // conceal an unauthorized open remainder.
    if (mode == M::Positional && (!fixed_labels.is_empty() || shape.labeled_tail != AnonymousTupleRemainder::None))
        || (mode == M::Labeled && (fixed_pos != 0 || shape.positional_tail != AnonymousTupleRemainder::None))
    {
        return Err(E::InvalidDeclaration);
    }
    if pos < fixed_pos || labels.len() < fixed_labels.len() {
        return Err(E::IncompatibleCapture);
    }
    let mut projected = Vec::with_capacity(slots.len());
    let remainder_type = |remainder| match remainder {
        AnonymousTupleRemainder::None => Err(E::IncompatibleCapture),
        AnonymousTupleRemainder::Unconstrained => Ok(store.any()),
        AnonymousTupleRemainder::Typed(ty) => Ok(ty),
    };
    for i in 0..pos {
        projected.push(match shape.positional_fixed.get(i) {
            Some(element) => element.ty,
            None => remainder_type(shape.positional_tail)?,
        });
    }
    for (i, slot) in labels.iter().enumerate() {
        let SelectorSlot::Label(label) = slot else {
            return Err(E::InvalidDeclaration);
        };
        projected.push(match fixed_labels.get(i) {
            Some(element) if element.label.as_deref() == Some(label.as_str()) => element.ty,
            Some(_) => return Err(E::IncompatibleCapture),
            None => remainder_type(shape.labeled_tail)?,
        });
    }
    Ok(projected)
}

pub fn specialize_declared_rest_arm(
    store: &mut super::store::TypeStore,
    domain: &SurfaceRestDomain,
    arm: SurfaceRouteArm,
    selector: &Selector,
) -> Result<SurfaceRouteArm, RestSpecializationError> {
    use super::store::{CallableType, TypeData};
    let TypeData::Callable(callable) = store.get(arm.signature).clone() else {
        return Err(RestSpecializationError::Unresolved);
    };
    let parameters = specialize_declared_rest_parameters(store, domain, &callable.parameters, selector)?;
    let signature = store.callable(CallableType {
        parameters: parameters.into_boxed_slice(),
        return_type: callable.return_type,
    });
    Ok(SurfaceRouteArm { signature, ..arm })
}

/// Confine a declaration arm to a smaller symbolic envelope. Rebuild
/// fixed and capture formals independently of their original physical
/// coordinates; the executable retains the original declaration layout.
/// Concrete whole-Pack products are residualized without flattening their
/// mandatory elements or anonymous remainder types. Abstract products are
/// deliberately unresolved.
pub fn specialize_declared_rest_domain_arm(
    store: &mut super::store::TypeStore,
    original: &SurfaceRestDomain,
    retained: &telos_common::selector::SelectorDomain,
    arm: SurfaceRouteArm,
) -> Result<SurfaceRouteArm, RestSpecializationError> {
    use super::store::{AnonymousTupleRemainder as Rem, CallableParameterType as P, CallableType, TypeData};
    use RestSpecializationError as E;
    use telos_ast::ast::RestMode as M;
    use telos_common::selector::SelectorSlot as S;
    use telos_type_meta::declaration::RestValueKindRef as R;
    let SurfaceRestDomain::Declared(source) = original else {
        return Err(E::InvalidDeclaration);
    };
    if !source.covers(retained) {
        return Err(E::OutsideDomain);
    }
    let Some(TypeData::Callable(callable)) = store.try_get(arm.signature).cloned() else {
        return Err(E::Unresolved);
    };
    if declared_rest_domain(source.fixed().clone(), &callable.parameters).as_ref() != Some(original) {
        return Err(E::InvalidDeclaration);
    }
    if source == retained {
        return Ok(arm);
    }
    if !retained.positional_rest() && !retained.labeled_rest() {
        return specialize_declared_rest_arm(store, original, arm, retained.fixed());
    }
    let mut fixed_pos = Vec::new();
    let mut fixed_lab = Vec::new();
    let mut captures = Vec::new();
    for p in callable.parameters.iter() {
        match (p.rest, p.label.as_ref()) {
            (M::None, None) => fixed_pos.push(p.clone()),
            (M::None, Some(_)) => fixed_lab.push(p.clone()),
            (_, None) => captures.push(p.clone()),
            _ => return Err(E::InvalidDeclaration),
        }
    }
    let retained_pos = retained.fixed().slots.iter().take_while(|slot| **slot == S::Positional).count();
    let extra_pos = retained_pos.checked_sub(fixed_pos.len()).ok_or(E::InvalidDeclaration)?;
    let extra_labels = retained.fixed().slots.get(retained_pos + fixed_lab.len()..).ok_or(E::InvalidDeclaration)?;
    let mut residual_pos = None;
    let mut residual_lab = None;
    let mut residual_complete = None;
    for p in captures {
        let pos = matches!(p.rest, M::Positional | M::Complete);
        let lab = matches!(p.rest, M::Labeled | M::Complete);
        let n = if pos { extra_pos } else { 0 };
        let labels = if lab { extra_labels } else { &[] };
        let keep_pos = pos && retained.positional_rest();
        let keep_lab = lab && retained.labeled_rest();
        let role = p.rest_value.ok_or(E::InvalidDeclaration)?;
        let mut residual = p.clone();
        match role {
            R::Element | R::Unconstrained => {
                if role == R::Unconstrained && p.ty != store.any() {
                    return Err(E::InvalidDeclaration);
                }
                fixed_pos.extend((0..n).map(|_| P::new(p.ty)));
                for slot in labels {
                    let S::Label(label) = slot else {
                        return Err(E::InvalidDeclaration);
                    };
                    fixed_lab.push(P::new(p.ty).with_label(label.as_str()));
                }
            }
            R::Lane => {
                let shape = rest_lane_shape(store, p.ty).ok_or(E::Unresolved)?;
                let pos_elements = shape.positional_fixed;
                let lab_elements = shape.labeled_fixed;
                let remainder_type = |r| match r {
                    Rem::None => Err(E::IncompatibleCapture),
                    Rem::Unconstrained => Ok(store.any()),
                    Rem::Typed(ty) => Ok(ty),
                };
                if !pos && (!pos_elements.is_empty() || shape.positional_tail != Rem::None)
                    || !lab && (!lab_elements.is_empty() || shape.labeled_tail != Rem::None)
                {
                    return Err(E::InvalidDeclaration);
                }
                for i in 0..n {
                    let ty = match pos_elements.get(i) {
                        Some(e) => e.ty,
                        None => remainder_type(shape.positional_tail)?,
                    };
                    fixed_pos.push(P::new(ty));
                }
                for (i, slot) in labels.iter().enumerate() {
                    let S::Label(label) = slot else {
                        return Err(E::InvalidDeclaration);
                    };
                    let ty = match lab_elements.get(i) {
                        Some(e) if e.label.as_deref() == Some(label.as_str()) => e.ty,
                        Some(_) => return Err(E::IncompatibleCapture),
                        None => remainder_type(shape.labeled_tail)?,
                    };
                    fixed_lab.push(P::new(ty).with_label(label.as_str()));
                }
                let remaining_pos = &pos_elements[n.min(pos_elements.len())..];
                let remaining_lab = &lab_elements[labels.len().min(lab_elements.len())..];
                if !keep_pos && !remaining_pos.is_empty() || !keep_lab && !remaining_lab.is_empty() {
                    return Err(E::IncompatibleCapture);
                }
                if keep_pos || keep_lab {
                    let elements = remaining_pos.iter().chain(remaining_lab.iter()).cloned().collect::<Vec<_>>();
                    let pos_tail = if keep_pos { shape.positional_tail } else { Rem::None };
                    let lab_tail = if keep_lab { shape.labeled_tail } else { Rem::None };
                    residual.ty = if matches!(store.get(p.ty), TypeData::Pack(_)) {
                        store
                            .open_pack(elements.into_boxed_slice(), pos_tail, lab_tail)
                            .map_err(|_| E::InvalidDeclaration)?
                    } else {
                        store
                            .try_open_tuple(elements.into_boxed_slice(), pos_tail, lab_tail)
                            .map_err(|_| E::InvalidDeclaration)?
                    };
                }
            }
        }
        match (keep_pos, keep_lab) {
            (true, true) => {
                residual.rest = M::Complete;
                residual_complete = Some(residual);
            }
            (true, false) => {
                residual.rest = M::Positional;
                residual_pos = Some(residual);
            }
            (false, true) => {
                residual.rest = M::Labeled;
                residual_lab = Some(residual);
            }
            (false, false) => {}
        }
    }
    let mut parameters = fixed_pos;
    parameters.extend(residual_pos);
    parameters.extend(fixed_lab);
    parameters.extend(residual_lab);
    parameters.extend(residual_complete);
    let expected = SurfaceRestDomain::declared(retained.clone()).map_err(|_| E::InvalidDeclaration)?;
    if declared_rest_domain(retained.fixed().clone(), &parameters).as_ref() != Some(&expected) {
        return Err(E::InvalidDeclaration);
    }
    let signature = store.callable(CallableType {
        parameters: parameters.into_boxed_slice(),
        return_type: callable.return_type,
    });
    Ok(SurfaceRouteArm { signature, ..arm })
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
        // Presence without a projected contract is not callable authority.
        if required.entries.iter().any(|entry| entry.arms.is_empty()) {
            return None;
        }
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

    /// A closed scope is shape authority only. Every retained declaration
    /// must have an authenticated callable layout. Concrete whole-lane Pack
    /// contracts contribute their effective shape, not the rest envelope.
    pub fn confined_selector_scope(&self, store: &super::store::TypeStore) -> Option<telos_common::selector::SelectorScope> {
        use super::store::TypeData;
        use telos_common::selector::{SelectorDomain, SelectorScope};
        if !matches!(self.tail, SurfaceRowTail::Closed | SurfaceRowTail::Open) {
            return None;
        }
        let confined = self.confined_requirements()?;
        let mut domains = Vec::new();
        for entry in confined.entries.iter() {
            if !entry.arms.iter().all(|arm| {
                matches!(store.try_get(arm.signature), Some(TypeData::Callable(callable))
                if callable.parameters.iter().all(|parameter| !parameter.is_rest()))
            }) {
                return None;
            }
            domains.push(SelectorDomain::exact(entry.selector.clone()));
        }
        for entry in confined.rest_entries.iter() {
            if entry.arms.is_empty() {
                return None;
            }
            for arm in entry.arms.iter() {
                domains.push(effective_declared_rest_arm_domain(store, &entry.domain, *arm)?);
            }
        }
        Some(SelectorScope::new(domains))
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
pub fn pick_surface_fragment(store: &mut super::store::TypeStore, row: &SurfaceRowData, pattern: &SelectorPattern) -> Option<SurfaceRowData> {
    if !pattern.has_gap
        && let SelectorKindPattern::Exact(kind) = &pattern.kind
    {
        let mut slots = pattern.prefix.to_vec();
        slots.extend_from_slice(&pattern.suffix);
        let selector = Selector::new(pattern.base.clone(), *kind, slots.into_boxed_slice()).ok()?;
        if let Some(entry) = row.find_entry(&selector) {
            // An optional entry alone does not establish the required route.
            if entry.optional || entry.arms.is_empty() {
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
    let mut entries = row.entries.iter().filter(|entry| pattern.matches(&entry.selector)).cloned().collect::<Vec<_>>();
    if entries.iter().any(|entry| entry.arms.is_empty()) {
        return None;
    }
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
                SelectorDomainRestriction::Domain(retained) => {
                    if rest.optional || rest.arms.is_empty() || rest.arms.iter().any(|arm| !arm.routable) {
                        return None;
                    }
                    let arms = rest
                        .arms
                        .iter()
                        .map(|arm| specialize_declared_rest_domain_arm(store, &rest.domain, &retained, *arm).ok())
                        .collect::<Option<Vec<_>>>()?;
                    if !retained.positional_rest() && !retained.labeled_rest() {
                        // Explicit exact entries retain precedence.
                        if !entries.iter().any(|entry| &entry.selector == retained.fixed()) {
                            if !matches!(row.effective_route(retained.fixed()), EffectiveSurfaceRoute::Declared(entry) if entry.domain == rest.domain) {
                                return None;
                            }
                            entries.push(SurfaceRowEntry {
                                selector: retained.fixed().clone(),
                                optional: false,
                                arms: arms.into_boxed_slice(),
                            });
                        }
                    } else {
                        rest_entries.push(SurfaceRestEntry {
                            domain: SurfaceRestDomain::declared(retained).ok()?,
                            optional: false,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                }
                SelectorDomainRestriction::Unrepresentable => return None,
            },
        }
    }
    SurfaceRowData::new(entries, rest_entries, SurfaceRowTail::Closed).ok()
}

#[cfg(test)]
#[path = "row_pick_tests.rs"]
mod pick_tests;
