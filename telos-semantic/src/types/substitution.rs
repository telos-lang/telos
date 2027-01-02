//! Type parameter substitution for generic declarations and applied member views.

use super::application::TypeApplicationError;
use super::id::{KindId, RecordRowId, TypeId, TypeParameterId};
use super::outcome::{DiscoveryControl, DiscoveryStop};
use super::parameter::{GenericConstraint, TypeTerm};
use super::row::{AnonymousRecordRemainder, RecordRowField, RecordRowTail, SurfaceRowTail};
use super::store::{
    AnonymousTupleRemainder, CallableParameterType, CallableType, PackFormationError, StaticDataFormationError, TupleTypeElement, TypeData, TypeStore,
};
use super::type_lambda::TypeLambdaArena;
use crate::checker::analysis_map::{AnalysisMap, AnalysisMapBuildError, FrozenAnalysisMapMutation};
use crate::declarations::DeclarationTypeTable;
use std::collections::HashMap;
use telos_type_meta::allocation::AllocationBudget;

/// A map of type parameter replacements (`T -> Type`, `N -> StaticValueId`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TypeSubstitution {
    bindings: AnalysisMap<TypeParameterId, TypeId>,
    value_bindings: AnalysisMap<TypeParameterId, crate::static_value::StaticValueId>,
}

/// Errors made explicit when C2 pack terms are re-canonicalized after substitution.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum TypeSubstitutionError {
    #[error("pack normalization failed after substitution: {0}")]
    Pack(#[from] PackFormationError),
    #[error("heterogeneous application failed after substitution: {0}")]
    Application(#[from] TypeApplicationError),
    #[error("static data formation failed after substitution: {0}")]
    StaticData(#[from] StaticDataFormationError),
}

/// Formation failure and operational interruption are independent outcomes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ControlledSubstitutionError {
    Formation(TypeSubstitutionError),
    Stopped(DiscoveryStop),
}

impl From<DiscoveryStop> for ControlledSubstitutionError {
    fn from(stop: DiscoveryStop) -> Self {
        Self::Stopped(stop)
    }
}
impl From<TypeSubstitutionError> for ControlledSubstitutionError {
    fn from(error: TypeSubstitutionError) -> Self {
        Self::Formation(error)
    }
}
impl From<PackFormationError> for ControlledSubstitutionError {
    fn from(error: PackFormationError) -> Self {
        TypeSubstitutionError::from(error).into()
    }
}
impl From<super::store::ControlledPackError> for ControlledSubstitutionError {
    fn from(error: super::store::ControlledPackError) -> Self {
        match error {
            super::store::ControlledPackError::Formation(error) => error.into(),
            super::store::ControlledPackError::Stopped(stop) => stop.into(),
        }
    }
}
impl From<TypeApplicationError> for ControlledSubstitutionError {
    fn from(error: TypeApplicationError) -> Self {
        TypeSubstitutionError::from(error).into()
    }
}
impl From<StaticDataFormationError> for ControlledSubstitutionError {
    fn from(error: StaticDataFormationError) -> Self {
        TypeSubstitutionError::from(error).into()
    }
}

#[derive(Default)]
struct TypeSubstitutionMemo {
    // Controlled reuse requires the same absolute depth and reconstruction
    // policy. Compatibility callers retain the original shared cache.
    types: HashMap<(TypeId, u64, bool), TypeId>,
    rows: HashMap<(RecordRowId, u64), RecordRowId>,
}

impl TypeSubstitution {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_bindings(bindings: HashMap<TypeParameterId, TypeId>) -> Self {
        Self {
            bindings: bindings.into(),
            value_bindings: AnalysisMap::default(),
        }
    }

    /// Constructs an imported substitution directly from an allocation-budgeted,
    /// strictly ordered entry buffer.
    #[allow(dead_code)]
    pub(crate) fn from_budgeted_entries(entries: Vec<(TypeParameterId, TypeId)>, allocations: &mut AllocationBudget) -> Result<Self, AnalysisMapBuildError> {
        Ok(Self {
            bindings: AnalysisMap::from_budgeted_entries(entries, allocations)?,
            value_bindings: AnalysisMap::default(),
        })
    }

    pub(crate) fn from_budgeted_classified_entries(
        terms: Vec<(TypeParameterId, TypeId)>,
        values: Vec<(TypeParameterId, crate::static_value::StaticValueId)>,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, AnalysisMapBuildError> {
        let bindings = AnalysisMap::from_budgeted_entries(terms, allocations)?;
        let value_bindings = AnalysisMap::from_budgeted_entries(values, allocations)?;
        if value_bindings.keys().any(|parameter| bindings.get(parameter).is_some()) {
            return Err(AnalysisMapBuildError::Entries(telos_type_meta::allocation::SortedMapEntriesError::DuplicateKey));
        }
        Ok(Self { bindings, value_bindings })
    }

    /// Reads bindings without exposing whether they use source or frozen storage.
    pub fn bindings(&self) -> &AnalysisMap<TypeParameterId, TypeId> {
        &self.bindings
    }

    /// Reads static value bindings for value generic parameters.
    pub fn value_bindings(&self) -> &AnalysisMap<TypeParameterId, crate::static_value::StaticValueId> {
        &self.value_bindings
    }

    /// Mutates source-side substitutions. Imported frozen substitutions reject
    /// writes with a typed error.
    pub fn bind_source(&mut self, param: TypeParameterId, ty: TypeId) -> Result<(), FrozenAnalysisMapMutation> {
        if self.bindings.is_frozen() || self.value_bindings.is_frozen() {
            return Err(FrozenAnalysisMapMutation);
        }
        self.value_bindings.remove_source(&param)?;
        self.bindings.insert_source(param, ty).map(|_| ())
    }

    /// Mutates source-side value substitutions.
    pub fn bind_value_source(&mut self, param: TypeParameterId, value: crate::static_value::StaticValueId) -> Result<(), FrozenAnalysisMapMutation> {
        if self.bindings.is_frozen() || self.value_bindings.is_frozen() {
            return Err(FrozenAnalysisMapMutation);
        }
        self.bindings.remove_source(&param)?;
        self.value_bindings.insert_source(param, value).map(|_| ())
    }

    /// Preserves the source-checker construction API. This is intentionally
    /// fail-loud if called on an imported frozen substitution.
    pub fn bind(&mut self, param: TypeParameterId, ty: TypeId) {
        self.bind_source(param, ty).expect("type substitution is source mutable");
    }

    /// Binds a value generic parameter to a canonical static value in the paired store.
    pub fn bind_value(&mut self, param: TypeParameterId, value: crate::static_value::StaticValueId) {
        self.bind_value_source(param, value).expect("type substitution is source mutable");
    }

    /// Bind an identity-boundary term using the destination parameter's classifier.
    pub fn bind_classified_term(&mut self, store: &TypeStore, parameter: TypeParameterId, argument: TypeId) {
        if store.type_parameter(parameter).value_classifier.is_some()
            && let TypeData::Exact(value) = store.get(argument)
        {
            self.bind_value(parameter, *value);
        } else {
            self.bind(parameter, argument);
        }
    }

    /// Sequential composition: specialize this substitution's ranges using a later
    /// substitution. Unlike recursive lookup, this preserves simultaneous
    /// substitution semantics (including parameter permutations).
    pub fn specialize_bindings(&self, store: &mut TypeStore, later: &Self) -> Result<Self, TypeSubstitutionError> {
        match self.specialize_bindings_controlled(store, later, &mut DiscoveryControl::unbounded(), 0, &mut 0) {
            Ok(result) => Ok(result),
            Err(ControlledSubstitutionError::Formation(error)) => Err(error),
            Err(ControlledSubstitutionError::Stopped(_)) => unreachable!("unbounded specialization cannot stop"),
        }
    }

    pub(crate) fn specialize_bindings_controlled(
        &self,
        store: &mut TypeStore,
        later: &Self,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<Self, ControlledSubstitutionError> {
        control.poll()?;
        let mut result = Self::new();
        for (&parameter, &term) in self.bindings.iter() {
            control.step()?;
            let specialized = later.try_apply_controlled(store, term, control, depth, peak)?;
            result.bind_classified_term(store, parameter, specialized);
        }
        for (&parameter, &value) in self.value_bindings.iter() {
            control.step()?;
            result.bind_value(parameter, value);
        }
        control.poll()?;
        Ok(result)
    }

    pub fn get(&self, param: TypeParameterId) -> Option<TypeId> {
        self.bindings.get(&param).copied()
    }

    pub fn get_value(&self, param: TypeParameterId) -> Option<crate::static_value::StaticValueId> {
        self.value_bindings.get(&param).copied()
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty() && self.value_bindings.is_empty()
    }

    pub fn len(&self) -> usize {
        self.bindings.len() + self.value_bindings.len()
    }

    /// Applies substitution through C2 pack composition terms without hiding a
    /// duplicate label that becomes concrete during re-canonicalization.
    pub fn try_apply(&self, store: &mut TypeStore, ty: TypeId) -> Result<TypeId, TypeSubstitutionError> {
        if self.is_empty() {
            return Ok(ty);
        }
        store.with_active_lambda_arena(|store, arena| self.try_apply_with_arena(store, arena, ty))
    }

    pub(crate) fn try_apply_with_arena(&self, store: &mut TypeStore, arena: &mut TypeLambdaArena, ty: TypeId) -> Result<TypeId, TypeSubstitutionError> {
        if self.is_empty() {
            return Ok(ty);
        }
        match self.try_apply_with_arena_memo(
            store,
            arena,
            ty,
            &mut TypeSubstitutionMemo::default(),
            &mut DiscoveryControl::unbounded(),
            0,
            &mut 0,
        ) {
            Ok(result) => Ok(result),
            Err(ControlledSubstitutionError::Formation(error)) => Err(error),
            Err(ControlledSubstitutionError::Stopped(_)) => unreachable!("unbounded substitution cannot stop"),
        }
    }

    /// Apply checked substitution under an enclosing proof's resource
    /// authority. A stopped reconstruction never returns a partial result.
    pub(crate) fn try_apply_controlled(
        &self,
        store: &mut TypeStore,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledSubstitutionError> {
        control.poll()?;
        if self.is_empty() {
            return Ok(ty);
        }
        store.with_active_lambda_arena(|store, arena| {
            self.try_apply_with_arena_memo(store, arena, ty, &mut TypeSubstitutionMemo::default(), control, depth, peak)
        })
    }

    fn try_apply_with_arena_memo(
        &self,
        store: &mut TypeStore,
        arena: &mut TypeLambdaArena,
        ty: TypeId,
        memo: &mut TypeSubstitutionMemo,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledSubstitutionError> {
        control.enter(depth, peak)?;
        let memo_key = (ty, if control.is_metered() { depth } else { 0 }, control.is_metered());
        if self.is_empty() {
            return Ok(ty);
        }
        if let Some(&cached) = memo.types.get(&memo_key) {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionSubtreesSkipped, 1);
            return Ok(cached);
        }
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesVisited, 1);

        // Leaf fast-path without cloning `TypeData`.
        match store.get(ty) {
            TypeData::Parameter(parameter) => {
                let result = if let Some(&replacement) = self.bindings.get(parameter) {
                    replacement
                } else if let Some(&value) = self.value_bindings.get(parameter) {
                    store.intern_with_kind(TypeData::Exact(value), KindId::TYPE)
                } else {
                    ty
                };
                memo.types.insert(memo_key, result);
                return Ok(result);
            }
            TypeData::ConstInt(_)
            | TypeData::Exact(_)
            | TypeData::SelfType(_)
            | TypeData::Never
            | TypeData::Unit
            | TypeData::Any
            | TypeData::Nominal { .. }
            | TypeData::StaticDomainForm { .. }
            | TypeData::ClassObject { .. }
            | TypeData::TypeForm(_)
            | TypeData::BoundType(_) => {
                memo.types.insert(memo_key, ty);
                return Ok(ty);
            }
            _ => {}
        }

        let result = match store.get(ty).clone() {
            TypeData::CompleteTypePack { positionals, labeled } => {
                let new_pos = self.try_apply_with_arena_memo(store, arena, positionals, memo, control, depth + 1, peak)?;
                let new_lab = self.try_apply_with_arena_memo(store, arena, labeled, memo, control, depth + 1, peak)?;
                if new_pos == positionals && new_lab == labeled {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.complete_type_pack(new_pos, new_lab)?
                }
            }
            TypeData::TypePackConcat(segments) => {
                let mut changed = false;
                let mut new_segments = Vec::with_capacity(segments.len());
                for &segment in segments.iter() {
                    let next = self.try_apply_with_arena_memo(store, arena, segment, memo, control, depth + 1, peak)?;
                    changed |= next != segment;
                    new_segments.push(next);
                }
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.type_pack_concat_controlled(&new_segments, control, depth, peak)?
                }
            }
            TypeData::LabeledTypePackConcat(segments) => {
                let mut changed = false;
                let mut new_segments = Vec::with_capacity(segments.len());
                for &segment in segments.iter() {
                    let next = self.try_apply_with_arena_memo(store, arena, segment, memo, control, depth + 1, peak)?;
                    changed |= next != segment;
                    new_segments.push(next);
                }
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.labeled_type_pack_concat_controlled(&new_segments, control, depth, peak)?
                }
            }
            TypeData::StaticData(term) => {
                let mut changed = false;
                let arguments = term
                    .arguments
                    .iter()
                    .map(|argument| {
                        control.step()?;
                        match argument {
                            super::store::StaticArgument::Term(argument) => {
                                if let TypeData::Parameter(param_id) = store.get(*argument)
                                    && let Some(&value) = self.value_bindings.get(param_id)
                                {
                                    changed = true;
                                    return Ok(super::store::StaticArgument::Value(value));
                                }
                                let next = self.try_apply_with_arena_memo(store, arena, *argument, memo, control, depth + 1, peak)?;
                                changed |= next != *argument;
                                Ok(super::store::StaticArgument::Term(next))
                            }
                            super::store::StaticArgument::RecordRow(row) => Ok(super::store::StaticArgument::RecordRow(*row)),
                            super::store::StaticArgument::DynamicType => Ok(super::store::StaticArgument::DynamicType),
                            super::store::StaticArgument::Value(value) => Ok(super::store::StaticArgument::Value(*value)),
                        }
                    })
                    .collect::<Result<Vec<_>, ControlledSubstitutionError>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.static_data(term.domain, term.constructor, arguments.into_boxed_slice())?
                }
            }
            TypeData::TupleFromPacks { positionals, labeled } => {
                let new_pos = self.try_apply_with_arena_memo(store, arena, positionals, memo, control, depth + 1, peak)?;
                let new_lab = self.try_apply_with_arena_memo(store, arena, labeled, memo, control, depth + 1, peak)?;
                if new_pos == positionals && new_lab == labeled {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.tuple_from_packs(new_pos, new_lab)?
                }
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                let new_pos = self.try_apply_with_arena_memo(store, arena, positionals, memo, control, depth + 1, peak)?;
                let new_lab = self.try_apply_with_arena_memo(store, arena, labeled, memo, control, depth + 1, peak)?;
                let new_ret = self.try_apply_with_arena_memo(store, arena, return_type, memo, control, depth + 1, peak)?;
                if new_pos == positionals && new_lab == labeled && new_ret == return_type {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.callable_from_packs(new_pos, new_lab, new_ret)?
                }
            }
            TypeData::Applied { origin, arguments } => {
                let subst_origin = self.try_apply_with_arena_memo(store, arena, origin, memo, control, depth + 1, peak)?;
                let mut changed = subst_origin != origin;
                let subst_args = arguments
                    .iter()
                    .map(|argument| {
                        control.step()?;
                        match argument {
                            super::store::StaticArgument::Term(argument) => {
                                if let TypeData::Parameter(param_id) = store.get(*argument)
                                    && let Some(&value) = self.value_bindings.get(param_id)
                                {
                                    changed = true;
                                    return Ok(super::store::StaticArgument::Value(value));
                                }
                                let next = self.try_apply_with_arena_memo(store, arena, *argument, memo, control, depth + 1, peak)?;
                                changed |= next != *argument;
                                Ok(super::store::StaticArgument::Term(next))
                            }
                            super::store::StaticArgument::RecordRow(row) => {
                                let next = self.apply_record_row_with_arena_memo(store, arena, *row, memo, control, depth + 1, peak)?;
                                changed |= next != *row;
                                Ok(super::store::StaticArgument::RecordRow(next))
                            }
                            super::store::StaticArgument::DynamicType => Ok(super::store::StaticArgument::DynamicType),
                            super::store::StaticArgument::Value(value) => Ok(super::store::StaticArgument::Value(*value)),
                        }
                    })
                    .collect::<Result<Vec<_>, ControlledSubstitutionError>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.apply_static_form_with_arena(arena, subst_origin, &subst_args)?
                }
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let mut changed = false;
                let arguments = arguments
                    .iter()
                    .map(|argument| {
                        control.step()?;
                        match argument {
                            super::store::StaticArgument::Term(argument) => {
                                if let TypeData::Parameter(param_id) = store.get(*argument)
                                    && let Some(&value) = self.value_bindings.get(param_id)
                                {
                                    changed = true;
                                    return Ok(super::store::StaticArgument::Value(value));
                                }
                                let next = self.try_apply_with_arena_memo(store, arena, *argument, memo, control, depth + 1, peak)?;
                                changed |= next != *argument;
                                Ok(super::store::StaticArgument::Term(next))
                            }
                            super::store::StaticArgument::RecordRow(row) => {
                                let next = self.apply_record_row_with_arena_memo(store, arena, *row, memo, control, depth + 1, peak)?;
                                changed |= next != *row;
                                Ok(super::store::StaticArgument::RecordRow(next))
                            }
                            super::store::StaticArgument::DynamicType => Ok(super::store::StaticArgument::DynamicType),
                            super::store::StaticArgument::Value(value) => Ok(super::store::StaticArgument::Value(*value)),
                        }
                    })
                    .collect::<Result<Vec<_>, ControlledSubstitutionError>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.intern_with_kind(
                        TypeData::StaticApplication {
                            definition,
                            arguments: arguments.into_boxed_slice(),
                            result_kind,
                        },
                        result_kind,
                    )
                }
            }
            TypeData::Tuple(tuple) => {
                let mut changed = false;
                let subst_elements = tuple
                    .elements
                    .iter()
                    .map(|elem| {
                        let next = self.try_apply_with_arena_memo(store, arena, elem.ty, memo, control, depth + 1, peak)?;
                        changed |= next != elem.ty;
                        Ok(TupleTypeElement {
                            label: elem.label.clone(),
                            ty: next,
                        })
                    })
                    .collect::<Result<Vec<_>, ControlledSubstitutionError>>()?;
                let pos_rem = match tuple.positional_remainder {
                    AnonymousTupleRemainder::Typed(t) => {
                        let next = self.try_apply_with_arena_memo(store, arena, t, memo, control, depth + 1, peak)?;
                        changed |= next != t;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    rem => rem,
                };
                let lab_rem = match tuple.labeled_remainder {
                    AnonymousTupleRemainder::Typed(t) => {
                        let next = self.try_apply_with_arena_memo(store, arena, t, memo, control, depth + 1, peak)?;
                        changed |= next != t;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    rem => rem,
                };
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.open_tuple(subst_elements.into_boxed_slice(), pos_rem, lab_rem)
                }
            }
            TypeData::Callable(callable) => {
                let mut changed = false;
                let params = callable
                    .parameters
                    .iter()
                    .map(|p| {
                        let next = self.try_apply_with_arena_memo(store, arena, p.ty, memo, control, depth + 1, peak)?;
                        changed |= next != p.ty;
                        Ok(CallableParameterType {
                            label: p.label.clone(),
                            ty: next,
                            rest: p.rest,
                            rest_value: p.rest_value,
                        })
                    })
                    .collect::<Result<Vec<_>, ControlledSubstitutionError>>()?;
                let return_type = self.try_apply_with_arena_memo(store, arena, callable.return_type, memo, control, depth + 1, peak)?;
                changed |= return_type != callable.return_type;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.callable(CallableType {
                        parameters: params.into_boxed_slice(),
                        return_type,
                    })
                }
            }
            TypeData::TypeMemberProjection(projection)
                if projection.arguments.is_empty() && matches!(projection.subject, super::type_member::ProjectionSubject::Type(_)) =>
            {
                let super::type_member::ProjectionSubject::Type(subject) = projection.subject else {
                    unreachable!()
                };
                let new_subject = self.try_apply_with_arena_memo(store, arena, subject, memo, control, depth + 1, peak)?;
                if new_subject == subject {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    match projection.selector {
                        super::type_member::TypeMemberSelector::Named(name) if name.as_ref() == "Positionals" => {
                            store.project_positionals_controlled(new_subject, control, depth, peak)?
                        }
                        super::type_member::TypeMemberSelector::Named(name) if name.as_ref() == "Labeled" => {
                            store.project_labeled_controlled(new_subject, control, depth, peak)?
                        }
                        _ => self.apply_with_arena_memo(store, arena, ty, memo, control, depth, peak)?,
                    }
                }
            }
            _ => self.apply_with_arena_memo(store, arena, ty, memo, control, depth, peak)?,
        };
        control.poll()?;
        memo.types.insert(memo_key, result);
        Ok(result)
    }

    /// Recursively applies this substitution to a `RecordRowId`.
    pub fn apply_record_row(&self, store: &mut TypeStore, row_id: crate::types::id::RecordRowId) -> crate::types::id::RecordRowId {
        if self.is_empty() {
            return row_id;
        }
        store.with_active_lambda_arena(|store, arena| self.apply_record_row_with_arena(store, arena, row_id))
    }

    fn apply_record_row_with_arena(
        &self,
        store: &mut TypeStore,
        arena: &mut TypeLambdaArena,
        row_id: crate::types::id::RecordRowId,
    ) -> crate::types::id::RecordRowId {
        let mut memo = TypeSubstitutionMemo::default();
        self.apply_record_row_with_arena_memo(store, arena, row_id, &mut memo, &mut DiscoveryControl::unbounded(), 0, &mut 0)
            .expect("unbounded row substitution cannot stop")
    }

    fn apply_record_row_with_arena_memo(
        &self,
        store: &mut TypeStore,
        arena: &mut TypeLambdaArena,
        row_id: crate::types::id::RecordRowId,
        memo: &mut TypeSubstitutionMemo,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<RecordRowId, DiscoveryStop> {
        control.enter(depth, peak)?;
        let memo_key = (row_id, if control.is_metered() { depth } else { 0 });
        if self.is_empty() {
            return Ok(row_id);
        }
        if let Some(&cached) = memo.rows.get(&memo_key) {
            return Ok(cached);
        }
        let (fields, tail) = {
            let row = store.record_row(row_id);
            (row.fields.to_vec(), row.tail)
        };
        let mut changed = false;
        let subst_fields: Vec<RecordRowField> = fields
            .into_iter()
            .map(|field| {
                let next = self.apply_with_arena_memo(store, arena, field.ty, memo, control, depth + 1, peak)?;
                changed |= next != field.ty;
                Ok(RecordRowField {
                    key: field.key,
                    ty: next,
                    presence: field.presence,
                })
            })
            .collect::<Result<Vec<_>, DiscoveryStop>>()?;
        let subst_tail = match tail {
            RecordRowTail::Closed => RecordRowTail::Closed,
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
                let next = self.apply_with_arena_memo(store, arena, key_type, memo, control, depth + 1, peak)?;
                changed |= next != key_type;
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type: next })
            }
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                let next_k = self.apply_with_arena_memo(store, arena, key_type, memo, control, depth + 1, peak)?;
                let next_v = self.apply_with_arena_memo(store, arena, value_type, memo, control, depth + 1, peak)?;
                changed |= next_k != key_type || next_v != value_type;
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: next_k,
                    value_type: next_v,
                })
            }
            RecordRowTail::Parameter(param) => RecordRowTail::Parameter(param),
            RecordRowTail::Projection(proj) => {
                let next = self.apply_with_arena_memo(store, arena, proj, memo, control, depth + 1, peak)?;
                changed |= next != proj;
                RecordRowTail::Projection(next)
            }
        };
        let result = if !changed {
            row_id
        } else {
            store
                .record_row_checked(subst_fields, subst_tail)
                .expect("type substitution must preserve canonical Record-row invariants")
        };
        control.poll()?;
        memo.rows.insert(memo_key, result);
        Ok(result)
    }

    /// Recursively applies this substitution to `ty`.
    pub fn apply(&self, store: &mut TypeStore, ty: TypeId) -> TypeId {
        if self.is_empty() {
            return ty;
        }
        store.with_active_lambda_arena(|store, arena| self.apply_with_arena(store, arena, ty))
    }

    pub(crate) fn apply_with_arena(&self, store: &mut TypeStore, arena: &mut TypeLambdaArena, ty: TypeId) -> TypeId {
        self.apply_with_arena_controlled(store, arena, ty, &mut DiscoveryControl::unbounded(), 0, &mut 0)
            .expect("unbounded substitution cannot stop")
    }

    /// Preserve the legacy reconstruction policy when a scoped capture
    /// re-enters canonical substitution, but retain its enclosing control.
    pub(crate) fn apply_with_arena_controlled(
        &self,
        store: &mut TypeStore,
        arena: &mut TypeLambdaArena,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, DiscoveryStop> {
        control.poll()?;
        if self.is_empty() {
            return Ok(ty);
        }
        self.apply_with_arena_memo(store, arena, ty, &mut TypeSubstitutionMemo::default(), control, depth, peak)
    }

    fn apply_with_arena_memo(
        &self,
        store: &mut TypeStore,
        arena: &mut TypeLambdaArena,
        ty: TypeId,
        memo: &mut TypeSubstitutionMemo,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, DiscoveryStop> {
        control.enter(depth, peak)?;
        let memo_key = (ty, if control.is_metered() { depth } else { 0 }, false);
        if self.is_empty() {
            return Ok(ty);
        }
        if let Some(&cached) = memo.types.get(&memo_key) {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionSubtreesSkipped, 1);
            return Ok(cached);
        }
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesVisited, 1);

        // Leaf fast-path without cloning `TypeData`.
        match store.get(ty) {
            TypeData::Parameter(param_id) => {
                let result = if let Some(&replacement) = self.bindings.get(param_id) {
                    replacement
                } else if let Some(&value) = self.value_bindings.get(param_id) {
                    store.intern_with_kind(TypeData::Exact(value), KindId::TYPE)
                } else {
                    ty
                };
                memo.types.insert(memo_key, result);
                return Ok(result);
            }
            TypeData::ConstInt(_)
            | TypeData::Exact(_)
            | TypeData::SelfType(_)
            | TypeData::Never
            | TypeData::Unit
            | TypeData::Any
            | TypeData::Nominal { .. }
            | TypeData::StaticDomainForm { .. }
            | TypeData::ClassObject { .. }
            | TypeData::TypeForm(_)
            | TypeData::BoundType(_) => {
                memo.types.insert(memo_key, ty);
                return Ok(ty);
            }
            _ => {}
        }

        // Computing a cold dependency summary recursively is not yet a
        // controlled operation. The proof path traverses the actual terms.
        let free_deps = if control.is_metered() {
            super::store::FreeTypeDeps::Unknown
        } else {
            store.free_type_deps(ty)
        };
        let is_disjoint = match &free_deps {
            super::store::FreeTypeDeps::Closed => true,
            super::store::FreeTypeDeps::Params(params) => params
                .iter()
                .all(|param| !self.bindings.contains_key(param) && !self.value_bindings.contains_key(param)),
            super::store::FreeTypeDeps::Unknown => false,
        };
        if is_disjoint {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionSummaryHits, 1);
            memo.types.insert(memo_key, ty);
            return Ok(ty);
        }

        let result = match store.get(ty).clone() {
            TypeData::Applied { origin, arguments } => {
                let subst_origin = self.apply_with_arena_memo(store, arena, origin, memo, control, depth + 1, peak)?;
                let mut changed = subst_origin != origin;
                let subst_args = arguments
                    .iter()
                    .map(|argument| {
                        control.step()?;
                        Ok(match argument {
                            super::store::StaticArgument::Term(argument) => {
                                if let TypeData::Parameter(param_id) = store.get(*argument)
                                    && let Some(&value) = self.value_bindings.get(param_id)
                                {
                                    changed = true;
                                    return Ok(super::store::StaticArgument::Value(value));
                                }
                                let next = self.apply_with_arena_memo(store, arena, *argument, memo, control, depth + 1, peak)?;
                                changed |= next != *argument;
                                super::store::StaticArgument::Term(next)
                            }
                            super::store::StaticArgument::RecordRow(row) => {
                                let next = self.apply_record_row_with_arena_memo(store, arena, *row, memo, control, depth + 1, peak)?;
                                changed |= next != *row;
                                super::store::StaticArgument::RecordRow(next)
                            }
                            super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                            super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.apply_static_form_with_arena(arena, subst_origin, &subst_args).unwrap_or(ty)
                }
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let mut changed = false;
                let arguments = arguments
                    .iter()
                    .map(|argument| {
                        control.step()?;
                        Ok(match argument {
                            super::store::StaticArgument::Term(argument) => {
                                if let TypeData::Parameter(param_id) = store.get(*argument)
                                    && let Some(&value) = self.value_bindings.get(param_id)
                                {
                                    changed = true;
                                    return Ok(super::store::StaticArgument::Value(value));
                                }
                                let next = self.apply_with_arena_memo(store, arena, *argument, memo, control, depth + 1, peak)?;
                                changed |= next != *argument;
                                super::store::StaticArgument::Term(next)
                            }
                            super::store::StaticArgument::RecordRow(row) => {
                                let next = self.apply_record_row_with_arena_memo(store, arena, *row, memo, control, depth + 1, peak)?;
                                changed |= next != *row;
                                super::store::StaticArgument::RecordRow(next)
                            }
                            super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                            super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.intern_with_kind(
                        TypeData::StaticApplication {
                            definition,
                            arguments: arguments.into_boxed_slice(),
                            result_kind,
                        },
                        result_kind,
                    )
                }
            }
            TypeData::ExactCase { variant, enum_type } => {
                let subst_enum = self.apply_with_arena_memo(store, arena, enum_type, memo, control, depth + 1, peak)?;
                if subst_enum == enum_type {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    let variant_id = store.variant_identity(variant).clone();
                    store.exact_case_type(&variant_id, subst_enum).unwrap_or(ty)
                }
            }
            TypeData::Union(members) => {
                let mut changed = false;
                let subst_members: Vec<TypeId> = members
                    .iter()
                    .map(|&m| {
                        let next = self.apply_with_arena_memo(store, arena, m, memo, control, depth + 1, peak)?;
                        changed |= next != m;
                        Ok(next)
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.union(&subst_members)
                }
            }
            TypeData::Intersection(members) => {
                let mut changed = false;
                let subst_members: Vec<TypeId> = members
                    .iter()
                    .map(|&m| {
                        let next = self.apply_with_arena_memo(store, arena, m, memo, control, depth + 1, peak)?;
                        changed |= next != m;
                        Ok(next)
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.intersection(&subst_members)
                }
            }
            TypeData::Tuple(tuple) => {
                let mut changed = false;
                let subst_elements: Vec<TupleTypeElement> = tuple
                    .elements
                    .iter()
                    .map(|elem| {
                        let next = self.apply_with_arena_memo(store, arena, elem.ty, memo, control, depth + 1, peak)?;
                        changed |= next != elem.ty;
                        Ok(TupleTypeElement {
                            label: elem.label.clone(),
                            ty: next,
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                let pos_rem = match tuple.positional_remainder {
                    AnonymousTupleRemainder::Typed(t) => {
                        let next = self.apply_with_arena_memo(store, arena, t, memo, control, depth + 1, peak)?;
                        changed |= next != t;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    rem => rem,
                };
                let lab_rem = match tuple.labeled_remainder {
                    AnonymousTupleRemainder::Typed(t) => {
                        let next = self.apply_with_arena_memo(store, arena, t, memo, control, depth + 1, peak)?;
                        changed |= next != t;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    rem => rem,
                };
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.open_tuple(subst_elements.into_boxed_slice(), pos_rem, lab_rem)
                }
            }
            TypeData::Record(row_id) => {
                let subst_row = self.apply_record_row_with_arena_memo(store, arena, row_id, memo, control, depth + 1, peak)?;
                if subst_row == row_id {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.intern_with_kind(TypeData::Record(subst_row), KindId::TYPE)
                }
            }
            TypeData::Surface(row_id) | TypeData::SurfaceRow(row_id) | TypeData::RecursiveSurface(row_id) => {
                let kind_tag = store.get(ty).clone();
                let mapped = store.map_surface_row(
                    row_id,
                    |s, child| self.apply_with_arena_memo(s, arena, child, memo, control, depth + 1, peak),
                    |_, param| {
                        Ok(match self.bindings.get(&param) {
                            Some(bound) => SurfaceRowTail::Projection(*bound),
                            None => SurfaceRowTail::Parameter(param),
                        })
                    },
                )?;
                if mapped == row_id {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    match kind_tag {
                        TypeData::Surface(_) => store.surface_from_row(mapped),
                        TypeData::SurfaceRow(_) => store.surface_row_type(mapped),
                        TypeData::RecursiveSurface(_) => store.recursive_surface(mapped),
                        _ => unreachable!(),
                    }
                }
            }
            TypeData::SurfaceSelf(binder) => store.surface_self(binder),
            TypeData::Callable(callable) => {
                let mut changed = false;
                let params: Vec<CallableParameterType> = callable
                    .parameters
                    .iter()
                    .map(|p| {
                        let next = self.apply_with_arena_memo(store, arena, p.ty, memo, control, depth + 1, peak)?;
                        changed |= next != p.ty;
                        Ok(CallableParameterType {
                            label: p.label.clone(),
                            ty: next,
                            rest: p.rest,
                            rest_value: p.rest_value,
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                let return_type = self.apply_with_arena_memo(store, arena, callable.return_type, memo, control, depth + 1, peak)?;
                changed |= return_type != callable.return_type;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.callable(CallableType {
                        parameters: params.into_boxed_slice(),
                        return_type,
                    })
                }
            }
            TypeData::Family(fid) => {
                let family = store.get_family(fid).clone();
                let mut changed = false;
                let subst_members: Vec<crate::types::family::FamilyMemberType> = family
                    .members
                    .iter()
                    .map(|m| {
                        let next = self.apply_with_arena_memo(store, arena, m.ty, memo, control, depth + 1, peak)?;
                        changed |= next != m.ty;
                        Ok(crate::types::family::FamilyMemberType {
                            operation: m.operation.clone(),
                            member_kind: m.member_kind,
                            ty: next,
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.family_type(subst_members).unwrap_or(ty)
                }
            }
            TypeData::AssociatedProjection(projection) => {
                let subject = self.apply_with_arena_memo(store, arena, projection.subject, memo, control, depth + 1, peak)?;
                let mut changed = subject != projection.subject;
                let arguments = projection
                    .trait_ref
                    .arguments
                    .iter()
                    .map(|&argument| {
                        let next = self.apply_with_arena_memo(store, arena, argument, memo, control, depth + 1, peak)?;
                        changed |= next != argument;
                        Ok(next)
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.associated_projection(
                        subject,
                        crate::traits::TraitRef::new(projection.trait_ref.declaration, arguments.into_boxed_slice()),
                        projection.requirement,
                    )
                }
            }
            TypeData::TypeMemberProjection(projection) => {
                let kind = store.kind_of(ty);
                let mut changed = false;
                let subject = match &projection.subject {
                    super::type_member::ProjectionSubject::Type(sub_ty) => {
                        let next = self.apply_with_arena_memo(store, arena, *sub_ty, memo, control, depth + 1, peak)?;
                        changed |= next != *sub_ty;
                        super::type_member::ProjectionSubject::Type(next)
                    }
                    super::type_member::ProjectionSubject::RecordRow(row_id) => {
                        let subst_row = self.apply_record_row_with_arena_memo(store, arena, *row_id, memo, control, depth + 1, peak)?;
                        changed |= subst_row != *row_id;
                        super::type_member::ProjectionSubject::RecordRow(subst_row)
                    }
                };
                let arguments = projection
                    .arguments
                    .iter()
                    .map(|arg| {
                        control.step()?;
                        Ok(match arg {
                            super::type_member::TypeMemberArgument::Type(arg_ty) => {
                                let next = self.apply_with_arena_memo(store, arena, *arg_ty, memo, control, depth + 1, peak)?;
                                changed |= next != *arg_ty;
                                super::type_member::TypeMemberArgument::Type(next)
                            }
                            super::type_member::TypeMemberArgument::Const(c) => super::type_member::TypeMemberArgument::Const(c.clone()),
                            super::type_member::TypeMemberArgument::RecordRow(row_id) => {
                                let subst_row = self.apply_record_row_with_arena_memo(store, arena, *row_id, memo, control, depth + 1, peak)?;
                                changed |= subst_row != *row_id;
                                super::type_member::TypeMemberArgument::RecordRow(subst_row)
                            }
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.type_member_projection(
                        super::type_member::TypeLevelProjection {
                            subject,
                            selector: projection.selector.clone(),
                            arguments: arguments.into_boxed_slice(),
                            source_declaration: projection.source_declaration.clone(),
                            viewer: projection.viewer.clone(),
                        },
                        kind,
                    )
                }
            }
            TypeData::Lambda(lambda_id) => {
                let specialized = arena.substitute_free_types_controlled(lambda_id, self, store, control, depth, peak)?;
                if specialized == lambda_id {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    let lambda = arena.get_lambda(specialized).clone();
                    let kind = if lambda.parameter_kinds.is_empty() {
                        lambda.result_kind
                    } else {
                        store.arrow_kind_from_kinds(&lambda.parameter_kinds, lambda.result_kind)
                    };
                    store.intern_with_kind(TypeData::Lambda(specialized), kind)
                }
            }
            TypeData::TypePack(elements) => {
                let mut changed = false;
                let subst_elements: Vec<TypeId> = elements
                    .iter()
                    .map(|&elem| {
                        let next = self.apply_with_arena_memo(store, arena, elem, memo, control, depth + 1, peak)?;
                        changed |= next != elem;
                        Ok(next)
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    super::store::ControlledPackError::separate(store.type_pack_controlled(subst_elements.into_boxed_slice(), control))?.unwrap_or(ty)
                }
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                let mut changed = false;
                let fixed = fixed
                    .iter()
                    .map(|&elem| {
                        let next = self.apply_with_arena_memo(store, arena, elem, memo, control, depth + 1, peak)?;
                        changed |= next != elem;
                        Ok(next)
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                let remainder = match remainder {
                    AnonymousTupleRemainder::Typed(inner) => {
                        let next = self.apply_with_arena_memo(store, arena, inner, memo, control, depth + 1, peak)?;
                        changed |= next != inner;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    remainder => remainder,
                };
                if !changed {
                    ty
                } else {
                    store.open_type_pack(fixed.into_boxed_slice(), remainder).unwrap_or(ty)
                }
            }
            TypeData::LabeledTypePack(elements) => {
                let mut changed = false;
                let subst_elements: Vec<crate::types::store::LabeledTypePackElement> = elements
                    .iter()
                    .map(|elem| {
                        let next = self.apply_with_arena_memo(store, arena, elem.element, memo, control, depth + 1, peak)?;
                        changed |= next != elem.element;
                        Ok(crate::types::store::LabeledTypePackElement {
                            label: elem.label.clone(),
                            element: next,
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    super::store::ControlledPackError::separate(store.labeled_type_pack_controlled(subst_elements.into_boxed_slice(), control))?.unwrap_or(ty)
                }
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                let mut changed = false;
                let fixed = fixed
                    .iter()
                    .map(|elem| {
                        let next = self.apply_with_arena_memo(store, arena, elem.element, memo, control, depth + 1, peak)?;
                        changed |= next != elem.element;
                        Ok(crate::types::store::LabeledTypePackElement {
                            label: elem.label.clone(),
                            element: next,
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                let remainder = match remainder {
                    AnonymousTupleRemainder::Typed(inner) => {
                        let next = self.apply_with_arena_memo(store, arena, inner, memo, control, depth + 1, peak)?;
                        changed |= next != inner;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    remainder => remainder,
                };
                if !changed {
                    ty
                } else {
                    store.open_labeled_type_pack(fixed.into_boxed_slice(), remainder).unwrap_or(ty)
                }
            }
            TypeData::Pack(pack) => {
                let mut changed = false;
                let subst_elements: Vec<super::store::PackTypeElement> = pack
                    .elements
                    .iter()
                    .map(|elem| {
                        let next = self.apply_with_arena_memo(store, arena, elem.ty, memo, control, depth + 1, peak)?;
                        changed |= next != elem.ty;
                        Ok(super::store::PackTypeElement {
                            label: elem.label.clone(),
                            ty: next,
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                let pos_rem = match pack.positional_remainder {
                    AnonymousTupleRemainder::Typed(t) => {
                        let next = self.apply_with_arena_memo(store, arena, t, memo, control, depth + 1, peak)?;
                        changed |= next != t;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    rem => rem,
                };
                let lab_rem = match pack.labeled_remainder {
                    AnonymousTupleRemainder::Typed(t) => {
                        let next = self.apply_with_arena_memo(store, arena, t, memo, control, depth + 1, peak)?;
                        changed |= next != t;
                        AnonymousTupleRemainder::Typed(next)
                    }
                    rem => rem,
                };
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.open_pack(subst_elements.into_boxed_slice(), pos_rem, lab_rem).unwrap_or(ty)
                }
            }
            TypeData::PackFromPacks { positionals, labeled } => {
                let subst_pos = self.apply_with_arena_memo(store, arena, positionals, memo, control, depth + 1, peak)?;
                let subst_lab = self.apply_with_arena_memo(store, arena, labeled, memo, control, depth + 1, peak)?;
                if subst_pos == positionals && subst_lab == labeled {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.pack_from_packs(subst_pos, subst_lab).unwrap_or(ty)
                }
            }
            TypeData::TupleFromPacks { positionals, labeled } => {
                let subst_pos = self.apply_with_arena_memo(store, arena, positionals, memo, control, depth + 1, peak)?;
                let subst_lab = self.apply_with_arena_memo(store, arena, labeled, memo, control, depth + 1, peak)?;
                if subst_pos == positionals && subst_lab == labeled {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.tuple_from_packs(subst_pos, subst_lab).unwrap_or(ty)
                }
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                let subst_pos = self.apply_with_arena_memo(store, arena, positionals, memo, control, depth + 1, peak)?;
                let subst_lab = self.apply_with_arena_memo(store, arena, labeled, memo, control, depth + 1, peak)?;
                let subst_ret = self.apply_with_arena_memo(store, arena, return_type, memo, control, depth + 1, peak)?;
                if subst_pos == positionals && subst_lab == labeled && subst_ret == return_type {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.callable_from_packs(subst_pos, subst_lab, subst_ret).unwrap_or(ty)
                }
            }
            TypeData::CompleteTypePack { .. } | TypeData::TypePackConcat(_) | TypeData::LabeledTypePackConcat(_) => {
                // C2 source forms must use `try_apply`; legacy callers retain
                // their existing infallible precondition until P2 migrates them.
                match self.try_apply_with_arena_memo(store, arena, ty, memo, control, depth, peak) {
                    Ok(result) => result,
                    Err(ControlledSubstitutionError::Formation(_)) => ty,
                    Err(ControlledSubstitutionError::Stopped(stop)) => return Err(stop),
                }
            }
            TypeData::StaticData(term) => {
                let mut changed = false;
                let arguments = term
                    .arguments
                    .iter()
                    .map(|argument| {
                        control.step()?;
                        Ok(match argument {
                            super::store::StaticArgument::Term(argument) => {
                                if let TypeData::Parameter(param_id) = store.get(*argument)
                                    && let Some(&value) = self.value_bindings.get(param_id)
                                {
                                    changed = true;
                                    return Ok(super::store::StaticArgument::Value(value));
                                }
                                let next = self.apply_with_arena_memo(store, arena, *argument, memo, control, depth + 1, peak)?;
                                changed |= next != *argument;
                                super::store::StaticArgument::Term(next)
                            }
                            super::store::StaticArgument::RecordRow(row) => super::store::StaticArgument::RecordRow(*row),
                            super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                            super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                        })
                    })
                    .collect::<Result<Vec<_>, DiscoveryStop>>()?;
                if !changed {
                    ty
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionNodesRebuilt, 1);
                    store.static_data(term.domain, term.constructor, arguments.into_boxed_slice()).unwrap_or(ty)
                }
            }
            TypeData::Existential { trait_ref, associated } => {
                let mut arguments = Vec::with_capacity(trait_ref.arguments.len());
                for &argument in trait_ref.arguments.iter() {
                    arguments.push(self.apply_with_arena_memo(store, arena, argument, memo, control, depth + 1, peak)?);
                }
                let mut bindings = Vec::with_capacity(associated.len());
                for (requirement, ty) in associated.iter() {
                    bindings.push((
                        requirement.clone(),
                        self.apply_with_arena_memo(store, arena, *ty, memo, control, depth + 1, peak)?,
                    ));
                }
                store.existential(crate::traits::TraitRef::new(trait_ref.declaration, arguments), bindings)
            }
            TypeData::Parameter(_)
            | TypeData::ConstInt(_)
            | TypeData::Exact(_)
            | TypeData::SelfType(_)
            | TypeData::Never
            | TypeData::Unit
            | TypeData::Any
            | TypeData::Nominal { .. }
            | TypeData::StaticDomainForm { .. }
            | TypeData::ClassObject { .. }
            | TypeData::TypeForm(_)
            | TypeData::BoundType(_) => ty,
        };
        control.poll()?;
        memo.types.insert(memo_key, result);
        Ok(result)
    }
}

/// Builds a substitution from declaration generic signature and applied type arguments.
pub fn substitution_for_applied(declarations: &DeclarationTypeTable, store: &TypeStore, mut applied: TypeId) -> Option<TypeSubstitution> {
    while let TypeData::ExactCase { enum_type, .. } = store.get(applied) {
        applied = *enum_type;
    }

    let (origin, arguments) = match store.get(applied) {
        TypeData::Applied { origin, arguments } => (*origin, arguments),
        _ => return None,
    };

    let mut base = origin;
    while let TypeData::Applied { origin: next, .. } = store.get(base) {
        base = *next;
    }

    if let TypeData::Nominal { declaration } = store.get(base) {
        if let Some(info) = declarations.get(declaration) {
            if let Some(sig) = &info.generic_signature {
                let mut subst = TypeSubstitution::new();
                for (&param_id, argument) in sig.parameters.iter().zip(arguments.iter()) {
                    match argument {
                        super::store::StaticArgument::Term(arg_ty) => subst.bind(param_id, *arg_ty),
                        super::store::StaticArgument::Value(value) => subst.bind_value(param_id, *value),
                        _ => {}
                    }
                }
                return Some(subst);
            }
        }
    }

    None
}

/// Specializes owner-relative `Self` without changing inference or binder identities.
pub fn specialize_self_type_term(store: &mut TypeStore, declarations: &DeclarationTypeTable, receiver: TypeId, term: &TypeTerm) -> TypeTerm {
    let ty = match term {
        TypeTerm::Canonical(ty) => *ty,
        TypeTerm::SelfType(term) => store.self_type(term.clone()),
        TypeTerm::Infer(_) => return term.clone(),
    };
    TypeTerm::Canonical(specialize_self_type(store, declarations, receiver, ty))
}

/// Specializes every operand and trait argument of a generic constraint.
pub fn specialize_self_generic_constraint(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    receiver: TypeId,
    constraint: &GenericConstraint,
) -> GenericConstraint {
    super::parameter::map_generic_constraint(
        constraint,
        store,
        |store, ty| specialize_self_type(store, declarations, receiver, ty),
        |store, term| specialize_self_type_term(store, declarations, receiver, &TypeTerm::SelfType(term.clone())),
    )
}

fn specialize_self_row(store: &mut TypeStore, declarations: &DeclarationTypeTable, receiver: TypeId, row_id: RecordRowId) -> RecordRowId {
    let row = store.record_row(row_id).clone();
    let fields = row
        .fields
        .into_iter()
        .map(|field| RecordRowField {
            key: field.key,
            ty: specialize_self_type(store, declarations, receiver, field.ty),
            presence: field.presence,
        })
        .collect::<Vec<_>>();
    let tail = match row.tail {
        RecordRowTail::Closed => RecordRowTail::Closed,
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
            key_type: specialize_self_type(store, declarations, receiver, key_type),
        }),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
            key_type: specialize_self_type(store, declarations, receiver, key_type),
            value_type: specialize_self_type(store, declarations, receiver, value_type),
        }),
        RecordRowTail::Parameter(parameter) => RecordRowTail::Parameter(parameter),
        RecordRowTail::Projection(projection) => RecordRowTail::Projection(specialize_self_type(store, declarations, receiver, projection)),
    };
    store
        .record_row_checked(fields, tail)
        .expect("Self specialization must preserve canonical Record-row invariants")
}

/// Specializes `Self` type terms within `ty` based on the concrete `receiver` type.
pub fn specialize_self_type(store: &mut TypeStore, declarations: &DeclarationTypeTable, receiver: TypeId, ty: TypeId) -> TypeId {
    match store.get(ty).clone() {
        TypeData::SelfType(term) => match term.role {
            crate::types::parameter::SelfRole::ReceiverValue => receiver,
            crate::types::parameter::SelfRole::InstanceType => match store.get(receiver).clone() {
                TypeData::ClassObject { declaration } => {
                    let Some(form) = declarations.form(&declaration) else { return ty };
                    let Some(signature) = declarations.generic_signature(&declaration) else {
                        return form;
                    };
                    let arguments = signature
                        .parameters
                        .iter()
                        .map(|&parameter| store.parameter_form(parameter))
                        .collect::<Vec<_>>();
                    store.apply_type_form(form, &arguments).unwrap_or(form)
                }
                TypeData::Nominal { .. } | TypeData::Applied { .. } => receiver,
                // Root enum behavior (`impl Root` or inline root methods)
                // denotes `Self` at the enclosing specialized enum root, never
                // the unsaturated nominal declaration or a narrower case.
                TypeData::ExactCase { enum_type, .. } => enum_type,
                // Structural Tuple receivers are instances of the canonical
                // Tuple declaration, not the unsaturated nominal form.
                // In particular, Self::Element must retain the visible lanes
                // before any contextual inference or literal-key refinement.
                TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit
                    if term.owner == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple)
                        && term.side == crate::identity::DispatchSide::Instance =>
                {
                    receiver
                }
                _ => match declarations.form(&term.owner) {
                    Some(form) => form,
                    None => ty,
                },
            },
        },
        TypeData::Applied { origin, arguments } => {
            let subst_origin = specialize_self_type(store, declarations, receiver, origin);
            let subst_args = arguments
                .iter()
                .map(|argument| match argument {
                    super::store::StaticArgument::Term(argument) => {
                        super::store::StaticArgument::Term(specialize_self_type(store, declarations, receiver, *argument))
                    }
                    super::store::StaticArgument::RecordRow(row) => {
                        super::store::StaticArgument::RecordRow(specialize_self_row(store, declarations, receiver, *row))
                    }
                    super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                    super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                })
                .collect::<Vec<_>>();
            store.apply_static_form(subst_origin, &subst_args).unwrap_or(ty)
        }
        TypeData::StaticApplication {
            definition,
            arguments,
            result_kind,
        } => {
            let arguments = arguments
                .iter()
                .map(|argument| match argument {
                    super::store::StaticArgument::Term(argument) => {
                        super::store::StaticArgument::Term(specialize_self_type(store, declarations, receiver, *argument))
                    }
                    super::store::StaticArgument::RecordRow(row) => {
                        super::store::StaticArgument::RecordRow(specialize_self_row(store, declarations, receiver, *row))
                    }
                    super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                    super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.intern_with_kind(
                TypeData::StaticApplication {
                    definition,
                    arguments,
                    result_kind,
                },
                result_kind,
            )
        }
        TypeData::ExactCase { variant, enum_type } => {
            let subst_enum = specialize_self_type(store, declarations, receiver, enum_type);
            let variant_id = store.variant_identity(variant).clone();
            store.exact_case_type(&variant_id, subst_enum).unwrap_or(ty)
        }
        TypeData::AssociatedProjection(projection) => {
            let subject = specialize_self_type(store, declarations, receiver, projection.subject);
            let arguments = projection
                .trait_ref
                .arguments
                .iter()
                .map(|&argument| specialize_self_type(store, declarations, receiver, argument))
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.associated_projection(
                subject,
                crate::traits::TraitRef::new(projection.trait_ref.declaration, arguments),
                projection.requirement,
            )
        }
        TypeData::TypeMemberProjection(projection) => {
            let kind = store.kind_of(ty);
            let subject = match &projection.subject {
                super::type_member::ProjectionSubject::Type(sub_ty) => {
                    super::type_member::ProjectionSubject::Type(specialize_self_type(store, declarations, receiver, *sub_ty))
                }
                super::type_member::ProjectionSubject::RecordRow(row_id) => {
                    super::type_member::ProjectionSubject::RecordRow(specialize_self_row(store, declarations, receiver, *row_id))
                }
            };
            let arguments = projection
                .arguments
                .iter()
                .map(|arg| match arg {
                    super::type_member::TypeMemberArgument::Type(arg_ty) => {
                        super::type_member::TypeMemberArgument::Type(specialize_self_type(store, declarations, receiver, *arg_ty))
                    }
                    super::type_member::TypeMemberArgument::Const(c) => super::type_member::TypeMemberArgument::Const(c.clone()),
                    super::type_member::TypeMemberArgument::RecordRow(row_id) => {
                        super::type_member::TypeMemberArgument::RecordRow(specialize_self_row(store, declarations, receiver, *row_id))
                    }
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.type_member_projection(
                super::type_member::TypeLevelProjection {
                    subject,
                    selector: projection.selector.clone(),
                    arguments,
                    source_declaration: projection.source_declaration.clone(),
                    viewer: projection.viewer.clone(),
                },
                kind,
            )
        }
        TypeData::Union(members) => {
            let subst_members: Vec<TypeId> = members.iter().map(|&m| specialize_self_type(store, declarations, receiver, m)).collect();
            store.union(&subst_members)
        }
        TypeData::Intersection(members) => {
            let subst_members: Vec<TypeId> = members.iter().map(|&m| specialize_self_type(store, declarations, receiver, m)).collect();
            store.intersection(&subst_members)
        }
        TypeData::Tuple(tuple) => {
            let subst_elements: Vec<TupleTypeElement> = tuple
                .elements
                .iter()
                .map(|elem| TupleTypeElement {
                    label: elem.label.clone(),
                    ty: specialize_self_type(store, declarations, receiver, elem.ty),
                })
                .collect();
            let pos_rem = match tuple.positional_remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(specialize_self_type(store, declarations, receiver, t)),
                rem => rem,
            };
            let lab_rem = match tuple.labeled_remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(specialize_self_type(store, declarations, receiver, t)),
                rem => rem,
            };
            store.open_tuple(subst_elements.into_boxed_slice(), pos_rem, lab_rem)
        }
        TypeData::Record(row_id) => {
            let row_id = specialize_self_row(store, declarations, receiver, row_id);
            let row = store.record_row(row_id).clone();
            store
                .record_row_type_checked(row.fields.to_vec(), row.tail)
                .expect("Self specialization must preserve canonical Record-row invariants")
        }
        TypeData::Surface(row_id) | TypeData::SurfaceRow(row_id) | TypeData::RecursiveSurface(row_id) => {
            let kind_tag = store.get(ty).clone();
            let mapped = store
                .map_surface_row(
                    row_id,
                    |s, child| Ok::<TypeId, ()>(specialize_self_type(s, declarations, receiver, child)),
                    |_, param| Ok(SurfaceRowTail::Parameter(param)),
                )
                .expect("infallible self specialization");
            match kind_tag {
                TypeData::Surface(_) => store.surface_from_row(mapped),
                TypeData::SurfaceRow(_) => store.surface_row_type(mapped),
                TypeData::RecursiveSurface(_) => store.recursive_surface(mapped),
                _ => unreachable!(),
            }
        }
        TypeData::SurfaceSelf(binder) => store.surface_self(binder),
        TypeData::Callable(callable) => {
            let params: Vec<CallableParameterType> = callable
                .parameters
                .iter()
                .map(|p| CallableParameterType {
                    label: p.label.clone(),
                    ty: specialize_self_type(store, declarations, receiver, p.ty),
                    rest: p.rest,
                    rest_value: p.rest_value,
                })
                .collect();
            let return_type = specialize_self_type(store, declarations, receiver, callable.return_type);
            store.callable(CallableType {
                parameters: params.into_boxed_slice(),
                return_type,
            })
        }
        TypeData::Family(fid) => {
            let family = store.get_family(fid).clone();
            let subst_members: Vec<crate::types::family::FamilyMemberType> = family
                .members
                .iter()
                .map(|m| crate::types::family::FamilyMemberType {
                    operation: m.operation.clone(),
                    member_kind: m.member_kind,
                    ty: specialize_self_type(store, declarations, receiver, m.ty),
                })
                .collect();
            store.family_type(subst_members).unwrap_or(ty)
        }
        TypeData::TypePack(elements) => {
            let subst_elements: Vec<TypeId> = elements.iter().map(|&elem| specialize_self_type(store, declarations, receiver, elem)).collect();
            store.type_pack(subst_elements.into_boxed_slice()).unwrap_or(ty)
        }
        TypeData::OpenTypePack { fixed, remainder } => {
            let fixed = fixed
                .iter()
                .map(|&elem| specialize_self_type(store, declarations, receiver, elem))
                .collect::<Vec<_>>();
            let remainder = match remainder {
                AnonymousTupleRemainder::Typed(inner) => AnonymousTupleRemainder::Typed(specialize_self_type(store, declarations, receiver, inner)),
                remainder => remainder,
            };
            store.open_type_pack(fixed.into_boxed_slice(), remainder).unwrap_or(ty)
        }
        TypeData::LabeledTypePack(elements) => {
            let subst_elements: Vec<crate::types::store::LabeledTypePackElement> = elements
                .iter()
                .map(|elem| crate::types::store::LabeledTypePackElement {
                    label: elem.label.clone(),
                    element: specialize_self_type(store, declarations, receiver, elem.element),
                })
                .collect();
            store.labeled_type_pack(subst_elements.into_boxed_slice()).unwrap_or(ty)
        }
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            let fixed = fixed
                .iter()
                .map(|elem| crate::types::store::LabeledTypePackElement {
                    label: elem.label.clone(),
                    element: specialize_self_type(store, declarations, receiver, elem.element),
                })
                .collect::<Vec<_>>();
            let remainder = match remainder {
                AnonymousTupleRemainder::Typed(inner) => AnonymousTupleRemainder::Typed(specialize_self_type(store, declarations, receiver, inner)),
                remainder => remainder,
            };
            store.open_labeled_type_pack(fixed.into_boxed_slice(), remainder).unwrap_or(ty)
        }
        TypeData::Pack(pack) => {
            let subst_elements: Vec<super::store::PackTypeElement> = pack
                .elements
                .iter()
                .map(|elem| super::store::PackTypeElement {
                    label: elem.label.clone(),
                    ty: specialize_self_type(store, declarations, receiver, elem.ty),
                })
                .collect();
            let pos_rem = match pack.positional_remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(specialize_self_type(store, declarations, receiver, t)),
                rem => rem,
            };
            let lab_rem = match pack.labeled_remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(specialize_self_type(store, declarations, receiver, t)),
                rem => rem,
            };
            store.open_pack(subst_elements.into_boxed_slice(), pos_rem, lab_rem).unwrap_or(ty)
        }
        TypeData::PackFromPacks { positionals, labeled } => {
            let subst_pos = specialize_self_type(store, declarations, receiver, positionals);
            let subst_lab = specialize_self_type(store, declarations, receiver, labeled);
            store.pack_from_packs(subst_pos, subst_lab).unwrap_or(ty)
        }
        TypeData::TupleFromPacks { positionals, labeled } => {
            let subst_pos = specialize_self_type(store, declarations, receiver, positionals);
            let subst_lab = specialize_self_type(store, declarations, receiver, labeled);
            store.tuple_from_packs(subst_pos, subst_lab).unwrap_or(ty)
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            let subst_pos = specialize_self_type(store, declarations, receiver, positionals);
            let subst_lab = specialize_self_type(store, declarations, receiver, labeled);
            let subst_ret = specialize_self_type(store, declarations, receiver, return_type);
            store.callable_from_packs(subst_pos, subst_lab, subst_ret).unwrap_or(ty)
        }
        TypeData::CompleteTypePack { positionals, labeled } => {
            let positionals = specialize_self_type(store, declarations, receiver, positionals);
            let labeled = specialize_self_type(store, declarations, receiver, labeled);
            store.complete_type_pack(positionals, labeled).unwrap_or(ty)
        }
        TypeData::TypePackConcat(segments) => {
            let segments = segments
                .iter()
                .map(|&segment| specialize_self_type(store, declarations, receiver, segment))
                .collect::<Vec<_>>();
            store.type_pack_concat(&segments).unwrap_or(ty)
        }
        TypeData::LabeledTypePackConcat(segments) => {
            let segments = segments
                .iter()
                .map(|&segment| specialize_self_type(store, declarations, receiver, segment))
                .collect::<Vec<_>>();
            store.labeled_type_pack_concat(&segments).unwrap_or(ty)
        }
        TypeData::StaticData(term) => {
            let arguments = term
                .arguments
                .iter()
                .map(|argument| match argument {
                    super::store::StaticArgument::Term(argument) => {
                        super::store::StaticArgument::Term(specialize_self_type(store, declarations, receiver, *argument))
                    }
                    super::store::StaticArgument::RecordRow(row) => {
                        super::store::StaticArgument::RecordRow(specialize_self_row(store, declarations, receiver, *row))
                    }
                    super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                    super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.static_data(term.domain, term.constructor, arguments).unwrap_or(ty)
        }
        TypeData::ConstInt(_) | TypeData::Exact(_) => ty,
        TypeData::Existential { trait_ref, associated } => store.map_existential(&trait_ref, &associated, |store, member| {
            specialize_self_type(store, declarations, receiver, member)
        }),
        TypeData::Parameter(_)
        | TypeData::Lambda(_)
        | TypeData::Never
        | TypeData::Unit
        | TypeData::Any
        | TypeData::Nominal { .. }
        | TypeData::StaticDomainForm { .. }
        | TypeData::ClassObject { .. }
        | TypeData::TypeForm(_)
        | TypeData::BoundType(_) => ty,
    }
}

#[cfg(test)]
mod analysis_map_tests {
    use super::TypeSubstitution;
    use crate::identity::DeclarationId;
    use crate::static_value::StaticInt;
    use crate::types::id::{KindId, TypeId, TypeParameterId};
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::store::{StaticArgument, TypeData, TypeStore};
    use std::collections::HashMap;
    use telos_modules::identity::ModuleId;
    use telos_type_meta::allocation::AllocationBudget;

    #[test]
    fn controlled_lambda_substitution_preserves_capture_and_enclosing_depth() {
        use super::ControlledSubstitutionError as E;
        use crate::types::outcome::{BudgetKind, BudgetReport, CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::store::TupleTypeElement;
        use crate::types::type_lambda::{ScopedTupleElement, ScopedTypeData};

        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(module.clone(), "ControlledLambda".into()));
        let parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE));
        let t = store.parameter_form(parameter);
        let concrete = store.nominal(DeclarationId::new(module, "CapturedConcrete".into()));
        let mut substitution = TypeSubstitution::new();
        substitution.bind(parameter, concrete);
        let capture = store.tuple(Box::new([TupleTypeElement { label: None, ty: t }]));
        let expected_capture = substitution.apply(&mut store, capture);
        let inner_kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        let arena = store.arena_mut();
        let outer_bound = arena.intern_scoped(ScopedTypeData::Bound { depth: 1, index: 0 });
        let inner_bound = arena.intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
        let free = arena.intern_scoped(ScopedTypeData::Free(capture));
        let inner_body = arena.intern_scoped(ScopedTypeData::Tuple(Box::new([
            ScopedTupleElement { label: None, ty: outer_bound },
            ScopedTupleElement { label: None, ty: inner_bound },
            ScopedTupleElement { label: None, ty: free },
        ])));
        let inner_lambda = arena.intern_lambda(Box::new([KindId::TYPE]), inner_body, KindId::TYPE, None);
        let outer_body = arena.intern_scoped(ScopedTypeData::Lambda(inner_lambda));
        let input = store.lambda(Box::new([KindId::TYPE]), outer_body, inner_kind);
        let cancel = CancellationToken::new();
        // Measure on a fork so the insufficient allowances exercise cold
        // reconstruction in the original arena, not just interning hits.
        let mut fork = store.clone();
        let mut budget = QueryBudget::default();
        let mut peak = 0;
        let expected = substitution
            .try_apply_controlled(&mut fork, input, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut peak)
            .unwrap();
        let consumed = budget.steps_taken;
        assert!(consumed > 8);
        assert!(peak >= 9);
        assert_ne!(expected, input);
        for limit in 0..consumed {
            let mut budget = QueryBudget::new(limit);
            assert_eq!(
                substitution.try_apply_controlled(&mut store, input, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
                Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                    BudgetKind::Steps,
                    limit,
                    limit + 1
                ))))
            );
            assert_eq!(budget.steps_taken, limit + 1);
        }
        let mut budget = QueryBudget {
            max_type_depth: peak - 1,
            ..QueryBudget::default()
        };
        assert_eq!(
            substitution.try_apply_controlled(&mut store, input, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
            Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                BudgetKind::TypeDepth,
                u64::from(peak - 1),
                u64::from(peak)
            ))))
        );
        let actual = substitution
            .try_apply_controlled(&mut store, input, &mut DiscoveryControl::new(&mut QueryBudget::default(), &cancel), 4, &mut 0)
            .unwrap();
        assert_eq!(actual, substitution.try_apply(&mut store, input).unwrap());
        let TypeData::Lambda(outer) = *store.get(actual) else {
            panic!("expected lambda")
        };
        let outer = store.arena().get_lambda(outer);
        assert_eq!(outer.parameter_kinds.as_ref(), &[KindId::TYPE]);
        assert_eq!(outer.result_kind, inner_kind);
        let ScopedTypeData::Lambda(inner) = *store.arena().get_scoped(outer.body) else {
            panic!("expected nested lambda")
        };
        let inner = store.arena().get_lambda(inner);
        assert_eq!(inner.parameter_kinds.as_ref(), &[KindId::TYPE]);
        let ScopedTypeData::Tuple(elements) = store.arena().get_scoped(inner.body) else {
            panic!("expected tuple")
        };
        assert_eq!(elements[0].ty, outer_bound);
        assert_eq!(elements[1].ty, inner_bound);
        assert_eq!(store.arena().get_scoped(elements[2].ty), &ScopedTypeData::Free(expected_capture));
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert_eq!(
            substitution.try_apply_controlled(&mut store, input, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
            Err(E::Stopped(DiscoveryStop::Cancelled))
        );
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn controlled_substitution_charges_recursive_rows_and_depth_sensitive_memo_reuse() {
        use super::ControlledSubstitutionError as E;
        use crate::types::outcome::{BudgetKind, BudgetReport, CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::row::{RecordRowField, StructuralMemberPresence};
        use crate::types::store::TupleTypeElement;

        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(module.clone(), "ControlledSubstitution".into()));
        let p = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
        let t = store.parameter_form(p);
        let concrete = store.nominal(DeclarationId::new(module, "Concrete".into()));
        let mut substitution = TypeSubstitution::new();
        substitution.bind(p, concrete);
        let shared = store.tuple(Box::new([TupleTypeElement { label: None, ty: t }]));
        let nested = store.tuple(Box::new([TupleTypeElement { label: None, ty: shared }]));
        let root = store.tuple(Box::new([
            TupleTypeElement { label: None, ty: shared },
            TupleTypeElement { label: None, ty: shared },
            TupleTypeElement { label: None, ty: nested },
        ]));
        // Record fields use legacy reconstruction underneath checked
        // substitution. Stopped children must cross that boundary too.
        let record = store.record(Box::new([RecordRowField {
            key: crate::field_key::FieldKey::symbol("value"),
            ty: root,
            presence: StructuralMemberPresence::Required,
        }]));
        let cancel = CancellationToken::new();
        for input in [root, record] {
            let expected = substitution.try_apply(&mut store, input).unwrap();
            let mut run = |budget: &mut QueryBudget, peak: &mut u16| {
                substitution.try_apply_controlled(&mut store, input, &mut DiscoveryControl::new(budget, &cancel), 4, peak)
            };
            let mut budget = QueryBudget::default();
            let mut peak = 0;
            assert_eq!(run(&mut budget, &mut peak), Ok(expected));
            let consumed = budget.steps_taken;
            assert!(consumed >= 7);
            assert!(peak >= 7);
            for limit in 0..consumed {
                let mut budget = QueryBudget::new(limit);
                assert_eq!(
                    run(&mut budget, &mut 0),
                    Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                        BudgetKind::Steps,
                        limit,
                        limit + 1
                    ))))
                );
                assert_eq!(budget.steps_taken, limit + 1);
            }
            // The shallower shared subtree has already completed when the
            // nested occurrence crosses its permitted depth.
            let mut budget = QueryBudget {
                max_type_depth: peak - 1,
                ..QueryBudget::default()
            };
            assert_eq!(
                run(&mut budget, &mut 0),
                Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                    BudgetKind::TypeDepth,
                    u64::from(peak - 1),
                    u64::from(peak),
                ))))
            );
        }
        let q = store.intern_type_parameter(TypeParameterData::new(owner, 1, "U", KindId::TYPE));
        let mut first = TypeSubstitution::new();
        first.bind(q, root);
        let expected = first.specialize_bindings(&mut store, &substitution).unwrap();
        let mut budget = QueryBudget::default();
        assert_eq!(
            first.specialize_bindings_controlled(&mut store, &substitution, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
            Ok(expected)
        );
        let consumed = budget.steps_taken;
        let mut budget = QueryBudget::new(consumed - 1);
        assert_eq!(
            first.specialize_bindings_controlled(&mut store, &substitution, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
            Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                BudgetKind::Steps,
                consumed - 1,
                consumed
            ))))
        );
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert_eq!(
            substitution.try_apply_controlled(&mut store, record, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
            Err(E::Stopped(DiscoveryStop::Cancelled))
        );
        assert_eq!(budget.steps_taken, 0);
        assert_eq!(
            TypeSubstitution::new().try_apply_controlled(&mut store, record, &mut DiscoveryControl::new(&mut budget, &cancel), 4, &mut 0),
            Err(E::Stopped(DiscoveryStop::Cancelled))
        );
    }

    #[test]
    fn controlled_substitution_separates_pack_formation_failure_from_resource_stop() {
        use super::{ControlledSubstitutionError as E, TypeSubstitutionError};
        use crate::types::outcome::{BudgetKind, BudgetReport, CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::store::LabeledTypePackElement;
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(module.clone(), "ControlledConcat".into()));
        let left = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "L", KindId::LABELED_TYPE_PACK));
        let right = store.intern_type_parameter(TypeParameterData::new(owner, 1, "R", KindId::LABELED_TYPE_PACK));
        let l = store.parameter_form(left);
        let r = store.parameter_form(right);
        let concat = store.labeled_type_pack_concat(&[l, r]).unwrap();
        let element = store.nominal(DeclarationId::new(module, "Element".into()));
        let pack = store
            .labeled_type_pack(Box::new([LabeledTypePackElement {
                label: "duplicate".into(),
                element,
            }]))
            .unwrap();
        let mut subst = TypeSubstitution::new();
        subst.bind(left, pack);
        subst.bind(right, pack);
        let expected = subst.try_apply(&mut store, concat).unwrap_err();
        assert!(matches!(&expected, TypeSubstitutionError::Pack(_)));
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget::default();
        assert_eq!(
            subst.try_apply_controlled(&mut store, concat, &mut DiscoveryControl::new(&mut budget, &cancel), 0, &mut 0),
            Err(E::Formation(expected))
        );
        let consumed = budget.steps_taken;
        assert!(consumed >= 3);
        let mut budget = QueryBudget::new(consumed - 1);
        assert_eq!(
            subst.try_apply_controlled(&mut store, concat, &mut DiscoveryControl::new(&mut budget, &cancel), 0, &mut 0),
            Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                BudgetKind::Steps,
                consumed - 1,
                consumed
            ))))
        );
    }

    #[test]
    fn open_static_application_substitution_preserves_definition_and_result_kind() {
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let definition = DeclarationId::new(module.clone(), "Pick".into());
        let owner = TypeParameterOwner::Declaration(definition.clone());
        let first_parameter = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "A", KindId::TYPE));
        let second_parameter = store.intern_type_parameter(TypeParameterData::new(owner, 1, "B", KindId::TYPE));
        let first_form = store.parameter_form(first_parameter);
        let second_form = store.parameter_form(second_parameter);
        let open_application = store.intern_with_kind(
            TypeData::StaticApplication {
                definition: definition.clone(),
                arguments: Box::new([StaticArgument::Term(first_form), StaticArgument::Term(second_form)]),
                result_kind: KindId::TYPE,
            },
            KindId::TYPE,
        );
        let int_type = store.nominal(DeclarationId::new(module.clone(), "Int".into()));
        let string_type = store.nominal(DeclarationId::new(module, "String".into()));
        let substitution = TypeSubstitution::from_bindings(HashMap::from([(first_parameter, int_type), (second_parameter, string_type)]));

        let specialized = substitution
            .try_apply(&mut store, open_application)
            .expect("static application substitution succeeds");

        match store.get(specialized) {
            TypeData::StaticApplication {
                definition: actual_definition,
                arguments,
                result_kind,
            } => {
                assert_eq!(actual_definition, &definition);
                assert_eq!(arguments.as_ref(), &[StaticArgument::Term(int_type), StaticArgument::Term(string_type)]);
                assert_eq!(*result_kind, KindId::TYPE);
            }
            other => panic!("expected a substituted StaticApplication, got {other:?}"),
        }
    }

    #[test]
    fn value_binding_materializes_parameter_form_as_exact_static_value() {
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner_decl = DeclarationId::new(module.clone(), "SizedBy".into());
        let int_type = store.nominal(DeclarationId::new(module, "Int".into()));
        let parameter = store
            .intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner_decl), 0, "N", KindId::TYPE).with_value_classifier(int_type));
        let parameter_form = store.parameter_form(parameter);
        let StaticArgument::Value(value) = store.int_argument(StaticInt::new(3.into())) else {
            panic!("modern Int arguments must use the paired static-value store");
        };

        let mut substitution = TypeSubstitution::new();
        substitution.bind_value(parameter, value);

        let applied = substitution.apply(&mut store, parameter_form);
        assert!(matches!(store.get(applied), TypeData::Exact(actual) if *actual == value));

        let applied = substitution
            .try_apply(&mut store, parameter_form)
            .expect("value substitution should remain canonical");
        assert!(matches!(store.get(applied), TypeData::Exact(actual) if *actual == value));
    }

    #[test]
    fn sequential_specialization_preserves_symbolic_value_classification() {
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(module.clone(), "Carrier".into()));
        let classifier = store.nominal(DeclarationId::new(module, "Int".into()));
        let n = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "N", KindId::TYPE).with_value_classifier(classifier));
        let m = store.intern_type_parameter(TypeParameterData::new(owner, 1, "M", KindId::TYPE).with_value_classifier(classifier));
        let m_form = store.parameter_form(m);
        let StaticArgument::Value(value) = store.int_argument(StaticInt::new(3.into())) else {
            panic!("expected a canonical static value");
        };
        let mut first = TypeSubstitution::new();
        first.bind_classified_term(&store, n, m_form);
        let mut later = TypeSubstitution::new();
        later.bind_value(m, value);
        let specialized = first.specialize_bindings(&mut store, &later).expect("valid specialization");
        assert_eq!(specialized.get(n), None);
        assert_eq!(specialized.get_value(n), Some(value));
        assert_eq!(first.get(n), Some(m_form));
        assert_eq!(specialized.len(), 1);
    }

    #[test]
    fn rebinding_preserves_exclusive_argument_categories() {
        let mut store = TypeStore::new();
        let StaticArgument::Value(value) = store.int_argument(StaticInt::new(3.into())) else {
            panic!("expected a canonical static value");
        };
        let parameter = TypeParameterId(1);
        let term = TypeId(2);
        let mut substitution = TypeSubstitution::new();
        substitution.bind(parameter, term);
        substitution.bind_value(parameter, value);
        assert_eq!(substitution.get(parameter), None);
        assert_eq!(substitution.get_value(parameter), Some(value));
        assert_eq!(substitution.len(), 1);
        substitution.bind(parameter, term);
        assert_eq!(substitution.get(parameter), Some(term));
        assert_eq!(substitution.get_value(parameter), None);
        assert_eq!(substitution.len(), 1);
    }

    #[test]
    fn source_and_frozen_substitutions_have_equal_ordered_reads() {
        let source = TypeSubstitution::from_bindings(HashMap::from([(TypeParameterId(9), TypeId(90)), (TypeParameterId(2), TypeId(20))]));
        let mut allocations = AllocationBudget::new(1024);
        let mut entries = allocations.vector(2).expect("entry buffer is charged");
        entries.push((TypeParameterId(2), TypeId(20)));
        entries.push((TypeParameterId(9), TypeId(90)));
        let frozen = TypeSubstitution::from_budgeted_entries(entries, &mut allocations).expect("canonical frozen substitution");

        assert_eq!(source, frozen);
        assert_eq!(frozen.get(TypeParameterId(2)), Some(TypeId(20)));
        assert_eq!(
            frozen.bindings().iter().map(|(parameter, ty)| (*parameter, *ty)).collect::<Vec<_>>(),
            [(TypeParameterId(2), TypeId(20)), (TypeParameterId(9), TypeId(90))]
        );
    }

    #[test]
    fn frozen_substitution_rejects_mutation_and_clone_shares_semantics() {
        let mut allocations = AllocationBudget::new(1024);
        let mut entries = allocations.vector(1).expect("entry buffer is charged");
        entries.push((TypeParameterId(3), TypeId(30)));
        let mut frozen = TypeSubstitution::from_budgeted_entries(entries, &mut allocations).expect("canonical frozen substitution");
        let clone = frozen.clone();

        assert!(frozen.bind_source(TypeParameterId(4), TypeId(40)).is_err());
        let mut store = TypeStore::new();
        let StaticArgument::Value(value) = store.int_argument(StaticInt::new(3.into())) else {
            panic!("expected a canonical static value");
        };
        assert!(frozen.bind_value_source(TypeParameterId(3), value).is_err());
        assert!(frozen.bind_value_source(TypeParameterId(4), value).is_err());
        assert_eq!(frozen, clone);
    }

    #[test]
    fn frozen_substitution_obeys_exact_budget_and_failed_child_rollback() {
        let make_entries = |budget: &mut AllocationBudget| {
            let mut entries = budget.vector(2).expect("entry buffer fits");
            entries.push((TypeParameterId(1), TypeId(10)));
            entries.push((TypeParameterId(4), TypeId(40)));
            entries
        };

        let mut measured = AllocationBudget::new(4096);
        TypeSubstitution::from_budgeted_entries(make_entries(&mut measured), &mut measured).expect("measurement import succeeds");
        let exact_budget = measured.requested();

        let mut exact = AllocationBudget::new(exact_budget);
        TypeSubstitution::from_budgeted_entries(make_entries(&mut exact), &mut exact).expect("exact budget succeeds");
        assert_eq!(exact.requested(), exact_budget);

        let mut short = AllocationBudget::new(exact_budget - 1);
        let error = TypeSubstitution::from_budgeted_entries(make_entries(&mut short), &mut short).unwrap_err();
        assert!(matches!(error, super::AnalysisMapBuildError::Allocation(_)));

        let parent = AllocationBudget::new(4096);
        let before = parent.requested();
        {
            let mut child = parent.child(exact_budget - 1);
            let error = TypeSubstitution::from_budgeted_entries(make_entries(&mut child), &mut child).unwrap_err();
            assert!(matches!(error, super::AnalysisMapBuildError::Allocation(_)));
        }
        assert_eq!(parent.requested(), before, "failed uncommitted child leaves parent ledger unchanged");
    }

    #[test]
    fn closed_and_disjoint_subtree_skips_traversal_after_summary() {
        fn build_and_measure(depth: usize) -> (u64, u64) {
            let mut store = TypeStore::new();
            let module = telos_modules::identity::ModuleId::universe_root();
            let decl = crate::identity::DeclarationId::new(module.clone(), "Box".into());
            let box_kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
            let box_form = store.nominal_form(decl, box_kind);
            let int = store.nominal(crate::identity::DeclarationId::new(module.clone(), "Int".into()));
            let string = store.nominal(crate::identity::DeclarationId::new(module.clone(), "String".into()));

            let mut closed_tree = int;
            for _ in 0..depth {
                closed_tree = store.apply_type_form(box_form, &[closed_tree]).expect("box type");
            }
            let owner = TypeParameterOwner::Declaration(crate::identity::DeclarationId::new(module, "Owner".into()));
            let t_param = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
            let u_param = store.intern_type_parameter(TypeParameterData::new(owner, 1, "U", KindId::TYPE));
            let t_ty = store.intern_with_kind(TypeData::Parameter(t_param), KindId::TYPE);
            let u_ty = store.intern_with_kind(TypeData::Parameter(u_param), KindId::TYPE);
            let u_tree = store.apply_type_form(box_form, &[u_ty]).expect("box u");
            let root = store.tuple(Box::new([
                crate::types::store::TupleTypeElement { label: None, ty: closed_tree },
                crate::types::store::TupleTypeElement { label: None, ty: u_tree },
                crate::types::store::TupleTypeElement { label: None, ty: t_ty },
            ]));

            // Warm the summary once, then measure a second substitution with T -> String.
            let mut warm_subst = TypeSubstitution::new();
            warm_subst.bind(t_param, string);
            let expected = warm_subst.apply(&mut store, root);

            #[cfg(feature = "perf-observability")]
            let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
                "subst_summary_test",
                telos_observability::ObservabilityLevel::Summary,
            ));
            #[cfg(feature = "perf-observability")]
            let _guard = recorder.context().install_current_thread();

            let mut subst = TypeSubstitution::new();
            subst.bind(t_param, string);
            let actual = subst.apply(&mut store, root);
            assert_eq!(actual, expected);

            #[cfg(feature = "perf-observability")]
            {
                let report = recorder.report();
                let visited = report
                    .counters
                    .get(&telos_observability::PerfCounter::TypeSubstitutionNodesVisited)
                    .copied()
                    .unwrap_or(0);
                let hits = report
                    .counters
                    .get(&telos_observability::PerfCounter::TypeSubstitutionSummaryHits)
                    .copied()
                    .unwrap_or(0);
                return (visited, hits);
            }
            #[cfg(not(feature = "perf-observability"))]
            (0, 0)
        }

        let (visited_4, _hits_4) = build_and_measure(4);
        let (visited_64, _hits_64) = build_and_measure(64);
        assert_eq!(visited_4, visited_64, "closed/disjoint subtrees must not be traversed regardless of depth");
        #[cfg(feature = "perf-observability")]
        {
            assert!(hits_4 >= 2 && hits_64 >= 2, "expected summary hits for closed_tree and u_tree");
            assert!(visited_64 <= 4, "expected O(1) node visits, got {visited_64}");
        }
    }
}
