//! Opaque, repeatable typed interception capabilities and lazy caller messages.
//!
//! The VM is the only constructor of `Invocation` and `Proceed`
//! (INT-INVOCATION-INTERNAL-CONSTRUCTION). Construction selects the target arm
//! itself, so the retained arm contract is evidence rather than caller input.
//! Every `proceed`/`forward` is a fresh live target send with the already-fixed
//! `G` (INT-TARGET-RESELECTS). Proceed retains hidden-target creator authority;
//! explicit forward uses authority captured at its own call site.

use super::VM;
use super::control::{ControlDestination, ControlId, ControlPhase};
use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{
    ClassId, ContinuationLease, ContinuationToken, InterceptionCall, InterceptionObject, InterceptionPayload, InterceptionSiteMode, ObjRef, Object,
};
use crate::interner::Symbol;
use crate::method::CallOutcome;
use crate::method::{ArgumentView, RuntimeAccessOrigin, SignatureKind};
use crate::modules::semantic_lowering::{AttributeForwardEvidence, AttributeForwardReceiver, AttributeForwardRecipes, InterceptionHandlerKind};
use crate::primitive::route_reflection::{InstantiatedArm, ReflectedMembership, fix_route_generics_with_evidence, fix_route_generics_with_receiver};
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use crate::vm::proxy::GeneratedProxyHandler;
use std::sync::Arc;

/// One intercepted call as presented by a proxy or rest stub.
///
/// The stub supplies only facts it owns: the caller's exact selector, the
/// evaluated arguments, the caller's already-fixed `G` (if any) and the
/// caller's `Message<TSel, A, R>` contract. The VM selects `Arm` itself.
#[derive(Clone, Debug)]
pub struct InterceptionRequest {
    /// Wrapped target.
    pub target: Value,
    /// Exact initiating selector (never a rest pseudo-selector).
    pub selector: Symbol,
    /// Evaluated arguments in physical selector order.
    pub arguments: Vec<Value>,
    /// Caller `G` fixed before interception; `None` runs the shared Dynamic-G
    /// kernel once at this boundary (MSG-G-STATE).
    pub type_arguments: Option<Vec<RuntimeTypeRef>>,
    /// Exposed surface `S`: the target must satisfy it, it indexes both call
    /// keys, and every `forward(to:)` target is checked against it.
    pub surface: RuntimeTypeRef,
    /// Executable boundary of the initiating call site against `S`.
    ///
    /// `Some(ExecutableSendSite::Checked { caller_contract, .. })` marks a checked
    /// boundary site (for example, a `Dynamic` send whose static contract comes
    /// from caller expectation `R`): the site satisfies `CallSite<S>` (never
    /// `Call<S>`), the outer boundary checks the final value against `Site::Result`,
    /// and no `Arm::Result <: R` fact is assumed.
    ///
    /// `Some(ExecutableSendSite::Proven { .. })` marks a statically bound site against
    /// `S`'s route (`Call<S>`).
    pub source_site: Option<crate::chunk::ExecutableSendSite>,
    /// Environment the caller contract is instantiated under. The stub passes
    /// its own activation environment; a native caller passes its native one.
    pub caller_environment: RuntimeTypeEnvironmentId,
    /// Lexical module of the initiating checked send. This is captured before
    /// the handler runs; the active frame at handler completion is not
    /// necessarily the caller whose visibility governs the checked boundary.
    pub site_viewer_module: Option<ObjRef>,
    /// Construction product of a transforming proxy. When present, `surface`
    /// is the source surface `S`, the initiating site belongs to the exposed
    /// surface `TransformedSurface<S, FA, FR>` (XFORM-SITE-EXPOSED), and the
    /// handler result is checked against the selected exposed arm's result
    /// `FR<ExposedArm::Source::Result>` instead of `Arm::Result`.
    pub transform: Option<Arc<crate::vm::proxy::ProxyTransformSpec>>,
    /// Creator authority carried by the stub (PROXY-AUTHORITY).
    pub access_class: Option<ClassId>,
    /// Creator authority origin carried by the stub.
    pub access_origin: RuntimeAccessOrigin,
}

/// Interception bookkeeping owned by one VM: identities, the active
/// continuation stack, escaped-continuation dependencies and the optional
/// schema-3 trace.
#[derive(Debug, Default)]
pub struct InterceptionRuntimeState {
    /// Next invocation identity or continuation ordinal.
    next_ordinal: u64,
    /// Tokens of the Proceed activations currently running, innermost last.
    active_continuations: Vec<ContinuationToken>,
    /// Weak registry of escaped-continuation dependencies. An entry that no
    /// longer upgrades belongs to a collected `Proceed` and is released.
    leases: Vec<std::sync::Weak<ContinuationLease>>,
    /// Recorder of typed-interception events, when enabled.
    trace: Option<InterceptionTrace>,
}

impl InterceptionRuntimeState {
    fn next(&mut self) -> u64 {
        self.next_ordinal += 1;
        self.next_ordinal
    }

    /// Removes `token` from the active continuation stack. Called by the
    /// VM-owned `InterceptionProceed` control on every exit path.
    pub(super) fn release_continuation(&mut self, token: ContinuationToken) {
        if self.active_continuations.last() == Some(&token) {
            self.active_continuations.pop();
        } else {
            self.active_continuations.retain(|active| *active != token);
        }
    }

    /// Drops every active continuation; used when a fatal fault clears the
    /// control stack unrun.
    pub(super) fn clear_active_continuations(&mut self) {
        self.active_continuations.clear();
    }

    /// Number of escaped-continuation dependencies still alive.
    pub fn live_continuation_dependencies(&self) -> usize {
        self.leases.iter().filter(|lease| lease.strong_count() != 0).count()
    }
}

/// Recorder of schema-3 typed-interception trace events.
///
/// Events follow `research/paper/probes/runtime/interception_trace_oracle.py`:
/// `interception_enter`, `(proceed_select target_return)*`, `handler_return`,
/// then `deliver` or `boundary_reject`. Types are rendered with the runtime
/// type display. The recorder observes the VM; it never changes a result.
#[derive(Debug, Default)]
pub struct InterceptionTrace {
    events: Vec<serde_json::Value>,
    seq: u64,
    names: std::collections::HashMap<u64, String>,
    proceeds: std::collections::HashMap<u64, usize>,
}

impl InterceptionTrace {
    /// Recorded events in sequence order.
    pub fn events(&self) -> &[serde_json::Value] {
        &self.events
    }

    /// The schema-3 trace document of the recorded events.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({ "schema_version": 3, "events": self.events })
    }

    fn name(&mut self, id: u64) -> String {
        let next = self.names.len() + 1;
        self.names.entry(id).or_insert_with(|| format!("call{next}")).clone()
    }

    fn push(&mut self, kind: &str, id: u64, mut fields: serde_json::Map<String, serde_json::Value>) {
        self.seq += 1;
        let invocation = self.name(id);
        fields.insert("seq".into(), self.seq.into());
        fields.insert("kind".into(), kind.into());
        fields.insert("invocation_id".into(), invocation.into());
        self.events.push(serde_json::Value::Object(fields));
    }

    fn proceed_id(&mut self, id: u64) -> String {
        let invocation = self.name(id);
        let count = self.proceeds.entry(id).or_insert(0);
        *count += 1;
        format!("{invocation}/proceed{count}")
    }
}

fn token_json(token: ContinuationToken) -> serde_json::Value {
    serde_json::json!({
        "fiber_seq": token.fiber_seq,
        "frame_index": token.frame_index,
        "generation": token.generation,
        "ordinal": token.ordinal,
    })
}

/// How a resolved send obtains its generic arguments.
pub(super) enum GenericSupply {
    /// Run the shared Dynamic-G kernel once (MSG-G-STATE).
    Infer,
    /// Already-fixed `G`.
    Fixed(Vec<RuntimeTypeRef>),
    /// Fixed `G` and the initiating declaration's compiler-certified edges.
    AttributeForward {
        arguments: Vec<RuntimeTypeRef>,
        recipes: AttributeForwardRecipes,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
    },
}

/// A fresh target send resolved under fixed `G`, before activation.
pub(super) struct ResolvedTarget {
    pub(super) arm: ObjRef,
    pub(super) binding: super::dispatch_world::WorldMethodBinding,
    pub(super) world: super::send::DispatchWorldCapture,
    generics: Box<[RuntimeTypeRef]>,
    pub(super) instantiated: InstantiatedArm,
    pub(super) conformance_environment: RuntimeConformanceEnvironmentId,
    /// Every arm of the resolved route (the one method of a direct binding).
    candidates: Vec<ObjRef>,
}

/// Pre-specialized structural source (and optional exposed mapped) arms supplied
/// by `activate_proxy_stub` so `capture_intercepted_call_inner` reuses them.
pub(crate) enum PreSpecializedProxyArms<'a> {
    Source(&'a [crate::typing::overlay::RuntimeSurfaceRouteArm]),
    Mapped {
        exposed: &'a [crate::typing::overlay::RuntimeSurfaceRouteArm],
        source: &'a [crate::typing::overlay::RuntimeSurfaceRouteArm],
    },
}

/// Ground source-side contract of a structural proxy send. These types are
/// owned by S, not by the target's implementation declaration.
pub(crate) struct StructuralProxyRoute {
    pub(crate) selected_arguments: Vec<RuntimeTypeRef>,
    pub(crate) selected_result: RuntimeTypeRef,
    pub(crate) selected_exposed_result: Option<RuntimeTypeRef>,
    /// Separate physical domains for the selected exposed arm and its route.
    /// None means an ordinary source-only selection.
    selected_exposed_arguments: Option<Vec<RuntimeTypeRef>>,
    exposed_site_arguments: Option<Vec<RuntimeTypeRef>>,
    site_arguments: Vec<RuntimeTypeRef>,
    site_result: RuntimeTypeRef,
    // Preserve arm boundaries: FR<A | B> need not equal FR<A> | FR<B>.
    site_arm_results: Vec<RuntimeTypeRef>,
}

/// Where the source arm of a capture is selected.
pub(super) enum ArmSelection {
    /// The receiver's own runtime class: an ordinary live target send.
    Receiver,
    /// The class and specialized type of the nominal surface `S`
    /// (PROXY-ONE-SURFACE): capture selects among `S`'s arms and owner type
    /// arguments, never from a subclass or unrelated structural target.
    Surface { class: ClassId, receiver_type: RuntimeTypeRef },
}

impl VM {
    fn attribute_forward_receiver_environments(
        &mut self,
        receiver: Value,
        recipe: &AttributeForwardReceiver,
        caller_type: RuntimeTypeEnvironmentId,
        caller_conformance: RuntimeConformanceEnvironmentId,
    ) -> Option<(RuntimeTypeEnvironmentId, RuntimeConformanceEnvironmentId)> {
        let receiver_type = crate::typing::reify::runtime_type_of_value(self, receiver);
        let context = &self.runtime_typing_context;
        let registry = &self.typing_registry;
        let class = crate::typing::inspect::nominal_origin_class(context, registry, receiver_type)?;
        if registry.declaration_for_nominal(class)? != &recipe.declaration {
            return None;
        }
        let arguments = crate::typing::inspect::arguments(context, registry, receiver_type).unwrap_or_default();
        if arguments.len() != recipe.parameters.len() {
            return None;
        }
        let caller = self.runtime_type_environments.get(caller_type)?;
        let mut bindings = caller.bindings.to_vec();
        for (parameter, argument) in recipe.parameters.iter().zip(arguments) {
            match bindings.binary_search_by(|(key, _)| key.cmp(parameter)) {
                Ok(index) => {
                    if recipe.matches_initiating && !crate::typing::inspect::equivalent(context, registry, bindings[index].1, argument) {
                        return None;
                    }
                    bindings[index].1 = argument;
                }
                Err(_) if recipe.matches_initiating => return None,
                Err(index) => bindings.insert(index, (parameter.clone(), argument)),
            }
        }
        let receiver_evidence = receiver
            .as_obj()
            .and_then(|object| self.heap.constructor_evidence(object))
            .unwrap_or(RuntimeConformanceEnvironmentId::EMPTY);
        let slots = recipe
            .evidence
            .iter()
            .map(|source| {
                let witness = match *source {
                    Some(AttributeForwardEvidence::Initiating(slot)) => self.runtime_conformance_environments.slot(caller_conformance, slot)?,
                    Some(AttributeForwardEvidence::Receiver(slot)) => self.runtime_conformance_environments.slot(receiver_evidence, slot)?,
                    None => return Some(None),
                };
                Some(Some(witness))
            })
            .collect::<Option<Vec<_>>>()?;
        Some((
            self.runtime_type_environments.intern(crate::typing::RuntimeTypeEnvironment::new(bindings)),
            self.runtime_conformance_environments
                .intern(crate::typing::RuntimeConformanceEnvironment::new(slots)),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn materialize_attribute_forward_candidate(
        &mut self,
        receiver: Value,
        candidate: ObjRef,
        generics: &[RuntimeTypeRef],
        recipes: &AttributeForwardRecipes,
        caller_type: RuntimeTypeEnvironmentId,
        caller_conformance: RuntimeConformanceEnvironmentId,
        world: &super::send::DispatchWorldCapture,
    ) -> PhResult<Option<(RuntimeTypeEnvironmentId, RuntimeConformanceEnvironmentId)>> {
        self.ensure_method_semantics(candidate)?;
        if recipes.is_empty() {
            return Ok(None);
        }
        let Some(callable) = self.typing_registry.method_semantics.get(candidate) else {
            return Ok(None);
        };
        let callable = self
            .typing_registry
            .get_pool(callable.pool)
            .and_then(|pool| pool.bundle.callables.get(callable.record.0 as usize))
            .ok_or_else(|| RuntimeError::Internal("forward candidate has invalid callable metadata".into()))?
            .callable
            .clone();
        let Some(recipes) = recipes.get(&callable) else {
            return Ok(None);
        };
        let (recipe, (caller_type, caller_conformance)) = recipes
            .iter()
            .find_map(|recipe| {
                let environments = match &recipe.receiver {
                    Some(proof) => self.attribute_forward_receiver_environments(receiver, proof, caller_type, caller_conformance)?,
                    None => (caller_type, caller_conformance),
                };
                Some((&recipe.environment, environments))
            })
            .ok_or_else(|| RuntimeError::Message(format!("DeclarationInvocation.forward: no certified call environment for target {callable:?}")))?;
        if recipe.callable != callable {
            return Err(RuntimeError::Internal("forward recipe has the wrong callable identity".into()).into());
        }
        let type_environment = self.materialize_type_bindings_against(&recipe.bindings, caller_type)?;
        let environment = self
            .runtime_type_environments
            .get(type_environment)
            .ok_or_else(|| RuntimeError::Internal("forward candidate type environment is missing".into()))?;
        let parameters = crate::primitive::route_reflection::method_binder_parameters(self, candidate).unwrap_or_default();
        if parameters.len() != generics.len()
            || parameters.iter().zip(generics).any(|(parameter, fixed)| {
                !environment
                    .get(parameter)
                    .is_some_and(|bound| crate::typing::inspect::equivalent(&self.runtime_typing_context, &self.typing_registry, bound, *fixed))
            })
        {
            return Err(RuntimeError::Internal("forward recipe disagrees with fixed route generics".into()).into());
        }
        let mut slots = Vec::with_capacity(recipe.conformance_slots.len());
        for slot in recipe.conformance_slots.iter() {
            let witness = self
                .materialize_single_conformance_slot_against(slot, caller_type, caller_conformance, world)?
                .ok_or_else(|| RuntimeError::Internal("forward candidate is missing a certified conformance witness".into()))?;
            slots.push(Some(witness));
        }
        let conformance_environment = self
            .runtime_conformance_environments
            .intern(crate::typing::RuntimeConformanceEnvironment::new(slots));
        Ok(Some((type_environment, conformance_environment)))
    }

    fn interception_class(&mut self, key: telos_native_meta::UniverseKey) -> Result<ClassId, RuntimeError> {
        let module =
            Self::canonical_universe_module_id(key).map_err(|error| RuntimeError::Internal(format!("interception owner identity is invalid: {error:?}")))?;
        let module = self
            .module_registry
            .get(&module)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("interception owner {module} is not loaded")))?;
        let name = self.interner.intern(key.name());
        self.classes
            .get(&super::ClassKey { module, name })
            .copied()
            .ok_or_else(|| RuntimeError::Internal(format!("interception class {} is not materialized", key.name())))
    }

    /// Marks the source-declared `Invocation` and `Proceed` classes as
    /// VM-constructed (INT-INVOCATION-INTERNAL-CONSTRUCTION).
    ///
    /// Both are `primitive class` declarations in Universe source with no
    /// primordial class row, so the ordinary class-definition path creates
    /// them. Their instances carry a native payload that only the VM can
    /// build, so generic allocation through the class object must be
    /// rejected. Any other class, and a same-named class outside the canonical
    /// Universe module, is left untouched.
    pub(crate) fn mark_interception_capability_class(&mut self, module: ObjRef, name: &str, class: ClassId) {
        let Some(key) = telos_native_meta::UniverseKey::from_name(name) else {
            return;
        };
        if !matches!(key, telos_native_meta::UniverseKey::Invocation | telos_native_meta::UniverseKey::Proceed) {
            return;
        }
        let Ok(canonical) = Self::canonical_universe_module_id(key) else {
            return;
        };
        if self.heap.module(module).id != canonical {
            return;
        }
        self.heap.class_mut(class).native_repr = true;
    }

    /// Resolves an ordinary send on `target`: lookup, authority, `G` fixed over
    /// the whole route, then least-arm selection under that `G`.
    ///
    /// Precondition: the receiver and `arguments` are the top stack window.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_interception_target(
        &mut self,
        target: Value,
        selector: Symbol,
        arguments: &[Value],
        supply: GenericSupply,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
        context: &str,
    ) -> PhResult<ResolvedTarget> {
        self.resolve_interception_route(
            target,
            ArmSelection::Receiver,
            selector,
            arguments,
            supply,
            access_class,
            access_origin,
            context,
        )
    }

    /// [`Self::resolve_interception_target`] with an explicit arm-selection
    /// class. Only capture selects in the surface's class; every target send
    /// selects in the receiver's.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_interception_route(
        &mut self,
        target: Value,
        selection: ArmSelection,
        selector: Symbol,
        arguments: &[Value],
        supply: GenericSupply,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
        context: &str,
    ) -> PhResult<ResolvedTarget> {
        crate::vm_counter!(self, interception.route_resolutions);
        let layout = self.invocation_layout_for_selector(selector, arguments.len())?;
        let target_class = match selection {
            ArmSelection::Receiver => target.class(self),
            ArmSelection::Surface { class, .. } => class,
        };
        let capture = self.capture_dispatch_world();
        let binding = match capture.world().lookup_method(&self.heap, target_class, selector) {
            Some(binding) => binding,
            None => {
                let (name, _, kind) = crate::method::decode_selector(self.resolve_symbol(selector));
                if !matches!(kind, SignatureKind::Method(_)) {
                    return Err(RuntimeError::Message(format!("{context}: target has no matching selector")).into());
                }
                let base = self.interner.intern(&name);
                capture
                    .world()
                    .lookup_rest_method(&self.heap, target_class, base)
                    .filter(|binding| {
                        crate::method::InvocationLayout::validate_signature_shape(
                            &self.heap.method(binding.head()).signature,
                            layout.structural_positionals(),
                            layout.labels(),
                            false,
                        )
                        .is_ok()
                    })
                    .ok_or_else(|| RuntimeError::Message(format!("{context}: target has no matching route")))?
            }
        };
        let method = binding.head();
        self.authorize_method_access_as(method, access_class, access_origin)?;
        let candidates = match &binding {
            super::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                .iter()
                .map(|arm| arm.ok_or_else(|| RuntimeError::Internal("typed route arm is not installed".into())))
                .collect::<Result<Vec<_>, _>>()?,
            super::dispatch_world::WorldMethodBinding::Direct(method) => vec![*method],
        };
        // Generic-before-arm: G is fixed once over the route; no arm is tested
        // before it is (ROUTE-G-FIRST), and every arm sees the same G.
        //
        // Attribute forwarding has a second authority dimension: a candidate
        // may require a compiler-certified call environment. Do not reject the
        // send merely because a *non-selected* route arm has no materializable
        // proof for this receiver. A direct binding is already selected and may
        // materialize early to validate fixed G against its certified receiver
        // environment; a multi-arm route materializes only after ordinary arm
        // selection.
        let (supplied, certified_environment, forward_context) = match supply {
            GenericSupply::Infer => (None, None, None),
            GenericSupply::Fixed(fixed) => (Some(fixed), None, None),
            GenericSupply::AttributeForward {
                arguments: fixed,
                recipes,
                type_environment,
                conformance_environment,
            } => {
                let preselected = if candidates.len() == 1 {
                    self.materialize_attribute_forward_candidate(target, candidates[0], &fixed, &recipes, type_environment, conformance_environment, &capture)?
                } else {
                    None
                };
                let certified_environment = preselected.as_ref().map(|(types, _)| *types);
                (
                    Some(fixed),
                    certified_environment,
                    Some((recipes, type_environment, conformance_environment, preselected)),
                )
            }
        };
        let exact_selector = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
        let target_type = match selection {
            ArmSelection::Receiver => crate::typing::runtime_conformance::value_receiver_runtime_type(self, target),
            ArmSelection::Surface { receiver_type, .. } => receiver_type,
        };
        let generics = match certified_environment {
            Some(env) => fix_route_generics_with_evidence(self, &candidates, supplied, &exact_selector, arguments, Some(env), context)?,
            None => fix_route_generics_with_receiver(self, &candidates, supplied, Some(target_type), &exact_selector, arguments, context)?,
        };
        // Attribute forwarding may need a receiver-derived certified environment
        // that is only available after selection. Keep that path separate until
        // candidate-specific environment materialization is available.
        let selected_contract =
            if !generics.is_empty() && forward_context.is_none() && matches!(&binding, super::dispatch_world::WorldMethodBinding::Route { .. }) {
                Some(
                    crate::primitive::route_reflection::select_instantiated_route_arm_with_receiver(
                        self,
                        &candidates,
                        &generics,
                        Some(target_type),
                        &exact_selector,
                        arguments,
                        context,
                        access_origin,
                    )?
                    .ok_or_else(|| RuntimeError::Message(format!("{context}: target route admits no arm under fixed generic arguments")))?,
                )
            } else {
                None
            };
        let arm = match (&selected_contract, &binding) {
            (Some((arm, _)), _) => *arm,
            (_, super::dispatch_world::WorldMethodBinding::Direct(method)) => *method,
            (_, super::dispatch_world::WorldMethodBinding::Route { head, arms, plan }) => {
                let mut fast_hit = false;
                let selection = {
                    let layout = self.invocation_layout_for_selector(selector, arguments.len())?;
                    match plan {
                        crate::method::RoutePlanState::Ready(plan) => {
                            fast_hit = true;
                            self.select_route_plan(*head, plan, arguments.len(), Some(&layout))?
                        }
                        crate::method::RoutePlanState::Invalid(msg) => return Err(RuntimeError::Internal((*msg).into()).into()),
                        crate::method::RoutePlanState::Pending => self.select_route_arms_with_layout(*head, arms, arguments.len(), Some(&layout))?,
                    }
                };
                crate::vm_counter!(self, route.route_selections);
                if fast_hit {
                    crate::vm_counter!(self, route.route_plan_fast_hits);
                }
                match selection {
                    super::dispatch::RouteSelection::Selected(arm) => arm,
                    super::dispatch::RouteSelection::NoAdmittingArm(_) => {
                        return Err(RuntimeError::Message(format!("{context}: target route admits no arm for the arguments")).into());
                    }
                }
            }
        };
        let forwarded_environment = match forward_context {
            Some((recipes, type_environment, conformance_environment, preselected)) => match preselected {
                Some(environment) => Some(environment),
                None => self.materialize_attribute_forward_candidate(target, arm, &generics, &recipes, type_environment, conformance_environment, &capture)?,
            },
            None => None,
        };
        let caller_conformance = self
            .frames
            .last()
            .map(|frame| frame.conformance_environment)
            .unwrap_or(RuntimeConformanceEnvironmentId::EMPTY);
        let (instantiated, conformance_environment) = match (selected_contract, forwarded_environment) {
            (Some((_, instantiated)), None) => {
                let conformances = crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
                    self,
                    arm,
                    Some(target),
                    instantiated.environment,
                    caller_conformance,
                    context,
                )?;
                (instantiated, conformances)
            }
            (_, Some((types, conformances))) => {
                let instantiated =
                    crate::primitive::route_reflection::checked_route_arm_as(self, arm, types, &exact_selector, arguments, context, access_origin)?
                        .ok_or_else(|| RuntimeError::Message(format!("{context}: target arm does not admit the arguments")))?;
                (instantiated, conformances)
            }
            (_, None) => {
                let types =
                    crate::primitive::route_reflection::route_arm_environment_with_receiver(self, &candidates, arm, &generics, Some(target_type), context)?;
                let instantiated =
                    crate::primitive::route_reflection::checked_route_arm_as(self, arm, types, &exact_selector, arguments, context, access_origin)?
                        .ok_or_else(|| RuntimeError::Message(format!("{context}: target arm does not admit the arguments")))?;
                let conformances = crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
                    self,
                    arm,
                    Some(target),
                    instantiated.environment,
                    caller_conformance,
                    context,
                )?;
                (instantiated, conformances)
            }
        };
        Ok(ResolvedTarget {
            arm,
            binding,
            world: capture,
            generics,
            instantiated,
            conformance_environment,
            candidates,
        })
    }

    /// Select the structural source route before consulting the target's
    /// overload table. A required exact entry owns the selector even when
    /// the target has a broader domain or an additional overload.
    ///
    /// A declared rest entry is specialized against the exact raw selector
    /// before admitting values. Legacy patterns never supply lane authority.
    #[cfg(test)]
    fn structural_proxy_route(
        &mut self,
        surface: RuntimeTypeRef,
        selector: Symbol,
        arguments: &[Value],
        origin: RuntimeAccessOrigin,
    ) -> PhResult<Option<StructuralProxyRoute>> {
        self.structural_proxy_route_with_arms(surface, selector, arguments, origin, None, None, None)
    }

    fn structural_proxy_route_with_arms(
        &mut self,
        surface: RuntimeTypeRef,
        selector: Symbol,
        arguments: &[Value],
        origin: RuntimeAccessOrigin,
        pre_specialized_arms: Option<PreSpecializedProxyArms<'_>>,
        transform_result_map: Option<RuntimeTypeRef>,
        transform_argument_map: Option<RuntimeTypeRef>,
    ) -> PhResult<Option<StructuralProxyRoute>> {
        use telos_common::selector::Selector;

        let text = self.resolve_symbol(selector);
        let exact = Selector::try_decode_exact(text).map_err(|_| RuntimeError::Internal("structural proxy received a noncanonical selector".into()))?;
        if let Some(pre) = pre_specialized_arms {
            return match pre {
                PreSpecializedProxyArms::Source(arms) => {
                    if arms.is_empty() {
                        return Err(RuntimeError::NotAllowed("structural proxy source route admits no exact selector contract".into()).into());
                    }
                    self.select_structural_proxy_arms(&exact, arms, arguments, origin)?
                        .map(Some)
                        .ok_or_else(|| RuntimeError::NotAllowed("structural proxy source route admits no argument tuple".into()).into())
                }
                PreSpecializedProxyArms::Mapped { exposed, source } => {
                    if exposed.is_empty() || exposed.len() != source.len() {
                        return Err(RuntimeError::NotAllowed("mapped structural proxy source route has invalid arms".into()).into());
                    }
                    self.select_mapped_structural_proxy_arms(&exact, exposed, source, arguments, origin)?
                        .map(Some)
                        .ok_or_else(|| RuntimeError::NotAllowed("mapped structural proxy route admits no argument tuple".into()).into())
                }
            };
        }

        let Some(row) = crate::typing::environment::runtime_surface_row(surface, &self.runtime_typing_context, &self.typing_registry) else {
            // A symbolic structural row is not a nominal surface. If its
            // selector scope is recognizable but its full contract is not,
            // deny activation rather than reconstructing it from T.
            if crate::typing::inspect::structural_surface_proxy_scope(&self.runtime_typing_context, &self.typing_registry, surface).is_some() {
                return Err(RuntimeError::NotAllowed("structural proxy source route cannot be reified".into()).into());
            }
            return Ok(None);
        };
        let text = self.resolve_symbol(selector);
        let specialized;
        let arms = match row.entries.iter().find(|entry| entry.selector.as_ref() == text) {
            Some(entry) if !entry.optional => {
                if row.rest_entries.iter().any(|rest| rest.domain.contains(&exact)) && (entry.arms.is_empty() || entry.arms.iter().any(|arm| !arm.routable)) {
                    return Err(RuntimeError::NotAllowed("exact structural source shadow has incomplete arms".into()).into());
                }
                entry.arms.as_ref()
            }
            Some(_) => return Err(RuntimeError::NotAllowed("optional structural source route grants no proxy authority".into()).into()),
            None => {
                // Canonical selector patterns, not name-family equality,
                // delimit the authority of a required rest entry.
                let mut matching = row.rest_entries.iter().filter(|entry| entry.domain.contains(&exact));
                let Some(entry) = matching.next() else {
                    return Err(RuntimeError::NotAllowed("selector is outside the required structural proxy source surface".into()).into());
                };
                if entry.optional || matching.next().is_some() {
                    return Err(RuntimeError::NotAllowed("structural proxy rest route has optional or ambiguous source coverage".into()).into());
                }
                let telos_common::selector::SurfaceRestDomain::Declared(domain) = &entry.domain else {
                    return Err(RuntimeError::NotAllowed("legacy structural rest pattern grants no proxy authority".into()).into());
                };
                specialized = self.specialize_structural_rest_arms(domain, &entry.arms, None, &exact)?;
                specialized.as_ref()
            }
        };
        if arms.is_empty() {
            return Err(RuntimeError::NotAllowed("structural proxy source route admits no exact selector contract".into()).into());
        }
        if let Some(result_map) = transform_result_map {
            let mut exposed = arms.to_vec();
            if let Some(argument_map) = transform_argument_map {
                self.map_structural_proxy_argument_arms(&mut exposed, argument_map)?;
            }
            self.map_structural_proxy_result_arms(&mut exposed, result_map)?;
            return self
                .select_mapped_structural_proxy_arms(&exact, &exposed, arms, arguments, origin)?
                .map(Some)
                .ok_or_else(|| RuntimeError::NotAllowed("mapped structural proxy route admits no argument tuple".into()).into());
        }
        self.select_structural_proxy_arms(&exact, arms, arguments, origin)?
            .map(Some)
            .ok_or_else(|| RuntimeError::NotAllowed("structural proxy source route admits no argument tuple".into()).into())
    }

    /// Specialize every viable source arm. Only a definite capture-shape
    /// exclusion can remove an arm; an invalid or unresolved contract blocks
    /// the route rather than making another arm appear uniquely least.
    fn specialize_structural_rest_arms(
        &mut self,
        domain: &telos_common::selector::SelectorDomain,
        arms: &[crate::typing::overlay::RuntimeSurfaceRouteArm],
        effective_domains: Option<&[telos_common::selector::SelectorDomain]>,
        exact: &telos_common::selector::Selector,
    ) -> PhResult<Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>> {
        use crate::typing::rest_specialization::specialize_runtime_rest_arms;
        if !domain.contains(exact) {
            return Ok(Box::new([]));
        }
        if arms.is_empty() || arms.iter().any(|arm| !arm.routable) {
            return Err(RuntimeError::NotAllowed("structural proxy rest entry has incomplete source arms".into()).into());
        }
        let domain = telos_common::selector::SurfaceRestDomain::declared(domain.clone())
            .map_err(|_| RuntimeError::NotAllowed("structural proxy rest domain is invalid".into()))?;
        specialize_runtime_rest_arms(&mut self.runtime_typing_context, &self.typing_registry, &domain, arms, effective_domains, exact)
            .map_err(|error| RuntimeError::NotAllowed(format!("structural proxy rest arm cannot be specialized: {error:?}")).into())
    }

    /// The single exact-contract boundary for generated stub consumers.
    /// None means a non-structural method; Some(empty) means a symbolic
    /// declaration cannot be used for this exact selector. An exact source
    /// shadow owns the selector even when accessed through a rest handle.
    fn validate_stub_rest_entry(
        &self,
        method: ObjRef,
        exact: &telos_common::selector::Selector,
    ) -> PhResult<
        Option<(
            crate::method::ProxyStubRuntimeSpec,
            telos_common::selector::SelectorDomain,
            Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>,
        )>,
    > {
        let Some(spec_arc) = self.heap.method(method).proxy_stub.clone() else {
            return Ok(None);
        };
        let Some(arms) = spec_arc.exposed_arms.as_ref() else {
            if spec_arc.rest.is_some() {
                return Err(RuntimeError::NotAllowed("symbolic proxy stub has no source arms".into()).into());
            }
            return Ok(None);
        };
        let Some(rest) = spec_arc.rest.as_ref() else {
            return Ok(Some((
                (*spec_arc).clone(),
                telos_common::selector::SelectorDomain::exact(exact.clone()),
                arms.clone(),
            )));
        };
        let domain = &rest.domain;
        let row = crate::typing::environment::runtime_surface_row(spec_arc.source_surface, &self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| RuntimeError::NotAllowed("symbolic proxy stub source row is unavailable".into()))?;
        let text = exact.encode();
        if !domain.contains(exact) || row.entries.iter().any(|entry| entry.selector.as_ref() == text) {
            return Ok(Some(((*spec_arc).clone(), domain.clone(), Box::new([]))));
        }
        let mut matching = row.rest_entries.iter().filter(|entry| entry.domain.contains(exact));
        let Some(entry) = matching.next() else {
            return Err(RuntimeError::NotAllowed("symbolic proxy stub has no source declaration".into()).into());
        };
        if entry.optional
            || matching.next().is_some()
            || entry.domain != telos_common::selector::SurfaceRestDomain::Declared(domain.clone())
            || entry.arms.as_ref() != rest.source_arms.as_deref().unwrap_or(arms.as_ref())
            || entry.arms.len() != arms.len()
        {
            return Err(RuntimeError::NotAllowed("symbolic proxy stub disagrees with source declaration".into()).into());
        }
        Ok(Some(((*spec_arc).clone(), domain.clone(), arms.clone())))
    }

    pub(crate) fn structural_proxy_stub_arms(
        &mut self,
        method: ObjRef,
        exact: &telos_common::selector::Selector,
    ) -> PhResult<Option<Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>>> {
        let Some((spec, domain, arms)) = self.validate_stub_rest_entry(method, exact)? else {
            return Ok(None);
        };
        let Some(rest) = spec.rest.as_ref() else {
            return Ok(Some(arms));
        };
        if arms.is_empty() {
            return Ok(Some(arms));
        }
        Ok(Some(self.specialize_structural_rest_arms(
            &domain,
            &arms,
            Some(&rest.effective_domains),
            exact,
        )?))
    }

    /// Specializes both exposed (mapped) and source rest arms for an exact
    /// selector in one transaction, retaining strict 1:1 arm index alignment.
    pub(crate) fn structural_proxy_stub_arm_pairs(
        &mut self,
        method: ObjRef,
        exact: &telos_common::selector::Selector,
    ) -> PhResult<
        Option<(
            Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>,
            Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>,
        )>,
    > {
        let Some((spec, domain, exposed_arms)) = self.validate_stub_rest_entry(method, exact)? else {
            return Ok(None);
        };
        let Some(rest) = spec.rest.as_ref() else {
            return Ok(None);
        };
        let Some(source_arms) = rest.source_arms.as_ref() else {
            return Err(RuntimeError::NotAllowed("transforming symbolic proxy stub is missing source arms".into()).into());
        };
        if exposed_arms.is_empty() {
            return Ok(Some((Box::new([]), Box::new([]))));
        }
        if exposed_arms.iter().any(|arm| !arm.routable) || source_arms.iter().any(|arm| !arm.routable) {
            return Err(RuntimeError::NotAllowed("structural proxy rest entry has incomplete arms".into()).into());
        }
        let surface_domain = telos_common::selector::SurfaceRestDomain::declared(domain)
            .map_err(|_| RuntimeError::NotAllowed("structural proxy rest domain is invalid".into()))?;
        let pairs = crate::typing::rest_specialization::specialize_runtime_rest_arm_pairs(
            &mut self.runtime_typing_context,
            &self.typing_registry,
            &surface_domain,
            &exposed_arms,
            source_arms,
            Some(&rest.effective_domains),
            exact,
        )
        .map_err(|error| RuntimeError::NotAllowed(format!("mapped symbolic rest arm cannot be specialized: {error:?}")))?;
        Ok(Some(pairs))
    }

    pub(crate) fn structural_proxy_contracts(
        &self,
        exact: &telos_common::selector::Selector,
        arms: &[crate::typing::overlay::RuntimeSurfaceRouteArm],
        arity: usize,
    ) -> PhResult<Vec<(Vec<RuntimeTypeRef>, RuntimeTypeRef)>> {
        use telos_common::selector::{SelectorKind, SelectorSlot};
        let assigned = matches!(exact.kind, SelectorKind::Setter | SelectorKind::SubscriptSet);
        if arity != exact.slots.len() + usize::from(assigned) {
            return Err(RuntimeError::Internal("structural proxy source selector and arguments disagree".into()).into());
        }

        // Convert each source callable into physical argument order. Never
        // use a per-slot union for admission: the whole arm must admit the
        // argument tuple, preserving correlations between slots.
        let mut contracts = Vec::new();
        for arm in arms.iter().filter(|arm| arm.routable) {
            let (parameters, result) =
                crate::typing::environment::runtime_surface_callable_parts(arm.signature, &self.runtime_typing_context, &self.typing_registry)
                    .ok_or_else(|| RuntimeError::NotAllowed("structural proxy source arm is not a reified callable".into()))?;
            let mut physical = vec![None; arity];
            for parameter in parameters.iter() {
                let (label, ty, rest) = (&parameter.label, parameter.ty, parameter.rest);
                if rest || parameter.rest_value.is_some() || parameter.exact_rest_mode() != Some(telos_type_meta::declaration::RestModeRef::None) {
                    return Err(RuntimeError::NotAllowed("structural proxy source rest contract has no exact runtime lane representation".into()).into());
                }
                let index = exact
                    .slots
                    .iter()
                    .enumerate()
                    .position(|(i, slot)| {
                        physical[i].is_none()
                            && match (label.as_deref(), slot) {
                                (None, SelectorSlot::Positional) => true,
                                (Some(label), SelectorSlot::Label(actual)) => label == actual.as_str(),
                                _ => false,
                            }
                    })
                    .or_else(|| (label.is_none() && assigned && physical[exact.slots.len()].is_none()).then_some(exact.slots.len()))
                    .ok_or_else(|| RuntimeError::NotAllowed("structural proxy source arm does not describe this selector".into()))?;
                physical[index] = Some(ty);
            }
            let physical = physical
                .into_iter()
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| RuntimeError::NotAllowed("structural proxy source arm has an uncovered argument lane".into()))?;
            contracts.push((physical, result));
        }
        if contracts.is_empty() {
            return Err(RuntimeError::NotAllowed("structural proxy source entry has no routable arms".into()).into());
        }

        Ok(contracts)
    }

    pub(crate) fn structural_proxy_site_contract(
        &mut self,
        exact: &telos_common::selector::Selector,
        arms: &[crate::typing::overlay::RuntimeSurfaceRouteArm],
        arity: usize,
    ) -> PhResult<(Vec<RuntimeTypeRef>, RuntimeTypeRef)> {
        let contracts = self.structural_proxy_contracts(exact, arms, arity)?;
        let lanes = (0..arity)
            .map(|index| self.runtime_join(contracts.iter().map(|(lanes, _)| lanes[index]).collect()))
            .collect();
        let result = self.runtime_join(contracts.iter().map(|(_, result)| *result).collect());
        Ok((lanes, result))
    }

    fn select_least_admitted_index(
        &mut self,
        contracts: &[(Vec<RuntimeTypeRef>, RuntimeTypeRef)],
        arguments: &[Value],
        origin: RuntimeAccessOrigin,
    ) -> PhResult<Option<usize>> {
        let mut admitted = Vec::new();
        for (index, (lanes, _)) in contracts.iter().enumerate() {
            let mut rejected = false;
            let mut unavailable = false;
            for (&value, &expected) in arguments.iter().zip(lanes) {
                match self.interception_membership_as(value, expected, origin) {
                    ReflectedMembership::Member => {}
                    ReflectedMembership::NotMember => {
                        rejected = true;
                        break;
                    }
                    ReflectedMembership::Unavailable => unavailable = true,
                }
            }
            // A definite miss dominates an unavailable lane. An otherwise
            // viable unknown arm must not be silently removed from selection.
            if !rejected {
                if unavailable {
                    return Err(RuntimeError::NotAllowed("structural proxy source arm admission is unavailable".into()).into());
                }
                admitted.push(index);
            }
        }

        // Structural row ordering is a canonical serialization order, not
        // a specificity order. Recover the unique least admitted arm
        // by its argument-domain and result refinement relations.
        let subtype = |left, right| {
            crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right)
                || crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, left, right) == Some(true)
        };
        if admitted.is_empty() {
            return Ok(None);
        }
        let mut least = admitted.iter().copied().filter(|&candidate| {
            admitted.iter().copied().all(|other| {
                let (left, left_result) = &contracts[candidate];
                let (right, right_result) = &contracts[other];
                left.iter().zip(right).all(|(&a, &b)| subtype(a, b)) && subtype(*left_result, *right_result)
            })
        });
        let selected = least
            .next()
            .ok_or_else(|| RuntimeError::NotAllowed("structural proxy source route has no uniquely least admitting arm".into()))?;
        if least.next().is_some() {
            return Err(RuntimeError::NotAllowed("structural proxy source route has multiple least admitting arms".into()).into());
        }
        Ok(Some(selected))
    }

    pub(crate) fn select_structural_proxy_arms(
        &mut self,
        exact: &telos_common::selector::Selector,
        arms: &[crate::typing::overlay::RuntimeSurfaceRouteArm],
        arguments: &[Value],
        origin: RuntimeAccessOrigin,
    ) -> PhResult<Option<StructuralProxyRoute>> {
        let contracts = self.structural_proxy_contracts(exact, arms, arguments.len())?;
        let Some(selected) = self.select_least_admitted_index(&contracts, arguments, origin)? else {
            return Ok(None);
        };
        let (selected_arguments, selected_result) = contracts[selected].clone();
        let site_arguments = (0..arguments.len())
            .map(|index| self.runtime_join(contracts.iter().map(|(lanes, _)| lanes[index]).collect()))
            .collect();
        let site_arm_results = contracts.iter().map(|(_, result)| *result).collect::<Vec<_>>();
        let site_result = self.runtime_join(site_arm_results.clone());
        Ok(Some(StructuralProxyRoute {
            selected_arguments,
            selected_result,
            selected_exposed_result: None,
            selected_exposed_arguments: None,
            exposed_site_arguments: None,
            site_arguments,
            site_result,
            site_arm_results,
        }))
    }

    /// Selects the unique least admitting arm over the exposed mapped surface
    /// and retrieves the exact corresponding source arm by index (`SelectedMappedArm`).
    fn select_mapped_structural_proxy_arms(
        &mut self,
        exact: &telos_common::selector::Selector,
        exposed_arms: &[crate::typing::overlay::RuntimeSurfaceRouteArm],
        source_arms: &[crate::typing::overlay::RuntimeSurfaceRouteArm],
        arguments: &[Value],
        origin: RuntimeAccessOrigin,
    ) -> PhResult<Option<StructuralProxyRoute>> {
        if exposed_arms.len() != source_arms.len()
            || exposed_arms
                .iter()
                .zip(source_arms)
                .any(|(exposed, source)| exposed.routable != source.routable)
        {
            return Err(RuntimeError::Internal("mapped structural proxy arms lost 1:1 alignment with source arms".into()).into());
        }
        let exposed_contracts = self.structural_proxy_contracts(exact, exposed_arms, arguments.len())?;
        let source_contracts = self.structural_proxy_contracts(exact, source_arms, arguments.len())?;
        if exposed_contracts.len() != source_contracts.len() {
            return Err(RuntimeError::Internal("mapped structural proxy contract count disagrees with source contract count".into()).into());
        }
        let Some(selected) = self.select_least_admitted_index(&exposed_contracts, arguments, origin)? else {
            return Ok(None);
        };
        let (selected_exposed_arguments, selected_exposed_result) = exposed_contracts[selected].clone();
        let exposed_site_arguments = (0..arguments.len())
            .map(|index| self.runtime_join(exposed_contracts.iter().map(|(lanes, _)| lanes[index]).collect()))
            .collect();
        let (selected_arguments, selected_result) = source_contracts[selected].clone();
        let site_arguments = (0..arguments.len())
            .map(|index| self.runtime_join(source_contracts.iter().map(|(lanes, _)| lanes[index]).collect()))
            .collect();
        let site_arm_results = source_contracts.iter().map(|(_, result)| *result).collect::<Vec<_>>();
        let site_result = self.runtime_join(site_arm_results.clone());
        Ok(Some(StructuralProxyRoute {
            selected_arguments,
            selected_result,
            selected_exposed_result: Some(selected_exposed_result),
            selected_exposed_arguments: Some(selected_exposed_arguments),
            exposed_site_arguments: Some(exposed_site_arguments),
            site_arguments,
            site_result,
            site_arm_results,
        }))
    }

    /// Captures an intercepted call in heap-owned storage.
    ///
    /// The VM selects `Arm` for the evaluated arguments under the caller's `G`
    /// and proves `Arm::Result <: Site::Result` (INT-SITE-ARM). The source
    /// language has no constructor for this capability.
    pub fn capture_intercepted_call(&mut self, request: InterceptionRequest) -> PhResult<Value> {
        self.capture_intercepted_call_inner(request, None)
    }

    fn capture_intercepted_call_inner(&mut self, request: InterceptionRequest, pre_specialized_arms: Option<PreSpecializedProxyArms<'_>>) -> PhResult<Value> {
        crate::vm_counter!(self, interception.capture_entries);
        let roots = self.stack.len();
        let result = (|| {
            self.stack.push(request.target);
            self.stack.extend_from_slice(&request.arguments);
            self.check_interception_target_as(request.target, request.surface, request.access_class, request.access_origin)?;
            let structural_route = self.structural_proxy_route_with_arms(
                request.surface,
                request.selector,
                &request.arguments,
                request.access_origin,
                pre_specialized_arms,
                request.transform.as_ref().map(|t| t.result_map),
                request.transform.as_ref().and_then(|t| t.argument_map),
            )?;
            let requires_lowering = request.transform.as_ref().is_some_and(|t| t.argument_map.is_some());
            // PROXY-ONE-SURFACE: a nominal `S` owns the route the source arm
            // is selected in. A structural `S` has no runtime class, so its
            // certified entries are resolved on the target that proved it.
            // Stacked proxies wrap an inner proxy whose stubs already carry
            // the source callable metadata, so selecting on the receiver keeps
            // outer -> inner -> target chaining intact.
            let (selection, surface_receiver_type) = if let Some(inner_surface) = self.generated_proxy_source_surface(request.target) {
                (ArmSelection::Receiver, Some(self.surface_receiver_type(inner_surface)))
            } else {
                match crate::typing::inspect::surface_origin_class(&self.runtime_typing_context, &self.typing_registry, request.surface) {
                    Some(class) => {
                        let receiver_type = self.surface_receiver_type(request.surface);
                        (ArmSelection::Surface { class, receiver_type }, Some(receiver_type))
                    }
                    None => (ArmSelection::Receiver, None),
                }
            };
            // INT-G-PRESERVED: the caller's already-fixed `G` wins; a bound
            // generic send carries it in the callee environment it supplied.
            let resolved = if requires_lowering {
                if structural_route.is_none() || request.type_arguments.as_ref().is_some_and(|args| !args.is_empty()) {
                    return Err(RuntimeError::NotAllowed("nonidentity transformation requires fixed ground source-arm evidence".into()).into());
                }
                // XFORM-NO-SOURCE-PRESELECT: these values belong to FA<A>,
                // not A. The declared source arm is already identified by
                // the mapped family correspondence; G is empty for this slice.
                None
            } else {
                let supply = match request.type_arguments.clone() {
                    Some(generics) => GenericSupply::Fixed(generics),
                    None => self
                        .caller_fixed_generics(request.target, &selection, request.selector, request.caller_environment)
                        .map_or(GenericSupply::Infer, GenericSupply::Fixed),
                };
                Some(self.resolve_interception_route(
                    request.target,
                    selection,
                    request.selector,
                    &request.arguments,
                    supply,
                    request.access_class,
                    request.access_origin,
                    "interception capture",
                )?)
            };
            let generics: &[RuntimeTypeRef] = resolved.as_ref().map_or(&[], |target| target.generics.as_ref());
            let result_type = match structural_route.as_ref() {
                Some(route) => {
                    if let Some(resolved) = resolved.as_ref() {
                        self.require_interception_result_refinement(
                            resolved.instantiated.result_type,
                            route.selected_result,
                            "structural interception capture",
                        )?;
                    }
                    route.selected_result
                }
                None => resolved
                    .as_ref()
                    .ok_or_else(|| RuntimeError::Internal("missing resolved source arm".into()))?
                    .instantiated
                    .result_type
                    .ok_or_else(|| RuntimeError::Message("selected interception arm has no published result type".into()))?,
            };
            // Ground keys (INT-REIFIED). A structural source's selected arm
            // owns its argument/result indices. T supplies the live body,
            // not a wider replacement-argument authority.
            let lanes = match structural_route.as_ref() {
                Some(route) => route.selected_arguments.clone().into_boxed_slice(),
                None => resolved
                    .as_ref()
                    .ok_or_else(|| RuntimeError::Internal("missing resolved source arm".into()))?
                    .instantiated
                    .argument_types
                    .iter()
                    .zip(request.arguments.iter())
                    .map(|(declared, argument)| declared.unwrap_or_else(|| crate::typing::reify::runtime_type_of_value(self, *argument)))
                    .collect::<Box<[_]>>(),
            };
            let arm_pack = self.selector_pack_type(request.selector, &lanes);
            let exposed_arm_pack = if let Some(exposed) = structural_route.as_ref().and_then(|route| route.selected_exposed_arguments.as_deref()) {
                self.selector_pack_type(request.selector, exposed)
            } else {
                arm_pack
            };
            let transform = request.transform.as_deref();
            let (site_pack, site_result, site_arm_results, contract, site_mode, site_contract_is_exposed) = match request.source_site.as_ref() {
                Some(crate::chunk::ExecutableSendSite::Checked { caller_contract, .. }) => {
                    // A Checked send site was not statically proven against S:
                    // it exposes `CallSite<S>` (never `Call<S>`).
                    // INT-CHECKED-SITE-RESULT: no `Arm::Result <: Site::Result`
                    // fact is required or fabricated here; the outer boundary
                    // checks the final value against `Site::Result`.
                    // `A` and `R` were split from the caller's Message<TSel, A, R>
                    // when the site was lowered; close them, and the Message itself,
                    // under the initiating environment before the capability can
                    // outlive that activation.
                    let site_pack = self.checked_site_index_type(caller_contract, caller_contract.arguments, request.caller_environment)?;
                    let site_result = self.checked_site_index_type(caller_contract, caller_contract.result, request.caller_environment)?;
                    let exact_type = self.data_spec_exact_type(&caller_contract.message_construction, request.caller_environment)?;
                    // The transport contract currently carries the broad Selector type;
                    // exact selector identity remains in request.selector and the call keys.
                    let mut contract = (*caller_contract.message_construction).clone();
                    contract.exact_type = None;
                    contract.type_recipe = RuntimeTypeRecipe::Closed(exact_type);
                    (
                        site_pack,
                        site_result,
                        None,
                        Some(Arc::new(contract)),
                        InterceptionSiteMode::Checked,
                        transform.is_some(),
                    )
                }
                // A statically bound send carries Proven evidence: the checker
                // proved it against `S`'s entry. The Site is that route's
                // declared contract under the fixed `G`, so
                // `Arm::Result <: Site::Result` is a route fact, never a copy
                // of the selected arm (INT-PROVEN-SITE-RESULT).
                // A schema-10 artifact's rows are authoritative; a send
                // without one cannot be trusted as proven.
                Some(crate::chunk::ExecutableSendSite::Unrecorded) => {
                    return Err(RuntimeError::Internal("interception send site has no recorded boundary row".into()).into());
                }
                Some(crate::chunk::ExecutableSendSite::Proven {
                    caller_contract: Some(caller_contract),
                    ..
                }) => {
                    // The compiler already projected the exact statically
                    // proven Site A/R pair for this send. Prefer that authority
                    // over reconstructing Site from the live target route:
                    // structural S has no runtime class, and the target may
                    // publish additional overload arms that are not in S.
                    let site_pack = self.instantiate_in_environment(caller_contract.arguments, request.caller_environment)?;
                    let site_result = self.instantiate_in_environment(caller_contract.result, request.caller_environment)?;
                    // For transforming proxies this caller contract already
                    // names the exposed TransformedSurface route. Preserve
                    // that fact so FA/FR are not applied a second time below.
                    (site_pack, site_result, None, None, InterceptionSiteMode::Proven, transform.is_some())
                }
                Some(crate::chunk::ExecutableSendSite::Proven { caller_contract: None, .. }) | None => {
                    // Recover an unprojected Site from S, never from a
                    // structural implementation's wider overload table.
                    let (site_pack, site_result, site_arm_results) = match structural_route.as_ref() {
                        Some(route) => (
                            self.selector_pack_type(request.selector, route.exposed_site_arguments.as_deref().unwrap_or(&route.site_arguments)),
                            route.site_result,
                            Some(route.site_arm_results.clone()),
                        ),
                        None => self.surface_route_site(
                            request.selector,
                            surface_receiver_type,
                            resolved
                                .as_ref()
                                .ok_or_else(|| RuntimeError::Internal("missing resolved source route".into()))?,
                            &lanes,
                        )?,
                    };
                    (site_pack, site_result, site_arm_results, None, InterceptionSiteMode::Proven, false)
                }
            };
            // A transforming proxy's checked caller contract is the exposed
            // caller's: it never constrains the source arm.
            if site_mode == InterceptionSiteMode::Proven
                && transform.is_none()
                && !crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result_type, site_result).unwrap_or_else(
                    || crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result_type, site_result),
                )
            {
                return Err(RuntimeError::Internal("selected interception arm does not refine its surface route result".into()).into());
            }
            let site_kind = match site_mode {
                InterceptionSiteMode::Proven => crate::typing::overlay::RuntimeCallEvidenceKind::ProvenCall,
                InterceptionSiteMode::Checked => crate::typing::overlay::RuntimeCallEvidenceKind::CheckedSite,
            };
            let arm_key = self.call_key_type(
                request.surface,
                request.selector,
                generics,
                crate::typing::overlay::RuntimeCallKeyPack::Caller(arm_pack),
                result_type,
                crate::typing::overlay::RuntimeCallEvidenceKind::InterceptedArm,
                None,
            );
            let (site_key, site_result, exposed_arm_key, exposed_result) = match transform {
                None => {
                    let site_key = self.call_key_type(
                        request.surface,
                        request.selector,
                        generics,
                        crate::typing::overlay::RuntimeCallKeyPack::Caller(site_pack),
                        site_result,
                        site_kind,
                        None,
                    );
                    (site_key, site_result, None, None)
                }
                Some(transform) => {
                    // XFORM-UNIFORM: the selected exposed arm is the source
                    // arm rebuilt by the maps. Its pack is FA<A>; its
                    // result is FR<R>, with the source key retained below.
                    let exposed_result = self.ground_transformed_result(transform, arm_key)?;
                    if let Some(expected_exposed) = structural_route.as_ref().and_then(|route| route.selected_exposed_result)
                        && !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, exposed_result, expected_exposed)
                    {
                        return Err(RuntimeError::Internal("mapped structural proxy exposed result disagrees with route transform law".into()).into());
                    }
                    let site_result = match site_mode {
                        // A proven exposed site is the exposed route's
                        // declared contract: `FR` of the source route's.
                        InterceptionSiteMode::Proven => {
                            let exposed_site_result = if site_contract_is_exposed {
                                // The compiler-recorded Proven contract is
                                // already on TransformedSurface<S, FA, FR>.
                                // Mapping it again would compute FR<FR<R>>.
                                site_result
                            } else {
                                self.mapped_route_result(
                                    transform,
                                    request.selector,
                                    generics,
                                    site_pack,
                                    site_result,
                                    site_kind,
                                    site_arm_results.as_deref(),
                                )?
                            };
                            // Admitted mapped route monotonicity: the selected
                            // exposed arm refines the exposed Site.
                            if !self.mapped_capture_result_refines(exposed_result, exposed_site_result) {
                                let mut types = crate::typing::relation::RuntimeTypes::new(&self.runtime_typing_context, &self.typing_registry);
                                let selected = types.ty(exposed_result).map(|id| types.store.format_type(id));
                                let site = types.ty(exposed_site_result).map(|id| types.store.format_type(id));
                                let source = types.ty(result_type).map(|id| types.store.format_type(id));
                                return Err(RuntimeError::Internal(format!(
                                    "selected exposed arm does not refine its exposed route result (selector={}, source={source:?}, selected={selected:?}, site={site:?}, caller_exposed={site_contract_is_exposed})",
                                    self.resolve_symbol(request.selector),
                                )).into());
                            }
                            exposed_site_result
                        }
                        InterceptionSiteMode::Checked => site_result,
                    };
                    let site_key = self.call_key_type(
                        transform.exposed_surface,
                        request.selector,
                        generics,
                        crate::typing::overlay::RuntimeCallKeyPack::Caller(site_pack),
                        site_result,
                        site_kind,
                        None,
                    );
                    let exposed_arm_key = self.call_key_type(
                        transform.exposed_surface,
                        request.selector,
                        generics,
                        crate::typing::overlay::RuntimeCallKeyPack::Caller(exposed_arm_pack),
                        exposed_result,
                        crate::typing::overlay::RuntimeCallEvidenceKind::InterceptedArm,
                        Some(arm_key),
                    );
                    (site_key, site_result, Some(exposed_arm_key), Some(exposed_result))
                }
            };
            let call = InterceptionCall {
                target: request.target,
                selector: request.selector,
                arguments: request.arguments.clone().into_boxed_slice(),
                type_arguments: generics.into(),
                arm: resolved.as_ref().map(|target| target.arm),
                requires_lowering,
                argument_map: transform.and_then(|transform| transform.argument_map),
                argument_types: match structural_route {
                    Some(route) => route.selected_arguments.into_iter().map(Some).collect(),
                    None => {
                        resolved
                            .ok_or_else(|| RuntimeError::Internal("missing resolved source argument contract".into()))?
                            .instantiated
                            .argument_types
                    }
                },
                result_type,
                surface: request.surface,
                site_key,
                arm_key,
                exposed_arm_key,
                exposed_result,
                site_contract: contract,
                site_result,
                site_mode,
                site_viewer_module: request.site_viewer_module,
                id: self.interception_state.next(),
                parent_continuation: self.interception_state.active_continuations.last().copied(),
                access_class: request.access_class,
                access_origin: request.access_origin,
            };
            if self.interception_state.trace.is_some() {
                let receiver = crate::typing::reify::runtime_type_of_value(self, request.target);
                let actuals = request
                    .arguments
                    .iter()
                    .map(|argument| crate::typing::reify::runtime_type_of_value(self, *argument))
                    .collect::<Vec<_>>();
                self.trace_interception_enter(&call, site_pack, &lanes, receiver, &actuals);
            }
            let class = self.interception_class(telos_native_meta::UniverseKey::Invocation)?;
            Ok(Value::obj(self.heap.alloc(Object::Interception(Box::new(InterceptionObject {
                class,
                indices: if requires_lowering {
                    let exposed_surface = transform
                        .ok_or_else(|| RuntimeError::Internal("missing argument transformation".into()))?
                        .exposed_surface;
                    Box::new([
                        exposed_surface,
                        call.site_key,
                        call.exposed_arm_key.ok_or_else(|| RuntimeError::Internal("missing exposed arm".into()))?,
                    ])
                } else {
                    Box::new([call.surface, call.site_key, call.arm_key])
                },
                payload: InterceptionPayload::Invocation {
                    call: Arc::new(call),
                    source_view: false,
                    message: None,
                },
            })))))
        })();
        self.truncate_native_roots(roots);
        result
    }

    /// `Pack` type of `lanes` laid out by `selector`'s physical slots.
    pub(super) fn selector_pack_type(&mut self, selector: Symbol, lanes: &[RuntimeTypeRef]) -> RuntimeTypeRef {
        let selector = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
        let assigned = matches!(
            selector.kind,
            telos_common::selector::SelectorKind::Setter | telos_common::selector::SelectorKind::SubscriptSet
        );
        let mut elements = selector
            .slots
            .iter()
            .zip(lanes.iter())
            .map(|(slot, ty)| crate::typing::overlay::RuntimeTupleElement {
                label: match slot {
                    telos_common::selector::SelectorSlot::Label(label) => Some(label.clone().into_boxed_str()),
                    _ => None,
                },
                ty: *ty,
            })
            .collect::<Vec<_>>();
        if assigned && elements.len() < lanes.len() {
            if let Some(ty) = lanes.get(selector.slots.len()) {
                elements.push(crate::typing::overlay::RuntimeTupleElement { label: None, ty: *ty });
            }
        }
        self.runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice()))
    }

    /// The caller's already-fixed route `G`, read from the callee environment
    /// a statically bound generic send supplied (INT-G-PRESERVED).
    fn caller_fixed_generics(
        &mut self,
        target: Value,
        selection: &ArmSelection,
        selector: Symbol,
        environment: RuntimeTypeEnvironmentId,
    ) -> Option<Vec<RuntimeTypeRef>> {
        if environment == RuntimeTypeEnvironmentId::EMPTY {
            return None;
        }
        let class = match selection {
            ArmSelection::Receiver => target.class(self),
            ArmSelection::Surface { class, .. } => *class,
        };
        let capture = self.capture_dispatch_world();
        let candidates = match capture.world().lookup_method(&self.heap, class, selector)? {
            super::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms.iter().copied().collect::<Option<Vec<_>>>()?,
            super::dispatch_world::WorldMethodBinding::Direct(method) => vec![method],
        };
        crate::primitive::route_reflection::fixed_route_generics_in_environment(self, &candidates, environment)
    }

    pub(crate) fn surface_receiver_type(&self, mut handle: RuntimeTypeRef) -> RuntimeTypeRef {
        loop {
            match handle {
                RuntimeTypeRef::Overlay(id) => match self.runtime_typing_context.overlay.type_node(id) {
                    Some(crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(inner)) => handle = *inner,
                    _ => return handle,
                },
                RuntimeTypeRef::Base { pool, node } => {
                    if let Some(entry) = self.typing_registry.get_pool(pool).and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                        && let telos_type_meta::type_node::TypeNode::TypeMemberProjection(projection) = &entry.form
                        && projection.arguments.is_empty()
                        && matches!(&projection.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if &**name == "Surface")
                    {
                        handle = RuntimeTypeRef::Base {
                            pool,
                            node: projection.subject,
                        };
                        continue;
                    }
                    return handle;
                }
            }
        }
    }

    /// Declared Site contract of a proven send against `S`'s route under the
    /// fixed `G`: per-slot join of every arm's parameter type and the join of
    /// every arm's result.
    ///
    /// The checker bound the send against this route, and the selected arm is
    /// one of its arms, so the selected `Arm::Result` refines the joined
    /// result by construction. A slot or result that some arm does not
    /// publish falls back to the selected arm's lane and to `Any`; neither is
    /// a fact derived from the selected arm's result.
    fn surface_route_site(
        &mut self,
        selector: Symbol,
        receiver_type: Option<RuntimeTypeRef>,
        resolved: &ResolvedTarget,
        arm_lanes: &[RuntimeTypeRef],
    ) -> PhResult<(RuntimeTypeRef, RuntimeTypeRef, Option<Vec<RuntimeTypeRef>>)> {
        let arity = arm_lanes.len();
        let exact_selector = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
        let mut lanes: Vec<Option<Vec<RuntimeTypeRef>>> = vec![Some(Vec::new()); arity];
        let mut results: Option<Vec<RuntimeTypeRef>> = Some(Vec::new());
        for &arm in &resolved.candidates {
            let (arguments, result) = crate::primitive::route_reflection::instantiate_route_arm_contract_with_receiver(
                self,
                &resolved.candidates,
                arm,
                &resolved.generics,
                receiver_type,
                &exact_selector,
                arity,
                "interception site",
            )?;
            for (lane, declared) in lanes.iter_mut().zip(arguments.iter()) {
                match (lane.as_mut(), declared) {
                    (Some(members), Some(declared)) => members.push(*declared),
                    _ => *lane = None,
                }
            }
            match (results.as_mut(), result) {
                (Some(members), Some(result)) => members.push(result),
                _ => results = None,
            }
        }
        let lanes = lanes
            .into_iter()
            .zip(arm_lanes.iter())
            .map(|(members, fallback)| members.map_or(*fallback, |members| self.runtime_join(members)))
            .collect::<Vec<_>>();
        let pack = self.selector_pack_type(selector, &lanes);
        let result = match results.as_ref() {
            Some(members) => self.runtime_join(members.clone()),
            None => self
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Any".into())),
        };
        Ok((pack, result, results))
    }

    /// Union of `members` with duplicates removed; a single member is itself.
    fn runtime_join(&mut self, mut members: Vec<RuntimeTypeRef>) -> RuntimeTypeRef {
        let mut unique = Vec::with_capacity(members.len());
        for member in members.drain(..) {
            if !unique.contains(&member) {
                unique.push(member);
            }
        }
        match unique.as_slice() {
            [single] => *single,
            _ => self
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(unique.into_boxed_slice())),
        }
    }

    /// Exact selector of the call key bound to `parameter` in the active
    /// runtime type environment (`P::Sel`). Non-key bindings fail closed.
    pub(crate) fn call_key_selector_binding(&self, parameter: &telos_type_meta::StableTypeParameterRef) -> Result<Symbol, RuntimeError> {
        let environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(RuntimeTypeEnvironmentId::EMPTY);
        let binding = self
            .runtime_type_environments
            .get(environment)
            .and_then(|environment| environment.get(parameter))
            .ok_or_else(|| RuntimeError::Internal(format!("no active runtime type binding for {parameter:?}")))?;
        match crate::typing::inspect::overlay_node(&self.runtime_typing_context, binding) {
            Some(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key)) => Ok(key.selector),
            _ => Err(RuntimeError::Message(format!(
                "runtime type binding for {parameter:?} is not a ground call key"
            ))),
        }
    }

    /// Interns a ground runtime `CallKey<S, Sel, G, A>`.
    pub(super) fn call_key_type(
        &mut self,
        surface: RuntimeTypeRef,
        selector: Symbol,
        generics: &[RuntimeTypeRef],
        pack: crate::typing::overlay::RuntimeCallKeyPack,
        result: RuntimeTypeRef,
        kind: crate::typing::overlay::RuntimeCallEvidenceKind,
        source: Option<RuntimeTypeRef>,
    ) -> RuntimeTypeRef {
        self.runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(Box::new(
                crate::typing::overlay::RuntimeCallKey {
                    surface,
                    selector,
                    generics: generics.into(),
                    pack,
                    result,
                    kind,
                    source,
                },
            )))
    }

    /// Result of a proven exposed route: the source route result mapped arm
    /// by arm. `MapResults<FR>` rebuilds each arm, so a route result that is
    /// the union of its arms' results maps to the union of `FR` of each
    /// member; a single result maps to `FR` of it.
    fn mapped_route_result(
        &mut self,
        transform: &crate::vm::proxy::ProxyTransformSpec,
        selector: Symbol,
        generics: &[RuntimeTypeRef],
        site_pack: RuntimeTypeRef,
        site_result: RuntimeTypeRef,
        site_kind: crate::typing::overlay::RuntimeCallEvidenceKind,
        source_arm_results: Option<&[RuntimeTypeRef]>,
    ) -> Result<RuntimeTypeRef, RuntimeError> {
        let members = source_arm_results
            .map(|results| results.to_vec())
            .unwrap_or_else(|| self.union_members(site_result).unwrap_or_else(|| vec![site_result]));
        let mut mapped = Vec::with_capacity(members.len());
        for member in members {
            let key = self.call_key_type(
                transform.source_surface,
                selector,
                generics,
                crate::typing::overlay::RuntimeCallKeyPack::Caller(site_pack),
                member,
                site_kind,
                None,
            );
            mapped.push(self.ground_transformed_result(transform, key)?);
        }
        Ok(match mapped.as_slice() {
            [single] => *single,
            _ => self
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(mapped.into_boxed_slice())),
        })
    }

    /// Members of a runtime union type, or `None` when `ty` is not a union.
    fn union_members(&self, ty: RuntimeTypeRef) -> Option<Vec<RuntimeTypeRef>> {
        match ty {
            RuntimeTypeRef::Overlay(_) => match crate::typing::inspect::overlay_node(&self.runtime_typing_context, ty)? {
                crate::typing::overlay::RuntimeOverlayTypeNode::Union(members) => Some(members.to_vec()),
                _ => None,
            },
            RuntimeTypeRef::Base { pool, node } => match &self.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form {
                telos_type_meta::type_node::TypeNode::Union(members) => Some(members.iter().map(|node| RuntimeTypeRef::Base { pool, node: *node }).collect()),
                _ => None,
            },
        }
    }

    /// `FR<key::Result>` of a transforming proxy: the canonical mapped-result
    /// law grounded against `key`. This is the mapping derivation's result
    /// rule (`ExposedArm::Result == FR<ExposedArm::Source::Result>`), not a
    /// lookup of a corresponding arm: no Rekey exists (XFORM-NO-REKEY).
    fn ground_transformed_result(&mut self, transform: &crate::vm::proxy::ProxyTransformSpec, key: RuntimeTypeRef) -> Result<RuntimeTypeRef, RuntimeError> {
        crate::typing::environment::ground_mapped_result(
            transform.mapped_result,
            transform.arm_parameter.clone(),
            key,
            &transform.law_environment,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Message("transforming proxy cannot ground the selected arm's mapped result".into()))
    }

    /// Live proven send of the handler requirement (PROXY-HANDLER-LIVE).
    ///
    /// The proxy retains the conformance application (the compiler-selected
    /// requirement callable, the impl bindings and the conformance slots its
    /// creating call proved), never a frozen body. Each delivery resolves that
    /// callable on the interceptor in the dispatch world current at this send,
    /// so a legitimate subclass or behavior update is observed. Resolution is
    /// keyed by the selected callable's identity, never by selector text
    /// (PROXY-NO-TEXT-FALLBACK). `Site` and `Arm` bind to the ground call keys
    /// built at capture by binder position of the requirement
    /// (PROXY-HANDLER-GROUND).
    #[allow(clippy::too_many_arguments)]
    fn begin_generated_interception_handler(
        &mut self,
        interceptor: Value,
        receiver_index: usize,
        call: &Arc<InterceptionCall>,
        expected: RuntimeTypeRef,
        handler: &GeneratedProxyHandler,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
    ) -> VmDriveResult<(ControlId, CallOutcome)> {
        crate::vm_counter!(self, interception.handler_entries);
        let source_range = telos_common::range::SourceRange::default();
        let capture = self.capture_dispatch_world_for_send_site(source_range);
        // PROXY-HANDLER-LIVE: the nearest certified conformance on the
        // interceptor's class chain wins over the proven one.
        let live = self.live_handler_override(interceptor, &handler.live);
        let binding = match (live, handler.callable.as_ref()) {
            (Some(candidate), _) => self.resolve_selected_conformance_method_in_world(&candidate.callable, &candidate.callable.selector, &capture)?,
            (None, Some(callable)) => self.resolve_conformance_method_in_world(callable, &callable.selector, interceptor, &capture)?,
            (None, None) => super::dispatch_world::WorldMethodBinding::capture(&self.heap, handler.witness.method),
        };
        let method = binding.head();
        let (site_parameter, arm_parameter) = if method == handler.witness.method {
            (handler.site_parameter.clone(), handler.arm_parameter.clone())
        } else {
            // A live override binds its own parameters; the requirement's
            // Site/Arm roles keep their binder positions.
            let binder = crate::primitive::route_reflection::method_binder_parameters(self, method)
                .ok_or_else(|| RuntimeError::Message("live interception handler publishes no generic binder".into()))?;
            if binder.len() != handler.binder_arity {
                return Err(RuntimeError::Message("live interception handler does not bind the requirement's Site/Arm".into()).into());
            }
            (binder[handler.site_position].clone(), binder[handler.arm_position].clone())
        };
        let mut type_environment = self
            .runtime_type_environments
            .get(handler.witness.type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("interception handler evidence type environment is unavailable".into()))?;
        // A live candidate conformance binds its own impl binders to the
        // proven conformance's bindings at the same trait-argument position.
        // Its conformance slots are empty: candidates carry no where clauses.
        let conformance_environment = match live {
            Some(candidate) => {
                for (renamed, original) in candidate.binder_renames.iter() {
                    if let Some(value) = type_environment.get(original) {
                        type_environment = type_environment
                            .with_binding_checked(renamed.clone(), value)
                            .ok_or_else(|| RuntimeError::Internal("live interception handler impl binder disagrees with the proven conformance".into()))?;
                    }
                }
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY
            }
            None => handler.witness.conformance_environment,
        };
        let type_environment = type_environment
            .with_binding_checked(site_parameter, call.site_key)
            .and_then(|environment| environment.with_binding_checked(arm_parameter, call.exposed_arm_key.unwrap_or(call.arm_key)))
            .ok_or_else(|| RuntimeError::Internal("interception handler evidence already binds Site or Arm differently".into()))?;
        let type_environment = self.runtime_type_environments.intern(type_environment);

        let selector = self.heap.method(method).signature.selector;
        let layout = self.invocation_layout_for_selector(selector, 1)?;
        // The handler is a VM-owned control, never a nested Rust drive: its
        // post-handler checks run in `ControlPhase::InterceptionHandler`
        // when the handler frame (or a synchronous native handler) returns.
        let floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        // A stub activated directly inside a `Proceed` activation (same
        // floor and window) completes into that Proceed, so stacked layers
        // chain without host recursion.
        let destination = match self.control_stack.top() {
            Some(outer)
                if matches!(outer.phase, ControlPhase::InterceptionProceed { .. }) && outer.callback_floor == floor && outer.stack_base == receiver_index =>
            {
                ControlDestination::ControlActivation { id: outer.id }
            }
            _ => ControlDestination::StackOperand { target_index: receiver_index },
        };
        let id = self.control_stack.push(
            owner,
            receiver_index,
            floor,
            (access_class, access_origin),
            source_range,
            destination,
            ControlPhase::InterceptionHandler {
                call: Arc::clone(call),
                expected,
            },
        );
        let view = ArgumentView::from_layout(receiver_index, layout, access_class, access_origin);
        let outcome = self.activate_captured_binding_as_with_environment(interceptor, &binding, view, source_range, type_environment, conformance_environment);
        match outcome {
            Ok(outcome) => Ok((id, outcome)),
            Err(error) => {
                self.discard_control(id);
                Err(error)
            }
        }
    }

    /// Removes control `id` when it is still the innermost record.
    pub(super) fn discard_control(&mut self, id: ControlId) {
        if self.control_stack.top().is_some_and(|top| top.id == id) {
            self.control_stack.pop();
        }
    }

    /// Nearest compiler-certified handler conformance on the interceptor's
    /// runtime class chain (PROXY-HANDLER-LIVE).
    ///
    /// The walk starts at the interceptor's class and stops at the class the
    /// proven conformance targets: `None` means the proven conformance itself
    /// is the nearest one. Only classes on that chain are considered, so an
    /// unrelated class with its own conformance, or a subclass that merely
    /// declares a method with the requirement's selector, is never chosen
    /// (PROXY-NO-TEXT-FALLBACK).
    fn live_handler_override<'h>(
        &self,
        interceptor: Value,
        live: &'h crate::modules::semantic_lowering::InterceptionHandlerLiveSpec,
    ) -> Option<&'h crate::modules::semantic_lowering::InterceptionHandlerOverrideSpec> {
        if live.overrides.is_empty() {
            return None;
        }
        let proven = self.resolve_declaration_class(live.proven_target.as_ref()?).ok()?;
        let mut class = Some(interceptor.class(self));
        while let Some(current) = class {
            if current == proven {
                return None;
            }
            if let Some(candidate) = live
                .overrides
                .iter()
                .find(|candidate| self.resolve_declaration_class(&candidate.target).ok() == Some(current))
            {
                return Some(candidate);
            }
            class = self.heap.class(current).superclass;
        }
        None
    }

    /// Captures the call and delivers the invocation to the proxy's proven
    /// handler requirement.
    ///
    /// The handler's `Site` and `Arm` are the ground call keys built at
    /// capture (INT-REIFIED), so the handler runs under a fully fixed `G` and
    /// its `Arm::Result` reduces through the key. No erased instantiation is
    /// ever inferred (INT-NO-ERASURE), and no handler is found by selector
    /// text.
    ///
    /// The delivery is trampolined: the stub's window `[receiver_index..]` is
    /// replaced by the handler call and a VM-owned
    /// `ControlPhase::InterceptionHandler` finishes it, so stacked layers
    /// consume no host stack. Returns with either the result at
    /// `receiver_index` (synchronous handler) or the handler frame pushed.
    pub(crate) fn begin_interception_delivery(
        &mut self,
        interceptor: Value,
        handler: &Arc<GeneratedProxyHandler>,
        request: InterceptionRequest,
        pre_specialized_arms: Option<PreSpecializedProxyArms<'_>>,
        receiver_index: usize,
    ) -> VmDriveResult<()> {
        let access_class = request.access_class;
        let access_origin = request.access_origin;
        let transform = request.transform.clone();
        let expected_kind = if transform.is_some() {
            InterceptionHandlerKind::Transformer
        } else {
            InterceptionHandlerKind::Interceptor
        };
        if handler.kind != expected_kind {
            return Err(RuntimeError::Internal(format!(
                "generated proxy delivers to a {expected_kind:?} handler where a {:?} is required",
                handler.kind
            ))
            .into());
        }
        let invocation = self.capture_intercepted_call_inner(request, pre_specialized_arms)?;
        // Root the capture, then build the handler window in place.
        self.stack.truncate(receiver_index);
        self.stack.push(interceptor);
        self.stack.push(invocation);
        let call = self.interception_call(invocation, false)?;
        // A transforming handler receives the `Transformation` capability
        // over the same captured call.
        if transform.is_some() {
            let transformation = self.transformation_capability(invocation)?;
            self.stack[receiver_index + 1] = transformation;
        }
        // Ordinary: `Arm::Result`. Transforming: the selected exposed
        // arm's `ExposedArm::Result`, built before the handler runs and
        // independently of its declared return type.
        let expected = call.exposed_result.unwrap_or(call.result_type);
        let (id, outcome) = self.begin_generated_interception_handler(interceptor, receiver_index, &call, expected, handler, access_class, access_origin)?;
        match outcome {
            CallOutcome::EnteredFrame | CallOutcome::EnteredControl | CallOutcome::SwitchedFiber => Ok(()),
            CallOutcome::Returned(value) => {
                // Synchronous handler: complete the control inline.
                self.discard_control(id);
                self.finish_interception_handler(&call, expected, value)?;
                // The value lands in the stub's window; a chained Proceed
                // completes it from its own activation site.
                self.stack.truncate(receiver_index);
                self.stack.push(value);
                Ok(())
            }
        }
    }

    /// Post-handler checks of a generated proxy delivery: the handler's value
    /// against the selected arm's result authority, then the outer boundary of
    /// a checked site.
    pub(super) fn finish_interception_handler(&mut self, call: &InterceptionCall, expected: RuntimeTypeRef, value: Value) -> PhResult<()> {
        crate::vm_counter!(self, interception.handler_result_checks);
        self.trace_value_event("handler_return", call, value, None);
        self.check_interception_value_as(value, expected, call.access_origin)?;
        // A checked exposed site keeps the outer check against its
        // `Site::Result` (XFORM-CHECKED-RESULT).
        self.check_checked_site_boundary(call, value)
    }

    /// Post-target checks of a `Proceed` activation (ROUTE-MONOTONE).
    pub(super) fn finish_interception_proceed(
        &mut self,
        call: &InterceptionCall,
        token: ContinuationToken,
        proceed_id: Option<String>,
        value: Value,
    ) -> PhResult<()> {
        crate::vm_counter!(self, interception.proceed_result_checks);
        if let Some(proceed_id) = proceed_id {
            self.trace_target_return(call, token, proceed_id, value);
        }
        // A fresh, more-specific arm still returns Arm::Result under the
        // creator authority that selected the retained source route.
        self.check_interception_value_as(value, call.result_type, call.access_origin)?;
        Ok(())
    }

    /// INT-CHECKED-SITE-RESULT: the outer boundary of a checked site checks
    /// the handler's final value against the caller's `Site::Result`. A
    /// proven site needs no check (INT-PROVEN-SITE-RESULT).
    fn check_checked_site_boundary(&mut self, call: &InterceptionCall, value: Value) -> PhResult<()> {
        if call.site_mode != InterceptionSiteMode::Checked {
            self.trace_value_event("deliver", call, value, Some("none"));
            return Ok(());
        }
        match self.check_result_boundary(call.selector, value, call.site_result, call.site_viewer_module, "interception boundary") {
            Ok(_) => {
                self.trace_value_event("deliver", call, value, Some("site_result"));
                Ok(())
            }
            Err(err) => {
                if matches!(err, crate::error::PhError::Runtime(RuntimeError::Raise { .. })) {
                    self.trace_value_event("boundary_reject", call, value, Some("site_result"));
                }
                Err(err)
            }
        }
    }

    /// Wraps a captured transformed call in the VM-constructed
    /// `Transformation<S, FA, FR, Site, ExposedArm>` capability.
    ///
    /// Both hidden fields hold the one captured call: `_site` views it at the
    /// exposed surface (`arguments`, `message`, `typeArguments`) and `_source`
    /// at the source surface with `ExposedArm::Source` as its arm (`proceed`,
    /// `forward`, `continuation`). Source code cannot construct the value.
    fn transformation_capability(&mut self, invocation: Value) -> PhResult<Value> {
        let ids = telos_semantic::core_surface::identity::DispatchUniverseIds::new();
        let class = self.resolve_declaration_class(&ids.transformation)?;
        let field_count = self.heap.class(class).field_count;
        if field_count != 2 {
            return Err(RuntimeError::Internal(format!(
                "Universe Transformation must declare exactly its two hidden fields, found {field_count}"
            ))
            .into());
        }
        let call = self.interception_call(invocation, false)?;
        let roots = self.stack.len();
        let source = if call.requires_lowering {
            let invocation_class = self.interception_class(telos_native_meta::UniverseKey::Invocation)?;
            let source = Value::obj(self.heap.alloc(Object::Interception(Box::new(InterceptionObject {
                class: invocation_class,
                indices: Box::new([call.surface, call.arm_key, call.arm_key]),
                payload: InterceptionPayload::Invocation {
                    call,
                    source_view: true,
                    message: None,
                },
            }))));
            self.stack.push(source);
            source
        } else {
            invocation
        };
        let mut instance = crate::heap::InstanceObject::new(class, field_count);
        instance.slots[0] = invocation;
        instance.slots[1] = source;
        let result = Value::obj(self.heap.alloc(Object::Instance(instance)));
        self.truncate_native_roots(roots);
        Ok(result)
    }

    /// The result index `R` of a Checked send's `Message<TSel, A, R>`
    /// contract, split from the Message when the site was lowered.
    pub(crate) fn checked_site_expected_result(
        &mut self,
        contract: &crate::chunk::CheckedCallSiteSpec,
        caller_environment: RuntimeTypeEnvironmentId,
    ) -> PhResult<RuntimeTypeRef> {
        Ok(self.checked_site_index_type(contract, contract.result, caller_environment)?)
    }

    pub(crate) fn interception_call(&self, receiver: Value, proceed: bool) -> Result<Arc<InterceptionCall>, RuntimeError> {
        let expected = if proceed { "Proceed" } else { "Invocation" };
        let object = receiver.as_obj().and_then(|id| self.heap.try_get(id));
        match object {
            Some(Object::Interception(object)) => match (&object.payload, proceed) {
                (InterceptionPayload::Invocation { call, .. }, false) | (InterceptionPayload::Proceed { call, .. }, true) => Ok(Arc::clone(call)),
                _ => Err(RuntimeError::Type {
                    expected,
                    found: receiver.type_name(),
                }),
            },
            _ => Err(RuntimeError::Type {
                expected,
                found: receiver.type_name(),
            }),
        }
    }

    fn interception_source_view(&self, value: Value) -> bool {
        matches!(value.as_obj().and_then(|id| self.heap.try_get(id)),
            Some(Object::Interception(object)) if matches!(&object.payload, InterceptionPayload::Invocation { source_view: true, .. }))
    }

    pub(crate) fn interception_argument_view(&self, receiver: Value) -> Result<Arc<InterceptionCall>, RuntimeError> {
        let call = self.interception_call(receiver, false)?;
        if call.requires_lowering && self.interception_source_view(receiver) {
            return Err(RuntimeError::NotAllowed("source argument values do not exist before lowering".into()));
        }
        Ok(call)
    }

    /// Creates a repeatable continuation retaining the complete selected-arm contract.
    ///
    /// The continuation's declared-arm contract is registered as a persistent
    /// world dependency (INT-PROCEED-ESCAPABLE, WORLD-PROOF-STABLE). The VM
    /// registry holds it weakly, so the dependency is released exactly when
    /// the `Proceed` is collected.
    pub fn capture_proceed(&mut self, invocation: Value) -> Result<Value, RuntimeError> {
        let call = self.interception_call(invocation, false)?;
        if call.requires_lowering && !self.interception_source_view(invocation) {
            return Err(RuntimeError::NotAllowed("exposed invocation cannot mint a source continuation".into()));
        }
        let roots = self.stack.len();
        self.stack.push(invocation);
        let result = (|| {
            let class = self.interception_class(telos_native_meta::UniverseKey::Proceed)?;
            let lease = Arc::new(ContinuationLease {
                target_class: call.target.class(self),
                selector: call.selector,
                type_arguments: call.type_arguments.clone(),
                arity: call.arguments.len(),
                result: call.result_type,
            });
            let leases = &mut self.interception_state.leases;
            leases.retain(|lease| lease.strong_count() != 0);
            leases.push(Arc::downgrade(&lease));
            Ok(Value::obj(self.heap.alloc(Object::Interception(Box::new(InterceptionObject {
                class,
                indices: Box::new([call.surface, call.arm_key]),
                payload: InterceptionPayload::Proceed { call, lease },
            })))))
        })();
        self.truncate_native_roots(roots);
        result
    }

    /// `Site::Generics` as a `PositionalPack<TypeDescriptor>`. Leaves its
    /// temporaries on the stack; callers restore their saved length.
    pub(crate) fn interception_type_argument_pack(&mut self, call: &InterceptionCall) -> PhResult<Value> {
        let mut generics = Vec::with_capacity(call.type_arguments.len());
        for &argument in &call.type_arguments {
            let descriptor = crate::typing::descriptor_materialize::reify_runtime_type(self, argument)
                .map_err(|error| RuntimeError::Message(format!("interception type argument cannot be reified: {error:?}")))?;
            self.stack.push(descriptor);
            generics.push(descriptor);
        }
        crate::product::finish_tuple_value(self, generics, Vec::new())
    }

    pub(crate) fn interception_message(&mut self, receiver: Value) -> PhResult<Value> {
        let call = self.interception_argument_view(receiver)?;
        if let Some(Object::Interception(object)) = receiver.as_obj().and_then(|id| self.heap.try_get(id))
            && let InterceptionPayload::Invocation { message: Some(message), .. } = &object.payload
        {
            return Ok(*message);
        }
        let roots = self.stack.len();
        self.stack.push(receiver);
        let result = (|| {
            let generics = self.interception_type_argument_pack(&call)?;
            self.stack.push(generics);
            let message = self.reify_message_parts(call.selector, &call.arguments, generics, call.site_contract.as_deref())?;
            if let Some(Object::Interception(object)) = receiver.as_obj().map(|id| self.heap.get_mut(id))
                && let InterceptionPayload::Invocation { message: cached, .. } = &mut object.payload
            {
                *cached = Some(message);
            }
            Ok(message)
        })();
        self.truncate_native_roots(roots);
        result
    }

    pub(crate) fn check_interception_value(&mut self, value: Value, expected: RuntimeTypeRef) -> Result<(), RuntimeError> {
        self.check_interception_value_with_viewer(value, expected, None)
    }

    /// Checks a target against the captured source contract.
    ///
    /// An ordinary generated proxy carries authenticated construction evidence
    /// that it exposes exactly its retained source S under the creator
    /// authority. That evidence is required for stacked generic proxies whose
    /// generic route contracts cannot be materialized as ordinary row arms.
    /// It is deliberately unavailable to mapped proxies, attenuated
    /// capabilities, or a caller with different lexical/class authority.
    fn check_interception_target_as(
        &mut self,
        value: Value,
        expected: RuntimeTypeRef,
        access_class: Option<ClassId>,
        origin: RuntimeAccessOrigin,
    ) -> Result<(), RuntimeError> {
        crate::vm_counter!(self, interception.target_surface_checks);
        let construction_proves_source = value
            .as_obj()
            .and_then(|id| self.heap.try_get(id))
            .and_then(|object| match object {
                Object::Instance(instance) => instance.proxy_state.as_ref(),
                _ => None,
            })
            .is_some_and(|state| {
                state.handler.is_some()
                    && state.transform.is_none()
                    && state.access_class == access_class
                    && state.access_origin == origin
                    && crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, state.source_surface, expected)
            });
        if construction_proves_source {
            return Ok(());
        }
        self.check_interception_value_as(value, expected, origin)
    }

    /// Checks one interception-owned value contract under captured lexical
    /// authority when that authority has an exact module identity.
    ///
    /// RuntimeAccessOrigin may also represent project-only authority (for
    /// example Universe natives). There is no sound ModuleId to invent in that
    /// case, so this deliberately falls back to the existing no-viewer check.
    pub(super) fn check_interception_value_as(&mut self, value: Value, expected: RuntimeTypeRef, origin: RuntimeAccessOrigin) -> Result<(), RuntimeError> {
        crate::vm_counter!(self, interception.value_contract_checks);
        match self.interception_membership_as(value, expected, origin) {
            ReflectedMembership::Member => Ok(()),
            ReflectedMembership::NotMember => Err(RuntimeError::Message("value does not satisfy the selected interception contract".into())),
            ReflectedMembership::Unavailable => Err(RuntimeError::Message(
                "interception contract requires unavailable runtime membership evidence".into(),
            )),
        }
    }

    fn interception_membership_as(&mut self, value: Value, expected: RuntimeTypeRef, origin: RuntimeAccessOrigin) -> ReflectedMembership {
        let Ok(viewer) = self.membership_viewer_for_origin(origin) else {
            return ReflectedMembership::Unavailable;
        };
        crate::typing::membership::reflected_value_membership_with_viewer(self, value, expected, viewer.as_ref())
    }

    fn check_interception_value_with_viewer(
        &mut self,
        value: Value,
        expected: RuntimeTypeRef,
        viewer: Option<&telos_modules::ModuleId>,
    ) -> Result<(), RuntimeError> {
        match crate::typing::membership::reflected_value_membership_with_viewer(self, value, expected, viewer) {
            ReflectedMembership::Member => Ok(()),
            ReflectedMembership::NotMember => Err(RuntimeError::Message("value does not satisfy the selected interception contract".into())),
            ReflectedMembership::Unavailable => Err(RuntimeError::Message(
                "interception contract requires unavailable runtime membership evidence".into(),
            )),
        }
    }

    /// Starts a fresh target send with fixed `G` and captured lexical authority.
    ///
    /// `target` replaces the captured target for `forward(to:)` and must
    /// satisfy the captured surface `S`. `replacement` is an `Arm::Arguments`
    /// Pack checked against the captured arm contract.
    pub(crate) fn resume_interception(
        &mut self,
        receiver_index: usize,
        capability: Value,
        target: Option<Value>,
        replacement: Option<Value>,
        proceed: bool,
        explicit_target_authority: Option<(Option<ClassId>, RuntimeAccessOrigin)>,
    ) -> VmDriveResult<CallOutcome> {
        crate::vm_counter!(self, interception.continuation_entries);
        if target.is_some() != explicit_target_authority.is_some() {
            return Err(RuntimeError::Internal("explicit interception target and forwarding authority must be supplied together".into()).into());
        }
        let call = self.interception_call(capability, proceed)?;
        if call.requires_lowering && (replacement.is_none() || (!proceed && !self.interception_source_view(capability))) {
            return Err(RuntimeError::NotAllowed("source activation requires explicitly lowered arguments and source authority".into()).into());
        }
        let (target_membership_class, target_membership_origin) = explicit_target_authority.unwrap_or((call.access_class, call.access_origin));
        let target = match target {
            Some(target) => {
                self.check_interception_target_as(target, call.surface, target_membership_class, target_membership_origin)?;
                target
            }
            None => call.target,
        };
        let arguments = match replacement {
            Some(pack) => self.selector_pack_arguments(call.selector, pack)?,
            None => call.arguments.to_vec(),
        };
        if arguments.len() != call.argument_types.len() {
            return Err(RuntimeError::Message("replacement arguments have the wrong interception shape".into()).into());
        }
        for (&argument, expected) in arguments.iter().zip(call.argument_types.iter()) {
            if let Some(expected) = *expected {
                self.check_interception_value_as(argument, expected, target_membership_origin)?;
            }
        }
        let (target_access_class, target_access_origin) = explicit_target_authority.unwrap_or((call.access_class, call.access_origin));
        // The native window `[receiver_index..]` becomes the target send's
        // window, so the activation below needs no host frame.
        self.stack.truncate(receiver_index);
        self.stack.push(target);
        self.stack.extend_from_slice(&arguments);
        let resolved = self.resolve_interception_target(
            target,
            call.selector,
            &arguments,
            GenericSupply::Fixed(call.type_arguments.to_vec()),
            target_access_class,
            target_access_origin,
            "interception target send",
        )?;
        self.require_interception_result_refinement(resolved.instantiated.result_type, call.result_type, "interception target send")?;
        // Every activation is a fresh live send with its own token; an
        // interception it reaches records the token as its parent.
        let token = ContinuationToken {
            fiber_seq: self.heap.fiber(self.current).seq,
            frame_index: u32::try_from(self.frames.len()).unwrap_or(u32::MAX),
            generation: self.world_version,
            ordinal: self.interception_state.next(),
        };
        let proceed_id = self.trace_proceed_select(&call, token, &resolved, &arguments);
        let layout = self.invocation_layout_for_selector(call.selector, arguments.len())?;
        self.interception_state.active_continuations.push(token);
        // `InterceptionProceed` owns the token and the post-target checks on
        // every exit, including a raise unwinding through it.
        let floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        let source_range = telos_common::range::SourceRange::default();
        let id = self.control_stack.push(
            owner,
            receiver_index,
            floor,
            (target_access_class, target_access_origin),
            source_range,
            ControlDestination::StackOperand { target_index: receiver_index },
            ControlPhase::InterceptionProceed {
                call: Arc::clone(&call),
                token,
                proceed_id: proceed_id.clone(),
            },
        );
        let view = ArgumentView::from_layout(receiver_index, layout, target_access_class, target_access_origin);
        let outcome = self.activate_captured_method_as_with_environment(
            target,
            resolved.arm,
            view,
            source_range,
            resolved.instantiated.environment,
            resolved.conformance_environment,
        );
        match outcome {
            Err(error) => {
                self.discard_control(id);
                self.interception_state.release_continuation(token);
                Err(error)
            }
            Ok(CallOutcome::Returned(value)) => {
                // Synchronous target: complete the control inline.
                self.discard_control(id);
                self.interception_state.release_continuation(token);
                self.finish_interception_proceed(&call, token, proceed_id, value)?;
                Ok(CallOutcome::Returned(value))
            }
            Ok(CallOutcome::SwitchedFiber) => Ok(CallOutcome::SwitchedFiber),
            Ok(CallOutcome::EnteredFrame | CallOutcome::EnteredControl) => Ok(CallOutcome::EnteredControl),
        }
    }

    /// Reflexivity of the closed mapped result contract is already an exact
    /// proof. Do not rebuild the entire semantic relation adapter just to
    /// rediscover it. The selected argument is the result of
    /// ground_transformed_result, not a guest value or an untrusted handle.
    /// Nonidentical forms retain the same semantic/inspection decision,
    /// reusing immutable parameter and ordered metadata hierarchy prefixes. No dispatch-world,
    /// value-membership, or negative result is cached.
    fn mapped_capture_result_refines(&mut self, selected: RuntimeTypeRef, site: RuntimeTypeRef) -> bool {
        crate::vm_counter!(self, interception.mapped_refinement_checks);
        if crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, selected, site) {
            crate::vm_counter!(self, interception.mapped_refinement_identity_hits);
            return true;
        }
        crate::vm_counter!(self, interception.mapped_refinement_relation_fallbacks);
        crate::typing::relation::subtype_with_hierarchy_prefix(&self.runtime_typing_context, &self.typing_registry, &self.heap, selected, site)
            .unwrap_or_else(|| crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, selected, site))
    }

    /// A fresh target body may be selected only if its instantiated declared
    /// result refines the retained source arm. Post-return membership is a
    /// separate integrity check, not permission to execute an incompatible arm.
    fn require_interception_result_refinement(&self, actual: Option<RuntimeTypeRef>, expected: RuntimeTypeRef, context: &str) -> PhResult<()> {
        let refines = actual.is_some_and(|result| {
            crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, result, expected)
                || crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result, expected)
                    .unwrap_or_else(|| crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result, expected))
        });
        if !refines {
            return Err(RuntimeError::NotAllowed(format!("{context}: live target result does not refine the retained source arm")).into());
        }
        Ok(())
    }

    /// Starts recording a schema-3 interception trace, replacing any trace
    /// already being recorded.
    pub fn enable_interception_trace(&mut self) {
        self.interception_state.trace = Some(InterceptionTrace::default());
    }

    /// Stops recording and returns the recorded trace, if one was enabled.
    pub fn take_interception_trace(&mut self) -> Option<InterceptionTrace> {
        self.interception_state.trace.take()
    }

    /// Interception bookkeeping of this VM.
    pub fn interception_state(&self) -> &InterceptionRuntimeState {
        &self.interception_state
    }

    /// Refuses a method installation that would break a live escaped
    /// continuation's retained result bound (WORLD-PROOF-STABLE).
    ///
    /// A live `Proceed` for `selector` whose target class is `class` or one
    /// of its subclasses may later select `method`, including a rest
    /// declaration whose physical layout admits the retained exact selector.
    /// Its declared result under
    /// the continuation's fixed `G` must refine the retained `Arm::Result`;
    /// a method that publishes no result, or does not accept that `G`, is
    /// refused while such a continuation is alive.
    pub(crate) fn validate_continuation_dependencies(&mut self, class: ClassId, selector: Symbol, method: ObjRef) -> PhResult<()> {
        let leases = self.interception_state.leases.iter().filter_map(std::sync::Weak::upgrade).collect::<Vec<_>>();
        for lease in leases {
            if !self.class_descends_from(lease.target_class, class) {
                continue;
            }
            if lease.selector != selector {
                // A continuation retains an exact incoming selector, not the
                // rest declaration's pseudo-selector. A newly published rest
                // arm can nevertheless serve that exact invocation.
                let signature = self.heap.method(method).signature.clone();
                let Some(rest) = signature.rest.as_ref() else {
                    continue;
                };
                let (base, _, kind) = crate::method::decode_selector(self.resolve_symbol(selector));
                let (retained_base, _, retained_kind) = crate::method::decode_selector(self.resolve_symbol(lease.selector));
                if base != retained_base || !matches!(kind, SignatureKind::Method(_)) || !matches!(retained_kind, SignatureKind::Method(_)) {
                    continue;
                }
                let layout = self.invocation_layout_for_selector(lease.selector, lease.arity)?;
                if !rest.accepts(layout.structural_positionals(), layout.labels()) {
                    continue;
                }
            }
            let refines = crate::primitive::route_reflection::instantiate_route_arm_result(self, method, &lease.type_arguments, "continuation dependency")
                .ok()
                .flatten()
                .is_some_and(|result| {
                    crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result, lease.result).unwrap_or_else(
                        || crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result, lease.result),
                    )
                });
            if !refines {
                return Err(RuntimeError::Message(format!(
                    "publication of {} would widen the result an escaped Proceed retains",
                    self.resolve_symbol(selector)
                ))
                .into());
            }
        }
        Ok(())
    }

    fn class_descends_from(&self, mut class: ClassId, ancestor: ClassId) -> bool {
        loop {
            if class == ancestor {
                return true;
            }
            match self.heap.class(class).superclass {
                Some(parent) => class = parent,
                None => return false,
            }
        }
    }

    fn trace_type(&self, ty: RuntimeTypeRef) -> String {
        crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, ty)
    }

    fn trace_generic(&self, generics: &[RuntimeTypeRef]) -> serde_json::Value {
        if generics.is_empty() {
            serde_json::Value::Null
        } else {
            format!("<{}>", generics.iter().map(|ty| self.trace_type(*ty)).collect::<Vec<_>>().join(", ")).into()
        }
    }

    fn trace_arm_id(&self, arm: ObjRef) -> String {
        let method = self.heap.method(arm);
        let holder = method
            .holder
            .map(|holder| self.heap.class(holder).name.to_string())
            .unwrap_or_else(|| "?".into());
        let rank = match method.route.as_deref() {
            Some(crate::method::MethodRoute::Arm(arm)) => format!("#{}", arm.rank),
            _ => String::new(),
        };
        format!("{holder}.{}{rank}", self.resolve_symbol(method.signature.selector))
    }

    fn trace_key(
        &self,
        selector: Symbol,
        generics: &[RuntimeTypeRef],
        lanes: &[RuntimeTypeRef],
        result: RuntimeTypeRef,
        arm: Option<ObjRef>,
    ) -> serde_json::Value {
        let mut key = serde_json::json!({
            "selector": self.resolve_symbol(selector),
            "generic": self.trace_generic(generics),
            "arguments": lanes.iter().map(|ty| self.trace_type(*ty)).collect::<Vec<_>>(),
            "result": self.trace_type(result),
        });
        if let Some(arm) = arm {
            key["arm_id"] = self.trace_arm_id(arm).into();
        }
        key
    }

    fn trace_interception_enter(
        &mut self,
        call: &InterceptionCall,
        site_pack: RuntimeTypeRef,
        arm_lanes: &[RuntimeTypeRef],
        receiver: RuntimeTypeRef,
        actuals: &[RuntimeTypeRef],
    ) {
        let site_lanes = crate::typing::inspect::children(&self.runtime_typing_context, &self.typing_registry, site_pack)
            .filter(|lanes| lanes.len() == arm_lanes.len())
            .unwrap_or_else(|| arm_lanes.to_vec());
        let site = self.trace_key(call.selector, &call.type_arguments, &site_lanes, call.site_result, None);
        let arm = self.trace_key(call.selector, &call.type_arguments, arm_lanes, call.result_type, call.arm);
        let exposed_lanes = call.exposed_arm_key.and_then(|key| {
            use crate::typing::overlay::{RuntimeCallKeyPack, RuntimeOverlayTypeNode};
            let Some(RuntimeOverlayTypeNode::CallKey(key)) = crate::typing::inspect::overlay_node(&self.runtime_typing_context, key) else {
                return None;
            };
            let RuntimeCallKeyPack::Caller(pack) = key.pack else { return None };
            crate::typing::inspect::children(&self.runtime_typing_context, &self.typing_registry, pack)
        });
        let exposed = call.exposed_result.map(|result| {
            self.trace_key(
                call.selector,
                &call.type_arguments,
                exposed_lanes.as_deref().unwrap_or(arm_lanes),
                result,
                call.arm,
            )
        });
        let exact = serde_json::json!({
            "receiver": self.trace_type(receiver),
            "selector": self.resolve_symbol(call.selector),
            "generic": self.trace_generic(&call.type_arguments),
            "arguments": actuals.iter().map(|ty| self.trace_type(*ty)).collect::<Vec<_>>(),
        });
        let mut fields = serde_json::Map::new();
        fields.insert("site".into(), site);
        // A plain interception's exposed arm is its source arm.
        fields.insert("exposed_arm".into(), exposed.unwrap_or_else(|| arm.clone()));
        fields.insert("source_arm".into(), arm);
        fields.insert("exact_call".into(), exact);
        fields.insert(
            "site_mode".into(),
            match call.site_mode {
                InterceptionSiteMode::Proven => "proven",
                InterceptionSiteMode::Checked => "checked",
            }
            .into(),
        );
        if let Some(parent) = call.parent_continuation {
            fields.insert("parent_continuation_token".into(), token_json(parent));
        }
        if let Some(trace) = self.interception_state.trace.as_mut() {
            trace.push("interception_enter", call.id, fields);
        }
    }

    fn trace_value_event(&mut self, kind: &str, call: &InterceptionCall, value: Value, check: Option<&str>) {
        if self.interception_state.trace.is_none() {
            return;
        }
        let ty = crate::typing::reify::runtime_type_of_value(self, value);
        let mut fields = serde_json::Map::new();
        fields.insert("result_type".into(), self.trace_type(ty).into());
        if let Some(check) = check {
            fields.insert("check".into(), check.into());
        }
        if let Some(trace) = self.interception_state.trace.as_mut() {
            trace.push(kind, call.id, fields);
        }
    }

    fn trace_proceed_select(&mut self, call: &InterceptionCall, token: ContinuationToken, resolved: &ResolvedTarget, arguments: &[Value]) -> Option<String> {
        self.interception_state.trace.as_ref()?;
        let result = resolved.instantiated.result_type?;
        let lanes = resolved
            .instantiated
            .argument_types
            .iter()
            .zip(arguments.iter())
            .map(|(declared, argument)| declared.unwrap_or_else(|| crate::typing::reify::runtime_type_of_value(self, *argument)))
            .collect::<Vec<_>>();
        let actuals = arguments
            .iter()
            .map(|argument| crate::typing::reify::runtime_type_of_value(self, *argument))
            .collect::<Vec<_>>();
        let target = self.trace_key(call.selector, &resolved.generics, &lanes, result, Some(resolved.arm));
        let actuals = actuals.iter().map(|ty| self.trace_type(*ty)).collect::<Vec<_>>();
        let trace = self.interception_state.trace.as_mut()?;
        let proceed_id = trace.proceed_id(call.id);
        let mut fields = serde_json::Map::new();
        fields.insert("proceed_id".into(), proceed_id.clone().into());
        fields.insert("continuation_token".into(), token_json(token));
        fields.insert("target_arm".into(), target);
        fields.insert("arguments".into(), actuals.into());
        trace.push("proceed_select", call.id, fields);
        Some(proceed_id)
    }

    fn trace_target_return(&mut self, call: &InterceptionCall, token: ContinuationToken, proceed_id: String, value: Value) {
        let ty = crate::typing::reify::runtime_type_of_value(self, value);
        let result_type = self.trace_type(ty);
        if let Some(trace) = self.interception_state.trace.as_mut() {
            let mut fields = serde_json::Map::new();
            fields.insert("proceed_id".into(), proceed_id.into());
            fields.insert("continuation_token".into(), token_json(token));
            fields.insert("result_type".into(), result_type.into());
            fields.insert("return_to".into(), "handler".into());
            trace.push("target_return", call.id, fields);
        }
    }

    pub(super) fn selector_pack_arguments(&mut self, selector: Symbol, pack: Value) -> Result<Vec<Value>, RuntimeError> {
        let view = self.tuple_view_value(pack).ok_or(RuntimeError::Type {
            expected: "Pack",
            found: pack.type_name(),
        })?;
        let positionals = view.positionals();
        let labeled = view.labeled_entries();
        let (name, slots, kind) = crate::method::decode_selector(self.resolve_symbol(selector));
        let assigned = matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_));
        let positional_count = slots.iter().filter(|slot| slot.is_none()).count() + usize::from(assigned);
        let labeled_count = slots.iter().filter(|slot| slot.is_some()).count();
        if positionals.len() != positional_count || labeled.len() != labeled_count {
            return Err(RuntimeError::Message(format!("replacement Pack does not match {name}")));
        }
        let mut positional = positionals.into_iter();
        let mut labeled_iter = labeled.into_iter();
        let mut arguments = Vec::with_capacity(slots.len() + usize::from(assigned));
        for slot in slots {
            let value = match slot {
                None => positional.next(),
                Some(label) => labeled_iter
                    .next()
                    .filter(|(key, _)| self.resolve_symbol(*key) == label)
                    .map(|(_, value)| value),
            }
            .ok_or_else(|| RuntimeError::Message("replacement Pack has a missing or misordered selector slot".into()))?;
            arguments.push(value);
        }
        if assigned {
            arguments.push(
                positional
                    .next()
                    .ok_or_else(|| RuntimeError::Message("replacement Pack has no assigned value".into()))?,
            );
        }
        Ok(arguments)
    }
}

#[cfg(test)]
mod tests {
    use crate::method::{SignatureKind, encode_selector};
    use crate::value::Value;
    use crate::vm::VM;

    fn pack(vm: &mut VM, positionals: Vec<Value>, labeled: &[(&str, Value)]) -> Value {
        let labeled = labeled.iter().map(|(label, value)| (vm.get_or_intern(label), *value)).collect();
        crate::product::finish_pack_value(vm, positionals, labeled).expect("replacement Pack")
    }

    fn selector(vm: &mut VM, name: &str, labels: &[Option<&str>], kind: SignatureKind) -> crate::interner::Symbol {
        let labels = labels.iter().map(|label| label.map(str::to_string)).collect::<Vec<_>>();
        let text = encode_selector(name, &labels, kind);
        vm.get_or_intern(&text)
    }

    /// A zero-slot setter must count its assigned value without underflow.
    #[test]
    fn setter_replacement_pack_counts_assigned_value_without_underflow() {
        let mut vm = VM::new_kernel();
        let setter = selector(&mut vm, "count", &[], SignatureKind::Setter);
        let replacement = pack(&mut vm, vec![Value::int(7)], &[]);
        assert_eq!(vm.selector_pack_arguments(setter, replacement).expect("setter Pack"), vec![Value::int(7)]);
        let empty = Value::empty_pack();
        assert!(vm.selector_pack_arguments(setter, empty).is_err());
        let labeled = pack(&mut vm, vec![Value::int(7)], &[("extra", Value::int(1))]);
        assert!(vm.selector_pack_arguments(setter, labeled).is_err());
    }

    /// Labels bind by selector slot, independent of Pack entry order.
    #[test]
    fn labeled_replacement_pack_maps_to_physical_selector_order() {
        let mut vm = VM::new_kernel();
        let render = selector(&mut vm, "render", &[None, Some("debug")], SignatureKind::Method(2));
        let replacement = pack(&mut vm, vec![Value::int(1)], &[("debug", Value::bool(false))]);
        assert_eq!(
            vm.selector_pack_arguments(render, replacement).expect("labeled Pack"),
            vec![Value::int(1), Value::bool(false)],
        );
        let missing = pack(&mut vm, vec![Value::int(1)], &[("verbose", Value::bool(false))]);
        assert!(vm.selector_pack_arguments(render, missing).is_err());
        let positional = pack(&mut vm, vec![Value::int(1), Value::bool(false)], &[]);
        assert!(vm.selector_pack_arguments(render, positional).is_err());
    }

    /// A subscript setter keeps its assigned value as the final physical lane.
    #[test]
    fn subscript_set_replacement_pack_appends_assigned_value() {
        let mut vm = VM::new_kernel();
        let put = selector(&mut vm, "", &[None], SignatureKind::SubscriptSet(1));
        let replacement = pack(&mut vm, vec![Value::int(3), Value::int(9)], &[]);
        assert_eq!(
            vm.selector_pack_arguments(put, replacement).expect("subscript Pack"),
            vec![Value::int(3), Value::int(9)],
        );
        let short = pack(&mut vm, vec![Value::int(3)], &[]);
        assert!(vm.selector_pack_arguments(put, short).is_err());
    }

    /// Non-capability receivers never expose interception state.
    #[test]
    fn interception_call_rejects_foreign_receivers() {
        let vm = VM::new_kernel();
        assert!(vm.interception_call(Value::int(1), false).is_err());
        assert!(vm.interception_call(Value::int(1), true).is_err());
    }

    #[test]
    fn constrained_forward_candidate_with_no_certified_recipe_fails_closed() {
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeTypeEnvironmentId};
        use std::collections::BTreeMap;
        use std::fs;
        use std::sync::Arc;

        let project = tempfile::tempdir().expect("temporary project");
        fs::create_dir(project.path().join("src")).expect("source root");
        fs::write(
            project.path().join("Archon.toml"),
            "[package]\nname = \"forward_evidence_negative\"\nnamespace = \"forward_evidence_negative\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"forward_evidence_negative\"\nentry = \"forward_evidence_negative.main\"\n",
        )
        .expect("manifest");
        fs::write(project.path().join("src/.telos"), "expose .main\n").expect("module root");
        fs::write(
            project.path().join("src/main.telos"),
            r#"
class Target {
  init Self() {}
  value() -> Int = 1
}
export let target = Target()
"#,
        )
        .expect("source");

        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("fixture compiles");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("fixture executes");

        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let target_symbol = vm.get_or_intern("target");
        let target = vm.heap.module(module).get(target_symbol).expect("target value");
        let selector = selector(&mut vm, "value", &[], SignatureKind::Method(0));
        let capture = vm.capture_dispatch_world();
        let binding = capture.world().lookup_method(&vm.heap, target.class(&vm), selector).expect("target method");
        let candidate = binding.head();

        vm.ensure_method_semantics(candidate).expect("candidate semantics");
        let semantic = vm.typing_registry.method_semantics.get(candidate).expect("candidate semantic identity");
        let callable = vm
            .typing_registry
            .get_pool(semantic.pool)
            .and_then(|pool| pool.bundle.callables.get(semantic.record.0 as usize))
            .expect("candidate metadata")
            .callable
            .clone();

        let recipes: crate::modules::semantic_lowering::AttributeForwardRecipes = Arc::new(BTreeMap::from([(callable, Box::default())]));
        let error = vm
            .materialize_attribute_forward_candidate(
                target,
                candidate,
                &[],
                &recipes,
                RuntimeTypeEnvironmentId::EMPTY,
                RuntimeConformanceEnvironmentId::EMPTY,
                &capture,
            )
            .expect_err("selected constrained candidate without certified recipe must fail before activation");

        let rendered = format!("{error:?}");
        assert!(
            rendered.contains("no certified call environment"),
            "unexpected fail-closed forwarding diagnostic: {rendered}"
        );
    }

    #[test]
    fn structural_arm_admission_preserves_tuple_and_unique_least() {
        use crate::method::RuntimeAccessOrigin;
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeSurfaceRouteArm};
        let mut vm = VM::new_kernel();
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        let unavailable = vm
            .runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Special("unavailable-test-form".into()));
        let mut arm = |first, second| {
            let signature = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: vec![first, second]
                    .into_iter()
                    .map(|ty| RuntimeCallableParameter {
                        label: None,
                        ty,
                        rest: false,
                        rest_mode: None,
                        rest_value: None,
                    })
                    .collect(),
                return_type: int,
            });
            RuntimeSurfaceRouteArm {
                signature,
                is_final: false,
                routable: true,
            }
        };
        let left = arm(int, boolean);
        let right = arm(boolean, int);
        let unknown_miss = arm(unavailable, boolean);
        let admitted = arm(int, int);
        let selector = telos_common::selector::Selector::try_decode_exact("pair(_,_)").unwrap();
        let args = [Value::int(1), Value::int(2)];
        let origin = RuntimeAccessOrigin::none();
        assert!(
            vm.select_structural_proxy_arms(&selector, &[left, right], &args, origin).unwrap().is_none(),
            "independent unions must not manufacture admission for a mixed tuple"
        );
        assert!(
            vm.select_structural_proxy_arms(&selector, &[unknown_miss, admitted], &args, origin)
                .unwrap()
                .is_some(),
            "a definite rejection dominates an unknown lane of the same arm"
        );
        assert!(
            vm.select_structural_proxy_arms(&selector, &[admitted, admitted], &args, origin).is_err(),
            "serialization order must not break a least-arm tie"
        );
        assert!(
            vm.select_structural_proxy_arms(&selector, &[unknown_miss], &[Value::int(1), Value::bool(true)], origin)
                .is_err(),
            "a potentially viable unknown arm cannot be silently ignored"
        );
    }

    #[test]
    fn declared_rest_source_admission_preserves_tuple_shape_and_exact_shadow() {
        use crate::method::RuntimeAccessOrigin;
        use crate::typing::membership::ReflectedMembership;
        use crate::typing::overlay::{
            RuntimeCallableParameter, RuntimeOverlayTypeNode as Node, RuntimeSurfaceEntry, RuntimeSurfaceRestEntry, RuntimeSurfaceRouteArm, RuntimeSurfaceRow,
            RuntimeTupleElement,
        };
        use telos_common::selector::{Selector, SelectorDomain, SurfaceRestDomain};
        use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};

        // The semantic adapter needs the canonical nominal declaration
        // registry, not only the kernel's bootstrap class handles.
        let program = crate::modules::compile::ProgramCompiler::compile_entry_selection(crate::modules::compile::EntrySelection::Inline(std::sync::Arc::from(
            "let ready = true",
        )))
        .expect("compile source admission fixture");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("load canonical Universe metadata");
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        let any = vm.runtime_typing_context.overlay.type_ref(Node::Special("Any".into()));
        let fixed = |ty| RuntimeCallableParameter {
            label: None,
            ty,
            rest: false,
            rest_mode: None,
            rest_value: None,
        };
        let rest = |ty, role| RuntimeCallableParameter {
            label: None,
            ty,
            rest: true,
            rest_mode: Some(M::Positional),
            rest_value: Some(role),
        };
        let mut arm = |parameters: Vec<RuntimeCallableParameter>, result| RuntimeSurfaceRouteArm {
            signature: vm.runtime_typing_context.overlay.type_ref(Node::Callable {
                parameters: parameters.into_boxed_slice(),
                return_type: result,
            }),
            is_final: false,
            routable: true,
        };
        let left = arm(vec![fixed(int), rest(boolean, R::Element)], int);
        let right = arm(vec![fixed(boolean), rest(int, R::Element)], int);
        let broad = arm(vec![fixed(any), rest(any, R::Element)], any);
        let shadow = arm(vec![fixed(boolean), fixed(boolean)], boolean);
        let domain = SelectorDomain::with_rest(Selector::try_decode_exact("pair(_)").unwrap(), true, false);
        let declared = SurfaceRestDomain::declared(domain.clone()).unwrap();
        let mut row = RuntimeSurfaceRow {
            is_recursive: false,
            closed: false,
            entries: Box::new([]),
            rest_entries: Box::new([RuntimeSurfaceRestEntry {
                domain: declared.clone(),
                optional: false,
                arms: Box::new([left, right]),
            }]),
        };
        let selector = vm.get_or_intern("pair(_,_)");
        let raw = [Value::int(7), Value::bool(true)];
        let origin = RuntimeAccessOrigin::none();
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        let selected = vm.structural_proxy_route(source, selector, &raw, origin).unwrap().unwrap();
        let equivalent = |vm: &VM, a, b| crate::typing::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, a, b);
        assert!(equivalent(&vm, selected.selected_arguments[0], int));
        assert!(equivalent(&vm, selected.selected_arguments[1], boolean));
        assert!(
            vm.structural_proxy_route(source, selector, &[Value::int(1), Value::int(2)], origin).is_err(),
            "independent rest-slot unions must not admit a tuple absent from every source arm"
        );
        let empty_capture = vm.get_or_intern("pair(_)");
        assert!(vm.structural_proxy_route(source, empty_capture, &[Value::int(1)], origin).unwrap().is_some());
        let excluded_label = vm.get_or_intern("pair(_,extra)");
        assert!(vm.structural_proxy_route(source, excluded_label, &raw, origin).is_err());
        row.rest_entries[0].arms = Box::new([broad, left]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        let selected = vm.structural_proxy_route(source, selector, &raw, origin).unwrap().unwrap();
        assert!(
            equivalent(&vm, selected.selected_result, int),
            "the unique least source arm wins over a broader arm"
        );
        assert_eq!(
            vm.interception_membership_as(Value::bool(true), selected.site_result, origin),
            ReflectedMembership::Member,
            "site remains the join, not the selected arm"
        );
        row.entries = Box::new([RuntimeSurfaceEntry {
            selector: "pair(_,_)".into(),
            optional: false,
            arms: Box::new([shadow]),
        }]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        assert!(
            vm.structural_proxy_route(source, selector, &raw, origin).is_err(),
            "exact shadow excludes a tuple admitted by rest"
        );
        let selected = vm
            .structural_proxy_route(source, selector, &[Value::bool(true), Value::bool(false)], origin)
            .unwrap()
            .unwrap();
        assert!(equivalent(&vm, selected.selected_result, boolean));
        row.entries[0].arms = Box::new([shadow, RuntimeSurfaceRouteArm { routable: false, ..shadow }]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        assert!(
            vm.structural_proxy_route(source, selector, &[Value::bool(true), Value::bool(false)], origin)
                .is_err(),
            "an incomplete exact shadow cannot authorize rest or partial-arm admission"
        );
        row.entries[0].optional = true;
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        assert!(
            vm.structural_proxy_route(source, selector, &raw, origin).is_err(),
            "optional exact shadow never falls through"
        );

        // A finite lane can exclude a shape without hiding a viable arm.
        row.entries = Box::new([]);
        let lane = vm.runtime_typing_context.overlay.type_ref(Node::Pack(Box::new([
            RuntimeTupleElement { label: None, ty: int },
            RuntimeTupleElement { label: None, ty: int },
        ])));
        let make_arm = |vm: &mut VM, ty, role| RuntimeSurfaceRouteArm {
            signature: vm.runtime_typing_context.overlay.type_ref(Node::Callable {
                parameters: Box::new([fixed(int), rest(ty, role)]),
                return_type: int,
            }),
            is_final: false,
            routable: true,
        };
        let finite = make_arm(&mut vm, lane, R::Lane);
        row.rest_entries[0].arms = Box::new([finite, left]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        assert!(vm.structural_proxy_route(source, selector, &raw, origin).unwrap().is_some());
        row.rest_entries[0].arms = Box::new([finite]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        assert!(vm.structural_proxy_route(source, selector, &raw, origin).is_err());
        let unavailable = vm.runtime_typing_context.overlay.type_ref(Node::SelfType(None));
        let unknown = make_arm(&mut vm, unavailable, R::Lane);
        row.rest_entries[0].arms = Box::new([left, unknown]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row.clone()));
        assert!(
            vm.structural_proxy_route(source, selector, &raw, origin).is_err(),
            "unresolved arm must not disappear"
        );
        row.rest_entries[0].arms = Box::new([left, RuntimeSurfaceRouteArm { routable: false, ..right }]);
        let source = vm.runtime_typing_context.overlay.type_ref(Node::Surface(row));
        assert!(
            vm.structural_proxy_route(source, selector, &raw, origin).is_err(),
            "incomplete source arms fail closed"
        );
    }

    #[test]
    fn mapped_capture_refinement_kernel_preserves_identity_and_relation_fallback() {
        let mut vm = VM::new_kernel();
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        let object = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.object_class);
        let pair = vm
            .runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(Box::new([
                crate::typing::overlay::RuntimeTupleElement { label: None, ty: int },
                crate::typing::overlay::RuntimeTupleElement {
                    label: Some("second".into()),
                    ty: int,
                },
            ])));
        assert!(vm.mapped_capture_result_refines(int, int));
        assert!(vm.mapped_capture_result_refines(pair, pair));
        for (left, right) in [(int, boolean), (int, object), (object, int)] {
            let baseline = crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right)
                .unwrap_or_else(|| crate::typing::inspect::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right));
            assert_eq!(vm.mapped_capture_result_refines(left, right), baseline);
        }
        assert!(!vm.mapped_capture_result_refines(boolean, int));
        #[cfg(feature = "runtime-counters")]
        {
            let c = &vm.runtime_counters.interception;
            assert_eq!(c.mapped_refinement_checks, 6);
            assert_eq!(c.mapped_refinement_identity_hits, 2);
            assert_eq!(c.mapped_refinement_relation_fallbacks, 4);
            vm.runtime_counters.reset();
            assert_eq!(vm.runtime_counters.interception, Default::default());
        }
    }

    #[test]
    fn live_interception_result_requires_published_refining_contract() {
        let mut vm = VM::new_kernel();
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        assert!(vm.require_interception_result_refinement(Some(int), int, "test").is_ok());
        assert!(vm.require_interception_result_refinement(Some(boolean), int, "test").is_err());
        assert!(vm.require_interception_result_refinement(None, int, "test").is_err());
    }

    #[test]
    fn retained_interception_viewer_controls_target_argument_admission() {
        use crate::method::RuntimeAccessOrigin;
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        use crate::typing::RuntimeTypeEnvironmentId;
        use std::sync::Arc;
        let source = r#"
protocol SecretView {
  secret -> Int; ...
}
class Hidden {
  init Self() {}
  module secret -> Int = 42
}
class Reader {
  init Self() {}
  read(_ item: SecretView) -> Int { item.secret }
}
let hidden = Hidden()
let reader = Reader()
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("viewer fixture compiles");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("viewer fixture executes");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let hidden_symbol = vm.get_or_intern("hidden");
        let reader_symbol = vm.get_or_intern("reader");
        let hidden = vm.heap.module(module).get(hidden_symbol).unwrap();
        let reader = vm.heap.module(module).get(reader_symbol).unwrap();
        let surface = crate::typing::reify::runtime_type_of_value(&mut vm, reader);
        let selector = vm.get_or_intern("read(_)");
        let origin = vm.access_origin_for_module(module);
        let request = super::InterceptionRequest {
            target: reader,
            selector,
            arguments: vec![hidden],
            type_arguments: Some(Vec::new()),
            surface,
            source_site: None,
            caller_environment: RuntimeTypeEnvironmentId::EMPTY,
            transform: None,
            access_class: None,
            access_origin: origin,
            site_viewer_module: None,
        };
        let invocation = vm
            .capture_intercepted_call(request.clone())
            .expect("creator viewer sees module-only argument surface");
        let proceed = vm.get_or_intern("proceed()");
        assert_eq!(
            vm.send_dynamic(invocation, proceed, &[]).expect("continuation retains creator viewer").as_int(),
            Some(42)
        );
        let mut external = request.clone();
        external.access_origin = RuntimeAccessOrigin::none();
        assert!(
            vm.capture_intercepted_call(external).is_err(),
            "a different viewer must not see the hidden structural member"
        );
        let mut invalid = request;
        invalid.access_origin.project = None;
        assert!(vm.capture_intercepted_call(invalid).is_err(), "inconsistent viewer authority must fail closed");
    }

    /// WORLD-PROOF-STABLE: while an escaped continuation's lease is alive, a
    /// publication on its target class (or an ancestor) whose result does not
    /// refine the retained bound is refused; once the lease is released the
    /// same publication is admitted.
    #[test]
    fn live_continuation_lease_refuses_unproven_publication_until_released() {
        use crate::heap::{ContinuationLease, Object};
        use crate::method::{MethodKind, MethodObject, Signature};
        use std::sync::Arc;

        let mut vm = VM::new();
        let module = vm.create_module("main", "continuation_lease");
        let closure = vm
            .compile_closure_as(module, "let marker = 0\n", crate::compiler::lib::UnitKind::File)
            .expect("test closure");
        let target = vm.universe.classes.object_class;
        let selector = selector(&mut vm, "leased", &[], SignatureKind::Method(0));
        let other = selector_named(&mut vm, "unrelated");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new_with_arity(selector, SignatureKind::Method(0), 0, None),
            MethodKind::Closure(closure),
        ))));
        let result = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, target);
        let lease = Arc::new(ContinuationLease {
            target_class: target,
            selector,
            type_arguments: Box::new([]),
            arity: 0,
            result,
        });
        vm.interception_state.leases.push(Arc::downgrade(&lease));
        assert_eq!(vm.interception_state().live_continuation_dependencies(), 1);

        assert!(
            vm.validate_continuation_dependencies(target, selector, method).is_err(),
            "a method without a refining declared result must be refused while the lease is alive"
        );
        assert!(
            vm.validate_continuation_dependencies(target, other, method).is_ok(),
            "an unrelated selector is not constrained by the lease"
        );

        drop(lease);
        assert_eq!(vm.interception_state().live_continuation_dependencies(), 0);
        assert!(
            vm.validate_continuation_dependencies(target, selector, method).is_ok(),
            "a released lease no longer constrains publication"
        );
    }

    fn selector_named(vm: &mut VM, name: &str) -> crate::interner::Symbol {
        selector(vm, name, &[], SignatureKind::Method(0))
    }

    /// Fixed nonidentity mapping must select in the exposed domain and
    /// preserve its paired source declaration even when the raw value
    /// would select a different source arm. Requires no Universe artifact.
    #[test]
    fn fixed_mapping_kernel_preserves_paired_source_contract() {
        use crate::method::RuntimeAccessOrigin;
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeSurfaceRouteArm};
        let mut vm = VM::new_kernel();
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        let origin = RuntimeAccessOrigin::none();
        let exact = telos_common::selector::Selector::try_decode_exact("pick(_,flag)").unwrap();
        let arm = |vm: &mut VM, input, flag, result| RuntimeSurfaceRouteArm {
            signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: Box::new([
                    RuntimeCallableParameter {
                        label: None,
                        ty: input,
                        rest: false,
                        rest_mode: None,
                        rest_value: None,
                    },
                    RuntimeCallableParameter {
                        label: Some("flag".into()),
                        ty: flag,
                        rest: false,
                        rest_mode: None,
                        rest_value: None,
                    },
                ]),
                return_type: result,
            }),
            is_final: false,
            routable: true,
        };
        let exposed = [arm(&mut vm, int, boolean, int), arm(&mut vm, boolean, int, boolean)];
        let source = [arm(&mut vm, boolean, int, boolean), arm(&mut vm, int, boolean, int)];
        for order in [[0, 1], [1, 0]] {
            let e = [exposed[order[0]], exposed[order[1]]];
            let s = [source[order[0]], source[order[1]]];
            let selected = vm
                .select_mapped_structural_proxy_arms(&exact, &e, &s, &[Value::int(7), Value::bool(true)], origin)
                .expect("valid paired family")
                .expect("one exposed arm");
            assert_eq!(selected.selected_arguments, vec![boolean, int]);
            assert_eq!(selected.selected_exposed_arguments.as_deref(), Some(&[int, boolean][..]));
            assert_eq!(selected.selected_result, boolean);
            assert_eq!(selected.selected_exposed_result, Some(int));
            let selected = vm
                .select_mapped_structural_proxy_arms(&exact, &e, &s, &[Value::bool(false), Value::int(8)], origin)
                .expect("valid paired family")
                .expect("other exposed arm");
            assert_eq!(selected.selected_arguments, vec![int, boolean]);
            assert_eq!(selected.selected_result, int);
            assert_eq!(selected.selected_exposed_result, Some(boolean));
            assert!(
                vm.select_mapped_structural_proxy_arms(&exact, &e, &s, &[Value::int(1), Value::int(2)], origin)
                    .expect("definite miss")
                    .is_none()
            );
        }
        assert!(
            vm.select_mapped_structural_proxy_arms(&exact, &exposed, &source[..1], &[Value::int(7), Value::bool(true)], origin)
                .is_err()
        );
        let mut mismatched = source;
        mismatched[0].routable = false;
        assert!(
            vm.select_mapped_structural_proxy_arms(&exact, &exposed, &mismatched, &[Value::int(7), Value::bool(true)], origin)
                .is_err()
        );
        assert!(
            vm.select_mapped_structural_proxy_arms(&exact, &[exposed[0], exposed[0]], &source, &[Value::int(7), Value::bool(true)], origin)
                .is_err()
        );
    }

    #[test]
    fn mapped_multi_arm_preserves_index_correspondence_and_arm_wise_site_union() {
        use super::{RuntimeAccessOrigin, RuntimeTypeRef};
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeSurfaceRouteArm};

        let mut vm = VM::new();
        let origin = RuntimeAccessOrigin::none();
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let string = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.string_class);
        let object = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.object_class);
        let box_int = vm
            .runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([crate::typing::overlay::RuntimeTupleElement {
                label: None,
                ty: int,
            }])));
        let box_obj = vm
            .runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([crate::typing::overlay::RuntimeTupleElement {
                label: None,
                ty: object,
            }])));

        let mk_unary = |vm: &mut VM, param: RuntimeTypeRef, ret: RuntimeTypeRef| RuntimeSurfaceRouteArm {
            signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: Box::new([RuntimeCallableParameter {
                    label: None,
                    ty: param,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                }]),
                return_type: ret,
            }),
            is_final: false,
            routable: true,
        };
        let exact = telos_common::selector::Selector::try_decode_exact("pick(_)").unwrap();
        let exposed = [mk_unary(&mut vm, int, box_int), mk_unary(&mut vm, object, box_obj)];
        let source = [mk_unary(&mut vm, int, string), mk_unary(&mut vm, object, object)];
        let route = vm
            .select_mapped_structural_proxy_arms(&exact, &exposed, &source, &[Value::int(7)], origin)
            .expect("mapped arm selection succeeds")
            .expect("Int argument admits narrower first arm");
        assert!(crate::typing::identity::equivalent(
            &vm.runtime_typing_context,
            &vm.typing_registry,
            route.selected_result,
            string
        ));
        assert_eq!(route.selected_exposed_result, Some(box_int));
        assert_eq!(route.site_arm_results.as_slice(), &[string, object]);
        assert_eq!(route.selected_exposed_arguments.as_deref(), Some(&[int][..]));

        // Exposed Int selects the first source declaration even though that
        // declaration accepts String, not Int. Never preselect on source values.
        let different_source = [mk_unary(&mut vm, string, string), mk_unary(&mut vm, object, object)];
        let route = vm
            .select_mapped_structural_proxy_arms(&exact, &exposed, &different_source, &[Value::int(7)], origin)
            .expect("mapped domains select independently of source domains")
            .expect("exposed Int admits first arm");
        assert_eq!(route.selected_arguments, vec![string]);
        assert_eq!(route.selected_exposed_arguments.as_deref(), Some(&[int][..]));
        assert_eq!(route.selected_result, string);
        assert_eq!(route.selected_exposed_result, Some(box_int));

        // Independent filtering of unequal routability masks would silently
        // rekey the remaining arm. Such a paired family is invalid.
        let mut mismatched_exposed = exposed;
        mismatched_exposed[0].routable = false;
        let mut mismatched_source = different_source;
        mismatched_source[1].routable = false;
        assert!(
            vm.select_mapped_structural_proxy_arms(&exact, &mismatched_exposed, &mismatched_source, &[Value::int(7)], origin)
                .is_err()
        );
    }
}
