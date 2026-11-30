//! Runtime carrier for compiler-selected conformance targets.
//!
//! This registry contains executable method bindings and their optional
//! compiler-selected canonical provenance. It is not a semantic lookup table:
//! semantic analysis has already selected each requirement target.

use crate::heap::ObjRef;
use std::collections::HashMap;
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
            },
            None => crate::method::FrozenMethodBinding::Direct(self.method),
        }
    }

    pub fn handles(&self) -> impl Iterator<Item = ObjRef> + '_ {
        std::iter::once(self.method).chain(self.route_arms.iter().flat_map(|arms| arms.iter().flatten().copied()))
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeConformanceEnvironment {
    pub slots: Box<[Option<RuntimeConformanceSlot>]>,
}

impl RuntimeConformanceEnvironment {
    pub fn new(slots: Vec<Option<RuntimeConformanceSlot>>) -> Self {
        Self {
            slots: slots.into_boxed_slice(),
        }
    }

    pub fn slot(&self, slot: u16) -> Option<RuntimeConformanceSlot> {
        self.slots.get(slot as usize).cloned().flatten()
    }

    pub fn target(&self, slot: u16) -> Option<ObjRef> {
        self.slot(slot).map(|s| s.method)
    }
}

#[derive(Clone, Debug)]
pub struct RuntimeConformanceEnvironmentRegistry {
    environments: Vec<RuntimeConformanceEnvironment>,
    interner: HashMap<RuntimeConformanceEnvironment, RuntimeConformanceEnvironmentId>,
}

impl Default for RuntimeConformanceEnvironmentRegistry {
    fn default() -> Self {
        let empty = RuntimeConformanceEnvironment::new(Vec::new());
        let mut interner = HashMap::new();
        interner.insert(empty.clone(), RuntimeConformanceEnvironmentId::EMPTY);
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
        let id = RuntimeConformanceEnvironmentId(self.environments.len() as u32);
        self.environments.push(environment.clone());
        self.interner.insert(environment, id);
        id
    }

    pub fn get(&self, id: RuntimeConformanceEnvironmentId) -> Option<&RuntimeConformanceEnvironment> {
        self.environments.get(id.0 as usize)
    }

    pub fn slot(&self, id: RuntimeConformanceEnvironmentId, slot: u16) -> Option<RuntimeConformanceSlot> {
        self.get(id).and_then(|environment| environment.slot(slot))
    }

    pub fn target(&self, id: RuntimeConformanceEnvironmentId, slot: u16) -> Option<ObjRef> {
        self.get(id).and_then(|environment| environment.target(slot))
    }

    pub fn handles(&self) -> impl Iterator<Item = ObjRef> + '_ {
        self.environments
            .iter()
            .flat_map(|environment| environment.slots.iter().flatten().flat_map(|s| s.handles()))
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
    evidence: Vec<RuntimeExistentialEvidence>,
    interner: HashMap<RuntimeExistentialEvidence, RuntimeExistentialEvidenceId>,
}

impl Default for RuntimeExistentialEvidenceRegistry {
    fn default() -> Self {
        let empty = RuntimeExistentialEvidence::new(Vec::new());
        let mut interner = HashMap::new();
        interner.insert(empty.clone(), RuntimeExistentialEvidenceId::EMPTY);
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
        let id = RuntimeExistentialEvidenceId(self.evidence.len() as u32);
        self.evidence.push(evidence.clone());
        self.interner.insert(evidence, id);
        id
    }

    pub fn get(&self, id: RuntimeExistentialEvidenceId) -> Option<&RuntimeExistentialEvidence> {
        self.evidence.get(id.0 as usize)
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
