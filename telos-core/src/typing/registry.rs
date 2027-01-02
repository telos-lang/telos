//! VM-owned RuntimeTypingRegistry.

use crate::heap::ClassId;
use crate::typing::environment::RuntimeTypeEnvironmentId;
use crate::typing::handle::{
    MetadataPoolId, RuntimeCallableSignatureRef, RuntimeDeclarationMetadataRef, RuntimeFieldSignatureRef, RuntimeKindRef, RuntimeTypeRef,
};
use crate::typing::loader::{LoadedSemanticMetadata, RuntimeNominalBindingTable};
use crate::typing::side_table::{MethodImplementationIndex, MethodSemanticIndex};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use telos_semantic::identity::DeclarationId;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::generic::StableTypeParameterRef;
use telos_type_meta::identity::{StableCallableRef, StableDeclarationRef, StableFieldRef, StableModuleRef, StableStaticDomainDeclarationRef};
use telos_type_meta::kind::KindNodeId;
use telos_type_meta::type_node::{TypeNode, TypeNodeId};

fn executable_semantic_digest(fingerprint: Fingerprint128) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.semantic-type.v1");
    hasher.update(fingerprint.as_bytes());
    *hasher.finalize().as_bytes()
}

fn executable_static_value_digest(fingerprint: Fingerprint128) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.semantic-value.v1");
    hasher.update(fingerprint.as_bytes());
    *hasher.finalize().as_bytes()
}

const MAX_CALLABLE_SPECIALIZATION_CACHE: usize = 4096;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct RuntimeCallableSpecializationKey {
    pub(crate) pool: MetadataPoolId,
    pub(crate) record: telos_type_meta::declaration::CallableRecordId,
    pub(crate) receiver: Option<RuntimeTypeRef>,
    pub(crate) callable_generics: Box<[RuntimeTypeRef]>,
    pub(crate) bind_callable_generics: bool,
}

/// Owner-routed nominal query authority for an admitted artifact prefix.
/// All snapshots are checked against the anchor's canonical store lineage at
/// publication; the view never combines independent runtime pool TypeIds.
#[derive(Clone, Debug)]
pub(crate) struct ArtifactReceiverAuthority {
    pub(crate) anchor: Arc<telos_semantic::SemanticSnapshot>,
    pub(crate) owners: HashMap<telos_modules::ProjectIdentity, Arc<telos_semantic::SemanticSnapshot>>,
    pub(crate) generations: Box<[Arc<telos_semantic::SemanticSnapshot>]>,
    pub(crate) composed: Arc<OnceLock<Arc<telos_semantic::SemanticSnapshot>>>,
}

impl ArtifactReceiverAuthority {
    pub(crate) fn snapshot_for_module(&self, module: &telos_modules::ModuleId) -> Option<&telos_semantic::SemanticSnapshot> {
        self.owners.get(&module.project).map(Arc::as_ref)
    }

    /// Lazily composes the validated artifact prefix into one coherent
    /// `SemanticSnapshot` anchored on `self.anchor.store` so cross-package
    /// conformance proofs, trait surfaces, associated projections, and
    /// trait-default layouts see both upstream traits and downstream impls.
    pub(crate) fn composed_snapshot(&self) -> &Arc<telos_semantic::SemanticSnapshot> {
        self.composed
            .get_or_init(|| telos_semantic::ExternalSemanticSessionSeed::compose_artifact_prefix_snapshot(&self.anchor, &self.generations))
    }
}

impl telos_semantic::types::relation::TypeHierarchy for ArtifactReceiverAuthority {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        self.snapshot_for_module(&declaration.module)?.hierarchy.superclass(declaration)
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&telos_semantic::declarations::GenericSupertypeTemplate> {
        self.snapshot_for_module(&declaration.module)?.hierarchy.supertype_template(declaration)
    }

    fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<telos_semantic::types::relation::ClassInheritancePolicy> {
        self.snapshot_for_module(&declaration.module)?.hierarchy.inheritance_policy(declaration)
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        let mut current = sub;
        let mut visited = std::collections::HashSet::new();
        loop {
            if current == sup {
                return true;
            }
            if !visited.insert(current) {
                return false;
            }
            let Some(parent) = self.superclass(current) else {
                return false;
            };
            current = parent;
        }
    }
}

/// Cached per-callable canonical evidence layout for the current snapshot
/// authority. Invalidated whenever a metadata pool or receiver authority is
/// published.
#[derive(Clone, Debug)]
pub(crate) enum CachedCalleeEvidence {
    Empty,
    Present {
        snapshot: Arc<telos_semantic::SemanticSnapshot>,
        callable_id: telos_semantic::identity::CallableId,
        evidence: Arc<telos_semantic::generic_evidence::GenericEvidenceEnvironment>,
    },
}

/// Central runtime typing registry owned by the VM.
#[derive(Clone, Debug, Default)]
pub struct RuntimeTypingRegistry {
    pools: Vec<Arc<LoadedSemanticMetadata>>,
    nominal_bindings: RuntimeNominalBindingTable,
    runtime_declarations: std::collections::HashMap<ClassId, StableDeclarationRef>,
    declaration_identities: std::collections::HashMap<(telos_modules::ModuleId, Box<str>), StableDeclarationRef>,
    stable_modules: std::collections::HashMap<StableModuleRef, telos_modules::ModuleId>,
    runtime_modules: std::collections::HashMap<telos_modules::ModuleId, StableModuleRef>,
    /// Weak cache of source-owned `TypeConstructor` values. Entries are not
    /// GC roots; materialization validates the handle against the heap before
    /// reuse and discards stale generations lazily.
    type_constructors: std::collections::HashMap<StableDeclarationRef, crate::heap::ObjRef>,
    declaration_metadata: std::collections::HashMap<StableDeclarationRef, RuntimeDeclarationMetadataRef>,
    callable_metadata: std::collections::HashMap<StableCallableRef, RuntimeCallableSignatureRef>,
    field_metadata: std::collections::HashMap<StableFieldRef, RuntimeFieldSignatureRef>,
    /// Immutable metadata indexes built once as pools are registered. Runtime
    /// type-query adapters borrow these directly instead of rescanning every
    /// loaded package on each relation or generic specialization.
    parameter_records: HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>,
    parameter_order: Vec<StableTypeParameterRef>,
    static_domains: HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>,
    declaration_type_nodes: HashMap<StableDeclarationRef, RuntimeTypeRef>,
    parameter_type_nodes: HashMap<StableTypeParameterRef, RuntimeTypeRef>,
    canonical_type_digests: HashMap<[u8; 32], RuntimeTypeRef>,
    canonical_kind_digests: HashMap<[u8; 32], RuntimeKindRef>,
    canonical_value_digests: HashMap<[u8; 32], crate::typing::environment::RuntimeStaticValueRef>,
    callable_specializations: HashMap<RuntimeCallableSpecializationKey, (RuntimeTypeEnvironmentId, Box<[(ClassId, Option<ClassId>)]>)>,
    callee_evidence_cache: HashMap<(MetadataPoolId, telos_type_meta::declaration::CallableRecordId), CachedCalleeEvidence>,
    binding_recipe_epoch: u64,
    artifact_receiver_authority: Option<ArtifactReceiverAuthority>,
    pub(crate) metadata_hierarchy: OnceLock<crate::typing::relation::RuntimeMetadataHierarchy>,
    /// Eager parameter prefix for focused runtime subtype queries. No live
    /// heap edges, query inputs or relation outcomes are retained.
    pub(crate) relation_parameter_prefix: OnceLock<Option<Arc<crate::typing::relation::RuntimeRelationParameterPrefix>>>,
    /// Ordered declaration contributions and their paired immutable type arena.
    pub(crate) relation_hierarchy_prefix: OnceLock<Option<Arc<crate::typing::relation::RuntimeRelationHierarchyPrefix>>>,
    semantic_classes: HashMap<DeclarationId, ClassId>,
    class_semantic_declarations: HashMap<ClassId, DeclarationId>,
    stable_classes: HashMap<StableDeclarationRef, ClassId>,
    stable_semantic_declarations: HashMap<StableDeclarationRef, DeclarationId>,
    declarations_by_stable_module: HashMap<StableModuleRef, std::collections::HashSet<StableDeclarationRef>>,
    pub method_semantics: MethodSemanticIndex,
    pub method_implementations: MethodImplementationIndex,
    /// Exact executable methods whose inherent implementation is guarded by
    /// receiver-specialization applicability. This is runtime lowering
    /// provenance, not a fact reconstructed from selector or holder shape.
    conditional_methods: std::collections::HashSet<crate::heap::ObjRef>,
}

impl RuntimeTypingRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_pool(&mut self, pool: LoadedSemanticMetadata) -> MetadataPoolId {
        self.relation_hierarchy_prefix.take();
        self.relation_parameter_prefix.take();
        self.callable_specializations.clear();
        self.callee_evidence_cache.clear();
        self.metadata_hierarchy.take();
        self.advance_binding_recipe_epoch();
        let id = MetadataPoolId(self.pools.len() as u32);

        for (index, record) in pool.bundle.parameters.iter().enumerate() {
            if let std::collections::hash_map::Entry::Vacant(entry) = self.parameter_records.entry(record.id.clone()) {
                entry.insert((id, index));
                self.parameter_order.push(record.id.clone());
            }
        }
        for (index, record) in pool.bundle.static_domains.iter().enumerate() {
            self.static_domains.entry(record.declaration.clone()).or_insert((id, index));
        }
        for (index, entry) in pool.bundle.types.iter().enumerate() {
            let node_ref = RuntimeTypeRef::Base {
                pool: id,
                node: TypeNodeId(index as u32),
            };
            self.canonical_type_digests
                .entry(executable_semantic_digest(entry.structural_fingerprint))
                .or_insert(node_ref);
            match &entry.form {
                TypeNode::Nominal { declaration } => {
                    self.declaration_type_nodes.entry(declaration.clone()).or_insert(node_ref);
                }
                TypeNode::Parameter(parameter) => {
                    self.parameter_type_nodes.entry(parameter.clone()).or_insert(node_ref);
                }
                _ => {}
            }
        }
        for (index, entry) in pool.bundle.static_values.iter().enumerate() {
            self.canonical_value_digests
                .entry(executable_static_value_digest(entry.structural_fingerprint))
                .or_insert(crate::typing::environment::RuntimeStaticValueRef {
                    pool: id,
                    node: telos_type_meta::static_value::StaticValueNodeId(index as u32),
                });
        }
        for (index, entry) in pool.bundle.kinds.iter().enumerate() {
            let kind_ref = RuntimeKindRef::Base {
                pool: id,
                node: KindNodeId(index as u32),
            };
            self.canonical_kind_digests
                .entry(executable_semantic_digest(entry.structural_fingerprint))
                .or_insert(kind_ref);
        }

        for (idx, decl) in pool.bundle.declarations.iter().enumerate() {
            self.declaration_metadata.insert(
                decl.declaration.clone(),
                RuntimeDeclarationMetadataRef {
                    pool: id,
                    record: telos_type_meta::declaration::DeclarationRecordId(idx as u32),
                },
            );
        }
        for (idx, callable) in pool.bundle.callables.iter().enumerate() {
            self.callable_metadata.insert(
                callable.callable.clone(),
                RuntimeCallableSignatureRef {
                    pool: id,
                    record: telos_type_meta::declaration::CallableRecordId(idx as u32),
                    specialization_receiver: None,
                },
            );
        }
        for (idx, field) in pool.bundle.fields.iter().enumerate() {
            self.field_metadata.insert(
                field.field.clone(),
                RuntimeFieldSignatureRef {
                    pool: id,
                    record: telos_type_meta::declaration::FieldRecordId(idx as u32),
                    specialization_receiver: None,
                },
            );
        }
        self.pools.push(Arc::new(pool));
        id
    }

    pub fn get_pool(&self, id: MetadataPoolId) -> Option<&Arc<LoadedSemanticMetadata>> {
        self.pools.get(id.0 as usize)
    }

    pub fn pool_count(&self) -> usize {
        self.pools.len()
    }

    /// Returns a `(MetadataPoolId, StaticValueNodeId)` representing `StaticInt::Small(value)`.
    ///
    /// Reuses an existing canonical pool entry when present; otherwise registers
    /// a minimal synthetic metadata pool carrying the single integer static value.
    pub fn intern_static_int(&mut self, value: i64) -> (MetadataPoolId, telos_type_meta::static_value::StaticValueNodeId) {
        use telos_type_meta::bundle::SemanticMetadataBundle;
        use telos_type_meta::fingerprint::Fingerprint128;
        use telos_type_meta::header::{
            ArtifactIdentityScheme, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity, SEMANTIC_MODEL_VERSION,
            SemanticMetadataHeader, TYPE_METADATA_SCHEMA_VERSION,
        };
        use telos_type_meta::scalar::StaticInt;
        use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, StaticValueNodeId, compute_static_value_fingerprint};

        let node = StaticValueNode::Int(StaticInt::Small(value));
        let structural_fingerprint = compute_static_value_fingerprint(&node, |_| Fingerprint128::ZERO, |_| Fingerprint128::ZERO);
        let digest = executable_static_value_digest(structural_fingerprint);
        if let Some(existing) = self.canonical_value_digests.get(&digest) {
            return (existing.pool, existing.node);
        }
        let bundle = SemanticMetadataBundle {
            header: SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version: SEMANTIC_MODEL_VERSION,
                producer: ProducerIdentity("telos-vm-runtime".into()),
                producer_version: "1".into(),
                native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
                profile: MetadataProfile::RuntimePublic,
                features: MetadataFeatures::default(),
                identity_scheme: ArtifactIdentityScheme::V1Standard,
                source_fingerprint: Fingerprint128::ZERO,
                interface_fingerprint: Fingerprint128::ZERO,
            },
            kinds: Box::new([]),
            types: Box::new([]),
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
            static_values: Box::new([StaticValueNodeEntry { node, structural_fingerprint }]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            extensions: Box::new([]),
        };
        let pool_id = self.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(self.pools.len() as u32), Arc::new(bundle)));
        (pool_id, StaticValueNodeId(0))
    }

    /// Marks one exact runtime method as receiver-conditional.
    pub fn mark_method_conditional(&mut self, method: crate::heap::ObjRef) {
        self.conditional_methods.insert(method);
    }

    /// Whether one exact runtime method carries a receiver-dependent guard.
    pub fn method_is_conditional(&self, method: crate::heap::ObjRef) -> bool {
        self.conditional_methods.contains(&method)
    }

    pub fn pools(&self) -> &[Arc<LoadedSemanticMetadata>] {
        &self.pools
    }

    pub(crate) fn parameter_records(&self) -> &HashMap<StableTypeParameterRef, (MetadataPoolId, usize)> {
        &self.parameter_records
    }

    pub(crate) fn parameter_order(&self) -> &[StableTypeParameterRef] {
        &self.parameter_order
    }

    pub(crate) fn static_domains(&self) -> &HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)> {
        &self.static_domains
    }

    pub(crate) fn declaration_type_nodes(&self) -> &HashMap<StableDeclarationRef, RuntimeTypeRef> {
        &self.declaration_type_nodes
    }

    pub(crate) fn parameter_type_nodes(&self) -> &HashMap<StableTypeParameterRef, RuntimeTypeRef> {
        &self.parameter_type_nodes
    }

    pub(crate) fn canonical_type_for_digest(&self, digest: &[u8; 32]) -> Option<RuntimeTypeRef> {
        self.canonical_type_digests.get(digest).copied()
    }

    pub(crate) fn canonical_kind_for_digest(&self, digest: &[u8; 32]) -> Option<RuntimeKindRef> {
        self.canonical_kind_digests.get(digest).copied()
    }

    pub(crate) fn canonical_value_for_digest(&self, digest: &[u8; 32]) -> Option<crate::typing::environment::RuntimeStaticValueRef> {
        self.canonical_value_digests.get(digest).copied()
    }

    #[allow(dead_code)]
    pub(crate) fn callable_specialization(&self, key: &RuntimeCallableSpecializationKey) -> Option<RuntimeTypeEnvironmentId> {
        self.callable_specializations.get(key).map(|(environment, _)| *environment)
    }

    pub(crate) fn cache_callable_specialization(&mut self, key: RuntimeCallableSpecializationKey, environment: RuntimeTypeEnvironmentId) {
        if self.callable_specializations.len() >= MAX_CALLABLE_SPECIALIZATION_CACHE && !self.callable_specializations.contains_key(&key) {
            self.callable_specializations.clear();
        }
        self.cache_callable_specialization_with_edges(key, environment, Box::new([]));
    }

    pub(crate) fn callable_specialization_with_heap(
        &self,
        key: &RuntimeCallableSpecializationKey,
        heap: &crate::heap::Heap,
    ) -> Option<RuntimeTypeEnvironmentId> {
        let (environment, edges) = self.callable_specializations.get(key)?;
        edges
            .iter()
            .all(|(class, parent)| heap.as_class(*class).is_some_and(|object| object.superclass == *parent))
            .then_some(*environment)
    }

    pub(crate) fn cache_callable_specialization_with_edges(
        &mut self,
        key: RuntimeCallableSpecializationKey,
        environment: RuntimeTypeEnvironmentId,
        edges: Box<[(ClassId, Option<ClassId>)]>,
    ) {
        if self.callable_specializations.len() >= MAX_CALLABLE_SPECIALIZATION_CACHE && !self.callable_specializations.contains_key(&key) {
            self.callable_specializations.clear();
        }
        self.callable_specializations.insert(key, (environment, edges));
    }

    pub(crate) fn binding_recipe_epoch(&self) -> u64 {
        self.binding_recipe_epoch
    }

    pub(crate) fn cached_callee_evidence(
        &self,
        pool: MetadataPoolId,
        record: telos_type_meta::declaration::CallableRecordId,
    ) -> Option<&CachedCalleeEvidence> {
        self.callee_evidence_cache.get(&(pool, record))
    }

    pub(crate) fn cache_callee_evidence(
        &mut self,
        pool: MetadataPoolId,
        record: telos_type_meta::declaration::CallableRecordId,
        entry: CachedCalleeEvidence,
    ) {
        self.callee_evidence_cache.insert((pool, record), entry);
    }

    fn advance_binding_recipe_epoch(&mut self) {
        self.binding_recipe_epoch = self.binding_recipe_epoch.checked_add(1).expect("runtime typing authority epoch exhausted");
    }

    /// Publish only after all prefix snapshots are installed. A new source
    /// snapshot supersedes this view; unrelated metadata-only pools do not.
    pub(crate) fn publish_artifact_receiver_authority(&mut self, authority: ArtifactReceiverAuthority) -> Result<(), &'static str> {
        if !self
            .semantic_snapshots()
            .next()
            .is_some_and(|snapshot| Arc::ptr_eq(snapshot, &authority.anchor))
            || authority
                .owners
                .values()
                .any(|owner| !self.semantic_snapshots().any(|installed| Arc::ptr_eq(installed, owner)))
            || authority
                .generations
                .iter()
                .any(|generation| !self.semantic_snapshots().any(|installed| Arc::ptr_eq(installed, generation)))
        {
            return Err("artifact receiver authority is not an installed snapshot prefix");
        }
        self.callable_specializations.clear();
        self.callee_evidence_cache.clear();
        self.advance_binding_recipe_epoch();
        self.artifact_receiver_authority = Some(authority);
        Ok(())
    }

    pub(crate) fn artifact_receiver_authority(&self) -> Option<&ArtifactReceiverAuthority> {
        let authority = self.artifact_receiver_authority.as_ref()?;
        self.semantic_snapshots().next().filter(|snapshot| Arc::ptr_eq(snapshot, &authority.anchor))?;
        Some(authority)
    }

    /// Returns loaded semantic snapshots from newest pool to Universe fallback.
    pub fn semantic_snapshots(&self) -> impl Iterator<Item = &Arc<telos_semantic::SemanticSnapshot>> {
        self.pools.iter().rev().filter_map(|loaded| loaded.semantic_snapshot.as_ref())
    }

    pub fn snapshot_for_pool(&self, id: MetadataPoolId) -> Option<&Arc<telos_semantic::SemanticSnapshot>> {
        self.get_pool(id).and_then(|loaded| loaded.semantic_snapshot.as_ref())
    }

    /// Reports whether `parameter` is a Type-kinded value-classified binder
    /// (e.g. `C: Currency`, `D: Dimension`) according to loaded semantic
    /// authority.
    pub(crate) fn parameter_is_value_classified(&self, parameter: &StableTypeParameterRef) -> bool {
        let Some(owner) = crate::typing::relation::RuntimeTypes::parameter_owner_identity(self, &parameter.owner) else {
            return false;
        };
        if let Some(authority) = self.artifact_receiver_authority()
            && let Some(id) = authority.anchor.store.find_type_parameter_id(&owner, parameter.index)
        {
            return authority.anchor.store.type_parameter(id).value_classifier.is_some();
        }
        let preferred = self.parameter_records.get(parameter).and_then(|&(pool, _)| self.snapshot_for_pool(pool));
        for snapshot in preferred.into_iter().chain(self.semantic_snapshots()) {
            if let Some(id) = snapshot.store.find_type_parameter_id(&owner, parameter.index) {
                return snapshot.store.type_parameter(id).value_classifier.is_some();
            }
        }
        false
    }

    pub fn register_nominal_binding(&mut self, decl: StableDeclarationRef, class: ClassId) {
        self.relation_hierarchy_prefix.take();
        self.relation_parameter_prefix.take();
        self.callable_specializations.clear();
        self.callee_evidence_cache.clear();
        self.advance_binding_recipe_epoch();
        self.unindex_stable_declaration(&decl);
        if let Some(previous) = self.stable_classes.get(&decl).copied()
            && previous != class
            && self.runtime_declarations.get(&previous) == Some(&decl)
        {
            self.runtime_declarations.remove(&previous);
            self.class_semantic_declarations.remove(&previous);
        }
        self.nominal_bindings.insert(decl.clone(), class);
        self.stable_classes.insert(decl.clone(), class);
        self.declarations_by_stable_module.entry(decl.module.clone()).or_default().insert(decl.clone());
        self.runtime_declarations.insert(class, decl.clone());
        self.class_semantic_declarations.remove(&class);
        self.index_stable_declaration(&decl);
    }

    /// Records the stable declaration corresponding to one runtime module
    /// symbol before its class is created by module initialization.
    /// Registers the stable metadata identity of one live runtime module.
    ///
    /// This is independent of nominal declarations: a module containing only
    /// receiverless functions still needs to participate in reflection.
    pub fn register_module_identity(&mut self, module: telos_modules::ModuleId, stable_module: StableModuleRef) {
        self.relation_hierarchy_prefix.take();
        self.relation_parameter_prefix.take();
        self.callable_specializations.clear();
        self.callee_evidence_cache.clear();
        self.metadata_hierarchy.take();
        self.advance_binding_recipe_epoch();
        let affected_module = stable_module.clone();
        let new_module_mapping = !self.stable_modules.contains_key(&stable_module);
        match self.stable_modules.get(&stable_module) {
            Some(existing) => debug_assert_eq!(existing, &module, "stable module identity remapped to a different runtime module"),
            None => {
                self.stable_modules.insert(stable_module.clone(), module.clone());
            }
        }
        match self.runtime_modules.get(&module) {
            Some(existing) => debug_assert_eq!(existing, &stable_module, "runtime module identity remapped to a different stable module"),
            None => {
                self.runtime_modules.insert(module, stable_module);
            }
        }
        if new_module_mapping {
            let affected: Vec<_> = self
                .declarations_by_stable_module
                .get(&affected_module)
                .into_iter()
                .flat_map(|declarations| declarations.iter().cloned())
                .collect();
            for declaration in affected {
                self.unindex_stable_declaration(&declaration);
                self.index_stable_declaration(&declaration);
            }
        }
    }

    pub fn register_declaration_identity(&mut self, module: telos_modules::ModuleId, name: Box<str>, declaration: StableDeclarationRef) {
        self.register_module_identity(module.clone(), declaration.module.clone());
        self.declaration_identities.insert((module, name), declaration);
    }

    pub fn declaration_identity(&self, module: &telos_modules::ModuleId, name: &str) -> Option<&StableDeclarationRef> {
        self.declaration_identities.get(&(module.clone(), name.into()))
    }

    /// Resolves one stable metadata module identity to the live runtime module
    /// identity that registered declarations from it.
    ///
    /// This is deliberately keyed by the complete stable module identity rather
    /// than project/path strings reconstructed by reflection. Packages, source
    /// artifacts, and the builtin Universe therefore share one lookup path.
    pub fn runtime_module_identity(&self, module: &StableModuleRef) -> Option<&telos_modules::ModuleId> {
        self.stable_modules.get(module)
    }

    /// Returns the stable metadata identity of one live runtime module.
    ///
    /// The registry is normally queried stable-to-runtime; this reverse lookup
    /// is needed only when runtime-owned synthetic behavior (for example a
    /// module function holder) must be projected back into source-owned
    /// reflection data.
    pub fn stable_module_identity(&self, module: &telos_modules::ModuleId) -> Option<&StableModuleRef> {
        self.runtime_modules.get(module)
    }

    /// Returns the weak cached constructor handle for `declaration`, if any.
    pub fn type_constructor_handle(&self, declaration: &StableDeclarationRef) -> Option<crate::heap::ObjRef> {
        self.type_constructors.get(declaration).copied()
    }

    /// Publishes one live source-owned constructor into the weak cache.
    pub fn cache_type_constructor(&mut self, declaration: StableDeclarationRef, value: crate::heap::ObjRef) {
        self.type_constructors.insert(declaration, value);
    }

    /// Drops a stale weak constructor entry after its heap generation vanished.
    pub fn evict_type_constructor(&mut self, declaration: &StableDeclarationRef) {
        self.type_constructors.remove(declaration);
    }

    fn unindex_stable_declaration(&mut self, stable: &StableDeclarationRef) {
        if let Some(declaration) = self.stable_semantic_declarations.remove(stable) {
            if let Some(&class) = self.stable_classes.get(stable) {
                if self.semantic_classes.get(&declaration) == Some(&class) {
                    self.semantic_classes.remove(&declaration);
                }
                if self.runtime_declarations.get(&class) == Some(stable) {
                    self.class_semantic_declarations.remove(&class);
                }
            }
        }
    }

    fn index_stable_declaration(&mut self, stable: &StableDeclarationRef) {
        let Some(&class) = self.stable_classes.get(stable) else { return };
        let [name] = stable.path.as_ref() else { return };
        let Some(module) = self
            .stable_modules
            .get(&stable.module)
            .cloned()
            .or_else(|| telos_semantic::metadata::stable_identity::from_stable_module(&stable.module).ok())
        else {
            return;
        };
        let declaration = DeclarationId::new(module, name.clone());
        self.semantic_classes.insert(declaration.clone(), class);
        self.stable_semantic_declarations.insert(stable.clone(), declaration.clone());
        if self.runtime_declarations.get(&class) == Some(stable) {
            self.class_semantic_declarations.insert(class, declaration);
        }
    }

    pub(crate) fn class_for_semantic_declaration(&self, declaration: &DeclarationId) -> Option<ClassId> {
        self.semantic_classes.get(declaration).copied()
    }

    pub(crate) fn semantic_declaration_for_class(&self, class: ClassId) -> Option<&DeclarationId> {
        self.class_semantic_declarations.get(&class)
    }

    pub fn resolve_nominal(&self, decl: &StableDeclarationRef) -> Option<ClassId> {
        self.nominal_bindings.get(decl)
    }

    /// Returns the exact metadata declaration previously associated with a
    /// runtime class. Class display names are presentation only and cannot
    /// identify this declaration.
    pub fn declaration_for_nominal(&self, class: ClassId) -> Option<&StableDeclarationRef> {
        self.runtime_declarations.get(&class)
    }

    /// Exact reverse-binding identities, including live classes without a
    /// declaration record in an installed metadata pool.
    pub(crate) fn nominal_declaration_bindings(&self) -> impl Iterator<Item = &StableDeclarationRef> {
        self.runtime_declarations.values()
    }

    pub(crate) fn parameter_variance(&self, param: &StableTypeParameterRef) -> telos_type_meta::generic::VarianceRef {
        let Some(&(pool, index)) = self.parameter_records.get(param) else {
            return telos_type_meta::generic::VarianceRef::Invariant;
        };
        self.get_pool(pool)
            .and_then(|loaded| loaded.bundle.parameters.get(index))
            .map(|record| record.variance)
            .unwrap_or(telos_type_meta::generic::VarianceRef::Invariant)
    }

    pub fn lookup_declaration_metadata(&self, decl: &StableDeclarationRef) -> Option<RuntimeDeclarationMetadataRef> {
        self.declaration_metadata.get(decl).copied()
    }

    pub fn lookup_callable_metadata(&self, callable: &StableCallableRef) -> Option<RuntimeCallableSignatureRef> {
        self.callable_metadata.get(callable).copied()
    }

    pub fn lookup_field_metadata(&self, field: &StableFieldRef) -> Option<RuntimeFieldSignatureRef> {
        self.field_metadata.get(field).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::declaration::{
        CallableSemanticRecord, DeclarationTypeFlags, DeclarationTypeRecord, FieldMutabilityRef, FieldSemanticRecord, PublishedTypeAuthority, PublishedTypeSlot,
    };
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::header::*;
    use telos_type_meta::identity::*;
    use telos_type_meta::type_node::TypeNodeId;

    fn test_header() -> SemanticMetadataHeader {
        SemanticMetadataHeader {
            schema_version: TYPE_METADATA_SCHEMA_VERSION,
            semantic_model_version: SEMANTIC_MODEL_VERSION,
            producer: ProducerIdentity("test".into()),
            producer_version: "1".into(),
            native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
            profile: MetadataProfile::RuntimePublic,
            features: MetadataFeatures::default(),
            identity_scheme: ArtifactIdentityScheme::V1Standard,
            source_fingerprint: Fingerprint128::ZERO,
            interface_fingerprint: Fingerprint128::ZERO,
        }
    }

    #[test]
    fn register_pool_indexes_declarations_callables_and_fields() {
        let mut registry = RuntimeTypingRegistry::new();

        let decl_ref = StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: Box::new(["test".into()]),
            },
            path: Box::new(["MyClass".into()]),
        };

        let callable_ref = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(decl_ref.clone()),
            side: StableDispatchSide::Instance,
            selector: "myMethod".into(),
        };

        let field_ref = StableFieldRef {
            owner: decl_ref.clone(),
            side: StableDispatchSide::Instance,
            name: "myField".into(),
        };

        let bundle = SemanticMetadataBundle {
            header: test_header(),
            kinds: Box::new([]),
            types: Box::new([]),
            scoped_types: Box::new([]),
            parameters: Box::new([]),
            generic_signatures: Box::new([]),
            declarations: Box::new([DeclarationTypeRecord {
                declaration: decl_ref.clone(),
                form: TypeNodeId(0),
                kind: telos_type_meta::kind::KindNodeId(0),
                generic_signature: None,
                superclass_template: None,
                instance_callables: Box::new([]),
                class_callables: Box::new([]),
                instance_fields: Box::new([]),
                class_fields: Box::new([]),
                flags: DeclarationTypeFlags::default(),
                algebraic: None,
                source: None,
            }]),
            static_domains: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            aliases: Box::new([]),
            callables: Box::new([CallableSemanticRecord {
                callable: callable_ref.clone(),
                generic_signature: None,
                parameters: Box::new([]),
                return_type: PublishedTypeSlot::Known {
                    form: TypeNodeId(0),
                    authority: PublishedTypeAuthority::DeclaredAnnotation,
                },
                declared_return_type: Some(PublishedTypeSlot::Known {
                    form: TypeNodeId(0),
                    authority: PublishedTypeAuthority::DeclaredAnnotation,
                }),
                static_call_contract: Some(telos_type_meta::declaration::StaticCallContractRef::RuntimeOrdinary),
                is_final: Some(false),
                is_intrinsic: Some(false),
                source: None,
            }]),
            fields: Box::new([FieldSemanticRecord {
                field: field_ref.clone(),
                mutability: FieldMutabilityRef::Immutable,
                ty: PublishedTypeSlot::Known {
                    form: TypeNodeId(0),
                    authority: PublishedTypeAuthority::DeclaredAnnotation,
                },
                source: None,
            }]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            extensions: Box::new([]),
        };

        let bundle = Arc::new(bundle);
        let pool_id = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), Arc::clone(&bundle)));
        assert_eq!(pool_id, MetadataPoolId(0));

        let decl_meta = registry.lookup_declaration_metadata(&decl_ref).expect("declaration metadata");
        assert_eq!(decl_meta.pool, pool_id);
        assert_eq!(decl_meta.record.0, 0);

        let callable_meta = registry.lookup_callable_metadata(&callable_ref).expect("callable metadata");
        assert_eq!(callable_meta.pool, pool_id);
        assert_eq!(callable_meta.record.0, 0);

        let field_meta = registry.lookup_field_metadata(&field_ref).expect("field metadata");
        assert_eq!(field_meta.pool, pool_id);
        assert_eq!(field_meta.record.0, 0);

        let key = RuntimeCallableSpecializationKey {
            pool: pool_id,
            record: callable_meta.record,
            receiver: None,
            callable_generics: Box::new([]),
            bind_callable_generics: false,
        };
        let id = RuntimeTypeEnvironmentId(7);
        registry.cache_callable_specialization(key.clone(), id);
        assert_eq!(registry.callable_specialization(&key), Some(id));
        let mut different_mode = key.clone();
        different_mode.bind_callable_generics = true;
        assert_eq!(registry.callable_specialization(&different_mode), None);
        registry.register_module_identity(
            telos_semantic::metadata::stable_identity::from_stable_module(&decl_ref.module).unwrap(),
            decl_ref.module.clone(),
        );
        assert_eq!(registry.callable_specialization(&key), None);

        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::{ObservabilityLevel, PerfCounter, PerfRecorder, PerfRunMetadata};
            use telos_type_meta::generic::{GenericSignatureRecord, GenericSignatureRecordId, StableTypeParameterOwnerRef};
            // Exercise the actual specialization entry, not merely the cache
            // data structure. A kernel VM isolates this from Universe startup.
            let mut vm = crate::vm::VM::new_kernel();
            let parameter = StableTypeParameterRef {
                owner: StableTypeParameterOwnerRef::Callable(callable_ref.clone()),
                index: 0,
            };
            let mut generic_bundle = (*bundle).clone();
            generic_bundle.generic_signatures = Box::new([GenericSignatureRecord {
                owner: parameter.owner.clone(),
                parameters: Box::new([parameter.clone()]),
                constraints: Box::new([]),
            }]);
            generic_bundle.callables[0].generic_signature = Some(GenericSignatureRecordId(0));
            let mut child_decl = decl_ref.clone();
            child_decl.path = Box::new(["Child".into()]);
            let mut other_child_decl = decl_ref.clone();
            other_child_decl.path = Box::new(["OtherChild".into()]);
            let mut declarations = generic_bundle.declarations.to_vec();
            let mut child_record = declarations[0].clone();
            child_record.declaration = child_decl.clone();
            declarations.push(child_record.clone());
            child_record.declaration = other_child_decl.clone();
            declarations.push(child_record);
            generic_bundle.declarations = declarations.into_boxed_slice();
            let pool = vm
                .typing_registry
                .register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), Arc::new(generic_bundle)));
            let argument = vm
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Any".into()));
            let recorder = PerfRecorder::new(PerfRunMetadata::new("runtime-specialization-reuse", ObservabilityLevel::Summary));
            let installed = recorder.context().install_current_thread();
            let first = crate::typing::runtime_conformance::specialize_callable_ref_environment(
                &mut vm,
                pool,
                callable_meta.record,
                None,
                &[argument],
                true,
                "specialization counter regression",
            )
            .unwrap();
            assert_ne!(first.type_environment, RuntimeTypeEnvironmentId::EMPTY);
            assert_eq!(first.type_env.get(&parameter), Some(argument));
            for _ in 0..100 {
                let next = crate::typing::runtime_conformance::specialize_callable_ref_environment(
                    &mut vm,
                    pool,
                    callable_meta.record,
                    None,
                    &[argument],
                    true,
                    "specialization counter regression",
                )
                .unwrap();
                assert_eq!(next.type_environment, first.type_environment);
            }
            drop(installed);
            let report = recorder.report();
            let counter = |key| report.counters.get(&key).copied().unwrap_or(0);
            assert_eq!(counter(PerfCounter::RuntimeSpecializationRequests), 101);
            assert_eq!(counter(PerfCounter::RuntimeSpecializationCacheHits), 100);
            assert_eq!(counter(PerfCounter::RuntimeSpecializationCacheMisses), 1);
            assert_eq!(counter(PerfCounter::RuntimeTypeEnvironmentInternRequests), 1);
            assert_eq!(counter(PerfCounter::RuntimeTypeEnvironmentEntriesCreated), 1);
            assert_eq!(counter(PerfCounter::RuntimeTypeAdapterConstructions), 0);
            assert_eq!(counter(PerfCounter::RuntimeHierarchyBuilds), 0);
            println!("specialization reuse: 101 requests, 100 hits, 1 miss, 1 intern, 1 entry, 0 adapters, 0 hierarchy builds");

            // Two receiver misses share one metadata baseline; the warmed
            // receiver result must be checked against its live superclass edge.
            let parent_class = vm.heap.alloc_class(crate::heap::ClassObject::bare("MyClass"));
            let child_class = vm.heap.alloc_class(crate::heap::ClassObject::bare("Child"));
            let other_class = vm.heap.alloc_class(crate::heap::ClassObject::bare("OtherChild"));
            vm.heap.class_mut(child_class).set_superclass(Some(parent_class));
            vm.heap.class_mut(other_class).set_superclass(Some(parent_class));
            vm.typing_registry.register_nominal_binding(decl_ref.clone(), parent_class);
            vm.typing_registry.register_nominal_binding(child_decl, child_class);
            vm.typing_registry.register_nominal_binding(other_child_decl, other_class);
            let first_receiver = vm
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class: child_class });
            let second_receiver = vm
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class: other_class });
            let recorder = PerfRecorder::new(PerfRunMetadata::new("metadata-receiver-reuse", ObservabilityLevel::Summary));
            let installed = recorder.context().install_current_thread();
            let invoke = |vm: &mut crate::vm::VM, receiver| {
                crate::typing::runtime_conformance::specialize_callable_ref_environment(
                    vm,
                    pool,
                    callable_meta.record,
                    Some(receiver),
                    &[argument],
                    true,
                    "receiver cache regression",
                )
            };
            invoke(&mut vm, first_receiver).unwrap();
            invoke(&mut vm, second_receiver).unwrap();
            invoke(&mut vm, first_receiver).unwrap();
            vm.heap.class_mut(child_class).set_superclass(None);
            assert!(invoke(&mut vm, first_receiver).is_err());
            vm.heap.class_mut(child_class).set_superclass(Some(parent_class));
            invoke(&mut vm, first_receiver).unwrap();
            drop(installed);
            let report = recorder.report();
            let counter = |key| report.counters.get(&key).copied().unwrap_or(0);
            assert_eq!(counter(PerfCounter::RuntimeSpecializationRequests), 5);
            assert_eq!(counter(PerfCounter::RuntimeSpecializationCacheHits), 2);
            assert_eq!(counter(PerfCounter::RuntimeSpecializationCacheMisses), 3);
            assert_eq!(counter(PerfCounter::RuntimeHierarchyBuilds), 1);

            // A snapshot-backed, unconstrained callable must not fork a type
            // arena merely to discover its empty lexical evidence layout.
            let source: Arc<str> = Arc::from("class UnconstrainedProbe { ping() -> Int = 7 }");
            let module = telos_modules::ModuleId::universe_root();
            let parsed = telos_ast::parse(&source, 0);
            assert!(parsed.errors.is_empty());
            let analysis = telos_semantic::workspace::analyze_single_module(module, source, Arc::new(parsed.program)).unwrap();
            let snapshot = analysis.snapshot;
            let (callable, _) = snapshot
                .callable_signatures
                .iter()
                .find(|(id, _)| {
                    matches!(&id.owner, telos_semantic::identity::CallableOwnerId::Declaration(decl) if decl.name.as_ref() == "UnconstrainedProbe")
                        && id.selector.encode() == "ping()"
                })
                .expect("unconstrained callable signature");
            let stable = telos_semantic::metadata::stable_identity::to_stable_callable(callable);
            let mut fixture_bundle = (*bundle).clone();
            fixture_bundle.callables[0].callable = stable;
            let mut vm = crate::vm::VM::new_kernel();
            let pool = vm
                .typing_registry
                .register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), Arc::new(fixture_bundle)).with_semantic_snapshot(Some(snapshot)));
            let selector = vm.get_or_intern("ping()");
            let method = vm
                .heap
                .alloc(crate::heap::Object::Method(Box::new(crate::method::MethodObject::new_single_positional(
                    selector,
                    crate::method::SignatureKind::Method(0),
                    crate::method::MethodKind::RouteHead,
                ))));
            vm.typing_registry.method_semantics.insert(
                method,
                crate::typing::side_table::RuntimeCallableRef {
                    pool,
                    record: callable_meta.record,
                },
            );
            let recorder = PerfRecorder::new(PerfRunMetadata::new("unconstrained-conformance-no-adapter", ObservabilityLevel::Summary));
            let installed = recorder.context().install_current_thread();
            for _ in 0..100 {
                let evidence = crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
                    &mut vm,
                    method,
                    None,
                    RuntimeTypeEnvironmentId::EMPTY,
                    crate::typing::conformance_environment::RuntimeConformanceEnvironmentId::EMPTY,
                    "unconstrained conformance regression",
                )
                .unwrap();
                assert_eq!(evidence, crate::typing::conformance_environment::RuntimeConformanceEnvironmentId::EMPTY);
            }
            assert!(
                crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
                    &mut vm,
                    method,
                    None,
                    RuntimeTypeEnvironmentId(u32::MAX),
                    crate::typing::conformance_environment::RuntimeConformanceEnvironmentId::EMPTY,
                    "invalid environment regression",
                )
                .is_err()
            );
            drop(installed);
            let report = recorder.report();
            assert_eq!(report.counters.get(&PerfCounter::RuntimeTypeAdapterConstructions).copied().unwrap_or(0), 0);
            assert_eq!(report.counters.get(&PerfCounter::RuntimeHierarchyBuilds).copied().unwrap_or(0), 0);
            println!("unconstrained conformance: 100 requests, 0 adapters, 0 hierarchy builds; invalid environment rejected");
        }
    }
}
