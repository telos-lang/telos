//! Runtime type recipe and compact environment registry (LANG005.C1.P3 Task 21).

use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
use std::collections::HashMap;
use std::sync::Arc;
use telos_type_meta::StableTypeParameterRef;
use telos_type_meta::identity::StableCallableRef;
use telos_type_meta::static_value::StaticValueNodeId;

/// A runtime type recipe representing either a closed type or a generic template type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeTypeRecipe {
    Closed(RuntimeTypeRef),
    Template(RuntimeTypeRef),
}

/// Executable recipe for one generic conformance evidence slot at call entry.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeConformanceSlotRecipe {
    Selection {
        callable: telos_semantic::identity::CallableId,
        selector: telos_common::selector::Selector,
        nested_slots: Box<[(u16, RuntimeConformanceSlotRecipe)]>,
    },
    Forwarded(u16),
    /// Resolve this requirement from the packed receiver at use, even
    /// when the call itself has no such receiver (e.g. a success case).
    Packed(Arc<crate::modules::semantic_lowering::ExistentialRequirementInvocationSpec>),
    DerivedConditional {
        callable: telos_semantic::identity::CallableId,
        selector: telos_common::selector::Selector,
        type_bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
        nested_slots: Box<[(u16, RuntimeConformanceSlotRecipe)]>,
    },
}

/// Immutable call-entry recipe projected from the semantic call
/// specialization product. The callable identity is retained so the VM can
/// verify that a recipe is used only for its intended callee.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeCallEnvironmentRecipe {
    pub callable: StableCallableRef,
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
    pub conformance_slots: Box<[RuntimeConformanceSlotRecipe]>,
}

/// Compact identifier for an interned runtime type environment.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeTypeEnvironmentId(pub u32);

impl RuntimeTypeEnvironmentId {
    pub const EMPTY: Self = Self(0);
}

/// Exact durable static-value binding carried alongside proper-type bindings.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeStaticValueRef {
    pub pool: MetadataPoolId,
    pub node: StaticValueNodeId,
}

/// A compact, immutable generic substitution environment.
///
/// Proper-type and static-value bindings are separate lanes. A parameter may
/// never be present in both lanes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeTypeEnvironment {
    /// Canonical parameter -> runtime type bindings, kept sorted by parameter identity.
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRef)]>,
    /// Canonical parameter -> exact durable static-value bindings.
    pub value_bindings: Box<[(StableTypeParameterRef, RuntimeStaticValueRef)]>,
    /// Specialized dynamic `Self` receiver type when active.
    pub self_type: Option<RuntimeTypeRef>,
}

impl RuntimeTypeEnvironment {
    pub fn new(mut bindings: Vec<(StableTypeParameterRef, RuntimeTypeRef)>) -> Self {
        bindings.sort_by(|(a, _), (b, _)| a.cmp(b));
        Self {
            bindings: bindings.into_boxed_slice(),
            value_bindings: Box::new([]),
            self_type: None,
        }
    }

    pub fn new_with_values(
        mut bindings: Vec<(StableTypeParameterRef, RuntimeTypeRef)>,
        mut value_bindings: Vec<(StableTypeParameterRef, RuntimeStaticValueRef)>,
    ) -> Option<Self> {
        bindings.sort_by(|(a, _), (b, _)| a.cmp(b));
        value_bindings.sort_by(|(a, _), (b, _)| a.cmp(b));
        if bindings
            .iter()
            .any(|(parameter, _)| value_bindings.binary_search_by(|(other, _)| other.cmp(parameter)).is_ok())
        {
            return None;
        }
        Some(Self {
            bindings: bindings.into_boxed_slice(),
            value_bindings: value_bindings.into_boxed_slice(),
            self_type: None,
        })
    }

    pub fn with_self_type(mut self, self_type: Option<RuntimeTypeRef>) -> Self {
        self.self_type = self_type;
        self
    }

    pub fn get(&self, param: &StableTypeParameterRef) -> Option<RuntimeTypeRef> {
        self.bindings.binary_search_by(|(p, _)| p.cmp(param)).ok().map(|idx| self.bindings[idx].1)
    }

    pub fn get_value(&self, param: &StableTypeParameterRef) -> Option<RuntimeStaticValueRef> {
        self.value_bindings
            .binary_search_by(|(p, _)| p.cmp(param))
            .ok()
            .map(|idx| self.value_bindings[idx].1)
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty() && self.value_bindings.is_empty() && self.self_type.is_none()
    }

    #[allow(dead_code)]
    pub(crate) fn merge_checked(&self, supplement: &Self) -> Option<Self> {
        self.merge_checked_with(supplement, |left, right| left == right)
    }

    /// Merges late bindings while allowing a caller to prove cross-pool type
    /// identity. Existing projected bindings remain authoritative when an
    /// equivalent receiver binding uses a different metadata handle.
    #[allow(dead_code)]
    pub(crate) fn merge_checked_with(&self, supplement: &Self, types_equivalent: impl FnMut(RuntimeTypeRef, RuntimeTypeRef) -> bool) -> Option<Self> {
        self.merge_checked_with_values(supplement, types_equivalent, |left, right| left == right)
    }

    /// Merges late bindings while proving cross-pool identity for both proper
    /// types and durable static-value bindings.
    pub(crate) fn merge_checked_with_values(
        &self,
        supplement: &Self,
        mut types_equivalent: impl FnMut(RuntimeTypeRef, RuntimeTypeRef) -> bool,
        mut values_equivalent: impl FnMut(RuntimeStaticValueRef, RuntimeStaticValueRef) -> bool,
    ) -> Option<Self> {
        let mut merged = self.clone();
        for (parameter, value) in &supplement.bindings {
            if merged.get_value(parameter).is_some() {
                return None;
            }
            let mut bindings = merged.bindings.to_vec();
            match bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                Ok(index) if !types_equivalent(bindings[index].1, *value) => return None,
                Ok(_) => {}
                Err(index) => bindings.insert(index, (parameter.clone(), *value)),
            }
            merged.bindings = bindings.into_boxed_slice();
        }
        for (parameter, value) in &supplement.value_bindings {
            if merged.get(parameter).is_some() {
                return None;
            }
            let mut value_bindings = merged.value_bindings.to_vec();
            match value_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                Ok(index) if !values_equivalent(value_bindings[index].1, *value) => return None,
                Ok(_) => {}
                Err(index) => value_bindings.insert(index, (parameter.clone(), *value)),
            }
            merged.value_bindings = value_bindings.into_boxed_slice();
        }
        merged.self_type = match (merged.self_type, supplement.self_type) {
            (Some(left), Some(right)) if !types_equivalent(left, right) => return None,
            (Some(value), _) | (_, Some(value)) => Some(value),
            (None, None) => None,
        };
        Some(merged)
    }

    /// Augments an environment with opened-case constructor type bindings,
    /// replacing any previous bindings for the same constructor-local
    /// parameters when a subsequent arm opens another instance of that variant.
    pub(crate) fn merge_case_bindings(&self, case_env: &Self) -> Self {
        let mut merged = self.clone();
        if !case_env.bindings.is_empty() {
            let mut bindings = merged.bindings.to_vec();
            for (parameter, value) in &case_env.bindings {
                match bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                    Ok(index) => bindings[index].1 = *value,
                    Err(index) => bindings.insert(index, (parameter.clone(), *value)),
                }
            }
            merged.bindings = bindings.into_boxed_slice();
        }
        if !case_env.value_bindings.is_empty() {
            let mut value_bindings = merged.value_bindings.to_vec();
            for (parameter, value) in &case_env.value_bindings {
                match value_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                    Ok(index) => value_bindings[index].1 = *value,
                    Err(index) => value_bindings.insert(index, (parameter.clone(), *value)),
                }
            }
            merged.value_bindings = value_bindings.into_boxed_slice();
        }
        merged
    }

    /// Adds one late ground binding without overwriting compiler-projected
    /// environment authority.
    ///
    /// An identical existing binding is accepted idempotently. A conflicting
    /// binding fails closed. New bindings retain canonical parameter order.
    pub(crate) fn with_binding_checked(&self, parameter: StableTypeParameterRef, value: RuntimeTypeRef) -> Option<Self> {
        if self.get_value(&parameter).is_some() {
            return None;
        }
        let mut bindings = self.bindings.to_vec();
        match bindings.binary_search_by(|(existing, _)| existing.cmp(&parameter)) {
            Ok(index) => {
                if bindings[index].1 != value {
                    return None;
                }
            }
            Err(index) => bindings.insert(index, (parameter, value)),
        }
        Some(Self {
            bindings: bindings.into_boxed_slice(),
            value_bindings: self.value_bindings.clone(),
            self_type: self.self_type,
        })
    }

    #[allow(dead_code)]
    pub(crate) fn with_value_binding_checked(&self, parameter: StableTypeParameterRef, value: RuntimeStaticValueRef) -> Option<Self> {
        if self.get(&parameter).is_some() {
            return None;
        }
        let mut value_bindings = self.value_bindings.to_vec();
        match value_bindings.binary_search_by(|(existing, _)| existing.cmp(&parameter)) {
            Ok(index) if value_bindings[index].1 != value => return None,
            Ok(_) => {}
            Err(index) => value_bindings.insert(index, (parameter, value)),
        }
        Some(Self {
            bindings: self.bindings.clone(),
            value_bindings: value_bindings.into_boxed_slice(),
            self_type: self.self_type,
        })
    }
}

/// VM-owned registry for interned runtime type environments.
#[derive(Clone, Debug)]
pub struct RuntimeTypeEnvironmentRegistry {
    // The lookup key and indexed arena share one immutable payload.
    environments: Vec<Arc<RuntimeTypeEnvironment>>,
    interner: HashMap<Arc<RuntimeTypeEnvironment>, RuntimeTypeEnvironmentId>,
    // Cache IDs alongside the arena that owns them. Replacing or cloning the
    // arena cannot leave IDs referring to a different environment registry.
    closed_recipe_epoch: u64,
    closed_recipes: HashMap<Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>, RuntimeTypeEnvironmentId>,
}

impl Default for RuntimeTypeEnvironmentRegistry {
    fn default() -> Self {
        let empty_env = Arc::new(RuntimeTypeEnvironment {
            bindings: Box::new([]),
            value_bindings: Box::new([]),
            self_type: None,
        });
        let mut interner = HashMap::new();
        interner.insert(empty_env.clone(), RuntimeTypeEnvironmentId::EMPTY);
        Self {
            environments: vec![empty_env],
            interner,
            closed_recipe_epoch: 0,
            closed_recipes: HashMap::new(),
        }
    }
}

impl RuntimeTypeEnvironmentRegistry {
    const MAX_CLOSED_RECIPES: usize = 4096;
    const MAX_RECIPE_BINDINGS: usize = 64;

    pub(crate) fn closed_binding_recipe(&self, epoch: u64, bindings: &[(StableTypeParameterRef, RuntimeTypeRecipe)]) -> Option<RuntimeTypeEnvironmentId> {
        (self.closed_recipe_epoch == epoch)
            .then(|| self.closed_recipes.get(bindings).copied())
            .flatten()
    }

    pub(crate) fn cache_closed_binding_recipe(
        &mut self,
        epoch: u64,
        bindings: &[(StableTypeParameterRef, RuntimeTypeRecipe)],
        environment: RuntimeTypeEnvironmentId,
    ) {
        if self.closed_recipe_epoch != epoch {
            self.closed_recipes.clear();
            self.closed_recipe_epoch = epoch;
        }
        if bindings.len() > Self::MAX_RECIPE_BINDINGS {
            return;
        }
        if self.closed_recipes.len() >= Self::MAX_CLOSED_RECIPES && !self.closed_recipes.contains_key(bindings) {
            self.closed_recipes.clear();
        }
        self.closed_recipes.insert(bindings.into(), environment);
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, env: RuntimeTypeEnvironment) -> RuntimeTypeEnvironmentId {
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeTypeEnvironmentInternRequests, 1);
        if let Some(&id) = self.interner.get(&env) {
            return id;
        }
        let id = RuntimeTypeEnvironmentId(u32::try_from(self.environments.len()).expect("runtime type environment ID exhausted"));
        let env = Arc::new(env);
        self.environments.push(Arc::clone(&env));
        self.interner.insert(env, id);
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeTypeEnvironmentEntriesCreated, 1);
        id
    }

    pub fn get(&self, id: RuntimeTypeEnvironmentId) -> Option<&RuntimeTypeEnvironment> {
        self.environments.get(id.0 as usize).map(Arc::as_ref)
    }
}

/// Instantiates a `RuntimeTypeRecipe` against a `RuntimeTypeEnvironment`, returning a closed `RuntimeTypeRef`.
pub fn instantiate_type_recipe(
    recipe: RuntimeTypeRecipe,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    match recipe {
        RuntimeTypeRecipe::Closed(ty) => Some(ty),
        RuntimeTypeRecipe::Template(ty) => instantiate_type_ref(ty, env, context, registry, RecipeInstantiationMode::Erased, 0),
    }
}

/// Resolves a binding recipe to a ground runtime static-value reference when
/// it encodes an exact static value (`TypeNode::Exact`) or a value-classified
/// parameter bound in `env.value_bindings`.
pub fn instantiate_static_value_recipe(
    recipe: RuntimeTypeRecipe,
    env: &RuntimeTypeEnvironment,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeStaticValueRef> {
    let (RuntimeTypeRecipe::Closed(ty) | RuntimeTypeRecipe::Template(ty)) = recipe;
    let RuntimeTypeRef::Base { pool, node } = ty else {
        return None;
    };
    let form = &registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form;
    match form {
        telos_type_meta::type_node::TypeNode::Exact(value_node) => {
            if let Some(parameter) = static_value_parameter_ref(pool, *value_node, registry) {
                env.get_value(&parameter)
            } else {
                Some(RuntimeStaticValueRef { pool, node: *value_node })
            }
        }
        telos_type_meta::type_node::TypeNode::Parameter(parameter) => env.get_value(parameter),
        _ => None,
    }
}

/// Resolve the exact integer of a type-member argument from the same durable
/// value bindings used by generic invocation. No runtime value or erased
/// type argument is evidence for a static key.
fn tuple_projection_integer(
    pool: MetadataPoolId,
    argument: &telos_type_meta::type_node::TypeMemberArgumentRef,
    env: &RuntimeTypeEnvironment,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<num_bigint::BigInt> {
    use telos_type_meta::static_value::StaticValueNode;
    use telos_type_meta::type_node::{TypeMemberArgumentRef, TypeNode};

    let value = match argument {
        TypeMemberArgumentRef::ConstInt(value) => return Some(value.to_bigint()),
        TypeMemberArgumentRef::Type(node) => {
            let loaded = registry.get_pool(pool)?;
            match &loaded.bundle.types.get(node.0 as usize)?.form {
                TypeNode::ConstInt(value) => return Some(value.to_bigint()),
                TypeNode::Parameter(parameter) => env.get_value(parameter)?,
                TypeNode::Exact(value) => match static_value_parameter_ref(pool, *value, registry) {
                    Some(parameter) => env.get_value(&parameter)?,
                    None => RuntimeStaticValueRef { pool, node: *value },
                },
                _ => return None,
            }
        }
        TypeMemberArgumentRef::SelectorPattern(_) => return None,
    };
    match &registry.get_pool(value.pool)?.bundle.static_values.get(value.node.0 as usize)?.node {
        StaticValueNode::Int(integer) => Some(integer.to_bigint()),
        _ => None,
    }
}

fn is_canonical_tuple_at(
    selector: &telos_type_meta::type_node::TypeMemberSelectorRef,
    source: Option<&telos_type_meta::identity::StableTypeMemberRef>,
) -> bool {
    use telos_type_meta::type_node::TypeMemberSelectorRef;
    let expected = match selector {
        TypeMemberSelectorRef::Subscript => "[]",
        TypeMemberSelectorRef::Named(name) if name.as_ref() == "At" => "At",
        _ => return false,
    };
    source.is_some_and(|source| {
        source.selector.as_ref() == expected
            && source.owner
                == telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
                    telos_native_meta::UniverseKey::Tuple,
                ))
    })
}

fn is_canonical_tuple_element(
    selector: &telos_type_meta::type_node::TypeMemberSelectorRef,
    source: Option<&telos_type_meta::identity::StableTypeMemberRef>,
) -> bool {
    matches!(selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if name.as_ref() == "Element")
        && source.is_some_and(|source| {
            source.selector.as_ref() == "Element"
                && source.owner
                    == telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
                        telos_native_meta::UniverseKey::Tuple,
                    ))
        })
}

/// Reduce canonical Tuple At or Element using the shared semantic calculus. The overlay
/// is committed only after a complete observation and successful conversion.
fn instantiate_tuple_observation(
    subject: RuntimeTypeRef,
    key: Option<&num_bigint::BigInt>,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    instantiate_tuple_observation_with_presence(subject, key, context, registry).map(|(payload, _)| payload)
}

/// Reify a static key term from durable value bindings. The actual runtime
/// operand is deliberately not an input to this operation.
pub(crate) fn instantiate_tuple_key_recipe(
    term: RuntimeTypeRef,
    env: &RuntimeTypeEnvironment,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<num_bigint::BigInt> {
    let RuntimeTypeRef::Base { pool, node } = term else {
        return None;
    };
    tuple_projection_integer(pool, &telos_type_meta::type_node::TypeMemberArgumentRef::Type(node), env, registry)
}

/// Recompute the exact payload and presence together from a semantic receiver
/// recipe. Unlike the type projection API, executable validation can reject
/// an uninhabited receiver (no presence evidence).
pub(crate) fn instantiate_tuple_observation_with_presence(
    subject: RuntimeTypeRef,
    key: Option<&num_bigint::BigInt>,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<(RuntimeTypeRef, Option<telos_semantic::types::tuple_calculus::Presence>)> {
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::tuple_calculus::{CalculusControl, InhabitanceAuthority, LookupKey, Observation, element, lookup};

    let snapshot = registry.artifact_receiver_authority().map(|authority| authority.composed_snapshot()).cloned();
    let mut overlay = context.overlay.type_transaction();
    let result = {
        let mut adapter = crate::typing::relation::RuntimeTypes::from_snapshot(context, registry, snapshot.as_deref());
        let receiver = adapter.ty(subject)?;
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let observe = |_: &telos_semantic::identity::DeclarationId, _: bool| {};
        let authority = snapshot.as_ref().map(|snapshot| InhabitanceAuthority {
            declarations: &snapshot.declarations,
            hierarchy: snapshot.hierarchy.as_ref(),
            enums: Some(&snapshot.enum_semantics),
            data: Some(&snapshot.data_semantics),
            observe: &observe,
            observe_missing: None,
        });
        let mut control = CalculusControl {
            budget: &mut budget,
            cancel: &cancel,
            authority,
        };
        let observation = match key {
            Some(key) => match lookup(&mut adapter.store, receiver, LookupKey::Integer(key), &mut control).ok()? {
                Observation::Resolved(facts) => Observation::Resolved((facts.payload, Some(facts.presence))),
                Observation::Uninhabited => Observation::Uninhabited,
                Observation::Symbolic => Observation::Symbolic,
            },
            None => match element(&mut adapter.store, receiver, &mut control).ok()? {
                Observation::Resolved(payload) => Observation::Resolved((payload, None)),
                Observation::Uninhabited => Observation::Uninhabited,
                Observation::Symbolic => Observation::Symbolic,
            },
        };
        let (result, presence) = match observation {
            Observation::Resolved(payload) => payload,
            Observation::Uninhabited => (adapter.store.never(), None),
            Observation::Symbolic => return None,
        };
        (adapter.to_runtime_type_ref(&mut overlay, result)?, presence)
    };
    let delta = overlay.finish();
    context.overlay.commit_type_delta(delta);
    Some(result)
}

/// Recompute the exact labeled Tuple payload and presence from a semantic
/// receiver recipe and an authenticated exact Symbol spelling.
pub(crate) fn instantiate_tuple_symbol_observation_with_presence(
    subject: RuntimeTypeRef,
    key: &str,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<(RuntimeTypeRef, Option<telos_semantic::types::tuple_calculus::Presence>)> {
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::tuple_calculus::{CalculusControl, InhabitanceAuthority, LookupKey, Observation, lookup};

    let snapshot = registry.artifact_receiver_authority().map(|authority| authority.composed_snapshot()).cloned();
    let mut overlay = context.overlay.type_transaction();
    let result = {
        let mut adapter = crate::typing::relation::RuntimeTypes::from_snapshot(context, registry, snapshot.as_deref());
        let receiver = adapter.ty(subject)?;
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let observe = |_: &telos_semantic::identity::DeclarationId, _: bool| {};
        let authority = snapshot.as_ref().map(|snapshot| InhabitanceAuthority {
            declarations: &snapshot.declarations,
            hierarchy: snapshot.hierarchy.as_ref(),
            enums: Some(&snapshot.enum_semantics),
            data: Some(&snapshot.data_semantics),
            observe: &observe,
            observe_missing: None,
        });
        let mut control = CalculusControl {
            budget: &mut budget,
            cancel: &cancel,
            authority,
        };
        let observation = match lookup(&mut adapter.store, receiver, LookupKey::Symbol(key), &mut control).ok()? {
            Observation::Resolved(facts) => Observation::Resolved((facts.payload, Some(facts.presence))),
            Observation::Uninhabited => Observation::Uninhabited,
            Observation::Symbolic => Observation::Symbolic,
        };
        let (payload, presence) = match observation {
            Observation::Resolved(payload) => payload,
            Observation::Uninhabited => (adapter.store.never(), None),
            Observation::Symbolic => return None,
        };
        (adapter.to_runtime_type_ref(&mut overlay, payload)?, presence)
    };
    let delta = overlay.finish();
    context.overlay.commit_type_delta(delta);
    Some(result)
}

/// Instantiates a certified membership target without erasing missing evidence.
///
/// Both recipe variants are checked. Missing parameters, unresolved projections,
/// unbound `Self`, and explicit erased type arguments make instantiation fail.
pub fn instantiate_ground_type_recipe(
    recipe: RuntimeTypeRecipe,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let (RuntimeTypeRecipe::Closed(ty) | RuntimeTypeRecipe::Template(ty)) = recipe;
    instantiate_type_ref(ty, env, context, registry, RecipeInstantiationMode::Ground, 0)
}

/// Grounds a reified type value, preserving explicit Dynamic argument slots.
/// Unlike erased instantiation, this never creates Dynamic from missing
/// parameters or permits unresolved Self/projections. Testability is a
/// separate capability proof over the resulting denotation.
pub(crate) fn instantiate_reified_type_recipe(
    recipe: RuntimeTypeRecipe,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let (RuntimeTypeRecipe::Closed(ty) | RuntimeTypeRecipe::Template(ty)) = recipe;
    instantiate_type_ref(ty, env, context, registry, RecipeInstantiationMode::GroundReified, 0)
}

/// Materializes a ground `CompleteTypePack` runtime type parameter binding
/// (the `P` in `Tuple<P>`) into its proper `Unit`, `Tuple`, or `OpenTuple`
/// runtime type for receiver membership verification.
pub(crate) fn materialize_complete_pack_as_tuple(
    pack: RuntimeTypeRef,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let (pos_ref, lab_ref) = match pack {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            match &loaded.bundle.types.get(node.0 as usize)?.form {
                telos_type_meta::type_node::TypeNode::CompleteTypePack { positionals, labeled }
                | telos_type_meta::type_node::TypeNode::PackFromPacks { positionals, labeled } => {
                    (RuntimeTypeRef::Base { pool, node: *positionals }, RuntimeTypeRef::Base { pool, node: *labeled })
                }
                telos_type_meta::type_node::TypeNode::Tuple(_)
                | telos_type_meta::type_node::TypeNode::OpenTuple(_)
                | telos_type_meta::type_node::TypeNode::Unit => return Some(pack),
                _ => return None,
            }
        }
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled } => (*positionals, *labeled),
            crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(_)
            | crate::typing::overlay::RuntimeOverlayTypeNode::OpenTuple { .. }
            | crate::typing::overlay::RuntimeOverlayTypeNode::Special(_) => return Some(pack),
            _ => return None,
        },
    };
    let empty = RuntimeTypeEnvironment::new(Vec::new());
    let mode = RecipeInstantiationMode::GroundReified;
    if let (Some(pos), Some(lab)) = (
        instantiate_positional_pack(pos_ref, &empty, context, registry, mode, 0),
        instantiate_labeled_pack(lab_ref, &empty, context, registry, mode, 0),
    ) {
        if pos.is_empty() && lab.is_empty() {
            return Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Unit".into())));
        }
        let mut elements = Vec::with_capacity(pos.len() + lab.len());
        for elem in pos {
            elements.push(crate::typing::overlay::RuntimeTupleElement { label: None, ty: elem });
        }
        for (label, elem) in lab {
            elements.push(crate::typing::overlay::RuntimeTupleElement { label: Some(label), ty: elem });
        }
        use crate::typing::overlay::RuntimePackRemainder as R;
        return finish_tuple_recipe(context, registry, elements.into_boxed_slice(), R::None, R::None);
    }
    if let (Some((mut pos, positional_remainder)), Some((lab, labeled_remainder))) = (
        instantiate_tuple_lane(pos_ref, false, &empty, context, registry, mode, 0),
        instantiate_tuple_lane(lab_ref, true, &empty, context, registry, mode, 0),
    ) {
        pos.extend(lab);
        return finish_tuple_recipe(context, registry, pos.into_boxed_slice(), positional_remainder, labeled_remainder);
    }
    None
}

/// Instantiates bound owner/environment parameters while keeping unbound generic
/// parameters and `Self` symbolic for signature/contract reflection.
pub fn instantiate_type_preserving_unbound(
    ty: RuntimeTypeRef,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    if env.is_empty() {
        return Some(ty);
    }
    instantiate_type_ref(ty, env, context, registry, RecipeInstantiationMode::PreserveUnbound, 0)
}

/// Normalizes a runtime type expression without erasing parameters that are
/// intentionally unbound in the current activation.
///
/// Unlike `instantiate_type_preserving_unbound`, this still walks an empty
/// environment so reducible overlay applications (notably a closed type
/// lambda applied to a method-generic result template) are normalized while
/// free method parameters and `Self` remain symbolic.
pub(crate) fn normalize_type_preserving_unbound(
    ty: RuntimeTypeRef,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let empty = RuntimeTypeEnvironment::new(Vec::new());
    instantiate_type_ref(ty, &empty, context, registry, RecipeInstantiationMode::PreserveUnbound, 0)
}

/// Grounds one compiler-prelowered mapped-result recipe `FR<Arm::Result>`
/// against an actual call key (XFORM-UNIFORM: `ExposedArm::Result ==
/// FR<ExposedArm::Source::Result>`).
///
/// The recipe, its stable `Arm` parameter and the `FR` binding in
/// `base_environment` come from compiler-certified transforming-proxy
/// metadata. Runtime work is limited to conflict-checking the `Arm` binding
/// into that exact environment and grounding the recipe in strict mode; a
/// missing or conflicting binding fails closed.
pub(crate) fn ground_mapped_result(
    mapped_result_recipe: RuntimeTypeRecipe,
    arm_parameter: StableTypeParameterRef,
    key: RuntimeTypeRef,
    base_environment: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let RuntimeTypeRef::Overlay(id) = key else {
        return None;
    };
    if !matches!(context.overlay.type_node(id)?, crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(_)) {
        return None;
    }
    let environment = base_environment.with_binding_checked(arm_parameter, key)?;
    instantiate_ground_type_recipe(mapped_result_recipe, &environment, context, registry)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum RecipeInstantiationMode {
    Erased,
    Ground,
    GroundReified,
    PreserveUnbound,
}

impl RecipeInstantiationMode {
    fn requires_ground(self) -> bool {
        matches!(self, Self::Ground | Self::GroundReified)
    }
}

/// Outcome of reducing an associated projection against a runtime call key.
pub(crate) enum CallKeyProjection {
    /// The requirement reduced to a runtime type term.
    Reduced(RuntimeTypeRef),
    /// A `Call<S>` requirement whose value has no runtime type term yet.
    Unrepresentable,
    /// The subject is not a call key or the requirement is not owned by `Call<S>`.
    NotCallKey,
}

/// Declaration-order indices of `CallSite<S>`'s associated requirements.
pub(crate) const CALL_REQUIREMENT_SEL: u32 = 0;
/// `CallSite<S>::Generics`.
pub(crate) const CALL_REQUIREMENT_GENERICS: u32 = 1;
/// `CallSite<S>::Arguments`.
pub(crate) const CALL_REQUIREMENT_ARGUMENTS: u32 = 2;
/// `CallSite<S>::Result`.
pub(crate) const CALL_REQUIREMENT_RESULT: u32 = 3;
/// `MappedArmOf<S, FA, FR>::Source`.
pub(crate) const MAPPED_ARM_REQUIREMENT_SOURCE: u32 = 0;

/// Whether a stable declaration is Universe `type.dispatch` member `name`.
pub(crate) fn is_dispatch_declaration(declaration: &telos_type_meta::StableDeclarationRef, name: &str) -> bool {
    declaration.module.project == telos_semantic::metadata::stable_identity::to_stable_project(&telos_modules::ProjectIdentity::Universe)
        && declaration.path.len() == 1
        && &*declaration.path[0] == name
        && declaration.module.path.iter().map(|component| &**component).eq(["callable", "dispatch"])
}

/// Reduces `subject::requirement` when `subject` is a runtime call key and the
/// requirement belongs to `CallSite<S>` (or its refinements `Call<S>`, `ArmOf<S>`, `Intercepted<S>`).
pub(crate) fn call_key_projection(
    context: &crate::typing::context::TypingContextData,
    subject: RuntimeTypeRef,
    requirement: &telos_type_meta::generic::StableAssociatedTypeRequirementRef,
) -> CallKeyProjection {
    let RuntimeTypeRef::Overlay(id) = subject else {
        return CallKeyProjection::NotCallKey;
    };
    let Some(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key)) = context.overlay.type_node(id) else {
        return CallKeyProjection::NotCallKey;
    };
    // `MappedArmOf<S, FA, FR>::Source` names the source arm retained by an
    // exposed arm's mapping derivation (XFORM-SOURCE-ARM).
    if is_dispatch_declaration(&requirement.owner, "MappedArmOf") {
        return match (requirement.index, key.source) {
            (MAPPED_ARM_REQUIREMENT_SOURCE, Some(source)) => CallKeyProjection::Reduced(source),
            _ => CallKeyProjection::NotCallKey,
        };
    }
    if !(is_dispatch_declaration(&requirement.owner, "CallSite")
        || is_dispatch_declaration(&requirement.owner, "Call")
        || is_dispatch_declaration(&requirement.owner, "ArmOf")
        || is_dispatch_declaration(&requirement.owner, "Intercepted"))
    {
        return CallKeyProjection::NotCallKey;
    }
    match (requirement.index, &key.pack) {
        (CALL_REQUIREMENT_RESULT, _) => CallKeyProjection::Reduced(key.result),
        (CALL_REQUIREMENT_ARGUMENTS, crate::typing::overlay::RuntimeCallKeyPack::Caller(pack)) => CallKeyProjection::Reduced(*pack),
        // `Sel` and `Generics` are value-level requirements with no runtime
        // type term; arm-lane packs have no overlay pack node yet.
        (CALL_REQUIREMENT_SEL | CALL_REQUIREMENT_GENERICS, _) => CallKeyProjection::Unrepresentable,
        _ => CallKeyProjection::Unrepresentable,
    }
}

/// Beta-reduces an application whose instantiated origin is a portable type
/// lambda, as when a symbolic `FR: Type -> Type` is bound to an alias such
/// as `type Attempted<T> = Result<T, Error>` and a template applies `FR<R>`.
///
/// Returns `None` when `origin` is not a portable lambda (the caller keeps
/// the ordinary applied form), and `Some(None)` when it is one that cannot be
/// reduced here: a non-type argument, an arity mismatch, or a body form the
/// runtime has no term for. That fails closed instead of keeping an
/// unreduced lambda application.
fn reduce_lambda_application(
    origin: RuntimeTypeRef,
    arguments: &[crate::typing::overlay::RuntimeStaticArgument],
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<Option<RuntimeTypeRef>> {
    let RuntimeTypeRef::Base { pool, node } = origin else {
        return None;
    };
    let telos_type_meta::type_node::TypeNode::TypeLambda(lambda) = &registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form else {
        return None;
    };
    let lambda = lambda.clone();
    let terms = arguments
        .iter()
        .map(|argument| match argument {
            crate::typing::overlay::RuntimeStaticArgument::Term(term) => Some(*term),
            _ => None,
        })
        .collect::<Option<Vec<_>>>();
    let reduced = terms
        .filter(|terms| terms.len() == lambda.parameter_kinds.len())
        .and_then(|terms| instantiate_scoped_type(pool, lambda.body, &terms, env, context, registry, mode, depth + 1));
    Some(reduced)
}

/// Publish a normalized Tuple recipe result. Only literal Never closes a
/// typed remainder; a required Never component and a typed Any tail retain
/// their declaration identity. This is not a subtype or inhabitance query.
fn finish_tuple_recipe(
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    elements: Box<[crate::typing::overlay::RuntimeTupleElement]>,
    positional_remainder: crate::typing::overlay::RuntimePackRemainder,
    labeled_remainder: crate::typing::overlay::RuntimePackRemainder,
) -> Option<RuntimeTypeRef> {
    context.try_tuple_ref(registry, elements, positional_remainder, labeled_remainder)
}

/// Instantiates the scoped body of a portable type lambda with `arguments`
/// bound to its own (innermost) binder.
///
/// Free subterms are ordinary global type nodes and instantiate against
/// `env`. Unsupported nested lambdas, packs, rows and projections fail closed.
#[allow(clippy::too_many_arguments)]
fn instantiate_scoped_type(
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::scoped_type::ScopedTypeNodeId,
    arguments: &[RuntimeTypeRef],
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<RuntimeTypeRef> {
    use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeStaticArgument, RuntimeTupleElement};
    use telos_type_meta::scoped_type::ScopedTypeNode;
    use telos_type_meta::type_node::StructuralMemberPresenceRef;

    if depth > 64 {
        return None;
    }
    let loaded = registry.get_pool(pool)?;
    let entry = loaded.bundle.scoped_types.get(node.0 as usize)?;
    let proper_kind = matches!(
        loaded.bundle.kinds.get(entry.kind.0 as usize).map(|kind| &kind.node),
        Some(telos_type_meta::kind::KindNode::Type)
    );
    let form = entry.form.clone();
    let recurse =
        |node, context: &mut crate::typing::context::TypingContextData| instantiate_scoped_type(pool, node, arguments, env, context, registry, mode, depth + 1);
    match form {
        ScopedTypeNode::Bound { depth: 0, index } => arguments.get(index as usize).copied(),
        ScopedTypeNode::Free(free) => instantiate_type_ref(RuntimeTypeRef::Base { pool, node: free }, env, context, registry, mode, depth + 1),
        ScopedTypeNode::TypeMemberProjection(projection)
            if proper_kind && is_canonical_tuple_element(&projection.selector, projection.source_declaration.as_ref()) && projection.arguments.is_empty() =>
        {
            let subject = recurse(projection.subject, context)?;
            instantiate_tuple_observation(subject, None, context, registry)
        }
        ScopedTypeNode::TypeMemberProjection(projection)
            if proper_kind && is_canonical_tuple_at(&projection.selector, projection.source_declaration.as_ref()) && projection.arguments.len() == 1 =>
        {
            use telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef;
            use telos_type_meta::type_node::TypeMemberArgumentRef;
            let key = match &projection.arguments[0] {
                ScopedTypeMemberArgumentRef::ConstInt(value) => value.to_bigint(),
                ScopedTypeMemberArgumentRef::Type(node) => {
                    let argument = &registry.get_pool(pool)?.bundle.scoped_types.get(node.0 as usize)?.form;
                    let (arg_pool, arg_node) = match argument {
                        ScopedTypeNode::Free(node) => (pool, *node),
                        ScopedTypeNode::Bound { depth: 0, index } => match arguments.get(*index as usize)? {
                            RuntimeTypeRef::Base { pool, node } => (*pool, *node),
                            RuntimeTypeRef::Overlay(_) => return None,
                        },
                        _ => return None,
                    };
                    tuple_projection_integer(arg_pool, &TypeMemberArgumentRef::Type(arg_node), env, registry)?
                }
                ScopedTypeMemberArgumentRef::SelectorPattern(_) => return None,
            };
            let subject = recurse(projection.subject, context)?;
            instantiate_tuple_observation(subject, Some(&key), context, registry)
        }
        ScopedTypeNode::Applied { origin, arguments: applied } => {
            let origin = recurse(origin, context)?;
            let mut terms = Vec::with_capacity(applied.len());
            for argument in applied.iter() {
                terms.push(RuntimeStaticArgument::Term(recurse(*argument, context)?));
            }
            if let Some(reduced) = reduce_lambda_application(origin, &terms, env, context, registry, mode, depth + 1) {
                return reduced;
            }
            Some(context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                origin,
                arguments: terms.into_boxed_slice(),
            }))
        }
        ScopedTypeNode::Union(members) => {
            let mut instantiated = Vec::with_capacity(members.len());
            for member in members.iter() {
                instantiated.push(recurse(*member, context)?);
            }
            Some(context.overlay.type_ref(RuntimeOverlayTypeNode::Union(instantiated.into_boxed_slice())))
        }
        ScopedTypeNode::ExactCase { variant, enum_type } => {
            let enum_type = recurse(enum_type, context)?;
            Some(context.overlay.type_ref(RuntimeOverlayTypeNode::ExactCase { variant, enum_type }))
        }
        ScopedTypeNode::Tuple(elements) => {
            let mut instantiated = Vec::with_capacity(elements.len());
            for element in elements.iter() {
                if element.presence != StructuralMemberPresenceRef::Required {
                    return None;
                }
                instantiated.push(RuntimeTupleElement {
                    label: element.label.clone(),
                    ty: recurse(element.ty, context)?,
                });
            }
            use crate::typing::overlay::RuntimePackRemainder as R;
            finish_tuple_recipe(context, registry, instantiated.into_boxed_slice(), R::None, R::None)
        }
        ScopedTypeNode::OpenTuple(open) => {
            use crate::typing::overlay::RuntimePackRemainder as R;
            use telos_type_meta::scoped_type::ScopedAnonymousTupleRemainderRef as S;
            let mut elements = Vec::with_capacity(open.elements.len());
            for element in open.elements.iter() {
                if element.presence != StructuralMemberPresenceRef::Required {
                    return None;
                }
                elements.push(RuntimeTupleElement {
                    label: element.label.clone(),
                    ty: recurse(element.ty, context)?,
                });
            }
            let mut remainder = |tail| match tail {
                S::None => Some(R::None),
                S::Unconstrained => Some(R::Unconstrained),
                S::Typed(ty) => Some(R::Typed(recurse(ty, context)?)),
            };
            let pos = remainder(open.positional_remainder)?;
            let lab = remainder(open.labeled_remainder)?;
            finish_tuple_recipe(context, registry, elements.into_boxed_slice(), pos, lab)
        }
        ScopedTypeNode::Record(fields) => {
            let mut instantiated = Vec::with_capacity(fields.len());
            for field in fields.iter() {
                if field.presence != StructuralMemberPresenceRef::Required {
                    return None;
                }
                instantiated.push(RuntimeRecordField {
                    key: telos_semantic::metadata::stable_identity::from_field_key_ref(&field.key),
                    ty: recurse(field.ty, context)?,
                });
            }
            Some(context.overlay.type_ref(RuntimeOverlayTypeNode::Record(instantiated.into_boxed_slice())))
        }
        ScopedTypeNode::Callable(callable) => {
            let mut parameters = Vec::with_capacity(callable.parameters.len());
            for parameter in callable.parameters.iter() {
                // A legacy Boolean-only rest parameter cannot be grounded
                // into a lane-specific runtime callable contract.
                parameter.exact_rest_mode()?;
                parameters.push(RuntimeCallableParameter {
                    label: parameter.label.clone(),
                    ty: recurse(parameter.ty, context)?,
                    rest: parameter.rest,
                    rest_mode: parameter.rest_mode,
                    rest_value: parameter.rest_value,
                });
            }
            let return_type = recurse(callable.return_type, context)?;
            Some(context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: parameters.into_boxed_slice(),
                return_type,
            }))
        }
        _ => None,
    }
}

/// Whether a portable lambda body is closed: every free subterm grounds to
/// itself, so the lambda needs no frame binding to stand as a ground type
/// constructor.
fn scoped_type_is_closed(
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::scoped_type::ScopedTypeNodeId,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    depth: usize,
) -> bool {
    use telos_type_meta::scoped_type::ScopedTypeNode;
    if depth > 64 {
        return false;
    }
    let Some(entry) = registry.get_pool(pool).and_then(|loaded| loaded.bundle.scoped_types.get(node.0 as usize)) else {
        return false;
    };
    let proper_kind = registry
        .get_pool(pool)
        .and_then(|loaded| loaded.bundle.kinds.get(entry.kind.0 as usize))
        .is_some_and(|kind| matches!(kind.node, telos_type_meta::kind::KindNode::Type));
    let form = entry.form.clone();
    let closed = |node, context: &mut crate::typing::context::TypingContextData| scoped_type_is_closed(pool, node, env, context, registry, depth + 1);
    match form {
        ScopedTypeNode::Bound { .. } => true,
        ScopedTypeNode::Free(free) => {
            let free = RuntimeTypeRef::Base { pool, node: free };
            instantiate_type_ref(free, env, context, registry, RecipeInstantiationMode::Ground, depth + 1) == Some(free)
        }
        ScopedTypeNode::Applied { origin, arguments } => closed(origin, context) && arguments.iter().all(|argument| closed(*argument, context)),
        ScopedTypeNode::Union(members) => members.iter().all(|member| closed(*member, context)),
        ScopedTypeNode::ExactCase { enum_type, .. } => closed(enum_type, context),
        ScopedTypeNode::Tuple(elements) => elements.iter().all(|element| closed(element.ty, context)),
        ScopedTypeNode::OpenTuple(open) => {
            use telos_type_meta::scoped_type::ScopedAnonymousTupleRemainderRef as R;
            open.elements.iter().all(|element| closed(element.ty, context))
                && [open.positional_remainder, open.labeled_remainder].into_iter().all(|tail| match tail {
                    R::Typed(ty) => closed(ty, context),
                    _ => true,
                })
        }
        ScopedTypeNode::TypeMemberProjection(projection)
            if proper_kind && is_canonical_tuple_element(&projection.selector, projection.source_declaration.as_ref()) && projection.arguments.is_empty() =>
        {
            closed(projection.subject, context)
        }
        ScopedTypeNode::TypeMemberProjection(projection)
            if proper_kind && is_canonical_tuple_at(&projection.selector, projection.source_declaration.as_ref()) && projection.arguments.len() == 1 =>
        {
            use telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef;
            closed(projection.subject, context)
                && match projection.arguments[0] {
                    ScopedTypeMemberArgumentRef::Type(ty) => {
                        use telos_type_meta::type_node::TypeMemberArgumentRef;
                        match registry
                            .get_pool(pool)
                            .and_then(|loaded| loaded.bundle.scoped_types.get(ty.0 as usize))
                            .map(|entry| &entry.form)
                        {
                            Some(ScopedTypeNode::Bound { depth: 0, .. }) => true,
                            // A lambda has no captured value environment. A free
                            // literal is closed, but a value parameter remains
                            // free even when this activation happens to bind it.
                            Some(ScopedTypeNode::Free(node)) => {
                                tuple_projection_integer(pool, &TypeMemberArgumentRef::Type(*node), &RuntimeTypeEnvironment::new(Vec::new()), registry)
                                    .is_some()
                            }
                            _ => false,
                        }
                    }
                    ScopedTypeMemberArgumentRef::ConstInt(_) => true,
                    ScopedTypeMemberArgumentRef::SelectorPattern(_) => false,
                }
        }
        ScopedTypeNode::Record(fields) => fields.iter().all(|field| closed(field.ty, context)),
        ScopedTypeNode::Callable(callable) => {
            callable
                .parameters
                .iter()
                .all(|parameter| parameter.exact_rest_mode().is_some() && closed(parameter.ty, context))
                && closed(callable.return_type, context)
        }
        _ => false,
    }
}

/// Applies the shallow intrinsic protocol projections that remain symbolic in
/// portable metadata until their subject is grounded by a runtime environment.
///
/// This mirrors the semantic `Protocol::{Closed,Open,Requirements}` operators:
/// tail replacement is shallow, Requirements removes only optional root
/// entries/rest entries, and recursive roots are changed only when the
/// projection is identity-preserving. Changing a recursive root requires the
/// capture-avoiding `SurfaceSelf` rewrite that the semantic layer also treats
/// as an explicit blocker.
pub(crate) fn runtime_surface_row(
    subject: RuntimeTypeRef,
    context: &crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<crate::typing::overlay::RuntimeSurfaceRow> {
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeSurfaceEntry, RuntimeSurfaceRestEntry, RuntimeSurfaceRouteArm, RuntimeSurfaceRow};
    use telos_type_meta::type_node::{SurfaceRowTailRef, TypeNode};

    match subject {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)?.clone() {
            RuntimeOverlayTypeNode::Surface(row) => Some(row),
            _ => None,
        },
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            let (source, is_recursive) = match &entry.form {
                TypeNode::Surface(row) => (row, false),
                TypeNode::RecursiveSurface(row) => (row, true),
                _ => return None,
            };
            let closed = match source.tail {
                SurfaceRowTailRef::Closed => true,
                SurfaceRowTailRef::Open => false,
                SurfaceRowTailRef::Parameter(_) | SurfaceRowTailRef::Projection(_) => return None,
            };
            Some(RuntimeSurfaceRow {
                is_recursive,
                entries: source
                    .entries
                    .iter()
                    .map(|entry| RuntimeSurfaceEntry {
                        selector: entry.selector.clone(),
                        optional: entry.optional,
                        arms: entry
                            .arms
                            .iter()
                            .map(|arm| RuntimeSurfaceRouteArm {
                                signature: RuntimeTypeRef::Base { pool, node: arm.signature },
                                is_final: arm.is_final,
                                routable: arm.routable,
                            })
                            .collect(),
                    })
                    .collect(),
                rest_entries: source
                    .rest_entries
                    .iter()
                    .map(|entry| {
                        Some(RuntimeSurfaceRestEntry {
                            domain: telos_common::selector::SurfaceRestDomain::try_decode(&entry.pattern).ok()?,
                            optional: entry.optional,
                            arms: entry
                                .arms
                                .iter()
                                .map(|arm| RuntimeSurfaceRouteArm {
                                    signature: RuntimeTypeRef::Base { pool, node: arm.signature },
                                    is_final: arm.is_final,
                                    routable: arm.routable,
                                })
                                .collect(),
                        })
                    })
                    .collect::<Option<_>>()?,
                closed,
            })
        }
    }
}

/// Callable parts of a runtime structural route signature. This does not
/// infer declaration-owned generic binders or rest lane roles.
pub(crate) fn runtime_surface_callable_parts(
    signature: RuntimeTypeRef,
    context: &crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<(Box<[crate::typing::overlay::RuntimeCallableParameter]>, RuntimeTypeRef)> {
    use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode};
    use telos_type_meta::type_node::TypeNode;
    match signature {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let TypeNode::Callable(callable) = &loaded.bundle.types.get(node.0 as usize)?.form else {
                return None;
            };
            Some((
                callable
                    .parameters
                    .iter()
                    .map(|p| RuntimeCallableParameter {
                        label: p.label.clone(),
                        ty: RuntimeTypeRef::Base { pool, node: p.ty },
                        rest: p.rest,
                        rest_mode: p.rest_mode,
                        rest_value: p.rest_value,
                    })
                    .collect(),
                RuntimeTypeRef::Base {
                    pool,
                    node: callable.return_type,
                },
            ))
        }
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Callable { parameters, return_type } => Some((parameters.clone(), *return_type)),
            _ => None,
        },
    }
}

/// Runtime concrete Pack shape, without treating unknown/optional or
/// correlated products as unconstrained captures.
pub(crate) fn runtime_rest_capture_shape(
    ty: RuntimeTypeRef,
    context: &crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<telos_common::selector::RestCaptureShape> {
    use crate::typing::overlay::{RuntimeOverlayTypeNode as O, RuntimePackRemainder as R};
    use telos_common::selector::RestCaptureShape;
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef as A, StructuralMemberPresenceRef, TypeNode};
    match ty {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            match &loaded.bundle.types.get(node.0 as usize)?.form {
                TypeNode::Unit => Some(RestCaptureShape {
                    positional_count: 0,
                    labels: Default::default(),
                    positional_open: false,
                    labeled_open: false,
                }),
                TypeNode::Tuple(elements) => Some(RestCaptureShape {
                    positional_count: elements.len(),
                    labels: Default::default(),
                    positional_open: false,
                    labeled_open: false,
                }),
                TypeNode::OpenTuple(open) => {
                    if open.elements.iter().any(|e| e.presence != StructuralMemberPresenceRef::Required) {
                        return None;
                    }
                    Some(RestCaptureShape {
                        positional_count: open.elements.iter().filter(|e| e.label.is_none()).count(),
                        labels: open.elements.iter().filter_map(|e| e.label.as_ref().map(|label| label.to_string())).collect(),
                        positional_open: open.positional_remainder != A::None,
                        labeled_open: open.labeled_remainder != A::None,
                    })
                }
                TypeNode::Pack(pack) => {
                    if pack.elements.iter().any(|e| e.presence != StructuralMemberPresenceRef::Required) {
                        return None;
                    }
                    Some(RestCaptureShape {
                        positional_count: pack.elements.iter().filter(|e| e.label.is_none()).count(),
                        labels: pack.elements.iter().filter_map(|e| e.label.as_ref().map(|label| label.to_string())).collect(),
                        positional_open: pack.positional_remainder != A::None,
                        labeled_open: pack.labeled_remainder != A::None,
                    })
                }
                _ => None,
            }
        }
        RuntimeTypeRef::Overlay(id) => {
            let (elements, positional_open, labeled_open) = match context.overlay.type_node(id)? {
                O::Tuple(elements) | O::Pack(elements) => (elements, false, false),
                O::OpenTuple {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                }
                | O::OpenPack {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => (elements, *positional_remainder != R::None, *labeled_remainder != R::None),
                O::Special(name) if &**name == "Unit" => {
                    return Some(RestCaptureShape {
                        positional_count: 0,
                        labels: Default::default(),
                        positional_open: false,
                        labeled_open: false,
                    });
                }
                _ => return None,
            };
            Some(RestCaptureShape {
                positional_count: elements.iter().filter(|e| e.label.is_none()).count(),
                labels: elements.iter().filter_map(|e| e.label.as_ref().map(|label| label.to_string())).collect(),
                positional_open,
                labeled_open,
            })
        }
    }
}

/// Runtime mirror of confined_selector_scope for a grounded generic Q.
/// No legacy pattern or unresolved whole-lane approximation establishes authority.
pub(crate) fn confined_runtime_protocol_scope(
    subject: RuntimeTypeRef,
    context: &crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<telos_common::selector::SelectorScope> {
    use telos_common::selector::{RestCaptureShape, RestParameterShape as S, Selector, SelectorDomain, SelectorScope, SurfaceRestDomain};
    use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
    let row = runtime_surface_row(subject, context, registry)?;
    if row.is_recursive {
        return None;
    }
    let mut domains = Vec::new();
    for entry in row.entries.iter().filter(|entry| !entry.optional) {
        let selector = Selector::try_decode_exact(&entry.selector).ok()?;
        if entry.arms.is_empty() || row.rest_entries.iter().any(|rest| rest.optional && rest.domain.contains(&selector)) {
            return None;
        }
        for arm in entry.arms.iter() {
            let (parameters, _) = runtime_surface_callable_parts(arm.signature, context, registry)?;
            if parameters.iter().any(|p| p.exact_rest_mode() != Some(M::None) || p.rest_value.is_some()) {
                return None;
            }
        }
        domains.push(SelectorDomain::exact(selector));
    }
    for entry in row.rest_entries.iter().filter(|entry| !entry.optional) {
        let SurfaceRestDomain::Declared(domain) = &entry.domain else {
            return None;
        };
        if entry.arms.is_empty()
            || row.rest_entries.iter().any(|rest| rest.optional && rest.domain.overlaps(&entry.domain))
            || row.entries.iter().filter(|exact| exact.optional).any(|exact| {
                Selector::try_decode_exact(&exact.selector)
                    .ok()
                    .is_none_or(|selector| entry.domain.contains(&selector))
            })
        {
            return None;
        }
        for arm in entry.arms.iter() {
            if !arm.routable {
                return None;
            }
            let (parameters, _) = runtime_surface_callable_parts(arm.signature, context, registry)?;
            if !domain.matches_parameter_layout(parameters.iter().map(|p| {
                let shape = match (p.exact_rest_mode(), p.rest_value) {
                    (Some(M::None), None) => Some(S::Fixed),
                    (Some(M::Positional), Some(_)) => Some(S::Positional),
                    (Some(M::Labeled), Some(_)) => Some(S::Labeled),
                    (Some(M::Complete), Some(_)) => Some(S::Complete),
                    _ => None,
                };
                (p.label.as_deref(), shape)
            })) {
                return None;
            }
            let mut captures = Vec::new();
            for p in parameters.iter() {
                let (mode, pos, lab) = match p.exact_rest_mode()? {
                    M::None => continue,
                    M::Positional => (S::Positional, true, false),
                    M::Labeled => (S::Labeled, false, true),
                    M::Complete => (S::Complete, true, true),
                    M::Anonymous | M::Named => return None,
                };
                let shape = match p.rest_value? {
                    R::Element | R::Unconstrained => RestCaptureShape {
                        positional_open: pos,
                        labeled_open: lab,
                        ..Default::default()
                    },
                    R::Lane => runtime_rest_capture_shape(p.ty, context, registry)?,
                };
                captures.push((mode, shape));
            }
            domains.push(domain.effective_capture_domain(captures)?);
        }
    }
    Some(SelectorScope::new(domains))
}

fn project_runtime_protocol_surface(
    subject: RuntimeTypeRef,
    selector: &str,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    use crate::typing::overlay::RuntimeOverlayTypeNode;

    let row = runtime_surface_row(subject, context, registry)?;
    let mut projected = row.clone();
    match selector {
        "Closed" | "Exact" => projected.closed = true,
        "Open" => projected.closed = false,
        "Requirements" => {
            projected.entries = projected.entries.iter().filter(|entry| !entry.optional).cloned().collect();
            projected.rest_entries = projected.rest_entries.iter().filter(|entry| !entry.optional).cloned().collect();
        }
        _ => return None,
    }

    if row.is_recursive && projected != row {
        return None;
    }
    if projected == row {
        return Some(subject);
    }
    Some(context.overlay.type_ref(RuntimeOverlayTypeNode::Surface(projected)))
}

fn instantiate_type_ref(
    ty: RuntimeTypeRef,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<RuntimeTypeRef> {
    if depth > 64 {
        return None;
    }
    match ty {
        RuntimeTypeRef::Overlay(id) => {
            let node = context.overlay.type_node(id)?.clone();
            match node {
                crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { .. } => Some(ty),
                crate::typing::overlay::RuntimeOverlayTypeNode::ExactCase { variant, enum_type } => {
                    let enum_type = instantiate_type_ref(enum_type, env, context, registry, mode, depth + 1)?;
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::ExactCase { variant, enum_type }),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                    let new_origin = instantiate_type_ref(origin, env, context, registry, mode, depth + 1)?;
                    let mut new_args = Vec::with_capacity(arguments.len());
                    for arg in arguments.iter() {
                        new_args.push(match arg {
                            crate::typing::overlay::RuntimeStaticArgument::Term(arg) => {
                                crate::typing::overlay::RuntimeStaticArgument::Term(instantiate_type_ref(*arg, env, context, registry, mode, depth + 1)?)
                            }
                            crate::typing::overlay::RuntimeStaticArgument::RecordRow(row) => {
                                crate::typing::overlay::RuntimeStaticArgument::RecordRow(instantiate_record_row(row, env, context, registry, mode, depth + 1)?)
                            }
                            crate::typing::overlay::RuntimeStaticArgument::DynamicType if mode == RecipeInstantiationMode::Ground => return None,
                            crate::typing::overlay::RuntimeStaticArgument::DynamicType => crate::typing::overlay::RuntimeStaticArgument::DynamicType,
                            crate::typing::overlay::RuntimeStaticArgument::ValueParameter(parameter) => {
                                if let Some(value) = env.get_value(parameter) {
                                    crate::typing::overlay::RuntimeStaticArgument::Value {
                                        pool: value.pool,
                                        node: value.node,
                                    }
                                } else if mode.requires_ground() {
                                    return None;
                                } else {
                                    crate::typing::overlay::RuntimeStaticArgument::ValueParameter(parameter.clone())
                                }
                            }
                            crate::typing::overlay::RuntimeStaticArgument::Value { pool, node } => {
                                if mode.requires_ground() {
                                    require_ground_static_value(*pool, *node, context, registry, depth + 1)?;
                                }
                                crate::typing::overlay::RuntimeStaticArgument::Value { pool: *pool, node: *node }
                            }
                        });
                    }
                    if let Some(reduced) = reduce_lambda_application(new_origin, &new_args, env, context, registry, mode, depth + 1) {
                        return reduced;
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
                        origin: new_origin,
                        arguments: new_args.into_boxed_slice(),
                    }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Union(members) => {
                    let mut new_members = Vec::with_capacity(members.len());
                    for m in members.iter() {
                        new_members.push(instantiate_type_ref(*m, env, context, registry, mode, depth + 1)?);
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(new_members.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Intersection(members) => {
                    let mut new_members = Vec::with_capacity(members.len());
                    for m in members.iter() {
                        new_members.push(instantiate_type_ref(*m, env, context, registry, mode, depth + 1)?);
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Intersection(new_members.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements) => {
                    let mut new_elements = Vec::with_capacity(elements.len());
                    for el in elements.iter() {
                        let new_ty = instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?;
                        new_elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: new_ty,
                        });
                    }
                    use crate::typing::overlay::RuntimePackRemainder as R;
                    finish_tuple_recipe(context, registry, new_elements.into_boxed_slice(), R::None, R::None)
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::OpenTuple {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    use crate::typing::overlay::RuntimePackRemainder;
                    let mut instantiated = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        instantiated.push(crate::typing::overlay::RuntimeTupleElement {
                            label: element.label.clone(),
                            ty: instantiate_type_ref(element.ty, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    let positional_remainder = match positional_remainder {
                        RuntimePackRemainder::None => RuntimePackRemainder::None,
                        RuntimePackRemainder::Unconstrained => RuntimePackRemainder::Unconstrained,
                        RuntimePackRemainder::Typed(ty) => RuntimePackRemainder::Typed(instantiate_type_ref(ty, env, context, registry, mode, depth + 1)?),
                    };
                    let labeled_remainder = match labeled_remainder {
                        RuntimePackRemainder::None => RuntimePackRemainder::None,
                        RuntimePackRemainder::Unconstrained => RuntimePackRemainder::Unconstrained,
                        RuntimePackRemainder::Typed(ty) => RuntimePackRemainder::Typed(instantiate_type_ref(ty, env, context, registry, mode, depth + 1)?),
                    };
                    finish_tuple_recipe(context, registry, instantiated.into_boxed_slice(), positional_remainder, labeled_remainder)
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements) => {
                    let mut instantiated = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        instantiated.push(crate::typing::overlay::RuntimeTupleElement {
                            label: element.label.clone(),
                            ty: instantiate_type_ref(element.ty, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(instantiated.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::TypePack(elements) => {
                    let elements = elements
                        .iter()
                        .map(|element| instantiate_type_ref(*element, env, context, registry, mode, depth + 1))
                        .collect::<Option<Box<[_]>>>()?;
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::TypePack(elements)))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::LabeledTypePack(elements) => {
                    let elements = elements
                        .iter()
                        .map(|element| {
                            Some(crate::typing::overlay::RuntimeLabeledTypePackElement {
                                label: element.label.clone(),
                                element: instantiate_type_ref(element.element, env, context, registry, mode, depth + 1)?,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::LabeledTypePack(elements)),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled } => {
                    let positionals = instantiate_type_ref(positionals, env, context, registry, mode, depth + 1)?;
                    let labeled = instantiate_type_ref(labeled, env, context, registry, mode, depth + 1)?;
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled }),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::OpenPack {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    use crate::typing::overlay::RuntimePackRemainder;
                    let mut instantiated = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        instantiated.push(crate::typing::overlay::RuntimeTupleElement {
                            label: element.label.clone(),
                            ty: instantiate_type_ref(element.ty, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    let positional_remainder = match positional_remainder {
                        RuntimePackRemainder::None => RuntimePackRemainder::None,
                        RuntimePackRemainder::Unconstrained => RuntimePackRemainder::Unconstrained,
                        RuntimePackRemainder::Typed(ty) => RuntimePackRemainder::Typed(instantiate_type_ref(ty, env, context, registry, mode, depth + 1)?),
                    };
                    let labeled_remainder = match labeled_remainder {
                        RuntimePackRemainder::None => RuntimePackRemainder::None,
                        RuntimePackRemainder::Unconstrained => RuntimePackRemainder::Unconstrained,
                        RuntimePackRemainder::Typed(ty) => RuntimePackRemainder::Typed(instantiate_type_ref(ty, env, context, registry, mode, depth + 1)?),
                    };
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::OpenPack {
                        elements: instantiated.into_boxed_slice(),
                        positional_remainder,
                        labeled_remainder,
                    }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Record(fields) => {
                    let mut new_fields = Vec::with_capacity(fields.len());
                    for f in fields.iter() {
                        let new_ty = instantiate_type_ref(f.ty, env, context, registry, mode, depth + 1)?;
                        new_fields.push(crate::typing::overlay::RuntimeRecordField {
                            key: f.key.clone(),
                            ty: new_ty,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Record(new_fields.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder } => {
                    let mut new_fields = Vec::with_capacity(fields.len());
                    for f in fields.iter() {
                        let new_ty = instantiate_type_ref(f.ty, env, context, registry, mode, depth + 1)?;
                        new_fields.push(crate::typing::overlay::RuntimeRecordField {
                            key: f.key.clone(),
                            ty: new_ty,
                        });
                    }
                    let remainder = match remainder {
                        crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type } => {
                            let key_type = match key_type {
                                Some(k) => Some(instantiate_type_ref(k, env, context, registry, mode, depth + 1)?),
                                None => None,
                            };
                            crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type }
                        }
                        crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type, value_type } => {
                            let key_type = match key_type {
                                Some(k) => Some(instantiate_type_ref(k, env, context, registry, mode, depth + 1)?),
                                None => None,
                            };
                            let value_type = instantiate_type_ref(value_type, env, context, registry, mode, depth + 1)?;
                            crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type, value_type }
                        }
                    };
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::AnonymousRecord {
                        fields: new_fields.into_boxed_slice(),
                        remainder,
                    }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Callable { parameters, return_type } => {
                    let mut new_params = Vec::with_capacity(parameters.len());
                    for p in parameters.iter() {
                        let new_ty = instantiate_type_ref(p.ty, env, context, registry, mode, depth + 1)?;
                        new_params.push(crate::typing::overlay::RuntimeCallableParameter {
                            label: p.label.clone(),
                            ty: new_ty,
                            rest: p.rest,
                            rest_mode: p.rest_mode,
                            rest_value: p.rest_value,
                        });
                    }
                    let new_return = instantiate_type_ref(return_type, env, context, registry, mode, depth + 1)?;
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Callable {
                        parameters: new_params.into_boxed_slice(),
                        return_type: new_return,
                    }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key) => {
                    let mut key = *key;
                    key.surface = instantiate_type_ref(key.surface, env, context, registry, mode, depth + 1)?;
                    for generic in key.generics.iter_mut() {
                        *generic = instantiate_type_ref(*generic, env, context, registry, mode, depth + 1)?;
                    }
                    key.pack = match key.pack {
                        crate::typing::overlay::RuntimeCallKeyPack::Caller(pack) => {
                            crate::typing::overlay::RuntimeCallKeyPack::Caller(instantiate_type_ref(pack, env, context, registry, mode, depth + 1)?)
                        }
                        crate::typing::overlay::RuntimeCallKeyPack::Lanes(mut lanes) => {
                            for lane in lanes.iter_mut() {
                                *lane = instantiate_type_ref(*lane, env, context, registry, mode, depth + 1)?;
                            }
                            crate::typing::overlay::RuntimeCallKeyPack::Lanes(lanes)
                        }
                    };
                    key.result = instantiate_type_ref(key.result, env, context, registry, mode, depth + 1)?;
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(Box::new(key))))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(inner) => {
                    let inner = instantiate_type_ref(inner, env, context, registry, mode, depth + 1)?;
                    Some(match inner {
                        RuntimeTypeRef::Overlay(inner_id)
                            if matches!(
                                context.overlay.type_node(inner_id),
                                Some(crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(_))
                            ) =>
                        {
                            inner
                        }
                        _ => context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(inner)),
                    })
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Special(name) => (!mode.requires_ground() || name.as_ref() != "Dynamic").then_some(ty),
                crate::typing::overlay::RuntimeOverlayTypeNode::SelfType(class_opt) => {
                    if let Some(self_ty) = env.self_type {
                        if mode.requires_ground() {
                            instantiate_type_ref(self_ty, env, context, registry, mode, depth + 1)
                        } else {
                            Some(self_ty)
                        }
                    } else if let Some(class) = class_opt
                        && mode.requires_ground()
                    {
                        Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class }))
                    } else {
                        (!mode.requires_ground()).then_some(ty)
                    }
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Surface(row) => {
                    let mut entries = Vec::with_capacity(row.entries.len());
                    for entry in row.entries.iter() {
                        let mut arms = Vec::with_capacity(entry.arms.len());
                        for arm in entry.arms.iter() {
                            arms.push(crate::typing::overlay::RuntimeSurfaceRouteArm {
                                signature: instantiate_type_ref(arm.signature, env, context, registry, mode, depth + 1)?,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        entries.push(crate::typing::overlay::RuntimeSurfaceEntry {
                            selector: entry.selector.clone(),
                            optional: entry.optional,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                    let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
                    for rest in row.rest_entries.iter() {
                        let mut arms = Vec::with_capacity(rest.arms.len());
                        for arm in rest.arms.iter() {
                            arms.push(crate::typing::overlay::RuntimeSurfaceRouteArm {
                                signature: instantiate_type_ref(arm.signature, env, context, registry, mode, depth + 1)?,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        rest_entries.push(crate::typing::overlay::RuntimeSurfaceRestEntry {
                            domain: rest.domain.clone(),
                            optional: rest.optional,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Surface(
                        crate::typing::overlay::RuntimeSurfaceRow {
                            is_recursive: row.is_recursive,
                            entries: entries.into_boxed_slice(),
                            rest_entries: rest_entries.into_boxed_slice(),
                            closed: row.closed,
                        },
                    )))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceSelf(_) => Some(ty),
                crate::typing::overlay::RuntimeOverlayTypeNode::TypeLambda { .. } => (!mode.requires_ground()).then_some(ty),
            }
        }
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            match &entry.form {
                telos_type_meta::type_node::TypeNode::Parameter(param) => match env.get(param) {
                    Some(bound) if mode.requires_ground() => instantiate_type_ref(bound, env, context, registry, mode, depth + 1),
                    Some(bound) => Some(bound),
                    None if mode.requires_ground() => {
                        if std::env::var_os("TELOS_DEBUG_GROUND").is_some() {
                            eprintln!("DEBUGGROUND missing param {param:?}\n  env={:?}", env);
                        }
                        None
                    }
                    None if mode == RecipeInstantiationMode::PreserveUnbound => Some(ty),
                    // Ordinary erased dispatch still accepts a missing binding.
                    None => Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Dynamic".into())),
                    ),
                },
                telos_type_meta::type_node::TypeNode::AssociatedProjection {
                    subject,
                    trait_application,
                    requirement,
                } => {
                    let instantiated_subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: *subject }, env, context, registry, mode, depth + 1)?;
                    match call_key_projection(context, instantiated_subject, requirement) {
                        CallKeyProjection::Reduced(reduced) => instantiate_type_ref(reduced, env, context, registry, mode, depth + 1),
                        // A requirement of `Call<S>` that has no runtime type term yet.
                        CallKeyProjection::Unrepresentable => {
                            if std::env::var_os("TELOS_DEBUG_GROUND").is_some() {
                                eprintln!("DEBUGGROUND unrepresentable {requirement:?}");
                            }
                            None
                        }
                        // Non-CallKey trait associated projections reduce via certified runtime conformance authority.
                        CallKeyProjection::NotCallKey => {
                            let mut trait_args = Vec::with_capacity(trait_application.arguments.len());
                            let mut args_ok = true;
                            for &arg in trait_application.arguments.iter() {
                                if let Some(arg_ty) = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: arg }, env, context, registry, mode, depth + 1) {
                                    trait_args.push(arg_ty);
                                } else {
                                    args_ok = false;
                                    break;
                                }
                            }
                            if args_ok
                                && let Some(reduced) = crate::typing::runtime_conformance::reduce_associated_projection_runtime(
                                    instantiated_subject,
                                    &trait_application.declaration,
                                    &trait_args,
                                    requirement,
                                    context,
                                    registry,
                                )
                            {
                                instantiate_type_ref(reduced, env, context, registry, mode, depth + 1)
                            } else if mode.requires_ground() {
                                if std::env::var_os("TELOS_DEBUG_GROUND").is_some() {
                                    eprintln!("DEBUGGROUND notcallkey {requirement:?} subject={instantiated_subject:?}");
                                }
                                None
                            } else {
                                Some(ty)
                            }
                        }
                    }
                }
                telos_type_meta::type_node::TypeNode::SelfType(_) => {
                    if let Some(self_ty) = env.self_type {
                        if mode.requires_ground() {
                            instantiate_type_ref(self_ty, env, context, registry, mode, depth + 1)
                        } else {
                            Some(self_ty)
                        }
                    } else if mode.requires_ground() {
                        None
                    } else {
                        Some(ty)
                    }
                }
                telos_type_meta::type_node::TypeNode::Nominal { .. }
                | telos_type_meta::type_node::TypeNode::Never
                | telos_type_meta::type_node::TypeNode::Unit
                | telos_type_meta::type_node::TypeNode::Any
                | telos_type_meta::type_node::TypeNode::ConstInt(_)
                | telos_type_meta::type_node::TypeNode::TypeForm(_) => Some(ty),
                telos_type_meta::type_node::TypeNode::Exact(value_id) => {
                    if mode.requires_ground() {
                        require_ground_static_value(pool, *value_id, context, registry, depth + 1)?;
                    }
                    Some(ty)
                }
                telos_type_meta::type_node::TypeNode::Applied { origin, arguments } => {
                    if arguments
                        .iter()
                        .any(|argument| matches!(argument, telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) if row.tail.is_some() || row.remainder.is_some()))
                    {
                        // Runtime type environments bind proper type terms only.
                        // An open row cannot be made exact by erasing or closing its tail.
                        return None;
                    }
                    let new_origin = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: *origin }, env, context, registry, mode, depth + 1)?;
                    let mut new_args = Vec::with_capacity(arguments.len());
                    for arg in arguments.iter() {
                        new_args.push(match arg {
                            telos_type_meta::type_node::StaticArgumentRef::Term(arg) => {
                                let arg_form = loaded.bundle.types.get(arg.0 as usize).map(|entry| &entry.form);
                                if let Some(telos_type_meta::type_node::TypeNode::Parameter(parameter)) = arg_form
                                    && let Some(bound) = env.get_value(parameter)
                                {
                                    crate::typing::overlay::RuntimeStaticArgument::Value {
                                        pool: bound.pool,
                                        node: bound.node,
                                    }
                                } else if let Some(telos_type_meta::type_node::TypeNode::Exact(value_node)) = arg_form
                                    && let Some(parameter) = static_value_parameter_ref(pool, *value_node, registry)
                                    && let Some(bound) = env.get_value(&parameter)
                                {
                                    crate::typing::overlay::RuntimeStaticArgument::Value {
                                        pool: bound.pool,
                                        node: bound.node,
                                    }
                                } else {
                                    crate::typing::overlay::RuntimeStaticArgument::Term(instantiate_type_ref(
                                        RuntimeTypeRef::Base { pool, node: *arg },
                                        env,
                                        context,
                                        registry,
                                        mode,
                                        depth + 1,
                                    )?)
                                }
                            }
                            telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) => {
                                let mut fields = Vec::with_capacity(row.fields.len());
                                for field in row.fields.iter() {
                                    fields.push(crate::typing::overlay::RuntimeRecordField {
                                        key: telos_semantic::metadata::stable_identity::from_field_key_ref(&field.key),
                                        ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: field.ty }, env, context, registry, mode, depth + 1)?,
                                    });
                                }
                                crate::typing::overlay::RuntimeStaticArgument::RecordRow(crate::typing::overlay::RuntimeRecordRow {
                                    fields: fields.into_boxed_slice(),
                                    tail: row.tail.clone(),
                                })
                            }
                            telos_type_meta::type_node::StaticArgumentRef::GeneralRecordRow(_) => return None,
                            telos_type_meta::type_node::StaticArgumentRef::DynamicType if mode == RecipeInstantiationMode::Ground => return None,
                            telos_type_meta::type_node::StaticArgumentRef::DynamicType => crate::typing::overlay::RuntimeStaticArgument::DynamicType,
                            telos_type_meta::type_node::StaticArgumentRef::Value(value) => {
                                if let Some(parameter) = static_value_parameter_ref(pool, *value, registry) {
                                    if let Some(bound) = env.get_value(&parameter) {
                                        crate::typing::overlay::RuntimeStaticArgument::Value {
                                            pool: bound.pool,
                                            node: bound.node,
                                        }
                                    } else if mode.requires_ground() {
                                        return None;
                                    } else {
                                        crate::typing::overlay::RuntimeStaticArgument::ValueParameter(parameter)
                                    }
                                } else {
                                    if mode.requires_ground() {
                                        require_ground_static_value(pool, *value, context, registry, depth + 1)?;
                                    }
                                    crate::typing::overlay::RuntimeStaticArgument::Value { pool, node: *value }
                                }
                            }
                        });
                    }
                    if let Some(reduced) = reduce_lambda_application(new_origin, &new_args, env, context, registry, mode, depth + 1) {
                        return reduced;
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
                        origin: new_origin,
                        arguments: new_args.into_boxed_slice(),
                    }))
                }
                telos_type_meta::type_node::TypeNode::Union(members) => {
                    let mut new_members = Vec::with_capacity(members.len());
                    for m in members.iter() {
                        new_members.push(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node: *m },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(new_members.into_boxed_slice())),
                    )
                }
                telos_type_meta::type_node::TypeNode::Intersection(members) => {
                    let mut new_members = Vec::with_capacity(members.len());
                    for m in members.iter() {
                        new_members.push(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node: *m },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Intersection(new_members.into_boxed_slice())),
                    )
                }
                telos_type_meta::type_node::TypeNode::Tuple(elements) => {
                    if elements
                        .iter()
                        .any(|element| element.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                    {
                        if check_base_children_unchanged(pool, elements.iter().map(|el| el.ty), env, context, registry, mode, depth)? {
                            return Some(ty);
                        }
                        if mode.requires_ground() {
                            return None;
                        }
                    }
                    let mut new_elements = Vec::with_capacity(elements.len());
                    for el in elements.iter() {
                        let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: el.ty }, env, context, registry, mode, depth + 1)?;
                        new_elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: new_ty,
                        });
                    }
                    use crate::typing::overlay::RuntimePackRemainder as R;
                    finish_tuple_recipe(context, registry, new_elements.into_boxed_slice(), R::None, R::None)
                }
                telos_type_meta::type_node::TypeNode::OpenTuple(open) => {
                    use crate::typing::overlay::RuntimePackRemainder;
                    let mut children: Vec<_> = open.elements.iter().map(|el| el.ty).collect();
                    if let telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(r) = open.positional_remainder {
                        children.push(r);
                    }
                    if let telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(r) = open.labeled_remainder {
                        children.push(r);
                    }
                    if check_base_children_unchanged(pool, children, env, context, registry, mode, depth)? {
                        return Some(ty);
                    }
                    if open
                        .elements
                        .iter()
                        .any(|el| el.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                    {
                        return if mode.requires_ground() { None } else { Some(ty) };
                    }
                    let mut elements = Vec::with_capacity(open.elements.len());
                    for el in open.elements.iter() {
                        elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: el.ty }, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    let positional_remainder = match open.positional_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => RuntimePackRemainder::None,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => RuntimePackRemainder::Unconstrained,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(node) => RuntimePackRemainder::Typed(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?),
                    };
                    let labeled_remainder = match open.labeled_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => RuntimePackRemainder::None,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => RuntimePackRemainder::Unconstrained,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(node) => RuntimePackRemainder::Typed(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?),
                    };
                    finish_tuple_recipe(context, registry, elements.into_boxed_slice(), positional_remainder, labeled_remainder)
                }
                telos_type_meta::type_node::TypeNode::Pack(pack) => {
                    use crate::typing::overlay::RuntimePackRemainder;

                    if pack
                        .elements
                        .iter()
                        .any(|element| element.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                    {
                        let mut children: Vec<_> = pack.elements.iter().map(|el| el.ty).collect();
                        if let telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(r) = pack.positional_remainder {
                            children.push(r);
                        }
                        if let telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(r) = pack.labeled_remainder {
                            children.push(r);
                        }
                        return if check_base_children_unchanged(pool, children, env, context, registry, mode, depth)? {
                            Some(ty)
                        } else {
                            None
                        };
                    }

                    let mut elements = Vec::with_capacity(pack.elements.len());
                    for element in pack.elements.iter() {
                        elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: element.label.clone(),
                            ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: element.ty }, env, context, registry, mode, depth + 1)?,
                        });
                    }

                    let positional_remainder = match pack.positional_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => RuntimePackRemainder::None,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => RuntimePackRemainder::Unconstrained,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(node) => RuntimePackRemainder::Typed(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?),
                    };
                    let labeled_remainder = match pack.labeled_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => RuntimePackRemainder::None,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => RuntimePackRemainder::Unconstrained,
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(node) => RuntimePackRemainder::Typed(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?),
                    };

                    if matches!(positional_remainder, RuntimePackRemainder::None) && matches!(labeled_remainder, RuntimePackRemainder::None) {
                        Some(
                            context
                                .overlay
                                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice())),
                        )
                    } else {
                        Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::OpenPack {
                            elements: elements.into_boxed_slice(),
                            positional_remainder,
                            labeled_remainder,
                        }))
                    }
                }
                telos_type_meta::type_node::TypeNode::Record(fields) => {
                    if fields
                        .iter()
                        .any(|field| field.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                    {
                        if check_base_children_unchanged(pool, fields.iter().map(|f| f.ty), env, context, registry, mode, depth)? {
                            return Some(ty);
                        }
                        if mode.requires_ground() {
                            return None;
                        }
                    }
                    let mut new_fields = Vec::with_capacity(fields.len());
                    for f in fields.iter() {
                        let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: f.ty }, env, context, registry, mode, depth + 1)?;
                        new_fields.push(crate::typing::overlay::RuntimeRecordField {
                            key: telos_semantic::metadata::stable_identity::from_field_key_ref(&f.key),
                            ty: new_ty,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Record(new_fields.into_boxed_slice())),
                    )
                }
                telos_type_meta::type_node::TypeNode::OpenRecord(_) => {
                    if mode.requires_ground() {
                        None
                    } else {
                        Some(ty)
                    }
                }
                telos_type_meta::type_node::TypeNode::AnonymousRecord(anon) => {
                    let mut children: Vec<_> = anon.fields.iter().map(|f| f.ty).collect();
                    match anon.remainder {
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::Unconstrained => {}
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::Typed(val) => {
                            children.push(val);
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                            children.push(key_type);
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                            children.push(key_type);
                            children.push(value_type);
                        }
                    }
                    if check_base_children_unchanged(pool, children, env, context, registry, mode, depth)? {
                        return Some(ty);
                    }
                    if anon
                        .fields
                        .iter()
                        .any(|f| f.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                    {
                        return if mode.requires_ground() { None } else { Some(ty) };
                    }
                    let mut fields = Vec::with_capacity(anon.fields.len());
                    for f in anon.fields.iter() {
                        fields.push(crate::typing::overlay::RuntimeRecordField {
                            key: telos_semantic::metadata::stable_identity::from_field_key_ref(&f.key),
                            ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: f.ty }, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    let remainder = match anon.remainder {
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::Unconstrained => {
                            crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: None }
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::Typed(val) => {
                            let value_type = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: val }, env, context, registry, mode, depth + 1)?;
                            crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type: None, value_type }
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                            let key_type = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: key_type }, env, context, registry, mode, depth + 1)?;
                            crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: Some(key_type) }
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                            let key_type = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: key_type }, env, context, registry, mode, depth + 1)?;
                            let value_type = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: value_type }, env, context, registry, mode, depth + 1)?;
                            crate::typing::overlay::RuntimeRecordRemainder::Typed {
                                key_type: Some(key_type),
                                value_type,
                            }
                        }
                    };
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::AnonymousRecord {
                        fields: fields.into_boxed_slice(),
                        remainder,
                    }))
                }
                telos_type_meta::type_node::TypeNode::GeneralRecord(general) => {
                    let mut children: Vec<_> = general.fields.iter().map(|f| f.ty).collect();
                    match general.tail {
                        telos_type_meta::type_node::GeneralRecordTailRef::Closed => {
                            let all_required = general
                                .fields
                                .iter()
                                .all(|f| f.presence == telos_type_meta::type_node::StructuralMemberPresenceRef::Required);
                            if all_required {
                                let mut new_fields = Vec::with_capacity(general.fields.len());
                                for f in general.fields.iter() {
                                    let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: f.ty }, env, context, registry, mode, depth + 1)?;
                                    new_fields.push(crate::typing::overlay::RuntimeRecordField {
                                        key: telos_semantic::metadata::stable_identity::from_field_key_ref(&f.key),
                                        ty: new_ty,
                                    });
                                }
                                return Some(
                                    context
                                        .overlay
                                        .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Record(new_fields.into_boxed_slice())),
                                );
                            }
                            if check_base_children_unchanged(pool, children, env, context, registry, mode, depth)? {
                                Some(ty)
                            } else if mode.requires_ground() {
                                None
                            } else {
                                Some(ty)
                            }
                        }
                        telos_type_meta::type_node::GeneralRecordTailRef::Parameter(_) => {
                            if mode.requires_ground() {
                                None
                            } else {
                                Some(ty)
                            }
                        }
                        telos_type_meta::type_node::GeneralRecordTailRef::AnonymousUnconstrained { key_type } => {
                            children.push(key_type);
                            if check_base_children_unchanged(pool, children, env, context, registry, mode, depth)? {
                                Some(ty)
                            } else if general
                                .fields
                                .iter()
                                .all(|f| f.presence == telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                            {
                                let mut fields = Vec::with_capacity(general.fields.len());
                                for f in general.fields.iter() {
                                    fields.push(crate::typing::overlay::RuntimeRecordField {
                                        key: telos_semantic::metadata::stable_identity::from_field_key_ref(&f.key),
                                        ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: f.ty }, env, context, registry, mode, depth + 1)?,
                                    });
                                }
                                let key_type = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: key_type }, env, context, registry, mode, depth + 1)?;
                                Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::AnonymousRecord {
                                    fields: fields.into_boxed_slice(),
                                    remainder: crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: Some(key_type) },
                                }))
                            } else if mode.requires_ground() {
                                None
                            } else {
                                Some(ty)
                            }
                        }
                        telos_type_meta::type_node::GeneralRecordTailRef::AnonymousTyped { key_type, value_type } => {
                            children.push(key_type);
                            children.push(value_type);
                            if check_base_children_unchanged(pool, children, env, context, registry, mode, depth)? {
                                Some(ty)
                            } else if general
                                .fields
                                .iter()
                                .all(|f| f.presence == telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                            {
                                let mut fields = Vec::with_capacity(general.fields.len());
                                for f in general.fields.iter() {
                                    fields.push(crate::typing::overlay::RuntimeRecordField {
                                        key: telos_semantic::metadata::stable_identity::from_field_key_ref(&f.key),
                                        ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: f.ty }, env, context, registry, mode, depth + 1)?,
                                    });
                                }
                                let key_type = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: key_type }, env, context, registry, mode, depth + 1)?;
                                let value_type =
                                    instantiate_type_ref(RuntimeTypeRef::Base { pool, node: value_type }, env, context, registry, mode, depth + 1)?;
                                Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::AnonymousRecord {
                                    fields: fields.into_boxed_slice(),
                                    remainder: crate::typing::overlay::RuntimeRecordRemainder::Typed {
                                        key_type: Some(key_type),
                                        value_type,
                                    },
                                }))
                            } else if mode.requires_ground() {
                                None
                            } else {
                                Some(ty)
                            }
                        }
                    }
                }
                telos_type_meta::type_node::TypeNode::Callable(callable) => {
                    let mut changed = false;
                    let mut new_params = Vec::with_capacity(callable.parameters.len());
                    for p in callable.parameters.iter() {
                        let orig = RuntimeTypeRef::Base { pool, node: p.ty };
                        let new_ty = instantiate_type_ref(orig, env, context, registry, mode, depth + 1)?;
                        changed |= new_ty != orig;
                        new_params.push(crate::typing::overlay::RuntimeCallableParameter {
                            label: p.label.clone(),
                            ty: new_ty,
                            rest: p.rest,
                            rest_mode: p.rest_mode,
                            rest_value: p.rest_value,
                        });
                    }
                    let orig_return = RuntimeTypeRef::Base {
                        pool,
                        node: callable.return_type,
                    };
                    let new_return = instantiate_type_ref(orig_return, env, context, registry, mode, depth + 1)?;
                    changed |= new_return != orig_return;
                    if !changed && mode == RecipeInstantiationMode::PreserveUnbound {
                        return Some(ty);
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Callable {
                        parameters: new_params.into_boxed_slice(),
                        return_type: new_return,
                    }))
                }
                telos_type_meta::type_node::TypeNode::TypePack(elements) => {
                    let mut changed = false;
                    let mut instantiated = Vec::with_capacity(elements.len());
                    for &element in elements.iter() {
                        let original = RuntimeTypeRef::Base { pool, node: element };
                        let element = instantiate_type_ref(original, env, context, registry, mode, depth + 1)?;
                        changed |= element != original;
                        instantiated.push(element);
                    }
                    if changed {
                        Some(
                            context
                                .overlay
                                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::TypePack(instantiated.into_boxed_slice())),
                        )
                    } else {
                        Some(ty)
                    }
                }
                telos_type_meta::type_node::TypeNode::TypePackConcat(elements) | telos_type_meta::type_node::TypeNode::LabeledTypePackConcat(elements) => {
                    if check_base_children_unchanged(pool, elements.iter().copied(), env, context, registry, mode, depth)? {
                        Some(ty)
                    } else if mode.requires_ground() {
                        None
                    } else {
                        Some(ty)
                    }
                }
                telos_type_meta::type_node::TypeNode::LabeledTypePack(elements) => {
                    let mut changed = false;
                    let mut instantiated = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        let original = RuntimeTypeRef::Base { pool, node: element.element };
                        let bound = instantiate_type_ref(original, env, context, registry, mode, depth + 1)?;
                        changed |= bound != original;
                        instantiated.push(crate::typing::overlay::RuntimeLabeledTypePackElement {
                            label: element.label.clone(),
                            element: bound,
                        });
                    }
                    if changed {
                        Some(
                            context
                                .overlay
                                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::LabeledTypePack(instantiated.into_boxed_slice())),
                        )
                    } else {
                        Some(ty)
                    }
                }
                telos_type_meta::type_node::TypeNode::CompleteTypePack { positionals, labeled } => {
                    let original_positionals = RuntimeTypeRef::Base { pool, node: *positionals };
                    let original_labeled = RuntimeTypeRef::Base { pool, node: *labeled };
                    let positionals = instantiate_type_ref(original_positionals, env, context, registry, mode, depth + 1)?;
                    let labeled = instantiate_type_ref(original_labeled, env, context, registry, mode, depth + 1)?;
                    if positionals != original_positionals || labeled != original_labeled {
                        Some(
                            context
                                .overlay
                                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled }),
                        )
                    } else {
                        Some(ty)
                    }
                }
                telos_type_meta::type_node::TypeNode::TupleFromPacks { positionals, labeled } => {
                    let pos_ref = RuntimeTypeRef::Base { pool, node: *positionals };
                    let lab_ref = RuntimeTypeRef::Base { pool, node: *labeled };
                    if let (Some(pos), Some(lab)) = (
                        instantiate_positional_pack(pos_ref, env, context, registry, mode, depth + 1),
                        instantiate_labeled_pack(lab_ref, env, context, registry, mode, depth + 1),
                    ) {
                        if pos.is_empty() && lab.is_empty() {
                            return Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Unit".into())));
                        }
                        let mut elements = Vec::with_capacity(pos.len() + lab.len());
                        for elem in pos {
                            elements.push(crate::typing::overlay::RuntimeTupleElement { label: None, ty: elem });
                        }
                        for (label, elem) in lab {
                            elements.push(crate::typing::overlay::RuntimeTupleElement { label: Some(label), ty: elem });
                        }
                        use crate::typing::overlay::RuntimePackRemainder as R;
                        return finish_tuple_recipe(context, registry, elements.into_boxed_slice(), R::None, R::None);
                    }
                    if let (Some((mut pos, positional_remainder)), Some((lab, labeled_remainder))) = (
                        instantiate_tuple_lane(pos_ref, false, env, context, registry, mode, depth + 1),
                        instantiate_tuple_lane(lab_ref, true, env, context, registry, mode, depth + 1),
                    ) {
                        pos.extend(lab);
                        return finish_tuple_recipe(context, registry, pos.into_boxed_slice(), positional_remainder, labeled_remainder);
                    }
                    if mode.requires_ground() { None } else { Some(ty) }
                }
                telos_type_meta::type_node::TypeNode::PackFromPacks { positionals, labeled } => {
                    let pos_ref = RuntimeTypeRef::Base { pool, node: *positionals };
                    let lab_ref = RuntimeTypeRef::Base { pool, node: *labeled };
                    if let (Some(pos), Some(lab)) = (
                        instantiate_positional_pack(pos_ref, env, context, registry, mode, depth + 1),
                        instantiate_labeled_pack(lab_ref, env, context, registry, mode, depth + 1),
                    ) {
                        let mut elements = Vec::with_capacity(pos.len() + lab.len());
                        for elem in pos {
                            elements.push(crate::typing::overlay::RuntimeTupleElement { label: None, ty: elem });
                        }
                        for (label, elem) in lab {
                            elements.push(crate::typing::overlay::RuntimeTupleElement { label: Some(label), ty: elem });
                        }
                        return Some(
                            context
                                .overlay
                                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice())),
                        );
                    }
                    if mode.requires_ground() { None } else { Some(ty) }
                }
                telos_type_meta::type_node::TypeNode::CallableFromPacks {
                    positionals,
                    labeled,
                    return_type,
                } => {
                    let pos_ref = RuntimeTypeRef::Base { pool, node: *positionals };
                    let lab_ref = RuntimeTypeRef::Base { pool, node: *labeled };
                    let ret = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: *return_type }, env, context, registry, mode, depth + 1)?;
                    if let (Some(pos), Some(lab)) = (
                        instantiate_positional_pack(pos_ref, env, context, registry, mode, depth + 1),
                        instantiate_labeled_pack(lab_ref, env, context, registry, mode, depth + 1),
                    ) {
                        let mut parameters = Vec::with_capacity(pos.len() + lab.len());
                        for elem in pos {
                            parameters.push(crate::typing::overlay::RuntimeCallableParameter {
                                label: None,
                                ty: elem,
                                rest: false,
                                rest_mode: None,
                                rest_value: None,
                            });
                        }
                        for (label, elem) in lab {
                            parameters.push(crate::typing::overlay::RuntimeCallableParameter {
                                label: Some(label),
                                ty: elem,
                                rest: false,
                                rest_mode: None,
                                rest_value: None,
                            });
                        }
                        return Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Callable {
                            parameters: parameters.into_boxed_slice(),
                            return_type: ret,
                        }));
                    }
                    if mode.requires_ground() { None } else { Some(ty) }
                }
                telos_type_meta::type_node::TypeNode::TypeMemberProjection(proj) if matches!(&proj.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if name.as_ref() == "Element") =>
                {
                    let canonical = proj.arguments.is_empty()
                        && matches!(
                            loaded.bundle.kinds.get(entry.kind.0 as usize).map(|kind| &kind.node),
                            Some(telos_type_meta::kind::KindNode::Type)
                        )
                        && is_canonical_tuple_element(&proj.selector, proj.source_declaration.as_ref());
                    let reduced = canonical
                        .then(|| {
                            let subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: proj.subject }, env, context, registry, mode, depth + 1)?;
                            instantiate_tuple_observation(subject, None, context, registry)
                        })
                        .flatten();
                    match reduced {
                        Some(result) => Some(result),
                        None if mode.requires_ground() => None,
                        None => Some(ty),
                    }
                }
                telos_type_meta::type_node::TypeNode::TypeMemberProjection(proj)
                    if matches!(&proj.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Subscript)
                        || matches!(&proj.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if name.as_ref() == "At") =>
                {
                    let canonical = proj.arguments.len() == 1
                        && matches!(
                            loaded.bundle.kinds.get(entry.kind.0 as usize).map(|kind| &kind.node),
                            Some(telos_type_meta::kind::KindNode::Type)
                        )
                        && is_canonical_tuple_at(&proj.selector, proj.source_declaration.as_ref());
                    let reduced = canonical
                        .then(|| {
                            let key = tuple_projection_integer(pool, &proj.arguments[0], env, registry)?;
                            let subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: proj.subject }, env, context, registry, mode, depth + 1)?;
                            instantiate_tuple_observation(subject, Some(&key), context, registry)
                        })
                        .flatten();
                    match reduced {
                        Some(result) => Some(result),
                        None if mode.requires_ground() => None,
                        None => Some(ty),
                    }
                }
                telos_type_meta::type_node::TypeNode::TypeMemberProjection(proj)
                    if proj.arguments.is_empty()
                        && matches!(proj.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(ref s) if matches!(&**s, "Closed" | "Exact" | "Open" | "Requirements")) =>
                {
                    let subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: proj.subject }, env, context, registry, mode, depth + 1)?;
                    let telos_type_meta::type_node::TypeMemberSelectorRef::Named(selector) = &proj.selector else {
                        unreachable!("guarded named protocol projection")
                    };
                    match project_runtime_protocol_surface(subject, selector, context, registry) {
                        Some(projected) => Some(projected),
                        None if mode.requires_ground() => None,
                        None => Some(ty),
                    }
                }
                telos_type_meta::type_node::TypeNode::TypeMemberProjection(proj)
                    if proj.arguments.is_empty()
                        && matches!(proj.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(ref s) if &**s == "Surface") =>
                {
                    let subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: proj.subject }, env, context, registry, mode, depth + 1)?;
                    let already_surface = match subject {
                        RuntimeTypeRef::Overlay(inner_id) => matches!(
                            context.overlay.type_node(inner_id),
                            Some(crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(_) | crate::typing::overlay::RuntimeOverlayTypeNode::Surface(_))
                        ),
                        RuntimeTypeRef::Base { pool: sp, node: sn } => matches!(
                            registry.get_pool(sp).and_then(|p| p.bundle.types.get(sn.0 as usize)).map(|e| &e.form),
                            Some(telos_type_meta::type_node::TypeNode::Surface(_) | telos_type_meta::type_node::TypeNode::RecursiveSurface(_))
                        ),
                    };
                    Some(if already_surface {
                        subject
                    } else {
                        context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(subject))
                    })
                }
                telos_type_meta::type_node::TypeNode::Surface(row) | telos_type_meta::type_node::TypeNode::RecursiveSurface(row) => {
                    let is_recursive = matches!(&entry.form, telos_type_meta::type_node::TypeNode::RecursiveSurface(_));
                    let closed = match &row.tail {
                        telos_type_meta::type_node::SurfaceRowTailRef::Closed => true,
                        telos_type_meta::type_node::SurfaceRowTailRef::Open => false,
                        telos_type_meta::type_node::SurfaceRowTailRef::Parameter(_) | telos_type_meta::type_node::SurfaceRowTailRef::Projection(_) => {
                            return if mode.requires_ground() { None } else { Some(ty) };
                        }
                    };
                    let mut changed = false;
                    let mut entries = Vec::with_capacity(row.entries.len());
                    for s_entry in row.entries.iter() {
                        let mut arms = Vec::with_capacity(s_entry.arms.len());
                        for arm in s_entry.arms.iter() {
                            let orig = RuntimeTypeRef::Base { pool, node: arm.signature };
                            let sig = instantiate_type_ref(orig, env, context, registry, mode, depth + 1)?;
                            if sig != orig {
                                changed = true;
                            }
                            arms.push(crate::typing::overlay::RuntimeSurfaceRouteArm {
                                signature: sig,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        entries.push(crate::typing::overlay::RuntimeSurfaceEntry {
                            selector: s_entry.selector.clone(),
                            optional: s_entry.optional,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                    let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
                    for rest in row.rest_entries.iter() {
                        let mut arms = Vec::with_capacity(rest.arms.len());
                        for arm in rest.arms.iter() {
                            let orig = RuntimeTypeRef::Base { pool, node: arm.signature };
                            let sig = instantiate_type_ref(orig, env, context, registry, mode, depth + 1)?;
                            if sig != orig {
                                changed = true;
                            }
                            arms.push(crate::typing::overlay::RuntimeSurfaceRouteArm {
                                signature: sig,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        rest_entries.push(crate::typing::overlay::RuntimeSurfaceRestEntry {
                            domain: telos_common::selector::SurfaceRestDomain::try_decode(&rest.pattern).ok()?,
                            optional: rest.optional,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                    if !changed {
                        Some(ty)
                    } else {
                        Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Surface(
                            crate::typing::overlay::RuntimeSurfaceRow {
                                is_recursive,
                                entries: entries.into_boxed_slice(),
                                rest_entries: rest_entries.into_boxed_slice(),
                                closed,
                            },
                        )))
                    }
                }
                telos_type_meta::type_node::TypeNode::Existential { trait_application, associated } => {
                    // Closed existential aliases are already ground. Never return an
                    // open node if substitution would change one of its children.
                    for node in trait_application.arguments.iter().copied().chain(associated.iter().map(|binding| binding.ty)) {
                        let original = RuntimeTypeRef::Base { pool, node };
                        if instantiate_type_ref(original, env, context, registry, mode, depth + 1)? != original {
                            return None;
                        }
                    }
                    Some(ty)
                }
                telos_type_meta::type_node::TypeNode::SurfaceSelf(_) => Some(ty),
                telos_type_meta::type_node::TypeNode::ExactCase { variant, enum_type } => {
                    let variant = variant.clone();
                    let orig = RuntimeTypeRef::Base { pool, node: *enum_type };
                    let instantiated = instantiate_type_ref(orig, env, context, registry, mode, depth + 1)?;
                    if instantiated == orig {
                        Some(ty)
                    } else {
                        Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::ExactCase {
                            variant,
                            enum_type: instantiated,
                        }))
                    }
                }
                // A closed type lambda (an alias such as `type Attempted<T> =
                // Result<T, Error>`) is a ground type constructor: its body
                // binds only its own parameters, so no frame binding is needed.
                telos_type_meta::type_node::TypeNode::TypeLambda(lambda) if mode.requires_ground() => {
                    scoped_type_is_closed(pool, lambda.body, env, context, registry, depth + 1).then_some(ty)
                }
                _ if mode.requires_ground() => None,
                _ => Some(ty),
            }
        }
    }
}

fn check_base_children_unchanged(
    pool: crate::typing::handle::MetadataPoolId,
    children: impl IntoIterator<Item = telos_type_meta::type_node::TypeNodeId>,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<bool> {
    let mut all_unchanged = true;
    for node in children {
        let orig = RuntimeTypeRef::Base { pool, node };
        let instantiated = instantiate_type_ref(orig, env, context, registry, mode, depth + 1)?;
        if instantiated != orig {
            all_unchanged = false;
        }
    }
    Some(all_unchanged)
}

/// Reconstruct a Tuple lane from a checked complete-pack binding, including
/// its typed/unconstrained tail. Closed-only consumers retain their old API.
fn instantiate_tuple_lane(
    ty: RuntimeTypeRef,
    labeled: bool,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<(Vec<crate::typing::overlay::RuntimeTupleElement>, crate::typing::overlay::RuntimePackRemainder)> {
    use crate::typing::overlay::{RuntimeOverlayTypeNode as O, RuntimePackRemainder as R, RuntimeTupleElement as E};
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef as A, TypeMemberSelectorRef, TypeNode};
    if depth > 64 {
        return None;
    }
    match ty {
        RuntimeTypeRef::Base { pool, node } => {
            let form = registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form.clone();
            let base = |node| RuntimeTypeRef::Base { pool, node };
            let (fixed, tail) = match form {
                TypeNode::Parameter(param) => return instantiate_tuple_lane(env.get(&param)?, labeled, env, context, registry, mode, depth + 1),
                TypeNode::TypeMemberProjection(proj)
                    if proj.arguments.is_empty()
                        && matches!(&proj.selector, TypeMemberSelectorRef::Named(s)
                        if s.as_ref() == if labeled { "Labeled" } else { "Positionals" }) =>
                {
                    if let Some(source) = &proj.source_declaration {
                        let owner = &telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().complete_type_pack;
                        if source.owner != telos_semantic::metadata::stable_identity::to_stable_declaration(owner)
                            || source.selector.as_ref() != if labeled { "Labeled" } else { "Positionals" }
                        {
                            return None;
                        }
                    }
                    return instantiate_tuple_lane(base(proj.subject), labeled, env, context, registry, mode, depth + 1);
                }
                TypeNode::CompleteTypePack { positionals, labeled: lab } => {
                    return instantiate_tuple_lane(base(if labeled { lab } else { positionals }), labeled, env, context, registry, mode, depth + 1);
                }
                TypeNode::TypePackConcat(_) if labeled => return None,
                TypeNode::LabeledTypePackConcat(_) if !labeled => return None,
                TypeNode::TypePackConcat(segments) | TypeNode::LabeledTypePackConcat(segments) => {
                    let mut elements = Vec::new();
                    let mut tail = R::None;
                    for &segment in segments.iter() {
                        let (fixed, remainder) = instantiate_tuple_lane(base(segment), labeled, env, context, registry, mode, depth + 1)?;
                        // A lane has one required prefix. Only an empty contribution
                        // can follow a variable-length segment without losing order.
                        if tail != R::None {
                            if !fixed.is_empty() || remainder != R::None {
                                return None;
                            }
                            continue;
                        }
                        elements.extend(fixed);
                        tail = remainder;
                    }
                    return Some((elements, tail));
                }
                TypeNode::OpenTypePack { fixed, remainder } if !labeled => {
                    (fixed.iter().map(|&node| E { label: None, ty: base(node) }).collect::<Vec<_>>(), remainder)
                }
                TypeNode::OpenLabeledTypePack { fixed, remainder } if labeled => (
                    fixed
                        .iter()
                        .map(|el| E {
                            label: Some(el.label.clone()),
                            ty: base(el.element),
                        })
                        .collect(),
                    remainder,
                ),
                TypeNode::TypePack(fixed) if !labeled => (fixed.iter().map(|&node| E { label: None, ty: base(node) }).collect(), A::None),
                TypeNode::LabeledTypePack(fixed) if labeled => (
                    fixed
                        .iter()
                        .map(|el| E {
                            label: Some(el.label.clone()),
                            ty: base(el.element),
                        })
                        .collect(),
                    A::None,
                ),
                _ => return None,
            };
            let elements = fixed
                .into_iter()
                .map(|el| {
                    Some(E {
                        label: el.label,
                        ty: instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?,
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            let tail = match tail {
                A::None => R::None,
                A::Unconstrained => R::Unconstrained,
                A::Typed(node) => R::Typed(instantiate_type_ref(base(node), env, context, registry, mode, depth + 1)?),
            };
            Some((elements, tail))
        }
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)?.clone() {
            O::CompleteTypePack { positionals, labeled: lab } => {
                instantiate_tuple_lane(if labeled { lab } else { positionals }, labeled, env, context, registry, mode, depth + 1)
            }
            O::TypePack(fixed) if !labeled => Some((
                fixed
                    .iter()
                    .map(|&ty| {
                        Some(E {
                            label: None,
                            ty: instantiate_type_ref(ty, env, context, registry, mode, depth + 1)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?,
                R::None,
            )),
            O::LabeledTypePack(fixed) if labeled => Some((
                fixed
                    .iter()
                    .map(|el| {
                        Some(E {
                            label: Some(el.label.clone()),
                            ty: instantiate_type_ref(el.element, env, context, registry, mode, depth + 1)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?,
                R::None,
            )),
            _ => None,
        },
    }
}

fn instantiate_positional_pack(
    ty: RuntimeTypeRef,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<Vec<RuntimeTypeRef>> {
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef, StructuralMemberPresenceRef, TypeMemberSelectorRef, TypeNode};

    if depth > 64 {
        return None;
    }
    match ty {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let form = loaded.bundle.types.get(node.0 as usize)?.form.clone();
            match form {
                TypeNode::Parameter(param) => {
                    let bound = env.get(&param)?;
                    instantiate_positional_pack(bound, env, context, registry, mode, depth + 1)
                }
                TypeNode::AssociatedProjection {
                    subject,
                    trait_application,
                    requirement,
                } => {
                    let instantiated_subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: subject }, env, context, registry, mode, depth + 1)?;
                    match call_key_projection(context, instantiated_subject, &requirement) {
                        CallKeyProjection::Reduced(reduced) => instantiate_positional_pack(reduced, env, context, registry, mode, depth + 1),
                        CallKeyProjection::Unrepresentable => None,
                        CallKeyProjection::NotCallKey => {
                            let trait_args = trait_application
                                .arguments
                                .iter()
                                .map(|&arg| instantiate_type_ref(RuntimeTypeRef::Base { pool, node: arg }, env, context, registry, mode, depth + 1))
                                .collect::<Option<Vec<_>>>()?;
                            let reduced = crate::typing::runtime_conformance::reduce_associated_projection_runtime(
                                instantiated_subject,
                                &trait_application.declaration,
                                &trait_args,
                                &requirement,
                                context,
                                registry,
                            )?;
                            instantiate_positional_pack(reduced, env, context, registry, mode, depth + 1)
                        }
                    }
                }
                TypeNode::TypeMemberProjection(proj)
                    if proj.arguments.is_empty() && matches!(proj.selector, TypeMemberSelectorRef::Named(ref s) if &**s == "Positionals") =>
                {
                    instantiate_positional_pack(RuntimeTypeRef::Base { pool, node: proj.subject }, env, context, registry, mode, depth + 1)
                }
                TypeNode::TypePack(elements) => {
                    let mut out = Vec::with_capacity(elements.len());
                    for el in elements.iter() {
                        out.push(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node: *el },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(out)
                }
                TypeNode::TypePackConcat(segments) => {
                    let mut out = Vec::new();
                    for seg in segments.iter() {
                        out.extend(instantiate_positional_pack(
                            RuntimeTypeRef::Base { pool, node: *seg },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(out)
                }
                TypeNode::CompleteTypePack { positionals, .. } | TypeNode::TupleFromPacks { positionals, .. } | TypeNode::PackFromPacks { positionals, .. } => {
                    instantiate_positional_pack(RuntimeTypeRef::Base { pool, node: positionals }, env, context, registry, mode, depth + 1)
                }
                TypeNode::Unit => Some(Vec::new()),
                TypeNode::Tuple(elements) => {
                    if elements.iter().any(|el| el.presence != StructuralMemberPresenceRef::Required) {
                        return None;
                    }
                    let mut out = Vec::new();
                    for el in elements.iter().filter(|el| el.label.is_none()) {
                        out.push(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node: el.ty },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(out)
                }
                TypeNode::Pack(pack) => {
                    // Project only the positional lane. An open labeled tail is
                    // orthogonal and must not make a closed positional lane
                    // unrepresentable.
                    if pack.positional_remainder != AnonymousTupleRemainderRef::None
                        || pack.elements.iter().any(|el| el.presence != StructuralMemberPresenceRef::Required)
                    {
                        return None;
                    }
                    let mut out = Vec::new();
                    for el in pack.elements.iter().filter(|el| el.label.is_none()) {
                        out.push(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node: el.ty },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(out)
                }
                _ => None,
            }
        }
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)?.clone() {
            crate::typing::overlay::RuntimeOverlayTypeNode::Special(name) if &*name == "Unit" => Some(Vec::new()),
            crate::typing::overlay::RuntimeOverlayTypeNode::TypePack(elements) => elements
                .iter()
                .map(|element| instantiate_type_ref(*element, env, context, registry, mode, depth + 1))
                .collect(),
            crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { positionals, .. } => {
                instantiate_positional_pack(positionals, env, context, registry, mode, depth + 1)
            }
            crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements) | crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements) => {
                let mut out = Vec::new();
                for el in elements.iter().filter(|el| el.label.is_none()) {
                    out.push(instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?);
                }
                Some(out)
            }
            crate::typing::overlay::RuntimeOverlayTypeNode::OpenPack {
                elements,
                positional_remainder: crate::typing::overlay::RuntimePackRemainder::None,
                ..
            } => {
                let mut out = Vec::new();
                for el in elements.iter().filter(|el| el.label.is_none()) {
                    out.push(instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?);
                }
                Some(out)
            }
            _ => None,
        },
    }
}

fn instantiate_labeled_pack(
    ty: RuntimeTypeRef,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<Vec<(Box<str>, RuntimeTypeRef)>> {
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef, StructuralMemberPresenceRef, TypeMemberSelectorRef, TypeNode};

    if depth > 64 {
        return None;
    }
    match ty {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let form = loaded.bundle.types.get(node.0 as usize)?.form.clone();
            match form {
                TypeNode::Parameter(param) => {
                    let bound = env.get(&param)?;
                    instantiate_labeled_pack(bound, env, context, registry, mode, depth + 1)
                }
                TypeNode::AssociatedProjection {
                    subject,
                    trait_application,
                    requirement,
                } => {
                    let instantiated_subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: subject }, env, context, registry, mode, depth + 1)?;
                    match call_key_projection(context, instantiated_subject, &requirement) {
                        CallKeyProjection::Reduced(reduced) => instantiate_labeled_pack(reduced, env, context, registry, mode, depth + 1),
                        CallKeyProjection::Unrepresentable => None,
                        CallKeyProjection::NotCallKey => {
                            let trait_args = trait_application
                                .arguments
                                .iter()
                                .map(|&arg| instantiate_type_ref(RuntimeTypeRef::Base { pool, node: arg }, env, context, registry, mode, depth + 1))
                                .collect::<Option<Vec<_>>>()?;
                            let reduced = crate::typing::runtime_conformance::reduce_associated_projection_runtime(
                                instantiated_subject,
                                &trait_application.declaration,
                                &trait_args,
                                &requirement,
                                context,
                                registry,
                            )?;
                            instantiate_labeled_pack(reduced, env, context, registry, mode, depth + 1)
                        }
                    }
                }
                TypeNode::TypeMemberProjection(proj)
                    if proj.arguments.is_empty() && matches!(proj.selector, TypeMemberSelectorRef::Named(ref s) if &**s == "Labeled") =>
                {
                    instantiate_labeled_pack(RuntimeTypeRef::Base { pool, node: proj.subject }, env, context, registry, mode, depth + 1)
                }
                TypeNode::LabeledTypePack(elements) => {
                    let mut out = Vec::with_capacity(elements.len());
                    for el in elements.iter() {
                        let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: el.element }, env, context, registry, mode, depth + 1)?;
                        out.push((el.label.clone(), new_ty));
                    }
                    Some(out)
                }
                TypeNode::LabeledTypePackConcat(segments) => {
                    let mut out = Vec::new();
                    for seg in segments.iter() {
                        out.extend(instantiate_labeled_pack(
                            RuntimeTypeRef::Base { pool, node: *seg },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(out)
                }
                TypeNode::CompleteTypePack { labeled, .. } | TypeNode::TupleFromPacks { labeled, .. } | TypeNode::PackFromPacks { labeled, .. } => {
                    instantiate_labeled_pack(RuntimeTypeRef::Base { pool, node: labeled }, env, context, registry, mode, depth + 1)
                }
                TypeNode::Unit => Some(Vec::new()),
                TypeNode::Tuple(elements) => {
                    if elements.iter().any(|el| el.presence != StructuralMemberPresenceRef::Required) {
                        return None;
                    }
                    let mut out = Vec::new();
                    for el in elements.iter() {
                        if let Some(label) = &el.label {
                            out.push((
                                label.clone(),
                                instantiate_type_ref(RuntimeTypeRef::Base { pool, node: el.ty }, env, context, registry, mode, depth + 1)?,
                            ));
                        }
                    }
                    Some(out)
                }
                TypeNode::Pack(pack) => {
                    // Project only the labeled lane. An open positional tail is
                    // orthogonal and must not make a closed labeled lane
                    // unrepresentable.
                    if pack.labeled_remainder != AnonymousTupleRemainderRef::None
                        || pack.elements.iter().any(|el| el.presence != StructuralMemberPresenceRef::Required)
                    {
                        return None;
                    }
                    let mut out = Vec::new();
                    for el in pack.elements.iter() {
                        if let Some(label) = &el.label {
                            out.push((
                                label.clone(),
                                instantiate_type_ref(RuntimeTypeRef::Base { pool, node: el.ty }, env, context, registry, mode, depth + 1)?,
                            ));
                        }
                    }
                    Some(out)
                }
                _ => None,
            }
        }
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)?.clone() {
            crate::typing::overlay::RuntimeOverlayTypeNode::Special(name) if &*name == "Unit" => Some(Vec::new()),
            crate::typing::overlay::RuntimeOverlayTypeNode::LabeledTypePack(elements) => elements
                .iter()
                .map(|element| {
                    Some((
                        element.label.clone(),
                        instantiate_type_ref(element.element, env, context, registry, mode, depth + 1)?,
                    ))
                })
                .collect(),
            crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { labeled, .. } => {
                instantiate_labeled_pack(labeled, env, context, registry, mode, depth + 1)
            }
            crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements) | crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements) => {
                let mut out = Vec::new();
                for el in elements.iter() {
                    if let Some(label) = &el.label {
                        out.push((label.clone(), instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?));
                    }
                }
                Some(out)
            }
            crate::typing::overlay::RuntimeOverlayTypeNode::OpenPack {
                elements,
                labeled_remainder: crate::typing::overlay::RuntimePackRemainder::None,
                ..
            } => {
                let mut out = Vec::new();
                for el in elements.iter() {
                    if let Some(label) = &el.label {
                        out.push((label.clone(), instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?));
                    }
                }
                Some(out)
            }
            _ => None,
        },
    }
}

fn static_value_parameter_ref(
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::static_value::StaticValueNodeId,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<telos_type_meta::generic::StableTypeParameterRef> {
    use telos_type_meta::static_value::StaticValueNode;
    use telos_type_meta::type_node::TypeNode;

    let loaded = registry.get_pool(pool)?;
    let value = &loaded.bundle.static_values.get(node.0 as usize)?.node;
    let ty = match value {
        StaticValueNode::StaticTerm(ty) | StaticValueNode::Type(ty) => *ty,
        _ => return None,
    };
    match &loaded.bundle.types.get(ty.0 as usize)?.form {
        TypeNode::Parameter(parameter) => Some(parameter.clone()),
        _ => None,
    }
}

// Static arguments retain their original metadata value identity. A direct
// static-value parameter is the sole deferred form; all other embedded types
// must already be ground without applying frame bindings.
fn require_ground_static_value(
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::static_value::StaticValueNodeId,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    depth: usize,
) -> Option<()> {
    use telos_type_meta::static_value::StaticValueNode;

    if depth > 64 {
        return None;
    }
    let value = &registry.get_pool(pool)?.bundle.static_values.get(node.0 as usize)?.node;
    let mut children = Vec::new();
    let mut types = Vec::new();
    match value {
        StaticValueNode::Type(ty) | StaticValueNode::StaticTerm(ty) => types.push(*ty),
        StaticValueNode::Tuple(elements) => children.extend(elements.iter().copied()),
        StaticValueNode::LabeledTuple { positionals, labeled } => {
            children.extend(positionals.iter().copied());
            children.extend(labeled.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Sequence { result_type, elements, .. } => {
            types.push(*result_type);
            children.extend(elements.iter().copied());
        }
        StaticValueNode::Record(fields) => children.extend(fields.iter().map(|(_, child)| *child)),
        StaticValueNode::Pack { positionals, labeled } => {
            children.extend(positionals.iter().copied());
            children.extend(labeled.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Data { result_type, components, .. } => {
            types.push(*result_type);
            children.extend(components.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Variant { result_type, fields, .. } => {
            types.push(*result_type);
            children.extend(fields.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Unit
        | StaticValueNode::Bool(_)
        | StaticValueNode::Char(_)
        | StaticValueNode::Int(_)
        | StaticValueNode::FloatBits(_)
        | StaticValueNode::Range(_)
        | StaticValueNode::String(_)
        | StaticValueNode::Symbol(_)
        | StaticValueNode::SelectorPattern(_) => {}
    }
    let empty = RuntimeTypeEnvironment::new(Vec::new());
    for node in types {
        instantiate_type_ref(
            RuntimeTypeRef::Base { pool, node },
            &empty,
            context,
            registry,
            RecipeInstantiationMode::Ground,
            depth + 1,
        )?;
    }
    for child in children {
        require_ground_static_value(pool, child, context, registry, depth + 1)?;
    }
    Some(())
}

fn instantiate_record_row(
    row: &crate::typing::overlay::RuntimeRecordRow,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<crate::typing::overlay::RuntimeRecordRow> {
    if row.tail.is_some() || depth > 64 {
        return None;
    }
    let mut fields = Vec::with_capacity(row.fields.len());
    for field in row.fields.iter() {
        fields.push(crate::typing::overlay::RuntimeRecordField {
            key: field.key.clone(),
            ty: instantiate_type_ref(field.ty, env, context, registry, mode, depth + 1)?,
        });
    }
    Some(crate::typing::overlay::RuntimeRecordRow {
        fields: fields.into_boxed_slice(),
        tail: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::ObjRef;
    use crate::typing::context::TypingContextData;
    use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
    use crate::typing::loader::LoadedSemanticMetadata;
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeRecordRow, RuntimeStaticArgument, RuntimeTupleElement};
    use crate::typing::registry::RuntimeTypingRegistry;
    use std::sync::Arc;
    use telos_type_meta::StableTypeParameterRef;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::generic::StableTypeParameterOwnerRef;
    use telos_type_meta::header::{
        ArtifactIdentityScheme, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity, SEMANTIC_MODEL_VERSION,
        TYPE_METADATA_SCHEMA_VERSION,
    };
    use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};
    use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId};
    use telos_type_meta::type_node::{
        AnonymousTupleRemainderRef, PackTypeRef, RecordFieldRef, StaticArgumentRef, StructuralMemberPresenceRef, TypeNode, TypeNodeEntry, TypeNodeId,
    };

    #[test]
    fn tuple_concat_recipe_preserves_open_lanes() {
        use crate::typing::overlay::RuntimePackRemainder as R;
        use telos_type_meta::type_node::LabeledTypePackElementRef;
        let (mut bundle, parameter, _) = row_test_bundle();
        let mut kinds = bundle.kinds.to_vec();
        for node in [KindNode::TypePack, KindNode::LabeledTypePack] {
            kinds.push(KindNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
        }
        bundle.kinds = kinds.into_boxed_slice();
        let mut types = bundle.types.to_vec();
        let mut add = |kind, form| {
            let id = TypeNodeId(types.len() as u32);
            types.push(TypeNodeEntry {
                kind: KindNodeId(kind),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        };
        let prefix = add(1, TypeNode::TypePack(Box::new([TypeNodeId(2)])));
        let tail = add(
            1,
            TypeNode::OpenTypePack {
                fixed: Box::new([TypeNodeId(1)]),
                remainder: AnonymousTupleRemainderRef::Typed(TypeNodeId(2)),
            },
        );
        let label = add(
            2,
            TypeNode::LabeledTypePack(Box::new([LabeledTypePackElementRef {
                label: "item".into(),
                element: TypeNodeId(2),
            }])),
        );
        let extra = add(
            2,
            TypeNode::OpenLabeledTypePack {
                fixed: Box::new([]),
                remainder: AnonymousTupleRemainderRef::Unconstrained,
            },
        );
        let pos = add(1, TypeNode::TypePackConcat(Box::new([prefix, tail])));
        let bad = add(1, TypeNode::TypePackConcat(Box::new([tail, prefix])));
        let lab = add(2, TypeNode::LabeledTypePackConcat(Box::new([label, extra])));
        let duplicate = add(2, TypeNode::LabeledTypePackConcat(Box::new([label, label])));
        let tuple = add(
            0,
            TypeNode::TupleFromPacks {
                positionals: pos,
                labeled: lab,
            },
        );
        let suffix = add(
            0,
            TypeNode::TupleFromPacks {
                positionals: bad,
                labeled: lab,
            },
        );
        let repeated = add(
            0,
            TypeNode::TupleFromPacks {
                positionals: prefix,
                labeled: duplicate,
            },
        );
        bundle.types = types.into_boxed_slice();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let base = |node| RuntimeTypeRef::Base { pool: MetadataPoolId(0), node };
        let int = base(TypeNodeId(0));
        let env = RuntimeTypeEnvironment::new(vec![(parameter, int)]);
        let mut ground = |node| instantiate_reified_type_recipe(RuntimeTypeRecipe::Template(base(node)), &env, &mut context, &registry);
        assert_eq!(ground(suffix), None);
        assert_eq!(ground(repeated), None);
        let RuntimeTypeRef::Overlay(id) = ground(tuple).expect("representable open lanes") else {
            panic!("unsubstituted tuple")
        };
        let Some(RuntimeOverlayTypeNode::OpenTuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }) = context.overlay.type_node(id)
        else {
            panic!("lost open lane")
        };
        assert_eq!(
            elements.iter().map(|e| (e.label.as_deref(), e.ty)).collect::<Vec<_>>(),
            [(None, int), (None, base(TypeNodeId(1))), (Some("item"), int)]
        );
        assert_eq!(*positional_remainder, R::Typed(int));
        assert_eq!(*labeled_remainder, R::Unconstrained);
    }

    #[test]
    fn fixed_complete_pack_recipe_substitutes_both_lanes() {
        use telos_type_meta::type_node::LabeledTypePackElementRef;
        let (mut bundle, parameter, _) = row_test_bundle();
        let mut kinds = bundle.kinds.to_vec();
        for node in [KindNode::TypePack, KindNode::LabeledTypePack, KindNode::CompleteTypePack] {
            kinds.push(KindNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
        }
        bundle.kinds = kinds.into_boxed_slice();
        let mut types = bundle.types.to_vec();
        let mut add = |kind, form| {
            let id = TypeNodeId(types.len() as u32);
            types.push(TypeNodeEntry {
                kind: KindNodeId(kind),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        };
        let pos = add(1, TypeNode::TypePack(Box::new([TypeNodeId(2), TypeNodeId(1)])));
        let lab = add(
            2,
            TypeNode::LabeledTypePack(Box::new([LabeledTypePackElementRef {
                label: "item".into(),
                element: TypeNodeId(2),
            }])),
        );
        let complete = add(
            3,
            TypeNode::CompleteTypePack {
                positionals: pos,
                labeled: lab,
            },
        );
        bundle.types = types.into_boxed_slice();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let base = |node| RuntimeTypeRef::Base { pool: MetadataPoolId(0), node };
        let int = base(TypeNodeId(0));
        let string = base(TypeNodeId(1));
        let env = RuntimeTypeEnvironment::new(vec![(parameter, int)]);
        let empty = RuntimeTypeEnvironment::new(vec![]);
        let recipe = RuntimeTypeRecipe::Template(base(complete));
        let bound = instantiate_type_recipe(recipe, &env, &mut context, &registry).unwrap();
        let RuntimeTypeRef::Overlay(id) = bound else {
            panic!("complete pack retained its unbound template")
        };
        let Some(RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled }) = context.overlay.type_node(id) else {
            panic!("expected complete type pack");
        };
        let (RuntimeTypeRef::Overlay(pos_id), RuntimeTypeRef::Overlay(lab_id)) = (*positionals, *labeled) else {
            panic!("both lanes must be instantiated");
        };
        assert!(matches!(context.overlay.type_node(pos_id), Some(RuntimeOverlayTypeNode::TypePack(elements))
            if elements.as_ref() == [int, string]));
        assert!(
            matches!(context.overlay.type_node(lab_id), Some(RuntimeOverlayTypeNode::LabeledTypePack(elements))
            if elements.len() == 1 && elements[0].label.as_ref() == "item" && elements[0].element == int)
        );
        assert_eq!(
            instantiate_reified_type_recipe(RuntimeTypeRecipe::Closed(bound), &empty, &mut context, &registry),
            Some(bound)
        );
        assert!(instantiate_reified_type_recipe(recipe, &empty, &mut context, &registry).is_none());
    }

    #[test]
    fn tuple_at_recipe_uses_exact_source_and_static_bindings() {
        use telos_type_meta::identity::StableTypeMemberRef;
        use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry};
        use telos_type_meta::type_node::{TupleElementRef, TypeMemberArgumentRef, TypeMemberProjectionRef, TypeMemberSelectorRef};

        let (mut bundle, receiver_parameter, key_parameter) = row_test_bundle();
        let mut types = bundle.types.to_vec();
        let mut add = |form| {
            let id = TypeNodeId(types.len() as u32);
            types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        };
        let any = add(TypeNode::Any);
        let unit = add(TypeNode::Unit);
        let tuple = add(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: any,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: None,
                ty: unit,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let key = add(TypeNode::Parameter(key_parameter.clone()));
        let owner = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Tuple,
        ));
        let projection = |source_owner, argument| {
            TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
                subject: TypeNodeId(2),
                selector: TypeMemberSelectorRef::Subscript,
                arguments: Box::new([argument]),
                source_declaration: Some(StableTypeMemberRef {
                    owner: source_owner,
                    selector: "[]".into(),
                }),
            })
        };
        let generic = add(projection(owner.clone(), TypeMemberArgumentRef::Type(key)));
        let named = add(TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
            subject: TypeNodeId(2),
            selector: TypeMemberSelectorRef::Named("At".into()),
            arguments: Box::new([TypeMemberArgumentRef::ConstInt((-1i64).into())]),
            source_declaration: Some(StableTypeMemberRef {
                owner: owner.clone(),
                selector: "At".into(),
            }),
        }));
        let element = add(TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
            subject: TypeNodeId(2),
            selector: TypeMemberSelectorRef::Named("Element".into()),
            arguments: Box::new([]),
            source_declaration: Some(StableTypeMemberRef {
                owner: owner.clone(),
                selector: "Element".into(),
            }),
        }));
        let wrong_selector = add(TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
            subject: TypeNodeId(2),
            selector: TypeMemberSelectorRef::Subscript,
            arguments: Box::new([TypeMemberArgumentRef::ConstInt(0i64.into())]),
            source_declaration: Some(StableTypeMemberRef {
                owner: owner.clone(),
                selector: "At".into(),
            }),
        }));
        let absent = add(projection(owner.clone(), TypeMemberArgumentRef::ConstInt(99i64.into())));
        let option = add(TypeNode::Nominal {
            declaration: telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
                telos_native_meta::UniverseKey::Option,
            )),
        });
        let option_result = add(TypeNode::Applied {
            origin: option,
            arguments: Box::new([StaticArgumentRef::Term(generic)]),
        });
        let mut forged_owner = owner.clone();
        forged_owner.path = Box::new(["Other".into()]);
        let forged = add(projection(forged_owner, TypeMemberArgumentRef::ConstInt(0i64.into())));
        bundle.types = types.into_boxed_slice();
        bundle.static_values = Box::new([StaticValueNodeEntry {
            node: StaticValueNode::Int((-1i64).into()),
            structural_fingerprint: Fingerprint128::ZERO,
        }]);
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let base = |node| RuntimeTypeRef::Base { pool: MetadataPoolId(0), node };
        let env = RuntimeTypeEnvironment::new_with_values(
            vec![(receiver_parameter, base(tuple))],
            vec![(
                key_parameter,
                RuntimeStaticValueRef {
                    pool: MetadataPoolId(0),
                    node: StaticValueNodeId(0),
                },
            )],
        )
        .unwrap();

        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(generic)), &env, &mut context, &registry),
            Some(base(unit))
        );
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(named)), &env, &mut context, &registry),
            Some(base(unit))
        );
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(element)), &env, &mut context, &registry),
            Some(base(any))
        );
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(wrong_selector)), &env, &mut context, &registry),
            None
        );
        let wrapped = instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(option_result)), &env, &mut context, &registry).unwrap();
        assert!(matches!(wrapped, RuntimeTypeRef::Overlay(id) if matches!(
            context.overlay.type_node(id),
            Some(RuntimeOverlayTypeNode::Applied { origin, arguments })
                if *origin == base(option) && **arguments == [RuntimeStaticArgument::Term(base(unit))]
        )));
        let missing = instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(absent)), &env, &mut context, &registry).unwrap();
        assert!(
            matches!(missing, RuntimeTypeRef::Overlay(id) if matches!(context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::Special(name)) if &**name == "Never"))
        );
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(forged)), &env, &mut context, &registry),
            None
        );
        let unbound = RuntimeTypeEnvironment::new(Vec::new());
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(generic)), &unbound, &mut context, &registry),
            None
        );
    }

    #[test]
    fn scoped_tuple_at_uses_lambda_receiver_and_static_key() {
        use telos_type_meta::identity::StableTypeMemberRef;
        use telos_type_meta::scoped_type::{
            ScopedTypeMemberArgumentRef, ScopedTypeMemberProjectionRef, ScopedTypeNode, ScopedTypeNodeEntry, ScopedTypeNodeId, TypeLambdaRef,
        };
        use telos_type_meta::type_node::{TupleElementRef, TypeMemberSelectorRef};

        let (mut bundle, _, key_parameter) = row_test_bundle();
        let mut types = bundle.types.to_vec();
        let mut add_type = |form| {
            let id = TypeNodeId(types.len() as u32);
            types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        };
        let any = add_type(TypeNode::Any);
        let unit = add_type(TypeNode::Unit);
        let tuple = add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: any,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: None,
                ty: unit,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let negative = add_type(TypeNode::ConstInt((-1i64).into()));
        let free_key = add_type(TypeNode::Parameter(key_parameter.clone()));
        let lambda = add_type(TypeNode::TypeLambda(TypeLambdaRef {
            parameter_kinds: Box::new([KindNodeId(0)]),
            parameter_modes: None,
            body: ScopedTypeNodeId(4),
        }));
        let application = add_type(TypeNode::Applied {
            origin: lambda,
            arguments: Box::new([StaticArgumentRef::Term(tuple)]),
        });
        let free_key_lambda = add_type(TypeNode::TypeLambda(TypeLambdaRef {
            parameter_kinds: Box::new([KindNodeId(0)]),
            parameter_modes: None,
            body: ScopedTypeNodeId(6),
        }));
        let free_key_application = add_type(TypeNode::Applied {
            origin: free_key_lambda,
            arguments: Box::new([StaticArgumentRef::Term(tuple)]),
        });
        let element_lambda = add_type(TypeNode::TypeLambda(TypeLambdaRef {
            parameter_kinds: Box::new([KindNodeId(0)]),
            parameter_modes: None,
            body: ScopedTypeNodeId(7),
        }));
        let element_application = add_type(TypeNode::Applied {
            origin: element_lambda,
            arguments: Box::new([StaticArgumentRef::Term(tuple)]),
        });
        bundle.types = types.into_boxed_slice();
        bundle.static_values = Box::new([telos_type_meta::static_value::StaticValueNodeEntry {
            node: telos_type_meta::static_value::StaticValueNode::Int((-1i64).into()),
            structural_fingerprint: Fingerprint128::ZERO,
        }]);
        let owner = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Tuple,
        ));
        let entry = |form| ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        let projection = |source_owner| {
            ScopedTypeNode::TypeMemberProjection(ScopedTypeMemberProjectionRef {
                subject: ScopedTypeNodeId(0),
                selector: TypeMemberSelectorRef::Subscript,
                arguments: Box::new([ScopedTypeMemberArgumentRef::Type(ScopedTypeNodeId(1))]),
                source_declaration: Some(StableTypeMemberRef {
                    owner: source_owner,
                    selector: "[]".into(),
                }),
            })
        };
        let mut forged = owner.clone();
        forged.path = Box::new(["Other".into()]);
        let literal_projection = ScopedTypeNode::TypeMemberProjection(ScopedTypeMemberProjectionRef {
            subject: ScopedTypeNodeId(0),
            selector: TypeMemberSelectorRef::Subscript,
            arguments: Box::new([ScopedTypeMemberArgumentRef::ConstInt((-1i64).into())]),
            source_declaration: Some(StableTypeMemberRef {
                owner: owner.clone(),
                selector: "[]".into(),
            }),
        });
        let free_key_projection = ScopedTypeNode::TypeMemberProjection(ScopedTypeMemberProjectionRef {
            subject: ScopedTypeNodeId(0),
            selector: TypeMemberSelectorRef::Subscript,
            arguments: Box::new([ScopedTypeMemberArgumentRef::Type(ScopedTypeNodeId(5))]),
            source_declaration: Some(StableTypeMemberRef {
                owner: owner.clone(),
                selector: "[]".into(),
            }),
        });
        let element_projection = |source_owner| {
            ScopedTypeNode::TypeMemberProjection(ScopedTypeMemberProjectionRef {
                subject: ScopedTypeNodeId(0),
                selector: TypeMemberSelectorRef::Named("Element".into()),
                arguments: Box::new([]),
                source_declaration: Some(StableTypeMemberRef {
                    owner: source_owner,
                    selector: "Element".into(),
                }),
            })
        };
        bundle.scoped_types = Box::new([
            entry(ScopedTypeNode::Bound { depth: 0, index: 0 }),
            entry(ScopedTypeNode::Bound { depth: 0, index: 1 }),
            entry(projection(owner.clone())),
            entry(projection(forged.clone())),
            entry(literal_projection),
            entry(ScopedTypeNode::Free(free_key)),
            entry(free_key_projection),
            entry(element_projection(owner)),
            entry(element_projection(forged)),
        ]);
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let base = |node| RuntimeTypeRef::Base { pool: MetadataPoolId(0), node };
        let env = RuntimeTypeEnvironment::new(Vec::new());
        let args = [base(tuple), base(negative)];
        let instantiate = |node, context: &mut TypingContextData, args: &[RuntimeTypeRef]| {
            instantiate_scoped_type(
                MetadataPoolId(0),
                ScopedTypeNodeId(node),
                args,
                &env,
                context,
                &registry,
                RecipeInstantiationMode::Ground,
                0,
            )
        };
        assert_eq!(instantiate(2, &mut context, &args), Some(base(unit)));
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(application)), &env, &mut context, &registry),
            Some(base(unit))
        );
        let value_env = RuntimeTypeEnvironment::new_with_values(
            Vec::new(),
            vec![(
                key_parameter,
                RuntimeStaticValueRef {
                    pool: MetadataPoolId(0),
                    node: StaticValueNodeId(0),
                },
            )],
        )
        .unwrap();
        assert_eq!(
            instantiate_scoped_type(
                MetadataPoolId(0),
                ScopedTypeNodeId(6),
                &args[..1],
                &value_env,
                &mut context,
                &registry,
                RecipeInstantiationMode::Ground,
                0
            ),
            Some(base(unit))
        );
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(free_key_application)), &value_env, &mut context, &registry),
            None
        );
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(free_key_application)), &env, &mut context, &registry),
            None
        );
        assert_eq!(instantiate(7, &mut context, &args[..1]), Some(base(any)));
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(base(element_application)), &env, &mut context, &registry),
            Some(base(any))
        );
        assert_eq!(instantiate(8, &mut context, &args[..1]), None);
        assert_eq!(instantiate(3, &mut context, &args), None);
        assert_eq!(instantiate(2, &mut context, &args[..1]), None);
    }

    fn row_test_bundle() -> (SemanticMetadataBundle, StableTypeParameterRef, StableTypeParameterRef) {
        let module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "core".into(),
                version: "1.0.0".into(),
            },
            path: Box::new(["runtime-row-test".into()]),
        };
        let owner = StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["MyRecord".into()]),
        };
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner.clone()),
            index: 0,
        };
        let open_tail = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner.clone()),
            index: 1,
        };
        let type_entry = |form| TypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        let types = vec![
            type_entry(TypeNode::Nominal {
                declaration: StableDeclarationRef {
                    module: module.clone(),
                    path: Box::new(["Int".into()]),
                },
            }),
            type_entry(TypeNode::Nominal {
                declaration: StableDeclarationRef {
                    module: module.clone(),
                    path: Box::new(["String".into()]),
                },
            }),
            type_entry(TypeNode::Parameter(parameter.clone())),
            type_entry(TypeNode::Nominal { declaration: owner }),
            type_entry(TypeNode::Applied {
                origin: TypeNodeId(3),
                arguments: vec![StaticArgumentRef::RecordRow(telos_type_meta::type_node::RecordRowRef {
                    fields: vec![RecordFieldRef {
                        key: telos_type_meta::field_key::FieldKeyRef::Symbol("payload".into()),
                        ty: TypeNodeId(2),
                        presence: StructuralMemberPresenceRef::Required,
                    }]
                    .into_boxed_slice(),
                    tail: None,
                    remainder: None,
                })]
                .into_boxed_slice(),
            }),
            type_entry(TypeNode::Applied {
                origin: TypeNodeId(3),
                arguments: vec![StaticArgumentRef::RecordRow(telos_type_meta::type_node::RecordRowRef {
                    fields: vec![RecordFieldRef {
                        key: telos_type_meta::field_key::FieldKeyRef::Symbol("payload".into()),
                        ty: TypeNodeId(2),
                        presence: StructuralMemberPresenceRef::Required,
                    }]
                    .into_boxed_slice(),
                    tail: Some(open_tail.clone()),
                    remainder: None,
                })]
                .into_boxed_slice(),
            }),
            type_entry(TypeNode::Applied {
                origin: TypeNodeId(3),
                arguments: vec![StaticArgumentRef::Term(TypeNodeId(0))].into_boxed_slice(),
            }),
        ];
        let bundle = SemanticMetadataBundle {
            header: telos_type_meta::header::SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version: SEMANTIC_MODEL_VERSION,
                producer: ProducerIdentity("typing-test".into()),
                producer_version: "1".into(),
                native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
                profile: MetadataProfile::RuntimePublic,
                features: MetadataFeatures::default(),
                identity_scheme: ArtifactIdentityScheme::V1Standard,
                source_fingerprint: Fingerprint128::ZERO,
                interface_fingerprint: Fingerprint128::ZERO,
            },
            kinds: vec![KindNodeEntry {
                node: KindNode::Type,
                structural_fingerprint: Fingerprint128::ZERO,
            }]
            .into_boxed_slice(),
            types: types.into_boxed_slice(),
            scoped_types: Box::new([]),
            parameters: Box::new([]),
            generic_signatures: Box::new([]),
            declarations: Box::new([]),
            static_domains: Box::new([]),
            aliases: Box::new([]),
            callables: Box::new([]),
            fields: Box::new([]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            extensions: Box::new([]),
        };
        (bundle, parameter, open_tail)
    }

    fn row_test_registry(bundle: SemanticMetadataBundle) -> RuntimeTypingRegistry {
        let mut registry = RuntimeTypingRegistry::new();
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), Arc::new(bundle)));
        registry
    }

    #[test]
    fn scoped_callable_runtime_instantiation_preserves_exact_rest_modes() {
        use telos_type_meta::declaration::RestModeRef as R;
        use telos_type_meta::scoped_type::{ScopedCallableParamRef, ScopedCallableTypeRef, ScopedTypeNode, ScopedTypeNodeEntry, ScopedTypeNodeId};
        let (mut bundle, _, _) = row_test_bundle();
        let entry = |form| ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        let mut scoped = vec![entry(ScopedTypeNode::Bound { depth: 0, index: 0 })];
        let modes = [Some(R::Positional), Some(R::Labeled), Some(R::Complete), None];
        for rest_mode in modes {
            scoped.push(entry(ScopedTypeNode::Callable(ScopedCallableTypeRef {
                parameters: Box::new([ScopedCallableParamRef {
                    label: None,
                    ty: ScopedTypeNodeId(0),
                    rest: true,
                    rest_mode,
                    rest_value: None,
                }]),
                return_type: ScopedTypeNodeId(0),
            })));
        }
        bundle.scoped_types = scoped.into_boxed_slice();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let arg = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(0),
        };
        let env = RuntimeTypeEnvironment::new(Vec::new());
        for (i, mode) in modes.into_iter().enumerate() {
            let instantiated = instantiate_scoped_type(
                MetadataPoolId(0),
                ScopedTypeNodeId((i + 1) as u32),
                &[arg],
                &env,
                &mut context,
                &registry,
                RecipeInstantiationMode::Ground,
                0,
            );
            match mode {
                Some(mode) => {
                    let RuntimeTypeRef::Overlay(id) = instantiated.expect("exact lane is reified") else {
                        panic!("expected overlay");
                    };
                    let Some(RuntimeOverlayTypeNode::Callable { parameters, return_type }) = context.overlay.type_node(id) else {
                        panic!("expected callable");
                    };
                    assert_eq!(parameters[0].exact_rest_mode(), Some(mode));
                    assert_eq!(parameters[0].ty, arg);
                    assert_eq!(*return_type, arg);
                }
                None => assert!(instantiated.is_none(), "legacy flag is not lane authority"),
            }
        }
    }

    #[test]
    fn test_type_environment_interning_and_lookup() {
        let mut registry = RuntimeTypeEnvironmentRegistry::new();
        assert_eq!(RuntimeTypeEnvironmentId::EMPTY.0, 0);
        assert!(registry.get(RuntimeTypeEnvironmentId::EMPTY).unwrap().is_empty());

        let param = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(StableDeclarationRef {
                module: telos_type_meta::identity::StableModuleRef {
                    project: telos_type_meta::identity::StableProjectRef::Builtin {
                        namespace: "core".into(),
                        version: "1.0.0".into(),
                    },
                    path: Box::new(["test".into()]),
                },
                path: Box::new(["Foo".into()]),
            }),
            index: 0,
        };
        let int_ty = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(1));
        let env = RuntimeTypeEnvironment::new(vec![(param.clone(), int_ty)]);

        let id = registry.intern(env.clone());
        assert_eq!(registry.intern(env), id);
        assert_eq!(registry.get(id).unwrap().get(&param), Some(int_ty));
        let indexed = &registry.environments[id.0 as usize];
        let (key, _) = registry.interner.get_key_value(indexed.as_ref()).unwrap();
        assert!(Arc::ptr_eq(indexed, key), "interner and arena must share the immutable payload");
        assert_eq!(registry.environments.len(), 2);
    }

    #[test]
    fn checked_late_binding_merge_is_idempotent_and_conflict_safe() {
        let (_, parameter, other) = row_test_bundle();
        let first = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(1));
        let second = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(2));
        let base = RuntimeTypeEnvironment::new(vec![(other.clone(), second)]);

        let merged = base.with_binding_checked(parameter.clone(), first).expect("new late binding");
        assert_eq!(merged.get(&parameter), Some(first));
        assert_eq!(merged.get(&other), Some(second));

        let same = merged
            .with_binding_checked(parameter.clone(), first)
            .expect("identical late binding is idempotent");
        assert_eq!(same, merged);
        assert!(
            merged.with_binding_checked(parameter, second).is_none(),
            "conflicting late binding must fail closed"
        );
    }

    #[test]
    fn static_value_and_type_binding_lanes_reject_conflicts() {
        let (_, parameter, _) = row_test_bundle();
        let ty = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(1));
        let value = RuntimeStaticValueRef {
            pool: MetadataPoolId(2),
            node: StaticValueNodeId(3),
        };

        assert!(RuntimeTypeEnvironment::new_with_values(vec![(parameter.clone(), ty)], vec![(parameter.clone(), value)]).is_none());
        let value_env = RuntimeTypeEnvironment::new_with_values(vec![], vec![(parameter.clone(), value)]).unwrap();
        assert_eq!(value_env.get_value(&parameter), Some(value));
        assert!(value_env.with_binding_checked(parameter.clone(), ty).is_none());
        assert_eq!(value_env.with_value_binding_checked(parameter.clone(), value), Some(value_env.clone()));
        let other = RuntimeStaticValueRef {
            pool: MetadataPoolId(2),
            node: StaticValueNodeId(4),
        };
        assert!(value_env.with_value_binding_checked(parameter, other).is_none());
    }

    #[test]
    fn runtime_environment_merge_preserves_and_checks_all_coordinates() {
        let (_, parameter, other) = row_test_bundle();
        let ty = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(1));
        let different_ty = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(2));
        let value = RuntimeStaticValueRef {
            pool: MetadataPoolId(2),
            node: StaticValueNodeId(3),
        };
        let different_value = RuntimeStaticValueRef {
            pool: MetadataPoolId(2),
            node: StaticValueNodeId(4),
        };
        let projected = RuntimeTypeEnvironment::new_with_values(vec![], vec![(parameter.clone(), value)]).unwrap();
        let supplement = RuntimeTypeEnvironment::new_with_values(vec![], vec![(other.clone(), value)])
            .unwrap()
            .with_self_type(Some(ty));
        let merged = projected.merge_checked(&supplement).unwrap();
        assert_eq!(merged.get_value(&parameter), Some(value));
        assert_eq!(merged.get_value(&other), Some(value));
        assert_eq!(merged.self_type, Some(ty));
        assert_eq!(merged.merge_checked(&merged), Some(merged.clone()));
        assert!(merged.merge_checked(&RuntimeTypeEnvironment::new(vec![(parameter.clone(), ty)])).is_none());
        assert!(
            merged
                .merge_checked(&RuntimeTypeEnvironment::new_with_values(vec![], vec![(parameter, different_value)]).unwrap())
                .is_none()
        );
        assert!(
            merged
                .merge_checked(&RuntimeTypeEnvironment::new(vec![]).with_self_type(Some(different_ty)))
                .is_none()
        );
        let typed = RuntimeTypeEnvironment::new(vec![(other.clone(), ty)]);
        assert!(typed.merge_checked(&RuntimeTypeEnvironment::new(vec![(other, different_ty)])).is_none());
    }

    #[test]
    fn test_instantiate_type_recipe_closed_and_template() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();

        let dummy_class = ObjRef::from_opaque_u64(1);
        let int_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class: dummy_class });
        let closed_recipe = RuntimeTypeRecipe::Closed(int_ty);
        let empty_env = RuntimeTypeEnvironment::new(vec![]);

        assert_eq!(instantiate_type_recipe(closed_recipe, &empty_env, &mut context, &registry), Some(int_ty));

        // Template with overlay tuple containing int_ty
        let tuple_ty = context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([RuntimeTupleElement { label: None, ty: int_ty }])));
        let template_recipe = RuntimeTypeRecipe::Template(tuple_ty);

        assert_eq!(instantiate_type_recipe(template_recipe, &empty_env, &mut context, &registry), Some(tuple_ty));
    }

    #[test]
    fn tuple_source_free_metadata_load_and_instantiation() {
        use crate::typing::overlay::RuntimePackRemainder as R;
        use telos_semantic::metadata::export::MetadataExporter;
        use telos_semantic::types::id::KindId;
        use telos_semantic::types::store::{AnonymousTupleRemainder, TupleTypeElement, TypeStore};
        use telos_semantic::types::type_lambda::{ScopedPackRemainder as S, ScopedTupleElement, ScopedTupleType, ScopedTypeData};
        use telos_type_meta::encode::{decode_metadata_json, encode_metadata_json};
        use telos_type_meta::validate::ValidationLimits;

        // Export in an isolated semantic store; the receiver sees only bytes.
        let (bytes, lambda, any, never, unit, typed, unconstrained, closed_bottom) = {
            let mut store = TypeStore::new();
            let any = store.any();
            let never = store.never();
            let unit = store.unit();
            let bound = store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
            let body = store.arena_mut().intern_tuple_shape(
                ScopedTupleType {
                    elements: Box::new([
                        ScopedTupleElement {
                            label: Some("z".into()),
                            ty: bound,
                        },
                        ScopedTupleElement {
                            label: Some("a".into()),
                            ty: bound,
                        },
                    ]),
                    positional_remainder: S::Typed(bound),
                    labeled_remainder: S::Unconstrained,
                },
                unit,
                never,
            );
            let lambda = store.lambda(Box::new([KindId::TYPE]), body, KindId::TYPE);
            let fixed = |ty| {
                vec![
                    TupleTypeElement { label: Some("z".into()), ty },
                    TupleTypeElement { label: Some("a".into()), ty },
                ]
            };
            let typed = store.open_tuple(
                fixed(any).into_boxed_slice(),
                AnonymousTupleRemainder::Typed(any),
                AnonymousTupleRemainder::Unconstrained,
            );
            let unconstrained = store.open_tuple(
                fixed(any).into_boxed_slice(),
                AnonymousTupleRemainder::Unconstrained,
                AnonymousTupleRemainder::Unconstrained,
            );
            let closed_bottom = store.open_tuple(
                fixed(never).into_boxed_slice(),
                AnonymousTupleRemainder::None,
                AnonymousTupleRemainder::Unconstrained,
            );
            let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
            let mut export = |ty| exporter.export_type_form(ty).unwrap();
            let (lambda, any, never, unit, typed, unconstrained, closed_bottom) = (
                export(lambda),
                export(any),
                export(never),
                export(unit),
                export(typed),
                export(unconstrained),
                export(closed_bottom),
            );
            let bytes = encode_metadata_json(&exporter.build_bundle(&[]).unwrap()).unwrap();
            (bytes, lambda, any, never, unit, typed, unconstrained, closed_bottom)
        };

        let limits = ValidationLimits::default();
        let decoded = decode_metadata_json(&bytes, &limits).unwrap();
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(crate::typing::loader::load_metadata_bundle(MetadataPoolId(0), Arc::new(decoded), &limits).unwrap());
        let mut context = TypingContextData::new(Box::new([pool]));
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let env = RuntimeTypeEnvironment::new(Vec::new());
        for (argument, expected) in [(any, typed), (never, closed_bottom)] {
            let applied = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                origin: base(lambda),
                arguments: Box::new([RuntimeStaticArgument::Term(base(argument))]),
            });
            let result = instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(applied), &env, &mut context, &registry).unwrap();
            assert_eq!(
                crate::typing::relation::canonical_type_eq(&context, &registry, result, base(expected)),
                Some(true)
            );
            let RuntimeTypeRef::Overlay(id) = result else {
                panic!("expected instantiated overlay shape")
            };
            assert!(matches!(context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::OpenTuple {
                elements, positional_remainder, labeled_remainder: R::Unconstrained,
            }) if elements[0].label.as_deref() == Some("z") && elements[1].label.as_deref() == Some("a")
                && elements.iter().all(|e| e.ty == base(argument))
                && *positional_remainder == if argument == never { R::None } else { R::Typed(base(any)) }));
        }
        assert_eq!(
            crate::typing::relation::canonical_type_eq(&context, &registry, base(typed), base(unconstrained)),
            Some(false)
        );
        let before = context.overlay.types.len();
        assert!(
            context
                .try_tuple_ref(&registry, Box::new([RuntimeTupleElement { label: None, ty: base(lambda) }]), R::None, R::None)
                .is_none()
        );
        assert!(
            context
                .try_tuple_ref(&registry, Box::new([]), R::Typed(base(TypeNodeId(u32::MAX))), R::None)
                .is_none()
        );
        assert_eq!(context.overlay.types.len(), before);
        let empty = context.try_tuple_ref(&registry, Box::new([]), R::Typed(base(never)), R::None).unwrap();
        assert_eq!(crate::typing::relation::canonical_type_eq(&context, &registry, empty, base(unit)), Some(true));
    }

    #[test]
    fn tuple_recipe_normalizes_bottom_tails_across_base_overlay_scoped() {
        use crate::typing::overlay::RuntimePackRemainder as R;
        use telos_type_meta::scoped_type::{
            ScopedAnonymousTupleRemainderRef as S, ScopedOpenTupleTypeRef, ScopedTypeNode, ScopedTypeNodeEntry, ScopedTypeNodeId,
        };
        let (mut bundle, parameter, _) = row_test_bundle();
        let entry = |form| TypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        let mut types = bundle.types.into_vec();
        let bottom = TypeNodeId(types.len() as u32);
        types.push(entry(TypeNode::Never));
        let open = TypeNodeId(types.len() as u32);
        types.push(entry(TypeNode::OpenTuple(telos_type_meta::type_node::OpenTupleTypeRef {
            elements: Box::new([]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(TypeNodeId(2)),
            labeled_remainder: AnonymousTupleRemainderRef::Typed(TypeNodeId(2)),
        })));
        bundle.types = types.into_boxed_slice();
        let scoped_entry = |form| ScopedTypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        bundle.scoped_types = Box::new([
            scoped_entry(ScopedTypeNode::Bound { depth: 0, index: 0 }),
            scoped_entry(ScopedTypeNode::OpenTuple(ScopedOpenTupleTypeRef {
                elements: Box::new([]),
                positional_remainder: S::Typed(ScopedTypeNodeId(0)),
                labeled_remainder: S::Typed(ScopedTypeNodeId(0)),
            })),
        ]);
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let base = |node| RuntimeTypeRef::Base { pool: MetadataPoolId(0), node };
        let overlay_bottom = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Never".into()));
        let expected = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Unit".into()));
        let overlay_open = context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([]),
            positional_remainder: R::Typed(base(TypeNodeId(2))),
            labeled_remainder: R::Typed(base(TypeNodeId(2))),
        });
        let fixed = context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([RuntimeTupleElement {
                label: Some("required".into()),
                ty: base(TypeNodeId(2)),
            }]),
            positional_remainder: R::Typed(base(TypeNodeId(2))),
            labeled_remainder: R::Unconstrained,
        });
        for never in [base(bottom), overlay_bottom] {
            let env = RuntimeTypeEnvironment::new(vec![(parameter.clone(), never)]);
            for template in [base(open), overlay_open] {
                assert_eq!(
                    instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(template), &env, &mut context, &registry),
                    Some(expected)
                );
            }
            assert_eq!(
                instantiate_scoped_type(
                    MetadataPoolId(0),
                    ScopedTypeNodeId(1),
                    &[never],
                    &env,
                    &mut context,
                    &registry,
                    RecipeInstantiationMode::Ground,
                    0
                ),
                Some(expected)
            );
            let result = instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(fixed), &env, &mut context, &registry).unwrap();
            let RuntimeTypeRef::Overlay(id) = result else { panic!("expected overlay") };
            assert!(matches!(context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::OpenTuple {
                elements, positional_remainder: R::None, labeled_remainder: R::Unconstrained,
            }) if elements.len() == 1 && elements[0].ty == never));
        }
    }

    #[test]
    fn ground_recipe_specializes_open_pack_remainders() {
        let (mut bundle, parameter, _) = row_test_bundle();
        let mut types = bundle.types.to_vec();
        let open_pack = TypeNodeId(types.len() as u32);
        types.push(TypeNodeEntry {
            kind: KindNodeId(0),
            form: TypeNode::Pack(PackTypeRef {
                elements: Box::new([]),
                positional_remainder: AnonymousTupleRemainderRef::Typed(TypeNodeId(2)),
                labeled_remainder: AnonymousTupleRemainderRef::None,
            }),
            structural_fingerprint: Fingerprint128::ZERO,
        });
        bundle.types = types.into_boxed_slice();

        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_type = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(0),
        };
        let env = RuntimeTypeEnvironment::new(vec![(parameter, int_type)]);

        let specialized = instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: open_pack,
            }),
            &env,
            &mut context,
            &registry,
        )
        .expect("generic open Pack must ground after remainder substitution");

        let RuntimeTypeRef::Overlay(id) = specialized else {
            panic!("specialized open Pack must be represented in the runtime overlay");
        };
        assert!(matches!(
            context.overlay.type_node(id),
            Some(RuntimeOverlayTypeNode::OpenPack {
                elements,
                positional_remainder: crate::typing::overlay::RuntimePackRemainder::Typed(ty),
                labeled_remainder: crate::typing::overlay::RuntimePackRemainder::None,
            }) if elements.is_empty() && *ty == int_type
        ));
    }

    #[test]
    fn ground_recipe_rejects_missing_and_transitively_missing_parameters() {
        let (bundle, parameter, _) = row_test_bundle();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let empty = RuntimeTypeEnvironment::new(Vec::new());
        let template = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(2),
        };
        let int_type = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(0),
        };
        for recipe in [RuntimeTypeRecipe::Closed(template), RuntimeTypeRecipe::Template(template)] {
            assert_eq!(instantiate_ground_type_recipe(recipe, &empty, &mut context, &registry), None);
            assert_eq!(instantiate_reified_type_recipe(recipe, &empty, &mut context, &registry), None);
        }
        let nested = context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([RuntimeTupleElement { label: None, ty: template }])));
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Closed(nested), &empty, &mut context, &registry),
            None
        );
        let recursive = RuntimeTypeEnvironment::new(vec![(parameter.clone(), template)]);
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(template), &recursive, &mut context, &registry),
            None
        );
        let bound = RuntimeTypeEnvironment::new(vec![(parameter, int_type)]);
        assert_eq!(
            instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(template), &bound, &mut context, &registry),
            Some(int_type)
        );

        let erased = instantiate_type_recipe(RuntimeTypeRecipe::Template(template), &empty, &mut context, &registry).expect("ordinary erased recipe");
        assert!(matches!(
            erased,
            RuntimeTypeRef::Overlay(id) if matches!(context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::Special(name)) if name.as_ref() == "Dynamic")
        ));
    }

    #[test]
    fn ground_recipe_rejects_erased_arguments_and_unbound_self() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let empty = RuntimeTypeEnvironment::new(Vec::new());
        let dynamic = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Dynamic".into()));
        let self_type = context.overlay.type_ref(RuntimeOverlayTypeNode::SelfType(None));
        let nominal = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(1),
        });
        let erased_application = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: nominal,
            arguments: Box::new([RuntimeStaticArgument::DynamicType]),
        });
        for ty in [dynamic, self_type, erased_application] {
            assert_eq!(
                instantiate_ground_type_recipe(RuntimeTypeRecipe::Closed(ty), &empty, &mut context, &registry),
                None
            );
        }
        assert_eq!(
            instantiate_reified_type_recipe(RuntimeTypeRecipe::Closed(erased_application), &empty, &mut context, &registry),
            Some(erased_application)
        );
        for ty in [dynamic, self_type] {
            assert_eq!(
                instantiate_reified_type_recipe(RuntimeTypeRecipe::Closed(ty), &empty, &mut context, &registry),
                None
            );
        }
    }

    #[test]
    fn ground_call_key_projection_reduces_exact_arm_pack_and_result() {
        let (mut bundle, parameter, open_tail) = row_test_bundle();
        let mut types = bundle.types.into_vec();
        for requirement in [CALL_REQUIREMENT_ARGUMENTS, CALL_REQUIREMENT_RESULT] {
            types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form: TypeNode::AssociatedProjection {
                    subject: TypeNodeId(2),
                    trait_application: telos_type_meta::generic::StableTraitApplicationRef {
                        declaration: call_requirement("Call", &["callable", "dispatch"], requirement).owner,
                        arguments: Box::new([]),
                    },
                    requirement: call_requirement("Call", &["callable", "dispatch"], requirement),
                },
                structural_fingerprint: Fingerprint128::ZERO,
            });
        }
        bundle.types = types.into_boxed_slice();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_type = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(0),
        };
        let string_type = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(1),
        };
        let pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Pack(Box::new([
            RuntimeTupleElement { label: None, ty: int_type },
            RuntimeTupleElement {
                label: Some("debug".into()),
                ty: string_type,
            },
        ])));
        let (arm, result) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(pack));
        let env = RuntimeTypeEnvironment::new(vec![(parameter.clone(), arm)]);
        let arguments_projection = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(7),
        });
        let result_projection = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(8),
        });
        assert_eq!(instantiate_ground_type_recipe(arguments_projection, &env, &mut context, &registry), Some(pack));
        assert_eq!(instantiate_ground_type_recipe(result_projection, &env, &mut context, &registry), Some(result));

        let nonground = RuntimeTypeEnvironment::new(Vec::new());
        assert_eq!(instantiate_ground_type_recipe(arguments_projection, &nonground, &mut context, &registry), None);
        let nonkey = RuntimeTypeEnvironment::new(vec![(env.bindings[0].0.clone(), int_type)]);
        assert_eq!(instantiate_ground_type_recipe(result_projection, &nonkey, &mut context, &registry), None);

        let base_environment = RuntimeTypeEnvironment::new(Vec::new());
        assert_eq!(
            ground_mapped_result(result_projection, parameter.clone(), arm, &base_environment, &mut context, &registry),
            Some(result),
            "Arm::Result recipe grounds against the actual call key"
        );
        assert!(
            ground_mapped_result(result_projection, open_tail, arm, &base_environment, &mut context, &registry).is_none(),
            "binding the wrong stable Arm parameter must fail closed"
        );
        assert!(
            ground_mapped_result(result_projection, parameter.clone(), int_type, &base_environment, &mut context, &registry).is_none(),
            "a non-call-key subject must fail closed"
        );
        let conflicting_environment = RuntimeTypeEnvironment::new(vec![(parameter, int_type)]);
        assert!(
            ground_mapped_result(
                result_projection,
                env.bindings[0].0.clone(),
                arm,
                &conflicting_environment,
                &mut context,
                &registry
            )
            .is_none(),
            "late Arm binding must not overwrite a conflicting exact binding"
        );
    }

    #[test]
    fn applied_record_row_arguments_preserve_identity_and_substitute_closed_fields() {
        let (bundle, parameter, _) = row_test_bundle();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(101),
        });
        let string_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(102),
        });
        let int_env = RuntimeTypeEnvironment::new(vec![(parameter.clone(), int_ty)]);
        let string_env = RuntimeTypeEnvironment::new(vec![(parameter.clone(), string_ty)]);
        let int_recipe = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(4),
        });
        let base_application = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(4),
        };
        assert!(matches!(
            crate::typing::inspect::static_arguments(&context, &registry, base_application)
                .expect("metadata row argument is inspectable")
                .as_slice(),
            [RuntimeStaticArgument::RecordRow(row)]
                if row.fields[0].ty == (RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(2) })
        ));
        assert_eq!(
            crate::typing::inspect::arguments(&context, &registry, base_application),
            None,
            "metadata row arguments are not projected as proper type arguments"
        );

        let int_application = instantiate_type_recipe(int_recipe, &int_env, &mut context, &registry).expect("closed row specializes");
        let int_application_again = instantiate_type_recipe(int_recipe, &int_env, &mut context, &registry).expect("repeat specializes");
        let string_application = instantiate_type_recipe(int_recipe, &string_env, &mut context, &registry).expect("string row specializes");
        assert_eq!(
            int_application, int_application_again,
            "the overlay interner reuses an identical exact row type"
        );
        assert_ne!(
            int_application, string_application,
            "different closed row field types retain distinct exact identities"
        );

        let RuntimeTypeRef::Overlay(int_id) = int_application else {
            panic!("instantiated applied type is overlaid")
        };
        let RuntimeTypeRef::Overlay(string_id) = string_application else {
            panic!("instantiated applied type is overlaid")
        };
        let RuntimeOverlayTypeNode::Applied { arguments: int_arguments, .. } = context.overlay.type_node(int_id).expect("interned int application") else {
            panic!("applied runtime type")
        };
        let RuntimeOverlayTypeNode::Applied {
            arguments: string_arguments, ..
        } = context.overlay.type_node(string_id).expect("interned string application")
        else {
            panic!("applied runtime type")
        };
        let RuntimeStaticArgument::RecordRow(int_row) = &int_arguments[0] else {
            panic!("row remains a distinct static argument")
        };
        let RuntimeStaticArgument::RecordRow(string_row) = &string_arguments[0] else {
            panic!("row remains a distinct static argument")
        };
        assert_eq!(
            int_row.fields.as_ref(),
            &[RuntimeRecordField {
                key: telos_semantic::field_key::FieldKey::symbol("payload"),
                ty: int_ty
            }]
        );
        assert_eq!(
            string_row.fields.as_ref(),
            &[RuntimeRecordField {
                key: telos_semantic::field_key::FieldKey::symbol("payload"),
                ty: string_ty
            }]
        );
        assert_eq!(int_row.tail, None);
        assert_eq!(string_row.tail, None);
        assert_eq!(
            crate::typing::inspect::arguments(&context, &registry, int_application),
            None,
            "the legacy proper-type argument projection cannot flatten a row argument"
        );
        assert_eq!(
            crate::typing::inspect::static_arguments(&context, &registry, int_application)
                .expect("heterogeneous arguments remain inspectable")
                .len(),
            1
        );

        let overlay_template = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: int_ty,
            arguments: vec![RuntimeStaticArgument::RecordRow(RuntimeRecordRow {
                fields: Box::new([RuntimeRecordField {
                    key: telos_semantic::field_key::FieldKey::symbol("payload"),
                    ty: RuntimeTypeRef::Base {
                        pool: MetadataPoolId(0),
                        node: TypeNodeId(2),
                    },
                }]),
                tail: None,
            })]
            .into_boxed_slice(),
        });
        let overlay_instantiated = instantiate_type_recipe(RuntimeTypeRecipe::Template(overlay_template), &int_env, &mut context, &registry)
            .expect("overlay row types use the same substitution path");
        let RuntimeTypeRef::Overlay(overlay_id) = overlay_instantiated else {
            panic!("instantiated overlay application")
        };
        let RuntimeOverlayTypeNode::Applied { arguments, .. } = context.overlay.type_node(overlay_id).expect("overlay application") else {
            panic!("applied overlay")
        };
        let RuntimeStaticArgument::RecordRow(overlay_row) = &arguments[0] else {
            panic!("overlay row remains a row")
        };
        assert_eq!(
            overlay_row.fields[0].ty, int_ty,
            "overlay row parameter is substituted from the runtime environment"
        );

        let proper_record = context.overlay.type_ref(RuntimeOverlayTypeNode::Record(Box::new([RuntimeRecordField {
            key: telos_semantic::field_key::FieldKey::symbol("payload"),
            ty: int_ty,
        }])));
        let row_applied = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: int_ty,
            arguments: vec![RuntimeStaticArgument::RecordRow(RuntimeRecordRow {
                fields: Box::new([RuntimeRecordField {
                    key: telos_semantic::field_key::FieldKey::symbol("payload"),
                    ty: int_ty,
                }]),
                tail: None,
            })]
            .into_boxed_slice(),
        });
        assert_ne!(proper_record, row_applied, "a row argument is not a proper structural Record type");

        let ordinary_type_application = instantiate_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(6),
            }),
            &int_env,
            &mut context,
            &registry,
        )
        .expect("ordinary type-only Applied remains supported");
        let RuntimeTypeRef::Overlay(ordinary_id) = ordinary_type_application else {
            panic!("ordinary applied type is overlaid")
        };
        let RuntimeOverlayTypeNode::Applied { arguments, .. } = context.overlay.type_node(ordinary_id).expect("ordinary applied node") else {
            panic!("ordinary applied type")
        };
        assert!(matches!(arguments.as_ref(), [RuntimeStaticArgument::Term(_)]));
    }

    #[test]
    fn open_record_row_tail_is_not_erased_during_exact_instantiation() {
        let (bundle, parameter, open_tail) = row_test_bundle();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(103),
        });
        let env = RuntimeTypeEnvironment::new(vec![(parameter, int_ty)]);
        let open_recipe = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(5),
        });

        assert!(open_tail.index > 0);
        assert_eq!(instantiate_type_recipe(open_recipe, &env, &mut context, &registry), None);
    }

    fn call_requirement(owner: &str, module: &[&str], index: u32) -> telos_type_meta::generic::StableAssociatedTypeRequirementRef {
        telos_type_meta::generic::StableAssociatedTypeRequirementRef {
            owner: StableDeclarationRef {
                module: StableModuleRef {
                    project: telos_semantic::metadata::stable_identity::to_stable_project(&telos_modules::ProjectIdentity::Universe),
                    path: module.iter().map(|component| Box::<str>::from(*component)).collect(),
                },
                path: Box::new([owner.into()]),
            },
            index,
        }
    }

    fn call_key(context: &mut TypingContextData, pack: crate::typing::overlay::RuntimeCallKeyPack) -> (RuntimeTypeRef, RuntimeTypeRef) {
        let surface = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Surface".into()));
        let result = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Result".into()));
        let selector = crate::interner::Interner::with_capacity(1).intern("render(_)");
        let key = context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(crate::typing::overlay::RuntimeCallKey {
                surface,
                selector,
                generics: Box::new([]),
                pack,
                result,
                kind: crate::typing::overlay::RuntimeCallEvidenceKind::InterceptedArm,
                source: None,
            })));
        (key, result)
    }

    /// `Arm::Result` reduces through a ground key; the caller pack reduces
    /// for `Pack`/`Arguments`, and arm lanes stay unrepresentable.
    #[test]
    fn call_key_projection_reduces_call_requirements() {
        let mut context = TypingContextData::new(Box::new([]));
        let caller_pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("CallerPack".into()));
        let (site, result) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(caller_pack));
        let dispatch = ["callable", "dispatch"];
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("CallSite", &dispatch, CALL_REQUIREMENT_RESULT)),
            CallKeyProjection::Reduced(reduced) if reduced == result
        ));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_RESULT)),
            CallKeyProjection::Reduced(reduced) if reduced == result
        ));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("CallSite", &dispatch, CALL_REQUIREMENT_ARGUMENTS)),
            CallKeyProjection::Reduced(reduced) if reduced == caller_pack
        ));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_SEL)),
            CallKeyProjection::Unrepresentable
        ));
        let (arm, _) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Lanes(Box::new([caller_pack])));
        assert!(matches!(
            call_key_projection(&context, arm, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_ARGUMENTS)),
            CallKeyProjection::Unrepresentable
        ));
    }

    /// Requirements of other traits, or non-key subjects, are left alone.
    #[test]
    fn call_key_projection_ignores_foreign_requirements_and_subjects() {
        let mut context = TypingContextData::new(Box::new([]));
        let caller_pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("CallerPack".into()));
        let (site, _) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(caller_pack));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &["user", "dispatch"], CALL_REQUIREMENT_RESULT)),
            CallKeyProjection::NotCallKey
        ));
        assert!(matches!(
            call_key_projection(
                &context,
                caller_pack,
                &call_requirement("Call", &["callable", "dispatch"], CALL_REQUIREMENT_RESULT)
            ),
            CallKeyProjection::NotCallKey
        ));
    }

    /// Instantiation rebuilds a key component-wise and re-interns it.
    #[test]
    fn call_key_instantiation_is_identity_for_ground_keys() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let caller_pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("CallerPack".into()));
        let (site, _) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(caller_pack));
        let env = RuntimeTypeEnvironment::new(Vec::new());
        assert_eq!(
            instantiate_type_recipe(RuntimeTypeRecipe::Template(site), &env, &mut context, &registry),
            Some(site)
        );
    }

    #[test]
    fn ground_instantiation_preserves_phase3_base_forms_and_expands_pack_projections() {
        use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, StaticValueNodeId};
        use telos_type_meta::type_node::{
            AnonymousRecordRemainderRef, AnonymousRecordTypeRef, AnonymousTupleRemainderRef, OpenRecordTypeRef, OpenTupleTypeRef, PackTypeRef, TupleElementRef,
            TypeMemberProjectionRef, TypeMemberSelectorRef,
        };

        let (mut bundle, parameter, open_tail) = row_test_bundle();
        let int_node = TypeNodeId(0);
        let string_node = TypeNodeId(1);
        let param_node = TypeNodeId(2);
        let type_entry = |form| TypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };

        let mut types = bundle.types.to_vec();
        let exact_int_idx = types.len() as u32;
        types.push(type_entry(TypeNode::Exact(StaticValueNodeId(0))));
        let exact_non_ground_idx = types.len() as u32;
        types.push(type_entry(TypeNode::Exact(StaticValueNodeId(1))));
        let opt_tuple_idx = types.len() as u32;
        types.push(type_entry(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: int_node,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: Some("opt".into()),
                ty: string_node,
                presence: StructuralMemberPresenceRef::Optional,
            },
        ]))));
        let opt_pack_idx = types.len() as u32;
        types.push(type_entry(TypeNode::Pack(PackTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_node,
                presence: StructuralMemberPresenceRef::Optional,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Unconstrained,
            labeled_remainder: AnonymousTupleRemainderRef::None,
        })));
        let opt_record_idx = types.len() as u32;
        types.push(type_entry(TypeNode::Record(Box::new([RecordFieldRef {
            key: telos_type_meta::field_key::FieldKeyRef::Symbol("x".into()),
            ty: int_node,
            presence: StructuralMemberPresenceRef::Optional,
        }]))));
        let anon_record_idx = types.len() as u32;
        types.push(type_entry(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: telos_type_meta::field_key::FieldKeyRef::Symbol("x".into()),
                ty: int_node,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            remainder: AnonymousRecordRemainderRef::Typed(string_node),
        })));
        let open_tuple_idx = types.len() as u32;
        types.push(type_entry(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_node,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(string_node),
            labeled_remainder: AnonymousTupleRemainderRef::None,
        })));
        let open_record_idx = types.len() as u32;
        types.push(type_entry(TypeNode::OpenRecord(OpenRecordTypeRef {
            fields: Box::new([]),
            tail: open_tail,
        })));
        let empty_pos_idx = types.len() as u32;
        types.push(type_entry(TypeNode::TypePack(Box::new([]))));
        let empty_lab_idx = types.len() as u32;
        types.push(type_entry(TypeNode::LabeledTypePack(Box::new([]))));
        let empty_tuple_from_packs_idx = types.len() as u32;
        types.push(type_entry(TypeNode::TupleFromPacks {
            positionals: TypeNodeId(empty_pos_idx),
            labeled: TypeNodeId(empty_lab_idx),
        }));
        let empty_pack_from_packs_idx = types.len() as u32;
        types.push(type_entry(TypeNode::PackFromPacks {
            positionals: TypeNodeId(empty_pos_idx),
            labeled: TypeNodeId(empty_lab_idx),
        }));
        let pos_proj_idx = types.len() as u32;
        types.push(type_entry(TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
            subject: param_node,
            selector: TypeMemberSelectorRef::Named("Positionals".into()),
            arguments: Box::new([]),
            source_declaration: None,
        })));
        let lab_proj_idx = types.len() as u32;
        types.push(type_entry(TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
            subject: param_node,
            selector: TypeMemberSelectorRef::Named("Labeled".into()),
            arguments: Box::new([]),
            source_declaration: None,
        })));
        let bound_tuple_from_packs_idx = types.len() as u32;
        types.push(type_entry(TypeNode::TupleFromPacks {
            positionals: TypeNodeId(pos_proj_idx),
            labeled: TypeNodeId(lab_proj_idx),
        }));
        let bound_callable_from_packs_idx = types.len() as u32;
        types.push(type_entry(TypeNode::CallableFromPacks {
            positionals: TypeNodeId(pos_proj_idx),
            labeled: TypeNodeId(lab_proj_idx),
            return_type: int_node,
        }));

        bundle.types = types.into_boxed_slice();
        bundle.static_values = vec![
            StaticValueNodeEntry {
                node: StaticValueNode::Int(telos_type_meta::scalar::StaticInt::from(42i64)),
                structural_fingerprint: Fingerprint128::ZERO,
            },
            StaticValueNodeEntry {
                node: StaticValueNode::Type(param_node),
                structural_fingerprint: Fingerprint128::ZERO,
            },
        ]
        .into_boxed_slice();

        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_ref = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: int_node,
        };
        let string_ref = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: string_node,
        };
        let pack_binding = context.overlay.type_ref(RuntimeOverlayTypeNode::Pack(Box::new([
            RuntimeTupleElement { label: None, ty: int_ref },
            RuntimeTupleElement {
                label: Some("msg".into()),
                ty: string_ref,
            },
        ])));
        let env = RuntimeTypeEnvironment::new(vec![(parameter, pack_binding)]);

        for idx in [exact_int_idx, opt_tuple_idx, opt_pack_idx, opt_record_idx, anon_record_idx, open_tuple_idx] {
            let expected = RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(idx),
            };
            assert_eq!(
                instantiate_ground_type_recipe(RuntimeTypeRecipe::Closed(expected), &env, &mut context, &registry),
                Some(expected),
                "ground base form {idx} must survive ground instantiation",
            );
        }

        assert_eq!(
            instantiate_ground_type_recipe(
                RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
                    pool: MetadataPoolId(0),
                    node: TypeNodeId(exact_non_ground_idx),
                }),
                &env,
                &mut context,
                &registry,
            ),
            None,
        );
        assert_eq!(
            instantiate_ground_type_recipe(
                RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
                    pool: MetadataPoolId(0),
                    node: TypeNodeId(open_record_idx),
                }),
                &env,
                &mut context,
                &registry,
            ),
            None,
        );

        let unit_from_empty = instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(empty_tuple_from_packs_idx),
            }),
            &env,
            &mut context,
            &registry,
        )
        .expect("empty TupleFromPacks instantiates to Unit");
        assert!(matches!(
            context.overlay.type_node(match unit_from_empty {
                RuntimeTypeRef::Overlay(id) => id,
                _ => panic!("expected Unit overlay"),
            }),
            Some(RuntimeOverlayTypeNode::Special(name)) if &**name == "Unit"
        ));

        let pack_from_empty = instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(empty_pack_from_packs_idx),
            }),
            &env,
            &mut context,
            &registry,
        )
        .expect("empty PackFromPacks stays empty Pack");
        assert!(matches!(
            context.overlay.type_node(match pack_from_empty {
                RuntimeTypeRef::Overlay(id) => id,
                _ => panic!("expected Pack overlay"),
            }),
            Some(RuntimeOverlayTypeNode::Pack(els)) if els.is_empty()
        ));

        let expanded_tuple = instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(bound_tuple_from_packs_idx),
            }),
            &env,
            &mut context,
            &registry,
        )
        .expect("bound TupleFromPacks materializes Tuple");
        assert!(matches!(
            context.overlay.type_node(match expanded_tuple {
                RuntimeTypeRef::Overlay(id) => id,
                _ => panic!("expected Tuple overlay"),
            }),
            Some(RuntimeOverlayTypeNode::Tuple(els))
                if els.as_ref() == [
                    RuntimeTupleElement { label: None, ty: int_ref },
                    RuntimeTupleElement { label: Some("msg".into()), ty: string_ref },
                ]
        ));

        let expanded_callable = instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(bound_callable_from_packs_idx),
            }),
            &env,
            &mut context,
            &registry,
        )
        .expect("bound CallableFromPacks materializes Callable");
        assert!(matches!(
            context.overlay.type_node(match expanded_callable {
                RuntimeTypeRef::Overlay(id) => id,
                _ => panic!("expected Callable overlay"),
            }),
            Some(RuntimeOverlayTypeNode::Callable { parameters, return_type })
                if parameters.len() == 2 && *return_type == int_ref
        ));
    }
}
