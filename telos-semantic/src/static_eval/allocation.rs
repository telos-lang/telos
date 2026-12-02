//! Generative identity for allocations made during static evaluation.
//!
//! The query owning an evaluation supplies a portable owner and revision. The
//! revision must include every input capable of changing the evaluation; it is
//! not the resulting value's fingerprint. One allocator is shared by nested
//! evaluators so repeated execution of the same source site remains distinct.

use telos_type_meta::fingerprint::{Fingerprint128, FingerprintBuilder};

/// Stable identity and input revision of an owning static-evaluation query.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticEvaluationRoot {
    /// Authenticated module that owns the evaluation's runtime world.
    pub owner_module: crate::identity::ModuleId,
    pub owner: Fingerprint128,
    pub revision: Fingerprint128,
}

impl StaticEvaluationRoot {
    /// Constructs a durable root for one named semantic evaluation owner.
    /// The owning module is retained separately for authenticated relocation;
    /// the owner digest is therefore intentionally module-relative.
    pub fn named(owner_module: crate::identity::ModuleId, domain: &str, owner_name: &str, revision: crate::db::InputFingerprint) -> Self {
        let mut owner = FingerprintBuilder::new();
        owner.write_str("telos.static-evaluation-root");
        owner.write_str(domain);
        owner.write_str(owner_name);
        Self {
            owner_module,
            owner: owner.finish(),
            revision: Fingerprint128::from_u128(revision.fingerprint().as_u128()),
        }
    }

    pub fn static_constant(body: &crate::static_constant::CheckedStaticConstantInitializer) -> Self {
        Self::for_constant(&body.id, body.input_fingerprint)
    }

    /// Reconstructs the allocation root from the durable initializer authority.
    pub fn for_constant(id: &crate::static_constant::StaticConstantId, revision: crate::db::InputFingerprint) -> Self {
        Self::named(id.module().clone(), "constant", id.name(), revision)
    }

    pub fn checked_definition(body: &crate::static_definition::CheckedStaticBody) -> Self {
        Self::named(body.owner.0.module.clone(), "definition", body.owner.0.name.as_ref(), body.input_fingerprint)
    }

    pub fn canonical_definition(program: &crate::static_definition::CanonicalStaticProgram) -> Self {
        Self::named(
            program.owner.0.module.clone(),
            "definition",
            program.owner.0.name.as_ref(),
            program.input_fingerprint,
        )
    }
}

/// Identity of one generative allocation in a static evaluation.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticAllocationId {
    pub root: StaticEvaluationRoot,
    pub ordinal: u64,
}

/// Per-root allocation state. It must travel into and back out of nested
/// evaluators; reconstructing it for a nested call would reuse identities.
#[derive(Clone, Debug)]
pub struct StaticAllocationState {
    root: StaticEvaluationRoot,
    next_ordinal: u64,
}

impl StaticAllocationState {
    pub fn new(root: StaticEvaluationRoot) -> Self {
        Self { root, next_ordinal: 0 }
    }

    /// Allocates a fresh identity, failing closed if the ordinal is exhausted.
    pub fn allocate(&mut self) -> Option<StaticAllocationId> {
        let ordinal = self.next_ordinal;
        self.next_ordinal = ordinal.checked_add(1)?;
        Some(StaticAllocationId {
            root: self.root.clone(),
            ordinal,
        })
    }

    /// A memoized call may be replayed only when no generative allocation
    /// occurred since its entry. The marker also works across nested calls.
    pub fn marker(&self) -> u64 {
        self.next_ordinal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(owner: u128, revision: u128) -> StaticEvaluationRoot {
        StaticEvaluationRoot {
            owner_module: crate::identity::ModuleId::universe_root(),
            owner: Fingerprint128::from_u128(owner),
            revision: Fingerprint128::from_u128(revision),
        }
    }

    #[test]
    fn allocations_are_distinct_and_reproducible_under_a_stable_root() {
        let mut first = StaticAllocationState::new(root(1, 2));
        let start = first.marker();
        let a = first.allocate().unwrap();
        let b = first.allocate().unwrap();
        assert_ne!(a, b);
        assert_ne!(first.marker(), start);
        let mut replay = StaticAllocationState::new(root(1, 2));
        assert_eq!(replay.allocate(), Some(a.clone()));
        assert_eq!(replay.allocate(), Some(b));
        assert_ne!(StaticAllocationState::new(root(1, 3)).allocate(), Some(a.clone()));
        assert_ne!(StaticAllocationState::new(root(2, 2)).allocate(), Some(a));
    }
}
