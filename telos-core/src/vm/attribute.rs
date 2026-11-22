//! Runtime access to compiler-reserved attribute layout slots.
//!
//! Hidden slots are not fields: they have no source selector or field identity.
//! The compiler fixes their physical offset in ClassLayout, keyed by the exact
//! attribute application plus its application-local key. Runtime consumers
//! (implementation wrappers and declaration mediators) must carry the issuing
//! AttributeApplicationId separately from the opaque LayoutSlot value, whose
//! payload contains only the local key.
//!
//! These helpers intentionally expose no reflective offset API. They are the
//! VM-private capability boundary for attribute invocation frames.

use std::sync::Arc;

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::frame::CheckedReturnBoundary;
use crate::heap::{CellAccess, ClassId, ObjRef, Object, StorageLocator, is_strict_subclass};
use crate::interner::Symbol;
use crate::method::{CallOutcome, MethodKind, RuntimeAttributeChainBody};
use crate::modules::semantic_lowering::{AttributeProtocolWitnessLoweringSpec, AttributeRepresentationLoweringSpec};
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeConformanceSlot, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use std::collections::{HashMap, VecDeque};
use telos_common::range::SourceRange;
use telos_semantic::attribute_analysis::{AttributeApplicationId, AttributeStorageId};
use telos_semantic::attribute_context::WrapperFrame;
use telos_semantic::identity::DeclarationId;

use super::{ClassKey, VM};

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct RuntimeRepresentationId(pub(crate) u32);

#[derive(Clone, Debug)]
pub(crate) struct InstalledStorageRepresentation {
    pub(crate) module: ObjRef,
    pub(crate) spec: Arc<AttributeRepresentationLoweringSpec>,
    pub(crate) representation: Option<Value>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct RepresentationRuntimeRegistry {
    entries: Vec<InstalledStorageRepresentation>,
    by_storage: HashMap<AttributeStorageId, RuntimeRepresentationId>,
    by_data_component: HashMap<(DeclarationId, u32), RuntimeRepresentationId>,
}

impl RepresentationRuntimeRegistry {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn get(&self, id: RuntimeRepresentationId) -> Option<&InstalledStorageRepresentation> {
        self.entries.get(id.0 as usize)
    }

    pub(crate) fn id_for_storage(&self, storage: &AttributeStorageId) -> Option<RuntimeRepresentationId> {
        self.by_storage.get(storage).copied()
    }

    pub(crate) fn id_for_data_component(&self, owner: &DeclarationId, component_index: u32) -> Option<RuntimeRepresentationId> {
        self.by_data_component.get(&(owner.clone(), component_index)).copied()
    }

    pub(crate) fn insert(
        &mut self,
        module: ObjRef,
        spec: Arc<AttributeRepresentationLoweringSpec>,
        representation: Option<Value>,
    ) -> RuntimeRepresentationId {
        if let Some(&existing) = self.by_storage.get(&spec.storage) {
            return existing;
        }
        let id = RuntimeRepresentationId(self.entries.len() as u32);
        let storage = spec.storage.clone();
        if let AttributeStorageId::DataComponent(component) = &storage {
            self.by_data_component.insert((component.owner.clone(), component.index), id);
        }
        self.by_storage.insert(storage, id);
        self.entries.push(InstalledStorageRepresentation {
            module,
            spec,
            representation,
        });
        id
    }

    pub(crate) fn set_representation(&mut self, id: RuntimeRepresentationId, representation: Value) {
        if let Some(entry) = self.entries.get_mut(id.0 as usize) {
            entry.representation = Some(representation);
        }
    }

    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        for entry in &self.entries {
            push(entry.module);
            if let Some(obj) = entry.representation.and_then(|value| value.gc_obj_ref()) {
                push(obj);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct HiddenSlotInitializationKey {
    pub(crate) receiver: ObjRef,
    pub(crate) slot: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedHiddenAttributeSlot {
    pub(crate) declaring_class: ClassId,
    pub(crate) slot: u16,
}

impl VM {
    /// Resolves one compiler-reserved hidden slot without observing ordinary
    /// field names or walking runtime attributes.
    ///
    /// Attribute slot ownership is the pair (application, key). The source
    /// ClassLayout is the only physical-offset authority.
    pub(crate) fn resolve_hidden_attribute_slot(&self, application: &AttributeApplicationId, key: &str) -> Result<ResolvedHiddenAttributeSlot, RuntimeError> {
        let owner = application
            .owner
            .declaration()
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot application has no nominal declaration owner".into()))?;
        let module = self
            .module_registry
            .get(&owner.module)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner module {} is not materialized", owner.module)))?;
        let name = self
            .interner
            .find(owner.name.as_ref())
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} has no interned name", owner.name)))?;
        let class_key = ClassKey { module, name };
        let declaring_class = self
            .classes
            .get(&class_key)
            .copied()
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} is not materialized", owner.name)))?;
        let layout = self
            .field_layouts
            .get(&class_key)
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} has no physical layout", owner.name)))?;
        let slot = layout
            .hidden_attribute_slots
            .iter()
            .find_map(|((candidate, candidate_key), slot)| (candidate == application && candidate_key.as_ref() == key).then_some(*slot))
            .ok_or_else(|| RuntimeError::Internal(format!("attribute application @{} has no reserved hidden slot {:?}", application.name, key)))?;
        Ok(ResolvedHiddenAttributeSlot { declaring_class, slot })
    }

    /// Validates that receiver is an instance of the slot's declaring class
    /// (or a strict subclass whose inherited prefix preserves the offset).
    fn validate_hidden_attribute_receiver(&self, receiver: Value, resolved: ResolvedHiddenAttributeSlot) -> Result<crate::heap::ObjRef, RuntimeError> {
        let object = receiver
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot receiver is not an object instance".into()))?;
        let instance = self
            .heap
            .as_instance(object)
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot receiver is not an InstanceObject".into()))?;
        if instance.class != resolved.declaring_class && !is_strict_subclass(&self.heap, instance.class, resolved.declaring_class) {
            return Err(RuntimeError::Internal(
                "attribute hidden slot receiver does not belong to the declaring class hierarchy".into(),
            ));
        }
        if usize::from(resolved.slot) >= instance.slots.len() {
            return Err(RuntimeError::Internal("attribute hidden slot offset is outside the receiver layout".into()));
        }
        Ok(object)
    }

    /// Reads a hidden slot using an already-resolved slot descriptor.
    fn read_resolved_hidden_attribute_slot(
        &self,
        receiver: Value,
        resolved: ResolvedHiddenAttributeSlot,
    ) -> Result<Option<Value>, RuntimeError> {
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        let value = self.heap.instance(object).slots[usize::from(resolved.slot)];
        Ok((!value.is_uninitialized_binding()).then_some(value))
    }

    /// Reads a hidden slot, distinguishing an uninitialized slot from any stored value.
    pub(crate) fn read_hidden_attribute_slot(
        &self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: &str,
    ) -> Result<Option<Value>, RuntimeError> {
        let resolved = self.resolve_hidden_attribute_slot(application, key)?;
        self.read_resolved_hidden_attribute_slot(receiver, resolved)
    }

    /// Writes one raw VM value into an already-resolved attribute-owned hidden slot,
    /// rejecting writes while the same `(receiver, slot)` initializer is active.
    fn write_resolved_hidden_attribute_slot(
        &mut self,
        receiver: Value,
        resolved: ResolvedHiddenAttributeSlot,
        value: Value,
    ) -> Result<(), RuntimeError> {
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        let init_key = HiddenSlotInitializationKey {
            receiver: object,
            slot: resolved.slot,
        };
        if self.initializing_hidden_slots.contains(&init_key) {
            return Err(RuntimeError::NotAllowed(
                "cannot write a hidden layout slot while its initializer is running".into(),
            ));
        }
        let slot = self
            .heap
            .instance_mut(object)
            .slots
            .get_mut(usize::from(resolved.slot))
            .ok_or_else(|| RuntimeError::Internal("validated attribute hidden slot became unavailable".into()))?;
        *slot = value;
        Ok(())
    }

    /// Writes one raw VM value into an attribute-owned hidden slot.
    pub(crate) fn write_hidden_attribute_slot(
        &mut self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: &str,
        value: Value,
    ) -> Result<(), RuntimeError> {
        let resolved = self.resolve_hidden_attribute_slot(application, key)?;
        self.write_resolved_hidden_attribute_slot(receiver, resolved, value)
    }

    fn claim_hidden_slot_init(
        &mut self,
        receiver: Value,
        resolved: ResolvedHiddenAttributeSlot,
    ) -> Result<HiddenSlotInitializationKey, RuntimeError> {
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        let key = HiddenSlotInitializationKey {
            receiver: object,
            slot: resolved.slot,
        };
        if !self.initializing_hidden_slots.insert(key) {
            return Err(RuntimeError::NotAllowed(
                "reentrant initialization of hidden layout slot is not allowed".into(),
            ));
        }
        Ok(key)
    }

    fn release_hidden_slot_init_claim(&mut self, key: HiddenSlotInitializationKey) {
        self.initializing_hidden_slots.remove(&key);
    }

    pub(crate) fn release_hidden_slot_init_for_application(
        &mut self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: &str,
    ) {
        if let Ok(resolved) = self.resolve_hidden_attribute_slot(application, key)
            && let Ok(object) = self.validate_hidden_attribute_receiver(receiver, resolved)
        {
            self.initializing_hidden_slots.remove(&HiddenSlotInitializationKey {
                receiver: object,
                slot: resolved.slot,
            });
        }
    }

    pub(crate) fn release_hidden_slot_init_for_layout_slot(&mut self, slot: Value, receiver: Value) {
        if let Ok(resolved) = self.resolve_attribute_layout_slot(slot)
            && let Ok(object) = self.validate_hidden_attribute_receiver(receiver, resolved)
        {
            self.initializing_hidden_slots.remove(&HiddenSlotInitializationKey {
                receiver: object,
                slot: resolved.slot,
            });
        }
    }
}

impl VM {
    /// Materializes and caches the frozen attribute chain attached to one exact
    /// method. Every heap value is temporarily rooted until the complete chain
    /// is committed to the MethodObject.
    pub(crate) fn ensure_method_attribute_chain_ready(
        &mut self,
        method: crate::heap::ObjRef,
    ) -> crate::error::PhResult<Option<std::sync::Arc<crate::method::RuntimeAttributeChain>>> {
        use crate::method::{MethodAttributeChain, RuntimeAttributeChain, RuntimeAttributeChainBody, RuntimeAttributeMediator};
        use crate::modules::semantic_lowering::AttributeChainBodyLoweringSpec;

        let pending = match self.heap.method(method).attribute_chain.as_ref() {
            None => return Ok(None),
            Some(MethodAttributeChain::Ready(chain)) => return Ok(Some(std::sync::Arc::clone(chain))),
            Some(MethodAttributeChain::Pending(plan)) => std::sync::Arc::clone(plan),
        };

        let root_depth = self.temp_root_depth();
        let staged = (|| -> crate::error::PhResult<RuntimeAttributeChain> {
            let mut mediators = Vec::new();
            mediators.try_reserve_exact(pending.mediators.len()).map_err(|_| RuntimeError::ResourceLimit)?;
            for mediator in pending.mediators.iter() {
                let owner = format!("attribute mediator @{} for {}", mediator.application.name, pending.target.selector.encode());
                let value = self.materialize_runtime_descriptor(&mediator.value, &owner)?;
                mediators.push(RuntimeAttributeMediator {
                    application: mediator.application.clone(),
                    range: mediator.range,
                    tier: mediator.tier,
                    frame: mediator.frame,
                    value,
                    witness: mediator.witness.clone(),
                });
            }

            let body = match &pending.body {
                AttributeChainBodyLoweringSpec::Declared => RuntimeAttributeChainBody::Declared,
                AttributeChainBodyLoweringSpec::Provided {
                    application,
                    range,
                    frame,
                    body,
                    witness,
                    ..
                } => {
                    let owner = format!("attribute provided body @{} for {}", application.name, pending.target.selector.encode());
                    RuntimeAttributeChainBody::Provided {
                        application: application.clone(),
                        range: *range,
                        frame: *frame,
                        value: self.materialize_runtime_descriptor(body, &owner)?,
                        witness: witness.clone(),
                    }
                }
            };
            Ok(RuntimeAttributeChain {
                target: pending.target.clone(),
                rest_arm_pack: pending.rest_arm_pack,
                mediators: mediators.into_boxed_slice(),
                body,
                forward_recipes: Arc::clone(&pending.forward_recipes),
            })
        })();

        match staged {
            Ok(chain) => {
                let chain = std::sync::Arc::new(chain);
                self.heap.method_mut(method).attribute_chain = Some(MethodAttributeChain::Ready(std::sync::Arc::clone(&chain)));
                self.truncate_temp_roots(root_depth);
                Ok(Some(chain))
            }
            Err(error) => {
                self.truncate_temp_roots(root_depth);
                Err(error)
            }
        }
    }
}

#[derive(Debug)]
struct AttributeImplementationStage {
    tier: crate::compiler::attribute_plan::MediationTier,
    application: Option<AttributeApplicationId>,
    frame: WrapperFrame,
    value: Value,
    witness: RuntimeConformanceSlot,
    frame_type: RuntimeTypeRef,
}

#[derive(Debug)]
struct AttributeDynamicCallEvidence {
    surface: RuntimeTypeRef,
    type_arguments: Box<[RuntimeTypeRef]>,
    argument_types: Box<[Option<RuntimeTypeRef>]>,
    result_type: RuntimeTypeRef,
    arm_pack: RuntimeTypeRef,
    site_pack: RuntimeTypeRef,
    site_result: RuntimeTypeRef,
    site_key: RuntimeTypeRef,
    arm_key: RuntimeTypeRef,
}

/// One selected declaration activation. Each invocation capability retains
/// this immutable call and the index at which its continuation starts.
#[derive(Debug)]
struct AttributeImplementationCall {
    /// Exact method selected by ordinary dispatch. Dynamic call evidence and
    /// invocation shape are captured against this publication-local entry.
    method: ObjRef,
    /// Leaf source/provider method beneath any inherited publication aliases.
    /// Continuation reaches this body directly and never selector-redispatches.
    body_method: ObjRef,
    receiver: Value,
    selector: Symbol,
    source_range: SourceRange,
    type_environment: RuntimeTypeEnvironmentId,
    conformance_environment: RuntimeConformanceEnvironmentId,
    forward_recipes: crate::modules::semantic_lowering::AttributeForwardRecipes,
    dynamic: Option<AttributeDynamicCallEvidence>,
    mediators: Box<[AttributeImplementationStage]>,
    provider: Option<AttributeImplementationStage>,
}

/// Compiler-issued runtime handle to one attribute-owned hidden layout slot.
#[derive(Debug)]
pub struct AttributeLayoutSlotObject {
    pub(crate) class: ClassId,
    pub(crate) application: AttributeApplicationId,
    pub(crate) key: Box<str>,
    pub(crate) resolved: std::cell::OnceCell<ResolvedHiddenAttributeSlot>,
}

fn attribute_slot_class_key(dynamic: bool) -> telos_native_meta::UniverseKey {
    if dynamic { telos_native_meta::UniverseKey::DynamicLayoutSlot } else { telos_native_meta::UniverseKey::LayoutSlot }
}

/// Heap-owned implementation, provider, or dynamic declaration invocation frame.
/// The frame retains the exact arguments for this stage, including replacements
/// passed by an outer stage.
#[derive(Debug)]
pub struct AttributeInvocationObject {
    pub(crate) class: ClassId,
    call: Arc<AttributeImplementationCall>,
    tier: crate::compiler::attribute_plan::MediationTier,
    application: Option<AttributeApplicationId>,
    arguments: Arc<[Value]>,
    exposed_arguments: Option<Value>,
    continuation: Option<(usize, WrapperFrame, Option<RuntimeTypeRef>)>,
}

impl AttributeInvocationObject {
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        push(self.class);
        push(self.call.method);
        if self.call.body_method != self.call.method {
            push(self.call.body_method);
        }
        if let Some(receiver) = self.call.receiver.gc_obj_ref() {
            push(receiver);
        }
        for value in self.arguments.iter().copied().chain(self.exposed_arguments) {
            if let Some(object) = value.gc_obj_ref() {
                push(object);
            }
        }
        for stage in self.call.mediators.iter().chain(self.call.provider.iter()) {
            if let Some(object) = stage.value.gc_obj_ref() {
                push(object);
            }
            for method in stage.witness.handles() {
                push(method);
            }
        }
    }
}

impl VM {
    pub(crate) fn mark_attribute_capability_class(&mut self, module: ObjRef, name: &str, class: ClassId) {
        use telos_native_meta::UniverseKey;
        let Some(
            key @ (UniverseKey::ImplementationInvocation
            | UniverseKey::GetterImplementationInvocation
            | UniverseKey::SetterImplementationInvocation
            | UniverseKey::DerivedInvocation
            | UniverseKey::DerivedGetterInvocation
            | UniverseKey::DeclarationInvocation
            | UniverseKey::LayoutSlot
            | UniverseKey::DynamicLayoutSlot
            | UniverseKey::StorageCell),
        ) = UniverseKey::from_name(name)
        else {
            return;
        };
        if Self::canonical_universe_module_id(key).is_ok_and(|canonical| self.heap.module(module).id == canonical) {
            self.heap.class_mut(class).native_repr = true;
        }
    }

    /// Flattens publication-local inherited aliases and the source declaration
    /// chain into one immutable activation. This guarantees one route
    /// selection and one dynamic evidence capture for the whole wrapper stack.
    fn flatten_method_attribute_chain(
        &mut self,
        selected: ObjRef,
    ) -> PhResult<Arc<crate::method::ResolvedAttributeActivationPlan>> {
        use crate::method::{ResolvedAttributeActivationPlan, RuntimeAttributeChainBody};

        if let Some(plan) = self.heap.method(selected).resolved_activation_plan.as_ref() {
            return Ok(Arc::clone(plan));
        }

        let mut current = selected;
        let mut visited_aliases = Vec::new();
        let mut mediators = Vec::new();
        let mut rest_arm_pack = None;
        let mut body = RuntimeAttributeChainBody::Declared;
        let mut forward_recipes = std::collections::BTreeMap::new();

        loop {
            let kind = self.heap.method(current).kind;
            let chain = self.ensure_method_attribute_chain_ready(current)?;
            if let Some(chain) = chain {
                if let Some(pack) = chain.rest_arm_pack {
                    match rest_arm_pack {
                        None => rest_arm_pack = Some(pack),
                        Some(existing) if existing == pack => {}
                        Some(_) => {
                            return Err(RuntimeError::Internal(
                                "flattened attribute aliases disagree on the declared rest argument Pack".into(),
                            )
                            .into());
                        }
                    }
                }
                mediators.extend(chain.mediators.iter().cloned());
                for (callable, recipes) in chain.forward_recipes.iter() {
                    if let Some(existing) = forward_recipes.get(callable) {
                        if existing != recipes {
                            return Err(RuntimeError::Internal(
                                "flattened attribute aliases disagree on forwarding recipes".into(),
                            )
                            .into());
                        }
                    } else {
                        forward_recipes.insert(callable.clone(), recipes.clone());
                    }
                }

                match (&kind, &chain.body) {
                    (MethodKind::InheritedAlias, RuntimeAttributeChainBody::Provided { .. }) => {
                        return Err(RuntimeError::Internal(
                            "publication-local inherited alias cannot provide a source body".into(),
                        )
                        .into());
                    }
                    (MethodKind::InheritedAlias, RuntimeAttributeChainBody::Declared) => {}
                    (_, RuntimeAttributeChainBody::Provided { .. }) => {
                        body = chain.body.clone();
                    }
                    (_, RuntimeAttributeChainBody::Declared) => {}
                }
            }

            match kind {
                MethodKind::InheritedAlias => {
                    if visited_aliases.contains(&current) {
                        return Err(RuntimeError::Internal(
                            "inherited attribute alias delegation forms a cycle".into(),
                        )
                        .into());
                    }
                    visited_aliases.push(current);
                    current = self
                        .heap
                        .method(current)
                        .inherited_alias
                        .as_ref()
                        .and_then(|alias| alias.delegate)
                        .ok_or_else(|| RuntimeError::Internal("inherited attribute alias has no exact delegate".into()))?;
                }
                MethodKind::Closure(_) => {
                    if matches!(body, RuntimeAttributeChainBody::Provided { .. }) {
                        return Err(RuntimeError::Internal(
                            "attribute chain provides a body for a source method that already has one".into(),
                        )
                        .into());
                    }
                    let plan = Arc::new(ResolvedAttributeActivationPlan {
                        body_method: current,
                        rest_arm_pack,
                        mediators: mediators.into_boxed_slice(),
                        body,
                        forward_recipes: Arc::new(forward_recipes),
                    });
                    self.heap.method_mut(selected).resolved_activation_plan = Some(Arc::clone(&plan));
                    return Ok(plan);
                }
                MethodKind::AttributeProvided => {
                    if !matches!(body, RuntimeAttributeChainBody::Provided { .. }) {
                        return Err(RuntimeError::Internal(
                            "attribute-provided source method has no flattened provider body".into(),
                        )
                        .into());
                    }
                    let plan = Arc::new(ResolvedAttributeActivationPlan {
                        body_method: current,
                        rest_arm_pack,
                        mediators: mediators.into_boxed_slice(),
                        body,
                        forward_recipes: Arc::new(forward_recipes),
                    });
                    self.heap.method_mut(selected).resolved_activation_plan = Some(Arc::clone(&plan));
                    return Ok(plan);
                }
                MethodKind::Primitive(_)
                | MethodKind::ModuleProjection(_)
                | MethodKind::RouteHead
                | MethodKind::ProxyStub => {
                    return Err(RuntimeError::Internal(
                        "attribute chain does not terminate in a source/provider method".into(),
                    )
                    .into());
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn enter_method_attribute_chain(
        &mut self,
        method: ObjRef,
        receiver_index: usize,
        selector: Symbol,
        source_range: SourceRange,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        checked_return: Option<CheckedReturnBoundary>,
        selected_send: Option<super::send::SelectedSend<'_>>,
    ) -> VmDriveResult<()> {
        use crate::compiler::attribute_plan::MediationTier;

        let receiver = self.stack[receiver_index];
        if !matches!(
            self.heap.method(method).kind,
            MethodKind::Closure(_) | MethodKind::AttributeProvided | MethodKind::InheritedAlias
        ) {
            return Err(RuntimeError::Internal("attribute chain requires a source method or inherited publication alias".into()).into());
        }
        let rest = self.heap.method(method).signature.rest.is_some();
        if !self.method_receiver_nominally_compatible(method, receiver) {
            return Err(RuntimeError::NotAllowed("an attributed method requires its nominal receiver".into()).into());
        }
        let caller_environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(RuntimeTypeEnvironmentId::EMPTY);
        let current_world = self.capture_dispatch_world_for_send_site(source_range);
        let capture = selected_send.as_ref().and_then(|selected| selected.world).unwrap_or(&current_world);
        let plan = self.flatten_method_attribute_chain(method)?;
        let type_environment = self.attribute_call_type_environment(receiver, type_environment);
        let arguments: Arc<[Value]> = Arc::from(&self.stack[receiver_index + 1..]);
        let has_dynamic = plan.mediators.iter().any(|mediator| mediator.tier == MediationTier::Dynamic);
        let (type_environment, dynamic) = if has_dynamic {
            let (effective_env, evidence) = self.capture_attribute_dynamic_call_evidence(
                method,
                receiver,
                selector,
                &arguments,
                type_environment,
                caller_environment,
                send_site.as_ref(),
                selected_send.as_ref().map(|selected| selected.binding),
                plan.rest_arm_pack,
            )?;
            (effective_env, Some(evidence))
        } else {
            (type_environment, None)
        };
        let mut seen_implementation = false;
        let mut mediators = Vec::with_capacity(plan.mediators.len());
        for mediator in plan.mediators.iter() {
            match mediator.tier {
                MediationTier::Dynamic => {
                    if seen_implementation {
                        return Err(RuntimeError::Internal("dynamic attribute mediator cannot appear inside implementation tier".into()).into());
                    }
                    let evidence = dynamic
                        .as_ref()
                        .ok_or_else(|| RuntimeError::Internal("dynamic attribute call evidence was not captured".into()))?;
                    mediators.push(self.materialize_dynamic_attribute_stage(
                        mediator.application.clone(),
                        mediator.frame,
                        mediator.value,
                        &mediator.witness,
                        evidence,
                        type_environment,
                        conformance_environment,
                        capture,
                    )?);
                }
                MediationTier::Implementation => {
                    seen_implementation = true;
                    mediators.push(self.materialize_attribute_stage(
                        Some(mediator.application.clone()),
                        mediator.frame,
                        mediator.value,
                        &mediator.witness,
                        type_environment,
                        conformance_environment,
                        capture,
                    )?);
                }
            }
        }
        let provider = match &plan.body {
            RuntimeAttributeChainBody::Declared => None,
            RuntimeAttributeChainBody::Provided {
                application,
                frame,
                value,
                witness,
                ..
            } => Some(self.materialize_attribute_stage(
                Some(application.clone()),
                *frame,
                *value,
                witness,
                type_environment,
                conformance_environment,
                capture,
            )?),
        };
        let call = Arc::new(AttributeImplementationCall {
            method,
            body_method: plan.body_method,
            receiver,
            selector,
            source_range,
            type_environment,
            conformance_environment,
            forward_recipes: Arc::clone(&plan.forward_recipes),
            dynamic,
            mediators: mediators.into_boxed_slice(),
            provider,
        });
        let arguments = if rest {
            let pack = self.message_argument_pack(selector, &arguments)?;
            self.stack.push(pack);
            Arc::from([pack])
        } else {
            arguments
        };
        self.enter_attribute_implementation(receiver_index, call, arguments, 0, checked_return)?;
        Ok(())
    }

    fn attribute_call_type_environment(&mut self, receiver: Value, base: RuntimeTypeEnvironmentId) -> RuntimeTypeEnvironmentId {
        let receiver_type = crate::typing::reify::runtime_type_of_value(self, receiver);
        self.type_env_for_runtime_type(receiver_type, base)
    }

    pub(crate) fn type_env_for_runtime_type(&mut self, runtime_type: RuntimeTypeRef, base: RuntimeTypeEnvironmentId) -> RuntimeTypeEnvironmentId {
        let Some(args) = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, runtime_type) else {
            return base;
        };
        if args.is_empty() {
            return base;
        }
        let Some(origin_class) = crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, runtime_type) else {
            return base;
        };
        let Some(decl_ref) = self.typing_registry.declaration_for_nominal(origin_class).cloned() else {
            return base;
        };
        let mut env = self
            .runtime_type_environments
            .get(base)
            .cloned()
            .unwrap_or_else(|| crate::typing::RuntimeTypeEnvironment::new(Vec::new()));
        let mut changed = false;
        for (index, arg) in args.iter().copied().enumerate() {
            let Ok(index) = u32::try_from(index) else { break };
            let param = telos_type_meta::generic::StableTypeParameterRef {
                owner: telos_type_meta::generic::StableTypeParameterOwnerRef::Declaration(decl_ref.clone()),
                index,
            };
            if env.get(&param).is_none()
                && let Some(next) = env.with_binding_checked(param, arg)
            {
                env = next;
                changed = true;
            }
        }
        if changed { self.runtime_type_environments.intern(env) } else { base }
    }

    #[allow(clippy::too_many_arguments)]
    fn capture_attribute_dynamic_call_evidence(
        &mut self,
        method: ObjRef,
        receiver: Value,
        selector: Symbol,
        arguments: &[Value],
        type_environment: RuntimeTypeEnvironmentId,
        caller_environment: RuntimeTypeEnvironmentId,
        send_site: Option<&crate::chunk::ExecutableSendSite>,
        binding: Option<&super::dispatch_world::WorldMethodBinding>,
        rest_arm_pack: Option<RuntimeTypeRecipe>,
    ) -> PhResult<(RuntimeTypeEnvironmentId, AttributeDynamicCallEvidence)> {
        self.ensure_method_semantics(method)?;
        let surface = match send_site.and_then(crate::chunk::ExecutableSendSite::caller_surface) {
            Some(recipe) => self.instantiate_in_environment(recipe, caller_environment)?,
            None => crate::typing::reify::runtime_type_of_value(self, receiver),
        };
        let (effective_type_environment, type_arguments) =
            if let Some(generics) = crate::primitive::route_reflection::fixed_route_generics_in_environment(self, &[method], type_environment) {
                (type_environment, generics.into_boxed_slice())
            } else {
                let generics = crate::primitive::route_reflection::fix_route_generics(
                    self,
                    &[method],
                    None,
                    arguments,
                    "attribute dynamic mediation",
                )?;
                if generics.is_empty() {
                    (type_environment, generics)
                } else {
                    let parameters = crate::primitive::route_reflection::method_binder_parameters(self, method)
                        .ok_or_else(|| RuntimeError::Internal("generic attributed method has no published binder parameters".into()))?;
                    if parameters.len() != generics.len() {
                        return Err(RuntimeError::Internal("generic attributed method binder arity disagrees with fixed generics".into()).into());
                    }
                    let mut env = self
                        .runtime_type_environments
                        .get(type_environment)
                        .cloned()
                        .unwrap_or_else(|| crate::typing::RuntimeTypeEnvironment::new(Vec::new()));
                    for (param, arg) in parameters.into_iter().zip(generics.iter().copied()) {
                        env = env
                            .with_binding_checked(param, arg)
                            .ok_or_else(|| RuntimeError::Internal("generic attributed method environment conflicts with fixed generics".into()))?;
                    }
                    (self.runtime_type_environments.intern(env), generics)
                }
            };
        let environment = self
            .runtime_type_environments
            .get(effective_type_environment)
            .cloned()
            .unwrap_or_else(|| crate::typing::RuntimeTypeEnvironment::new(Vec::new()));
        let mut argument_types = vec![None; arguments.len()];
        for (slot, template) in crate::primitive::route_reflection::arm_templates(self, method) {
            if slot >= arguments.len() {
                continue;
            }
            argument_types[slot] = crate::typing::instantiate_type_recipe(
                RuntimeTypeRecipe::Template(template),
                &environment,
                &mut self.runtime_typing_context,
                &self.typing_registry,
            );
        }
        let lanes = argument_types
            .iter()
            .zip(arguments.iter())
            .map(|(declared, argument)| declared.unwrap_or_else(|| crate::typing::reify::runtime_type_of_value(self, *argument)))
            .collect::<Box<[_]>>();
        let observed_pack_type = self.selector_pack_type(selector, &lanes);
        let arm_pack = if self.heap.method(method).signature.rest.is_some() {
            let recipe = rest_arm_pack.ok_or_else(|| RuntimeError::Internal("dynamic rest arm has no declared argument Pack".into()))?;
            crate::typing::instantiate_ground_type_recipe(recipe, &environment, &mut self.runtime_typing_context, &self.typing_registry)
                .ok_or_else(|| RuntimeError::Message("dynamic rest arm's declared argument Pack could not be grounded".into()))?
        } else {
            observed_pack_type
        };
        let result_type = crate::primitive::route_reflection::arm_result_template(self, method)
            .and_then(|template| {
                crate::typing::instantiate_type_recipe(
                    RuntimeTypeRecipe::Template(template),
                    &environment,
                    &mut self.runtime_typing_context,
                    &self.typing_registry,
                )
            })
            .unwrap_or_else(|| {
                self.runtime_typing_context
                    .overlay
                    .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Any".into()))
            });
        let arm_key = self.call_key_type(
            surface,
            selector,
            &type_arguments,
            crate::typing::overlay::RuntimeCallKeyPack::Caller(arm_pack),
            result_type,
            crate::typing::overlay::RuntimeCallEvidenceKind::InterceptedArm,
            None,
        );
        let (site_pack, site_result, site_key) = match send_site {
            Some(crate::chunk::ExecutableSendSite::Checked { caller_contract, .. }) => {
                let site_pack = self.checked_site_index_type(caller_contract, caller_contract.arguments, caller_environment)?;
                let site_result = self.checked_site_index_type(caller_contract, caller_contract.result, caller_environment)?;
                let site_key = self.call_key_type(
                    surface,
                    selector,
                    &type_arguments,
                    crate::typing::overlay::RuntimeCallKeyPack::Caller(site_pack),
                    site_result,
                    crate::typing::overlay::RuntimeCallEvidenceKind::CheckedSite,
                    None,
                );
                (site_pack, site_result, site_key)
            }
            Some(crate::chunk::ExecutableSendSite::Unrecorded) => {
                return Err(RuntimeError::Internal("attribute dynamic send site has no recorded boundary row".into()).into());
            }
            Some(crate::chunk::ExecutableSendSite::Proven {
                caller_contract: Some(contract),
                ..
            }) => {
                let site_pack = crate::typing::instantiate_ground_type_recipe(
                    contract.arguments,
                    &environment,
                    &mut self.runtime_typing_context,
                    &self.typing_registry,
                )
                .ok_or_else(|| RuntimeError::Internal("proven attribute send site arguments could not be grounded".into()))?;
                let site_result = crate::typing::instantiate_ground_type_recipe(
                    contract.result,
                    &environment,
                    &mut self.runtime_typing_context,
                    &self.typing_registry,
                )
                .ok_or_else(|| RuntimeError::Internal("proven attribute send site result could not be grounded".into()))?;
                let site_key = self.call_key_type(
                    surface,
                    selector,
                    &type_arguments,
                    crate::typing::overlay::RuntimeCallKeyPack::Caller(site_pack),
                    site_result,
                    crate::typing::overlay::RuntimeCallEvidenceKind::ProvenCall,
                    None,
                );
                (site_pack, site_result, site_key)
            }
            Some(crate::chunk::ExecutableSendSite::Proven { caller_contract: None, .. }) => {
                return Err(RuntimeError::Internal(
                    "attribute dynamic send site is Proven without a compiler caller_contract".into(),
                )
                .into());
            }
            None => {
                return Err(RuntimeError::Internal(
                    "attribute dynamic send site has no compiler boundary metadata".into(),
                )
                .into());
            }
        };
        Ok((
            effective_type_environment,
            AttributeDynamicCallEvidence {
                surface,
                type_arguments,
                argument_types: argument_types.into_boxed_slice(),
                result_type,
                arm_pack,
                site_pack,
                site_result,
                site_key,
                arm_key,
            },
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn materialize_dynamic_attribute_stage(
        &mut self,
        application: AttributeApplicationId,
        frame: WrapperFrame,
        value: Value,
        witness: &AttributeProtocolWitnessLoweringSpec,
        dynamic: &AttributeDynamicCallEvidence,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<AttributeImplementationStage> {
        let mut witness = self
            .materialize_single_conformance_slot_against(&witness.recipe, type_environment, conformance_environment, capture)?
            .ok_or_else(|| RuntimeError::Internal("attribute witness is missing from the target conformance environment".into()))?;
        let method = witness.method;
        if witness.route_arms.is_some() || !matches!(self.heap.method(method).kind, MethodKind::Closure(_)) {
            return Err(RuntimeError::Internal("attribute protocol witness must name an exact source method".into()).into());
        }
        self.ensure_method_semantics(method)?;
        let binder = crate::primitive::route_reflection::method_binder_parameters(self, method)
            .ok_or_else(|| RuntimeError::Internal("dynamic attribute witness publishes no generic binder".into()))?;
        let [s_param, site_param, arm_param] = binder.as_slice() else {
            return Err(RuntimeError::Internal("dynamic attribute witness must bind S, Site, and Arm".into()).into());
        };
        let base_env = self
            .runtime_type_environments
            .get(witness.type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("attribute witness type environment is unavailable".into()))?;
        let extended_env = base_env
            .with_binding_checked(s_param.clone(), dynamic.surface)
            .and_then(|env| env.with_binding_checked(site_param.clone(), dynamic.site_key))
            .and_then(|env| env.with_binding_checked(arm_param.clone(), dynamic.arm_key))
            .ok_or_else(|| RuntimeError::Internal("dynamic attribute witness environment already binds S, Site, or Arm differently".into()))?;
        let templates = crate::primitive::route_reflection::arm_templates(self, method);
        let [(0, template)] = templates.as_slice() else {
            return Err(RuntimeError::Internal("attribute witness has no published invocation parameter".into()).into());
        };
        let frame_type = crate::typing::instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(*template),
            &extended_env,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Internal("dynamic attribute witness invocation parameter is not ground".into()))?;
        witness.type_environment = self.runtime_type_environments.intern(extended_env);
        Ok(AttributeImplementationStage {
            tier: crate::compiler::attribute_plan::MediationTier::Dynamic,
            application: Some(application),
            frame,
            value,
            witness,
            frame_type,
        })
    }

    fn materialize_attribute_stage(
        &mut self,
        application: Option<AttributeApplicationId>,
        frame: WrapperFrame,
        value: Value,
        witness: &AttributeProtocolWitnessLoweringSpec,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<AttributeImplementationStage> {
        let witness = self
            .materialize_single_conformance_slot_against(&witness.recipe, type_environment, conformance_environment, capture)?
            .ok_or_else(|| RuntimeError::Internal("attribute witness is missing from the target conformance environment".into()))?;
        let method = witness.method;
        if witness.route_arms.is_some() || !matches!(self.heap.method(method).kind, MethodKind::Closure(_)) {
            return Err(RuntimeError::Internal("attribute protocol witness must name an exact source method".into()).into());
        }
        self.ensure_method_semantics(method)?;
        let templates = crate::primitive::route_reflection::arm_templates(self, method);
        let [(0, template)] = templates.as_slice() else {
            return Err(RuntimeError::Internal("attribute witness has no published invocation parameter".into()).into());
        };
        let environment = self
            .runtime_type_environments
            .get(witness.type_environment)
            .ok_or_else(|| RuntimeError::Internal("attribute witness type environment is unavailable".into()))?;
        let frame_type = crate::typing::instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(*template),
            environment,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Internal("attribute witness invocation parameter is not ground".into()))?;
        Ok(AttributeImplementationStage {
            tier: crate::compiler::attribute_plan::MediationTier::Implementation,
            application,
            frame,
            value,
            witness,
            frame_type,
        })
    }

    fn enter_attribute_implementation(
        &mut self,
        receiver_index: usize,
        call: Arc<AttributeImplementationCall>,
        arguments: Arc<[Value]>,
        cursor: usize,
        checked_return: Option<CheckedReturnBoundary>,
    ) -> VmDriveResult<CallOutcome> {
        let (stage, provider) = match call.mediators.get(cursor) {
            Some(stage) => (stage, false),
            None => match &call.provider {
                Some(stage) => (stage, true),
                None => {
                    let MethodKind::Closure(closure) = self.heap.method(call.body_method).kind else {
                        return Err(RuntimeError::Internal("attribute base body is not a source method".into()).into());
                    };
                    self.stack.truncate(receiver_index);
                    self.stack.push(call.receiver);
                    if let Some(rest) = self.heap.method(call.body_method).signature.rest.clone() {
                        let pack = self.pack_view_value(arguments[0]).ok_or_else(|| RuntimeError::Internal("rest attribute invocation has no argument Pack".into()))?;
                        let positionals = pack.positionals();
                        let positional_count = positionals.len();
                        let mut labeled = pack.labeled_entries();
                        // Fixed labels precede any rest-labeled lanes in the body ABI.
                        for (index, &label) in rest.fixed_labels().iter().enumerate() {
                            let Some(actual) = labeled.iter().position(|(candidate, _)| *candidate == label) else {
                                return Err(RuntimeError::Message("replacement Pack is missing a fixed rest-method label".into()).into());
                            };
                            labeled[index..=actual].rotate_right(1);
                        }
                        let (labels, values): (Vec<_>, Vec<_>) = labeled.into_iter().unzip();
                        self.stack.extend(positionals);
                        self.stack.extend(values);
                        self.reshape_rest_method_arguments(receiver_index, positional_count, &labels, &rest)?;
                    } else {
                        self.stack.extend_from_slice(&arguments);
                    }
                    self.activate_method_closure(
                        call.receiver,
                        closure,
                        receiver_index,
                        call.source_range,
                        call.type_environment,
                        call.conformance_environment,
                        checked_return,
                    )?;
                    return Ok(CallOutcome::EnteredFrame);
                }
            },
        };
        let is_dynamic = stage.tier == crate::compiler::attribute_plan::MediationTier::Dynamic;
        let key = if is_dynamic {
            telos_native_meta::UniverseKey::DeclarationInvocation
        } else {
            attribute_frame_key(stage.frame, provider)?
        };
        let class = self.attribute_frame_class(key)?;
        if crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, stage.frame_type) != Some(class) {
            return Err(RuntimeError::Internal("attribute witness frame has the wrong nominal type".into()).into());
        }
        let (exposed_arguments, continuation_frame, replacement_type) = if is_dynamic {
            let arm_pack = call
                .dynamic
                .as_ref()
                .map(|dynamic| dynamic.arm_pack)
                .ok_or_else(|| RuntimeError::Internal("dynamic attribute call has no arm pack evidence".into()))?;
            let exposed = if self.heap.method(call.method).signature.rest.is_some() {
                arguments[0]
            } else {
                self.message_argument_pack(call.selector, &arguments)?
            };
            (Some(exposed), WrapperFrame::Callable, Some(arm_pack))
        } else {
            let exposed_arguments = match stage.frame {
                WrapperFrame::Callable if self.heap.method(call.method).signature.rest.is_some() => Some(arguments[0]),
                WrapperFrame::Callable => Some(self.message_argument_pack(call.selector, &arguments)?),
                WrapperFrame::Getter if arguments.is_empty() => None,
                WrapperFrame::Setter if arguments.len() == 1 => Some(arguments[0]),
                _ => return Err(RuntimeError::Internal("attribute accessor invocation has unexpected argument lanes".into()).into()),
            };
            let replacement_type = match stage.frame {
                WrapperFrame::Getter => None,
                WrapperFrame::Callable | WrapperFrame::Setter => {
                    let indices = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, stage.frame_type)
                        .ok_or_else(|| RuntimeError::Internal("attribute witness frame has no applied type arguments".into()))?;
                    Some(
                        *indices
                            .get(1)
                            .ok_or_else(|| RuntimeError::Internal("attribute witness frame has no argument type index".into()))?,
                    )
                }
            };
            (exposed_arguments, stage.frame, replacement_type)
        };
        let frame = Value::obj(self.heap.alloc(Object::AttributeInvocation(Box::new(AttributeInvocationObject {
            class,
            call: Arc::clone(&call),
            tier: stage.tier,
            application: stage.application.clone(),
            arguments,
            exposed_arguments,
            continuation: (!provider).then_some((cursor + 1, continuation_frame, replacement_type)),
        }))));
        self.retain_value_runtime_type(frame, stage.frame_type);
        let MethodKind::Closure(closure) = self.heap.method(stage.witness.method).kind else {
            return Err(RuntimeError::Internal("attribute protocol witness ceased to be a source method".into()).into());
        };
        // The checked recipe is the authority for this exact witness. Its
        // receiver and VM-created frame now replace the caller's send window.
        self.stack.truncate(receiver_index);
        self.stack.push(stage.value);
        self.stack.push(frame);
        self.activate_method_closure(
            stage.value,
            closure,
            receiver_index,
            call.source_range,
            stage.witness.type_environment,
            stage.witness.conformance_environment,
            checked_return,
        )?;
        Ok(CallOutcome::EnteredFrame)
    }

    pub(crate) fn attribute_frame_class(&self, key: telos_native_meta::UniverseKey) -> Result<ClassId, RuntimeError> {
        let owner = Self::canonical_universe_module_id(key).map_err(|error| RuntimeError::Internal(error.to_string()))?;
        let module = self.module_registry.get(&owner).map(|record| record.object);
        let name = self.interner.find(key.name());
        module
            .zip(name)
            .and_then(|(module, name)| self.classes.get(&ClassKey { module, name }).copied())
            .ok_or_else(|| RuntimeError::Internal(format!("attribute invocation class {} is unavailable", key.name())))
    }

    pub(crate) fn attribute_layout_slot_class_ready(&self, dynamic: bool) -> bool {
        self.attribute_frame_class(attribute_slot_class_key(dynamic)).is_ok()
    }

    pub(crate) fn materialize_attribute_layout_slot(
        &mut self,
        application: &AttributeApplicationId,
        key: &str,
        dynamic_type: Option<RuntimeTypeRef>,
    ) -> PhResult<Value> {
        let class = self.attribute_frame_class(attribute_slot_class_key(dynamic_type.is_some()))?;
        if let Some(exact) = dynamic_type
            && crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, exact) != Some(class)
        {
            return Err(RuntimeError::Internal("dynamic layout slot has the wrong nominal type".into()).into());
        }
        let value = Value::obj(self.heap.alloc(Object::AttributeLayoutSlot(Box::new(AttributeLayoutSlotObject {
            class,
            application: application.clone(),
            key: key.into(),
            resolved: std::cell::OnceCell::new(),
        }))));
        if let Some(exact) = dynamic_type {
            self.retain_value_runtime_type(value, exact);
        }
        Ok(value)
    }

    fn attribute_layout_slot(&self, value: Value) -> Result<&AttributeLayoutSlotObject, RuntimeError> {
        match value.as_obj().and_then(|object| self.heap.try_get(object)) {
            Some(Object::AttributeLayoutSlot(slot)) => Ok(slot),
            _ => Err(RuntimeError::Type {
                expected: "layout slot",
                found: value.type_name(),
            }),
        }
    }

    fn resolve_attribute_layout_slot(&self, slot: Value) -> Result<ResolvedHiddenAttributeSlot, RuntimeError> {
        let slot_obj = self.attribute_layout_slot(slot)?;
        if let Some(resolved) = slot_obj.resolved.get().copied() {
            return Ok(resolved);
        }
        let resolved = self.resolve_hidden_attribute_slot(&slot_obj.application, &slot_obj.key)?;
        let _ = slot_obj.resolved.set(resolved);
        Ok(resolved)
    }

    pub(crate) fn attribute_layout_slot_get(&self, slot: Value, receiver: Value) -> PhResult<Value> {
        let resolved = self.resolve_attribute_layout_slot(slot)?;
        let key = &self.attribute_layout_slot(slot)?.key;
        self.read_resolved_hidden_attribute_slot(receiver, resolved)?
            .ok_or_else(|| RuntimeError::NotAllowed(format!("layout slot {:?} read before initialization", key)).into())
    }

    pub(crate) fn attribute_layout_slot_set(&mut self, slot: Value, receiver: Value, value: Value) -> PhResult<Value> {
        self.write_attribute_layout_slot(slot, receiver, value)?;
        Ok(Value::unit())
    }

    pub(crate) fn write_attribute_layout_slot(&mut self, slot: Value, receiver: Value, value: Value) -> Result<(), RuntimeError> {
        let resolved = self.resolve_attribute_layout_slot(slot)?;
        self.write_resolved_hidden_attribute_slot(receiver, resolved, value)
    }

    pub(crate) fn finish_attribute_layout_slot_init(&mut self, slot: Value, receiver: Value, initialized: Value) -> PhResult<()> {
        self.release_hidden_slot_init_for_layout_slot(slot, receiver);
        self.write_attribute_layout_slot(slot, receiver, initialized)?;
        Ok(())
    }

    fn rest_forward_selector_arguments(
        &mut self,
        initiating_selector: Symbol,
        pack: Value,
        rest: &crate::method::RestLayout,
    ) -> Result<(Symbol, Vec<Value>), RuntimeError> {
        let view = self.pack_view_value(pack).ok_or(RuntimeError::Type {
            expected: "Pack",
            found: pack.type_name(),
        })?;
        let positionals = view.positionals();
        let mut labeled = view.labeled_entries();

        // The rest ABI requires declaration-fixed labels first. A Pack is a
        // logical product and may carry labeled entries in another canonical
        // order, so normalize only for the fresh physical send.
        for (index, &fixed) in rest.fixed_labels().iter().enumerate() {
            let Some(actual) = labeled.iter().position(|(candidate, _)| *candidate == fixed) else {
                return Err(RuntimeError::Message("replacement Pack is missing a fixed rest-method label".into()));
            };
            labeled[index..=actual].rotate_right(1);
        }

        let labels = labeled.iter().map(|(label, _)| *label).collect::<Vec<_>>();
        if !rest.accepts(positionals.len(), &labels) {
            return Err(RuntimeError::Message("replacement Pack does not satisfy the selected rest-method layout".into()));
        }

        let (name, _, kind) = crate::method::decode_selector(self.resolve_symbol(initiating_selector));
        if !matches!(kind, crate::method::SignatureKind::Method(_)) {
            return Err(RuntimeError::Internal("rest declaration invocation does not carry a method selector".into()));
        }

        let slot_count = positionals
            .len()
            .checked_add(labeled.len())
            .and_then(|count| u8::try_from(count).ok())
            .ok_or_else(|| RuntimeError::Message("replacement rest Pack exceeds selector arity".into()))?;
        let mut selector_labels = Vec::with_capacity(usize::from(slot_count));
        selector_labels.extend((0..positionals.len()).map(|_| None));
        selector_labels.extend(
            labeled
                .iter()
                .map(|(label, _)| Some(self.resolve_symbol(*label).to_string())),
        );
        let encoded = crate::method::encode_selector(&name, &selector_labels, crate::method::SignatureKind::Method(slot_count));
        let selector = self.interner.intern(&encoded);

        let mut arguments = positionals;
        arguments.extend(labeled.into_iter().map(|(_, value)| value));
        Ok((selector, arguments))
    }

    pub(crate) fn attribute_layout_slot_get_or_init(
        &mut self,
        slot: Value,
        args: crate::method::ArgumentView,
    ) -> VmDriveResult<CallOutcome> {
        let receiver = args.positional(self, 0).ok_or_else(|| RuntimeError::Arity {
            signature: "LayoutSlot.getOrInit",
            expected: 2,
            found: args.physical_arity(),
        })?;
        let initializer = args.positional(self, 1).ok_or_else(|| RuntimeError::Arity {
            signature: "LayoutSlot.getOrInit",
            expected: 2,
            found: args.physical_arity(),
        })?;
        let resolved = self.resolve_attribute_layout_slot(slot)?;
        if let Some(current) = self.read_resolved_hidden_attribute_slot(receiver, resolved)? {
            return Ok(CallOutcome::Returned(current));
        }
        let init_key = self.claim_hidden_slot_init(receiver, resolved)?;
        let receiver_idx = args.receiver_index();
        let callback_floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        let caller_auth = args.caller_authority();
        let source_range = SourceRange::default();
        self.stack[receiver_idx] = initializer;
        self.stack.truncate(receiver_idx + 1);
        let id = self.control_stack.push(
            owner,
            receiver_idx,
            callback_floor,
            caller_auth,
            source_range,
            crate::vm::control::ControlDestination::StackOperand { target_index: receiver_idx },
            crate::vm::control::ControlPhase::AttributeLayoutSlotInit { slot, receiver },
        );
        let layout = crate::method::InvocationLayout::ordinary(0, Box::new([]));
        let view = crate::method::ArgumentView::from_layout(receiver_idx, layout, caller_auth.0, caller_auth.1);
        match self.activate_function(initializer, view, source_range) {
            Err(error) => {
                self.discard_control(id);
                self.release_hidden_slot_init_claim(init_key);
                Err(error)
            }
            Ok(CallOutcome::Returned(initialized)) => {
                self.discard_control(id);
                self.finish_attribute_layout_slot_init(slot, receiver, initialized)?;
                Ok(CallOutcome::Returned(initialized))
            }
            Ok(CallOutcome::SwitchedFiber) => Ok(CallOutcome::SwitchedFiber),
            Ok(CallOutcome::EnteredFrame | CallOutcome::EnteredControl) => Ok(CallOutcome::EnteredControl),
        }
    }

    fn attribute_invocation(&self, value: Value) -> Result<&AttributeInvocationObject, RuntimeError> {
        match value.as_obj().and_then(|object| self.heap.try_get(object)) {
            Some(Object::AttributeInvocation(invocation)) => Ok(invocation),
            _ => Err(RuntimeError::Type {
                expected: "attribute invocation",
                found: value.type_name(),
            }),
        }
    }

    fn dynamic_attribute_invocation(&self, value: Value) -> Result<&AttributeInvocationObject, RuntimeError> {
        let invocation = self.attribute_invocation(value)?;
        if invocation.tier != crate::compiler::attribute_plan::MediationTier::Dynamic {
            return Err(RuntimeError::Type {
                expected: "DeclarationInvocation",
                found: value.type_name(),
            });
        }
        Ok(invocation)
    }

    pub(crate) fn attribute_invocation_receiver(&self, value: Value) -> PhResult<Value> {
        let invocation = self.attribute_invocation(value)?;
        if invocation.tier == crate::compiler::attribute_plan::MediationTier::Dynamic {
            return Err(RuntimeError::NotAllowed("DeclarationInvocation does not expose the hidden target receiver".into()).into());
        }
        Ok(invocation.call.receiver)
    }

    pub(crate) fn attribute_invocation_arguments(&self, value: Value) -> PhResult<Value> {
        self.attribute_invocation(value)?
            .exposed_arguments
            .ok_or_else(|| RuntimeError::Internal("attribute invocation has no exposed argument value".into()).into())
    }

    pub(crate) fn attribute_invocation_selector(&mut self, value: Value) -> PhResult<Value> {
        let selector = self.dynamic_attribute_invocation(value)?.call.selector;
        self.selector_value(selector).map_err(Into::into)
    }

    pub(crate) fn attribute_invocation_type_arguments(&mut self, value: Value) -> PhResult<Value> {
        let invocation = self.dynamic_attribute_invocation(value)?;
        let type_arguments = invocation
            .call
            .dynamic
            .as_ref()
            .ok_or_else(|| RuntimeError::Internal("dynamic attribute call has no type argument evidence".into()))?
            .type_arguments
            .clone();
        let roots = self.stack.len();
        self.stack.push(value);
        let result = (|| -> PhResult<Value> {
            let mut generics = Vec::with_capacity(type_arguments.len());
            for &argument in &type_arguments {
                let descriptor = crate::typing::descriptor_materialize::reify_runtime_type(self, argument)
                    .map_err(|error| RuntimeError::Message(format!("attribute invocation type argument cannot be reified: {error:?}")))?;
                self.stack.push(descriptor);
                generics.push(descriptor);
            }
            crate::product::finish_pack_value(self, generics, Vec::new()).map_err(Into::into)
        })();
        self.truncate_native_roots(roots);
        result
    }

    pub(crate) fn resume_attribute_implementation(&mut self, receiver_index: usize, value: Value, replacement: Option<Value>) -> VmDriveResult<CallOutcome> {
        let invocation = self.attribute_invocation(value)?;
        let is_dynamic = invocation.tier == crate::compiler::attribute_plan::MediationTier::Dynamic;
        let call = Arc::clone(&invocation.call);
        let (cursor, frame, replacement_type) = invocation
            .continuation
            .ok_or_else(|| RuntimeError::NotAllowed("a provided body has no attribute continuation".into()))?;
        let arguments = match replacement {
            None => Arc::clone(&invocation.arguments),
            Some(replacement) => {
                let expected = replacement_type.ok_or_else(|| RuntimeError::NotAllowed("a getter continuation takes no arguments".into()))?;
                let module = self.heap.method(call.method).origin.module.map(|module| self.heap.module(module).id.clone());
                let membership = crate::typing::membership::reflected_value_membership_with_viewer(self, replacement, expected, module.as_ref());
                if membership != crate::typing::membership::ReflectedMembership::Member {
                    return Err(RuntimeError::Message("replacement does not satisfy the selected attribute invocation's argument type".into()).into());
                }
                match frame {
                    WrapperFrame::Callable if self.heap.method(call.method).signature.rest.is_some() => Arc::from([replacement]),
                    WrapperFrame::Callable => {
                        let unpacked = self.selector_pack_arguments(call.selector, replacement)?;
                        if is_dynamic && let Some(dynamic) = call.dynamic.as_ref() {
                            if unpacked.len() != dynamic.argument_types.len() {
                                return Err(RuntimeError::Message("replacement arguments have the wrong declaration invocation shape".into()).into());
                            }
                            for (&arg, expected_arg) in unpacked.iter().zip(dynamic.argument_types.iter()) {
                                if let Some(expected_arg) = *expected_arg {
                                    self.check_interception_value(arg, expected_arg)?;
                                }
                            }
                        }
                        Arc::from(unpacked)
                    }
                    WrapperFrame::Setter => Arc::from([replacement]),
                    WrapperFrame::Getter => unreachable!("getter was rejected above"),
                }
            }
        };
        self.enter_attribute_implementation(receiver_index, call, arguments, cursor, None)
    }

    pub(crate) fn forward_attribute_declaration(
        &mut self,
        receiver_index: usize,
        value: Value,
        target: Value,
        replacement: Option<Value>,
        authority: (Option<ClassId>, crate::method::RuntimeAccessOrigin),
    ) -> VmDriveResult<CallOutcome> {
        let invocation = self.dynamic_attribute_invocation(value)?;
        let call = Arc::clone(&invocation.call);
        let original_arguments = Arc::clone(&invocation.arguments);
        let dynamic = call
            .dynamic
            .as_ref()
            .ok_or_else(|| RuntimeError::Internal("dynamic attribute call has no accepted call evidence".into()))?;
        let surface = dynamic.surface;
        let arm_pack = dynamic.arm_pack;
        let site_pack = dynamic.site_pack;
        let site_result = dynamic.site_result;
        let type_arguments = dynamic.type_arguments.to_vec();
        let argument_types = dynamic.argument_types.clone();

        self.check_interception_value(target, surface)?;
        let rest_layout = self.heap.method(call.method).signature.rest.clone();
        let (forward_selector, arguments) = match replacement {
            None => match rest_layout.as_ref() {
                Some(rest) => {
                    let [pack] = original_arguments.as_ref() else {
                        return Err(RuntimeError::Internal("rest declaration invocation did not retain one logical argument Pack".into()).into());
                    };
                    self.rest_forward_selector_arguments(call.selector, *pack, rest)?
                }
                None => (call.selector, original_arguments.to_vec()),
            },
            Some(pack) => {
                let module = self.heap.method(call.method).origin.module.map(|module| self.heap.module(module).id.clone());
                let membership = crate::typing::membership::reflected_value_membership_with_viewer(self, pack, arm_pack, module.as_ref());
                if membership != crate::typing::membership::ReflectedMembership::Member {
                    return Err(RuntimeError::Message("replacement does not satisfy the selected attribute invocation's argument type".into()).into());
                }

                match rest_layout.as_ref() {
                    Some(rest) => self.rest_forward_selector_arguments(call.selector, pack, rest)?,
                    None => {
                        let unpacked = self.selector_pack_arguments(call.selector, pack)?;
                        if unpacked.len() != argument_types.len() {
                            return Err(RuntimeError::Message("replacement arguments have the wrong declaration invocation shape".into()).into());
                        }
                        for (&arg, expected_arg) in unpacked.iter().zip(argument_types.iter()) {
                            if let Some(expected_arg) = *expected_arg {
                                self.check_interception_value(arg, expected_arg)?;
                            }
                        }
                        (call.selector, unpacked)
                    }
                }
            }
        };

        self.stack.truncate(receiver_index);
        self.stack.push(target);
        self.stack.extend_from_slice(&arguments);
        let resolved = self.resolve_interception_target(
            target,
            forward_selector,
            &arguments,
            super::interception::GenericSupply::AttributeForward {
                arguments: type_arguments,
                recipes: Arc::clone(&call.forward_recipes),
                type_environment: call.type_environment,
                conformance_environment: call.conformance_environment,
            },
            authority.0,
            authority.1,
            "DeclarationInvocation.forward",
        )?;
        let expected = resolved
            .instantiated
            .result_type
            .ok_or_else(|| RuntimeError::Message("forwarded declaration arm has no published result type".into()))?;
        let target_result = CheckedReturnBoundary {
            selector: forward_selector,
            expected,
            viewer_module: self.heap.method(resolved.arm).origin.module,
        };
        let invocation_result = CheckedReturnBoundary {
            selector: call.selector,
            expected: dynamic.result_type,
            viewer_module: self.heap.method(call.method).origin.module,
        };
        let layout = self.invocation_layout_for_selector(forward_selector, arguments.len())?;
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        let control = self.control_stack.push(
            owner,
            receiver_index,
            self.frames.len(),
            authority,
            call.source_range,
            crate::vm::control::ControlDestination::StackOperand { target_index: receiver_index },
            crate::vm::control::ControlPhase::AttributeForwardResult { target_result, invocation_result },
        );
        let outcome = if self.heap.method(resolved.arm).attribute_chain.is_some() {
            self.call_selected_method_at_site(
                &target,
                resolved.arm,
                arguments.len(),
                forward_selector,
                Some(layout),
                call.source_range,
                authority,
                resolved.instantiated.environment,
                resolved.conformance_environment,
                Some(crate::chunk::ExecutableSendSite::Proven {
                    caller_surface: Some(RuntimeTypeRecipe::Closed(surface)),
                    caller_contract: Some(crate::chunk::ProvenCallSiteSpec {
                        arguments: RuntimeTypeRecipe::Closed(site_pack),
                        result: RuntimeTypeRecipe::Closed(site_result),
                    }),
                }),
                Some(super::send::SelectedSend {
                    binding: &resolved.binding,
                    world: Some(&resolved.world),
                }),
            )
            .map(|()| CallOutcome::EnteredFrame)
        } else {
            let view = crate::method::ArgumentView::from_layout(receiver_index, layout, authority.0, authority.1);
            self.activate_captured_method_as_with_environment(
                target,
                resolved.arm,
                view,
                call.source_range,
                resolved.instantiated.environment,
                resolved.conformance_environment,
            )
        };
        match outcome {
            Err(error) => {
                self.discard_control(control);
                Err(error)
            }
            Ok(CallOutcome::Returned(value)) => {
                self.discard_control(control);
                Ok(CallOutcome::Returned(self.check_attribute_forward_result(target_result, invocation_result, value)?))
            }
            Ok(CallOutcome::SwitchedFiber) => Ok(CallOutcome::SwitchedFiber),
            Ok(CallOutcome::EnteredFrame | CallOutcome::EnteredControl) => Ok(CallOutcome::EnteredControl),
        }
    }

    pub(super) fn check_attribute_forward_result(
        &mut self,
        target_result: CheckedReturnBoundary,
        invocation_result: CheckedReturnBoundary,
        value: Value,
    ) -> PhResult<Value> {
        let value = self.check_checked_return_boundary(target_result, value)?;
        self.check_checked_return_boundary(invocation_result, value)
    }

    fn extract_dynamic_layout_slot_key(
        &mut self,
        slot: Value,
        application: &AttributeApplicationId,
    ) -> Result<(Symbol, RuntimeTypeRef), RuntimeError> {
        let stored = self.attribute_layout_slot(slot)?;
        if stored.class != self.attribute_frame_class(telos_native_meta::UniverseKey::DynamicLayoutSlot)? {
            return Err(RuntimeError::Type {
                expected: "DynamicLayoutSlot",
                found: slot.type_name(),
            });
        }
        if &stored.application != application {
            return Err(RuntimeError::NotAllowed("dynamic layout slot was not issued to this attribute application".into()));
        }
        let key = stored.key.clone();
        let slot_type = crate::typing::reify::runtime_type_of_value(self, slot);
        let expected_type = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, slot_type)
            .and_then(|args| args.get(1).copied())
            .ok_or_else(|| RuntimeError::Internal("dynamic layout slot has no retained logical type".into()))?;
        Ok((self.interner.intern(&key), expected_type))
    }

    pub(crate) fn attribute_invocation_layout_get(&mut self, value: Value, slot: Value) -> PhResult<Value> {
        let invocation = self.dynamic_attribute_invocation(value)?;
        let target_receiver = invocation.call.receiver;
        let application = invocation
            .application
            .clone()
            .ok_or_else(|| RuntimeError::Internal("DeclarationInvocation has no attribute application identity".into()))?;
        let (key_symbol, expected_type) = self.extract_dynamic_layout_slot_key(slot, &application)?;
        let key_str = self.resolve_symbol(key_symbol).to_owned();
        let stored = self
            .read_hidden_attribute_slot(target_receiver, &application, &key_str)?
            .ok_or_else(|| RuntimeError::Message(format!("attribute hidden slot :{key_str} is not initialized")))?;
        self.check_interception_value(stored, expected_type)?;
        Ok(stored)
    }

    pub(crate) fn attribute_invocation_layout_set(&mut self, value: Value, slot: Value, new_value: Value) -> PhResult<Value> {
        let invocation = self.dynamic_attribute_invocation(value)?;
        let target_receiver = invocation.call.receiver;
        let application = invocation
            .application
            .clone()
            .ok_or_else(|| RuntimeError::Internal("DeclarationInvocation has no attribute application identity".into()))?;
        let (key_symbol, expected_type) = self.extract_dynamic_layout_slot_key(slot, &application)?;
        let root_depth = self.temp_root_depth();
        self.push_temp_root(value);
        self.push_temp_root(slot);
        self.push_temp_root(new_value);
        let result = (|| -> PhResult<Value> {
            self.check_interception_value(new_value, expected_type)?;
            let key_str = self.resolve_symbol(key_symbol).to_owned();
            self.write_hidden_attribute_slot(target_receiver, &application, &key_str, new_value)?;
            Ok(self.unit_value())
        })();
        self.truncate_temp_roots(root_depth);
        result
    }

    pub(crate) fn attribute_invocation_layout_get_or_init(
        &mut self,
        receiver_index: usize,
        value: Value,
        slot: Value,
        initializer: Value,
    ) -> VmDriveResult<CallOutcome> {
        let invocation = self.dynamic_attribute_invocation(value)?;
        let target_receiver = invocation.call.receiver;
        let application = invocation
            .application
            .clone()
            .ok_or_else(|| RuntimeError::Internal("DeclarationInvocation has no attribute application identity".into()))?;
        let (key_symbol, expected_type) = self.extract_dynamic_layout_slot_key(slot, &application)?;
        let key_str = self.resolve_symbol(key_symbol).to_owned();
        let resolved = self.resolve_hidden_attribute_slot(&application, &key_str)?;
        if let Some(stored) = self.read_resolved_hidden_attribute_slot(target_receiver, resolved)? {
            self.check_interception_value(stored, expected_type)?;
            return Ok(CallOutcome::Returned(stored));
        }
        let init_key = self.claim_hidden_slot_init(target_receiver, resolved)?;

        let authority = self.current_native_caller_authority();
        let floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        let source_range = SourceRange::default();
        self.stack.truncate(receiver_index);
        let id = self.control_stack.push(
            owner,
            receiver_index,
            floor,
            authority,
            source_range,
            super::control::ControlDestination::StackOperand { target_index: receiver_index },
            super::control::ControlPhase::AttributeHiddenSlotInit {
                receiver: target_receiver,
                application: application.clone(),
                key: key_symbol,
                expected_type: Some(expected_type),
            },
        );
        match self.enter_callable_activation(initializer, &[], source_range) {
            Err(error) => {
                self.discard_control(id);
                self.release_hidden_slot_init_claim(init_key);
                Err(error)
            }
            Ok(CallOutcome::Returned(initialized)) => {
                self.discard_control(id);
                self.finish_attribute_hidden_slot_init(target_receiver, &application, key_symbol, Some(expected_type), initialized)?;
                Ok(CallOutcome::Returned(initialized))
            }
            Ok(CallOutcome::SwitchedFiber) => Ok(CallOutcome::SwitchedFiber),
            Ok(CallOutcome::EnteredFrame | CallOutcome::EnteredControl) => Ok(CallOutcome::EnteredControl),
        }
    }

    pub(super) fn finish_attribute_hidden_slot_init(
        &mut self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: Symbol,
        expected_type: Option<RuntimeTypeRef>,
        initialized: Value,
    ) -> PhResult<()> {
        let key_str = self.resolve_symbol(key).to_owned();
        self.release_hidden_slot_init_for_application(receiver, application, &key_str);
        let root_depth = self.temp_root_depth();
        self.push_temp_root(receiver);
        self.push_temp_root(initialized);
        let result = (|| -> PhResult<()> {
            if let Some(expected) = expected_type {
                self.check_interception_value(initialized, expected)?;
            }
            self.write_hidden_attribute_slot(receiver, application, &key_str, initialized)?;
            Ok(())
        })();
        self.truncate_temp_roots(root_depth);
        result
    }

    pub(crate) fn clear_control_stack_revoking_cells(&mut self) {
        let cells: Vec<ObjRef> = self
            .control_stack
            .records
            .iter()
            .filter_map(|control| match &control.phase {
                crate::vm::control::ControlPhase::RepresentationRead { cell }
                | crate::vm::control::ControlPhase::RepresentationWrite { cell, .. } => Some(*cell),
                _ => None,
            })
            .collect();
        for cell in cells {
            self.revoke_storage_cell(cell);
        }
        self.initializing_hidden_slots.clear();
        self.control_stack.clear();
    }

    pub(crate) fn register_storage_representation(
        &mut self,
        module: ObjRef,
        spec: Arc<AttributeRepresentationLoweringSpec>,
    ) -> PhResult<RuntimeRepresentationId> {
        if let Some(existing) = self.storage_representations.id_for_storage(&spec.storage) {
            return Ok(existing);
        }
        Ok(self.storage_representations.insert(module, spec, None))
    }

    fn resolve_representation_execution(
        &mut self,
        rep_id: RuntimeRepresentationId,
        kind: RepresentationWitnessKind,
        owner_type: Option<RuntimeTypeRef>,
    ) -> PhResult<ResolvedRepresentationExecution> {
        let installed = self
            .storage_representations
            .get(rep_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("unknown storage representation id".into()))?;
        let representation = match installed.representation {
            Some(rep) => rep,
            None => {
                let depth = self.temp_root_depth();
                let rep_res = self.materialize_runtime_descriptor(&installed.spec.representation, &installed.spec.storage);
                self.truncate_temp_roots(depth);
                let rep = rep_res?;
                self.storage_representations.set_representation(rep_id, rep);
                rep
            }
        };
        let (frame_type_env, frame_conf_env) = self
            .frames
            .last()
            .map(|frame| (frame.type_environment, frame.conformance_environment))
            .unwrap_or((RuntimeTypeEnvironmentId::EMPTY, RuntimeConformanceEnvironmentId::EMPTY));
        let type_env = match owner_type {
            Some(ty) => self.type_env_for_runtime_type(ty, frame_type_env),
            None => frame_type_env,
        };
        let exact_physical = self.instantiate_in_environment(installed.spec.physical_type, type_env)?;
        let witness_spec = match kind {
            RepresentationWitnessKind::Initialize => &installed.spec.initialize_witness,
            RepresentationWitnessKind::Read => &installed.spec.read_witness,
            RepresentationWitnessKind::Write => &installed.spec.write_witness,
        };
        let capture = self.capture_dispatch_world();
        let witness = self
            .materialize_single_conformance_slot_against(&witness_spec.recipe, type_env, frame_conf_env, &capture)?
            .ok_or_else(|| RuntimeError::Internal("storage representation witness missing from conformance environment".into()))?;
        let MethodKind::Closure(closure) = self.heap.method(witness.method).kind else {
            return Err(RuntimeError::Internal("storage representation witness must be a source closure".into()).into());
        };
        self.ensure_method_semantics(witness.method)?;
        Ok(ResolvedRepresentationExecution {
            storage: installed.spec.storage.clone(),
            representation,
            exact_physical,
            closure,
            witness_type_env: witness.type_environment,
            witness_conf_env: witness.conformance_environment,
        })
    }

    pub(crate) fn finish_representation_initialize(
        &mut self,
        target: crate::vm::control::RepresentationInitTarget,
        exact_physical: RuntimeTypeRef,
        physical_value: Value,
    ) -> PhResult<()> {
        if !self.value_has_exact_type(physical_value, exact_physical) {
            return Err(RuntimeError::Type {
                expected: "StorageRepresentation::Physical",
                found: physical_value.type_name(),
            }
            .into());
        }
        match target {
            crate::vm::control::RepresentationInitTarget::InstanceField { owner, slot } => {
                let instance = self.heap.instance_mut(owner);
                let idx = slot as usize;
                if idx >= instance.slots.len() {
                    return Err(RuntimeError::Internal(format!("represented field slot {slot} out of bounds")).into());
                }
                instance.slots[idx] = physical_value;
            }
            crate::vm::control::RepresentationInitTarget::StaticField { class, slot } => {
                let class_obj = self.heap.class_mut(class);
                let idx = slot as usize;
                if idx >= class_obj.static_slots.len() {
                    return Err(RuntimeError::Internal(format!("represented static slot {slot} out of bounds")).into());
                }
                class_obj.static_slots[idx] = physical_value;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start_represented_class_field_read(
        &mut self,
        receiver: Value,
        target_owner: ObjRef,
        is_static: bool,
        slot: u16,
        rep_id: RuntimeRepresentationId,
        target_index: usize,
        source_range: SourceRange,
        name_hint: Option<Symbol>,
    ) -> VmDriveResult<()> {
        let raw = if is_static {
            self.heap.class(target_owner).static_slots.get(slot as usize).copied().unwrap_or(Value::nil())
        } else {
            self.heap.instance(target_owner).slots.get(slot as usize).copied().unwrap_or(Value::nil())
        };
        if raw.is_uninitialized_binding() {
            let name = name_hint
                .map(|sym| self.resolve_symbol(sym).to_string())
                .unwrap_or_else(|| format!("slot#{slot}"));
            return Err(RuntimeError::UninitializedField { name }.into());
        }
        let owner_type = (!is_static).then(|| crate::typing::reify::runtime_type_of_value(self, receiver));
        let resolved = self.resolve_representation_execution(rep_id, RepresentationWitnessKind::Read, owner_type)?;
        let callback_token = crate::frame::FrameToken {
            frame_index: self.frames.len(),
            generation: self.next_frame_generation,
        };
        let locator = if is_static {
            StorageLocator::StaticField { class: target_owner, slot }
        } else {
            StorageLocator::InstanceField { owner: target_owner, slot }
        };
        let cell_val = self.mint_storage_cell(
            callback_token,
            resolved.storage,
            resolved.representation,
            resolved.exact_physical,
            locator,
            CellAccess::LoadOnly,
        )?;
        let cell_obj = cell_val.as_obj().ok_or_else(|| RuntimeError::Internal("minted StorageCell is not an object".into()))?;
        let authority = self.current_caller_authority();
        let floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        self.control_stack.push(
            owner,
            target_index,
            floor,
            authority,
            source_range,
            crate::vm::control::ControlDestination::StackOperand { target_index },
            crate::vm::control::ControlPhase::RepresentationRead { cell: cell_obj },
        );
        self.stack.truncate(target_index);
        self.stack.push(resolved.representation);
        self.stack.push(cell_val);
        self.activate_method_closure(
            resolved.representation,
            resolved.closure,
            target_index,
            source_range,
            resolved.witness_type_env,
            resolved.witness_conf_env,
            None,
        )?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start_represented_class_field_write(
        &mut self,
        receiver: Value,
        target_owner: ObjRef,
        is_static: bool,
        slot: u16,
        rep_id: RuntimeRepresentationId,
        value_to_assign: Value,
        target_index: usize,
        source_range: SourceRange,
    ) -> VmDriveResult<()> {
        let (raw, is_immutable) = if is_static {
            let class_obj = self.heap.class(target_owner);
            let raw = class_obj.static_slots.get(slot as usize).copied().unwrap_or(Value::nil());
            (raw, class_obj.immutable_static_slots.contains(&slot))
        } else {
            let instance = self.heap.instance(target_owner);
            let raw = instance.slots.get(slot as usize).copied().unwrap_or(Value::nil());
            let immutable = self.heap.class(instance.class).immutable_instance_slots.contains(&slot);
            (raw, immutable)
        };
        let root_depth = self.temp_root_depth();
        self.push_temp_root(receiver);
        self.push_temp_root(value_to_assign);
        let result = (|| -> VmDriveResult<()> {
            let owner_type = (!is_static).then(|| crate::typing::reify::runtime_type_of_value(self, receiver));
            let authority = self.current_caller_authority();
            let floor = self.frames.len();
            let owner = self.frames.last().and_then(|frame| frame.home_frame_token);

            if raw.is_uninitialized_binding() {
                let resolved = self.resolve_representation_execution(rep_id, RepresentationWitnessKind::Initialize, owner_type)?;
                let target = if is_static {
                    crate::vm::control::RepresentationInitTarget::StaticField { class: target_owner, slot }
                } else {
                    crate::vm::control::RepresentationInitTarget::InstanceField { owner: target_owner, slot }
                };
                self.control_stack.push(
                    owner,
                    target_index,
                    floor,
                    authority,
                    source_range,
                    crate::vm::control::ControlDestination::StackOperand { target_index },
                    crate::vm::control::ControlPhase::RepresentationInitialize {
                        target,
                        receiver,
                        value_to_assign,
                        exact_physical: resolved.exact_physical,
                    },
                );
                self.stack.truncate(target_index);
                self.stack.push(resolved.representation);
                self.stack.push(value_to_assign);
                self.activate_method_closure(
                    resolved.representation,
                    resolved.closure,
                    target_index,
                    source_range,
                    resolved.witness_type_env,
                    resolved.witness_conf_env,
                    None,
                )?;
                return Ok(());
            }

            if is_immutable {
                return Err(RuntimeError::NotAllowed("cannot assign to already-initialized immutable represented field".into()).into());
            }
            let resolved = self.resolve_representation_execution(rep_id, RepresentationWitnessKind::Write, owner_type)?;
            let callback_token = crate::frame::FrameToken {
                frame_index: self.frames.len(),
                generation: self.next_frame_generation,
            };
            let locator = if is_static {
                StorageLocator::StaticField { class: target_owner, slot }
            } else {
                StorageLocator::InstanceField { owner: target_owner, slot }
            };
            let cell_val = self.mint_storage_cell(
                callback_token,
                resolved.storage,
                resolved.representation,
                resolved.exact_physical,
                locator,
                CellAccess::LoadStore,
            )?;
            let cell_obj = cell_val.as_obj().ok_or_else(|| RuntimeError::Internal("minted StorageCell is not an object".into()))?;
            self.control_stack.push(
                owner,
                target_index,
                floor,
                authority,
                source_range,
                crate::vm::control::ControlDestination::StackOperand { target_index },
                crate::vm::control::ControlPhase::RepresentationWrite {
                    cell: cell_obj,
                    assigned_value: value_to_assign,
                },
            );
            self.stack.truncate(target_index);
            self.stack.push(resolved.representation);
            self.stack.push(cell_val);
            self.stack.push(value_to_assign);
            self.activate_method_closure(
                resolved.representation,
                resolved.closure,
                target_index,
                source_range,
                resolved.witness_type_env,
                resolved.witness_conf_env,
                None,
            )?;
            Ok(())
        })();
        self.truncate_temp_roots(root_depth);
        result
    }

    pub(crate) fn compose_represented_data_layout(
        &mut self,
        owner: &DeclarationId,
        logical_layout: &crate::product::ProductLayoutSpec,
        component_slots: Option<&[u32]>,
        exact_type: Option<RuntimeTypeRef>,
    ) -> Result<(crate::product::ProductLayoutId, Option<Box<[Option<(RuntimeRepresentationId, RuntimeTypeRef)>]>>), RuntimeError> {
        let component_count = logical_layout.components.len();
        let type_env = match exact_type {
            Some(ty) => self.type_env_for_runtime_type(ty, RuntimeTypeEnvironmentId::EMPTY),
            None => RuntimeTypeEnvironmentId::EMPTY,
        };
        let mut overrides = Vec::new();
        let mut represented_slots = vec![None; component_count];
        for component_ordinal in 0..component_count {
            let Some(rep_id) = self.storage_representations.id_for_data_component(owner, component_ordinal as u32) else {
                continue;
            };
            let physical_recipe = self
                .storage_representations
                .get(rep_id)
                .ok_or_else(|| RuntimeError::Internal("unknown data component representation".into()))?
                .spec
                .physical_type;
            let exact_physical = self.instantiate_in_environment(physical_recipe, type_env)?;
            let product_slot = component_slots
                .and_then(|slots| slots.get(component_ordinal).copied())
                .unwrap_or(component_ordinal as u32);
            overrides.push((product_slot, exact_physical));
            let slot_idx = product_slot as usize;
            if slot_idx < represented_slots.len() {
                represented_slots[slot_idx] = Some((rep_id, exact_physical));
            }
        }
        if overrides.is_empty() {
            let layout = logical_layout.build_layout().map_err(|error| RuntimeError::Internal(error.into()))?;
            return Ok((self.heap.product_layouts.register(layout), None));
        }
        let physical_layout_spec = self
            .compose_product_layout_with_physical_type_overrides(logical_layout, overrides)
            .map_err(|error| RuntimeError::Internal(error.into()))?;
        let physical_layout = physical_layout_spec
            .build_layout()
            .map_err(|error| RuntimeError::Internal(error.into()))?;
        Ok((self.heap.product_layouts.register(physical_layout), Some(represented_slots.into_boxed_slice())))
    }

    pub(crate) fn map_data_arguments_to_slots(
        &self,
        descriptor_id: crate::data::RuntimeDataDescriptorId,
        argument_to_component: &[u32],
        arguments: Vec<Value>,
    ) -> Result<Vec<Value>, RuntimeError> {
        if arguments.len() != argument_to_component.len() {
            return Err(RuntimeError::Internal("data argument mapping arity mismatch".into()));
        }
        let desc = self
            .data_registry
            .descriptor(descriptor_id)
            .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
        let layout = self
            .heap
            .product_layouts
            .get(desc.layout)
            .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;
        if arguments.len() != layout.components.len() {
            return Err(RuntimeError::Internal("data component count does not match layout".into()));
        }
        let mut slot_values = vec![Value::nil(); arguments.len()];
        let mut seen = vec![false; arguments.len()];
        for (argument, &index) in arguments.into_iter().zip(argument_to_component.iter()) {
            let slot = index as usize;
            if slot >= slot_values.len() || seen[slot] {
                return Err(RuntimeError::Internal("invalid data argument mapping".into()));
            }
            seen[slot] = true;
            slot_values[slot] = argument;
        }
        Ok(slot_values)
    }

    pub(crate) fn activate_represented_data_component_init(
        &mut self,
        descriptor_id: crate::data::RuntimeDataDescriptorId,
        rep_id: RuntimeRepresentationId,
        logical_value: Value,
        receiver_index: usize,
        source_range: SourceRange,
    ) -> VmDriveResult<()> {
        let exact_type = self
            .data_registry
            .descriptor(descriptor_id)
            .and_then(|desc| desc.exact_type);
        let resolved = self.resolve_representation_execution(rep_id, RepresentationWitnessKind::Initialize, exact_type)?;
        self.stack.truncate(receiver_index);
        self.stack.push(resolved.representation);
        self.stack.push(logical_value);
        self.activate_method_closure(
            resolved.representation,
            resolved.closure,
            receiver_index,
            source_range,
            resolved.witness_type_env,
            resolved.witness_conf_env,
            None,
        )?;
        Ok(())
    }

    pub(crate) fn start_represented_data_build(
        &mut self,
        descriptor_id: crate::data::RuntimeDataDescriptorId,
        slot_values: Vec<Value>,
        represented_slots: &[Option<(RuntimeRepresentationId, RuntimeTypeRef)>],
        target_index: usize,
        source_range: SourceRange,
    ) -> VmDriveResult<()> {
        let desc = self
            .data_registry
            .descriptor(descriptor_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
        let mut pending = VecDeque::new();
        for (slot, entry) in represented_slots.iter().enumerate() {
            if let Some((rep_id, exact_physical)) = entry {
                pending.push_back((slot, *rep_id, *exact_physical, slot_values[slot]));
            }
        }
        let Some((first_slot, first_rep, first_exact, first_logical)) = pending.pop_front() else {
            let value = self.construct_data_value_from_physical_slots(descriptor_id, slot_values)?;
            self.stack.truncate(target_index);
            self.stack.push(value);
            return Ok(());
        };
        let authority = self.current_caller_authority();
        let floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        self.control_stack.push(
            owner,
            target_index,
            floor,
            authority,
            source_range,
            crate::vm::control::ControlDestination::StackOperand { target_index },
            crate::vm::control::ControlPhase::RepresentedDataBuild {
                descriptor: descriptor_id,
                behavior_class: desc.behavior_class,
                slot_values,
                pending,
                active_slot: first_slot,
                active_exact_physical: first_exact,
                source_range,
            },
        );
        self.activate_represented_data_component_init(descriptor_id, first_rep, first_logical, target_index, source_range)
    }

    pub(crate) fn construct_data_value_from_physical_slots(
        &mut self,
        descriptor_id: crate::data::RuntimeDataDescriptorId,
        slot_values: Vec<Value>,
    ) -> Result<Value, RuntimeError> {
        let desc = self
            .data_registry
            .descriptor(descriptor_id)
            .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
        let layout = self
            .heap
            .product_layouts
            .get(desc.layout)
            .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;
        if layout.is_nullary() {
            return Ok(Value::data_singleton(descriptor_id));
        }
        let storage = crate::product::ProductStorage::from_values(desc.layout, layout, &slot_values).map_err(|e| RuntimeError::Internal(e.into()))?;
        let data_obj = crate::heap::DataObject::new(descriptor_id, storage);
        Ok(Value::obj(self.heap.alloc(Object::Data(Box::new(data_obj)))))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start_represented_data_slot_read(
        &mut self,
        data_obj: ObjRef,
        descriptor_id: crate::data::RuntimeDataDescriptorId,
        layout: crate::product::ProductLayoutId,
        product_slot: u32,
        rep_id: RuntimeRepresentationId,
        _exact_physical: RuntimeTypeRef,
        target_index: usize,
        source_range: SourceRange,
    ) -> VmDriveResult<()> {
        let exact_type = self
            .data_registry
            .descriptor(descriptor_id)
            .and_then(|desc| desc.exact_type);
        let resolved = self.resolve_representation_execution(rep_id, RepresentationWitnessKind::Read, exact_type)?;
        let AttributeStorageId::DataComponent(component) = &resolved.storage else {
            return Err(RuntimeError::Internal("data slot representation has non-component storage identity".into()).into());
        };
        let component = component.clone();
        let callback_token = crate::frame::FrameToken {
            frame_index: self.frames.len(),
            generation: self.next_frame_generation,
        };
        let cell_val = self.mint_storage_cell(
            callback_token,
            resolved.storage,
            resolved.representation,
            resolved.exact_physical,
            StorageLocator::DataComponent {
                owner: data_obj,
                component,
                layout,
                physical_slot: product_slot,
            },
            CellAccess::LoadOnly,
        )?;
        let cell_obj = cell_val.as_obj().ok_or_else(|| RuntimeError::Internal("minted StorageCell is not an object".into()))?;
        let authority = self.current_caller_authority();
        let floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        self.control_stack.push(
            owner,
            target_index,
            floor,
            authority,
            source_range,
            crate::vm::control::ControlDestination::StackOperand { target_index },
            crate::vm::control::ControlPhase::RepresentationRead { cell: cell_obj },
        );
        self.stack.truncate(target_index);
        self.stack.push(resolved.representation);
        self.stack.push(cell_val);
        self.activate_method_closure(
            resolved.representation,
            resolved.closure,
            target_index,
            source_range,
            resolved.witness_type_env,
            resolved.witness_conf_env,
            None,
        )?;
        Ok(())
    }

    pub(crate) fn drive_read_data_product_slot(&mut self, data_obj: ObjRef, product_slot: u32) -> VmDriveResult<Value> {
        let (descriptor_id, layout_id, rep_entry) = {
            let Object::Data(data) = self.heap.get(data_obj) else {
                return Err(RuntimeError::Internal("expected DataObject for product slot read".into()).into());
            };
            let desc = self
                .data_registry
                .descriptor(data.descriptor)
                .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
            let rep_entry = desc
                .represented_slots
                .as_ref()
                .and_then(|slots| slots.get(product_slot as usize).copied().flatten());
            let Some(entry) = rep_entry else {
                let layout = self
                    .heap
                    .product_layouts
                    .get(desc.layout)
                    .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;
                return data
                    .storage
                    .load_component(layout, product_slot)
                    .map_err(|e| RuntimeError::Internal(e.into()).into());
            };
            (data.descriptor, desc.layout, entry)
        };
        let base_frames = self.frames.len();
        let stack_base = self.stack.len();
        let control_before = self.control_stack.records.len();
        self.start_represented_data_slot_read(
            data_obj,
            descriptor_id,
            layout_id,
            product_slot,
            rep_entry.0,
            rep_entry.1,
            stack_base,
            SourceRange::default(),
        )?;
        let cell_obj = match self.control_stack.top() {
            Some(top) => match &top.phase {
                crate::vm::control::ControlPhase::RepresentationRead { cell } => Some(*cell),
                _ => None,
            },
            None => None,
        };
        self.check_native_reentry()?;
        self.enter_native_reentry();
        let result = self.run_until(base_frames);
        self.leave_native_reentry();
        if let Some(cell) = cell_obj {
            self.revoke_storage_cell(cell);
        }
        if result.is_err() && self.control_stack.records.len() > control_before {
            self.control_stack.records.truncate(control_before);
            self.stack.truncate(stack_base);
        }
        result
    }

    pub(crate) fn drive_construct_data_from_spec(
        &mut self,
        spec: &crate::modules::semantic_lowering::DataConstructionLoweringSpec,
        arguments: Vec<Value>,
    ) -> VmDriveResult<Value> {
        let descriptor = self.get_or_bind_data_descriptor(spec)?;
        let represented = self
            .data_registry
            .descriptor(descriptor)
            .and_then(|desc| desc.represented_slots.clone());
        let Some(represented_slots) = represented else {
            return self.construct_data_value_with_mapping(descriptor, &spec.argument_to_component, arguments).map_err(Into::into);
        };
        let slot_values = self.map_data_arguments_to_slots(descriptor, &spec.argument_to_component, arguments)?;
        let base_frames = self.frames.len();
        let stack_base = self.stack.len();
        let control_before = self.control_stack.records.len();
        self.start_represented_data_build(descriptor, slot_values, &represented_slots, stack_base, SourceRange::default())?;
        self.check_native_reentry()?;
        self.enter_native_reentry();
        let result = self.run_until(base_frames);
        self.leave_native_reentry();
        if result.is_err() && self.control_stack.records.len() > control_before {
            self.control_stack.records.truncate(control_before);
            self.stack.truncate(stack_base);
        }
        result
    }

    pub(crate) fn install_class_storage_representations(
        &mut self,
        module: ObjRef,
        class_name: &str,
        class_id: ClassId,
        superclass: Option<ClassId>,
    ) -> PhResult<()> {
        {
            let class_obj = self.heap.class(class_id);
            if class_obj.represented_instance_slots.is_some() || class_obj.represented_static_slots.is_some() {
                return Ok(());
            }
        }
        let (field_count, static_field_count, metaclass) = {
            let class_obj = self.heap.class(class_id);
            let meta = class_obj.class;
            (class_obj.field_count as usize, self.heap.class(meta).field_count as usize, meta)
        };
        let mut instance_reps: Vec<Option<RuntimeRepresentationId>> = vec![None; field_count];
        let mut uninit_instance_slots = Vec::new();
        if let Some(parent) = superclass
            && let Some(parent_reps) = self.heap.class(parent).represented_instance_slots.as_ref()
        {
            for (slot, rep) in parent_reps.iter().enumerate() {
                if let Some(rep_id) = rep
                    && slot < instance_reps.len()
                {
                    instance_reps[slot] = Some(*rep_id);
                    uninit_instance_slots.push(slot as u16);
                }
            }
        }
        let mut static_reps: Vec<Option<RuntimeRepresentationId>> = vec![None; static_field_count];

        let module_id = self.heap.module(module).id.clone();
        let matching_specs: Vec<Arc<AttributeRepresentationLoweringSpec>> = self
            .heap
            .module(module)
            .lowering
            .as_ref()
            .map(|lowering| {
                lowering
                    .attribute_representations
                    .values()
                    .filter(|spec| match &spec.storage {
                        AttributeStorageId::Field(field) => field.owner.module == module_id && field.owner.name.as_ref() == class_name,
                        AttributeStorageId::DataComponent(_) => false,
                    })
                    .cloned()
                    .map(Arc::new)
                    .collect()
            })
            .unwrap_or_default();

        let mut static_uninit_slots = Vec::new();
        for spec in matching_specs {
            let AttributeStorageId::Field(field) = &spec.storage else {
                continue;
            };
            let field_name = field.name.clone();
            let side = field.side;
            let rep_id = self.register_storage_representation(module, spec)?;
            let sym = self.interner.intern(&field_name);
            match side {
                telos_semantic::identity::DispatchSide::Instance => {
                    if let Some(&slot) = self.heap.class(class_id).field_slots.get(&sym)
                        && (slot as usize) < instance_reps.len()
                    {
                        instance_reps[slot as usize] = Some(rep_id);
                        if !uninit_instance_slots.contains(&slot) {
                            uninit_instance_slots.push(slot);
                        }
                    }
                }
                telos_semantic::identity::DispatchSide::Class => {
                    if let Some(&slot) = self.heap.class(metaclass).field_slots.get(&sym)
                        && (slot as usize) < static_reps.len()
                    {
                        static_reps[slot as usize] = Some(rep_id);
                        static_uninit_slots.push(slot);
                    }
                }
            }
        }

        let has_instance = instance_reps.iter().any(Option::is_some);
        let has_static = static_reps.iter().any(Option::is_some);
        if has_instance || !uninit_instance_slots.is_empty() || has_static {
            let class_obj = self.heap.class_mut(class_id);
            class_obj.represented_instance_slots = has_instance.then(|| instance_reps.into_boxed_slice());
            class_obj.represented_static_slots = has_static.then(|| static_reps.into_boxed_slice());
            if !uninit_instance_slots.is_empty() {
                let mut merged = class_obj.uninitialized_attribute_slots.to_vec();
                for slot in uninit_instance_slots {
                    if !merged.contains(&slot) {
                        merged.push(slot);
                    }
                }
                class_obj.uninitialized_attribute_slots = merged.into_boxed_slice();
            }
            for slot in static_uninit_slots {
                if let Some(cell) = class_obj.static_slots.get_mut(slot as usize) {
                    *cell = Value::uninitialized_binding();
                }
            }
        }
        Ok(())
    }

    pub(crate) fn install_class_storage_representations_for_class(&mut self, class_id: ClassId) -> PhResult<()> {
        let Some((key, _)) = self.classes.iter().find(|(_, id)| **id == class_id) else {
            return Ok(());
        };
        let (module, name_sym) = (key.module, key.name);
        let superclass = self.heap.class(class_id).superclass;
        let name = self.resolve_symbol(name_sym).to_string();
        self.install_class_storage_representations(module, &name, class_id, superclass)
    }

    pub(crate) fn install_data_storage_representations(&mut self, owner: &DeclarationId) -> Result<(), RuntimeError> {
        let Some(module) = self.module_registry.get(&owner.module).map(|record| record.object) else {
            return Ok(());
        };
        let specs: Vec<Arc<AttributeRepresentationLoweringSpec>> = self
            .heap
            .module(module)
            .lowering
            .as_ref()
            .map(|lowering| {
                lowering
                    .attribute_representations
                    .values()
                    .filter(|spec| matches!(&spec.storage, AttributeStorageId::DataComponent(comp) if &comp.owner == owner))
                    .cloned()
                    .map(Arc::new)
                    .collect()
            })
            .unwrap_or_default();
        for spec in specs {
            self.register_storage_representation(module, spec)
                .map_err(|error| RuntimeError::Internal(error.to_string()))?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum RepresentationWitnessKind {
    Initialize,
    Read,
    Write,
}

struct ResolvedRepresentationExecution {
    storage: AttributeStorageId,
    representation: Value,
    exact_physical: RuntimeTypeRef,
    closure: ObjRef,
    witness_type_env: RuntimeTypeEnvironmentId,
    witness_conf_env: RuntimeConformanceEnvironmentId,
}

fn attribute_frame_key(frame: WrapperFrame, provider: bool) -> Result<telos_native_meta::UniverseKey, RuntimeError> {
    use telos_native_meta::UniverseKey;
    match (frame, provider) {
        (WrapperFrame::Callable, false) => Ok(UniverseKey::ImplementationInvocation),
        (WrapperFrame::Getter, false) => Ok(UniverseKey::GetterImplementationInvocation),
        (WrapperFrame::Setter, false) => Ok(UniverseKey::SetterImplementationInvocation),
        (WrapperFrame::Callable, true) => Ok(UniverseKey::DerivedInvocation),
        (WrapperFrame::Getter, true) => Ok(UniverseKey::DerivedGetterInvocation),
        (WrapperFrame::Setter, true) => Err(RuntimeError::Internal("setter declarations do not have attribute providers".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::Bytecode;
    use crate::callable::Callable;
    use crate::chunk::Chunk;
    use crate::heap::{ClosureObject, ModuleKind};
    use crate::method::{MethodObject, PrimitiveFn, SignatureKind};
    use crate::parameters::ParameterShape;
    use crate::typing::inspect::nominal_overlay;
    use std::rc::Rc;
    use telos_native_meta::UniverseKey;

    #[test]
    fn hidden_attribute_slot_initialization_preserves_nil_and_discards_abrupt_transfers() {
        use crate::frame::FrameToken;
        use crate::method::RuntimeAccessOrigin;
        use crate::vm::ClassLayout;
        use crate::vm::control::{ControlDestination, ControlPhase, ControlStepOutcome, Transfer};
        use telos_semantic::attribute_analysis::AttributeOwnerId;
        use telos_semantic::identity::DeclarationId;

        let mut vm = VM::new_kernel();
        let module = vm.create_module("slot_test", "slot_test");
        let module_id = vm.heap.module(module).id.clone();
        let host_name = vm.interner.intern("Host");
        let child_name = vm.interner.intern("Child");
        let field_name = vm.interner.intern("_ordinary");
        let key = vm.interner.intern("state");
        let application = AttributeApplicationId {
            owner: AttributeOwnerId::Declaration(DeclarationId::new(module_id.clone(), "Host".into())),
            declaration: DeclarationId::new(module_id, "WithState".into()),
            name: "WithState".into(),
            occurrence: 0,
        };
        let mut layout = ClassLayout {
            name: host_name,
            field_slots: [(field_name, 0)].into(),
            field_count: 2,
            hidden_attribute_slots: [((application.clone(), "state".into()), 1)].into(),
            static_field_slots: Default::default(),
            static_field_count: 0,
            immutable_instance_fields: Default::default(),
            immutable_static_fields: Default::default(),
            immutable_instance_slots: Default::default(),
            immutable_static_slots: Default::default(),
            abstract_members: Default::default(),
            is_base: true,
            is_abstract: false,
            declared_at: SourceRange::default(),
        };
        vm.field_layouts.insert(ClassKey { module, name: host_name }, layout.clone());
        let host = vm.create_class(module, "Host", Some(vm.universe.classes.object_class));
        layout.name = child_name;
        layout.hidden_attribute_slots.clear();
        layout.is_base = false;
        vm.field_layouts.insert(ClassKey { module, name: child_name }, layout);
        let child = vm.create_class(module, "Child", Some(host));
        let object = vm.allocate_class_instance(child);
        assert!(vm.heap.instance(object).slots[0].is_nil());
        let receiver = Value::obj(object);
        assert!(vm.read_hidden_attribute_slot(receiver, &application, "state").unwrap().is_none());

        let begin_init = |vm: &mut VM| {
            vm.control_stack.push(
                None,
                0,
                0,
                (None, RuntimeAccessOrigin::none()),
                SourceRange::default(),
                ControlDestination::StackOperand { target_index: 0 },
                ControlPhase::AttributeHiddenSlotInit {
                    receiver,
                    application: application.clone(),
                    key,
                    expected_type: None,
                },
            );
        };

        begin_init(&mut vm);
        let raised = RuntimeError::Message("slot initializer raised".into()).into();
        assert!(matches!(vm.step_control_transfer(Transfer::Raise(raised)).unwrap(), ControlStepOutcome::Propagate(Transfer::Raise(_))));
        assert!(vm.read_hidden_attribute_slot(receiver, &application, "state").unwrap().is_none());

        begin_init(&mut vm);
        let target = FrameToken::new(0, 1);
        let non_local = Transfer::NonLocalReturn { target, value: Value::int(7) };
        assert!(matches!(
            vm.step_control_transfer(non_local).unwrap(),
            ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target: actual, value }) if actual == target && value.as_int() == Some(7)
        ));
        assert!(vm.read_hidden_attribute_slot(receiver, &application, "state").unwrap().is_none());

        begin_init(&mut vm);
        vm.force_gc();
        assert!(matches!(vm.step_control_transfer(Transfer::Returned(Value::nil())).unwrap(), ControlStepOutcome::Completed(value) if value.is_nil()));
        assert!(vm.read_hidden_attribute_slot(receiver, &application, "state").unwrap().is_some_and(Value::is_nil));
    }

    fn witness(vm: &mut VM, module: ObjRef, frame_class: ClassId, constants: Vec<Value>, code: &[Bytecode]) -> AttributeImplementationStage {
        let selector = vm.interner.intern("invoke(_)");
        let mut chunk = Chunk::new();
        chunk.constants = constants;
        for instruction in code {
            chunk.add_instruction(*instruction, SourceRange::new(0, 0));
        }
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable: Rc::new(Callable {
                chunk,
                max_slots: 3,
                num_upvalues: 0,
                upvalues: Vec::new(),
                arity: 1,
                parameter_shape: ParameterShape::closure(1, false),
                name_sym: selector,
                local_names: Vec::new(),
            }),
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
        })));
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            selector,
            SignatureKind::Method(1),
            MethodKind::Closure(closure),
        ))));
        AttributeImplementationStage {
            tier: crate::compiler::attribute_plan::MediationTier::Implementation,
            application: None,
            frame: WrapperFrame::Getter,
            value: Value::int(0),
            witness: RuntimeConformanceSlot::direct(method, RuntimeTypeEnvironmentId::EMPTY, RuntimeConformanceEnvironmentId::EMPTY),
            frame_type: nominal_overlay(&mut vm.runtime_typing_context, frame_class),
        }
    }

    #[test]
    fn escaped_attribute_invocation_repeats_its_next_witness_and_reaches_provider() {
        let mut vm = VM::new_kernel();
        let key = UniverseKey::GetterImplementationInvocation;
        let owner = VM::canonical_universe_module_id(key).unwrap();
        let module = vm.create_module_with_id(owner, ModuleKind::Module, "attribute", "attribute");
        let object_class = vm.universe.classes.object_class;
        let invocation_class = vm.create_class(module, key.name(), Some(object_class));
        let provider_class = vm.create_class(module, UniverseKey::DerivedGetterInvocation.name(), Some(object_class));

        let proceed = vm.interner.intern("proceed()");
        let proceed_method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            proceed,
            SignatureKind::Method(0),
            MethodKind::Primitive(PrimitiveFn::Shape(crate::primitive::attribute_capability::getter_proceed)),
        ))));
        vm.install_method_binding(invocation_class, proceed, proceed_method).unwrap();

        let outer = witness(&mut vm, module, invocation_class, vec![], &[Bytecode::GetLocal(1), Bytecode::Return]);
        let inner = witness(
            &mut vm,
            module,
            invocation_class,
            vec![Value::symbol(proceed)],
            &[Bytecode::GetLocal(1), Bytecode::Invoke(0, 0), Bytecode::Return],
        );
        let expected_inner = match vm.heap.method(inner.witness.method).kind {
            MethodKind::Closure(closure) => closure,
            _ => unreachable!(),
        };
        let provider = witness(
            &mut vm,
            module,
            provider_class,
            vec![Value::int(42)],
            &[Bytecode::Constant(0), Bytecode::Return],
        );
        let selector = vm.interner.intern("count");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            selector,
            SignatureKind::Getter,
            MethodKind::AttributeProvided,
        ))));
        let call = Arc::new(AttributeImplementationCall {
            method,
            body_method: method,
            receiver: Value::int(17),
            selector,
            source_range: SourceRange::new(0, 0),
            type_environment: RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: RuntimeConformanceEnvironmentId::EMPTY,
            forward_recipes: Arc::default(),
            dynamic: None,
            mediators: Box::new([outer, inner]),
            provider: Some(provider),
        });
        vm.enter_attribute_implementation(0, call, Arc::from([]), 0, None).unwrap();
        let capability = vm.run_until(0).unwrap();
        vm.push_temp_root(capability);
        vm.force_gc();

        assert_eq!(vm.attribute_invocation_receiver(capability).unwrap().as_int(), Some(17));
        for _ in 0..2 {
            vm.stack.push(capability);
            vm.call_method(&capability, proceed_method, 0, SourceRange::new(0, 0)).unwrap();
            assert_eq!(vm.frames.last().unwrap().closure, expected_inner);
            assert_eq!(vm.run_until(0).unwrap().as_int(), Some(42));
        }
    }

    #[test]
    fn escaped_declaration_invocation_repeats_next_dynamic_witness_and_crosses_tier_boundary() {
        let mut vm = VM::new_kernel();
        let dyn_key = UniverseKey::DeclarationInvocation;
        let impl_key = UniverseKey::GetterImplementationInvocation;
        let provider_key = UniverseKey::DerivedGetterInvocation;
        let owner = VM::canonical_universe_module_id(dyn_key).unwrap();
        let module = vm.create_module_with_id(owner, ModuleKind::Module, "attribute", "attribute");
        let object_class = vm.universe.classes.object_class;
        let dyn_class = vm.create_class(module, dyn_key.name(), Some(object_class));
        let impl_class = vm.create_class(module, impl_key.name(), Some(object_class));
        let provider_class = vm.create_class(module, provider_key.name(), Some(object_class));

        let proceed = vm.interner.intern("proceed()");
        let dyn_proceed = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            proceed,
            SignatureKind::Method(0),
            MethodKind::Primitive(PrimitiveFn::Shape(crate::primitive::attribute_capability::declaration_proceed)),
        ))));
        vm.install_method_binding(dyn_class, proceed, dyn_proceed).unwrap();
        let impl_proceed = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            proceed,
            SignatureKind::Method(0),
            MethodKind::Primitive(PrimitiveFn::Shape(crate::primitive::attribute_capability::getter_proceed)),
        ))));
        vm.install_method_binding(impl_class, proceed, impl_proceed).unwrap();

        let mut outer_dyn = witness(&mut vm, module, dyn_class, vec![], &[Bytecode::GetLocal(1), Bytecode::Return]);
        outer_dyn.tier = crate::compiler::attribute_plan::MediationTier::Dynamic;

        let mut inner_dyn = witness(
            &mut vm,
            module,
            dyn_class,
            vec![Value::symbol(proceed)],
            &[Bytecode::GetLocal(1), Bytecode::Invoke(0, 0), Bytecode::Return],
        );
        inner_dyn.tier = crate::compiler::attribute_plan::MediationTier::Dynamic;
        let expected_inner_dyn = match vm.heap.method(inner_dyn.witness.method).kind {
            MethodKind::Closure(closure) => closure,
            _ => unreachable!(),
        };

        let impl_stage = witness(
            &mut vm,
            module,
            impl_class,
            vec![Value::symbol(proceed)],
            &[Bytecode::GetLocal(1), Bytecode::Invoke(0, 0), Bytecode::Return],
        );
        let provider = witness(
            &mut vm,
            module,
            provider_class,
            vec![Value::int(99)],
            &[Bytecode::Constant(0), Bytecode::Return],
        );

        let selector = vm.interner.intern("count");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            selector,
            SignatureKind::Getter,
            MethodKind::AttributeProvided,
        ))));
        let int_type = nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let arm_pack = vm.selector_pack_type(selector, &[]);
        let arm_key = vm.call_key_type(
            int_type,
            selector,
            &[],
            crate::typing::overlay::RuntimeCallKeyPack::Caller(arm_pack),
            int_type,
            crate::typing::overlay::RuntimeCallEvidenceKind::InterceptedArm,
            None,
        );
        let site_key = vm.call_key_type(
            int_type,
            selector,
            &[],
            crate::typing::overlay::RuntimeCallKeyPack::Caller(arm_pack),
            int_type,
            crate::typing::overlay::RuntimeCallEvidenceKind::ProvenCall,
            None,
        );
        let call = Arc::new(AttributeImplementationCall {
            method,
            body_method: method,
            receiver: Value::int(17),
            selector,
            source_range: SourceRange::new(0, 0),
            type_environment: RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: RuntimeConformanceEnvironmentId::EMPTY,
            forward_recipes: Arc::default(),
            dynamic: Some(AttributeDynamicCallEvidence {
                surface: int_type,
                type_arguments: Box::new([]),
                argument_types: Box::new([]),
                result_type: int_type,
                arm_pack,
                site_pack: arm_pack,
                site_result: int_type,
                site_key,
                arm_key,
            }),
            mediators: Box::new([outer_dyn, inner_dyn, impl_stage]),
            provider: Some(provider),
        });
        vm.enter_attribute_implementation(0, call, Arc::from([]), 0, None).unwrap();
        let capability = vm.run_until(0).unwrap();
        vm.push_temp_root(capability);
        vm.force_gc();

        assert!(
            vm.attribute_invocation_receiver(capability).is_err(),
            "DeclarationInvocation must never expose the hidden target receiver"
        );
        for _ in 0..2 {
            vm.stack.push(capability);
            vm.call_method(&capability, dyn_proceed, 0, SourceRange::new(0, 0)).unwrap();
            assert_eq!(vm.frames.last().unwrap().closure, expected_inner_dyn);
            assert_eq!(vm.run_until(0).unwrap().as_int(), Some(99));
        }
    }

    #[test]
    fn flatten_method_attribute_chain_rejects_cyclic_inherited_aliases() {
        let mut vm = VM::new_kernel();
        let selector = vm.interner.intern("step");
        let make_alias = |vm: &mut VM| {
            let mut method = MethodObject::new_single_positional(
                selector,
                SignatureKind::Getter,
                MethodKind::InheritedAlias,
            );
            method.inherited_alias = Some(crate::method::InheritedMethodAliasRuntime {
                target: crate::method::InheritedMethodAliasTarget::Direct,
                delegate: None,
            });
            vm.heap.alloc(Object::Method(Box::new(method)))
        };
        let first = make_alias(&mut vm);
        let second = make_alias(&mut vm);
        vm.heap.method_mut(first).inherited_alias.as_mut().unwrap().delegate = Some(second);
        vm.heap.method_mut(second).inherited_alias.as_mut().unwrap().delegate = Some(first);

        let err = vm
            .flatten_method_attribute_chain(first)
            .expect_err("cyclic inherited alias chain must fail closed");
        assert!(
            format!("{err:?}").contains("cycle"),
            "unexpected error for cyclic alias chain: {err:?}"
        );
    }

    fn setup_hidden_slot_test_vm() -> (
        VM,
        ObjRef,
        AttributeApplicationId,
        Value,
        Value,
        Value,
        Value,
    ) {
        use crate::vm::ClassLayout;
        use telos_common::range::SourceRange;
        use telos_semantic::attribute_analysis::AttributeOwnerId;
        use telos_semantic::identity::DeclarationId;

        let mut vm = VM::new_kernel();
        let module = vm.create_module("hidden_slot_test", "hidden_slot_test");
        let mod_id = vm.heap.module(module).id.clone();
        let object_class = vm.universe.classes.object_class;
        let slot_owner = VM::canonical_universe_module_id(UniverseKey::LayoutSlot).unwrap();
        let slot_mod = vm.create_module_with_id(slot_owner, ModuleKind::Module, "attribute", "attribute");
        let _slot_class = vm.create_class(slot_mod, UniverseKey::LayoutSlot.name(), Some(object_class));

        let decl_id = DeclarationId::new(mod_id.clone(), "Target".into());
        let app = AttributeApplicationId {
            owner: AttributeOwnerId::Declaration(decl_id),
            declaration: DeclarationId::new(mod_id, "SlotAttr".into()),
            name: "SlotAttr".into(),
            occurrence: 0,
        };
        let class_name = vm.interner.intern("Target");
        let layout = ClassLayout {
            name: class_name,
            field_slots: Default::default(),
            field_count: 2,
            hidden_attribute_slots: [
                ((app.clone(), Box::from("a")), 0),
                ((app.clone(), Box::from("b")), 1),
            ]
            .into(),
            static_field_slots: Default::default(),
            static_field_count: 0,
            immutable_instance_fields: Default::default(),
            immutable_static_fields: Default::default(),
            immutable_instance_slots: Default::default(),
            immutable_static_slots: Default::default(),
            abstract_members: Default::default(),
            is_base: false,
            is_abstract: false,
            declared_at: SourceRange::default(),
        };
        vm.field_layouts.insert(
            ClassKey {
                module,
                name: class_name,
            },
            layout,
        );
        let target_class = vm.create_class(module, "Target", Some(object_class));

        let slot_a = vm.materialize_attribute_layout_slot(&app, "a", None).unwrap();
        let slot_b = vm.materialize_attribute_layout_slot(&app, "b", None).unwrap();
        let r1 = Value::obj(vm.allocate_class_instance(target_class));
        let r2 = Value::obj(vm.allocate_class_instance(target_class));
        (vm, module, app, slot_a, slot_b, r1, r2)
    }

    fn make_test_closure(vm: &mut VM, module: ObjRef, arity: usize, constants: Vec<Value>, code: &[Bytecode]) -> ObjRef {
        let selector = vm.interner.intern("test_fn");
        let mut chunk = Chunk::new();
        chunk.constants = constants;
        for instruction in code {
            chunk.add_instruction(*instruction, SourceRange::new(0, 0));
        }
        vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable: Rc::new(Callable {
                chunk,
                max_slots: 3,
                num_upvalues: 0,
                upvalues: Vec::new(),
                arity,
                parameter_shape: ParameterShape::closure(arity, false),
                name_sym: selector,
                local_names: Vec::new(),
            }),
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
        })))
    }

    #[test]
    fn hidden_slot_reentrancy_and_once_cell_and_cleanup() {
        use crate::frame::FrameToken;
        use crate::method::RuntimeAccessOrigin;
        use crate::vm::control::{ControlDestination, ControlPhase, ControlStepOutcome, Transfer};

        let (mut vm, module, _app, slot_a, slot_b, r1, r2) = setup_hidden_slot_test_vm();

        // OnceCell starts empty and caches on first resolution.
        assert!(vm.attribute_layout_slot(slot_a).unwrap().resolved.get().is_none());
        let resolved_a = vm.resolve_attribute_layout_slot(slot_a).unwrap();
        assert_eq!(resolved_a.slot, 0);
        assert_eq!(vm.attribute_layout_slot(slot_a).unwrap().resolved.get(), Some(&resolved_a));
        // Second call hits the cached OnceCell.
        assert_eq!(vm.resolve_attribute_layout_slot(slot_a).unwrap(), resolved_a);

        // Claiming (r1, slot_a) blocks recursive claim on (r1, slot_a) and LayoutSlot.set on (r1, slot_a).
        let claim_a_r1 = vm.claim_hidden_slot_init(r1, resolved_a).unwrap();
        let reentrant_err = vm.claim_hidden_slot_init(r1, resolved_a).expect_err("reentrant claim must fail");
        assert!(matches!(reentrant_err, RuntimeError::NotAllowed(_)));
        let set_during_init = vm
            .write_attribute_layout_slot(slot_a, r1, Value::int(10))
            .expect_err("LayoutSlot.set during active init must fail");
        assert!(matches!(set_during_init, RuntimeError::NotAllowed(_)));

        // Independent (receiver, slot) pairs do not block each other.
        let resolved_b = vm.resolve_attribute_layout_slot(slot_b).unwrap();
        let claim_a_r2 = vm.claim_hidden_slot_init(r2, resolved_a).unwrap();
        let claim_b_r1 = vm.claim_hidden_slot_init(r1, resolved_b).unwrap();
        vm.release_hidden_slot_init_claim(claim_a_r2);
        vm.release_hidden_slot_init_claim(claim_b_r1);

        // Releasing (r1, slot_a) allows initialization to proceed cleanly.
        vm.release_hidden_slot_init_claim(claim_a_r1);
        vm.write_attribute_layout_slot(slot_a, r1, Value::int(77)).unwrap();
        assert_eq!(vm.attribute_layout_slot_get(slot_a, r1).unwrap().as_int(), Some(77));

        // Test AttributeLayoutSlotInit cleanup on Raise and NonLocalReturn.
        let _claim_b = vm.claim_hidden_slot_init(r1, resolved_b).unwrap();
        vm.control_stack.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::AttributeLayoutSlotInit { slot: slot_b, receiver: r1 },
        );
        let raised = RuntimeError::Message("slot init raised".into()).into();
        assert!(matches!(
            vm.step_control_transfer(Transfer::Raise(raised)).unwrap(),
            ControlStepOutcome::Propagate(Transfer::Raise(_))
        ));
        assert!(vm.initializing_hidden_slots.is_empty(), "Raise must release hidden slot claim");

        let _claim_b = vm.claim_hidden_slot_init(r1, resolved_b).unwrap();
        vm.control_stack.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::AttributeLayoutSlotInit { slot: slot_b, receiver: r1 },
        );
        let target = FrameToken::new(0, 1);
        assert!(matches!(
            vm.step_control_transfer(Transfer::NonLocalReturn { target, value: Value::int(9) }).unwrap(),
            ControlStepOutcome::Propagate(Transfer::NonLocalReturn { .. })
        ));
        assert!(vm.initializing_hidden_slots.is_empty(), "NonLocalReturn must release hidden slot claim");

        // Retry with ok_fn via attribute_layout_slot_get_or_init succeeds cleanly.
        let ok_fn = Value::obj(make_test_closure(&mut vm, module, 0, vec![Value::int(123)], &[Bytecode::Constant(0), Bytecode::Return]));
        vm.stack.clear();
        vm.stack.push(slot_b);
        vm.stack.push(r1);
        vm.stack.push(ok_fn);
        let view = crate::method::ArgumentView::from_layout(
            0,
            crate::method::InvocationLayout::ordinary(2, Box::new([])),
            None,
            RuntimeAccessOrigin::none(),
        );
        let outcome = vm.attribute_layout_slot_get_or_init(slot_b, view).unwrap();
        assert!(matches!(outcome, CallOutcome::EnteredControl));
        assert_eq!(vm.run_until(0).unwrap().as_int(), Some(123));
        assert!(vm.initializing_hidden_slots.is_empty());
    }

    #[test]
    fn finish_attribute_hidden_slot_init_releases_claim_on_type_error() {
        let (mut vm, _module, app, _slot_a, _slot_b, r1, _r2) = setup_hidden_slot_test_vm();
        let resolved = vm.resolve_hidden_attribute_slot(&app, "a").unwrap();
        let _claim = vm.claim_hidden_slot_init(r1, resolved).unwrap();
        let key_sym = vm.interner.intern("a");
        let int_type = nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);

        let err = vm
            .finish_attribute_hidden_slot_init(r1, &app, key_sym, Some(int_type), Value::unit())
            .expect_err("unit must fail Int type check");
        assert!(
            format!("{err:?}").contains("interception contract"),
            "unexpected error: {err:?}"
        );
        assert!(
            vm.initializing_hidden_slots.is_empty(),
            "type-check failure must still release the initialization claim"
        );

        // Retry with valid Int succeeds.
        vm.finish_attribute_hidden_slot_init(r1, &app, key_sym, Some(int_type), Value::int(55))
            .unwrap();
        assert_eq!(vm.read_hidden_attribute_slot(r1, &app, "a").unwrap(), Some(Value::int(55)));
    }

    #[test]
    fn flatten_method_attribute_chain_caches_resolved_activation_plan() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("plan_cache_test", "plan_cache_test");
        let selector = vm.interner.intern("step");
        let closure = make_test_closure(&mut vm, module, 0, vec![Value::int(1)], &[Bytecode::Constant(0), Bytecode::Return]);
        let target = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            selector,
            SignatureKind::Getter,
            MethodKind::Closure(closure),
        ))));
        let mut alias_method = MethodObject::new_single_positional(
            selector,
            SignatureKind::Getter,
            MethodKind::InheritedAlias,
        );
        alias_method.inherited_alias = Some(crate::method::InheritedMethodAliasRuntime {
            target: crate::method::InheritedMethodAliasTarget::Direct,
            delegate: Some(target),
        });
        let alias = vm.heap.alloc(Object::Method(Box::new(alias_method)));

        assert!(vm.heap.method(alias).resolved_activation_plan.is_none());
        let first = vm.flatten_method_attribute_chain(alias).unwrap();
        assert!(vm.heap.method(alias).resolved_activation_plan.is_some());
        let second = vm.flatten_method_attribute_chain(alias).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(first.body_method, target);
    }
}
