//! Sound probe-local exact semantic helper caches (SCN-010).
//!
//! Replaces the unsafe `ProbeBlockCacheEntry` whole-block shortcut with exact
//! semantic-helper caches owned by `CheckerControl`:
//! 1. `ProbeSubstitutionCache`: exact `(TypeId, type_bindings, value_bindings) -> TypeId`.
//! 2. `ProbeConformanceCache`: exact `(GenericConformanceKey, Option<GenericEvidenceEnvironment>) -> GenericConformanceProof`.
//! 3. `ScopedRelationCache`: exact subtype/relation cache (Rank 12, `CheckerControl::relation_cache`).

use crate::generic_evidence::{GenericConformanceKey, GenericConformanceProof, GenericEvidenceEnvironment};
use crate::static_value::StaticValueId;
use crate::types::id::{TypeId, TypeParameterId};
use crate::types::store::TypeStore;
use crate::types::substitution::TypeSubstitution;
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub(crate) struct ProbeSubstitutionKey {
    pub(crate) ty: TypeId,
    pub(crate) type_bindings: Vec<(TypeParameterId, TypeId)>,
    pub(crate) value_bindings: Vec<(TypeParameterId, StaticValueId)>,
}

impl ProbeSubstitutionKey {
    pub(crate) fn from_substitution(substitution: &TypeSubstitution, ty: TypeId) -> Self {
        let type_bindings = substitution.bindings().iter().map(|(&k, &v)| (k, v)).collect();
        let value_bindings = substitution.value_bindings().iter().map(|(&k, &v)| (k, v)).collect();
        Self {
            ty,
            type_bindings,
            value_bindings,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct ProbeSubstitutionCache {
    entries: HashMap<ProbeSubstitutionKey, TypeId>,
    pub(crate) hits: u64,
    pub(crate) misses: u64,
}

impl ProbeSubstitutionCache {
    pub(crate) fn get(&mut self, key: &ProbeSubstitutionKey) -> Option<TypeId> {
        if let Some(&ty) = self.entries.get(key) {
            self.hits += 1;
            Some(ty)
        } else {
            self.misses += 1;
            None
        }
    }

    pub(crate) fn insert(&mut self, key: ProbeSubstitutionKey, result: TypeId) {
        self.entries.insert(key, result);
    }
}

#[derive(Debug, Default)]
pub(crate) struct ProbeConformanceCache {
    entries: HashMap<GenericConformanceKey, Vec<(Option<GenericEvidenceEnvironment>, GenericConformanceProof)>>,
    pub(crate) hits: u64,
    pub(crate) misses: u64,
}

impl ProbeConformanceCache {
    pub(crate) fn get(
        &mut self,
        key: &GenericConformanceKey,
        environment: Option<&GenericEvidenceEnvironment>,
    ) -> Option<GenericConformanceProof> {
        if let Some(buckets) = self.entries.get(key) {
            for (cached_env, proof) in buckets {
                if cached_env.as_ref() == environment {
                    self.hits += 1;
                    return Some(proof.clone());
                }
            }
        }
        self.misses += 1;
        None
    }

    pub(crate) fn insert(
        &mut self,
        key: GenericConformanceKey,
        environment: Option<GenericEvidenceEnvironment>,
        proof: GenericConformanceProof,
    ) {
        if matches!(
            proof,
            GenericConformanceProof::Cancelled | GenericConformanceProof::BudgetExceeded(_)
        ) {
            return;
        }
        let buckets = self.entries.entry(key).or_default();
        for (cached_env, existing_proof) in buckets.iter_mut() {
            if *cached_env == environment {
                *existing_proof = proof;
                return;
            }
        }
        buckets.push((environment, proof));
    }
}

#[derive(Debug, Default)]
pub(crate) struct ProbeHelperCaches {
    pub(crate) substitutions: ProbeSubstitutionCache,
    pub(crate) conformance_proofs: ProbeConformanceCache,
}

impl ProbeHelperCaches {
    pub(crate) fn apply_substitution(
        &mut self,
        substitution: &TypeSubstitution,
        store: &mut TypeStore,
        ty: TypeId,
    ) -> TypeId {
        if substitution.is_empty() {
            return ty;
        }
        let key = ProbeSubstitutionKey::from_substitution(substitution, ty);
        if let Some(cached) = self.substitutions.get(&key) {
            return cached;
        }
        let result = substitution.apply(store, ty);
        self.substitutions.insert(key, result);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::DeclarationId;
    use crate::types::id::KindId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_modules::identity::ModuleId;

    #[test]
    fn probe_substitution_cache_reuses_exact_results_and_isolates_distinct_bindings() {
        let mut store = TypeStore::new();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "Box".into()));
        let t_id = store.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE));
        let int_ty = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Int".into()));
        let str_ty = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "String".into()));
        let t_ty = store.parameter_form(t_id);

        let mut subst1 = TypeSubstitution::new();
        subst1.bind_source(t_id, int_ty).unwrap();
        let mut subst2 = TypeSubstitution::new();
        subst2.bind_source(t_id, str_ty).unwrap();

        let mut caches = ProbeHelperCaches::default();
        assert_eq!(caches.apply_substitution(&subst1, &mut store, t_ty), int_ty);
        assert_eq!(caches.substitutions.misses, 1);
        assert_eq!(caches.substitutions.hits, 0);

        assert_eq!(caches.apply_substitution(&subst1, &mut store, t_ty), int_ty);
        assert_eq!(caches.substitutions.hits, 1);

        assert_eq!(caches.apply_substitution(&subst2, &mut store, t_ty), str_ty);
        assert_eq!(caches.substitutions.misses, 2);
    }
}
