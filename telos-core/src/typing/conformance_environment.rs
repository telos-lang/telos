//! Runtime carrier for compiler-selected conformance targets.
//!
//! This registry contains executable method bindings and their optional
//! compiler-selected canonical provenance. It is not a semantic lookup table:
//! semantic analysis has already selected each requirement target.

use crate::heap::ObjRef;
use crate::typing::environment::RuntimeTypeEnvironmentId;
use std::collections::HashMap;
use std::sync::Arc;
use telos_semantic::traits::TraitRequirementId;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeConformanceEnvironmentId(pub u32);

impl RuntimeConformanceEnvironmentId {
    pub const EMPTY: Self = Self(0);
}

/// Stable selection authority retained independently of the materialized
/// binding. A live capability may re-resolve this selection, but must never
/// rediscover a conformance by selector or infer provenance from a Method.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeConformanceSelection {
    pub target: crate::chunk::ExecutableTraitSelectionTarget,
    pub selector: telos_common::selector::Selector,
}

/// One executable conformance evidence slot holding a method (or frozen route
/// head + arms) and its associated invocation type and conformance environments.
///
/// The environment IDs are complete witness-local invocation state. EMPTY means
/// that lane is intentionally empty; it is never a sentinel requesting implicit
/// inheritance from the frame that happens to invoke the witness.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeConformanceSlot {
    pub method: ObjRef,
    pub route_arms: Option<std::sync::Arc<[Option<ObjRef>]>>,
    pub selection: Option<std::sync::Arc<RuntimeConformanceSelection>>,
    pub type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    pub conformance_environment: RuntimeConformanceEnvironmentId,
}

impl RuntimeConformanceSlot {
    pub fn direct(
        method: ObjRef,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
    ) -> Self {
        Self {
            method,
            route_arms: None,
            selection: None,
            type_environment,
            conformance_environment,
        }
    }

    pub fn from_binding(
        binding: &crate::method::FrozenMethodBinding,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
    ) -> Self {
        Self {
            method: binding.head(),
            route_arms: binding.route_arms().map(std::sync::Arc::from),
            selection: None,
            type_environment,
            conformance_environment,
        }
    }

    pub fn with_selection(mut self, target: crate::chunk::ExecutableTraitSelectionTarget, selector: telos_common::selector::Selector) -> Self {
        self.selection = Some(std::sync::Arc::new(RuntimeConformanceSelection { target, selector }));
        self
    }

    pub fn world_binding(&self) -> crate::method::FrozenMethodBinding {
        match &self.route_arms {
            Some(arms) => crate::method::FrozenMethodBinding::Route {
                head: self.method,
                arms: std::sync::Arc::clone(arms),
                plan: crate::method::RoutePlanState::Pending,
            },
            None => crate::method::FrozenMethodBinding::Direct(self.method),
        }
    }

    pub fn handles(&self) -> impl Iterator<Item = ObjRef> + '_ {
        std::iter::once(self.method).chain(self.route_arms.iter().flat_map(|arms| arms.iter().flatten().copied()))
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeConformanceEntry {
    Method(RuntimeConformanceSlot),
    /// A checked elimination, never a substitute witness or a GC root.
    Packed(Arc<crate::modules::semantic_lowering::ExistentialRequirementInvocationSpec>),
}

impl RuntimeConformanceEntry {
    pub fn method(&self) -> Option<&RuntimeConformanceSlot> {
        match self {
            Self::Method(slot) => Some(slot),
            Self::Packed(_) => None,
        }
    }

    pub(crate) fn into_method(self) -> crate::error::PhResult<RuntimeConformanceSlot> {
        match self {
            Self::Method(slot) => Ok(slot),
            Self::Packed(_) => Err(crate::error::RuntimeError::Internal("a packed requirement needs its receiver".into()).into()),
        }
    }
}

impl From<RuntimeConformanceSlot> for RuntimeConformanceEntry {
    fn from(slot: RuntimeConformanceSlot) -> Self {
        Self::Method(slot)
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeConformanceEnvironment {
    pub slots: Box<[Option<RuntimeConformanceEntry>]>,
}

impl RuntimeConformanceEnvironment {
    /// Checked union in a single semantic slot coordinate system.
    /// Full slot equality includes selection, frozen routes and nested
    /// environment identities. Sparse indices, including trailing holes,
    /// remain unchanged.
    #[allow(dead_code)]
    pub(crate) fn merge_checked(&self, supplement: &Self) -> Option<Self> {
        let len = self.slots.len().max(supplement.slots.len());
        let mut slots = Vec::with_capacity(len);
        for index in 0..len {
            let left = self.slots.get(index).and_then(Option::as_ref);
            let right = supplement.slots.get(index).and_then(Option::as_ref);
            slots.push(match (left, right) {
                (Some(left), Some(right)) if left != right => return None,
                (Some(value), _) | (_, Some(value)) => Some(value.clone()),
                (None, None) => None,
            });
        }
        Some(Self::from_entries(slots))
    }

    /// Checked merge used only when runtime proof completion grounds a
    /// compiler-projected witness selection.
    ///
    /// The compiler may publish a canonical Selection slot before the
    /// receiver's concrete impl bindings are available. In that case the
    /// witness identity (method/route/selection) is authoritative while an
    /// EMPTY activation environment can be refined by the runtime-completed
    /// environment for that exact same selection. Once either activation
    /// environment is non-empty, a different non-empty environment is a real
    /// conflict and remains rejected.
    pub(crate) fn merge_runtime_completion_checked(&self, supplement: &Self) -> Option<Self> {
        let len = self.slots.len().max(supplement.slots.len());
        let mut slots = Vec::with_capacity(len);
        for index in 0..len {
            let left = self.slots.get(index).and_then(Option::as_ref);
            let right = supplement.slots.get(index).and_then(Option::as_ref);
            slots.push(match (left, right) {
                (Some(left), Some(right)) if left == right => Some(left.clone()),
                (Some(RuntimeConformanceEntry::Method(left)), Some(RuntimeConformanceEntry::Method(right)))
                    if left.method == right.method && left.route_arms == right.route_arms && left.selection == right.selection =>
                {
                    let type_environment = match (left.type_environment, right.type_environment) {
                        (a, b) if a == b => a,
                        (RuntimeTypeEnvironmentId::EMPTY, b) => b,
                        (a, RuntimeTypeEnvironmentId::EMPTY) => a,
                        _ => return None,
                    };
                    let conformance_environment = match (left.conformance_environment, right.conformance_environment) {
                        (a, b) if a == b => a,
                        (RuntimeConformanceEnvironmentId::EMPTY, b) => b,
                        (a, RuntimeConformanceEnvironmentId::EMPTY) => a,
                        _ => return None,
                    };
                    let mut merged = left.clone();
                    merged.type_environment = type_environment;
                    merged.conformance_environment = conformance_environment;
                    Some(merged.into())
                }
                (Some(_), Some(_)) => return None,
                (Some(value), None) | (None, Some(value)) => Some(value.clone()),
                (None, None) => None,
            });
        }
        Some(Self::from_entries(slots))
    }

    pub fn new(slots: Vec<Option<RuntimeConformanceSlot>>) -> Self {
        Self::from_entries(slots.into_iter().map(|slot| slot.map(Into::into)).collect())
    }

    pub fn from_entries(slots: Vec<Option<RuntimeConformanceEntry>>) -> Self {
        Self {
            slots: slots.into_boxed_slice(),
        }
    }

    pub fn slot(&self, slot: u16) -> Option<RuntimeConformanceSlot> {
        self.slots.get(slot as usize)?.as_ref()?.method().cloned()
    }

    pub fn target(&self, slot: u16) -> Option<ObjRef> {
        self.slot(slot).map(|s| s.method)
    }
}

#[derive(Clone, Debug)]
pub struct RuntimeConformanceEnvironmentRegistry {
    // The arena and lookup key share one immutable evidence payload.
    environments: Vec<Arc<RuntimeConformanceEnvironment>>,
    interner: HashMap<Arc<RuntimeConformanceEnvironment>, RuntimeConformanceEnvironmentId>,
}

impl Default for RuntimeConformanceEnvironmentRegistry {
    fn default() -> Self {
        let empty = Arc::new(RuntimeConformanceEnvironment::new(Vec::new()));
        let mut interner = HashMap::new();
        interner.insert(Arc::clone(&empty), RuntimeConformanceEnvironmentId::EMPTY);
        Self {
            environments: vec![empty],
            interner,
        }
    }
}

impl RuntimeConformanceEnvironmentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, environment: RuntimeConformanceEnvironment) -> RuntimeConformanceEnvironmentId {
        if let Some(&id) = self.interner.get(&environment) {
            return id;
        }
        let id = RuntimeConformanceEnvironmentId(u32::try_from(self.environments.len()).expect("runtime conformance environment ID exhausted"));
        let environment = Arc::new(environment);
        self.environments.push(Arc::clone(&environment));
        self.interner.insert(environment, id);
        id
    }

    pub fn get(&self, id: RuntimeConformanceEnvironmentId) -> Option<&RuntimeConformanceEnvironment> {
        self.environments.get(id.0 as usize).map(Arc::as_ref)
    }

    pub fn entry(&self, id: RuntimeConformanceEnvironmentId, slot: u16) -> Option<RuntimeConformanceEntry> {
        self.get(id)?.slots.get(slot as usize)?.clone()
    }

    pub fn slot(&self, id: RuntimeConformanceEnvironmentId, slot: u16) -> Option<RuntimeConformanceSlot> {
        self.get(id).and_then(|environment| environment.slot(slot))
    }

    pub fn target(&self, id: RuntimeConformanceEnvironmentId, slot: u16) -> Option<ObjRef> {
        self.get(id).and_then(|environment| environment.target(slot))
    }

    pub fn handles(&self) -> impl Iterator<Item = ObjRef> + '_ {
        self.environments.iter().flat_map(|environment| {
            environment
                .slots
                .iter()
                .flatten()
                .filter_map(RuntimeConformanceEntry::method)
                .flat_map(|s| s.handles())
        })
    }

    pub fn len(&self) -> usize {
        self.environments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.environments.is_empty()
    }
}

/// Compact identifier for an interned existential conformance evidence bundle.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeExistentialEvidenceId(pub u32);

impl RuntimeExistentialEvidenceId {
    pub const EMPTY: Self = Self(0);
}

/// One precomputed trait view inside an existential evidence bundle.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeExistentialView {
    pub trait_ref: telos_semantic::traits::TraitRef,
    pub slots: Box<[Option<RuntimeConformanceSlot>]>,
}

impl RuntimeExistentialView {
    pub fn new(trait_ref: telos_semantic::traits::TraitRef, slots: Vec<Option<RuntimeConformanceSlot>>) -> Self {
        Self {
            trait_ref,
            slots: slots.into_boxed_slice(),
        }
    }

    pub fn slot(&self, slot: u16) -> Option<RuntimeConformanceSlot> {
        self.slots.get(slot as usize).cloned().flatten()
    }
}

/// A complete existential conformance evidence bundle carrying the target trait
/// view and all transitive supertrait views.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeExistentialEvidence {
    pub views: Box<[RuntimeExistentialView]>,
}

impl RuntimeExistentialEvidence {
    pub fn new(views: Vec<RuntimeExistentialView>) -> Self {
        Self {
            views: views.into_boxed_slice(),
        }
    }

    pub fn view_for(&self, trait_ref: &telos_semantic::traits::TraitRef) -> Option<&RuntimeExistentialView> {
        self.views.iter().find(|v| &v.trait_ref == trait_ref)
    }

    pub fn slot(&self, view_idx: u16, slot_idx: u16) -> Option<RuntimeConformanceSlot> {
        self.views.get(view_idx as usize).and_then(|v| v.slot(slot_idx))
    }
}

#[derive(Clone, Debug)]
pub struct RuntimeExistentialEvidenceRegistry {
    // Share immutable views and slot arrays between the arena and interner.
    evidence: Vec<Arc<RuntimeExistentialEvidence>>,
    interner: HashMap<Arc<RuntimeExistentialEvidence>, RuntimeExistentialEvidenceId>,
}

impl Default for RuntimeExistentialEvidenceRegistry {
    fn default() -> Self {
        let empty = Arc::new(RuntimeExistentialEvidence::new(Vec::new()));
        let mut interner = HashMap::new();
        interner.insert(Arc::clone(&empty), RuntimeExistentialEvidenceId::EMPTY);
        Self {
            evidence: vec![empty],
            interner,
        }
    }
}

impl RuntimeExistentialEvidenceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, evidence: RuntimeExistentialEvidence) -> RuntimeExistentialEvidenceId {
        if let Some(&id) = self.interner.get(&evidence) {
            return id;
        }
        let id = RuntimeExistentialEvidenceId(u32::try_from(self.evidence.len()).expect("runtime existential evidence ID exhausted"));
        let evidence = Arc::new(evidence);
        self.evidence.push(Arc::clone(&evidence));
        self.interner.insert(evidence, id);
        id
    }

    pub fn get(&self, id: RuntimeExistentialEvidenceId) -> Option<&RuntimeExistentialEvidence> {
        self.evidence.get(id.0 as usize).map(Arc::as_ref)
    }

    pub fn handles(&self) -> impl Iterator<Item = ObjRef> + '_ {
        self.evidence
            .iter()
            .flat_map(|e| e.views.iter().flat_map(|v| v.slots.iter().flatten().flat_map(|s| s.handles())))
    }

    pub fn len(&self) -> usize {
        self.evidence.len()
    }

    pub fn is_empty(&self) -> bool {
        self.evidence.is_empty()
    }
}

#[allow(dead_code)]
fn _requirement_identity_is_semantic(_: TraitRequirementId) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typing::environment::RuntimeTypeEnvironmentId;

    fn merge_fixture() -> (RuntimeConformanceSlot, RuntimeConformanceSlot) {
        let mut objects = slotmap::SlotMap::<ObjRef, ()>::with_key();
        let slot = |method| RuntimeConformanceSlot::direct(method, RuntimeTypeEnvironmentId::EMPTY, RuntimeConformanceEnvironmentId::EMPTY);
        (slot(objects.insert(())), slot(objects.insert(())))
    }

    fn single(slot: RuntimeConformanceSlot) -> RuntimeConformanceEnvironment {
        RuntimeConformanceEnvironment::new(vec![Some(slot)])
    }

    #[test]
    fn runtime_conformance_environment_merge_unions_disjoint_slots() {
        let (a, b) = merge_fixture();
        let left = RuntimeConformanceEnvironment::new(vec![Some(a.clone()), None]);
        let right = RuntimeConformanceEnvironment::new(vec![None, Some(b.clone())]);
        let expected = RuntimeConformanceEnvironment::new(vec![Some(a), Some(b)]);
        assert_eq!(left.merge_checked(&right), Some(expected.clone()));
        assert_eq!(right.merge_checked(&left), Some(expected));
    }

    #[test]
    fn runtime_conformance_environment_merge_is_idempotent() {
        let (a, _) = merge_fixture();
        let environment = RuntimeConformanceEnvironment::new(vec![None, Some(a), None]);
        assert_eq!(environment.merge_checked(&environment), Some(environment.clone()));
    }

    #[test]
    fn runtime_conformance_environment_merge_preserves_sparse_indices() {
        let (a, b) = merge_fixture();
        let left = RuntimeConformanceEnvironment::new(vec![None, Some(a.clone())]);
        let right = RuntimeConformanceEnvironment::new(vec![None, None, None, Some(b.clone()), None]);
        assert_eq!(
            left.merge_checked(&right),
            Some(RuntimeConformanceEnvironment::new(vec![None, Some(a), None, Some(b), None]))
        );
    }

    #[test]
    fn runtime_conformance_environment_merge_rejects_different_methods() {
        let (a, b) = merge_fixture();
        assert_eq!(single(a).merge_checked(&single(b)), None);
    }

    #[test]
    fn runtime_conformance_environment_merge_rejects_different_route_arms() {
        let (mut a, b) = merge_fixture();
        a.route_arms = Some(Arc::from([Some(a.method), None]));
        let mut other = a.clone();
        other.route_arms = Some(Arc::from([Some(b.method), None]));
        assert_eq!(single(a).merge_checked(&single(other)), None);
    }

    #[test]
    fn runtime_conformance_environment_merge_rejects_different_selection_authority() {
        use crate::chunk::ExecutableTraitSelectionTarget;
        use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
        let (a, _) = merge_fixture();
        let owner = DeclarationId::new(telos_modules::ModuleId::universe_root(), "MergeFixture".into());
        let first = telos_common::selector::Selector::decode("first");
        let second = telos_common::selector::Selector::decode("second");
        let first_callable = CallableId::method(owner.clone(), first.clone(), DispatchSide::Instance);
        let second_callable = CallableId::method(owner, second.clone(), DispatchSide::Instance);
        let b = a.clone().with_selection(ExecutableTraitSelectionTarget::Callable(first_callable), first);
        let c = a.with_selection(ExecutableTraitSelectionTarget::Callable(second_callable), second);
        assert_eq!(b.method, c.method);
        assert_eq!(single(b).merge_checked(&single(c)), None);
    }

    #[test]
    fn runtime_conformance_environment_merge_rejects_different_nested_type_environment() {
        let (a, _) = merge_fixture();
        let mut b = a.clone();
        b.type_environment = RuntimeTypeEnvironmentId(1);
        assert_eq!(single(a).merge_checked(&single(b)), None);
    }

    #[test]
    fn runtime_conformance_environment_merge_rejects_different_nested_conformance_environment() {
        let (a, _) = merge_fixture();
        let mut b = a.clone();
        b.conformance_environment = RuntimeConformanceEnvironmentId(1);
        assert_eq!(single(a).merge_checked(&single(b)), None);
    }

    #[test]
    fn runtime_completion_merge_refines_empty_activation_environments_for_same_witness() {
        let (projected, _) = merge_fixture();
        let mut completed = projected.clone();
        completed.type_environment = RuntimeTypeEnvironmentId(7);
        completed.conformance_environment = RuntimeConformanceEnvironmentId(9);

        let merged = single(projected)
            .merge_runtime_completion_checked(&single(completed.clone()))
            .expect("runtime completion should refine the same projected witness");
        assert_eq!(merged.slot(0), Some(completed));
    }

    #[test]
    fn runtime_completion_merge_rejects_conflicting_ground_activation_environments() {
        let (mut projected, _) = merge_fixture();
        projected.type_environment = RuntimeTypeEnvironmentId(7);
        projected.conformance_environment = RuntimeConformanceEnvironmentId(9);
        let mut completed = projected.clone();
        completed.type_environment = RuntimeTypeEnvironmentId(8);
        assert_eq!(single(projected).merge_runtime_completion_checked(&single(completed)), None);
    }

    #[test]
    fn runtime_conformance_environment_merge_accepts_empty_identity() {
        let (a, _) = merge_fixture();
        let environment = single(a);
        let empty = RuntimeConformanceEnvironment::new(vec![]);
        assert_eq!(environment.merge_checked(&empty), Some(environment.clone()));
        assert_eq!(empty.merge_checked(&environment), Some(environment));
    }

    #[test]
    fn conformance_interner_and_arena_share_payload_and_preserve_roots() {
        let mut objects = slotmap::SlotMap::<ObjRef, ()>::with_key();
        let head = objects.insert(());
        let arm = objects.insert(());
        let mut slot = RuntimeConformanceSlot::direct(head, RuntimeTypeEnvironmentId::EMPTY, RuntimeConformanceEnvironmentId::EMPTY);
        slot.route_arms = Some(Arc::from([Some(arm), None]));
        let environment = RuntimeConformanceEnvironment::new(vec![None, Some(slot)]);
        let mut registry = RuntimeConformanceEnvironmentRegistry::new();
        let id = registry.intern(environment.clone());
        assert_eq!(registry.intern(environment.clone()), id);
        assert_eq!(registry.len(), 2);
        let key = registry.interner.get_key_value(&environment).unwrap().0;
        assert!(Arc::ptr_eq(&registry.environments[id.0 as usize], key));
        assert_eq!(registry.target(id, 1), Some(head));
        assert_eq!(registry.target(id, 0), None);
        assert_eq!(registry.handles().collect::<Vec<_>>(), vec![head, arm]);
        let cloned = registry.clone();
        assert!(Arc::ptr_eq(&registry.environments[id.0 as usize], &cloned.environments[id.0 as usize]));
        assert_eq!(cloned.handles().collect::<Vec<_>>(), vec![head, arm]);
    }

    #[test]
    fn existential_interner_and_arena_share_payload_and_preserve_roots() {
        let mut objects = slotmap::SlotMap::<ObjRef, ()>::with_key();
        let head = objects.insert(());
        let slot = RuntimeConformanceSlot::direct(head, RuntimeTypeEnvironmentId::EMPTY, RuntimeConformanceEnvironmentId::EMPTY);
        let trait_ref = telos_semantic::traits::TraitRef::new(
            telos_semantic::identity::DeclarationId::new(telos_modules::ModuleId::universe_root(), "Marker".into()),
            Vec::new(),
        );
        let evidence = RuntimeExistentialEvidence::new(vec![RuntimeExistentialView::new(trait_ref.clone(), vec![Some(slot)])]);
        let mut registry = RuntimeExistentialEvidenceRegistry::new();
        let id = registry.intern(evidence.clone());
        assert_eq!(registry.intern(evidence.clone()), id);
        assert_eq!(registry.len(), 2);
        let key = registry.interner.get_key_value(&evidence).unwrap().0;
        assert!(Arc::ptr_eq(&registry.evidence[id.0 as usize], key));
        assert_eq!(registry.get(id).unwrap().view_for(&trait_ref).unwrap().slot(0).unwrap().method, head);
        assert_eq!(registry.handles().collect::<Vec<_>>(), vec![head]);
        let cloned = registry.clone();
        assert!(Arc::ptr_eq(&registry.evidence[id.0 as usize], &cloned.evidence[id.0 as usize]));
        assert_eq!(cloned.handles().collect::<Vec<_>>(), vec![head]);
    }
}
