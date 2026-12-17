//! Exact source-contract recognition and checked Tuple call observations.
//!
//! This registry describes a selected source arm. It does not authorize a
//! narrowed call result or certify its runtime carrier; those require the
//! checked application and native-result products as well.

use crate::db::{ProductFingerprint, fingerprint::callable_declaration_contract_product_fingerprint};
use crate::declaration_type::DeclaredTypeBasis;
use crate::identity::{CallableId, DispatchSide};
use crate::signature::{CallableSemanticSignature, ParameterContract};
use crate::types::id::{KindId, TypeId, TypeStoreId};
use crate::types::parameter::{GenericParameterMode, SelfRole, TypeParameterOwner};
use crate::types::store::{StaticArgument, TypeData, TypeStore};
use crate::types::tuple_calculus::{self, CalculusControl, IntegralRange, LookupFacts, LookupKey, Observation, Presence, Slot};
use crate::types::type_member::{ProjectionSubject, TypeMemberSelector};
use num_bigint::BigInt;
use telos_ast::ast::RestMode;
use telos_common::modifier::ImplementationKind;
use telos_common::selector::{SelectorBase, SelectorKind, SelectorSlot};
use telos_native_meta::UniverseKey;

/// The canonical operation covered by a checked source contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanonicalTupleCallOperation {
    /// The `at(Int) -> Option<Element>` safe integer lookup arm.
    SafeIntegerLookup,
    SafeSymbolLookup,
    RaisingIntegerLookup,
    RaisingSymbolLookup,
    RangeSlice,
}

/// The terminal result of the selected arm, independent of key provenance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TupleResultAbi {
    SafeOption { origin: TypeId },
    DirectValue,
    TupleSlice,
}

/// A selected source arm whose declaration contract matches the Tuple API.
///
/// This value is scoped to the signature and type-store generation used to
/// construct it. It is not portable evidence or native result authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleCallableContract {
    callable: CallableId,
    operation: CanonicalTupleCallOperation,
    store: TypeStoreId,
    declaration_revision: ProductFingerprint,
    result_abi: TupleResultAbi,
}

/// The exact checked key retained by a resolved Tuple lookup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleLookupKeyValue {
    Integer(BigInt),
    Symbol(Box<str>),
}

impl PartialEq<BigInt> for TupleLookupKeyValue {
    fn eq(&self, other: &BigInt) -> bool {
        matches!(self, Self::Integer(value) if value == other)
    }
}

/// A mathematically checked result candidate. Publication additionally needs
/// call-site, dependency, and runtime-result authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleAtResult {
    contract: TupleCallableContract,
    receiver: TypeId,
    key: TupleLookupKeyValue,
    payload: TypeId,
    result: TypeId,
    presence: Presence,
    slot: Option<Slot>,
}

/// A mathematically checked Range slice result candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleSliceResult {
    contract: TupleCallableContract,
    receiver: TypeId,
    range: Option<IntegralRange>,
    result: TypeId,
}

impl TupleSliceResult {
    pub fn contract(&self) -> &TupleCallableContract {
        &self.contract
    }

    pub fn receiver(&self) -> TypeId {
        self.receiver
    }

    pub fn range(&self) -> Option<&IntegralRange> {
        self.range.as_ref()
    }

    pub fn result(&self) -> TypeId {
        self.result
    }
}

/// Disjoint observed result for either a scalar lookup (`at`/`get`/`[Int]`/`[Symbol]`)
/// or a range slice (`[Range]`). Keeps `TupleAtResult` invariants intact while
/// making lookup+slice simultaneous states unrepresentable.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleObservedResult {
    Lookup(TupleAtResult),
    Slice(TupleSliceResult),
}

/// One exact integral endpoint of a checked Range literal key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleRangeEndpoint {
    pub value: crate::scalar::StaticInt,
    pub origin: TupleAtKeyOrigin,
    pub term: TypeId,
}

/// Provenance for an exact already-checked source key, not executable authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleAtKeyOrigin {
    Literal,
    SignedLiteral(CallableId),
    StaticTerm(TypeId),
    ModuleConstant(crate::static_constant::StaticConstantId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleAtSourceKey {
    Exact {
        value: crate::scalar::StaticInt,
        origin: TupleAtKeyOrigin,
    },
    ExactSymbol {
        value: Box<str>,
        origin: TupleAtKeyOrigin,
    },
    ExactRange {
        lower: Option<TupleRangeEndpoint>,
        upper: Option<TupleRangeEndpoint>,
        inclusive: bool,
    },
    /// A single authenticated module-static read. Endpoint terms are
    /// normalized coordinates, not independent endpoint producers.
    RangeConstant {
        id: crate::static_constant::StaticConstantId,
        value: Box<telos_type_meta::range_value::StaticRange>,
        lower_term: Option<TypeId>,
        upper_term: Option<TypeId>,
    },
    Dependent(TypeId),
    Runtime,
    /// Known static origin whose supported evaluation/term path is not yet integrated.
    UnavailableStatic,
}

impl TupleAtSourceKey {
    /// Converts an `ExactRange` key into its validated `IntegralRange` calculus input.
    pub fn integral_range(&self) -> Option<IntegralRange> {
        match self {
            Self::ExactRange { lower, upper, inclusive } => IntegralRange::try_new(
                lower.as_ref().map(|ep| ep.value.to_bigint()),
                upper.as_ref().map(|ep| ep.value.to_bigint()),
                *inclusive,
            ),
            Self::RangeConstant { value, .. } => {
                let coordinate = |bound: Option<&telos_type_meta::range_value::StaticRangeBound>| match bound {
                    None => Some(None),
                    Some(bound) => bound.integral_coordinate().map(Some),
                };
                IntegralRange::try_new(coordinate(value.lower())?, coordinate(value.upper())?, value.upper_inclusive())
            }
            _ => None,
        }
    }
}

/// Distinguishes checked source evidence from a relocated semantic candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TupleAtEvidenceOrigin {
    CheckedSource,
    RelocatedCandidate,
}

/// Checked ordinary application evidence, not a native-result certificate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleOperationObservation {
    pub(crate) evidence_origin: TupleAtEvidenceOrigin,
    pub(crate) requires_executable_result: bool,
    pub(crate) call: crate::identity::ExpressionId,
    pub(crate) receiver_expression: crate::identity::ExpressionId,
    pub(crate) key_expression: crate::identity::ExpressionId,
    pub(crate) contract: TupleCallableContract,
    pub(crate) receiver: TypeId,
    pub(crate) key: TupleAtSourceKey,
    pub(crate) key_term: Option<TypeId>,
    pub(crate) result: Option<Observation<TupleObservedResult>>,
    pub(crate) symbolic_result: Option<TupleAtSymbolicResult>,
}

/// Compatibility name for the V61 through V64 integer lookup product.
pub type TupleAtSourceObservation = TupleOperationObservation;

impl TupleOperationObservation {
    /// Transport disposition, not a native-result authorization.
    pub fn evidence_origin(&self) -> TupleAtEvidenceOrigin {
        self.evidence_origin
    }
    /// A published result that requires an exact executable descriptor.
    /// Relocation preserves the obligation, never executable authority.
    pub fn requires_executable_result(&self) -> bool {
        self.requires_executable_result
    }

    pub fn call(&self) -> crate::identity::ExpressionId {
        self.call
    }
    pub fn receiver_expression(&self) -> crate::identity::ExpressionId {
        self.receiver_expression
    }
    pub fn key_expression(&self) -> crate::identity::ExpressionId {
        self.key_expression
    }
    pub fn contract(&self) -> &TupleCallableContract {
        &self.contract
    }
    pub fn receiver(&self) -> TypeId {
        self.receiver
    }
    pub fn key(&self) -> &TupleAtSourceKey {
        &self.key
    }
    pub fn key_term(&self) -> Option<TypeId> {
        self.key_term
    }
    pub fn observed_result(&self) -> Option<&Observation<TupleObservedResult>> {
        self.result.as_ref()
    }
    pub fn is_uninhabited(&self) -> bool {
        matches!(self.result, Some(Observation::Uninhabited))
    }
    pub fn result(&self) -> Option<Observation<&TupleAtResult>> {
        match self.result.as_ref()? {
            Observation::Resolved(TupleObservedResult::Lookup(lookup)) => Some(Observation::Resolved(lookup)),
            Observation::Resolved(TupleObservedResult::Slice(_)) => None,
            Observation::Uninhabited => Some(Observation::Uninhabited),
            Observation::Symbolic => Some(Observation::Symbolic),
        }
    }
    pub fn slice_result(&self) -> Option<Observation<&TupleSliceResult>> {
        match self.result.as_ref()? {
            Observation::Resolved(TupleObservedResult::Slice(slice)) => Some(Observation::Resolved(slice)),
            Observation::Resolved(TupleObservedResult::Lookup(_)) => None,
            Observation::Uninhabited => Some(Observation::Uninhabited),
            Observation::Symbolic => Some(Observation::Symbolic),
        }
    }
    pub fn symbolic_result(&self) -> Option<&TupleAtSymbolicResult> {
        self.symbolic_result.as_ref()
    }

    /// Result recipe roots, without promoting symbolic evidence to concrete
    /// lookup facts. Executable authority is checked separately.
    pub fn recipe_types(&self) -> Option<(TypeId, TypeId)> {
        match self.observed_result() {
            Some(Observation::Resolved(TupleObservedResult::Lookup(result))) => Some((result.payload(), result.result())),
            Some(Observation::Resolved(TupleObservedResult::Slice(result))) => Some((result.result(), result.result())),
            _ => self.symbolic_result().map(|result| (result.payload(), result.result())),
        }
    }

    pub(crate) fn belongs_to(&self, call: crate::identity::ExpressionId, callable: Option<&CallableId>) -> bool {
        self.call == call
            && self.receiver_expression.owner == call.owner
            && self.key_expression.owner == call.owner
            && callable == Some(self.contract.callable())
    }
}

/// Symbolic dependent result rooted in the exact checked Tuple::At member.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleAtSymbolicResult {
    key_term: TypeId,
    payload: TypeId,
    result: TypeId,
}

impl TupleAtSymbolicResult {
    pub fn key_term(&self) -> TypeId {
        self.key_term
    }
    pub fn payload(&self) -> TypeId {
        self.payload
    }
    pub fn result(&self) -> TypeId {
        self.result
    }
}

/// Result data transported across an owner-local semantic artifact boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum RelocatedTupleAtResult {
    Absent,
    Uninhabited,
    Resolved {
        payload: TypeId,
        result: TypeId,
        presence: Presence,
        slot: Option<Slot>,
    },
    Symbolic {
        payload: TypeId,
        result: TypeId,
    },
    Slice {
        result: TypeId,
    },
}

impl TupleOperationObservation {
    /// Recompute an exact lookup or slice candidate against the caller's *current*
    /// semantic authority. A symbolic recomputation may reflect unavailable
    /// upstream inhabitance facts; it is never proof of a concrete result.
    /// This does not authenticate a literal's source or an executable site.
    pub fn replay_exact(
        &self,
        store: &mut TypeStore,
        control: &mut CalculusControl<'_>,
    ) -> Result<Option<Observation<TupleObservedResult>>, crate::types::projection::ProjectionNormalizationResult> {
        match &self.key {
            TupleAtSourceKey::Exact { value, .. }
                if matches!(
                    self.contract.operation(),
                    CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup
                ) =>
            {
                self.contract.form_integer_result(store, self.receiver, &value.to_bigint(), control).map(|obs| {
                    Some(match obs {
                        Observation::Resolved(r) => Observation::Resolved(TupleObservedResult::Lookup(r)),
                        Observation::Uninhabited => Observation::Uninhabited,
                        Observation::Symbolic => Observation::Symbolic,
                    })
                })
            }
            TupleAtSourceKey::ExactSymbol { value, .. }
                if matches!(
                    self.contract.operation(),
                    CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup
                ) =>
            {
                self.contract.form_symbol_result(store, self.receiver, value, control).map(|obs| {
                    Some(match obs {
                        Observation::Resolved(r) => Observation::Resolved(TupleObservedResult::Lookup(r)),
                        Observation::Uninhabited => Observation::Uninhabited,
                        Observation::Symbolic => Observation::Symbolic,
                    })
                })
            }
            (TupleAtSourceKey::ExactRange { .. } | TupleAtSourceKey::RangeConstant { .. }) if self.contract.operation() == CanonicalTupleCallOperation::RangeSlice => {
                let Some(range) = self.key.integral_range() else {
                    return Err(crate::types::projection::ProjectionNormalizationResult::InternalFailure(
                        "Tuple RangeSlice candidate has invalid integral range".into(),
                    ));
                };
                self.contract.form_slice_result(store, self.receiver, Some(range), control).map(|obs| {
                    Some(match obs {
                        Observation::Resolved(r) => Observation::Resolved(TupleObservedResult::Slice(r)),
                        Observation::Uninhabited => Observation::Uninhabited,
                        Observation::Symbolic => Observation::Symbolic,
                    })
                })
            }
            TupleAtSourceKey::Runtime | TupleAtSourceKey::UnavailableStatic
                if self.contract.operation() == CanonicalTupleCallOperation::RangeSlice && self.is_uninhabited() =>
            {
                self.contract.form_slice_result(store, self.receiver, None, control).map(|obs| {
                    Some(match obs {
                        Observation::Resolved(r) => Observation::Resolved(TupleObservedResult::Slice(r)),
                        Observation::Uninhabited => Observation::Uninhabited,
                        Observation::Symbolic => Observation::Symbolic,
                    })
                })
            }
            _ => Ok(None),
        }
    }

    /// Restore semantic evidence, not an executable certificate. The outer
    /// importer also checks the exact current declaration revision when the
    /// complete source-denied dependency prefix has been assembled.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_relocated(
        store: &TypeStore,
        call: crate::identity::ExpressionId,
        receiver_expression: crate::identity::ExpressionId,
        key_expression: crate::identity::ExpressionId,
        callable: CallableId,
        revision: ProductFingerprint,
        operation: CanonicalTupleCallOperation,
        option_origin: Option<TypeId>,
        receiver: TypeId,
        key: TupleAtSourceKey,
        key_term: Option<TypeId>,
        transported: RelocatedTupleAtResult,
        requires_executable_result: bool,
    ) -> Option<Self> {
        use crate::types::type_member::{TypeMemberArgument, TypeMemberDeclarationId};
        let operation_identity_ok = match operation {
            CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup => {
                tuple_operation_identity(&callable) == Some(operation)
            }
            CanonicalTupleCallOperation::RaisingIntegerLookup | CanonicalTupleCallOperation::RaisingSymbolLookup | CanonicalTupleCallOperation::RangeSlice => {
                callable.try_declaration_owner() == Some(&super::universe_declaration(UniverseKey::Tuple))
                    && callable.side == DispatchSide::Instance
                    && callable.selector.base == SelectorBase::Subscript
                    && callable.selector.kind == SelectorKind::SubscriptGet
                    && callable.selector.slots.as_ref() == [SelectorSlot::Positional]
            }
        };
        if !operation_identity_ok
            || revision == ProductFingerprint::ZERO
            || store.try_get(receiver).is_none()
            || !store.is_proper_type(receiver)
            || receiver_expression.owner != call.owner
            || key_expression.owner != call.owner
            || receiver_expression == call
            || key_expression == call
            || receiver_expression == key_expression
        {
            return None;
        }
        let result_abi = match operation {
            CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup => {
                let origin = option_origin?;
                if store.try_get(origin).is_none()
                    || !matches!(store.get(origin), TypeData::Nominal { declaration } if declaration == &super::universe_declaration(UniverseKey::Option))
                {
                    return None;
                }
                TupleResultAbi::SafeOption { origin }
            }
            CanonicalTupleCallOperation::RaisingIntegerLookup | CanonicalTupleCallOperation::RaisingSymbolLookup => {
                if option_origin.is_some() {
                    return None;
                }
                TupleResultAbi::DirectValue
            }
            CanonicalTupleCallOperation::RangeSlice => {
                if option_origin.is_some() {
                    return None;
                }
                TupleResultAbi::TupleSlice
            }
        };
        let valid_range_endpoint = |ep: &TupleRangeEndpoint| {
            store.try_get(ep.term).is_some()
                && store.exact_int_value(ep.term).as_ref() == Some(&ep.value)
                && matches!(
                    ep.origin,
                    TupleAtKeyOrigin::Literal | TupleAtKeyOrigin::SignedLiteral(_) | TupleAtKeyOrigin::ModuleConstant(_)
                )
        };
        match (&key, key_term, operation) {
            (
                TupleAtSourceKey::Exact { value, origin },
                Some(term),
                CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup,
            ) => {
                if store.try_get(term).is_none() || store.exact_int_value(term).as_ref() != Some(value) {
                    return None;
                }
                if matches!(origin, TupleAtKeyOrigin::StaticTerm(source) if *source != term) {
                    return None;
                }
            }
            (
                TupleAtSourceKey::Dependent(term),
                Some(transported),
                CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup,
            ) if *term == transported && store.try_get(*term).is_some() && crate::types::type_member::is_int_value_classified_parameter(store, *term) => {}
            (
                TupleAtSourceKey::ExactSymbol {
                    origin: TupleAtKeyOrigin::Literal | TupleAtKeyOrigin::ModuleConstant(_),
                    ..
                },
                None,
                CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup,
            ) => {}
            (TupleAtSourceKey::RangeConstant { lower_term, upper_term, .. }, None, CanonicalTupleCallOperation::RangeSlice) => {
                let range = key.integral_range()?;
                let agrees = |term: Option<TypeId>, bound: Option<&BigInt>| match (term, bound) {
                    (None, None) => true,
                    (Some(term), Some(bound)) => store.try_get(term).is_some()
                        && store.exact_int_value(term).is_some_and(|value| value.to_bigint() == *bound),
                    _ => false,
                };
                if !agrees(*lower_term, range.lower.as_ref()) || !agrees(*upper_term, range.upper.as_ref()) {
                    return None;
                }
            }
            (TupleAtSourceKey::ExactRange { lower, upper, inclusive }, None, CanonicalTupleCallOperation::RangeSlice) => {
                if *inclusive && upper.is_none() {
                    return None;
                }
                if lower.as_ref().is_some_and(|ep| !valid_range_endpoint(ep)) {
                    return None;
                }
                if upper.as_ref().is_some_and(|ep| !valid_range_endpoint(ep)) {
                    return None;
                }
            }
            (
                TupleAtSourceKey::Runtime | TupleAtSourceKey::UnavailableStatic,
                None,
                CanonicalTupleCallOperation::SafeIntegerLookup
                | CanonicalTupleCallOperation::SafeSymbolLookup
                | CanonicalTupleCallOperation::RaisingIntegerLookup
                | CanonicalTupleCallOperation::RaisingSymbolLookup
                | CanonicalTupleCallOperation::RangeSlice,
            ) => {}
            _ => return None,
        }
        let contract = TupleCallableContract {
            callable,
            operation,
            store: store.id(),
            declaration_revision: revision,
            result_abi,
        };
        let valid_result = |payload: TypeId, result: TypeId| {
            store.try_get(payload).is_some()
                && store.is_proper_type(payload)
                && store.try_get(result).is_some()
                && store.is_proper_type(result)
                && match result_abi {
                    TupleResultAbi::SafeOption { origin } => matches!(store.get(result), TypeData::Applied { origin: actual, arguments }
                        if *actual == origin && arguments.as_ref() == [StaticArgument::Term(payload)]),
                    TupleResultAbi::DirectValue | TupleResultAbi::TupleSlice => payload == result,
                }
        };
        let is_raising = matches!(
            operation,
            CanonicalTupleCallOperation::RaisingIntegerLookup | CanonicalTupleCallOperation::RaisingSymbolLookup
        );
        let (result, symbolic_result) = match (&key, transported) {
            (TupleAtSourceKey::Runtime | TupleAtSourceKey::UnavailableStatic, RelocatedTupleAtResult::Absent) => (None, None),
            (TupleAtSourceKey::Runtime | TupleAtSourceKey::UnavailableStatic, RelocatedTupleAtResult::Uninhabited)
                if operation == CanonicalTupleCallOperation::RangeSlice =>
            {
                (Some(Observation::Uninhabited), None)
            }
            (
                TupleAtSourceKey::Exact { .. } | TupleAtSourceKey::ExactSymbol { .. } | TupleAtSourceKey::ExactRange { .. } | TupleAtSourceKey::RangeConstant { .. },
                RelocatedTupleAtResult::Uninhabited,
            ) => (Some(Observation::Uninhabited), None),
            (TupleAtSourceKey::ExactRange { .. } | TupleAtSourceKey::RangeConstant { .. }, RelocatedTupleAtResult::Slice { result })
                if operation == CanonicalTupleCallOperation::RangeSlice && valid_result(result, result) =>
            {
                let range = key.integral_range()?;
                (
                    Some(Observation::Resolved(TupleObservedResult::Slice(TupleSliceResult {
                        contract: contract.clone(),
                        receiver,
                        range: Some(range),
                        result,
                    }))),
                    None,
                )
            }
            (
                TupleAtSourceKey::Exact { value, .. },
                RelocatedTupleAtResult::Resolved {
                    payload,
                    result,
                    presence,
                    slot,
                },
            ) if valid_result(payload, result)
                && (presence == Presence::Guaranteed || slot.is_none())
                && (!is_raising || presence != Presence::Impossible)
                && (presence != Presence::Impossible || payload == store.never()) =>
            {
                (
                    Some(Observation::Resolved(TupleObservedResult::Lookup(TupleAtResult {
                        contract: contract.clone(),
                        receiver,
                        key: TupleLookupKeyValue::Integer(value.to_bigint()),
                        payload,
                        result,
                        presence,
                        slot,
                    }))),
                    None,
                )
            }
            (
                TupleAtSourceKey::ExactSymbol { value, .. },
                RelocatedTupleAtResult::Resolved {
                    payload,
                    result,
                    presence,
                    slot,
                },
            ) if valid_result(payload, result)
                && (presence == Presence::Guaranteed || slot.is_none())
                && (!is_raising || presence != Presence::Impossible)
                && (presence != Presence::Impossible || payload == store.never()) =>
            {
                (
                    Some(Observation::Resolved(TupleObservedResult::Lookup(TupleAtResult {
                        contract: contract.clone(),
                        receiver,
                        key: TupleLookupKeyValue::Symbol(value.clone()),
                        payload,
                        result,
                        presence,
                        slot,
                    }))),
                    None,
                )
            }
            (TupleAtSourceKey::Exact { .. } | TupleAtSourceKey::Dependent(_), RelocatedTupleAtResult::Symbolic { payload, result })
                if valid_result(payload, result) =>
            {
                let term = key_term?;
                let TypeData::TypeMemberProjection(projection) = store.get(payload) else {
                    return None;
                };
                let selector = TypeMemberSelector::subscript();
                if projection.subject != ProjectionSubject::Type(receiver)
                    || projection.selector != selector
                    || projection.arguments.as_ref() != [TypeMemberArgument::Type(term)]
                    || projection.viewer.is_some()
                    || projection.source_declaration.as_ref() != Some(&TypeMemberDeclarationId::new(super::universe_declaration(UniverseKey::Tuple), selector))
                {
                    return None;
                }
                let exact = matches!(key, TupleAtSourceKey::Exact { .. });
                (
                    exact.then_some(Observation::Symbolic),
                    Some(TupleAtSymbolicResult {
                        key_term: term,
                        payload,
                        result,
                    }),
                )
            }
            _ => return None,
        };
        if requires_executable_result
            && (!matches!(
                key,
                TupleAtSourceKey::Dependent(_)
                    | TupleAtSourceKey::Exact {
                        origin: TupleAtKeyOrigin::Literal | TupleAtKeyOrigin::SignedLiteral(_) | TupleAtKeyOrigin::ModuleConstant(_),
                        ..
                    }
                    | TupleAtSourceKey::ExactSymbol {
                        origin: TupleAtKeyOrigin::Literal | TupleAtKeyOrigin::ModuleConstant(_),
                        ..
                    }
                    | TupleAtSourceKey::ExactRange { .. }
                    | TupleAtSourceKey::RangeConstant { .. }
            ) || !(matches!(result, Some(Observation::Resolved(_))) || symbolic_result.is_some()))
        {
            return None;
        }
        Some(Self {
            evidence_origin: TupleAtEvidenceOrigin::RelocatedCandidate,
            requires_executable_result,
            call,
            receiver_expression,
            key_expression,
            contract,
            receiver,
            key,
            key_term,
            result,
            symbolic_result,
        })
    }
}

impl TupleAtResult {
    pub fn contract(&self) -> &TupleCallableContract {
        &self.contract
    }

    pub fn receiver(&self) -> TypeId {
        self.receiver
    }

    pub fn key(&self) -> &TupleLookupKeyValue {
        &self.key
    }

    pub fn payload(&self) -> TypeId {
        self.payload
    }

    pub fn result(&self) -> TypeId {
        self.result
    }

    pub fn presence(&self) -> Presence {
        self.presence
    }

    pub fn slot(&self) -> Option<Slot> {
        self.slot
    }
}

impl TupleCallableContract {
    pub fn callable(&self) -> &CallableId {
        &self.callable
    }
    pub fn operation(&self) -> CanonicalTupleCallOperation {
        self.operation
    }
    /// Semantic declaration revision, excluding body validation and source movement.
    pub fn declaration_revision(&self) -> ProductFingerprint {
        self.declaration_revision
    }

    /// Check the current exact source contract before consuming a retained candidate.
    /// This does not certify execution or native-result authority.
    pub fn matches_current_declaration(&self, store: &TypeStore, signature: &CallableSemanticSignature) -> bool {
        store.id() == self.store && tuple_callable_contract(store, &self.callable, signature).as_ref() == Some(self)
    }

    pub fn result_abi(&self) -> TupleResultAbi {
        self.result_abi
    }

    pub(crate) fn option_origin(&self) -> Option<TypeId> {
        match self.result_abi {
            TupleResultAbi::SafeOption { origin } => Some(origin),
            TupleResultAbi::DirectValue | TupleResultAbi::TupleSlice => None,
        }
    }

    fn lookup_result(&self, store: &mut TypeStore, payload: TypeId) -> Option<TypeId> {
        match self.result_abi {
            TupleResultAbi::SafeOption { origin } => store.apply_static_form(origin, &[StaticArgument::Term(payload)]).ok(),
            TupleResultAbi::DirectValue => Some(payload),
            TupleResultAbi::TupleSlice => None,
        }
    }

    pub fn key_formal(&self) -> usize {
        0
    }

    /// Computes the observation without publishing an expression result.
    /// Symbolic, uninhabited and terminal outcomes remain distinct.
    pub fn observe_integer(
        &self,
        store: &mut TypeStore,
        receiver: TypeId,
        key: &BigInt,
        control: &mut CalculusControl<'_>,
    ) -> Result<Observation<LookupFacts>, crate::types::projection::ProjectionNormalizationResult> {
        if !matches!(
            self.operation,
            CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup
        ) || store.id() != self.store
            || store.try_get(receiver).is_none()
        {
            return Err(crate::types::projection::ProjectionNormalizationResult::InternalFailure(
                "Tuple integer observation used an incompatible operation or type store".into(),
            ));
        }
        tuple_calculus::lookup(store, receiver, LookupKey::Integer(key), control)
    }

    pub fn observe_symbol(
        &self,
        store: &mut TypeStore,
        receiver: TypeId,
        key: &str,
        control: &mut CalculusControl<'_>,
    ) -> Result<Observation<LookupFacts>, crate::types::projection::ProjectionNormalizationResult> {
        if !matches!(
            self.operation,
            CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup
        ) || store.id() != self.store
            || store.try_get(receiver).is_none()
        {
            return Err(crate::types::projection::ProjectionNormalizationResult::InternalFailure(
                "Tuple Symbol observation used an incompatible operation or type store".into(),
            ));
        }
        tuple_calculus::lookup(store, receiver, LookupKey::Symbol(key), control)
    }

    /// Retain the dependent projection using the exact checked source member.
    /// This is still a candidate, never an ordinary-call result authority.
    pub(crate) fn form_symbolic_integer_result(
        &self,
        store: &mut TypeStore,
        receiver: TypeId,
        key_term: TypeId,
        declarations: &crate::declarations::DeclarationTypeTable,
        member: &crate::db::product::TypeMemberDeclarationProduct,
    ) -> Option<TupleAtSymbolicResult> {
        use crate::types::type_member::{
            IntrinsicTypeOperation, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberDomain, resolve_intrinsic_projection_operation,
            validate_type_member_arguments,
        };
        let selector = TypeMemberSelector::subscript();
        let expected = TypeMemberDeclarationId::new(super::universe_declaration(UniverseKey::Tuple), selector.clone());
        if store.id() != self.store
            || store.try_get(receiver).is_none()
            || store.try_get(key_term).is_none()
            || member.id != expected
            || member.signature.selector != selector
            || member.signature.intrinsic != Some(IntrinsicTypeOperation::TupleAt)
            || member.signature.result_domain != TypeMemberDomain::Kind(KindId::TYPE)
            || member.signature.associated_data.is_some()
        {
            return None;
        }
        let arguments = [TypeMemberArgument::Type(key_term)];
        let subject = ProjectionSubject::Type(receiver);
        validate_type_member_arguments(store, &member.signature, &arguments).ok()?;
        let authority =
            resolve_intrinsic_projection_operation(store, Some(declarations), &subject, &selector, &arguments, Some(&member.id), KindId::TYPE).ok()?;
        if authority.operation != IntrinsicTypeOperation::TupleAt {
            return None;
        }
        let payload = store.type_member_projection(
            TypeLevelProjection {
                subject,
                selector,
                arguments: Box::new(arguments),
                source_declaration: Some(member.id.clone()),
                viewer: None,
            },
            KindId::TYPE,
        );
        let result = self.lookup_result(store, payload)?;
        Some(TupleAtSymbolicResult { key_term, payload, result })
    }

    /// Form the precise `Option<At<I>>` type from an authoritative lookup.
    /// This candidate must not be published until its runtime recipe is
    /// authenticated and the application has passed its other checks.
    pub fn form_integer_result(
        &self,
        store: &mut TypeStore,
        receiver: TypeId,
        key: &BigInt,
        control: &mut CalculusControl<'_>,
    ) -> Result<Observation<TupleAtResult>, crate::types::projection::ProjectionNormalizationResult> {
        let facts = match self.observe_integer(store, receiver, key, control)? {
            Observation::Resolved(facts) => facts,
            Observation::Uninhabited => return Ok(Observation::Uninhabited),
            Observation::Symbolic => return Ok(Observation::Symbolic),
        };
        let result = self
            .lookup_result(store, facts.payload)
            .ok_or_else(|| crate::types::projection::ProjectionNormalizationResult::InternalFailure("invalid canonical Tuple lookup result contract".into()))?;
        Ok(Observation::Resolved(TupleAtResult {
            contract: self.clone(),
            receiver,
            key: TupleLookupKeyValue::Integer(key.clone()),
            payload: facts.payload,
            result,
            presence: facts.presence,
            slot: facts.slot,
        }))
    }

    pub fn form_slice_result(
        &self,
        store: &mut TypeStore,
        receiver: TypeId,
        range: Option<IntegralRange>,
        control: &mut CalculusControl<'_>,
    ) -> Result<Observation<TupleSliceResult>, crate::types::projection::ProjectionNormalizationResult> {
        if self.operation != CanonicalTupleCallOperation::RangeSlice
            || self.result_abi != TupleResultAbi::TupleSlice
            || store.id() != self.store
            || store.try_get(receiver).is_none()
        {
            return Err(crate::types::projection::ProjectionNormalizationResult::InternalFailure(
                "Tuple slice observation used an incompatible operation or type store".into(),
            ));
        }
        let sliced = match tuple_calculus::slice(store, receiver, range.as_ref(), control)? {
            Observation::Resolved(result) => result,
            Observation::Uninhabited => return Ok(Observation::Uninhabited),
            Observation::Symbolic => return Ok(Observation::Symbolic),
        };
        Ok(Observation::Resolved(TupleSliceResult {
            contract: self.clone(),
            receiver,
            range,
            result: sliced,
        }))
    }

    pub fn form_symbol_result(
        &self,
        store: &mut TypeStore,
        receiver: TypeId,
        key: &str,
        control: &mut CalculusControl<'_>,
    ) -> Result<Observation<TupleAtResult>, crate::types::projection::ProjectionNormalizationResult> {
        let facts = match self.observe_symbol(store, receiver, key, control)? {
            Observation::Resolved(facts) => facts,
            Observation::Uninhabited => return Ok(Observation::Uninhabited),
            Observation::Symbolic => return Ok(Observation::Symbolic),
        };
        let result = self.lookup_result(store, facts.payload).ok_or_else(|| {
            crate::types::projection::ProjectionNormalizationResult::InternalFailure("invalid canonical Tuple Symbol lookup result contract".into())
        })?;
        Ok(Observation::Resolved(TupleAtResult {
            contract: self.clone(),
            receiver,
            key: TupleLookupKeyValue::Symbol(key.into()),
            payload: facts.payload,
            result,
            presence: facts.presence,
            slot: facts.slot,
        }))
    }
}

/// Cheap candidate filters, not signature or execution certificates.
pub(crate) fn is_tuple_at_identity(selected: &CallableId) -> bool {
    tuple_operation_identity(selected) == Some(CanonicalTupleCallOperation::SafeIntegerLookup)
}

pub(crate) fn is_tuple_get_identity(selected: &CallableId) -> bool {
    tuple_operation_identity(selected) == Some(CanonicalTupleCallOperation::SafeSymbolLookup)
}

pub(crate) fn tuple_operation_identity(selected: &CallableId) -> Option<CanonicalTupleCallOperation> {
    if selected.try_declaration_owner() != Some(&super::universe_declaration(UniverseKey::Tuple))
        || !selected.local.is_primary()
        || selected.side != DispatchSide::Instance
        || selected.selector.kind != SelectorKind::Method
        || selected.selector.slots.as_ref() != [SelectorSlot::Positional]
    {
        return None;
    }
    match &selected.selector.base {
        SelectorBase::Named(name) if name == "at" => Some(CanonicalTupleCallOperation::SafeIntegerLookup),
        SelectorBase::Named(name) if name == "get" => Some(CanonicalTupleCallOperation::SafeSymbolLookup),
        _ => None,
    }
}

fn canonical_tuple_receiver_subject(store: &TypeStore, tuple: &crate::identity::DeclarationId, subject: TypeId) -> bool {
    match store.try_get(subject) {
        Some(TypeData::SelfType(term)) => term.owner == *tuple && term.side == DispatchSide::Instance && term.role == SelfRole::InstanceType,
        Some(TypeData::TupleFromPacks { positionals, labeled }) => store
            .canonical_complete_pack_subject(*positionals, *labeled)
            .and_then(|complete| match store.get(complete) {
                TypeData::Parameter(parameter) => store.try_type_parameter(*parameter),
                _ => None,
            })
            .is_some_and(|parameter| {
                parameter.owner == TypeParameterOwner::Declaration(tuple.clone())
                    && parameter.index == 0
                    && parameter.kind == KindId::COMPLETE_TYPE_PACK
                    && parameter.mode == GenericParameterMode::CompletePack
            }),
        _ => false,
    }
}

fn canonical_tuple_lookup_payload(store: &TypeStore, tuple: &crate::identity::DeclarationId, operation: CanonicalTupleCallOperation, payload: TypeId) -> bool {
    let Some(TypeData::TypeMemberProjection(projection)) = store.try_get(payload) else {
        return false;
    };
    let element = TypeMemberSelector::named("Element");
    if projection.selector != element
        || !projection.arguments.is_empty()
        || projection.source_declaration.as_ref() != Some(&crate::types::type_member::TypeMemberDeclarationId::new(tuple.clone(), element))
    {
        return false;
    }
    let ProjectionSubject::Type(subject) = projection.subject else { return false };
    match operation {
        CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup => {
            canonical_tuple_receiver_subject(store, tuple, subject)
        }
        CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup => {
            let Some(TypeData::TupleFromPacks { positionals, labeled }) = store.try_get(subject) else {
                return false;
            };
            if !matches!(store.try_get(*positionals), Some(TypeData::TypePack(elements)) if elements.is_empty()) {
                return false;
            }
            let Some(TypeData::TypeMemberProjection(labeled)) = store.try_get(*labeled) else {
                return false;
            };
            let selector = TypeMemberSelector::named("Labeled");
            if !crate::types::store::is_complete_pack_lane_projection(labeled, &selector) {
                return false;
            }
            let ProjectionSubject::Type(complete) = labeled.subject else { return false };
            let Some(TypeData::Parameter(id)) = store.try_get(complete) else {
                return false;
            };
            store.try_type_parameter(*id).is_some_and(|parameter| {
                parameter.owner == TypeParameterOwner::Declaration(tuple.clone())
                    && parameter.index == 0
                    && parameter.kind == KindId::COMPLETE_TYPE_PACK
                    && parameter.mode == GenericParameterMode::CompletePack
            })
        }
        CanonicalTupleCallOperation::RangeSlice => false,
    }
}

fn canonical_tuple_slice_result(store: &TypeStore, tuple: &crate::identity::DeclarationId, result: TypeId) -> bool {
    use crate::types::store::AnonymousTupleRemainder;
    let (pos_rest, lab_rest) = match store.try_get(result) {
        Some(TypeData::Tuple(t)) if t.elements.is_empty() => {
            let (AnonymousTupleRemainder::Typed(pos_rest), AnonymousTupleRemainder::Typed(lab_rest)) = (t.positional_remainder, t.labeled_remainder) else {
                return false;
            };
            (pos_rest, lab_rest)
        }
        Some(TypeData::TupleFromPacks { positionals, labeled }) => {
            let Some(TypeData::OpenTypePack {
                fixed: pos_fixed,
                remainder: AnonymousTupleRemainder::Typed(pos_rest),
            }) = store.try_get(*positionals)
            else {
                return false;
            };
            let Some(TypeData::OpenLabeledTypePack {
                fixed: lab_fixed,
                remainder: AnonymousTupleRemainder::Typed(lab_rest),
            }) = store.try_get(*labeled)
            else {
                return false;
            };
            if !pos_fixed.is_empty() || !lab_fixed.is_empty() {
                return false;
            }
            (*pos_rest, *lab_rest)
        }
        _ => return false,
    };
    let (Some(TypeData::TypeMemberProjection(pos_proj)), Some(TypeData::TypeMemberProjection(lab_proj))) = (store.try_get(pos_rest), store.try_get(lab_rest))
    else {
        return false;
    };
    let element = TypeMemberSelector::named("Element");
    let element_id = crate::types::type_member::TypeMemberDeclarationId::new(tuple.clone(), element.clone());
    if pos_proj.selector != element
        || !pos_proj.arguments.is_empty()
        || pos_proj.source_declaration.as_ref() != Some(&element_id)
        || lab_proj.selector != element
        || !lab_proj.arguments.is_empty()
        || lab_proj.source_declaration.as_ref() != Some(&element_id)
    {
        return false;
    }
    let (ProjectionSubject::Type(pos_subj), ProjectionSubject::Type(lab_subj)) = (&pos_proj.subject, &lab_proj.subject) else {
        return false;
    };
    let check_pack_param = |ty| {
        matches!(store.try_get(ty), Some(TypeData::Parameter(id)) if store.try_type_parameter(*id).is_some_and(|parameter| {
            parameter.owner == TypeParameterOwner::Declaration(tuple.clone())
                && parameter.index == 0
                && parameter.kind == KindId::COMPLETE_TYPE_PACK
                && parameter.mode == GenericParameterMode::CompletePack
        }))
    };
    let check_lane_subject = |subj: TypeId, is_labeled: bool| -> bool {
        let lane_name = if is_labeled { "Labeled" } else { "Positionals" };
        let lane_sel = TypeMemberSelector::named(lane_name);
        match store.try_get(subj) {
            Some(TypeData::TupleFromPacks { positionals, labeled }) => {
                let empty_ok = if is_labeled {
                    matches!(store.try_get(*positionals), Some(TypeData::TypePack(items)) if items.is_empty())
                } else {
                    matches!(store.try_get(*labeled), Some(TypeData::LabeledTypePack(items)) if items.is_empty())
                };
                if !empty_ok {
                    return false;
                }
                let active = if is_labeled { *labeled } else { *positionals };
                let Some(TypeData::TypeMemberProjection(lane_proj)) = store.try_get(active) else {
                    return false;
                };
                if !crate::types::store::is_complete_pack_lane_projection(lane_proj, &lane_sel) {
                    return false;
                }
                matches!(lane_proj.subject, ProjectionSubject::Type(c) if check_pack_param(c))
            }
            Some(TypeData::TypeMemberProjection(lane_proj)) => {
                let lane_decl = crate::types::type_member::TypeMemberDeclarationId::new(tuple.clone(), lane_sel.clone());
                lane_proj.selector == lane_sel
                    && lane_proj.arguments.is_empty()
                    && lane_proj.source_declaration.as_ref().is_none_or(|s| s == &lane_decl)
                    && matches!(lane_proj.subject, ProjectionSubject::Type(owner) if canonical_tuple_receiver_subject(store, tuple, owner))
            }
            _ => false,
        }
    };
    check_lane_subject(*pos_subj, false) && check_lane_subject(*lab_subj, true)
}

/// Authenticate an exact selected canonical Tuple safe-lookup source contract.
///
/// `selected` must come from ordinary exact dispatch after access and route
/// selection; callers must not pass an entry-level or erased callable. An
/// independently checked native result recipe is still required before any
/// observation can narrow the published return.
pub fn tuple_callable_contract(store: &TypeStore, selected: &CallableId, signature: &CallableSemanticSignature) -> Option<TupleCallableContract> {
    use telos_native_meta::{NativeDispatch, NativeSignatureMode};

    let tuple = super::universe_declaration(UniverseKey::Tuple);
    if signature.callable != *selected
        || signature.owner != tuple
        || signature.side != selected.side
        || signature.selector != selected.selector
        || selected.side != DispatchSide::Instance
        || signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty())
        || signature.parameters.len() != 1
    {
        return None;
    }

    let operation = if let Some(operation) = tuple_operation_identity(selected) {
        operation
    } else {
        if selected.selector.base != SelectorBase::Subscript
            || selected.selector.kind != SelectorKind::SubscriptGet
            || selected.selector.slots.as_ref() != [SelectorSlot::Positional]
            || signature.implementation != ImplementationKind::Native
        {
            return None;
        }
        let native_id = signature.native_id?;
        let record = telos_native_surface::NATIVE_SURFACES.iter().find(|record| record.id() == native_id)?;
        if record.owner() != UniverseKey::Tuple
            || record.side() != NativeDispatch::Instance
            || record.selector() != "[_]"
            || record.surface.signature_mode != NativeSignatureMode::Exact
        {
            return None;
        }
        match record.surface.key.arm {
            "Int" => CanonicalTupleCallOperation::RaisingIntegerLookup,
            "Symbol" => CanonicalTupleCallOperation::RaisingSymbolLookup,
            "Range" => CanonicalTupleCallOperation::RangeSlice,
            _ => return None,
        }
    };

    if matches!(
        operation,
        CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup
    ) && !matches!(signature.implementation, ImplementationKind::Telos | ImplementationKind::Native)
    {
        return None;
    }

    let parameter = &signature.parameters[0];
    if parameter.id.callable != *selected || parameter.id.index != 0 || parameter.external_label.is_some() || parameter.rest != RestMode::None {
        return None;
    }
    let ParameterContract::Fixed(fact) = &parameter.contract else { return None };
    let expected_key = super::universe_declaration(match operation {
        CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup => UniverseKey::Int,
        CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup => UniverseKey::Symbol,
        CanonicalTupleCallOperation::RangeSlice => UniverseKey::Range,
    });
    let ty = fact.canonical_type()?;
    if parameter.declared_type != *fact
        || !matches!(fact.basis, DeclaredTypeBasis::SourceAnnotation | DeclaredTypeBasis::NativeSignature)
        || !matches!(
            signature.declared_return.basis,
            DeclaredTypeBasis::SourceAnnotation | DeclaredTypeBasis::NativeSignature
        )
        || store.try_get(ty).is_none()
        || store.kind_of(ty) != KindId::TYPE
        || store.nominal_origin_declaration(ty) != Some(&expected_key)
        || !matches!(store.get(ty), TypeData::Nominal { .. })
    {
        return None;
    }

    let declared_result = signature.declared_return.canonical_type()?;
    if store.try_get(declared_result).is_none() || store.kind_of(declared_result) != KindId::TYPE {
        return None;
    }
    let result_abi = match operation {
        CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup => {
            let TypeData::Applied { origin, arguments } = store.get(declared_result) else {
                return None;
            };
            if store.try_get(*origin).is_none() || store.nominal_origin_declaration(*origin) != Some(&super::universe_declaration(UniverseKey::Option)) {
                return None;
            }
            let [StaticArgument::Term(payload)] = arguments.as_ref() else { return None };
            if store.try_get(*payload).is_none()
                || store.kind_of(*payload) != KindId::TYPE
                || !canonical_tuple_lookup_payload(store, &tuple, operation, *payload)
            {
                return None;
            }
            TupleResultAbi::SafeOption { origin: *origin }
        }
        CanonicalTupleCallOperation::RaisingIntegerLookup | CanonicalTupleCallOperation::RaisingSymbolLookup => {
            if !canonical_tuple_lookup_payload(store, &tuple, operation, declared_result) {
                return None;
            }
            TupleResultAbi::DirectValue
        }
        CanonicalTupleCallOperation::RangeSlice => {
            if !canonical_tuple_slice_result(store, &tuple, declared_result) {
                return None;
            }
            TupleResultAbi::TupleSlice
        }
    };

    Some(TupleCallableContract {
        callable: selected.clone(),
        operation,
        store: store.id(),
        declaration_revision: callable_declaration_contract_product_fingerprint(&signature.declaration_contract(), store),
        result_abi,
    })
}

pub(crate) fn tuple_selected_route_contract(
    store: &TypeStore,
    entry: &CallableId,
    entry_signature: &CallableSemanticSignature,
    selected: &crate::dispatch::CallableSignature,
) -> Option<TupleCallableContract> {
    use telos_native_meta::{NativeDispatch, NativeSignatureMode};

    let tuple = super::universe_declaration(UniverseKey::Tuple);
    if entry.try_declaration_owner() != Some(&tuple)
        || entry.side != DispatchSide::Instance
        || entry.selector.base != SelectorBase::Subscript
        || entry.selector.kind != SelectorKind::SubscriptGet
        || entry.selector.slots.as_ref() != [SelectorSlot::Positional]
        || entry_signature.callable != *entry
        || entry_signature.owner != tuple
        || entry_signature.selector != entry.selector
        || selected.selector != entry.selector
        || selected.parameters.len() != 1
        || selected.generics.as_ref().is_some_and(|g| !g.parameters.is_empty())
    {
        return None;
    }

    let parameter = &selected.parameters[0];
    if parameter.external_label.is_some() || parameter.rest != RestMode::None {
        return None;
    }
    let key_type = parameter.ty.ty()?;
    let (operation, arm) = if store.nominal_origin_declaration(key_type) == Some(&super::universe_declaration(UniverseKey::Int))
        && matches!(store.get(key_type), TypeData::Nominal { .. })
    {
        (CanonicalTupleCallOperation::RaisingIntegerLookup, "Int")
    } else if store.nominal_origin_declaration(key_type) == Some(&super::universe_declaration(UniverseKey::Symbol))
        && matches!(store.get(key_type), TypeData::Nominal { .. })
    {
        (CanonicalTupleCallOperation::RaisingSymbolLookup, "Symbol")
    } else if store.nominal_origin_declaration(key_type) == Some(&super::universe_declaration(UniverseKey::Range))
        && matches!(store.get(key_type), TypeData::Nominal { .. })
    {
        (CanonicalTupleCallOperation::RangeSlice, "Range")
    } else {
        return None;
    };

    let native = telos_native_surface::NATIVE_SURFACES.iter().find(|record| {
        record.owner() == UniverseKey::Tuple
            && record.side() == NativeDispatch::Instance
            && record.selector() == "[_]"
            && record.surface.key.arm == arm
            && record.surface.signature_mode == NativeSignatureMode::Exact
    })?;
    // Requiring the unique current catalog row makes the route-arm contract
    // catalog-scoped even though catalog-owned route arms share the source
    // entry callable identity.
    if telos_native_surface::NATIVE_SURFACES
        .iter()
        .filter(|record| {
            record.owner() == UniverseKey::Tuple && record.side() == NativeDispatch::Instance && record.selector() == "[_]" && record.surface.key.arm == arm
        })
        .count()
        != 1
    {
        return None;
    }
    let _native_id = native.id();

    let result = selected.return_type.ty()?;
    let result_abi = if store.kind_of(result) != KindId::TYPE {
        return None;
    } else if operation == CanonicalTupleCallOperation::RangeSlice {
        if !canonical_tuple_slice_result(store, &tuple, result) {
            return None;
        }
        TupleResultAbi::TupleSlice
    } else {
        if !canonical_tuple_lookup_payload(store, &tuple, operation, result) {
            return None;
        }
        TupleResultAbi::DirectValue
    };

    Some(TupleCallableContract {
        callable: entry.clone(),
        operation,
        store: store.id(),
        declaration_revision: callable_declaration_contract_product_fingerprint(&entry_signature.declaration_contract(), store),
        result_abi,
    })
}

/// Whether this local semantic world contains a Tuple lookup observation.
/// Artifact admission uses this to request the already authenticated prefix;
/// no executable row is allowed to invent that prefix authority.
pub fn has_tuple_at_observations(snapshot: &crate::SemanticSnapshot) -> bool {
    snapshot
        .executable_analyses()
        .any(|(_, analysis)| analysis.expressions.values().any(|expression| expression.tuple_at_source_observation.is_some()))
}

/// Revalidate all local V61 candidates against the current authenticated
/// declaration and inhabitance prefix. This is a semantic admission check,
/// not an executable certificate: literal producers and control flow still
/// require executable site validation. No candidate is promoted here.
pub fn validate_tuple_at_observation_prefix(
    local: &crate::SemanticSnapshot,
    prefix: &crate::SemanticSnapshot,
    budget: &mut crate::types::outcome::QueryBudget,
    cancel: &crate::types::outcome::CancellationToken,
) -> Result<(), String> {
    use crate::checker::analysis::{CallableBindingOrigin, SemanticDependency};
    use crate::checker::causal::CausalInvalidity;
    use crate::static_value::StaticValueData;
    use crate::types::tuple_calculus::InhabitanceAuthority;
    use telos_native_meta::{NativeAnchorPolicy, NativeDispatch, NativeSignatureMode, PrimitiveAbi};

    validate_tuple_at_publication_obligations(local)?;
    if !has_tuple_at_observations(local) {
        return Ok(());
    }
    if local.store.id() != prefix.store.id() {
        return Err("Tuple at observation prefix uses a different type-store lineage".into());
    }
    let mut store = (*prefix.store).clone();
    let observe = |_: &crate::identity::DeclarationId, _: bool| {};
    let authority = InhabitanceAuthority {
        declarations: &prefix.declarations,
        hierarchy: prefix.hierarchy.as_ref(),
        enums: Some(&prefix.enum_semantics),
        data: Some(&prefix.data_semantics),
        observe: &observe,
        observe_missing: None,
    };
    let mut control = CalculusControl {
        budget,
        cancel,
        authority: Some(authority),
    };
    for (owner, analysis) in local.executable_analyses() {
        for expression in analysis.expressions.values() {
            let Some(candidate) = &expression.tuple_at_source_observation else {
                continue;
            };
            let fail = |reason: &str| format!("Tuple at candidate in {owner:?}, expression {:?}: {reason}", expression.id);
            if !candidate.belongs_to(expression.id, expression.callable.as_ref())
                || !expression.status.is_ready()
                || expression.causal_invalidity != CausalInvalidity::Clean
            {
                return Err(fail("call identity or status is inconsistent"));
            }
            let contract = candidate.contract();
            let (selector, arm, key_owner, abi, sig_mode) = match contract.operation() {
                CanonicalTupleCallOperation::SafeIntegerLookup => ("at(_)", "", UniverseKey::Int, PrimitiveAbi::Shape, NativeSignatureMode::AbiErased),
                CanonicalTupleCallOperation::SafeSymbolLookup => ("get(_)", "", UniverseKey::Symbol, PrimitiveAbi::Shape, NativeSignatureMode::AbiErased),
                CanonicalTupleCallOperation::RaisingIntegerLookup => ("[_]", "Int", UniverseKey::Int, PrimitiveAbi::Value, NativeSignatureMode::Exact),
                CanonicalTupleCallOperation::RaisingSymbolLookup => ("[_]", "Symbol", UniverseKey::Symbol, PrimitiveAbi::Value, NativeSignatureMode::Exact),
                CanonicalTupleCallOperation::RangeSlice => ("[_]", "Range", UniverseKey::Range, PrimitiveAbi::Value, NativeSignatureMode::Exact),
            };
            let row = telos_native_surface::NATIVE_SURFACES
                .iter()
                .find(|row| {
                    row.owner() == UniverseKey::Tuple
                        && row.side() == NativeDispatch::Instance
                        && row.selector() == selector
                        && row.surface.key.arm == arm
                        && row.abi == abi
                        && row.anchor() == NativeAnchorPolicy::Required
                        && row.surface.signature_mode == sig_mode
                })
                .ok_or_else(|| fail("canonical Tuple lookup native ABI is unavailable"))?;
            let signature = prefix
                .callable_signatures
                .get(contract.callable())
                .ok_or_else(|| fail("current canonical declaration is absent from prefix"))?;
            if signature.implementation != ImplementationKind::Native
                || signature.native_id != Some(row.id())
                || !contract.matches_current_declaration(&store, signature)
            {
                return Err(fail("current native arm or declaration revision disagrees"));
            }
            let receiver = analysis
                .expressions
                .get(&candidate.receiver_expression())
                .ok_or_else(|| fail("checked receiver expression is absent"))?;
            let key = analysis
                .expressions
                .get(&candidate.key_expression())
                .ok_or_else(|| fail("checked key expression is absent"))?;
            if !receiver.status.is_ready()
                || receiver.causal_invalidity != CausalInvalidity::Clean
                || receiver.knowledge.ty() != Some(candidate.receiver())
                || !key.status.is_ready()
                || key.causal_invalidity != CausalInvalidity::Clean
                || !key.knowledge.ty().is_some_and(|ty| {
                    matches!(store.try_get(ty), Some(TypeData::Nominal { declaration })
                    if declaration == &super::universe_declaration(key_owner))
                })
            {
                return Err(fail("checked operand facts disagree"));
            }
            if candidate.requires_executable_result() {
                let (_, payload, result) =
                    tuple_at_literal_profile(&store, candidate).ok_or_else(|| fail("mandatory Tuple at result is outside literal receiver profile"))?;
                let caller = local.callable_signatures.get(owner);
                let binding = receiver.binding_read.and_then(|id| analysis.bindings.get(&id));
                if let Some(symbolic) = candidate.symbolic_result() {
                    let member_id = crate::types::type_member::TypeMemberDeclarationId::new(
                        super::universe_declaration(UniverseKey::Tuple),
                        TypeMemberSelector::subscript(),
                    );
                    let member = prefix
                        .type_member_declarations
                        .get(&member_id)
                        .ok_or_else(|| fail("canonical Tuple At member is absent from prefix"))?;
                    let replay = contract
                        .form_symbolic_integer_result(&mut store, candidate.receiver(), symbolic.key_term(), &prefix.declarations, member)
                        .ok_or_else(|| fail("mandatory symbolic Tuple At member no longer admits projection"))?;
                    if replay != *symbolic {
                        return Err(fail("mandatory symbolic Tuple result disagrees with prefix replay"));
                    }
                }
                if !tuple_lookup_requires_checked_result(&store, candidate, payload)
                    || tuple_at_literal_body_profile(
                        &store,
                        candidate,
                        receiver,
                        key,
                        binding,
                        owner,
                        caller,
                        &local.declarations,
                        local.callable_definitions.get(owner),
                    )
                    .is_none()
                    || expression.knowledge.ty() != Some(result)
                {
                    return Err(fail("mandatory Tuple at result profile or publication disagrees"));
                }
            }
            // A direct module declaration is body-local; a read seeded into
            // another body is ModuleValue. Prove the former via the published
            // source owner and binding identity, never via its spelling.
            let exact_constant_binding = |expr: &crate::checker::analysis::ExpressionAnalysis, id: &crate::static_constant::StaticConstantId| {
                let Some(binding) = expr.binding_read else { return false };
                match analysis.binding_origins.get(&binding) {
                    Some(CallableBindingOrigin::ModuleValue { symbol, .. }) => symbol == &id.0,
                    Some(CallableBindingOrigin::BodyLocal) => local.module_static_binding(&id.0).is_some_and(|fact| {
                        fact.source_body == *owner
                            && fact.source_binding == binding
                            && fact.phase == crate::module_bindings::ModuleBindingPhase::StaticConstant
                            && !fact.state.mutable
                            && analysis.bindings.get(&binding) == Some(&fact.state)
                    }),
                    None => false,
                }
            };
            let exact_key = match candidate.key() {
                TupleAtSourceKey::Exact { value, origin } => {
                    match origin {
                        TupleAtKeyOrigin::ModuleConstant(id) => {
                            let exact_binding = exact_constant_binding(key, id);
                            if !exact_binding || !analysis.semantic_dependencies.contains(&SemanticDependency::StaticConstant(id.clone())) {
                                return Err(fail("constant key has no exact binding/dependency"));
                            }
                            let product = prefix.static_constant(id).ok_or_else(|| fail("constant key owner is absent from prefix"))?;
                            let actual = product
                                .value()
                                .filter(|_| product.is_successful())
                                .and_then(|reference| prefix.static_values.get(reference).ok());
                            if product.id() != id || !matches!(actual, Some(StaticValueData::Int(actual)) if actual == value) {
                                return Err(fail("constant key value disagrees with current prefix"));
                            }
                        }
                        TupleAtKeyOrigin::SignedLiteral(callable) => {
                            // The semantic import validates the unary selector shape.
                            // Reacquire the current exact native identity as well.
                            let unary_row =
                                telos_native_surface::find_native_surface(UniverseKey::Number, NativeDispatch::Instance, &callable.selector.encode());
                            if callable.try_declaration_owner() != Some(&super::universe_declaration(UniverseKey::Number))
                                || !callable.local.is_primary()
                                || callable.side != DispatchSide::Instance
                                || !unary_row.is_some_and(|row| {
                                    prefix.callable_signatures.get(callable).is_some_and(|sig| {
                                        sig.callable == *callable
                                            && sig.implementation == ImplementationKind::Native
                                            && sig.native_id == Some(row.id())
                                            && sig.parameters.is_empty()
                                    })
                                })
                            {
                                return Err(fail("signed key native declaration disagrees"));
                            }
                        }
                        _ => {}
                    }
                    true
                }
                TupleAtSourceKey::ExactSymbol { value, origin } => {
                    if let TupleAtKeyOrigin::ModuleConstant(id) = origin {
                        let exact_binding = exact_constant_binding(key, id);
                        if !exact_binding || !analysis.semantic_dependencies.contains(&SemanticDependency::StaticConstant(id.clone())) {
                            return Err(fail("constant Symbol key has no exact binding/dependency"));
                        }
                        let product = prefix
                            .static_constant(id)
                            .ok_or_else(|| fail("constant Symbol key owner is absent from prefix"))?;
                        let actual = product
                            .value()
                            .filter(|_| product.is_successful())
                            .and_then(|reference| prefix.static_values.get(reference).ok());
                        let same_symbol = matches!(actual, Some(StaticValueData::Symbol(actual))
                            if prefix.static_values.get_symbol(*actual) == Some(value.as_ref()));
                        if product.id() != id || !same_symbol {
                            return Err(fail("constant Symbol key value disagrees with current prefix"));
                        }
                    }
                    true
                }
                TupleAtSourceKey::RangeConstant { id, value, .. } => {
                    if !exact_constant_binding(key, id) || !analysis.semantic_dependencies.contains(&SemanticDependency::StaticConstant(id.clone())) {
                        return Err(fail("constant Range key has no exact binding/dependency"));
                    }
                    let product = prefix.static_constant(id).ok_or_else(|| fail("constant Range key owner is absent from prefix"))?;
                    let actual = product.value()
                        .filter(|_| product.is_authoritative_reduced_leaf(id))
                        .and_then(|reference| prefix.static_values.get(reference).ok());
                    if !matches!(actual, Some(StaticValueData::Range(actual)) if actual == value) {
                        return Err(fail("constant Range key value disagrees with current prefix"));
                    }
                    true
                }
                TupleAtSourceKey::ExactRange { lower, upper, .. } => {
                    for endpoint in [lower.as_ref(), upper.as_ref()].into_iter().flatten() {
                        match &endpoint.origin {
                            TupleAtKeyOrigin::ModuleConstant(id) => {
                                let has_binding = analysis.expressions.values().any(|child| {
                                    child.id != key.id
                                        && child.status.is_ready()
                                        && child.causal_invalidity == CausalInvalidity::Clean
                                        && child.range.start >= key.range.start
                                        && child.range.end <= key.range.end
                                        && child.range != key.range
                                        && exact_constant_binding(child, id)
                                });
                                if !has_binding || !analysis.semantic_dependencies.contains(&SemanticDependency::StaticConstant(id.clone())) {
                                    return Err(fail("constant Range endpoint has no exact binding/dependency"));
                                }
                                let product = prefix
                                    .static_constant(id)
                                    .ok_or_else(|| fail("constant Range endpoint owner is absent from prefix"))?;
                                let actual = product
                                    .value()
                                    .filter(|_| product.is_successful())
                                    .and_then(|reference| prefix.static_values.get(reference).ok());
                                if product.id() != id || !matches!(actual, Some(StaticValueData::Int(actual)) if actual == &endpoint.value) {
                                    return Err(fail("constant Range endpoint value disagrees with current prefix"));
                                }
                            }
                            TupleAtKeyOrigin::SignedLiteral(callable) => {
                                let unary_row =
                                    telos_native_surface::find_native_surface(UniverseKey::Number, NativeDispatch::Instance, &callable.selector.encode());
                                let has_child = analysis.expressions.values().any(|child| {
                                    child.id != key.id
                                        && child.status.is_ready()
                                        && child.causal_invalidity == CausalInvalidity::Clean
                                        && child.range.start >= key.range.start
                                        && child.range.end <= key.range.end
                                        && child.range != key.range
                                        && child.callable.as_ref() == Some(callable)
                                        && child.binding_read.is_none()
                                });
                                if !has_child
                                    || callable.try_declaration_owner() != Some(&super::universe_declaration(UniverseKey::Number))
                                    || !callable.local.is_primary()
                                    || callable.side != DispatchSide::Instance
                                    || !unary_row.is_some_and(|row| {
                                        prefix.callable_signatures.get(callable).is_some_and(|sig| {
                                            sig.callable == *callable
                                                && sig.implementation == ImplementationKind::Native
                                                && sig.native_id == Some(row.id())
                                                && sig.parameters.is_empty()
                                        })
                                    })
                                {
                                    return Err(fail("signed Range endpoint native declaration disagrees"));
                                }
                            }
                            TupleAtKeyOrigin::Literal => {}
                            TupleAtKeyOrigin::StaticTerm(_) => {
                                return Err(fail("unsupported static term origin on Range endpoint"));
                            }
                        }
                    }
                    true
                }
                TupleAtSourceKey::Runtime | TupleAtSourceKey::UnavailableStatic
                    if contract.operation() == CanonicalTupleCallOperation::RangeSlice && candidate.is_uninhabited() =>
                {
                    true
                }
                _ => false,
            };
            if exact_key {
                let replay = candidate
                    .replay_exact(&mut store, &mut control)
                    .map_err(|error| fail(&format!("prefix lookup replay failed: {error:?}")))?;
                match (replay.as_ref(), candidate.observed_result()) {
                    (Some(Observation::Resolved(actual)), Some(Observation::Resolved(retained))) if actual == retained => {}
                    (Some(Observation::Uninhabited), Some(Observation::Uninhabited)) => {}
                    // Conservative symbolic evidence is not promoted, even if
                    // the current prefix can now resolve it.
                    (_, Some(Observation::Symbolic)) => {}
                    _ => return Err(fail("retained concrete lookup contradicts or lacks complete prefix replay")),
                }
            }
        }
    }
    Ok(())
}

// A signed literal is proved by the selected native operation on the
// literal magnitude. Its ordinary return evidence remains assumed. The
// source checker and prefix replay both authenticate the native ID.
fn exact_key_producer(observation: &TupleAtSourceObservation, key: &crate::checker::analysis::ExpressionAnalysis) -> bool {
    use crate::types::evidence::EvidenceOrigin;
    if !key.status.is_ready() || key.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
        return false;
    }
    match observation.key() {
        TupleAtSourceKey::Exact {
            origin: TupleAtKeyOrigin::SignedLiteral(op),
            ..
        } => {
            key.callable.as_ref() == Some(op)
                && key.binding_read.is_none()
                && key.knowledge.origin() == Some(EvidenceOrigin::NativeSignature)
                && op.try_declaration_owner() == Some(&super::universe_declaration(UniverseKey::Number))
                && op.local.is_primary()
                && op.side == DispatchSide::Instance
        }
        // The source classifier authenticated the selected module binding and
        // its authoritative reduced leaf. Its ordinary type knowledge may
        // still be assumed (e.g. a constant initialized by native unary -).
        // Prefix admission independently rechecks the binding, dependency,
        // and exact reduced value; executable admission checks the producer.
        TupleAtSourceKey::Exact { origin: TupleAtKeyOrigin::ModuleConstant(_), .. }
        | TupleAtSourceKey::ExactSymbol { origin: TupleAtKeyOrigin::ModuleConstant(_), .. }
        | TupleAtSourceKey::RangeConstant { .. } => {
            key.binding_read.is_some() && key.callable.is_none() && key.knowledge.ty().is_some()
        }
        TupleAtSourceKey::ExactRange { .. } => key.knowledge.is_established() && key.binding_read.is_none() && key.callable.is_none(),
        _ => key.knowledge.is_established(),
    }
}

/// A dependent read must denote the very same Int binder, including its
/// callable owner. A runtime local of type Int cannot supply this evidence.
fn checked_key_parameter(
    store: &TypeStore,
    observation: &TupleAtSourceObservation,
    key: &crate::checker::analysis::ExpressionAnalysis,
    owner: &CallableId,
) -> bool {
    use crate::types::denotation::SemanticDenotation;
    let TupleAtSourceKey::Dependent(term) = observation.key() else {
        return true;
    };
    let TypeData::Parameter(id) = store.get(*term) else {
        return false;
    };
    let Some(parameter) = store.try_type_parameter(*id) else {
        return false;
    };
    matches!(&parameter.owner, TypeParameterOwner::Callable(caller) if caller == owner)
        && parameter.mode == GenericParameterMode::Single
        && crate::types::type_member::is_int_value_classified_parameter(store, *term)
        && matches!(&key.denotation, Some(SemanticDenotation::TypeForm(actual)) if actual == term)
        && key.binding_read.is_none()
        && key.callable.is_none()
}

/// Hidden slot zero is a checked instance receiver, never a lexical binding.
/// Its two lanes must belong to Tuple's own complete-pack binder.
fn tuple_self_read(
    store: &TypeStore,
    declarations: &crate::declarations::DeclarationTypeTable,
    caller: &CallableId,
    receiver: &crate::checker::analysis::ExpressionAnalysis,
    definition: Option<&crate::impls::EffectiveCallableDefinition>,
) -> bool {
    let tuple = super::universe_declaration(UniverseKey::Tuple);
    if caller.side != DispatchSide::Instance
        || caller.try_declaration_owner() != Some(&tuple)
        || !caller.local.is_primary()
        || receiver.binding_read.is_some()
        || receiver.callable.is_some()
        || receiver.denotation.is_some()
        || !receiver.knowledge.is_established()
        || receiver.knowledge.origin() != Some(crate::types::evidence::EvidenceOrigin::Flow)
    {
        return false;
    }
    let Some(ty) = receiver.knowledge.ty() else {
        return false;
    };
    let TypeData::TupleFromPacks { positionals, labeled } = store.get(ty) else {
        return false;
    };
    let Some(subject) = store.canonical_complete_pack_subject(*positionals, *labeled) else {
        return false;
    };
    let TypeData::Parameter(id) = store.get(subject) else {
        return false;
    };
    let Some(parameter) = store.try_type_parameter(*id) else {
        return false;
    };
    if parameter.index != 0 || parameter.kind != KindId::COMPLETE_TYPE_PACK || parameter.mode != GenericParameterMode::CompletePack {
        return false;
    }
    let Some(declaration_signature) = declarations.generic_signature(&tuple) else {
        return false;
    };
    let [declaration_parameter] = declaration_signature.parameters.as_ref() else {
        return false;
    };
    if !store.try_type_parameter(*declaration_parameter).is_some_and(|p| {
        p.owner == TypeParameterOwner::Declaration(tuple.clone())
            && p.index == 0
            && p.kind == KindId::COMPLETE_TYPE_PACK
            && p.mode == GenericParameterMode::CompletePack
    }) {
        return false;
    }
    // A covering inherent body has its own lexical binder. Authenticate the
    // actual accepted body and its bidirectional mapping, not just the kind
    // or name of an arbitrary implementation parameter.
    let Some(definition) = definition else {
        return false;
    };
    if definition.callable != *caller
        || definition.contract.callable != *caller
        || !matches!(definition.body_provenance, crate::impls::CallableDefinitionBodyProvenance::SourceBody)
    {
        return false;
    }
    match (&definition.origin, &definition.inherent_body_context) {
        (crate::impls::CallableDefinitionOrigin::PrimaryDeclaration, None) => *id == *declaration_parameter,
        (crate::impls::CallableDefinitionOrigin::InherentImpl(implementation), Some(context)) => {
            let (Some(signature), Some(covering)) = (&context.generic_signature, &context.covering) else {
                return false;
            };
            context.source_target_head == ty
                && implementation.module == tuple.module
                && parameter.owner == TypeParameterOwner::Impl(implementation.clone())
                && signature.owner == parameter.owner
                && signature.parameters.as_ref() == [*id]
                && signature.constraints.is_empty()
                && covering.impl_to_decl.len() == 1
                && covering.decl_to_impl.len() == 1
                && covering.impl_to_decl.get(id) == Some(declaration_parameter)
                && covering.decl_to_impl.get(declaration_parameter) == Some(id)
        }
        _ => false,
    }
}

/// The parameter must retain its declared bound. The producer verifier
/// independently authenticates the activation slot and exact key source.
pub fn tuple_at_literal_parameter_profile(
    store: &TypeStore,
    observation: &TupleAtSourceObservation,
    receiver: &crate::checker::analysis::ExpressionAnalysis,
    key: &crate::checker::analysis::ExpressionAnalysis,
    binding: Option<&crate::checker::analysis::BindingState>,
    caller: &CallableSemanticSignature,
    declarations: &crate::declarations::DeclarationTypeTable,
    definition: Option<&crate::impls::EffectiveCallableDefinition>,
) -> Option<(u32, TupleExecutableKey, TypeId, TypeId)> {
    tuple_at_literal_body_profile(
        store,
        observation,
        receiver,
        key,
        binding,
        &caller.callable,
        Some(caller),
        declarations,
        definition,
    )
}

/// Shared executable profile for ordinary callable bodies and synthetic module
/// initializers. Module `<main>` has stable semantic body ownership but no
/// ordinary source-declared callable signature, so only non-parameter
/// receivers may be admitted from that body.
pub fn tuple_at_literal_body_profile(
    store: &TypeStore,
    observation: &TupleAtSourceObservation,
    receiver: &crate::checker::analysis::ExpressionAnalysis,
    key: &crate::checker::analysis::ExpressionAnalysis,
    binding: Option<&crate::checker::analysis::BindingState>,
    body_owner: &CallableId,
    caller: Option<&CallableSemanticSignature>,
    declarations: &crate::declarations::DeclarationTypeTable,
    definition: Option<&crate::impls::EffectiveCallableDefinition>,
) -> Option<(u32, TupleExecutableKey, TypeId, TypeId)> {
    let (literal, payload, result) = tuple_at_literal_profile(store, observation)?;
    let module_initializer = body_owner.local.is_primary()
        && body_owner.side == DispatchSide::Instance
        && body_owner.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "<main>")
        && body_owner.selector.encode() == "<main>";

    // The first executable profile authenticates owner-local slot reads.
    // Foreign linked reads require a separate linked-slot proof.
    if let TupleAtSourceKey::RangeConstant { id, .. } = observation.key() {
        if body_owner.module() != id.module() {
            return None;
        }
    }
    if let TupleAtSourceKey::Dependent(term) = observation.key() {
        let caller = caller?;
        let TypeData::Parameter(id) = store.get(*term) else {
            return None;
        };
        let parameter = store.try_type_parameter(*id)?;
        let signature = caller.generics.as_ref()?;
        if caller.callable != *body_owner
            || !checked_key_parameter(store, observation, key, body_owner)
            || signature.owner != parameter.owner
            || signature.parameters.get(parameter.index as usize) != Some(id)
        {
            return None;
        }
    }

    if !body_owner.local.is_primary()
        || (!module_initializer && caller.is_none())
        || caller.is_some_and(|caller| {
            caller.callable != *body_owner || caller.implementation != ImplementationKind::Telos || caller.parameters.iter().any(|p| p.rest != RestMode::None)
        })
        || receiver.id != observation.receiver_expression()
        || key.id != observation.key_expression()
        || !exact_key_producer(observation, key)
        || receiver.knowledge.ty() != Some(observation.receiver())
    {
        return None;
    }

    if let Some(caller) = caller
        && binding.is_none()
        && caller.parameters.is_empty()
        && observation.requires_executable_result()
        && tuple_self_read(store, declarations, body_owner, receiver, definition)
    {
        return Some((0, literal, payload, result));
    }

    // A computed receiver has no entry-slot claim. Admission follows its
    // actual stack producer back to the checked expression and binding.
    if observation.requires_executable_result() {
        if let Some(binding) = binding {
            if binding.mutable || receiver.binding_read != Some(binding.binding) {
                return None;
            }
            if binding.parameter.is_none() {
                return Some((u32::MAX, literal, payload, result));
            }
        } else if receiver.callable.is_some() || receiver.knowledge.origin() != Some(crate::types::evidence::EvidenceOrigin::Flow) {
            return Some((u32::MAX, literal, payload, result));
        }
    }

    let binding = binding?;
    if receiver.binding_read != Some(binding.binding) || binding.mutable || binding.declared_type() != Some(observation.receiver()) {
        return None;
    }
    let parameter = binding.parameter.as_ref()?;
    let caller = caller?;
    if parameter.callable != caller.callable || caller.parameters.get(parameter.index as usize)?.declared_type.canonical_type() != Some(observation.receiver())
    {
        return None;
    }
    if !observation.requires_executable_result()
        && !matches!(
            observation.key(),
            TupleAtSourceKey::Exact {
                origin: TupleAtKeyOrigin::Literal,
                ..
            }
        )
    {
        return None;
    }
    if !observation.requires_executable_result() && !tuple_lookup_payload_is_broad(store, observation.contract().operation(), observation.receiver(), payload) {
        return None;
    }
    Some((parameter.index.checked_add(1)?, literal, payload, result))
}

/// Exact-key profile for scalar shapes and checked pack compositions.
/// Recover the closed argument pack for the already checked canonical Int arm.
/// This is a metadata root, not an independent dispatch or result proof.
pub fn tuple_at_argument_pack(store: &TypeStore, key_type: TypeId) -> Option<TypeId> {
    use crate::types::store::{PackType, PackTypeElement};
    if !matches!(store.try_get(key_type), Some(TypeData::Nominal { declaration })
        if declaration == &super::universe_declaration(UniverseKey::Int)
            || declaration == &super::universe_declaration(UniverseKey::Symbol)
            || declaration == &super::universe_declaration(UniverseKey::Range))
    {
        return None;
    }
    store.find_interned_type(
        &TypeData::Pack(PackType::closed(Box::new([PackTypeElement { label: None, ty: key_type }]))),
        KindId::TYPE,
    )
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleExecutableKey {
    Integer(Option<BigInt>),
    Symbol(Box<str>),
    Range {
        lower: Option<TypeId>,
        upper: Option<TypeId>,
        inclusive: bool,
    },
}

pub(crate) fn tuple_at_literal_profile(store: &TypeStore, observation: &TupleAtSourceObservation) -> Option<(TupleExecutableKey, TypeId, TypeId)> {
    if let TupleAtSourceKey::Dependent(term) = observation.key() {
        let symbolic = observation.symbolic_result()?;
        if !literal_tuple_domain(store, observation.receiver()) || symbolic.key_term() != *term {
            return None;
        }
        let (payload, result) = observation.recipe_types()?;
        return Some((TupleExecutableKey::Integer(None), payload, result));
    }
    let valid_int_origin = |value: &crate::scalar::StaticInt, origin: &TupleAtKeyOrigin| -> bool {
        let sign = value.to_bigint().sign();
        match origin {
            TupleAtKeyOrigin::Literal => sign != num_bigint::Sign::Minus,
            TupleAtKeyOrigin::SignedLiteral(op) => match op.selector.encode().as_str() {
                "-" => sign != num_bigint::Sign::Plus,
                "+" => sign != num_bigint::Sign::Minus,
                _ => false,
            },
            TupleAtKeyOrigin::ModuleConstant(_) => true,
            TupleAtKeyOrigin::StaticTerm(_) => false,
        }
    };
    let executable_key = match observation.key() {
        TupleAtSourceKey::Exact { value, origin } => {
            if !valid_int_origin(value, origin) {
                return None;
            }
            TupleExecutableKey::Integer(Some(value.to_bigint()))
        }
        TupleAtSourceKey::ExactSymbol {
            value,
            origin: TupleAtKeyOrigin::Literal | TupleAtKeyOrigin::ModuleConstant(_),
        } if matches!(
            observation.contract().operation(),
            CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup
        ) =>
        {
            TupleExecutableKey::Symbol(value.clone())
        }
        TupleAtSourceKey::RangeConstant { value, lower_term, upper_term, .. }
            if observation.contract().operation() == CanonicalTupleCallOperation::RangeSlice => {
            observation.key().integral_range()?;
            TupleExecutableKey::Range {
                lower: *lower_term,
                upper: *upper_term,
                inclusive: value.upper_inclusive(),
            }
        }
        TupleAtSourceKey::ExactRange { lower, upper, inclusive } if observation.contract().operation() == CanonicalTupleCallOperation::RangeSlice => {
            if *inclusive && upper.is_none() {
                return None;
            }
            for ep in [lower.as_ref(), upper.as_ref()].into_iter().flatten() {
                if !valid_int_origin(&ep.value, &ep.origin) {
                    return None;
                }
            }
            TupleExecutableKey::Range {
                lower: lower.as_ref().map(|ep| ep.term),
                upper: upper.as_ref().map(|ep| ep.term),
                inclusive: *inclusive,
            }
        }
        _ => return None,
    };
    if !literal_tuple_domain(store, observation.receiver()) {
        return None;
    }
    let (payload, result) = observation.recipe_types()?;
    // Only exact static keys are admitted here. A symbolic Int result retains
    // the canonical At projection and is replayed after grounding.
    if observation.symbolic_result().is_some() && !crate::checker::associated::contains_type_parameter_through_projections(store, observation.receiver()) {
        return None;
    }
    Some((executable_key, payload, result))
}

/// Collect the normalized scalar envelope for the already selected
/// canonical arm. A union contributes every inhabited lane of each
/// alternative. This comparison never supplies a dispatch proof.
fn lane_bounds(store: &TypeStore, receiver: TypeId) -> Option<std::collections::BTreeSet<TypeId>> {
    use crate::types::store::AnonymousTupleRemainder as Tail;
    let alternatives: &[TypeId] = match store.get(receiver) {
        TypeData::Union(members) => members.as_ref(),
        _ => std::slice::from_ref(&receiver),
    };
    let mut bounds = std::collections::BTreeSet::new();
    let mut insert = |ty| -> Option<()> {
        let members: &[TypeId] = match store.get(ty) {
            TypeData::Union(members) => members.as_ref(),
            _ => std::slice::from_ref(&ty),
        };
        for &member in members {
            if !store.is_proper_type(member) {
                return None;
            }
            bounds.insert(member);
        }
        Some(())
    };
    for &alternative in alternatives {
        let shape = store.tuple_shape(alternative)?;
        for element in shape.positional_fixed.iter().chain(shape.labeled_fixed) {
            insert(element.ty)?;
        }
        for tail in [shape.positional_tail, shape.labeled_tail] {
            match tail {
                Tail::None => {}
                Tail::Unconstrained => insert(store.any())?,
                Tail::Typed(ty) => insert(ty)?,
            }
        }
    }
    if bounds.contains(&store.any()) {
        bounds.clear();
        bounds.insert(store.any());
    }
    Some(bounds)
}

fn labeled_lane_bounds(store: &TypeStore, receiver: TypeId) -> Option<std::collections::BTreeSet<TypeId>> {
    use crate::types::store::AnonymousTupleRemainder as Tail;
    let alternatives: &[TypeId] = match store.get(receiver) {
        TypeData::Union(members) => members.as_ref(),
        _ => std::slice::from_ref(&receiver),
    };
    let mut bounds = std::collections::BTreeSet::new();
    let mut insert = |ty| -> Option<()> {
        let members: &[TypeId] = match store.get(ty) {
            TypeData::Union(members) => members.as_ref(),
            _ => std::slice::from_ref(&ty),
        };
        for &member in members {
            if !store.is_proper_type(member) {
                return None;
            }
            bounds.insert(member);
        }
        Some(())
    };
    for &alternative in alternatives {
        let shape = store.tuple_shape(alternative)?;
        for element in shape.labeled_fixed {
            insert(element.ty)?;
        }
        match shape.labeled_tail {
            Tail::None => {}
            Tail::Unconstrained => insert(store.any())?,
            Tail::Typed(ty) => insert(ty)?,
        }
    }
    if bounds.contains(&store.any()) {
        bounds.clear();
        bounds.insert(store.any());
    }
    Some(bounds)
}

/// The store flattens concatenations. Check every leaf against the lane
/// it supplies without trying to infer a partition of the actual argument.
fn tuple_recipe_lane(store: &TypeStore, lane: TypeId, labeled: bool) -> bool {
    let (kind, mode, selector) = if labeled {
        (KindId::LABELED_TYPE_PACK, GenericParameterMode::LabeledPack, "Labeled")
    } else {
        (KindId::TYPE_PACK, GenericParameterMode::PositionalPack, "Positionals")
    };
    if store.kind_of(lane) != kind {
        return false;
    }
    let segments = match store.get(lane) {
        TypeData::TypePackConcat(parts) if !labeled => parts.as_ref(),
        TypeData::LabeledTypePackConcat(parts) if labeled => parts.as_ref(),
        _ => std::slice::from_ref(&lane),
    };
    !segments.is_empty()
        && segments.iter().all(|&part| {
            if store.kind_of(part) != kind {
                return false;
            }
            match store.get(part) {
                TypeData::TypePack(_) | TypeData::OpenTypePack { .. } => !labeled,
                TypeData::LabeledTypePack(_) | TypeData::OpenLabeledTypePack { .. } => labeled,
                TypeData::Parameter(id) => store.try_type_parameter(*id).is_some_and(|p| p.kind == kind && p.mode == mode),
                TypeData::TypeMemberProjection(projection) => {
                    let ProjectionSubject::Type(subject) = &projection.subject else {
                        return false;
                    };
                    let TypeData::Parameter(id) = store.get(*subject) else {
                        return false;
                    };
                    crate::types::store::is_complete_pack_lane_projection(projection, &TypeMemberSelector::named(selector))
                        && store
                            .try_type_parameter(*id)
                            .is_some_and(|p| p.kind == KindId::COMPLETE_TYPE_PACK && p.mode == GenericParameterMode::CompletePack)
                }
                _ => false,
            }
        })
}

fn literal_tuple_domain(store: &TypeStore, receiver: TypeId) -> bool {
    match store.get(receiver) {
        TypeData::TupleFromPacks { positionals, labeled } => tuple_recipe_lane(store, *positionals, false) && tuple_recipe_lane(store, *labeled, true),
        _ => lane_bounds(store, receiver).is_some(),
    }
}

fn positional_lane_bounds(store: &TypeStore, receiver: TypeId) -> Option<std::collections::BTreeSet<TypeId>> {
    use crate::types::store::AnonymousTupleRemainder as Tail;
    let alternatives: &[TypeId] = match store.get(receiver) {
        TypeData::Union(members) => members.as_ref(),
        _ => std::slice::from_ref(&receiver),
    };
    let mut bounds = std::collections::BTreeSet::new();
    let mut insert = |ty| -> Option<()> {
        let members: &[TypeId] = match store.get(ty) {
            TypeData::Union(members) => members.as_ref(),
            _ => std::slice::from_ref(&ty),
        };
        for &member in members {
            if !store.is_proper_type(member) {
                return None;
            }
            if member != store.never() {
                bounds.insert(member);
            }
        }
        Some(())
    };
    for &alternative in alternatives {
        let shape = store.tuple_shape(alternative)?;
        for element in shape.positional_fixed {
            insert(element.ty)?;
        }
        match shape.positional_tail {
            Tail::None => {}
            Tail::Unconstrained => insert(store.any())?,
            Tail::Typed(ty) => insert(ty)?,
        }
    }
    if bounds.contains(&store.any()) {
        bounds.clear();
        bounds.insert(store.any());
    }
    Some(bounds)
}

fn tuple_slice_result_is_broad(store: &TypeStore, receiver: TypeId, result: TypeId) -> bool {
    use crate::types::store::AnonymousTupleRemainder as Tail;
    let Some(pos_bounds) = positional_lane_bounds(store, receiver) else {
        return false;
    };
    let Some(lab_bounds) = labeled_lane_bounds(store, receiver) else {
        return false;
    };
    let matches_tail = |tail: Tail, expected: &std::collections::BTreeSet<TypeId>| -> bool {
        match tail {
            Tail::None => expected.is_empty(),
            Tail::Unconstrained => expected.len() == 1 && expected.contains(&store.any()),
            Tail::Typed(ty) => match store.get(ty) {
                TypeData::Never => expected.is_empty(),
                TypeData::Union(members) => expected.len() == members.len() && members.iter().all(|m| expected.contains(m)),
                _ => expected.len() == 1 && expected.contains(&ty),
            },
        }
    };
    match store.get(result) {
        TypeData::Unit => pos_bounds.is_empty() && lab_bounds.is_empty(),
        TypeData::Tuple(tuple) if tuple.elements.is_empty() => {
            matches_tail(tuple.positional_remainder, &pos_bounds) && matches_tail(tuple.labeled_remainder, &lab_bounds)
        }
        _ => false,
    }
}

fn tuple_lookup_payload_is_broad(store: &TypeStore, operation: CanonicalTupleCallOperation, receiver: TypeId, payload: TypeId) -> bool {
    if operation == CanonicalTupleCallOperation::RangeSlice {
        return tuple_slice_result_is_broad(store, receiver, payload);
    }
    let bounds = match operation {
        CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::RaisingIntegerLookup => lane_bounds(store, receiver),
        CanonicalTupleCallOperation::SafeSymbolLookup | CanonicalTupleCallOperation::RaisingSymbolLookup => labeled_lane_bounds(store, receiver),
        CanonicalTupleCallOperation::RangeSlice => unreachable!(),
    };
    let Some(bounds) = bounds else {
        return false;
    };
    match store.get(payload) {
        TypeData::Never => bounds.is_empty(),
        TypeData::Union(members) => bounds.len() == members.len() && members.iter().all(|ty| bounds.contains(ty)),
        _ => bounds.len() == 1 && bounds.contains(&payload),
    }
}

/// Even when its payload equals the broad lane join, exact safe lookup
/// over a union must construct Option against the joined receiver contract.
/// An applied payload can also have a more specific reified case identity
/// than its checked nominal application. In both cases the ordinary receiver
/// environment cannot substitute the actual constituent/case for the checked
/// result index. Retain the existing scalar broad profile for now.
fn tuple_lookup_requires_checked_result(store: &TypeStore, observation: &TupleAtSourceObservation, payload: TypeId) -> bool {
    let operation = observation.contract().operation();
    (matches!(operation, CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup)
        && (matches!(store.get(observation.receiver()), TypeData::Union(_))
            || matches!(store.get(payload), TypeData::Applied { .. }))
        && matches!(observation.key(), TupleAtSourceKey::Exact { .. } | TupleAtSourceKey::ExactSymbol { .. }))
        || !tuple_lookup_payload_is_broad(store, operation, observation.receiver(), payload)
}

/// A published dependent endpoint contract creates its obligation independently
/// of the receiver expression and the optional observation side table.
/// Legacy broad endpoint signatures do not claim this contract.
/// Call only when validating a canonical Universe executable image (or
/// relowering its Tuple module). Package snapshots may retain Universe
/// signatures without the corresponding bodies and must not run this census.
pub fn validate_canonical_tuple_endpoint_obligations(snapshot: &crate::SemanticSnapshot) -> Result<(), String> {
    use crate::checker::causal::CausalInvalidity;
    use crate::types::type_member::{ConstTerm, TypeMemberArgument, TypeMemberDeclarationId};
    let store = &snapshot.store;
    let tuple = super::universe_declaration(UniverseKey::Tuple);
    let option = super::universe_declaration(UniverseKey::Option);
    let member = TypeMemberDeclarationId::new(tuple.clone(), TypeMemberSelector::subscript());
    for (owner, signature) in snapshot.callable_signatures.iter_local() {
        if owner.try_declaration_owner() != Some(&tuple)
            || owner.side != DispatchSide::Instance
            || !owner.local.is_primary()
            || owner.selector.kind != SelectorKind::Getter
            || !signature.parameters.is_empty()
            || signature.implementation != ImplementationKind::Telos
        {
            continue;
        }
        let expected = match &owner.selector.base {
            SelectorBase::Named(name) if name == "first" => 0i64,
            SelectorBase::Named(name) if name == "last" => -1i64,
            _ => continue,
        };
        let Some(result) = signature.declared_return.canonical_type() else {
            continue;
        };
        let TypeData::Applied { origin, arguments } = store.get(result) else {
            continue;
        };
        if !matches!(store.get(*origin), TypeData::Nominal { declaration } if declaration == &option) {
            continue;
        }
        let [StaticArgument::Term(payload)] = arguments.as_ref() else {
            continue;
        };
        let TypeData::TypeMemberProjection(projection) = store.get(*payload) else {
            continue;
        };
        if projection.selector != member.selector || projection.source_declaration.as_ref() != Some(&member) {
            continue;
        }
        let fail = |reason: &str| format!("dependent Tuple endpoint {owner:?}: {reason}");
        let declared_key = match projection.arguments.as_ref() {
            [TypeMemberArgument::Type(term)] => store.exact_int_value(*term),
            [TypeMemberArgument::Const(ConstTerm::Int(value))] => Some(value.clone()),
            _ => None,
        };
        if !declared_key.is_some_and(|value| value.to_bigint() == BigInt::from(expected)) {
            return Err(fail("declared At key disagrees with the endpoint"));
        }
        let analysis = snapshot
            .callable_analyses
            .get(owner)
            .ok_or_else(|| fail("mandatory Tuple at result body is absent"))?;
        let mut sites = analysis
            .expressions
            .values()
            .filter_map(|expression| expression.tuple_at_source_observation.as_ref().map(|row| (expression, row)));
        let Some((expression, row)) = sites.next() else {
            return Err(fail("mandatory Tuple at result obligation missing"));
        };
        if sites.next().is_some()
            || !row.requires_executable_result()
            || row.symbolic_result().is_none()
            || !row.belongs_to(expression.id, expression.callable.as_ref())
            || !expression.status.is_ready()
            || expression.causal_invalidity != CausalInvalidity::Clean
            || !matches!(row.key(), TupleAtSourceKey::Exact { value, origin }
            if value.to_bigint() == BigInt::from(expected)
                && match (expected, origin) {
                    (0, TupleAtKeyOrigin::Literal) => true,
                    (-1, TupleAtKeyOrigin::SignedLiteral(op)) => op.selector.encode() == "-",
                    _ => false,
                })
        {
            return Err(fail("mandatory Tuple at result obligation disagrees with the endpoint"));
        }
        // Receiver/binder, symbolic calculus, and result publication remain
        // independently checked by validate_tuple_at_observation_prefix.
    }
    Ok(())
}

/// Independently reject erasure of the mandatory disposition (or the entire
/// observation) for the first precise profile. This check does not assume
/// that a V61/V62/V64 row exists. It is deliberately limited to the
/// supported scalar and pack-derived parameter domains.
fn validate_tuple_at_publication_obligations(snapshot: &crate::SemanticSnapshot) -> Result<(), String> {
    use crate::checker::causal::CausalInvalidity;

    let store = &snapshot.store;
    for (owner, analysis) in snapshot.executable_analyses() {
        let Some(signature) = snapshot.callable_signatures.get(owner) else {
            continue;
        };
        if !owner.local.is_primary()
            || signature.parameters.iter().any(|p| p.external_label.is_some() || p.rest != RestMode::None)
            || signature.implementation != ImplementationKind::Telos
        {
            continue;
        }
        let supported: Vec<_> = signature
            .parameters
            .iter()
            .map(|parameter| parameter.declared_type.canonical_type().filter(|bound| literal_tuple_domain(store, *bound)))
            .collect();
        let instance = signature.parameters.is_empty()
            && owner.side == DispatchSide::Instance
            && owner.try_declaration_owner() == Some(&super::universe_declaration(UniverseKey::Tuple));
        if !instance && supported.iter().all(Option::is_none) {
            continue;
        }
        let mut reads: Vec<_> = analysis
            .expressions
            .values()
            .filter(|expr| {
                if instance {
                    return tuple_self_read(store, &snapshot.declarations, owner, expr, snapshot.callable_definitions.get(owner));
                }
                let Some(binding) = expr.binding_read.and_then(|id| analysis.bindings.get(&id)) else {
                    return false;
                };
                let Some(parameter) = &binding.parameter else { return false };
                let Some(bound) = supported.get(parameter.index as usize).copied().flatten() else {
                    return false;
                };
                // A final flow join increments the binding version even for
                // immutable parameters. It cannot erase a publication obligation.
                parameter.callable == *owner && !binding.mutable && binding.declared_type() == Some(bound) && expr.knowledge.ty() == Some(bound)
            })
            .collect();
        reads.sort_unstable_by_key(|expr| expr.range.start);
        for call in analysis.expressions.values() {
            let Some(operation) = call.callable.as_ref().and_then(tuple_operation_identity) else {
                continue;
            };
            if !matches!(
                operation,
                CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup
            ) || !call.status.is_ready()
                || call.causal_invalidity != CausalInvalidity::Clean
            {
                continue;
            }
            let Some(ty) = call.knowledge.ty() else {
                continue;
            };
            let TypeData::Applied { origin, arguments } = store.get(ty) else {
                continue;
            };
            if !matches!(store.get(*origin), TypeData::Nominal { declaration }
                if declaration == &super::universe_declaration(UniverseKey::Option))
            {
                continue;
            }
            let [StaticArgument::Term(payload)] = arguments.as_ref() else {
                continue;
            };
            // Older worlds may retain a broad associated projection. Broadness
            // is operation-specific: Symbol lookup ranges over the labeled lane only.
            let start = reads.partition_point(|expr| expr.range.start < call.range.start);
            let receiver = reads[start..]
                .iter()
                .take_while(|expr| expr.range.start < call.range.end)
                .find(|expr| expr.id != call.id && expr.range.end <= call.range.end);
            let Some(receiver) = receiver else {
                continue;
            };
            let Some(bound) = receiver.knowledge.ty() else {
                continue;
            };
            if tuple_lookup_payload_is_broad(store, operation, bound, *payload)
                && !call.tuple_at_source_observation.as_ref().is_some_and(|row| tuple_lookup_requires_checked_result(store, row, *payload))
            {
                continue;
            }
            let exact = call.tuple_at_source_observation.as_ref().is_some_and(|row| {
                row.contract().operation() == operation
                    && row.requires_executable_result()
                    && row.receiver_expression() == receiver.id
                    && row.receiver() == bound
                    && row.call() == call.id
                    && row.recipe_types().is_some_and(|(_, result)| result == ty)
            });
            if !exact {
                return Err(format!(
                    "mandatory Tuple at result obligation missing from precise lookup call {:?} in {owner:?}",
                    call.id
                ));
            }
        }
    }
    Ok(())
}

/// Derive the executable obligation from the selected contract and checked
/// operands. Source statement order is irrelevant to the result type.
pub(crate) fn mandatory_tuple_at_result(ctx: &crate::checker::context::CheckingContext<'_>, observation: &TupleAtSourceObservation) -> Option<TypeId> {
    if ctx.current_expression_id() != Some(observation.call())
        || ctx.phase != crate::checker::context::EvaluationPhase::Runtime
        || !ctx.static_iteration_path.is_empty()
    {
        return None;
    }
    use telos_native_meta::{NativeAnchorPolicy, NativeDispatch, NativeSignatureMode, PrimitiveAbi};
    let (selector, arm, abi, sig_mode) = match observation.contract().operation() {
        CanonicalTupleCallOperation::SafeIntegerLookup => ("at(_)", "", PrimitiveAbi::Shape, NativeSignatureMode::AbiErased),
        CanonicalTupleCallOperation::SafeSymbolLookup => ("get(_)", "", PrimitiveAbi::Shape, NativeSignatureMode::AbiErased),
        CanonicalTupleCallOperation::RaisingIntegerLookup => ("[_]", "Int", PrimitiveAbi::Value, NativeSignatureMode::Exact),
        CanonicalTupleCallOperation::RaisingSymbolLookup => ("[_]", "Symbol", PrimitiveAbi::Value, NativeSignatureMode::Exact),
        CanonicalTupleCallOperation::RangeSlice => ("[_]", "Range", PrimitiveAbi::Value, NativeSignatureMode::Exact),
    };
    let native = telos_native_surface::NATIVE_SURFACES
        .iter()
        .find(|row| row.owner() == UniverseKey::Tuple && row.side() == NativeDispatch::Instance && row.selector() == selector && row.surface.key.arm == arm)?;
    let signature = ctx.resolve_callable_signature(observation.contract().callable())?;
    if native.abi != abi
        || native.anchor() != NativeAnchorPolicy::Required
        || native.surface.signature_mode != sig_mode
        || signature.implementation != ImplementationKind::Native
        || signature.native_id != Some(native.id())
        || !observation.contract().matches_current_declaration(ctx.store, signature)
    {
        return None;
    }
    let receiver = ctx.expressions.get(&observation.receiver_expression())?;
    let key = ctx.expressions.get(&observation.key_expression())?;
    let owner = ctx.current_body_owner.as_ref().or(ctx.current_callable.as_ref())?;
    if !checked_key_parameter(ctx.store, observation, key, owner)
        || receiver.knowledge.ty() != Some(observation.receiver())
        || !exact_key_producer(observation, key)
        || receiver.binding_read.is_some_and(|id| {
            ctx.flow.get_binding(id).is_some_and(|binding| {
                binding.mutable
                    || binding
                        .contract
                        .as_ref()
                        .is_some_and(|contract| matches!(contract.origin, crate::checker::binding::BindingContractOrigin::ContextualBlockParameter))
            })
        })
    {
        return None;
    }
    if receiver.binding_read.is_none()
        && receiver.callable.is_none()
        && receiver.knowledge.origin() == Some(crate::types::evidence::EvidenceOrigin::Flow)
        && !tuple_self_read(ctx.store, ctx.declarations, owner, receiver, ctx.current_callable_definition())
    {
        return None;
    }
    let (_, payload, result) = tuple_at_literal_profile(ctx.store, observation)?;
    tuple_lookup_requires_checked_result(ctx.store, observation, payload).then_some(result)
}
