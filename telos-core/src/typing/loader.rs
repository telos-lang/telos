//! Validates and loads immutable semantic metadata pools into VM runtime structures.

use crate::error::{PhResult, RuntimeError};
use crate::heap::ClassId;
use crate::typing::handle::MetadataPoolId;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use telos_type_meta::bundle::SemanticMetadataBundle;
use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef};
use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

/// Validated immutable metadata pool owned by the VM.
#[derive(Clone, Debug)]
pub struct LoadedSemanticMetadata {
    pub id: MetadataPoolId,
    pub bundle: Arc<SemanticMetadataBundle>,
    pub semantic_snapshot: Option<Arc<telos_semantic::SemanticSnapshot>>,
    callable_index: OnceLock<Arc<PoolCallableIndex>>,
}

#[derive(Debug)]
struct PoolCallableIndex {
    // Retain the exact authority used to build the ordinal lists.
    bundle: Arc<SemanticMetadataBundle>,
    by_callable: HashMap<StableCallableRef, Vec<usize>>,
    by_owner: HashMap<StableDeclarationRef, Vec<usize>>,
}

impl PoolCallableIndex {
    fn new(bundle: Arc<SemanticMetadataBundle>) -> Self {
        let mut by_callable = HashMap::<_, Vec<_>>::new();
        let mut by_owner = HashMap::<_, Vec<_>>::new();
        for (ordinal, row) in bundle.callables.iter().enumerate() {
            by_callable.entry(row.callable.clone()).or_default().push(ordinal);
            if let StableCallableOwnerRef::Declaration(owner) = &row.callable.owner {
                by_owner.entry(owner.clone()).or_default().push(ordinal);
            }
        }
        Self { bundle, by_callable, by_owner }
    }

    fn candidates(&self, declaration: &telos_type_meta::declaration::DeclarationTypeRecord) -> Vec<usize> {
        let mut result = Vec::new();
        for callable in declaration.instance_callables.iter().chain(&declaration.class_callables) {
            if let Some(rows) = self.by_callable.get(callable) {
                result.extend_from_slice(rows);
            }
        }
        if let Some(rows) = self.by_owner.get(&declaration.declaration) {
            result.extend_from_slice(rows);
        }
        result.sort_unstable();
        result.dedup();
        result
    }
}

impl LoadedSemanticMetadata {
    pub fn new(id: MetadataPoolId, bundle: Arc<SemanticMetadataBundle>) -> Self {
        Self {
            id,
            bundle,
            semantic_snapshot: None,
            callable_index: OnceLock::new(),
        }
    }

    pub(crate) fn callable_candidates(
        &self,
        bundle: &SemanticMetadataBundle,
        declaration: &telos_type_meta::declaration::DeclarationTypeRecord,
    ) -> Option<Vec<usize>> {
        #[cfg(feature = "perf-observability")]
        {
            static SCAN: OnceLock<bool> = OnceLock::new();
            if *SCAN.get_or_init(|| std::env::var_os("TELOS_PERF_SCAN_METADATA_CALLABLES").as_deref() == Some(std::ffi::OsStr::new("1"))) {
                return None;
            }
        }
        if self.id.0 != 0 || !std::ptr::eq(self.bundle.as_ref(), bundle) {
            return None;
        }
        let index = self.callable_index.get_or_init(|| {
            crate::perf_counter!(telos_observability::PerfCounter::MetadataCallableIndexBuildRows, self.bundle.callables.len());
            Arc::new(crate::perf_span!(telos_observability::PerfPhase::MetadataCallableIndexBuild, || {
                PoolCallableIndex::new(Arc::clone(&self.bundle))
            }))
        });
        // Public bundle replacement must not make previously indexed ordinals authoritative.
        Arc::ptr_eq(&index.bundle, &self.bundle).then(|| index.candidates(declaration))
    }

    pub fn with_semantic_snapshot(mut self, semantic_snapshot: Option<Arc<telos_semantic::SemanticSnapshot>>) -> Self {
        self.semantic_snapshot = semantic_snapshot;
        self
    }
}

/// Runtime table mapping stable declaration references to loaded runtime `ClassId`s.
#[derive(Clone, Debug, Default)]
pub struct RuntimeNominalBindingTable {
    bindings: HashMap<StableDeclarationRef, ClassId>,
}

impl RuntimeNominalBindingTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, decl: StableDeclarationRef, class: ClassId) {
        self.bindings.insert(decl, class);
    }

    pub fn get(&self, decl: &StableDeclarationRef) -> Option<ClassId> {
        self.bindings.get(decl).copied()
    }
}

/// Loads and validates a `SemanticMetadataBundle`.
pub fn load_metadata_bundle(pool_id: MetadataPoolId, bundle: Arc<SemanticMetadataBundle>, limits: &ValidationLimits) -> PhResult<LoadedSemanticMetadata> {
    validate_metadata_bundle(&bundle, limits).map_err(|e| RuntimeError::Internal(format!("metadata validation failed: {e}")))?;
    Ok(LoadedSemanticMetadata::new(pool_id, bundle))
}

#[cfg(test)]
mod optimization_tests {
    use super::*;

    #[test]
    #[ignore = "requires pinned full Universe artifact"]
    fn optimization_pool_callable_index_matches_universe_scan() {
        let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH").expect("pinned Universe");
        let universe = crate::modules::canonical_artifact::load_universe_telosc(
            std::path::Path::new(&path),
            &telos_compiler_artifact::limits::ValidationLimits::default(),
        )
        .unwrap();
        let vm = universe.new_vm().unwrap();
        let loaded = vm.typing_registry.get_pool(MetadataPoolId(0)).unwrap();
        let bundle = &loaded.bundle;
        let start = std::time::Instant::now();
        let index = PoolCallableIndex::new(Arc::clone(bundle));
        let build_ns = start.elapsed().as_nanos();
        let mut scan_ns = 0;
        let mut indexed_ns = 0;
        let mut visited = 0;
        let mut selected = 0;
        for declaration in &bundle.declarations {
            let start = std::time::Instant::now();
            let expected = bundle
                .callables
                .iter()
                .enumerate()
                .filter_map(|(ordinal, row)| {
                    (declaration.instance_callables.contains(&row.callable)
                        || declaration.class_callables.contains(&row.callable)
                        || matches!(&row.callable.owner, StableCallableOwnerRef::Declaration(owner) if owner == &declaration.declaration))
                    .then_some(ordinal)
                })
                .collect::<Vec<_>>();
            scan_ns += start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            let actual = index.candidates(declaration);
            indexed_ns += start.elapsed().as_nanos();
            assert_eq!(actual, expected);
            visited += bundle.callables.len();
            selected += actual.len();
        }
        println!(
            "metadata ordinal scan visits={visited} selected={selected} scan_ms={:.3} build_ms={:.3} indexed_ms={:.3}",
            scan_ns as f64 / 1e6,
            build_ns as f64 / 1e6,
            indexed_ns as f64 / 1e6
        );

        // Exercise the index in isolation with repeated identities, explicit
        // membership on both sides, and an inherent row outside both lists.
        // These are synthetic selection inputs, not admitted artifacts.
        let mut duplicate = bundle.as_ref().clone();
        let mut declaration = duplicate
            .declarations
            .iter()
            .find(|d| {
                duplicate
                    .callables
                    .iter()
                    .any(|r| matches!(&r.callable.owner, StableCallableOwnerRef::Declaration(o) if o == &d.declaration))
            })
            .unwrap()
            .clone();
        let inherent = duplicate
            .callables
            .iter()
            .find(|r| matches!(&r.callable.owner, StableCallableOwnerRef::Declaration(o) if o == &declaration.declaration))
            .unwrap()
            .clone();
        let foreign = duplicate
            .callables
            .iter()
            .find(|r| matches!(&r.callable.owner, StableCallableOwnerRef::Declaration(o) if o != &declaration.declaration))
            .unwrap()
            .clone();
        let unrelated = duplicate
            .callables
            .iter()
            .find(|r| r.callable != foreign.callable && !matches!(&r.callable.owner, StableCallableOwnerRef::Declaration(o) if o == &declaration.declaration))
            .unwrap()
            .clone();
        declaration.instance_callables = vec![foreign.callable.clone(), foreign.callable.clone()].into_boxed_slice();
        declaration.class_callables = vec![foreign.callable.clone()].into_boxed_slice();
        duplicate.callables = vec![inherent.clone(), foreign.clone(), unrelated, inherent, foreign].into_boxed_slice();
        let duplicate = Arc::new(duplicate);
        assert_eq!(PoolCallableIndex::new(duplicate.clone()).candidates(&declaration), vec![0, 1, 3, 4]);
        let mut loaded = LoadedSemanticMetadata::new(MetadataPoolId(0), duplicate.clone());
        assert_eq!(loaded.callable_candidates(&duplicate, &declaration), Some(vec![0, 1, 3, 4]));
        assert!(loaded.callable_candidates(bundle, &declaration).is_none());
        loaded.bundle = bundle.clone();
        assert!(
            loaded.callable_candidates(bundle, &declaration).is_none(),
            "replaced authority must not use old ordinals"
        );
        let pending = LoadedSemanticMetadata::new(MetadataPoolId(1), duplicate.clone());
        assert!(
            pending.callable_candidates(&duplicate, &declaration).is_none(),
            "unqualified pools retain scans"
        );
    }

    #[test]
    #[ignore = "requires pinned full Universe artifact"]
    fn optimization_universe_binding_identity_is_vm_local_and_gc_safe() {
        use telos_modules::{DeclarationId, ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
        let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH").expect("pinned Universe");
        let universe = crate::modules::canonical_artifact::load_universe_telosc(
            std::path::Path::new(&path),
            &telos_compiler_artifact::limits::ValidationLimits::default(),
        )
        .unwrap();
        for _ in 0..2 {
            let mut vm = universe.new_vm().unwrap();
            for after_gc in [false, true] {
                if after_gc {
                    vm.force_gc();
                }
                let mut hidden = 0;
                for binding in telos_native_meta::UNIVERSE_BINDINGS {
                    let declaration = telos_semantic::core_surface::universe_declaration(binding.key);
                    let resolved = vm.resolve_universe_declaration_class(&declaration);
                    assert_eq!(resolved, Some(vm.universe.classes.resolve(binding.key)));
                    let reference = if vm.resolve_universe_declaration_class(&declaration) == Some(vm.universe.classes.none_class) {
                        hidden += 1;
                        None
                    } else {
                        vm.resolve_universe_declaration_class(&declaration)
                    };
                    assert_eq!(reference, resolved.filter(|id| *id != vm.universe.classes.none_class));
                    let wrong_module = ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("optimization_wrong_module").unwrap(),
                    ]));
                    assert_eq!(
                        vm.resolve_universe_declaration_class(&DeclarationId::new(wrong_module, declaration.name.clone())),
                        None
                    );
                    let foreign = ModuleId::resolved(ResolvedProjectId::from_raw(1), declaration.module.path.clone());
                    assert_eq!(
                        vm.resolve_universe_declaration_class(&DeclarationId::new(foreign, declaration.name.clone())),
                        None
                    );
                }
                assert!(hidden > 0, "exercise the hidden None class");
            }
        }
    }
}
