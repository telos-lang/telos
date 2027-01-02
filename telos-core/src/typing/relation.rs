//! Runtime adapters for the canonical semantic subtype relation.
//!
//! Metadata pools and VM overlays supply representations. The semantic engine
//! owns the relation, variance, and structural product/callable rules. A query
//! uses a fresh local arena so runtime handles never become published static IDs.

use crate::heap::{ClassId, Heap, Object};
use crate::interner::Interner;
use crate::method::{MemberVisibility, MethodObject, MethodRoute, RuntimeAccessOrigin};
use crate::modules::ModuleRegistry;
use crate::typing::handle::MetadataPoolId;
use crate::typing::inspect;
use crate::typing::membership::{
    SurfaceArmSpec, SurfaceRecordSpec, SurfaceRecordTailSpec, SurfaceRestMode, SurfaceRowSpec, SurfaceStaticArgument, SurfaceStaticValueSpec,
    SurfaceTupleRemainderSpec, SurfaceTypeTerm,
};
use crate::typing::overlay::{
    RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeRecordRow, RuntimeStaticArgument, RuntimeTupleElement, RuntimeTypeOverlaySink,
};
use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef, RuntimeTypingRegistry, TypingContextData};
use crate::universe::core_classes::CoreClasses;
use crate::vm::dispatch_world::DispatchWorld;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use telos_common::selector::Selector;
use telos_modules::identity::ModuleId;
use telos_semantic::declarations::GenericSupertypeTemplate;
use telos_semantic::identity::{
    AssociatedStaticDomainDeclarationId, CallableId, CallableOwnerId, DataComponentId, DataConstructorId, DeclarationId, DispatchSide, ImplId, ImplLocalId,
    VariantFieldId, VariantId,
};
use telos_semantic::metadata::stable_identity::{from_field_key_ref, from_stable_module};
use telos_semantic::static_value::{StaticFloat, StaticValueId, StaticValueRef, StaticValueStore};
use telos_semantic::types::id::{RecordRowId, StaticDomainId};
use telos_semantic::types::kind::{BinderMode, KindData, PackLane, ParameterClassifier};
use telos_semantic::types::parameter::{GenericParameterMode, TypeParameterData, TypeParameterOwner};
use telos_semantic::types::relation::{MapTypeHierarchy, TypeHierarchy, check_subtype_bounded};
use telos_semantic::types::row::{
    AnonymousRecordRemainder, RecordRowField, RecordRowTail, SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail,
};
use telos_semantic::types::store::{
    AnonymousTupleRemainder, CallableParameterType, CallableType, LabeledTypePackElement, StaticArgument, StaticDomainData, StructuralMemberPresence,
    TupleTypeElement, TypeData,
};
use telos_semantic::types::substitution::TypeSubstitution;
use telos_semantic::types::{KindId, TypeId, TypeParameterId, TypeStore, Variance};
use telos_type_meta::declaration::{CallableSemanticRecord, PublishedTypeSlot, RestModeRef, StaticDomainDeclarationRecord};
use telos_type_meta::generic::{GenericParameterModeRef, StableTypeParameterOwnerRef, StableTypeParameterRef, TypeParameterRecord, VarianceRef};
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableImplRef, StableModuleRef, StableStaticDomainDeclarationRef, StableVariantRef,
};
use telos_type_meta::kind::{BinderModeRef, KindNode, KindNodeId, PackLaneRef, StaticDomainRef};
use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeId};
use telos_type_meta::type_node::{
    AnonymousRecordRemainderRef, AnonymousTupleRemainderRef, GeneralRecordTailRef, GeneralRecordTypeRef, RecordRowRef, StaticArgumentRef, StaticDataRef,
    StructuralMemberPresenceRef, TypeMemberSelectorRef, TypeNode,
};

const MAX_RUNTIME_TYPES_CACHE: usize = 65536;

pub(crate) fn build_hierarchy(adapter: &mut RuntimeTypes<'_>, heap: &Heap) -> (MapTypeHierarchy, HashMap<DeclarationId, ClassId>) {
    crate::perf_counter!(telos_observability::PerfCounter::RuntimeHierarchyBuilds, 1);
    let mut hierarchy = MapTypeHierarchy::default();
    let mut decl_to_class = HashMap::new();

    for loaded in adapter.registry.pools() {
        for declaration in loaded.bundle.declarations.iter() {
            let Some(sub_decl) = adapter.declaration(&declaration.declaration) else {
                continue;
            };
            if let Some(class) = adapter.registry.resolve_nominal(&declaration.declaration) {
                decl_to_class.entry(sub_decl.clone()).or_insert(class);
                if let Some(superclass) = heap.class(class).superclass
                    && let Some(parent) = adapter.registry.declaration_for_nominal(superclass)
                    && let Some(sup_decl) = adapter.declaration(parent)
                    && hierarchy.superclass(&sub_decl).is_none()
                {
                    hierarchy.insert(sub_decl.clone(), sup_decl);
                }
            }
            if let Some(template_node) = declaration.superclass_template
                && hierarchy.supertype_template(&sub_decl).is_none()
                && let Some(supertype) = adapter.ty(RuntimeTypeRef::Base {
                    pool: loaded.id,
                    node: template_node,
                })
            {
                if hierarchy.superclass(&sub_decl).is_none()
                    && let Some(parent_decl) = adapter.store.nominal_origin_declaration(supertype).cloned()
                    && parent_decl != sub_decl
                {
                    hierarchy.insert(sub_decl.clone(), parent_decl);
                }
                hierarchy.insert_template(GenericSupertypeTemplate::from_type(&adapter.store, sub_decl, supertype));
            }
        }
    }

    (hierarchy, decl_to_class)
}

/// Immutable metadata hierarchy and the exact type arena that owns its templates.
/// Query-local values and proof scratch never enter this baseline.
#[derive(Clone, Debug)]
pub(crate) struct RuntimeMetadataHierarchy {
    pub(crate) hierarchy: MapTypeHierarchy,
    pub(crate) store: TypeStore,
    pub(crate) declarations: HashSet<DeclarationId>,
    memo: HashMap<RuntimeTypeRef, TypeId>,
    reverse_memo: HashMap<TypeId, RuntimeTypeRef>,
    kind_memo: HashMap<(MetadataPoolId, KindNodeId), KindId>,
    parameter_memo: HashMap<StableTypeParameterRef, TypeParameterId>,
}

impl RuntimeMetadataHierarchy {
    pub(crate) fn get<'a>(context: &TypingContextData, registry: &'a RuntimeTypingRegistry) -> &'a Self {
        registry.metadata_hierarchy.get_or_init(|| {
            crate::perf_counter!(telos_observability::PerfCounter::RuntimeHierarchyBuilds, 1);
            let mut adapter = RuntimeTypes::new_with_recipes_and_snapshot_mode(context, registry, None, None, false);
            let mut hierarchy = MapTypeHierarchy::default();
            let mut declarations = HashSet::new();
            for loaded in registry.pools() {
                for declaration in loaded.bundle.declarations.iter() {
                    let Some(sub) = adapter.declaration(&declaration.declaration) else { continue };
                    declarations.insert(sub.clone());
                    let _ = adapter.intern_declaration_parameters(&declaration.declaration, None);
                    if let Some(node) = declaration.superclass_template
                        && hierarchy.supertype_template(&sub).is_none()
                        && let Some(supertype) = adapter.ty(RuntimeTypeRef::Base { pool: loaded.id, node })
                    {
                        if hierarchy.superclass(&sub).is_none()
                            && let Some(parent) = adapter.store.nominal_origin_declaration(supertype).cloned()
                            && parent != sub
                        {
                            hierarchy.insert(sub.clone(), parent);
                        }
                        hierarchy.insert_template(GenericSupertypeTemplate::from_type(&adapter.store, sub, supertype));
                    }
                }
            }
            Self {
                hierarchy,
                store: adapter.store,
                declarations,
                memo: adapter.memo,
                reverse_memo: adapter.reverse_memo,
                kind_memo: adapter.kind_memo,
                parameter_memo: adapter.parameter_memo,
            }
        })
    }
}

/// Consult live class edges without copying or scanning the registry per query.
pub(crate) struct RuntimeHierarchyView<'a> {
    pub(crate) metadata: &'a dyn TypeHierarchy,
    pub(crate) declarations: &'a HashSet<DeclarationId>,
    pub(crate) registry: &'a RuntimeTypingRegistry,
    pub(crate) heap: &'a Heap,
    pub(crate) queried_edges: std::cell::RefCell<Vec<(ClassId, Option<ClassId>)>>,
}

impl RuntimeHierarchyView<'_> {
    fn live_parent(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        if !self.declarations.contains(declaration) {
            return None;
        }
        let class = self.registry.class_for_semantic_declaration(declaration)?;
        let parent = self.heap.class(class).superclass;
        self.queried_edges.borrow_mut().push((class, parent));
        self.registry.semantic_declaration_for_class(parent?)
    }
}

impl TypeHierarchy for RuntimeHierarchyView<'_> {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        self.live_parent(declaration).or_else(|| self.metadata.superclass(declaration))
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        let mut current = sub;
        let mut visited = HashSet::new();
        loop {
            if current == sup {
                return true;
            }
            if !visited.insert(current) {
                return false;
            }
            let Some(parent) = self.superclass(current) else { return false };
            current = parent;
        }
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        // Existing metadata authority retains its template even if a live edge
        // disagrees. Supertype projection prefers this template to superclass().
        self.metadata.supertype_template(declaration)
    }

    fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<telos_semantic::types::relation::ClassInheritancePolicy> {
        self.metadata.inheritance_policy(declaration)
    }

    fn trait_authority(&self) -> Option<telos_semantic::types::relation::TraitAuthority<'_>> {
        self.metadata.trait_authority()
    }
}

/// Projects a canonical `RelationOutcome` into a sound runtime boolean decision.
/// Only definitive mismatches yield `Some(false)`; non-definitive failures
/// (`CycleDetected`, `DepthExceeded`, `Custom`), `Blocked`, `DynamicBoundary`,
/// and operational limits yield `None` (`Unavailable`).
fn relation_outcome_to_decision(outcome: telos_semantic::types::outcome::RelationOutcome) -> Option<bool> {
    match outcome {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(
            telos_semantic::types::outcome::RelationFailure::TypeMismatch { .. }
            | telos_semantic::types::outcome::RelationFailure::IncompatibleNominal { .. }
            | telos_semantic::types::outcome::RelationFailure::UnionMemberMismatch { .. },
        ) => Some(false),
        _ => None,
    }
}

/// Decides the shared subtype judgment for runtime-representable ground forms.
/// `None` retains an unsupported representation or incomplete proof explicitly.
pub(crate) fn subtype(context: &TypingContextData, registry: &RuntimeTypingRegistry, heap: &Heap, left: RuntimeTypeRef, right: RuntimeTypeRef) -> Option<bool> {
    decide_runtime_subtype(RuntimeTypes::new(context, registry), heap, left, right)
}

/// Scoped alternative for repeated mapped-result refinement. Only the eager
/// metadata parameter prefix is reused. The same live hierarchy builder and
/// bounded relation decision still execute in a fresh query-local arena.
pub(crate) fn subtype_with_parameter_prefix(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
) -> Option<bool> {
    // There is no parameter work to amortize in an empty registry.
    if registry.parameter_order().is_empty() {
        return subtype(context, registry, heap, left, right);
    }
    let prefix = registry
        .relation_parameter_prefix
        .get_or_init(|| RuntimeRelationParameterPrefix::capture(RuntimeTypes::new(context, registry)).map(std::sync::Arc::new));
    // The prefix is produced before query inputs or heap observations enter
    // the adapter. If that invariant ever changes, retain no invalid prefix
    // and run the eager path.
    let adapter = match prefix {
        Some(prefix) => prefix.fork(context, registry),
        None => RuntimeTypes::new(context, registry),
    };
    decide_runtime_subtype(adapter, heap, left, right)
}

/// Reuse ordered metadata contributions without caching any live parent
/// edge or proof result. Only mapped-capture refinement uses this path.
pub(crate) fn subtype_with_hierarchy_prefix(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
) -> Option<bool> {
    if registry.pools().is_empty() {
        return subtype_with_parameter_prefix(context, registry, heap, left, right);
    }
    let prefix = registry
        .relation_hierarchy_prefix
        .get_or_init(|| RuntimeRelationHierarchyPrefix::build(RuntimeTypes::new(context, registry)).map(std::sync::Arc::new));
    let Some(prefix) = prefix else {
        return subtype_with_parameter_prefix(context, registry, heap, left, right);
    };
    let mut adapter = prefix.arena.fork(context, registry);
    let hierarchy = OrderedRelationHierarchy { prefix, registry, heap };
    decide_subtype_in_hierarchy(&mut adapter, &hierarchy, left, right)
}

fn decide_runtime_subtype(mut adapter: RuntimeTypes<'_>, heap: &Heap, left: RuntimeTypeRef, right: RuntimeTypeRef) -> Option<bool> {
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);
    decide_subtype_in_hierarchy(&mut adapter, &hierarchy, left, right)
}

fn decide_subtype_in_hierarchy(adapter: &mut RuntimeTypes<'_>, hierarchy: &dyn TypeHierarchy, left: RuntimeTypeRef, right: RuntimeTypeRef) -> Option<bool> {
    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    relation_outcome_to_decision(check_subtype_bounded(&mut adapter.store, hierarchy, left, right, &mut budget, &cancellation))
}

/// Computes the bounded semantic union of two reified proper types and
/// returns runtime handles for the surviving canonical members.
///
/// The semantic join is decided in the shared TypeForm kernel, so runtime
/// construction uses the same flattened subtype antichain as static evaluation
/// and TypeForm hashing.
pub(crate) fn proper_type_union(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
) -> Option<Box<[RuntimeTypeRef]>> {
    use telos_semantic::types::type_form_identity::{TypeFormIdentityOutcome, union_bounded};

    let mut adapter = RuntimeTypes::new(context, registry);
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);
    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    let TypeFormIdentityOutcome::Decided(result) = union_bounded(&mut adapter.store, &hierarchy, left, right, &mut budget, &cancellation) else {
        return None;
    };

    match adapter.store.get(result) {
        TypeData::Union(members) => members.iter().map(|member| adapter.reverse_memo.get(member).copied()).collect(),
        _ => Some(Box::new([*adapter.reverse_memo.get(&result)?])),
    }
}

/// Computes the bounded semantic intersection of two reified proper types and
/// returns runtime handles for the surviving canonical members.
///
/// The semantic meet is decided in the shared TypeForm kernel, so runtime
/// construction obeys the same hierarchy absorption and conservative unknown
/// handling as static evaluation.
pub(crate) fn proper_type_intersection(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
) -> Option<Box<[RuntimeTypeRef]>> {
    use telos_semantic::types::type_form_identity::{TypeFormIdentityOutcome, intersection_bounded};

    let mut adapter = RuntimeTypes::new(context, registry);
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);
    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    let TypeFormIdentityOutcome::Decided(result) = intersection_bounded(&mut adapter.store, &hierarchy, left, right, &mut budget, &cancellation) else {
        return None;
    };

    match adapter.store.get(result) {
        TypeData::Intersection(members) => members.iter().map(|member| adapter.reverse_memo.get(member).copied()).collect(),
        _ => Some(Box::new([*adapter.reverse_memo.get(&result)?])),
    }
}

/// Compare two proper type denotations with one adapter, hierarchy and
/// bounded query budget. Equivalence is mutual subtyping, not handle equality.
pub(crate) fn proper_type_relation(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
    operation: crate::bytecode::RuntimeTypeOperation,
) -> Option<bool> {
    let mut adapter = RuntimeTypes::new(context, registry);
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);
    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    if !adapter.store.is_proper_type(left) || !adapter.store.is_proper_type(right) {
        return None;
    }
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    let mut subtype = |sub, sup| relation_outcome_to_decision(check_subtype_bounded(&mut adapter.store, &hierarchy, sub, sup, &mut budget, &cancellation));
    let forward = subtype(left, right)?;
    match operation {
        crate::bytecode::RuntimeTypeOperation::Subtype => Some(forward),
        crate::bytecode::RuntimeTypeOperation::Equivalent if forward => subtype(right, left),
        crate::bytecode::RuntimeTypeOperation::Equivalent => Some(false),
        crate::bytecode::RuntimeTypeOperation::Equal | crate::bytecode::RuntimeTypeOperation::Hash => None,
    }
}

/// Kind-aware semantic equality for first-class runtime TypeForm values.
///
/// Runtime handles are first projected into the same canonical semantic arena
/// used by proper-type relations; this keeps higher-kinded structural identity,
/// proper-type mutual subtyping, and union absorption identical to static
/// evaluation.
pub(crate) fn type_form_equal(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
) -> Option<bool> {
    use telos_semantic::types::type_form_identity::TypeFormIdentityOutcome;

    let mut adapter = RuntimeTypes::new(context, registry);
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);
    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    match telos_semantic::types::type_form_identity::equal_bounded(&mut adapter.store, &hierarchy, left, right, &mut budget, &cancellation) {
        TypeFormIdentityOutcome::Decided(value) => Some(value),
        _ => None,
    }
}

/// Stable semantic hash for a first-class runtime TypeForm value.
///
/// The returned bits are the same canonical digest used by static evaluation;
/// callers apply the ordinary Telos 53-bit hash-code projection.
pub(crate) fn type_form_hash(context: &TypingContextData, registry: &RuntimeTypingRegistry, heap: &Heap, value: RuntimeTypeRef) -> Option<u64> {
    use telos_semantic::types::type_form_identity::TypeFormIdentityOutcome;

    let mut adapter = RuntimeTypes::new(context, registry);
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);
    let value = adapter.ty(value)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    match telos_semantic::types::type_form_identity::hash_bounded(&mut adapter.store, &hierarchy, value, &mut budget, &cancellation) {
        TypeFormIdentityOutcome::Decided(hash) => Some(hash),
        _ => None,
    }
}

/// Checks whether `actual`'s canonical kind matches `target_pool:target_kind`.
pub(crate) fn runtime_type_kind_matches_base_kind(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    actual: RuntimeTypeRef,
    target_pool: MetadataPoolId,
    target_kind: KindNodeId,
) -> Option<bool> {
    let mut adapter = RuntimeTypes::new(context, registry);
    let expected = adapter.kind(target_pool, target_kind)?;
    let actual_ty = adapter.ty(actual)?;
    let actual_kind = adapter.store.kind_of(actual_ty);
    Some(actual_kind == expected)
}

/// Compares two runtime types for canonical `TypeId` identity in `TypeStore`.
pub(crate) fn canonical_type_eq(context: &TypingContextData, registry: &RuntimeTypingRegistry, left: RuntimeTypeRef, right: RuntimeTypeRef) -> Option<bool> {
    let mut adapter = RuntimeTypes::new(context, registry);
    let left_id = adapter.ty(left)?;
    let right_id = adapter.ty(right)?;
    Some(left_id == right_id)
}

fn build_decl_to_class(registry: &RuntimeTypingRegistry) -> HashMap<DeclarationId, ClassId> {
    let mut decl_to_class = HashMap::new();
    for loaded in registry.pools() {
        for declaration in loaded.bundle.declarations.iter() {
            let Some(sub_decl) = RuntimeTypes::declaration_identity(registry, &declaration.declaration) else {
                continue;
            };
            if let Some(class) = registry.resolve_nominal(&declaration.declaration) {
                decl_to_class.entry(sub_decl).or_insert(class);
            }
        }
    }
    decl_to_class
}

/// Viewer-aware runtime hierarchy projecting nominal and metaclass behavioral
/// surfaces into `TypeStore` on demand for `check_subtype_bounded`.
pub(crate) struct RuntimeBehavioralHierarchy<'a> {
    pub(crate) map: &'a MapTypeHierarchy,
    // Specialization already has a semantic hierarchy. Only a structural
    // lookup needs the VM class index. Keep it local to this query.
    pub(crate) decl_to_class: OnceCell<HashMap<DeclarationId, ClassId>>,
    pub(crate) context: &'a TypingContextData,
    pub(crate) registry: &'a RuntimeTypingRegistry,
    pub(crate) heap: &'a Heap,
    pub(crate) dispatch_world: &'a DispatchWorld,
    pub(crate) interner: &'a Interner,
    pub(crate) any_class: ClassId,
    pub(crate) object_class: ClassId,
    pub(crate) viewer_origin: RuntimeAccessOrigin,
    pub(crate) parameter_records: &'a HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>,
    pub(crate) static_domains: &'a HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>,
}

impl<'a> RuntimeBehavioralHierarchy<'a> {
    fn method_visible(method: &MethodObject, viewer: &RuntimeAccessOrigin) -> bool {
        match method.visibility {
            MemberVisibility::Public => true,
            MemberVisibility::Module => viewer.module.is_some() && method.origin.module == viewer.module,
            MemberVisibility::Package => viewer.package.is_some() && method.origin.package == viewer.package,
            MemberVisibility::Internal => viewer.project.is_some() && method.origin.project == viewer.project,
            MemberVisibility::Private | MemberVisibility::Protected => false,
        }
    }

    fn lookup_callable_record(&self, owner_class: ClassId, is_class_side: bool, selector: &str) -> Option<(MetadataPoolId, &CallableSemanticRecord)> {
        let mut current = Some(owner_class);
        while let Some(class_id) = current {
            if let Some((pool, decl)) = inspect::declaration_record_for_class(self.registry, class_id) {
                let callables = if is_class_side { &decl.class_callables } else { &decl.instance_callables };
                if let Some(loaded) = self.registry.get_pool(pool) {
                    for rec in loaded.bundle.callables.iter() {
                        if rec.callable.selector.as_ref() == selector && callables.contains(&rec.callable) {
                            return Some((pool, rec));
                        }
                    }
                }
            }
            current = self.heap.class(class_id).superclass;
        }
        None
    }

    fn class_substitution(&self, adapter: &mut RuntimeTypes<'_>, class_id: ClassId, current_ty: Option<TypeId>) -> TypeSubstitution {
        class_substitution_for_registry(self.registry, adapter, class_id, current_ty)
    }

    fn rest_mode_from_meta(rest: RestModeRef) -> telos_ast::ast::RestMode {
        match rest {
            RestModeRef::Positional | RestModeRef::Anonymous => telos_ast::ast::RestMode::Positional,
            RestModeRef::Labeled | RestModeRef::Named => telos_ast::ast::RestMode::Labeled,
            RestModeRef::Complete => telos_ast::ast::RestMode::Complete,
            RestModeRef::None => telos_ast::ast::RestMode::None,
        }
    }

    fn lower_callable_record_arm(
        &self,
        adapter: &mut RuntimeTypes<'_>,
        pool: MetadataPoolId,
        rec: &CallableSemanticRecord,
        specialize: impl Fn(&mut TypeStore, TypeId) -> TypeId,
        result_override: Option<RuntimeTypeRef>,
    ) -> Option<SurfaceRouteArm> {
        if rec.generic_signature.is_some() {
            return None;
        }
        let mut parameters = Vec::with_capacity(rec.parameters.len());
        for param in rec.parameters.iter() {
            use telos_type_meta::declaration::{CallableParameterRoleRef as Role, RestContractRef, RestValueKindRef as R};
            let (rest, rest_value, node) = match &param.role {
                Some(Role::Rest { mode, contract }) => {
                    if !matches!(mode, RestModeRef::Positional | RestModeRef::Labeled | RestModeRef::Complete) || param.rest != *mode {
                        return None;
                    }
                    let rest = Self::rest_mode_from_meta(*mode);
                    let (role, node) = match contract {
                        RestContractRef::Unconstrained => (R::Unconstrained, None),
                        RestContractRef::Element(PublishedTypeSlot::Known { form, .. }) => (R::Element, Some(*form)),
                        RestContractRef::Lane(form) => (R::Lane, Some(*form)),
                        _ => return None,
                    };
                    (rest, Some(role), node)
                }
                _ => {
                    if param.rest != RestModeRef::None {
                        return None;
                    }
                    let PublishedTypeSlot::Known { form, .. } = &param.ty else { return None };
                    (telos_ast::ast::RestMode::None, None, Some(*form))
                }
            };
            let param_ty = match node {
                Some(node) => {
                    let ty = adapter.ty(RuntimeTypeRef::Base { pool, node })?;
                    specialize(&mut adapter.store, ty)
                }
                None => adapter.store.any(),
            };
            let param_ty = if rest_value == Some(R::Lane) && !adapter.store.is_proper_type(param_ty) {
                let store = &mut adapter.store;
                use telos_ast::ast::RestMode as M;
                let pos = if matches!(rest, M::Positional | M::Complete) {
                    store.project_positionals(param_ty).ok()?
                } else {
                    store.type_pack(Box::new([])).ok()?
                };
                let lab = if matches!(rest, M::Labeled | M::Complete) {
                    store.project_labeled(param_ty).ok()?
                } else {
                    store.labeled_type_pack(Box::new([])).ok()?
                };
                store.pack_from_packs(pos, lab).ok()?
            } else {
                param_ty
            };
            if !adapter.store.is_proper_type(param_ty) || rest_value == Some(R::Lane) && !adapter.store.is_structural_rest_lane_operand(param_ty) {
                return None;
            }
            parameters.push(CallableParameterType {
                label: param.external_label.clone(),
                ty: param_ty,
                rest,
                rest_value,
            });
        }
        let return_type = if let Some(override_ret) = result_override {
            adapter.ty(override_ret)?
        } else {
            let ret_slot = rec.declared_return_type.as_ref().unwrap_or(&rec.return_type);
            let PublishedTypeSlot::Known { form, .. } = ret_slot else {
                return None;
            };
            adapter.ty(RuntimeTypeRef::Base { pool, node: *form })?
        };
        let return_type = specialize(&mut adapter.store, return_type);
        let signature = adapter.store.callable(CallableType {
            parameters: parameters.into_boxed_slice(),
            return_type,
        });
        Some(SurfaceRouteArm {
            signature,
            is_final: rec.is_final == Some(true),
            routable: rec.is_intrinsic != Some(true),
        })
    }

    /// Computes the canonical behavioral surface of `start_class` (either
    /// instance-side or class-side) directly inside `store`.
    pub(crate) fn behavioral_surface_for_class(
        &self,
        store: &mut TypeStore,
        start_class: ClassId,
        is_class_side: bool,
        start_subject: Option<TypeId>,
    ) -> Option<TypeId> {
        let self_ty = start_subject.or_else(|| {
            if is_class_side {
                None
            } else {
                self.registry.declaration_for_nominal(start_class).and_then(|decl| {
                    let [name] = decl.path.as_ref() else { return None };
                    let module = self
                        .registry
                        .runtime_module_identity(&decl.module)
                        .cloned()
                        .or_else(|| from_stable_module(&decl.module).ok())?;
                    Some(store.nominal(DeclarationId::new(module, name.clone())))
                })
            }
        });
        let mut adapter = RuntimeTypes::new_borrowed(self.context, self.registry, self.parameter_records, self.static_domains, self_ty);
        std::mem::swap(&mut adapter.store, store);
        let result = (|| {
            let mut entries = Vec::new();
            let mut rest_entries = Vec::new();
            let mut seen_selectors = BTreeSet::new();
            let mut seen_rest_bases = HashSet::new();
            let mut unavailable_exact = Vec::new();
            let mut incomplete = false;
            let mut visited_classes = HashSet::new();
            let any_meta = self.heap.class(self.any_class).class;
            let object_meta = self.heap.class(self.object_class).class;
            let first_walk_class = if is_class_side { self.heap.class(start_class).class } else { start_class };
            let mut current_walk = Some(first_walk_class);
            let mut current_instance = Some(start_class);
            let mut current_ty = self_ty;

            let mut owner_views = HashMap::new();
            let mut walk = Vec::new();
            while let Some(walk_cls) = current_walk {
                if walk_cls == self.any_class || walk_cls == self.object_class || walk_cls == any_meta || walk_cls == object_meta {
                    break;
                }
                if !visited_classes.insert(walk_cls) {
                    incomplete = true;
                    break;
                }
                let semantic_cls = current_instance.unwrap_or(walk_cls);
                let decl_record = inspect::declaration_record_for_class(self.registry, semantic_cls);
                // Materialize each owner from the already projected receiver,
                // not from the starting class's parameter coordinates. Load
                // all of this owner's binders before authenticating saturation.
                let mut owner_parameters_ready = true;
                if let Some((pool, decl)) = decl_record.as_ref()
                    && let Some(sig_id) = decl.generic_signature
                {
                    let params = self
                        .registry
                        .get_pool(*pool)
                        .and_then(|loaded| loaded.bundle.generic_signatures.get(sig_id.0 as usize))
                        .map(|sig| sig.parameters.clone());
                    owner_parameters_ready = params.is_some_and(|params| params.iter().all(|param| adapter.intern_parameter(param).is_some()));
                }
                let owner_env = if !is_class_side && owner_parameters_ready {
                    current_ty.zip(self_ty).and_then(|(form, receiver)| {
                        let declaration = self.registry.declaration_for_nominal(semantic_cls).and_then(|decl| adapter.declaration(decl))?;
                        telos_semantic::types::specialization::projected_owner_environment(&mut adapter.store, form, &declaration, receiver)
                    })
                } else {
                    None
                };
                let generic_owner = decl_record.as_ref().is_some_and(|(pool, decl)| {
                    decl.generic_signature
                        .and_then(|sig| self.registry.get_pool(*pool)?.bundle.generic_signatures.get(sig.0 as usize))
                        .is_some_and(|sig| !sig.parameters.is_empty())
                });
                let unprojectable_owner = !owner_parameters_ready
                    || (!is_class_side && owner_env.is_none() && (generic_owner || self_ty.is_some()))
                    || (is_class_side && generic_owner && current_ty.is_none());
                let subst = if is_class_side {
                    self.class_substitution(&mut adapter, semantic_cls, current_ty)
                } else {
                    TypeSubstitution::new()
                };
                owner_views.insert(semantic_cls, (owner_env, subst, unprojectable_owner));
                walk.push((walk_cls, semantic_cls));
                let next_walk = self.heap.class(walk_cls).superclass;
                let next_instance = current_instance.and_then(|c| self.heap.class(c).superclass);
                let next_ty = if !is_class_side {
                    current_ty.and_then(|form| telos_semantic::types::specialization::project_direct_supertype(&mut adapter.store, self, form))
                } else {
                    None
                };
                current_walk = next_walk;
                current_instance = next_instance;
                current_ty = next_ty;
            }

            for (walk_cls, semantic_cls) in walk {
                let Some((_, _, unprojectable_owner)) = owner_views.get(&semantic_cls) else {
                    incomplete = true;
                    continue;
                };
                let lower_binding = |adapter: &mut RuntimeTypes<'_>,
                                     binding: &crate::method::FrozenMethodBinding,
                                     fallback_selector: Option<&str>,
                                     proxy_source: Option<RuntimeTypeRef>|
                 -> Option<Vec<SurfaceRouteArm>> {
                    let frozen = binding.route_arms();
                    let arm_ids = match frozen {
                        Some(arms) => arms.iter().copied().collect::<Option<Vec<_>>>()?,
                        None => vec![binding.head()],
                    };
                    if arm_ids.is_empty() {
                        return None;
                    }
                    let mut projected = Vec::with_capacity(arm_ids.len());
                    for (rank, arm_id) in arm_ids.into_iter().enumerate() {
                        let arm_method = self.heap.method(arm_id);
                        if !Self::method_visible(arm_method, &self.viewer_origin)
                            || arm_method.signature.rest != self.heap.method(binding.head()).signature.rest
                        {
                            return None;
                        }
                        if let Some(frozen) = frozen {
                            let Some(MethodRoute::Arm(runtime)) = arm_method.route.as_deref() else {
                                return None;
                            };
                            if usize::from(runtime.rank) != rank || usize::from(runtime.arm_count) != frozen.len() || !runtime.is_complete() {
                                return None;
                            }
                        }
                        let mut leaf = arm_id;
                        let mut aliases = HashSet::new();
                        while matches!(self.heap.method(leaf).kind, crate::method::MethodKind::InheritedAlias) {
                            if !aliases.insert(leaf) {
                                return None;
                            }
                            leaf = self.heap.method(leaf).inherited_alias.as_ref()?.delegate?;
                        }
                        let (pool, rec) = if let Some(call_ref) = self.registry.method_semantics.get(leaf) {
                            let loaded = self.registry.get_pool(call_ref.pool)?;
                            (call_ref.pool, loaded.bundle.callables.get(call_ref.record.0 as usize)?)
                        } else if frozen.is_none() {
                            let holder = self.heap.method(leaf).holder.unwrap_or(semantic_cls);
                            self.lookup_callable_record(holder, is_class_side, fallback_selector?)?
                        } else {
                            return None;
                        };
                        let owner = rec
                            .callable
                            .owner
                            .enclosing_declaration()
                            .and_then(|owner| self.registry.resolve_nominal(owner));
                        // Rest has no selector-only metadata fallback.
                        let owner_class = match (owner, fallback_selector) {
                            (Some(owner), _) => owner,
                            (None, Some(_)) => semantic_cls,
                            _ => return None,
                        };
                        let (proxy_env_storage, proxy_subst_storage);
                        let (environment, substitution): (&Option<_>, &TypeSubstitution) =
                            if let Some((environment, substitution, unavailable)) = owner_views.get(&owner_class) {
                                if *unavailable {
                                    return None;
                                }
                                (environment, substitution)
                            } else {
                                let mut source_surface = proxy_source?;
                                // A nominal ProxyStub lives on generated Proxy<Target>, whose
                                // inheritance chain is Proxy<Target> -> Object -> Any rather than Target.
                                // Unwrap any `SurfaceOf` wrapper so `adapter.ty` yields the nominal/applied target.
                                while let RuntimeTypeRef::Overlay(id) = source_surface
                                    && let Some(RuntimeOverlayTypeNode::SurfaceOf(inner)) = self.context.overlay.type_node(id)
                                {
                                    source_surface = *inner;
                                }
                                let source_receiver = adapter.ty(source_surface)?;
                                let decl_record = inspect::declaration_record_for_class(self.registry, owner_class);
                                let mut owner_parameters_ready = true;
                                if let Some((pool, decl)) = decl_record.as_ref()
                                    && let Some(sig_id) = decl.generic_signature
                                {
                                    let params = self
                                        .registry
                                        .get_pool(*pool)
                                        .and_then(|loaded| loaded.bundle.generic_signatures.get(sig_id.0 as usize))
                                        .map(|sig| sig.parameters.clone());
                                    owner_parameters_ready = params.is_some_and(|params| params.iter().all(|param| adapter.intern_parameter(param).is_some()));
                                }
                                if !owner_parameters_ready {
                                    return None;
                                }
                                let generic_owner = decl_record.as_ref().is_some_and(|(pool, decl)| {
                                    decl.generic_signature
                                        .and_then(|sig| self.registry.get_pool(*pool)?.bundle.generic_signatures.get(sig.0 as usize))
                                        .is_some_and(|sig| !sig.parameters.is_empty())
                                });
                                let owner_decl = self.registry.declaration_for_nominal(owner_class).and_then(|decl| adapter.declaration(decl));
                                let mut resolved_env = None;
                                if let Some(owner_decl) = &owner_decl {
                                    let mut cursor = Some(source_receiver);
                                    let mut steps = 0usize;
                                    while let Some(form) = cursor
                                        && steps < 64
                                    {
                                        if let Some(env) = telos_semantic::types::specialization::projected_owner_environment(
                                            &mut adapter.store,
                                            form,
                                            owner_decl,
                                            source_receiver,
                                        ) {
                                            resolved_env = Some(env);
                                            break;
                                        }
                                        cursor = telos_semantic::types::specialization::project_direct_supertype(&mut adapter.store, self, form);
                                        steps += 1;
                                    }
                                }
                                if generic_owner && resolved_env.is_none() {
                                    return None;
                                }
                                proxy_env_storage = resolved_env;
                                proxy_subst_storage = TypeSubstitution::new();
                                (&proxy_env_storage, &proxy_subst_storage)
                            };
                        let specialize = |store: &mut TypeStore, ty| {
                            if let Some(environment) = environment {
                                telos_semantic::types::environment::TypeView::new(ty, environment.clone()).materialize(store)
                            } else {
                                substitution.apply(store, ty)
                            }
                        };
                        let result_override = self
                            .registry
                            .method_semantics
                            .result_override(arm_id)
                            .or_else(|| self.registry.method_semantics.result_override(leaf));
                        projected.push(self.lower_callable_record_arm(adapter, pool, rec, specialize, result_override)?);
                    }
                    Some(projected)
                };
                for (sym, binding) in self.dispatch_world.local_methods(walk_cls) {
                    let selector_str = self.interner.lookup(sym);
                    if crate::modules::semantic_lowering::is_initializer_body_selector(selector_str) {
                        continue;
                    }
                    let head_id = binding.head();
                    let head_method = self.heap.method(head_id);
                    if head_method.signature.rest.is_some() {
                        // A typed rest head can exist in the exact dictionary
                        // without the executable rest-base binding. Preserve
                        // this as unknown, never as a closed absent family.
                        let (base, _, _) = crate::method::decode_selector(selector_str);
                        if !self
                            .interner
                            .find(&base)
                            .and_then(|symbol| self.dispatch_world.local_rest_method(walk_cls, symbol))
                            .is_some_and(|rest| rest.head() == head_id)
                        {
                            if Self::method_visible(head_method, &self.viewer_origin) {
                                incomplete = true;
                            }
                            seen_rest_bases.insert(base);
                        }
                        continue;
                    }
                    let Ok(selector) = Selector::try_decode_exact(selector_str) else {
                        continue;
                    };
                    if !seen_selectors.insert(selector_str.to_owned()) {
                        continue;
                    }
                    if !Self::method_visible(head_method, &self.viewer_origin) {
                        unavailable_exact.push(selector);
                        continue;
                    }
                    // A structural proxy's executable implementation is
                    // not the authority for structural membership. Read all
                    // source-owned exposed arms, including mapped results.
                    if let Some(source_arms) = head_method.proxy_stub.as_ref().and_then(|spec| spec.exposed_arms.as_ref()) {
                        let arms = source_arms
                            .iter()
                            .map(|arm| {
                                Some(telos_semantic::types::row::SurfaceRouteArm {
                                    signature: adapter.ty(arm.signature)?,
                                    is_final: arm.is_final,
                                    routable: arm.routable,
                                })
                            })
                            .collect::<Option<Vec<_>>>()?;
                        entries.push(SurfaceRowEntry {
                            selector,
                            optional: false,
                            arms: arms.into_boxed_slice(),
                        });
                        continue;
                    }
                    let proxy_source = head_method.proxy_stub.as_ref().map(|spec| spec.source_surface);
                    if proxy_source.is_none() && *unprojectable_owner {
                        unavailable_exact.push(selector.clone());
                        entries.push(SurfaceRowEntry {
                            selector,
                            optional: false,
                            arms: Box::new([]),
                        });
                        continue;
                    }
                    let final_arms = match lower_binding(&mut adapter, &binding, Some(selector_str), proxy_source) {
                        Some(arms) => arms.into_boxed_slice(),
                        None => {
                            unavailable_exact.push(selector.clone());
                            Box::new([])
                        }
                    };
                    entries.push(SurfaceRowEntry {
                        selector,
                        optional: false,
                        arms: final_arms,
                    });
                }

                // Rest is indexed by base independently of exact dispatch.
                // A more derived declaration shadows the base even if it is
                // not visible or its semantic contract cannot be reified.
                for (base, binding) in self.dispatch_world.local_rest_methods(walk_cls) {
                    if !seen_rest_bases.insert(self.interner.lookup(base).to_owned()) {
                        continue;
                    }
                    let method_id = binding.head();
                    let method = self.heap.method(method_id);
                    if !Self::method_visible(method, &self.viewer_origin) {
                        continue;
                    }
                    let previously_incomplete = incomplete;
                    incomplete = true;
                    let source_rest = method
                        .proxy_stub
                        .as_ref()
                        .and_then(|spec| Some((spec.rest_domain()?, spec.exposed_arms.as_ref()?)));
                    let proxy_source = method.proxy_stub.as_ref().map(|spec| spec.source_surface);
                    if source_rest.is_none() && *unprojectable_owner && proxy_source.is_none() {
                        continue;
                    }
                    let Some(layout) = &method.signature.rest else { continue };
                    let mut slots = vec![telos_common::selector::SelectorSlot::Positional; usize::from(layout.fixed_positionals())];
                    slots.extend(
                        layout
                            .fixed_labels()
                            .iter()
                            .map(|label| telos_common::selector::SelectorSlot::Label(self.interner.lookup(*label).to_owned())),
                    );
                    let Ok(fixed) = Selector::method(self.interner.lookup(base), slots) else {
                        continue;
                    };
                    let arms = if let Some((_, source_arms)) = source_rest {
                        source_arms
                            .iter()
                            .map(|arm| {
                                Some(SurfaceRouteArm {
                                    signature: adapter.ty(arm.signature)?,
                                    is_final: arm.is_final,
                                    routable: arm.routable,
                                })
                            })
                            .collect::<Option<Vec<_>>>()
                    } else {
                        lower_binding(&mut adapter, &binding, None, proxy_source)
                    };
                    let Some(arms) = arms.filter(|arms| !arms.is_empty()) else { continue };
                    let mut shared_domain = None;
                    let mut valid = true;
                    for arm in &arms {
                        let TypeData::Callable(callable) = adapter.store.get(arm.signature) else {
                            valid = false;
                            break;
                        };
                        let Some(domain) = telos_semantic::types::row::declared_rest_domain(fixed.clone(), &callable.parameters) else {
                            valid = false;
                            break;
                        };
                        if shared_domain.as_ref().is_some_and(|previous| previous != &domain) {
                            valid = false;
                            break;
                        }
                        // Authenticate the physical rest parameter coordinates, not
                        // only the equivalent selector envelope (split != complete).
                        use crate::method::RestMode as R;
                        use telos_ast::ast::RestMode as M;
                        let at = |mode| callable.parameters.iter().position(|p| p.rest == mode).and_then(|i| u16::try_from(i).ok());
                        let coordinates = (at(M::Positional), at(M::Labeled), at(M::Complete));
                        let expected = match layout.mode() {
                            R::Positional { param_index } => (Some(param_index), None, None),
                            R::Labeled { param_index } => (None, Some(param_index), None),
                            R::Split {
                                positional_param_index,
                                labeled_param_index,
                            } => (Some(positional_param_index), Some(labeled_param_index), None),
                            R::Complete { param_index } => (None, None, Some(param_index)),
                        };
                        if coordinates != expected
                            || !matches!(method.signature.kind, crate::method::SignatureKind::Method(n) if usize::from(n) == callable.parameters.iter().filter(|parameter| parameter.rest == M::None).count())
                        {
                            valid = false;
                            break;
                        }
                        shared_domain = Some(domain);
                    }
                    let Some(domain) = shared_domain.filter(|_| valid) else {
                        continue;
                    };
                    if let Some((declared, _)) = source_rest
                        && domain != telos_common::selector::SurfaceRestDomain::Declared(declared.clone())
                    {
                        continue;
                    }
                    incomplete = previously_incomplete;
                    rest_entries.push(SurfaceRestEntry {
                        domain,
                        optional: false,
                        arms: arms.into_boxed_slice(),
                    });
                }
            }

            let rest_count = rest_entries.len();
            rest_entries.retain(|entry| !unavailable_exact.iter().any(|selector| entry.domain.contains(selector)));
            incomplete |= rest_entries.len() != rest_count;
            let is_base = self.heap.class(first_walk_class).is_base;
            let tail = if incomplete || is_base {
                SurfaceRowTail::Open
            } else {
                SurfaceRowTail::Closed
            };
            let row = SurfaceRowData::new(entries, rest_entries, tail).ok()?;
            Some(adapter.store.surface(row))
        })();
        std::mem::swap(&mut adapter.store, store);
        result
    }
}

impl<'a> TypeHierarchy for RuntimeBehavioralHierarchy<'a> {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        self.map.superclass(declaration)
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        self.map.is_subclass(sub, sup)
    }

    fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<telos_semantic::types::relation::ClassInheritancePolicy> {
        self.map.inheritance_policy(declaration)
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        self.map.supertype_template(declaration)
    }

    fn behavioral_surface(&self, store: &mut TypeStore, subject: TypeId) -> Option<TypeId> {
        let receiver = match store.get(subject) {
            TypeData::ExactCase { enum_type, .. } => *enum_type,
            _ => subject,
        };
        let start_decl = match store.get(receiver) {
            TypeData::Nominal { declaration } => declaration.clone(),
            TypeData::Applied { .. } => store.nominal_origin_declaration(receiver)?.clone(),
            _ => return None,
        };
        let classes = self.decl_to_class.get_or_init(|| build_decl_to_class(self.registry));
        let start_class = classes.get(&start_decl).copied()?;
        self.behavioral_surface_for_class(store, start_class, false, Some(receiver))
    }
}

fn class_substitution_for_registry(
    registry: &RuntimeTypingRegistry,
    adapter: &mut RuntimeTypes<'_>,
    class_id: ClassId,
    current_ty: Option<TypeId>,
) -> TypeSubstitution {
    let mut subst = TypeSubstitution::new();
    let Some(ty) = current_ty else {
        return subst;
    };
    if let TypeData::Applied { arguments, .. } = adapter.store.get(ty).clone()
        && let Some((pool, decl)) = inspect::declaration_record_for_class(registry, class_id)
        && let Some(sig_id) = decl.generic_signature
        && let Some(params) = registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.generic_signatures.get(sig_id.0 as usize))
            .map(|sig| sig.parameters.clone())
    {
        for (param_ref, arg) in params.iter().zip(arguments.iter()) {
            if let StaticArgument::Term(arg_ty) = arg
                && let Some(param_id) = adapter.intern_parameter(param_ref)
            {
                subst.bind(param_id, *arg_ty);
            }
        }
    }
    subst
}

pub(crate) fn viewer_access_origin(viewer: Option<&ModuleId>, module_registry: &ModuleRegistry, heap: &Heap) -> RuntimeAccessOrigin {
    viewer
        .and_then(|id| module_registry.get(id).map(|entry| (id, entry.object)))
        .map(|(id, module_obj)| {
            let package = heap.try_get(module_obj).and_then(|obj| match obj {
                Object::Module(module) => module.package.or(Some(module_obj)),
                _ => None,
            });
            RuntimeAccessOrigin {
                module: Some(module_obj),
                package,
                project: Some(id.project),
            }
        })
        .unwrap_or_else(RuntimeAccessOrigin::none)
}

/// Checks whether a value with exact/runtime type `actual` (and `value_class`,
/// `class_side_target`) satisfies a `SurfaceRowSpec` viewed from `viewer`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn value_satisfies_surface_row_spec(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    dispatch_world: &DispatchWorld,
    module_registry: &ModuleRegistry,
    core_classes: &CoreClasses,
    interner: &Interner,
    actual: RuntimeTypeRef,
    value_class: ClassId,
    class_side_target: Option<ClassId>,
    spec: &SurfaceRowSpec,
    resolved_recipes: &HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    viewer: Option<&ModuleId>,
) -> Option<bool> {
    let mut adapter = RuntimeTypes::new_with_recipes(context, registry, Some(resolved_recipes));
    let (map, decl_to_class) = build_hierarchy(&mut adapter, heap);
    let viewer_origin = viewer_access_origin(viewer, module_registry, heap);

    // Lower runtime types into `adapter.store` before borrowing
    // `adapter.parameter_records` / `adapter.static_domains` in `hierarchy`.
    let right_id = adapter.surface_row_spec(spec)?;
    let raw_left_if_nominal = if class_side_target.is_some() {
        None
    } else if let Some(raw_left) = adapter.ty(actual) {
        match adapter.store.get(raw_left) {
            TypeData::Nominal { .. } | TypeData::Applied { .. } | TypeData::ExactCase { .. } => Some(raw_left),
            _ => None,
        }
    } else {
        None
    };

    let hierarchy = RuntimeBehavioralHierarchy {
        map: &map,
        decl_to_class: decl_to_class.into(),
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: adapter.parameter_records,
        static_domains: adapter.static_domains,
    };

    let left_id = if let Some(target_cls) = class_side_target {
        hierarchy.behavioral_surface_for_class(&mut adapter.store, target_cls, true, None)?
    } else if let Some(raw_left) = raw_left_if_nominal {
        raw_left
    } else {
        hierarchy.behavioral_surface_for_class(&mut adapter.store, value_class, false, None)?
    };

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    relation_outcome_to_decision(check_subtype_bounded(
        &mut adapter.store,
        &hierarchy,
        left_id,
        right_id,
        &mut budget,
        &cancellation,
    ))
}

/// Checks whether a value with runtime type `actual` (and `value_class`,
/// `class_side_target`) satisfies a reified `Surface`, `RecursiveSurface`, or
/// `SurfaceOf` runtime type viewed from `viewer`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn value_satisfies_runtime_surface(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    dispatch_world: &DispatchWorld,
    module_registry: &ModuleRegistry,
    core_classes: &CoreClasses,
    interner: &Interner,
    actual: RuntimeTypeRef,
    value_class: ClassId,
    class_side_target: Option<ClassId>,
    target_surface: RuntimeTypeRef,
    viewer: Option<&ModuleId>,
) -> Option<bool> {
    let mut adapter = RuntimeTypes::new(context, registry);
    let (map, decl_to_class) = build_hierarchy(&mut adapter, heap);
    let viewer_origin = viewer_access_origin(viewer, module_registry, heap);

    let surface_of_inner = match target_surface {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id) {
            Some(&RuntimeOverlayTypeNode::SurfaceOf(mut inner)) => {
                loop {
                    match inner {
                        RuntimeTypeRef::Overlay(inner_id) => match context.overlay.type_node(inner_id) {
                            Some(RuntimeOverlayTypeNode::SurfaceOf(next)) => inner = *next,
                            _ => break,
                        },
                        RuntimeTypeRef::Base { pool, node }
                            if matches!(
                                registry.get_pool(pool).and_then(|loaded| loaded.bundle.types.get(node.0 as usize)).map(|e| &e.form),
                                Some(TypeNode::TypeMemberProjection(p))
                                    if p.arguments.is_empty()
                                        && matches!(&p.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if &**name == "Surface")
                            ) =>
                        {
                            if let Some(TypeNode::TypeMemberProjection(p)) = registry
                                .get_pool(pool)
                                .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                                .map(|e| &e.form)
                            {
                                inner = RuntimeTypeRef::Base { pool, node: p.subject };
                            } else {
                                break;
                            }
                        }
                        _ => break,
                    }
                }
                crate::typing::inspect::surface_origin_class(context, registry, inner).map(|cls| (cls, inner))
            }
            _ => None,
        },
        _ => None,
    };
    let direct_right_id = if surface_of_inner.is_some() {
        None
    } else {
        Some(adapter.ty(target_surface)?)
    };
    let raw_left_if_nominal = if class_side_target.is_some() {
        None
    } else if let Some(raw_left) = adapter.ty(actual) {
        match adapter.store.get(raw_left) {
            TypeData::Nominal { .. } | TypeData::Applied { .. } | TypeData::ExactCase { .. } => Some(raw_left),
            _ => None,
        }
    } else {
        None
    };

    let hierarchy = RuntimeBehavioralHierarchy {
        map: &map,
        decl_to_class: decl_to_class.into(),
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: adapter.parameter_records,
        static_domains: adapter.static_domains,
    };

    let right_id = if let Some((cls, inner)) = surface_of_inner {
        let subject_ty = Some(adapter.ty(inner)?);
        hierarchy.behavioral_surface_for_class(&mut adapter.store, cls, false, subject_ty)?
    } else {
        direct_right_id?
    };

    let left_id = if let Some(target_cls) = class_side_target {
        hierarchy.behavioral_surface_for_class(&mut adapter.store, target_cls, true, None)?
    } else if let Some(raw_left) = raw_left_if_nominal {
        raw_left
    } else {
        hierarchy.behavioral_surface_for_class(&mut adapter.store, value_class, false, None)?
    };

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();

    relation_outcome_to_decision(check_subtype_bounded(
        &mut adapter.store,
        &hierarchy,
        left_id,
        right_id,
        &mut budget,
        &cancellation,
    ))
}

/// Checks whether a runtime value type `left_actual` (or its behavioral class)
/// is a subtype of a compound `SurfaceTypeTerm` (e.g. `Box<HasBalance>` or callable).
#[allow(clippy::too_many_arguments)]
pub(crate) fn runtime_type_satisfies_surface_term(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    dispatch_world: &DispatchWorld,
    module_registry: &ModuleRegistry,
    core_classes: &CoreClasses,
    interner: &Interner,
    left_actual: RuntimeTypeRef,
    right_term: &SurfaceTypeTerm,
    resolved_recipes: &HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    viewer: Option<&ModuleId>,
) -> Option<bool> {
    let mut adapter = RuntimeTypes::new_with_recipes(context, registry, Some(resolved_recipes));
    let (map, decl_to_class) = build_hierarchy(&mut adapter, heap);
    let viewer_origin = viewer_access_origin(viewer, module_registry, heap);

    let left_id = adapter.ty(left_actual)?;
    let right_id = adapter.surface_type_term(right_term)?;

    let hierarchy = RuntimeBehavioralHierarchy {
        map: &map,
        decl_to_class: decl_to_class.into(),
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: adapter.parameter_records,
        static_domains: adapter.static_domains,
    };

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    let decision = relation_outcome_to_decision(check_subtype_bounded(
        &mut adapter.store,
        &hierarchy,
        left_id,
        right_id,
        &mut budget,
        &cancellation,
    ));
    if decision == Some(false) {
        let left_surface = hierarchy
            .behavioral_surface(&mut adapter.store, left_id)
            .map(|id| adapter.store.format_type(id));
        eprintln!(
            "DEBUG value_satisfies_runtime_surface FALSE: left={} left_surface={left_surface:?} right={}",
            adapter.store.format_type(left_id),
            adapter.store.format_type(right_id),
        );
    }
    decision
}

pub(crate) enum CallableTarget<'a> {
    Reified(RuntimeTypeRef),
    Surface {
        term: &'a SurfaceTypeTerm,
        resolved_recipes: &'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    },
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn method_callable_satisfies_target(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    dispatch_world: &DispatchWorld,
    module_registry: &ModuleRegistry,
    core_classes: &CoreClasses,
    interner: &Interner,
    pool: MetadataPoolId,
    record_index: usize,
    receiver_type: Option<RuntimeTypeRef>,
    receiver_class: ClassId,
    is_class_side: bool,
    declaring_class: Option<ClassId>,
    result_override: Option<RuntimeTypeRef>,
    right_target: CallableTarget<'_>,
    viewer: Option<&ModuleId>,
) -> Option<bool> {
    let rec = registry.get_pool(pool)?.bundle.callables.get(record_index)?.clone();
    if rec.generic_signature.is_some() {
        return None;
    }
    let resolved_recipes = match right_target {
        CallableTarget::Reified(_) => None,
        CallableTarget::Surface { resolved_recipes, .. } => Some(resolved_recipes),
    };
    let mut adapter = RuntimeTypes::new_with_recipes(context, registry, resolved_recipes);
    let (map, decl_to_class) = build_hierarchy(&mut adapter, heap);
    let viewer_origin = viewer_access_origin(viewer, module_registry, heap);

    let self_ty = if is_class_side { None } else { receiver_type.and_then(|raw| adapter.ty(raw)) };
    let right_id = match right_target {
        CallableTarget::Reified(target) => adapter.ty(target)?,
        CallableTarget::Surface { term, .. } => adapter.surface_type_term(term)?,
    };

    let owner_decl_id = match &rec.callable.owner {
        StableCallableOwnerRef::Declaration(decl) => adapter.declaration(decl),
        StableCallableOwnerRef::Variant(variant) => adapter.declaration(&variant.owner),
        StableCallableOwnerRef::Conformance(_) => None,
    };

    let mut current_cls = Some(receiver_class);
    let mut current_ty = self_ty;
    let mut matched_subst = None;
    let mut visited = HashSet::new();
    while let Some(cls) = current_cls {
        if !visited.insert(cls) {
            break;
        }
        let subst = class_substitution_for_registry(registry, &mut adapter, cls, current_ty);
        let matches_decl = declaring_class.is_some_and(|holder| holder == cls);
        let matches_owner = owner_decl_id
            .as_ref()
            .is_some_and(|owner| registry.declaration_for_nominal(cls).and_then(|d| adapter.declaration(d)).as_ref() == Some(owner));
        if matches_decl || matches_owner {
            matched_subst = Some(subst);
            break;
        }
        let next_cls = heap.class(cls).superclass;
        let next_ty = if !is_class_side
            && let Some(decl_ref) = registry.declaration_for_nominal(cls)
            && let Some(decl_id) = adapter.declaration(decl_ref)
            && let Some(template) = map.supertype_template(&decl_id)
        {
            Some(subst.apply(&mut adapter.store, template.supertype))
        } else {
            None
        };
        current_cls = next_cls;
        current_ty = next_ty;
    }

    let hierarchy = RuntimeBehavioralHierarchy {
        map: &map,
        decl_to_class: decl_to_class.into(),
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: adapter.parameter_records,
        static_domains: adapter.static_domains,
    };

    let subst = matched_subst.unwrap_or_default();
    let mut arm_adapter = RuntimeTypes::new_borrowed(context, registry, hierarchy.parameter_records, hierarchy.static_domains, self_ty);
    std::mem::swap(&mut arm_adapter.store, &mut adapter.store);
    let arm_opt = hierarchy.lower_callable_record_arm(&mut arm_adapter, pool, &rec, |store, ty| subst.apply(store, ty), result_override);
    std::mem::swap(&mut arm_adapter.store, &mut adapter.store);
    let arm = arm_opt?;

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    relation_outcome_to_decision(check_subtype_bounded(
        &mut adapter.store,
        &hierarchy,
        arm.signature,
        right_id,
        &mut budget,
        &cancellation,
    ))
}

pub(crate) struct RuntimeTypes<'a> {
    pub(crate) context: &'a TypingContextData,
    pub(crate) registry: &'a RuntimeTypingRegistry,
    pub(crate) store: TypeStore,
    value_store: StaticValueStore,
    baseline: Option<&'a RuntimeMetadataHierarchy>,
    pub(crate) parameter_records: &'a HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>,
    pub(crate) static_domains: &'a HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>,
    borrowed_parameter_records: Option<&'a HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>>,
    borrowed_static_domains: Option<&'a HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>>,
    resolved_recipes: Option<&'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>>,
    pub(crate) self_replacement: Option<TypeId>,
    pub(crate) preserve_symbolic_self: bool,
    memo: HashMap<RuntimeTypeRef, TypeId>,
    reverse_memo: HashMap<TypeId, RuntimeTypeRef>,
    declaration_type_nodes: &'a HashMap<StableDeclarationRef, RuntimeTypeRef>,
    parameter_type_nodes: &'a HashMap<StableTypeParameterRef, RuntimeTypeRef>,
    reverse_declarations: HashMap<DeclarationId, StableDeclarationRef>,
    reverse_parameters: HashMap<TypeParameterId, StableTypeParameterRef>,
    active_types: HashSet<RuntimeTypeRef>,
    kind_memo: HashMap<(MetadataPoolId, KindNodeId), KindId>,
    active_kinds: HashSet<(MetadataPoolId, KindNodeId)>,
    parameter_memo: HashMap<StableTypeParameterRef, TypeParameterId>,
    active_parameters: HashSet<StableTypeParameterRef>,
    value_memo: HashMap<(MetadataPoolId, StaticValueNodeId), StaticValueRef>,
    /// Reverse provenance for static values imported from durable metadata.
    ///
    /// Runtime applied types must preserve value arguments as value arguments;
    /// this map prevents a semantic round-trip from erasing them or guessing
    /// their identity from formatting/runtime classes.
    reverse_values: HashMap<StaticValueId, (MetadataPoolId, StaticValueNodeId)>,
    active_values: HashSet<(MetadataPoolId, StaticValueNodeId)>,
}

/// Parent contributions in the original pool/declaration visitation order.
#[derive(Clone, Debug)]
enum RelationParentContribution {
    Live(StableDeclarationRef),
    Metadata(DeclarationId),
}

/// Immutable, heap-independent reconstruction of build_hierarchy. Unlike
/// RuntimeHierarchyView, a later live edge cannot override a metadata
/// parent established by an earlier declaration contribution.
#[derive(Clone, Debug)]
pub(crate) struct RuntimeRelationHierarchyPrefix {
    arena: RuntimeRelationParameterPrefix,
    parents: HashMap<DeclarationId, Vec<RelationParentContribution>>,
    templates: HashMap<DeclarationId, GenericSupertypeTemplate>,
    live_identities: HashMap<StableDeclarationRef, DeclarationId>,
}

impl RuntimeRelationHierarchyPrefix {
    fn build(mut adapter: RuntimeTypes<'_>) -> Option<Self> {
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeHierarchyBuilds, 1);
        let mut parents: HashMap<DeclarationId, Vec<RelationParentContribution>> = HashMap::new();
        let mut templates = HashMap::new();
        for loaded in adapter.registry.pools() {
            for declaration in loaded.bundle.declarations.iter() {
                let Some(sub) = adapter.declaration(&declaration.declaration) else { continue };
                // A live binding is resolved again at query time. Omitting
                // unbound contributors is safe because binding publication
                // invalidates this entire prefix.
                if adapter.registry.resolve_nominal(&declaration.declaration).is_some() {
                    parents
                        .entry(sub.clone())
                        .or_default()
                        .push(RelationParentContribution::Live(declaration.declaration.clone()));
                }
                // Template import order is identical to build_hierarchy:
                // independent of whether any live parent has been found.
                if let Some(node) = declaration.superclass_template
                    && !templates.contains_key(&sub)
                    && let Some(supertype) = adapter.ty(RuntimeTypeRef::Base { pool: loaded.id, node })
                {
                    if let Some(parent) = adapter.store.nominal_origin_declaration(supertype).cloned()
                        && parent != sub
                    {
                        parents.entry(sub.clone()).or_default().push(RelationParentContribution::Metadata(parent));
                    }
                    templates.insert(sub.clone(), GenericSupertypeTemplate::from_type(&adapter.store, sub, supertype));
                }
            }
        }
        let live_identities = adapter
            .registry
            .nominal_declaration_bindings()
            .filter_map(|stable| Some((stable.clone(), adapter.declaration(stable)?)))
            .collect();
        Some(Self {
            arena: RuntimeRelationParameterPrefix::capture(adapter)?,
            parents,
            templates,
            live_identities,
        })
    }
}

struct OrderedRelationHierarchy<'a> {
    prefix: &'a RuntimeRelationHierarchyPrefix,
    registry: &'a RuntimeTypingRegistry,
    heap: &'a Heap,
}

impl TypeHierarchy for OrderedRelationHierarchy<'_> {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        self.prefix.parents.get(declaration)?.iter().find_map(|contribution| match contribution {
            RelationParentContribution::Metadata(parent) => Some(parent),
            RelationParentContribution::Live(stable) => {
                let class = self.registry.resolve_nominal(stable)?;
                let parent = self.heap.class(class).superclass?;
                let stable_parent = self.registry.declaration_for_nominal(parent)?;
                self.prefix.live_identities.get(stable_parent)
            }
        })
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        let mut current = sub;
        let mut visited = HashSet::new();
        loop {
            if current == sup {
                return true;
            }
            if !visited.insert(current) {
                return false;
            }
            current = match self.superclass(current) {
                Some(parent) => parent,
                None => return false,
            };
        }
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        self.prefix.templates.get(declaration)
    }
}

/// Exact pre-query state of the existing eager RuntimeTypes constructor.
/// Keep parameter order, variance and kind-dependent imports intact. A lazy
/// declaration scan alone would lose variance of otherwise unvisited owners.
/// This is separate from the specialization hierarchy cache: its template
/// and live-edge precedence is deliberately not substituted here.
#[derive(Clone, Debug)]
pub(crate) struct RuntimeRelationParameterPrefix {
    store: TypeStore,
    value_store: StaticValueStore,
    memo: HashMap<RuntimeTypeRef, TypeId>,
    reverse_memo: HashMap<TypeId, RuntimeTypeRef>,
    kind_memo: HashMap<(MetadataPoolId, KindNodeId), KindId>,
    parameter_memo: HashMap<StableTypeParameterRef, TypeParameterId>,
    reverse_parameters: HashMap<TypeParameterId, StableTypeParameterRef>,
    reverse_declarations: HashMap<DeclarationId, StableDeclarationRef>,
    value_memo: HashMap<(MetadataPoolId, StaticValueNodeId), StaticValueRef>,
    reverse_values: HashMap<StaticValueId, (MetadataPoolId, StaticValueNodeId)>,
}

impl RuntimeRelationParameterPrefix {
    fn capture(adapter: RuntimeTypes<'_>) -> Option<Self> {
        let metadata_only = adapter
            .memo
            .keys()
            .chain(adapter.reverse_memo.values())
            .all(|ty| matches!(ty, RuntimeTypeRef::Base { .. }))
            && adapter.active_types.is_empty()
            && adapter.active_parameters.is_empty()
            && adapter.active_kinds.is_empty()
            && adapter.active_values.is_empty();
        if !metadata_only {
            return None;
        }
        Some(Self {
            store: adapter.store,
            value_store: adapter.value_store,
            memo: adapter.memo,
            reverse_memo: adapter.reverse_memo,
            kind_memo: adapter.kind_memo,
            parameter_memo: adapter.parameter_memo,
            reverse_parameters: adapter.reverse_parameters,
            reverse_declarations: adapter.reverse_declarations,
            value_memo: adapter.value_memo,
            reverse_values: adapter.reverse_values,
        })
    }

    fn fork<'a>(&self, context: &'a TypingContextData, registry: &'a RuntimeTypingRegistry) -> RuntimeTypes<'a> {
        let mut adapter = RuntimeTypes::new_lazy(context, registry);
        adapter.store = self.store.fork_from_baseline();
        adapter.value_store = self.value_store.fork_from_baseline();
        adapter.memo = self.memo.clone();
        adapter.reverse_memo = self.reverse_memo.clone();
        adapter.kind_memo = self.kind_memo.clone();
        adapter.parameter_memo = self.parameter_memo.clone();
        adapter.reverse_parameters = self.reverse_parameters.clone();
        adapter.reverse_declarations = self.reverse_declarations.clone();
        // StaticValueRef is lineage-qualified. The fork preserves prefix
        // coordinates, not the source store identity.
        adapter.value_memo = self
            .value_memo
            .iter()
            .map(|(&key, value)| (key, StaticValueRef::new(adapter.value_store.id(), value.value_id())))
            .collect();
        adapter.reverse_values = self.reverse_values.clone();
        adapter
    }
}

impl<'a> RuntimeTypes<'a> {
    pub(crate) fn new(context: &'a TypingContextData, registry: &'a RuntimeTypingRegistry) -> Self {
        Self::new_with_recipes_and_snapshot(context, registry, None, None)
    }

    /// Runtime type adapter with lazy declared-parameter interning, avoiding
    /// whole-world parameter scans on focused specialization/certification paths.
    pub(crate) fn new_lazy(context: &'a TypingContextData, registry: &'a RuntimeTypingRegistry) -> Self {
        Self::new_with_recipes_and_snapshot_mode(context, registry, None, None, false)
    }

    pub(crate) fn from_snapshot(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        snapshot: Option<&telos_semantic::SemanticSnapshot>,
    ) -> Self {
        Self::new_with_recipes_and_snapshot_mode(context, registry, None, snapshot, true)
    }

    /// Specialization adapter with lazy parameter interning.
    ///
    /// Runtime dispatch normally needs only parameters reachable from the
    /// selected receiver/owner path. Pre-interning every parameter in every
    /// loaded package turns each generic call into whole-world work.
    pub(crate) fn from_snapshot_for_specialization(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        snapshot: Option<&telos_semantic::SemanticSnapshot>,
    ) -> Self {
        Self::new_with_recipes_and_snapshot_mode(context, registry, None, snapshot, false)
    }

    pub(crate) fn from_metadata_hierarchy(context: &'a TypingContextData, registry: &'a RuntimeTypingRegistry, baseline: &'a RuntimeMetadataHierarchy) -> Self {
        let mut adapter = Self::new_with_recipes_and_snapshot_mode(context, registry, None, None, false);
        adapter.store = baseline.store.fork_from_baseline();
        adapter.baseline = Some(baseline);
        adapter
    }

    fn new_with_recipes(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        resolved_recipes: Option<&'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>>,
    ) -> Self {
        Self::new_with_recipes_and_snapshot(context, registry, resolved_recipes, None)
    }

    fn new_with_recipes_and_snapshot(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        resolved_recipes: Option<&'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>>,
        snapshot: Option<&telos_semantic::SemanticSnapshot>,
    ) -> Self {
        Self::new_with_recipes_and_snapshot_mode(context, registry, resolved_recipes, snapshot, true)
    }

    fn new_with_recipes_and_snapshot_mode(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        resolved_recipes: Option<&'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>>,
        snapshot: Option<&telos_semantic::SemanticSnapshot>,
        preintern_all_parameters: bool,
    ) -> Self {
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeTypeAdapterConstructions, 1);
        let mut adapter = Self {
            context,
            registry,
            store: snapshot.map(|s| (*s.store).clone()).unwrap_or_default(),
            value_store: snapshot.map(|s| (*s.static_values).clone()).unwrap_or_default(),
            baseline: None,
            parameter_records: registry.parameter_records(),
            static_domains: registry.static_domains(),
            borrowed_parameter_records: None,
            borrowed_static_domains: None,
            resolved_recipes,
            self_replacement: None,
            preserve_symbolic_self: false,
            memo: HashMap::new(),
            reverse_memo: HashMap::new(),
            declaration_type_nodes: registry.declaration_type_nodes(),
            parameter_type_nodes: registry.parameter_type_nodes(),
            reverse_declarations: HashMap::new(),
            reverse_parameters: HashMap::new(),
            active_types: HashSet::new(),
            kind_memo: HashMap::new(),
            active_kinds: HashSet::new(),
            parameter_memo: HashMap::new(),
            active_parameters: HashSet::new(),
            value_memo: HashMap::new(),
            reverse_values: HashMap::new(),
            active_values: HashSet::new(),
        };
        // Pre-intern declared parameters only for general relation adapters.
        // Specialization adapters intern the selected owner path lazily.
        if preintern_all_parameters && snapshot.is_none() {
            for param_ref in registry.parameter_order() {
                if let Some(param_id) = adapter.intern_parameter(param_ref) {
                    adapter.reverse_parameters.entry(param_id).or_insert_with(|| param_ref.clone());
                }
            }
        }
        adapter
    }

    fn new_borrowed(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        borrowed_parameter_records: &'a HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>,
        borrowed_static_domains: &'a HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>,
        self_replacement: Option<TypeId>,
    ) -> Self {
        Self {
            context,
            registry,
            store: TypeStore::new(),
            value_store: StaticValueStore::new(),
            baseline: None,
            parameter_records: registry.parameter_records(),
            static_domains: registry.static_domains(),
            borrowed_parameter_records: Some(borrowed_parameter_records),
            borrowed_static_domains: Some(borrowed_static_domains),
            resolved_recipes: None,
            self_replacement,
            preserve_symbolic_self: false,
            memo: HashMap::new(),
            reverse_memo: HashMap::new(),
            declaration_type_nodes: registry.declaration_type_nodes(),
            parameter_type_nodes: registry.parameter_type_nodes(),
            reverse_declarations: HashMap::new(),
            reverse_parameters: HashMap::new(),
            active_types: HashSet::new(),
            kind_memo: HashMap::new(),
            active_kinds: HashSet::new(),
            parameter_memo: HashMap::new(),
            active_parameters: HashSet::new(),
            value_memo: HashMap::new(),
            reverse_values: HashMap::new(),
            active_values: HashSet::new(),
        }
    }

    fn module_identity(registry: &RuntimeTypingRegistry, module: &StableModuleRef) -> Option<ModuleId> {
        registry.runtime_module_identity(module).cloned().or_else(|| from_stable_module(module).ok())
    }

    pub(crate) fn declaration_identity(registry: &RuntimeTypingRegistry, declaration: &StableDeclarationRef) -> Option<DeclarationId> {
        let [name] = declaration.path.as_ref() else { return None };
        let module = Self::module_identity(registry, &declaration.module)?;
        Some(DeclarationId::new(module, name.clone()))
    }

    #[allow(dead_code)]
    pub(crate) fn module(&self, module: &StableModuleRef) -> Option<ModuleId> {
        Self::module_identity(self.registry, module)
    }

    pub(crate) fn declaration(&self, declaration: &StableDeclarationRef) -> Option<DeclarationId> {
        Self::declaration_identity(self.registry, declaration)
    }

    pub(crate) fn stable_declaration(&self, declaration: &DeclarationId) -> Option<StableDeclarationRef> {
        if let Some(found) = self.reverse_declarations.get(declaration) {
            return Some(found.clone());
        }
        let module = self
            .registry
            .stable_module_identity(&declaration.module)
            .cloned()
            .unwrap_or_else(|| telos_semantic::metadata::stable_identity::to_stable_module(&declaration.module));
        Some(StableDeclarationRef {
            module,
            path: Box::new([declaration.name.clone()]),
        })
    }

    pub(crate) fn variant(&self, variant: &StableVariantRef) -> Option<VariantId> {
        let owner = self.declaration(&variant.owner)?;
        let selector = Selector::try_decode_exact(&variant.selector).ok()?;
        Some(VariantId::new(owner, selector))
    }

    #[allow(dead_code)]
    pub(crate) fn impl_id(&self, implementation: &StableImplRef) -> Option<ImplId> {
        let module = self.module(&implementation.module)?;
        Some(ImplId::new(module, ImplLocalId(implementation.local_id)))
    }

    pub(crate) fn callable(&self, callable: &StableCallableRef) -> Option<CallableId> {
        Self::callable_identity(self.registry, callable)
    }

    /// Stable identity projection does not require a local type or value arena.
    pub(crate) fn callable_identity(registry: &RuntimeTypingRegistry, callable: &StableCallableRef) -> Option<CallableId> {
        let owner = match &callable.owner {
            StableCallableOwnerRef::Declaration(declaration) => CallableOwnerId::Declaration(Self::declaration_identity(registry, declaration)?),
            StableCallableOwnerRef::Variant(variant) => CallableOwnerId::Variant(VariantId::new(
                Self::declaration_identity(registry, &variant.owner)?,
                Selector::try_decode_exact(&variant.selector).ok()?,
            )),
            StableCallableOwnerRef::Conformance(implementation) => CallableOwnerId::Conformance(ImplId::new(
                Self::module_identity(registry, &implementation.module)?,
                ImplLocalId(implementation.local_id),
            )),
        };
        let (selector_text, local) = telos_semantic::identity::split_source_callable_selector(&callable.selector)?;
        let selector = Selector::try_decode_exact(selector_text).ok()?;
        let side = match callable.side {
            telos_type_meta::identity::StableDispatchSide::Instance => DispatchSide::Instance,
            telos_type_meta::identity::StableDispatchSide::Class => DispatchSide::Class,
        };
        Some(CallableId { owner, selector, side, local })
    }

    pub(crate) fn associated_type_requirement(
        &self,
        req: &telos_type_meta::generic::StableAssociatedTypeRequirementRef,
    ) -> Option<telos_semantic::traits::AssociatedTypeRequirementId> {
        let owner = self.declaration(&req.owner)?;
        Some(telos_semantic::traits::AssociatedTypeRequirementId::new(owner, req.index))
    }

    pub(crate) fn parameter_owner_identity(registry: &RuntimeTypingRegistry, owner: &StableTypeParameterOwnerRef) -> Option<TypeParameterOwner> {
        match owner {
            StableTypeParameterOwnerRef::Declaration(declaration) => Self::declaration_identity(registry, declaration).map(TypeParameterOwner::Declaration),
            StableTypeParameterOwnerRef::Callable(callable) => Self::callable_identity(registry, callable).map(TypeParameterOwner::Callable),
            StableTypeParameterOwnerRef::Impl(implementation) => {
                let module = Self::module_identity(registry, &implementation.module)?;
                Some(TypeParameterOwner::Impl(ImplId::new(module, ImplLocalId(implementation.local_id))))
            }
        }
    }

    pub(crate) fn parameter_owner(&self, owner: &StableTypeParameterOwnerRef) -> Option<TypeParameterOwner> {
        Self::parameter_owner_identity(self.registry, owner)
    }

    fn variance(variance: VarianceRef) -> Variance {
        match variance {
            VarianceRef::Covariant => Variance::Covariant,
            VarianceRef::Contravariant => Variance::Contravariant,
            VarianceRef::Invariant => Variance::Invariant,
        }
    }

    fn parameter_mode(mode: GenericParameterModeRef) -> GenericParameterMode {
        match mode {
            GenericParameterModeRef::Single => GenericParameterMode::Single,
            GenericParameterModeRef::PositionalPack => GenericParameterMode::PositionalPack,
            GenericParameterModeRef::LabeledPack => GenericParameterMode::LabeledPack,
            GenericParameterModeRef::CompletePack => GenericParameterMode::CompletePack,
        }
    }

    fn presence(presence: StructuralMemberPresenceRef) -> StructuralMemberPresence {
        match presence {
            StructuralMemberPresenceRef::Required => StructuralMemberPresence::Required,
            StructuralMemberPresenceRef::Optional => StructuralMemberPresence::Optional,
        }
    }

    fn tuple_remainder(&mut self, pool: MetadataPoolId, remainder: AnonymousTupleRemainderRef) -> Option<AnonymousTupleRemainder> {
        match remainder {
            AnonymousTupleRemainderRef::None => Some(AnonymousTupleRemainder::None),
            AnonymousTupleRemainderRef::Unconstrained => Some(AnonymousTupleRemainder::Unconstrained),
            AnonymousTupleRemainderRef::Typed(node) => Some(AnonymousTupleRemainder::Typed(self.ty(RuntimeTypeRef::Base { pool, node })?)),
        }
    }

    /// Interns only the declaration parameters required to specialize one
    /// owner. Supertype templates intern any additional parameters lazily as
    /// they are traversed.
    pub(crate) fn intern_declaration_parameters(
        &mut self,
        declaration: &StableDeclarationRef,
        snapshot: Option<&telos_semantic::SemanticSnapshot>,
    ) -> Option<()> {
        let Some(metadata) = self.registry.lookup_declaration_metadata(declaration) else {
            if let Some(snapshot) = snapshot
                && let Some(owner) = self.declaration(declaration)
                && let Some(surface) = snapshot.trait_surfaces.get(&owner)
            {
                if let Some(signature) = surface.generic_signature.as_ref() {
                    for &id in signature.parameters.iter() {
                        let data = self.store.try_type_parameter(id)?;
                        let param_ref = telos_type_meta::StableTypeParameterRef {
                            owner: telos_type_meta::StableTypeParameterOwnerRef::Declaration(declaration.clone()),
                            index: data.index,
                        };
                        self.parameter_memo.insert(param_ref.clone(), id);
                        self.reverse_parameters.insert(id, param_ref);
                    }
                }
                return Some(());
            }
            return None;
        };
        let loaded = self.registry.get_pool(metadata.pool)?;
        let record = loaded.bundle.declarations.get(metadata.record.0 as usize)?;
        let Some(signature_id) = record.generic_signature else {
            return Some(());
        };
        let parameters = loaded.bundle.generic_signatures.get(signature_id.0 as usize)?.parameters.clone();
        if let Some(snapshot) = snapshot {
            let owner = self.declaration(declaration)?;
            if snapshot.declarations.get(&owner).is_some() {
                let signature = snapshot.declarations.generic_signature(&owner)?;
                if signature.parameters.len() != parameters.len() {
                    return None;
                }
                for (parameter, &id) in parameters.iter().zip(signature.parameters.iter()) {
                    let &(pool, index) = self.parameter_records.get(parameter)?;
                    let record = self.registry.get_pool(pool)?.bundle.parameters.get(index)?.clone();
                    let expected_owner = self.parameter_owner(&parameter.owner)?;
                    let kind = self.kind(pool, record.kind)?;
                    let data = self.store.try_type_parameter(id)?;
                    if data.owner != expected_owner
                        || data.index != parameter.index
                        || data.name != record.name
                        || data.kind != kind
                        || data.variance != Self::variance(record.variance)
                        || data.mode != Self::parameter_mode(record.mode)
                        || self.store.find_type_parameter_id(&expected_owner, parameter.index) != Some(id)
                    {
                        return None;
                    }
                    self.parameter_memo.insert(parameter.clone(), id);
                    self.reverse_parameters.insert(id, parameter.clone());
                }
                return Some(());
            }
        }
        for parameter in parameters.iter() {
            self.intern_parameter(parameter)?;
        }
        Some(())
    }

    pub(crate) fn intern_parameter(&mut self, param_ref: &StableTypeParameterRef) -> Option<TypeParameterId> {
        if let Some(&id) = self
            .parameter_memo
            .get(param_ref)
            .or_else(|| self.baseline.and_then(|b| b.parameter_memo.get(param_ref)))
        {
            return Some(id);
        }
        if !self.active_parameters.insert(param_ref.clone()) {
            return None;
        }
        let result = (|| {
            let &(pool, index) = self.borrowed_parameter_records.unwrap_or(self.parameter_records).get(param_ref)?;
            let record = self.registry.get_pool(pool)?.bundle.parameters.get(index)?.clone();
            self.intern_parameter_record(pool, &record)
        })();
        self.active_parameters.remove(param_ref);
        result
    }

    fn intern_parameter_record(&mut self, pool: MetadataPoolId, record: &TypeParameterRecord) -> Option<TypeParameterId> {
        if let Some(&id) = self.parameter_memo.get(&record.id) {
            return Some(id);
        }
        let owner = self.parameter_owner(&record.id.owner)?;
        let kind = self.kind(pool, record.kind)?;
        let data = TypeParameterData::new(owner, record.id.index, record.name.clone(), kind)
            .with_variance(Self::variance(record.variance))
            .with_mode(Self::parameter_mode(record.mode));
        let id = self.store.intern_type_parameter(data);
        self.parameter_memo.insert(record.id.clone(), id);
        Some(id)
    }

    fn static_domain(&mut self, pool: MetadataPoolId, domain: &StaticDomainRef) -> Option<StaticDomainId> {
        match domain {
            StaticDomainRef::ConstInt => Some(self.store.intern_static_domain(StaticDomainData::ConstInt)),
            StaticDomainRef::Nominal { declaration } => {
                let decl = self.declaration(declaration)?;
                Some(self.store.nominal_static_domain(decl))
            }
            StaticDomainRef::Associated {
                declaration,
                owner_environment,
            } => {
                let owner = self.declaration(&declaration.owner)?;
                let decl_id = AssociatedStaticDomainDeclarationId::new(owner, declaration.name.clone());
                let owner_args = owner_environment
                    .iter()
                    .map(|argument| self.static_arg(pool, argument))
                    .collect::<Option<Box<[_]>>>()?;
                Some(self.store.associated_static_domain(decl_id, owner_args))
            }
        }
    }

    fn kind(&mut self, pool: MetadataPoolId, kind_id: KindNodeId) -> Option<KindId> {
        let key = (pool, kind_id);
        if let Some(&known) = self.kind_memo.get(&key).or_else(|| self.baseline.and_then(|b| b.kind_memo.get(&key))) {
            return Some(known);
        }
        if self.kind_memo.len() >= MAX_RUNTIME_TYPES_CACHE || !self.active_kinds.insert(key) {
            return None;
        }
        let result = (|| {
            let node = self.registry.get_pool(pool)?.bundle.kinds.get(kind_id.0 as usize)?.node.clone();
            Some(match node {
                KindNode::Type => KindId::TYPE,
                KindNode::RecordRow => KindId::RECORD_ROW,
                KindNode::TypePack => KindId::TYPE_PACK,
                KindNode::LabeledTypePack => KindId::LABELED_TYPE_PACK,
                KindNode::CompleteTypePack => KindId::COMPLETE_TYPE_PACK,
                KindNode::Row { field } => {
                    let field = self.ty(RuntimeTypeRef::Base { pool, node: field })?;
                    self.store.intern_kind(KindData::Row { field })
                }
                KindNode::Arrow { parameters, result } => {
                    let parameters = parameters
                        .iter()
                        .map(|parameter| {
                            let mode = match parameter.mode {
                                BinderModeRef::Single => BinderMode::Single,
                                BinderModeRef::Positional => BinderMode::Positional,
                                BinderModeRef::Labeled => BinderMode::Labeled,
                                BinderModeRef::Complete => BinderMode::Complete,
                                BinderModeRef::Fields => BinderMode::Fields,
                            };
                            let element = self.ty(RuntimeTypeRef::Base { pool, node: parameter.element })?;
                            Some(ParameterClassifier { mode, element })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    let result = self.ty(RuntimeTypeRef::Base { pool, node: result })?;
                    self.store.intern_kind(KindData::Arrow { parameters, result })
                }
                KindNode::LegacyArrow { parameters, result } => {
                    let parameters = parameters.iter().map(|&p| self.kind(pool, p)).collect::<Option<Vec<_>>>()?;
                    let result = self.kind(pool, result)?;
                    self.store.arrow_kind_from_kinds(&parameters, result)
                }
                KindNode::Bound { level } => self.store.intern_kind(KindData::Bound { level }),
                KindNode::PackRepr { lane, element } => {
                    let lane = match lane {
                        PackLaneRef::Positional => PackLane::Positional,
                        PackLaneRef::Labeled => PackLane::Labeled,
                        PackLaneRef::Complete => PackLane::Complete,
                    };
                    let element = self.ty(RuntimeTypeRef::Base { pool, node: element })?;
                    self.store.intern_kind(KindData::PackRepr { lane, element })
                }
                KindNode::StaticDomain(domain) => {
                    let domain = self.static_domain(pool, &domain)?;
                    self.store.intern_kind(KindData::StaticDomain(domain))
                }
            })
        })();
        self.active_kinds.remove(&key);
        if let Some(id) = result {
            self.kind_memo.insert(key, id);
        }
        result
    }

    fn static_value(&mut self, pool: MetadataPoolId, node: StaticValueNodeId) -> Option<StaticValueRef> {
        let key = (pool, node);
        if let Some(&known) = self.value_memo.get(&key) {
            return Some(known);
        }
        if self.value_memo.len() >= MAX_RUNTIME_TYPES_CACHE || !self.active_values.insert(key) {
            return None;
        }
        let result = (|| {
            let entry = self.registry.get_pool(pool)?.bundle.static_values.get(node.0 as usize)?.node.clone();
            let val_ref = match entry {
                StaticValueNode::Unit => self.value_store.intern_unit(),
                StaticValueNode::Bool(value) => self.value_store.intern_bool(value),
                StaticValueNode::Char(value) => self.value_store.intern_char(value),
                StaticValueNode::Int(value) => self.value_store.intern_int(value.to_bigint()),
                StaticValueNode::FloatBits(bits) => self.value_store.intern_float(StaticFloat::from_bits(bits)),
                StaticValueNode::Range(range) => self.value_store.intern_range((*range).clone()),
                StaticValueNode::String(value) => self.value_store.intern_string(&value),
                StaticValueNode::Symbol(value) => self.value_store.intern_symbol(&value),
                StaticValueNode::SelectorPattern(encoded) => {
                    let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(&encoded).ok()?;
                    self.value_store.intern_selector_pattern(pattern)
                }
                StaticValueNode::Type(type_node) => {
                    let ty = self.ty(RuntimeTypeRef::Base { pool, node: type_node })?;
                    self.value_store.intern_type(ty, &self.store).ok()?
                }
                StaticValueNode::StaticTerm(type_node) => {
                    let ty = self.ty(RuntimeTypeRef::Base { pool, node: type_node })?;
                    self.value_store.intern_static_term(ty, &self.store).ok()?
                }
                StaticValueNode::Tuple(elements) => {
                    let children = elements.iter().map(|&id| self.static_value(pool, id)).collect::<Option<Vec<_>>>()?;
                    self.value_store.intern_tuple(children).ok()?
                }
                StaticValueNode::LabeledTuple { positionals, labeled } => {
                    let positionals = positionals.iter().map(|&id| self.static_value(pool, id)).collect::<Option<Vec<_>>>()?;
                    let labeled = labeled
                        .iter()
                        .map(|(label, id)| {
                            let value = self.static_value(pool, *id)?;
                            Some((self.value_store.intern_symbol_id(label), value))
                        })
                        .collect::<Option<Vec<_>>>()?;
                    self.value_store.intern_tuple_lanes(positionals, labeled).ok()?
                }
                StaticValueNode::Sequence {
                    family: _,
                    result_type,
                    elements,
                } => {
                    let children = elements.iter().map(|&id| self.static_value(pool, id)).collect::<Option<Vec<_>>>()?;
                    let result_type = self.ty(RuntimeTypeRef::Base { pool, node: result_type })?;
                    self.value_store.intern_sequence(result_type, children, &self.store).ok()?
                }
                StaticValueNode::Record(fields) => {
                    let fields = fields
                        .iter()
                        .map(|(k, v)| Some((from_field_key_ref(k), self.static_value(pool, *v)?)))
                        .collect::<Option<Vec<_>>>()?;
                    self.value_store.intern_record(fields).ok()?
                }
                StaticValueNode::Pack { positionals, labeled } => {
                    let pos = positionals.iter().map(|&id| self.static_value(pool, id)).collect::<Option<Vec<_>>>()?;
                    let lab = labeled
                        .iter()
                        .map(|(lbl, id)| {
                            let val = self.static_value(pool, *id)?;
                            Some((self.value_store.intern_symbol_id(lbl), val))
                        })
                        .collect::<Option<Vec<_>>>()?;
                    self.value_store.intern_pack(pos, lab).ok()?
                }
                StaticValueNode::Data {
                    owner,
                    result_type,
                    components,
                } => {
                    let res_ty = self.ty(RuntimeTypeRef::Base { pool, node: result_type })?;
                    let decl = self.declaration(&owner)?;
                    let constructor = DataConstructorId::new(decl.clone());
                    let comp_values = components
                        .iter()
                        .map(|(comp, val_id)| {
                            let val = self.static_value(pool, *val_id)?;
                            Some((DataComponentId::new(decl.clone(), comp.index), val))
                        })
                        .collect::<Option<Vec<_>>>()?;
                    self.value_store.intern_data_reconstructed(decl, constructor, res_ty, comp_values).ok()?
                }
                StaticValueNode::Variant { variant, result_type, fields } => {
                    let res_ty = self.ty(RuntimeTypeRef::Base { pool, node: result_type })?;
                    let var_id = self.variant(&variant)?;
                    let field_values = fields
                        .iter()
                        .map(|(field, val_id)| {
                            let val = self.static_value(pool, *val_id)?;
                            Some((VariantFieldId::new(var_id.clone(), field.index), val))
                        })
                        .collect::<Option<Vec<_>>>()?;
                    self.value_store.intern_variant_reconstructed(var_id, res_ty, field_values).ok()?
                }
            };
            Some(val_ref)
        })();
        self.active_values.remove(&key);
        if let Some(val) = result {
            self.value_memo.insert(key, val);
        }
        result
    }

    /// Returns the durable metadata identity of a semantic static value that
    /// entered this adapter from an installed metadata pool.
    ///
    /// Values synthesized only in the temporary semantic store deliberately
    /// have no reverse identity and therefore cannot be exported as exact
    /// runtime static arguments by this adapter.
    pub(crate) fn runtime_static_value_ref(&self, value: StaticValueId) -> Option<(MetadataPoolId, StaticValueNodeId)> {
        self.reverse_values.get(&value).copied()
    }

    fn record_row(&mut self, pool: MetadataPoolId, row: RecordRowRef) -> Option<RecordRowId> {
        let child = |node| RuntimeTypeRef::Base { pool, node };
        let fields = row
            .fields
            .iter()
            .map(|field| {
                Some(RecordRowField {
                    key: from_field_key_ref(&field.key),
                    ty: self.ty(child(field.ty))?,
                    presence: Self::presence(field.presence),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let tail = match (row.tail, row.remainder) {
            (None, None) => RecordRowTail::Closed,
            (Some(param), None) => RecordRowTail::Parameter(self.intern_parameter(&param)?),
            (None, Some(AnonymousRecordRemainderRef::Unconstrained)) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                key_type: self.store.field_key_type_from_core(),
            }),
            (None, Some(AnonymousRecordRemainderRef::Typed(val))) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: self.store.field_key_type_from_core(),
                value_type: self.ty(child(val))?,
            }),
            (None, Some(AnonymousRecordRemainderRef::KeyedUnconstrained { key_type })) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                key_type: self.ty(child(key_type))?,
            }),
            (None, Some(AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type })) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: self.ty(child(key_type))?,
                value_type: self.ty(child(value_type))?,
            }),
            (Some(_), Some(_)) => return None,
        };
        self.store.record_row_checked(fields, tail).ok()
    }

    fn general_record_row(&mut self, pool: MetadataPoolId, row: GeneralRecordTypeRef) -> Option<RecordRowId> {
        let child = |node| RuntimeTypeRef::Base { pool, node };
        let fields = row
            .fields
            .iter()
            .map(|field| {
                Some(RecordRowField {
                    key: from_field_key_ref(&field.key),
                    ty: self.ty(child(field.ty))?,
                    presence: Self::presence(field.presence),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let tail = match row.tail {
            GeneralRecordTailRef::Closed => RecordRowTail::Closed,
            GeneralRecordTailRef::Parameter(param) => RecordRowTail::Parameter(self.intern_parameter(&param)?),
            GeneralRecordTailRef::AnonymousUnconstrained { key_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                key_type: self.ty(child(key_type))?,
            }),
            GeneralRecordTailRef::AnonymousTyped { key_type, value_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: self.ty(child(key_type))?,
                value_type: self.ty(child(value_type))?,
            }),
        };
        self.store.record_row_checked(fields, tail).ok()
    }

    fn overlay_record_row(&mut self, row: RuntimeRecordRow) -> Option<RecordRowId> {
        let fields = row
            .fields
            .iter()
            .map(|field| {
                Some(RecordRowField {
                    key: field.key.clone(),
                    ty: self.ty(field.ty)?,
                    presence: StructuralMemberPresence::Required,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let tail = match row.tail {
            None => RecordRowTail::Closed,
            Some(param) => RecordRowTail::Parameter(self.intern_parameter(&param)?),
        };
        self.store.record_row_checked(fields, tail).ok()
    }

    pub(crate) fn static_value_argument(&mut self, pool: MetadataPoolId, node: StaticValueNodeId) -> Option<StaticArgument> {
        let value = self.static_value(pool, node)?;
        let argument = self.store.value_argument(&self.value_store, value).ok()?;
        if let StaticArgument::Value(paired) = argument {
            self.reverse_values.entry(paired).or_insert((pool, node));
        }
        Some(argument)
    }

    fn static_arg(&mut self, pool: MetadataPoolId, argument: &StaticArgumentRef) -> Option<StaticArgument> {
        let child = |node| RuntimeTypeRef::Base { pool, node };
        match argument {
            StaticArgumentRef::Term(ty) => self.ty(child(*ty)).map(StaticArgument::Term),
            StaticArgumentRef::RecordRow(row) => self.record_row(pool, row.clone()).map(StaticArgument::RecordRow),
            StaticArgumentRef::GeneralRecordRow(row) => self.general_record_row(pool, row.clone()).map(StaticArgument::RecordRow),
            StaticArgumentRef::DynamicType => Some(StaticArgument::DynamicType),
            StaticArgumentRef::Value(val) => self.static_value_argument(pool, *val),
        }
    }

    fn overlay_static_arg(&mut self, argument: &RuntimeStaticArgument) -> Option<StaticArgument> {
        match argument {
            RuntimeStaticArgument::Term(ty) => self.ty(*ty).map(StaticArgument::Term),
            RuntimeStaticArgument::RecordRow(row) => self.overlay_record_row(row.clone()).map(StaticArgument::RecordRow),
            RuntimeStaticArgument::DynamicType => Some(StaticArgument::DynamicType),
            RuntimeStaticArgument::ValueParameter(_) => None,
            RuntimeStaticArgument::Value { pool, node } => self.static_value_argument(*pool, *node),
        }
    }

    fn lookup_static_domain_record(&self, domain: &StaticDomainRef) -> Option<(MetadataPoolId, &StaticDomainDeclarationRecord)> {
        let key = match domain {
            StaticDomainRef::ConstInt => return None,
            StaticDomainRef::Nominal { declaration } => StableStaticDomainDeclarationRef::Nominal(declaration.clone()),
            StaticDomainRef::Associated { declaration, .. } => StableStaticDomainDeclarationRef::Associated(declaration.clone()),
        };
        let &(record_pool, index) = self.borrowed_static_domains.unwrap_or(self.static_domains).get(&key)?;
        let record = self.registry.get_pool(record_pool)?.bundle.static_domains.get(index)?;
        Some((record_pool, record))
    }

    fn static_data(&mut self, pool: MetadataPoolId, data: StaticDataRef) -> Option<TypeId> {
        let domain = self.static_domain(pool, &data.domain)?;
        let constructor_decl = self.declaration(&data.constructor.declaration)?;
        let declared_param_kinds = self
            .lookup_static_domain_record(&data.domain)
            .and_then(|(record_pool, record)| {
                record
                    .cases
                    .iter()
                    .find(|case| case.name == data.constructor.case_name)
                    .map(|case| (record_pool, case.parameter_kinds.clone()))
            })
            .and_then(|(record_pool, kinds)| kinds.iter().map(|&kind_id| self.kind(record_pool, kind_id)).collect::<Option<Box<[_]>>>());

        let const_int_domain = self.store.intern_static_domain(StaticDomainData::ConstInt);
        let mut arguments = Vec::with_capacity(data.arguments.len());
        for (index, argument) in data.arguments.iter().enumerate() {
            let expected_kind = declared_param_kinds.as_ref().and_then(|kinds| kinds.get(index).copied());
            let is_const_int_param = expected_kind.is_some_and(|k| matches!(self.store.get_kind(k), KindData::StaticDomain(dom) if *dom == const_int_domain));
            let arg = if is_const_int_param
                && let StaticArgumentRef::Term(node) = argument
                && let Some(entry) = self.registry.get_pool(pool).and_then(|p| p.bundle.types.get(node.0 as usize))
                && let TypeNode::ConstInt(value) = &entry.form
            {
                StaticArgument::Term(self.store.const_int(value.clone()))
            } else {
                self.static_arg(pool, argument)?
            };
            arguments.push(arg);
        }
        let arguments = arguments.into_boxed_slice();
        let parameter_kinds = declared_param_kinds.unwrap_or_else(|| {
            arguments
                .iter()
                .map(|arg| match arg {
                    StaticArgument::Term(ty) => self.store.kind_of(*ty),
                    StaticArgument::RecordRow(_) => KindId::RECORD_ROW,
                    StaticArgument::DynamicType | StaticArgument::Value(_) => KindId::TYPE,
                })
                .collect::<Box<[_]>>()
        });
        let constructor = self
            .store
            .intern_static_constructor(domain, constructor_decl, data.constructor.case_name, parameter_kinds);
        self.store.static_data(domain, constructor, arguments).ok()
    }

    /// Authenticate an overlay application's result kind at Tuple
    /// publication. The compatibility relation adapter's general Applied
    /// branch assumes a ground application; that assumption is not a proof
    /// for externally supplied descriptors or recipes.
    pub(crate) fn checked_tuple_application_term(&mut self, ty: RuntimeTypeRef, depth: usize) -> Option<TypeId> {
        if depth >= 64 {
            return None;
        }
        let RuntimeTypeRef::Overlay(id) = ty else { return self.ty(ty) };
        let RuntimeOverlayTypeNode::Applied { origin, arguments } = self.context.overlay.type_node(id)?.clone() else {
            return self.ty(ty);
        };
        let origin = self.checked_tuple_application_term(origin, depth + 1)?;
        let arguments = arguments
            .iter()
            .map(|argument| match argument {
                RuntimeStaticArgument::Term(term) => self.checked_tuple_application_term(*term, depth + 1).map(StaticArgument::Term),
                _ => self.overlay_static_arg(argument),
            })
            .collect::<Option<Vec<_>>>()?;
        self.store.apply_static_form(origin, &arguments).ok()
    }

    pub(crate) fn ty(&mut self, ty: RuntimeTypeRef) -> Option<TypeId> {
        if let Some(known) = self.memo.get(&ty).or_else(|| self.baseline.and_then(|b| b.memo.get(&ty))) {
            return Some(*known);
        }
        // Published type graphs are acyclic. A bound also protects malformed overlays.
        if self.memo.len() >= MAX_RUNTIME_TYPES_CACHE || !self.active_types.insert(ty) {
            return None;
        }
        let result = (|| match ty {
            RuntimeTypeRef::Base { pool, node } => {
                let entry = self.registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?;
                let form = entry.form.clone();
                let kind_node = entry.kind;
                let child = |node| RuntimeTypeRef::Base { pool, node };
                Some(match form {
                    TypeNode::Any => self.store.any(),
                    TypeNode::Never => self.store.never(),
                    TypeNode::Unit => self.store.unit(),
                    TypeNode::ConstInt(value) => self.store.exact_int(value),
                    TypeNode::Exact(value) => {
                        let val_ref = self.static_value(pool, value)?;
                        self.store.exact(&self.value_store, val_ref).ok()?
                    }
                    TypeNode::StaticData(data) => self.static_data(pool, data)?,
                    TypeNode::Nominal { declaration } => {
                        let owner = self.declaration(&declaration)?;
                        let kind = self.kind(pool, kind_node).unwrap_or(KindId::TYPE);
                        self.store.nominal_form(owner, kind)
                    }
                    TypeNode::Applied { origin, arguments } => {
                        let origin = self.ty(child(origin))?;
                        let arguments = arguments.iter().map(|argument| self.static_arg(pool, argument)).collect::<Option<Box<[_]>>>()?;
                        let kind = self.kind(pool, kind_node).unwrap_or(KindId::TYPE);
                        self.store.intern_with_kind(TypeData::Applied { origin, arguments }, kind)
                    }
                    TypeNode::TypeForm(kind) => {
                        let kind = self.kind(pool, kind)?;
                        self.store.type_form(kind)
                    }
                    TypeNode::BoundType(level) => self.store.intern_with_kind(TypeData::BoundType(level), KindId::TYPE),
                    TypeNode::Union(members) => {
                        let members = members.iter().map(|member| self.ty(child(*member))).collect::<Option<Vec<_>>>()?;
                        self.store.union(&members)
                    }
                    TypeNode::Intersection(members) => {
                        let members = members.iter().map(|member| self.ty(child(*member))).collect::<Option<Vec<_>>>()?;
                        self.store.intersection(&members)
                    }
                    TypeNode::Tuple(elements) => {
                        let elements = elements
                            .iter()
                            .map(|element| {
                                Some(TupleTypeElement {
                                    label: element.label.clone(),
                                    ty: self.ty(child(element.ty))?,
                                })
                            })
                            .collect::<Option<Box<[_]>>>()?;
                        self.store.try_tuple(elements).ok()?
                    }
                    TypeNode::OpenTuple(open) => {
                        let elements = open
                            .elements
                            .iter()
                            .map(|element| {
                                Some(TupleTypeElement {
                                    label: element.label.clone(),
                                    ty: self.ty(child(element.ty))?,
                                })
                            })
                            .collect::<Option<Box<[_]>>>()?;
                        let pos = self.tuple_remainder(pool, open.positional_remainder)?;
                        let lab = self.tuple_remainder(pool, open.labeled_remainder)?;
                        self.store.try_open_tuple(elements, pos, lab).ok()?
                    }
                    TypeNode::Pack(pack) => {
                        let elements = pack
                            .elements
                            .iter()
                            .map(|element| {
                                Some(TupleTypeElement {
                                    label: element.label.clone(),
                                    ty: self.ty(child(element.ty))?,
                                })
                            })
                            .collect::<Option<Box<[_]>>>()?;
                        let pos = self.tuple_remainder(pool, pack.positional_remainder)?;
                        let lab = self.tuple_remainder(pool, pack.labeled_remainder)?;
                        self.store.open_pack(elements, pos, lab).ok()?
                    }
                    TypeNode::Record(fields) => {
                        let fields = fields
                            .iter()
                            .map(|field| {
                                Some(RecordRowField {
                                    key: from_field_key_ref(&field.key),
                                    ty: self.ty(child(field.ty))?,
                                    presence: Self::presence(field.presence),
                                })
                            })
                            .collect::<Option<Vec<_>>>()?;
                        self.store.record_row_type_checked(fields, RecordRowTail::Closed).ok()?
                    }
                    TypeNode::OpenRecord(open) => {
                        let fields = open
                            .fields
                            .iter()
                            .map(|field| {
                                Some(RecordRowField {
                                    key: from_field_key_ref(&field.key),
                                    ty: self.ty(child(field.ty))?,
                                    presence: Self::presence(field.presence),
                                })
                            })
                            .collect::<Option<Vec<_>>>()?;
                        let tail = RecordRowTail::Parameter(self.intern_parameter(&open.tail)?);
                        self.store.record_row_type_checked(fields, tail).ok()?
                    }
                    TypeNode::AnonymousRecord(anon) => {
                        let fields = anon
                            .fields
                            .iter()
                            .map(|field| {
                                Some(RecordRowField {
                                    key: from_field_key_ref(&field.key),
                                    ty: self.ty(child(field.ty))?,
                                    presence: Self::presence(field.presence),
                                })
                            })
                            .collect::<Option<Vec<_>>>()?;
                        let tail = match anon.remainder {
                            AnonymousRecordRemainderRef::Unconstrained => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                                key_type: self.store.field_key_type_from_core(),
                            }),
                            AnonymousRecordRemainderRef::Typed(val) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                                key_type: self.store.field_key_type_from_core(),
                                value_type: self.ty(child(val))?,
                            }),
                            AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                                key_type: self.ty(child(key_type))?,
                            }),
                            AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                                key_type: self.ty(child(key_type))?,
                                value_type: self.ty(child(value_type))?,
                            }),
                        };
                        self.store.record_row_type_checked(fields, tail).ok()?
                    }
                    TypeNode::GeneralRecord(general) => {
                        let row = self.general_record_row(pool, general)?;
                        self.store.intern_with_kind(TypeData::Record(row), KindId::TYPE)
                    }
                    TypeNode::Callable(callable) => {
                        let parameters = callable
                            .parameters
                            .iter()
                            .map(|parameter| {
                                Some(CallableParameterType {
                                    label: parameter.label.clone(),
                                    ty: self.ty(child(parameter.ty))?,
                                    rest: match parameter.exact_rest_mode()? {
                                        RestModeRef::None => telos_ast::ast::RestMode::None,
                                        RestModeRef::Positional => telos_ast::ast::RestMode::Positional,
                                        RestModeRef::Labeled => telos_ast::ast::RestMode::Labeled,
                                        RestModeRef::Complete => telos_ast::ast::RestMode::Complete,
                                        _ => return None,
                                    },
                                    rest_value: parameter.rest_value,
                                })
                            })
                            .collect::<Option<Box<[_]>>>()?;
                        let return_type = self.ty(child(callable.return_type))?;
                        self.store.callable(CallableType { parameters, return_type })
                    }
                    TypeNode::Parameter(param_ref) => {
                        let id = self.intern_parameter(&param_ref)?;
                        if self.store.type_parameter(id).kind == KindId::RECORD_ROW {
                            return None;
                        }
                        self.store.parameter_form(id)
                    }
                    TypeNode::TypePack(elements) => {
                        let elements = elements.iter().map(|&el| self.ty(child(el))).collect::<Option<Box<[_]>>>()?;
                        self.store.type_pack(elements).ok()?
                    }
                    TypeNode::LabeledTypePack(elements) => {
                        let elements = elements
                            .iter()
                            .map(|el| {
                                Some(LabeledTypePackElement {
                                    label: el.label.clone(),
                                    element: self.ty(child(el.element))?,
                                })
                            })
                            .collect::<Option<Box<[_]>>>()?;
                        self.store.labeled_type_pack(elements).ok()?
                    }
                    TypeNode::OpenTypePack { fixed, remainder } => {
                        let fixed = fixed.iter().map(|&el| self.ty(child(el))).collect::<Option<Box<[_]>>>()?;
                        let remainder = self.tuple_remainder(pool, remainder)?;
                        self.store.open_type_pack(fixed, remainder).ok()?
                    }
                    TypeNode::OpenLabeledTypePack { fixed, remainder } => {
                        let fixed = fixed
                            .iter()
                            .map(|el| {
                                Some(LabeledTypePackElement {
                                    label: el.label.clone(),
                                    element: self.ty(child(el.element))?,
                                })
                            })
                            .collect::<Option<Box<[_]>>>()?;
                        let remainder = self.tuple_remainder(pool, remainder)?;
                        self.store.open_labeled_type_pack(fixed, remainder).ok()?
                    }
                    TypeNode::CompleteTypePack { positionals, labeled } => {
                        let pos = self.ty(child(positionals))?;
                        let lab = self.ty(child(labeled))?;
                        self.store.complete_type_pack(pos, lab).ok()?
                    }
                    TypeNode::TypePackConcat(segments) => {
                        let segments = segments.iter().map(|&seg| self.ty(child(seg))).collect::<Option<Vec<_>>>()?;
                        self.store.type_pack_concat(&segments).ok()?
                    }
                    TypeNode::LabeledTypePackConcat(segments) => {
                        let segments = segments.iter().map(|&seg| self.ty(child(seg))).collect::<Option<Vec<_>>>()?;
                        self.store.labeled_type_pack_concat(&segments).ok()?
                    }
                    TypeNode::TupleFromPacks { positionals, labeled } => {
                        let pos = self.ty(child(positionals))?;
                        let lab = self.ty(child(labeled))?;
                        self.store.tuple_from_packs(pos, lab).ok()?
                    }
                    TypeNode::PackFromPacks { positionals, labeled } => {
                        let pos = self.ty(child(positionals))?;
                        let lab = self.ty(child(labeled))?;
                        self.store.pack_from_packs(pos, lab).ok()?
                    }
                    TypeNode::CallableFromPacks {
                        positionals,
                        labeled,
                        return_type,
                    } => {
                        let pos = self.ty(child(positionals))?;
                        let lab = self.ty(child(labeled))?;
                        let ret = self.ty(child(return_type))?;
                        self.store.callable_from_packs(pos, lab, ret).ok()?
                    }
                    TypeNode::StaticApplication(application) => {
                        let definition = self.declaration(&application.definition)?;
                        let arguments = application
                            .arguments
                            .iter()
                            .map(|&arg| self.ty(child(arg)).map(telos_semantic::types::store::StaticArgument::Term))
                            .collect::<Option<Box<[_]>>>()?;
                        let result_kind = self.kind(pool, kind_node).unwrap_or(KindId::TYPE);
                        self.store.intern_with_kind(
                            TypeData::StaticApplication {
                                definition,
                                arguments,
                                result_kind,
                            },
                            result_kind,
                        )
                    }
                    TypeNode::Surface(ref row) | TypeNode::RecursiveSurface(ref row) => {
                        let is_recursive = matches!(form, TypeNode::RecursiveSurface(_));
                        let mut entries = Vec::with_capacity(row.entries.len());
                        for entry in row.entries.iter() {
                            let selector = telos_common::selector::Selector::try_decode_exact(&entry.selector).ok()?;
                            let mut arms = Vec::with_capacity(entry.arms.len());
                            for arm in entry.arms.iter() {
                                arms.push(telos_semantic::types::row::SurfaceRouteArm {
                                    signature: self.ty(child(arm.signature))?,
                                    is_final: arm.is_final,
                                    routable: arm.routable,
                                });
                            }
                            entries.push(telos_semantic::types::row::SurfaceRowEntry {
                                selector,
                                optional: entry.optional,
                                arms: arms.into_boxed_slice(),
                            });
                        }
                        let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
                        for rest in row.rest_entries.iter() {
                            let domain = telos_common::selector::SurfaceRestDomain::try_decode(&rest.pattern).ok()?;
                            let mut arms = Vec::with_capacity(rest.arms.len());
                            for arm in rest.arms.iter() {
                                arms.push(telos_semantic::types::row::SurfaceRouteArm {
                                    signature: self.ty(child(arm.signature))?,
                                    is_final: arm.is_final,
                                    routable: arm.routable,
                                });
                            }
                            rest_entries.push(telos_semantic::types::row::SurfaceRestEntry {
                                domain,
                                optional: rest.optional,
                                arms: arms.into_boxed_slice(),
                            });
                        }
                        let tail = match &row.tail {
                            telos_type_meta::type_node::SurfaceRowTailRef::Closed => telos_semantic::types::row::SurfaceRowTail::Closed,
                            telos_type_meta::type_node::SurfaceRowTailRef::Open => telos_semantic::types::row::SurfaceRowTail::Open,
                            telos_type_meta::type_node::SurfaceRowTailRef::Projection(proj) => {
                                telos_semantic::types::row::SurfaceRowTail::Projection(self.ty(child(*proj))?)
                            }
                            telos_type_meta::type_node::SurfaceRowTailRef::Parameter(_) => return None,
                        };
                        let row_data = telos_semantic::types::row::SurfaceRowData::new(entries, rest_entries, tail).ok()?;
                        if is_recursive {
                            let row_id = self.store.intern_surface_row(row_data);
                            self.store.recursive_surface(row_id)
                        } else {
                            self.store.surface(row_data)
                        }
                    }
                    TypeNode::SurfaceSelf(depth) => self.store.surface_self(depth),
                    TypeNode::ExactCase { variant, enum_type } => {
                        let variant = self.variant(&variant)?;
                        let enum_type = self.ty(child(enum_type))?;
                        self.store.exact_case_type(&variant, enum_type).ok()?
                    }
                    TypeNode::SelfType(self_ref) => {
                        if let Some(replacement) = self.self_replacement {
                            return Some(replacement);
                        }
                        if !self.preserve_symbolic_self {
                            return None;
                        }
                        let owner = self.declaration(&self_ref.owner)?;
                        let side = match self_ref.side {
                            telos_type_meta::identity::StableDispatchSide::Instance => DispatchSide::Instance,
                            telos_type_meta::identity::StableDispatchSide::Class => DispatchSide::Class,
                        };
                        let role = match self_ref.role {
                            telos_type_meta::type_node::SelfRoleRef::InstanceType => telos_semantic::types::parameter::SelfRole::InstanceType,
                            telos_type_meta::type_node::SelfRoleRef::ReceiverValue => telos_semantic::types::parameter::SelfRole::ReceiverValue,
                        };
                        self.store.self_type(telos_semantic::types::parameter::SelfTypeTerm { owner, side, role })
                    }
                    TypeNode::Existential { trait_application, associated } => {
                        let declaration = self.declaration(&trait_application.declaration)?;
                        let args = trait_application.arguments.iter().map(|&arg| self.ty(child(arg))).collect::<Option<Vec<_>>>()?;
                        let mut bindings = Vec::with_capacity(associated.len());
                        for binding in associated {
                            let requirement = self.associated_type_requirement(&binding.requirement)?;
                            bindings.push((requirement, self.ty(child(binding.ty))?));
                        }
                        self.store.existential(telos_semantic::traits::TraitRef::new(declaration, args), bindings)
                    }
                    TypeNode::AssociatedProjection {
                        subject,
                        trait_application,
                        requirement,
                    } => {
                        let subject = self.ty(child(subject))?;
                        let trait_decl = self.declaration(&trait_application.declaration)?;
                        let trait_args = trait_application.arguments.iter().map(|&arg| self.ty(child(arg))).collect::<Option<Vec<_>>>()?;
                        let trait_ref = telos_semantic::traits::TraitRef::new(trait_decl, trait_args);
                        let req_id = self.associated_type_requirement(&requirement)?;
                        self.store.associated_projection(subject, trait_ref, req_id)
                    }
                    TypeNode::TypeMemberProjection(proj) if proj.arguments.is_empty() => {
                        let subject = self.ty(child(proj.subject))?;
                        match &proj.selector {
                            TypeMemberSelectorRef::Named(name) if name.as_ref() == "Positionals" => self.store.project_positionals(subject).ok()?,
                            TypeMemberSelectorRef::Named(name) if name.as_ref() == "Labeled" => self.store.project_labeled(subject).ok()?,
                            TypeMemberSelectorRef::Named(name) if name.as_ref() == "Surface" => self.store.type_member_projection(
                                telos_semantic::types::type_member::TypeLevelProjection {
                                    subject: telos_semantic::types::type_member::ProjectionSubject::Type(subject),
                                    selector: telos_semantic::types::type_member::TypeMemberSelector::named("Surface"),
                                    arguments: Box::new([]),
                                    source_declaration: None,
                                    viewer: None,
                                },
                                KindId::TYPE,
                            ),
                            _ => return None,
                        }
                    }
                    TypeNode::TypeLambda(_) | TypeNode::TypeMemberProjection(_) => return None,
                })
            }
            RuntimeTypeRef::Overlay(id) => match self.context.overlay.type_node(id)?.clone() {
                RuntimeOverlayTypeNode::Nominal { class } => {
                    let stable = self.registry.declaration_for_nominal(class)?;
                    let declaration = self.declaration(stable)?;
                    let kind = crate::typing::inspect::declaration_record_for_class(self.registry, class)
                        .and_then(|(pool, record)| self.kind(pool, record.kind))
                        .unwrap_or(KindId::TYPE);
                    Some(self.store.nominal_form(declaration, kind))
                }
                RuntimeOverlayTypeNode::ExactCase { variant, enum_type } => {
                    let variant = self.variant(&variant)?;
                    let enum_type = self.ty(enum_type)?;
                    self.store.exact_case_type(&variant, enum_type).ok()
                }
                RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                    let origin = self.ty(origin)?;
                    let arguments = arguments
                        .iter()
                        .map(|argument| self.overlay_static_arg(argument))
                        .collect::<Option<Box<[_]>>>()?;
                    Some(self.store.intern_with_kind(TypeData::Applied { origin, arguments }, KindId::TYPE))
                }
                RuntimeOverlayTypeNode::Union(members) => {
                    let members = members.iter().map(|member| self.ty(*member)).collect::<Option<Vec<_>>>()?;
                    Some(self.store.union(&members))
                }
                RuntimeOverlayTypeNode::Intersection(members) => {
                    let members = members.iter().map(|member| self.ty(*member)).collect::<Option<Vec<_>>>()?;
                    Some(self.store.intersection(&members))
                }
                RuntimeOverlayTypeNode::Tuple(elements) => {
                    let elements = elements
                        .iter()
                        .map(|element| {
                            Some(TupleTypeElement {
                                label: element.label.clone(),
                                ty: self.ty(element.ty)?,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    self.store.try_tuple(elements).ok()
                }
                RuntimeOverlayTypeNode::OpenTuple {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    let elements = elements
                        .iter()
                        .map(|element| {
                            Some(TupleTypeElement {
                                label: element.label.clone(),
                                ty: self.ty(element.ty)?,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    let positional_remainder = match positional_remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => AnonymousTupleRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => AnonymousTupleRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => AnonymousTupleRemainder::Typed(self.ty(ty)?),
                    };
                    let labeled_remainder = match labeled_remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => AnonymousTupleRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => AnonymousTupleRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => AnonymousTupleRemainder::Typed(self.ty(ty)?),
                    };
                    self.store.try_open_tuple(elements, positional_remainder, labeled_remainder).ok()
                }
                RuntimeOverlayTypeNode::Pack(elements) => {
                    let elements = elements
                        .iter()
                        .map(|element| {
                            Some(TupleTypeElement {
                                label: element.label.clone(),
                                ty: self.ty(element.ty)?,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    self.store.pack(elements).ok()
                }
                RuntimeOverlayTypeNode::TypePack(elements) => {
                    let elements = elements.iter().map(|element| self.ty(*element)).collect::<Option<Box<[_]>>>()?;
                    self.store.type_pack(elements).ok()
                }
                RuntimeOverlayTypeNode::LabeledTypePack(elements) => {
                    let elements = elements
                        .iter()
                        .map(|element| {
                            Some(LabeledTypePackElement {
                                label: element.label.clone(),
                                element: self.ty(element.element)?,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    self.store.labeled_type_pack(elements).ok()
                }
                RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled } => {
                    let positionals = self.ty(positionals)?;
                    let labeled = self.ty(labeled)?;
                    self.store.complete_type_pack(positionals, labeled).ok()
                }
                RuntimeOverlayTypeNode::OpenPack {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    let elements = elements
                        .iter()
                        .map(|element| {
                            Some(TupleTypeElement {
                                label: element.label.clone(),
                                ty: self.ty(element.ty)?,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    let positional_remainder = match positional_remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => AnonymousTupleRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => AnonymousTupleRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => AnonymousTupleRemainder::Typed(self.ty(ty)?),
                    };
                    let labeled_remainder = match labeled_remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => AnonymousTupleRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => AnonymousTupleRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => AnonymousTupleRemainder::Typed(self.ty(ty)?),
                    };
                    self.store.open_pack(elements, positional_remainder, labeled_remainder).ok()
                }
                RuntimeOverlayTypeNode::Callable { parameters, return_type } => {
                    let parameters = parameters
                        .iter()
                        .map(|parameter| {
                            Some(CallableParameterType {
                                label: parameter.label.clone(),
                                ty: self.ty(parameter.ty)?,
                                rest: match parameter.exact_rest_mode()? {
                                    RestModeRef::None => telos_ast::ast::RestMode::None,
                                    RestModeRef::Positional => telos_ast::ast::RestMode::Positional,
                                    RestModeRef::Labeled => telos_ast::ast::RestMode::Labeled,
                                    RestModeRef::Complete => telos_ast::ast::RestMode::Complete,
                                    _ => return None,
                                },
                                rest_value: parameter.rest_value,
                            })
                        })
                        .collect::<Option<Box<[_]>>>()?;
                    let return_type = self.ty(return_type)?;
                    Some(self.store.callable(CallableType { parameters, return_type }))
                }
                RuntimeOverlayTypeNode::Record(fields) => {
                    let fields = fields
                        .iter()
                        .map(|field| {
                            Some(RecordRowField {
                                key: field.key.clone(),
                                ty: self.ty(field.ty)?,
                                presence: StructuralMemberPresence::Required,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?;
                    self.store.record_row_type_checked(fields, RecordRowTail::Closed).ok()
                }
                RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder } => {
                    let fields = fields
                        .iter()
                        .map(|field| {
                            Some(RecordRowField {
                                key: field.key.clone(),
                                ty: self.ty(field.ty)?,
                                presence: StructuralMemberPresence::Required,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?;
                    let tail = match remainder {
                        crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type } => {
                            let key_type = match key_type {
                                Some(k) => self.ty(k)?,
                                None => self.store.field_key_type_from_core(),
                            };
                            RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type })
                        }
                        crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type, value_type } => {
                            let key_type = match key_type {
                                Some(k) => self.ty(k)?,
                                None => self.store.field_key_type_from_core(),
                            };
                            let value_type = self.ty(value_type)?;
                            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type })
                        }
                    };
                    self.store.record_row_type_checked(fields, tail).ok()
                }
                RuntimeOverlayTypeNode::Special(name) if &*name == "Any" => Some(self.store.any()),
                RuntimeOverlayTypeNode::Special(name) if &*name == "Never" => Some(self.store.never()),
                RuntimeOverlayTypeNode::Special(name) if &*name == "Unit" => Some(self.store.unit()),
                RuntimeOverlayTypeNode::SelfType(_) => self.self_replacement,
                RuntimeOverlayTypeNode::Surface(row) => {
                    let mut entries = Vec::with_capacity(row.entries.len());
                    for entry in row.entries.iter() {
                        let selector = telos_common::selector::Selector::try_decode_exact(&entry.selector).ok()?;
                        let mut arms = Vec::with_capacity(entry.arms.len());
                        for arm in entry.arms.iter() {
                            arms.push(telos_semantic::types::row::SurfaceRouteArm {
                                signature: self.ty(arm.signature)?,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        entries.push(telos_semantic::types::row::SurfaceRowEntry {
                            selector,
                            optional: entry.optional,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                    let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
                    for rest in row.rest_entries.iter() {
                        let domain = rest.domain.clone();
                        let mut arms = Vec::with_capacity(rest.arms.len());
                        for arm in rest.arms.iter() {
                            arms.push(telos_semantic::types::row::SurfaceRouteArm {
                                signature: self.ty(arm.signature)?,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        rest_entries.push(telos_semantic::types::row::SurfaceRestEntry {
                            domain,
                            optional: rest.optional,
                            arms: arms.into_boxed_slice(),
                        });
                    }
                    let tail = if row.closed {
                        telos_semantic::types::row::SurfaceRowTail::Closed
                    } else {
                        telos_semantic::types::row::SurfaceRowTail::Open
                    };
                    let row_data = telos_semantic::types::row::SurfaceRowData::new(entries, rest_entries, tail).ok()?;
                    if row.is_recursive {
                        let row_id = self.store.intern_surface_row(row_data);
                        Some(self.store.recursive_surface(row_id))
                    } else {
                        Some(self.store.surface(row_data))
                    }
                }
                RuntimeOverlayTypeNode::SurfaceSelf(depth) => Some(self.store.surface_self(depth)),
                RuntimeOverlayTypeNode::Special(_)
                | RuntimeOverlayTypeNode::TypeLambda { .. }
                | RuntimeOverlayTypeNode::CallKey(_)
                | RuntimeOverlayTypeNode::SurfaceOf(_) => None,
            },
        })();
        self.active_types.remove(&ty);
        if let Some(id) = result {
            self.memo.insert(ty, id);
            self.reverse_memo.entry(id).or_insert(ty);
        }
        result
    }

    pub(crate) fn stable_parameter(&self, param_id: TypeParameterId) -> Option<StableTypeParameterRef> {
        if let Some(found) = self.reverse_parameters.get(&param_id) {
            return Some(found.clone());
        }
        let param_data = self.store.type_parameter(param_id);
        let owner = match &param_data.owner {
            TypeParameterOwner::Declaration(decl) => StableTypeParameterOwnerRef::Declaration(self.stable_declaration(decl)?),
            TypeParameterOwner::Callable(callable) => {
                let stable_module = |module: &ModuleId| {
                    self.registry
                        .stable_module_identity(module)
                        .cloned()
                        .unwrap_or_else(|| telos_semantic::metadata::stable_identity::to_stable_module(module))
                };
                let owner = match &callable.owner {
                    CallableOwnerId::Declaration(decl) => StableCallableOwnerRef::Declaration(self.stable_declaration(decl)?),
                    CallableOwnerId::Variant(var) => StableCallableOwnerRef::Variant(StableVariantRef {
                        owner: self.stable_declaration(&var.owner)?,
                        selector: var.selector.encode().into_boxed_str(),
                    }),
                    CallableOwnerId::Conformance(imp) => StableCallableOwnerRef::Conformance(StableImplRef {
                        module: stable_module(&imp.module),
                        local_id: imp.local.0,
                    }),
                };
                StableTypeParameterOwnerRef::Callable(StableCallableRef {
                    owner,
                    selector: telos_semantic::identity::encode_source_callable_selector(&callable.selector, callable.local).into_boxed_str(),
                    side: match callable.side {
                        DispatchSide::Instance => telos_type_meta::identity::StableDispatchSide::Instance,
                        DispatchSide::Class => telos_type_meta::identity::StableDispatchSide::Class,
                    },
                })
            }
            TypeParameterOwner::Impl(imp) => {
                let module = self
                    .registry
                    .stable_module_identity(&imp.module)
                    .cloned()
                    .unwrap_or_else(|| telos_semantic::metadata::stable_identity::to_stable_module(&imp.module));
                StableTypeParameterOwnerRef::Impl(StableImplRef { module, local_id: imp.local.0 })
            }
        };
        Some(StableTypeParameterRef {
            owner,
            index: param_data.index,
        })
    }

    pub(crate) fn to_runtime_type_ref<S: RuntimeTypeOverlaySink>(&self, overlay: &mut S, id: TypeId) -> Option<RuntimeTypeRef> {
        self.to_runtime_type_ref_depth(overlay, id, 0)
    }

    fn to_runtime_type_ref_depth<S: RuntimeTypeOverlaySink>(&self, overlay: &mut S, id: TypeId, depth: usize) -> Option<RuntimeTypeRef> {
        if depth > 64 {
            return None;
        }
        if let Some(&known) = self.reverse_memo.get(&id).or_else(|| self.baseline.and_then(|b| b.reverse_memo.get(&id))) {
            return Some(known);
        }
        match self.store.get(id).clone() {
            TypeData::Never => Some(overlay.type_ref(RuntimeOverlayTypeNode::Special("Never".into()))),
            TypeData::Unit => Some(overlay.type_ref(RuntimeOverlayTypeNode::Special("Unit".into()))),
            TypeData::Any => Some(overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()))),
            TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => {
                let stable = self.stable_declaration(&declaration)?;
                if let Some(&node) = self.declaration_type_nodes.get(&stable) {
                    return Some(node);
                }
                let class = self.registry.resolve_nominal(&stable)?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class }))
            }
            TypeData::ExactCase { variant, enum_type } => {
                let variant = self.store.variant_identity(variant);
                let owner = self.stable_declaration(&variant.owner)?;
                let enum_type = self.to_runtime_type_ref_depth(overlay, enum_type, depth + 1)?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::ExactCase {
                    variant: StableVariantRef {
                        owner,
                        selector: variant.selector.encode().into(),
                    },
                    enum_type,
                }))
            }
            TypeData::Applied { origin, arguments } => {
                let origin = self.to_runtime_type_ref_depth(overlay, origin, depth + 1)?;
                let mut runtime_args = Vec::with_capacity(arguments.len());
                for arg in arguments.iter() {
                    match arg {
                        StaticArgument::Term(ty) => {
                            runtime_args.push(RuntimeStaticArgument::Term(self.to_runtime_type_ref_depth(overlay, *ty, depth + 1)?));
                        }
                        StaticArgument::DynamicType => runtime_args.push(RuntimeStaticArgument::DynamicType),
                        StaticArgument::RecordRow(row_id) => {
                            let row = self.store.record_row(*row_id).clone();
                            let tail = match row.tail {
                                RecordRowTail::Closed => None,
                                RecordRowTail::Parameter(param) => Some(self.stable_parameter(param)?),
                                RecordRowTail::Anonymous(_) | RecordRowTail::Projection(_) => return None,
                            };
                            let fields = row
                                .fields
                                .iter()
                                .map(|field| {
                                    Some(RuntimeRecordField {
                                        key: field.key.clone(),
                                        ty: self.to_runtime_type_ref_depth(overlay, field.ty, depth + 1)?,
                                    })
                                })
                                .collect::<Option<Box<[_]>>>()?;
                            runtime_args.push(RuntimeStaticArgument::RecordRow(RuntimeRecordRow { fields, tail }));
                        }
                        StaticArgument::Value(value) => {
                            let (pool, node) = self.runtime_static_value_ref(*value)?;
                            runtime_args.push(RuntimeStaticArgument::Value { pool, node });
                        }
                    }
                }
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                    origin,
                    arguments: runtime_args.into_boxed_slice(),
                }))
            }
            TypeData::Union(members) => {
                let members = members
                    .iter()
                    .map(|member| self.to_runtime_type_ref_depth(overlay, *member, depth + 1))
                    .collect::<Option<Box<[_]>>>()?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Union(members)))
            }
            TypeData::Intersection(members) => {
                let members = members
                    .iter()
                    .map(|member| self.to_runtime_type_ref_depth(overlay, *member, depth + 1))
                    .collect::<Option<Box<[_]>>>()?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Intersection(members)))
            }
            TypeData::Tuple(tuple) => {
                let elements = tuple
                    .elements
                    .iter()
                    .map(|el| {
                        Some(RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: self.to_runtime_type_ref_depth(overlay, el.ty, depth + 1)?,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                if tuple.is_closed() {
                    if elements.is_empty() {
                        return Some(overlay.type_ref(RuntimeOverlayTypeNode::Special("Unit".into())));
                    }
                    return Some(overlay.type_ref(RuntimeOverlayTypeNode::Tuple(elements)));
                }
                use crate::typing::overlay::RuntimePackRemainder as R;
                let mut remainder = |tail| match tail {
                    AnonymousTupleRemainder::None => Some(R::None),
                    AnonymousTupleRemainder::Unconstrained => Some(R::Unconstrained),
                    AnonymousTupleRemainder::Typed(ty) => Some(R::Typed(self.to_runtime_type_ref_depth(overlay, ty, depth + 1)?)),
                };
                let positional_remainder = remainder(tuple.positional_remainder)?;
                let labeled_remainder = remainder(tuple.labeled_remainder)?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                }))
            }
            TypeData::TypePack(elements) => {
                let elements = elements
                    .iter()
                    .map(|element| self.to_runtime_type_ref_depth(overlay, *element, depth + 1))
                    .collect::<Option<Box<[_]>>>()?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::TypePack(elements)))
            }
            TypeData::LabeledTypePack(elements) => {
                let elements = elements
                    .iter()
                    .map(|element| {
                        Some(crate::typing::overlay::RuntimeLabeledTypePackElement {
                            label: element.label.clone(),
                            element: self.to_runtime_type_ref_depth(overlay, element.element, depth + 1)?,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::LabeledTypePack(elements)))
            }
            TypeData::CompleteTypePack { positionals, labeled } => {
                let positionals = self.to_runtime_type_ref_depth(overlay, positionals, depth + 1)?;
                let labeled = self.to_runtime_type_ref_depth(overlay, labeled, depth + 1)?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled }))
            }
            TypeData::Pack(pack) => {
                if !pack.is_closed() {
                    return None;
                }
                let elements = pack
                    .elements
                    .iter()
                    .map(|el| {
                        Some(RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: self.to_runtime_type_ref_depth(overlay, el.ty, depth + 1)?,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Pack(elements)))
            }
            TypeData::Record(row_id) => {
                let row = self.store.record_row(row_id).clone();
                let tail = match row.tail {
                    RecordRowTail::Closed => None,
                    RecordRowTail::Parameter(param) => Some(self.stable_parameter(param)?),
                    RecordRowTail::Anonymous(_) | RecordRowTail::Projection(_) => return None,
                };
                let fields = row
                    .fields
                    .iter()
                    .map(|field| {
                        Some(RuntimeRecordField {
                            key: field.key.clone(),
                            ty: self.to_runtime_type_ref_depth(overlay, field.ty, depth + 1)?,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                if tail.is_some() {
                    return None;
                }
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Record(fields)))
            }
            TypeData::Callable(callable) => {
                let parameters = callable
                    .parameters
                    .iter()
                    .map(|param| {
                        let rest = !matches!(param.rest, telos_ast::ast::RestMode::None);
                        Some(RuntimeCallableParameter {
                            label: param.label.clone(),
                            ty: self.to_runtime_type_ref_depth(overlay, param.ty, depth + 1)?,
                            rest,
                            rest_mode: match param.rest {
                                telos_ast::ast::RestMode::None => None,
                                telos_ast::ast::RestMode::Positional => Some(telos_type_meta::declaration::RestModeRef::Positional),
                                telos_ast::ast::RestMode::Labeled => Some(telos_type_meta::declaration::RestModeRef::Labeled),
                                telos_ast::ast::RestMode::Complete => Some(telos_type_meta::declaration::RestModeRef::Complete),
                            },
                            rest_value: param.rest_value,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                let return_type = self.to_runtime_type_ref_depth(overlay, callable.return_type, depth + 1)?;
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Callable { parameters, return_type }))
            }
            TypeData::Parameter(param_id) => {
                let stable = self.stable_parameter(param_id)?;
                self.parameter_type_nodes.get(&stable).copied()
            }
            _ => None,
        }
    }

    fn surface_rest_mode(rest: SurfaceRestMode) -> telos_ast::ast::RestMode {
        match rest {
            SurfaceRestMode::None => telos_ast::ast::RestMode::None,
            SurfaceRestMode::Positional => telos_ast::ast::RestMode::Positional,
            SurfaceRestMode::Labeled => telos_ast::ast::RestMode::Labeled,
            SurfaceRestMode::Complete => telos_ast::ast::RestMode::Complete,
        }
    }

    fn surface_arm_spec(&mut self, arm: &SurfaceArmSpec) -> Option<SurfaceRouteArm> {
        let mut parameters = Vec::with_capacity(arm.parameters.len());
        for param in arm.parameters.iter() {
            parameters.push(CallableParameterType {
                label: param.label.clone(),
                ty: self.surface_type_term(&param.ty)?,
                rest: Self::surface_rest_mode(param.rest),
                rest_value: param.rest_value,
            });
        }
        let return_type = self.surface_type_term(&arm.return_type)?;
        let signature = self.store.callable(CallableType {
            parameters: parameters.into_boxed_slice(),
            return_type,
        });
        Some(SurfaceRouteArm {
            signature,
            is_final: arm.is_final,
            routable: arm.routable,
        })
    }

    fn surface_row_spec(&mut self, spec: &SurfaceRowSpec) -> Option<TypeId> {
        let mut entries = Vec::with_capacity(spec.entries.len());
        for entry in spec.entries.iter() {
            let selector = Selector::try_decode_exact(&entry.selector).ok()?;
            let arms = entry.arms.iter().map(|arm| self.surface_arm_spec(arm)).collect::<Option<Box<[_]>>>()?;
            entries.push(SurfaceRowEntry {
                selector,
                optional: entry.optional,
                arms,
            });
        }
        let mut rest_entries = Vec::with_capacity(spec.rest_entries.len());
        for rest in spec.rest_entries.iter() {
            let arms = rest.arms.iter().map(|arm| self.surface_arm_spec(arm)).collect::<Option<Box<[_]>>>()?;
            rest_entries.push(SurfaceRestEntry {
                domain: rest.domain.clone(),
                optional: rest.optional,
                arms,
            });
        }
        let tail = if spec.closed { SurfaceRowTail::Closed } else { SurfaceRowTail::Open };
        let row = SurfaceRowData::new(entries, rest_entries, tail).ok()?;
        let row_id = self.store.intern_surface_row(row);
        if spec.is_recursive {
            Some(self.store.recursive_surface(row_id))
        } else {
            Some(self.store.surface_from_row(row_id))
        }
    }

    fn surface_tuple_remainder(&mut self, rem: &SurfaceTupleRemainderSpec) -> Option<AnonymousTupleRemainder> {
        match rem {
            SurfaceTupleRemainderSpec::None => Some(AnonymousTupleRemainder::None),
            SurfaceTupleRemainderSpec::Unconstrained => Some(AnonymousTupleRemainder::Unconstrained),
            SurfaceTupleRemainderSpec::Typed(ty) => Some(AnonymousTupleRemainder::Typed(self.surface_type_term(ty)?)),
        }
    }

    fn surface_record_spec(&mut self, spec: &SurfaceRecordSpec) -> Option<RecordRowId> {
        let fields = spec
            .fields
            .iter()
            .map(|field| {
                Some(RecordRowField {
                    key: field.key.clone(),
                    ty: self.surface_type_term(&field.ty)?,
                    presence: if field.optional {
                        StructuralMemberPresence::Optional
                    } else {
                        StructuralMemberPresence::Required
                    },
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let tail = match &spec.tail {
            SurfaceRecordTailSpec::Closed => RecordRowTail::Closed,
            SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                key_type: self.surface_type_term(key_type)?,
            }),
            SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: self.surface_type_term(key_type)?,
                value_type: self.surface_type_term(value_type)?,
            }),
        };
        self.store.record_row_checked(fields, tail).ok()
    }

    fn surface_static_value(&mut self, value: &SurfaceStaticValueSpec) -> Option<StaticValueRef> {
        match value {
            SurfaceStaticValueSpec::Unit => Some(self.value_store.intern_unit()),
            SurfaceStaticValueSpec::Bool(b) => Some(self.value_store.intern_bool(*b)),
            SurfaceStaticValueSpec::Char(c) => Some(self.value_store.intern_char(*c)),
            SurfaceStaticValueSpec::Int(i) => Some(self.value_store.intern_int(i.to_bigint())),
            SurfaceStaticValueSpec::FloatBits(bits) => Some(self.value_store.intern_float(StaticFloat::from_bits(*bits))),
            SurfaceStaticValueSpec::String(s) => Some(self.value_store.intern_string(s)),
            SurfaceStaticValueSpec::Symbol(s) => Some(self.value_store.intern_symbol(s)),
            SurfaceStaticValueSpec::SelectorPattern(encoded) => {
                let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(encoded).ok()?;
                Some(self.value_store.intern_selector_pattern(pattern))
            }
            SurfaceStaticValueSpec::Type(term) => {
                let ty = self.surface_type_term(term)?;
                if self.store.is_proper_type(ty) {
                    self.value_store.intern_type(ty, &self.store).ok()
                } else {
                    self.value_store.intern_static_term(ty, &self.store).ok()
                }
            }
            SurfaceStaticValueSpec::Tuple(elements) => {
                let elems = elements.iter().map(|e| self.surface_static_value(e)).collect::<Option<Vec<_>>>()?;
                self.value_store.intern_tuple(elems).ok()
            }
            SurfaceStaticValueSpec::Sequence { result_type, elements } => {
                let elems = elements.iter().map(|e| self.surface_static_value(e)).collect::<Option<Vec<_>>>()?;
                let res_ty = self.surface_type_term(result_type)?;
                self.value_store.intern_sequence(res_ty, elems, &self.store).ok()
            }
            SurfaceStaticValueSpec::Record(fields) => {
                let fields = fields
                    .iter()
                    .map(|(k, v)| Some((k.clone(), self.surface_static_value(v)?)))
                    .collect::<Option<Vec<_>>>()?;
                self.value_store.intern_record(fields).ok()
            }
            SurfaceStaticValueSpec::Data {
                declaration,
                result_type,
                components,
            } => {
                let decl = self.declaration(declaration)?;
                let constructor = DataConstructorId::new(decl.clone());
                let res_ty = self.surface_type_term(result_type)?;
                let comp_values = components
                    .iter()
                    .map(|(idx, val)| Some((DataComponentId::new(decl.clone(), *idx), self.surface_static_value(val)?)))
                    .collect::<Option<Vec<_>>>()?;
                self.value_store.intern_data_reconstructed(decl, constructor, res_ty, comp_values).ok()
            }
            SurfaceStaticValueSpec::Variant { variant, result_type, fields } => {
                let var_id = self.variant(variant)?;
                let res_ty = self.surface_type_term(result_type)?;
                let field_values = fields
                    .iter()
                    .map(|(idx, val)| Some((VariantFieldId::new(var_id.clone(), *idx), self.surface_static_value(val)?)))
                    .collect::<Option<Vec<_>>>()?;
                self.value_store.intern_variant_reconstructed(var_id, res_ty, field_values).ok()
            }
            SurfaceStaticValueSpec::Pack { positionals, labeled } => {
                let pos = positionals.iter().map(|p| self.surface_static_value(p)).collect::<Option<Vec<_>>>()?;
                let lab = labeled
                    .iter()
                    .map(|(lbl, val)| {
                        let v = self.surface_static_value(val)?;
                        Some((self.value_store.intern_symbol_id(lbl), v))
                    })
                    .collect::<Option<Vec<_>>>()?;
                self.value_store.intern_pack(pos, lab).ok()
            }
        }
    }

    fn surface_static_arg(&mut self, argument: &SurfaceStaticArgument) -> Option<StaticArgument> {
        match argument {
            SurfaceStaticArgument::Term(term) => self.surface_type_term(term).map(StaticArgument::Term),
            SurfaceStaticArgument::RecordRow(row) => self.surface_record_spec(row).map(StaticArgument::RecordRow),
            SurfaceStaticArgument::Value(value) => {
                let val_ref = self.surface_static_value(value)?;
                self.store.value_argument(&self.value_store, val_ref).ok()
            }
        }
    }

    fn surface_type_term(&mut self, term: &SurfaceTypeTerm) -> Option<TypeId> {
        match term {
            SurfaceTypeTerm::Reified(recipe) => {
                let resolved = self.resolved_recipes?.get(recipe).copied()?;
                self.ty(resolved)
            }
            SurfaceTypeTerm::Surface(row) => self.surface_row_spec(row),
            SurfaceTypeTerm::RecursiveSelf(depth) => Some(self.store.surface_self(*depth)),
            SurfaceTypeTerm::Applied { origin, arguments } => {
                let origin = self.surface_type_term(origin)?;
                let arguments = arguments.iter().map(|arg| self.surface_static_arg(arg)).collect::<Option<Box<[_]>>>()?;
                Some(self.store.intern_with_kind(TypeData::Applied { origin, arguments }, KindId::TYPE))
            }
            SurfaceTypeTerm::ExactCase {
                declaration,
                selector,
                enum_type,
            } => {
                let owner = self.declaration(declaration)?;
                let sel = Selector::try_decode_exact(selector).ok()?;
                let enum_ty = self.surface_type_term(enum_type)?;
                self.store.exact_case_type(&VariantId::new(owner, sel), enum_ty).ok()
            }
            SurfaceTypeTerm::Union(members) => {
                let members = members.iter().map(|member| self.surface_type_term(member)).collect::<Option<Vec<_>>>()?;
                Some(self.store.union(&members))
            }
            SurfaceTypeTerm::Tuple {
                elements,
                positional_remainder,
                labeled_remainder,
            } => {
                let elements = elements
                    .iter()
                    .map(|element| {
                        Some(TupleTypeElement {
                            label: element.label.clone(),
                            ty: self.surface_type_term(&element.ty)?,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                let pos = self.surface_tuple_remainder(positional_remainder)?;
                let lab = self.surface_tuple_remainder(labeled_remainder)?;
                self.store.try_open_tuple(elements, pos, lab).ok()
            }
            SurfaceTypeTerm::Pack {
                elements,
                positional_remainder,
                labeled_remainder,
            } => {
                let elements = elements
                    .iter()
                    .map(|element| {
                        Some(TupleTypeElement {
                            label: element.label.clone(),
                            ty: self.surface_type_term(&element.ty)?,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                let pos = self.surface_tuple_remainder(positional_remainder)?;
                let lab = self.surface_tuple_remainder(labeled_remainder)?;
                self.store.open_pack(elements, pos, lab).ok()
            }
            SurfaceTypeTerm::Record(spec) => {
                let row_id = self.surface_record_spec(spec)?;
                Some(self.store.intern_with_kind(TypeData::Record(row_id), KindId::TYPE))
            }
            SurfaceTypeTerm::Callable { parameters, return_type } => {
                let parameters = parameters
                    .iter()
                    .map(|parameter| {
                        Some(CallableParameterType {
                            label: parameter.label.clone(),
                            ty: self.surface_type_term(&parameter.ty)?,
                            rest: Self::surface_rest_mode(parameter.rest),
                            rest_value: parameter.rest_value,
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?;
                let return_type = self.surface_type_term(return_type)?;
                Some(self.store.callable(CallableType { parameters, return_type }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typing::LoadedSemanticMetadata;
    use crate::typing::overlay::{RuntimeRecordField, RuntimeRecordRow, RuntimeTupleElement};
    use std::sync::Arc;
    use telos_native_meta::UniverseKey;
    use telos_semantic::core_surface::universe_declaration;
    use telos_semantic::field_key::FieldKey;
    use telos_semantic::metadata::stable_identity::to_stable_declaration;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::declaration::{DeclarationTypeFlags, DeclarationTypeRecord, StaticDomainCaseRecord, StaticDomainDeclarationRecord};
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::header::*;
    use telos_type_meta::identity::{StableModuleRef, StableProjectRef, StableVariantFieldRef, StableVariantRef};
    use telos_type_meta::kind::{KindNodeEntry, StaticDomainRef};
    use telos_type_meta::scalar::StaticInt;
    use telos_type_meta::static_value::StaticValueNodeEntry;
    use telos_type_meta::type_node::{
        AnonymousRecordTypeRef, LabeledTypePackElementRef, OpenTupleTypeRef, PackTypeRef, RecordFieldRef, StaticConstructorRef, TupleElementRef, TypeNodeEntry,
        TypeNodeId,
    };

    #[test]
    fn tuple_runtime_conversion_preserves_open_lanes_and_admission() {
        use crate::typing::overlay::{RuntimePackRemainder as R, RuntimeTypingOverlay};
        let registry = RuntimeTypingRegistry::new();
        let context = TypingContextData::new(Box::new([]));
        let mut adapter = RuntimeTypes::new(&context, &registry);
        let any = adapter.store.any();
        let unit = adapter.store.unit();
        let open = adapter.store.open_tuple(
            Box::new([TupleTypeElement::labeled("z".into(), unit), TupleTypeElement::labeled("a".into(), any)]),
            AnonymousTupleRemainder::Typed(any),
            AnonymousTupleRemainder::Unconstrained,
        );
        let empty_open = adapter
            .store
            .open_tuple(Box::new([]), AnonymousTupleRemainder::Typed(any), AnonymousTupleRemainder::None);
        let unconstrained = adapter
            .store
            .open_tuple(Box::new([]), AnonymousTupleRemainder::Unconstrained, AnonymousTupleRemainder::None);
        let mut sink = RuntimeTypingOverlay::new();
        let open_ref = adapter.to_runtime_type_ref(&mut sink, open).expect("open Tuple reverse conversion");
        let empty_ref = adapter.to_runtime_type_ref(&mut sink, empty_open).unwrap();
        let unconstrained_ref = adapter.to_runtime_type_ref(&mut sink, unconstrained).unwrap();
        let unit_ref = adapter.to_runtime_type_ref(&mut sink, unit).unwrap();
        let RuntimeTypeRef::Overlay(id) = open_ref else { panic!("expected overlay") };
        let Some(RuntimeOverlayTypeNode::OpenTuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }) = sink.type_node(id)
        else {
            panic!("expected open Tuple")
        };
        assert_eq!(elements[0].label.as_deref(), Some("z"));
        assert_eq!(elements[1].label.as_deref(), Some("a"));
        assert!(matches!(positional_remainder, R::Typed(_)));
        assert_eq!(*labeled_remainder, R::Unconstrained);
        assert_ne!(empty_ref, unconstrained_ref);
        let mut context = TypingContextData::new(Box::new([]));
        context.overlay = sink;
        let heap = Heap::new();
        assert_eq!(subtype(&context, &registry, &heap, unit_ref, empty_ref), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, empty_ref, unit_ref), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, empty_ref, unconstrained_ref), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, unconstrained_ref, empty_ref), Some(true));
        let mut reverse = RuntimeTypes::new(&context, &registry);
        let imported = reverse.ty(open_ref).unwrap();
        let TypeData::Tuple(tuple) = reverse.store.get(imported) else {
            panic!("expected Tuple")
        };
        assert_eq!(tuple.elements[0].label.as_deref(), Some("z"));
        assert_eq!(tuple.elements[1].label.as_deref(), Some("a"));
        assert_eq!(tuple.positional_remainder, AnonymousTupleRemainder::Typed(reverse.store.any()));
        assert_eq!(tuple.labeled_remainder, AnonymousTupleRemainder::Unconstrained);
    }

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

    fn builtin_decl(name: &str) -> StableDeclarationRef {
        StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: Box::new(["test".into()]),
            },
            path: Box::new([name.into()]),
        }
    }

    struct BundleBuilder {
        kinds: Vec<KindNodeEntry>,
        types: Vec<TypeNodeEntry>,
        parameters: Vec<TypeParameterRecord>,
        declarations: Vec<DeclarationTypeRecord>,
        static_domains: Vec<StaticDomainDeclarationRecord>,
        static_values: Vec<StaticValueNodeEntry>,
    }

    impl BundleBuilder {
        fn new() -> Self {
            Self {
                kinds: vec![KindNodeEntry {
                    node: KindNode::Type,
                    structural_fingerprint: Fingerprint128::ZERO,
                }],
                types: Vec::new(),
                parameters: Vec::new(),
                declarations: Vec::new(),
                static_domains: Vec::new(),
                static_values: Vec::new(),
            }
        }

        fn kind(&mut self, node: KindNode) -> KindNodeId {
            let id = KindNodeId(self.kinds.len() as u32);
            self.kinds.push(KindNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn ty(&mut self, form: TypeNode) -> TypeNodeId {
            self.ty_with_kind(KindNodeId(0), form)
        }

        fn ty_with_kind(&mut self, kind: KindNodeId, form: TypeNode) -> TypeNodeId {
            let id = TypeNodeId(self.types.len() as u32);
            self.types.push(TypeNodeEntry {
                kind,
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn val(&mut self, node: StaticValueNode) -> StaticValueNodeId {
            let id = StaticValueNodeId(self.static_values.len() as u32);
            self.static_values.push(StaticValueNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn decl(&mut self, declaration: StableDeclarationRef, superclass_template: Option<TypeNodeId>) -> TypeNodeId {
            self.decl_with_kind(declaration, KindNodeId(0), superclass_template)
        }

        fn decl_with_kind(&mut self, declaration: StableDeclarationRef, kind: KindNodeId, superclass_template: Option<TypeNodeId>) -> TypeNodeId {
            let form = self.ty_with_kind(
                kind,
                TypeNode::Nominal {
                    declaration: declaration.clone(),
                },
            );
            self.declarations.push(DeclarationTypeRecord {
                declaration,
                form,
                kind,
                generic_signature: None,
                superclass_template,
                instance_callables: Box::new([]),
                class_callables: Box::new([]),
                instance_fields: Box::new([]),
                class_fields: Box::new([]),
                flags: DeclarationTypeFlags::default(),
                algebraic: None,
                source: None,
            });
            form
        }

        fn build(self) -> Arc<SemanticMetadataBundle> {
            Arc::new(SemanticMetadataBundle {
                header: test_header(),
                kinds: self.kinds.into_boxed_slice(),
                types: self.types.into_boxed_slice(),
                scoped_types: Box::new([]),
                parameters: self.parameters.into_boxed_slice(),
                generic_signatures: Box::new([]),
                declarations: self.declarations.into_boxed_slice(),
                static_domains: self.static_domains.into_boxed_slice(),
                static_values: self.static_values.into_boxed_slice(),
                static_constants: Box::new([]),
                static_definitions: Box::new([]),
                aliases: Box::new([]),
                callables: Box::new([]),
                fields: Box::new([]),
                module_roots: Box::new([]),
                runtime_roots: Box::new([]),
                occurrences: Box::new([]),
                extensions: Box::new([]),
            })
        }
    }

    #[test]
    fn superclass_template_and_variance_drive_generic_subtyping() {
        let mut b = BundleBuilder::new();
        let animal_decl = builtin_decl("Animal");
        let cat_decl = builtin_decl("Cat");
        let cov_box_decl = builtin_decl("CovBox");
        let inv_box_decl = builtin_decl("InvBox");
        let child_box_decl = builtin_decl("ChildBox");

        let type_classifier = b.ty(TypeNode::TypeForm(KindNodeId(0)));
        let unary_kind = b.kind(KindNode::Arrow {
            parameters: Box::new([telos_type_meta::kind::ParameterNode {
                mode: BinderModeRef::Single,
                element: type_classifier,
            }]),
            result: type_classifier,
        });

        let animal = b.decl(animal_decl.clone(), None);
        let cat = b.decl(cat_decl, Some(animal));
        let cov_box = b.decl_with_kind(cov_box_decl.clone(), unary_kind, None);
        let inv_box = b.decl_with_kind(inv_box_decl.clone(), unary_kind, None);

        let child_param_ref = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(child_box_decl.clone()),
            index: 0,
        };
        b.parameters.push(TypeParameterRecord {
            id: StableTypeParameterRef {
                owner: StableTypeParameterOwnerRef::Declaration(cov_box_decl),
                index: 0,
            },
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Covariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });
        b.parameters.push(TypeParameterRecord {
            id: StableTypeParameterRef {
                owner: StableTypeParameterOwnerRef::Declaration(inv_box_decl),
                index: 0,
            },
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Invariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });
        b.parameters.push(TypeParameterRecord {
            id: child_param_ref.clone(),
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Covariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });

        let child_t = b.ty(TypeNode::Parameter(child_param_ref));
        let child_super = b.ty(TypeNode::Applied {
            origin: cov_box,
            arguments: Box::new([StaticArgumentRef::Term(child_t)]),
        });
        let child_box = b.decl_with_kind(child_box_decl, unary_kind, Some(child_super));

        let child_cat = b.ty(TypeNode::Applied {
            origin: child_box,
            arguments: Box::new([StaticArgumentRef::Term(cat)]),
        });
        let cov_cat = b.ty(TypeNode::Applied {
            origin: cov_box,
            arguments: Box::new([StaticArgumentRef::Term(cat)]),
        });
        let cov_animal = b.ty(TypeNode::Applied {
            origin: cov_box,
            arguments: Box::new([StaticArgumentRef::Term(animal)]),
        });
        let inv_cat = b.ty(TypeNode::Applied {
            origin: inv_box,
            arguments: Box::new([StaticArgumentRef::Term(cat)]),
        });
        let inv_animal = b.ty(TypeNode::Applied {
            origin: inv_box,
            arguments: Box::new([StaticArgumentRef::Term(animal)]),
        });

        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let context = TypingContextData::new(Box::new([]));
        let heap = Heap::new();

        let r = |node| RuntimeTypeRef::Base { pool, node };
        let baseline = RuntimeMetadataHierarchy::get(&context, &registry);
        let mut adapter = RuntimeTypes::from_metadata_hierarchy(&context, &registry, baseline);
        let receiver = adapter.ty(r(child_cat)).unwrap();
        let projected = telos_semantic::types::specialization::project_direct_supertype(&mut adapter.store, &baseline.hierarchy, receiver).unwrap();
        let expected = adapter.ty(r(cov_cat)).unwrap();
        assert_eq!(projected, expected);
        assert_eq!(subtype(&context, &registry, &heap, r(cat), r(animal)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(child_cat), r(cov_animal)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(cov_cat), r(cov_animal)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(cov_animal), r(cov_cat)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(cov_cat), r(inv_animal)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(inv_cat), r(inv_animal)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(inv_cat), r(inv_cat)), Some(true));

        // Neither covariance nor invariant rejection may be lost by sharing
        // the parameter prefix, including when an applied supertype projects
        // a generic owner. Compare both orientations and reflexivity.
        let forms = [animal, cat, child_cat, cov_cat, cov_animal, inv_cat, inv_animal];
        for left in forms {
            for right in forms {
                assert_eq!(
                    subtype_with_parameter_prefix(&context, &registry, &heap, r(left), r(right)),
                    subtype(&context, &registry, &heap, r(left), r(right)),
                    "parameter prefix changes generic subtype decision: {left:?} <: {right:?}",
                );
                assert_eq!(
                    subtype_with_hierarchy_prefix(&context, &registry, &heap, r(left), r(right)),
                    subtype(&context, &registry, &heap, r(left), r(right)),
                    "hierarchy prefix changes generic subtype decision: {left:?} <: {right:?}",
                );
            }
        }
        let prefix = registry.relation_parameter_prefix.get().unwrap().as_ref().unwrap();
        assert_eq!(prefix.parameter_memo.len(), 3);
    }

    #[test]
    fn relation_parameter_prefix_observes_live_edges_and_publications() {
        let mut b = BundleBuilder::new();
        let parent = builtin_decl("PrefixParent");
        let alternate = builtin_decl("PrefixAlternate");
        let child = builtin_decl("PrefixChild");
        let parent_type = b.decl(parent.clone(), None);
        let alternate_type = b.decl(alternate.clone(), None);
        let child_type = b.decl(child.clone(), None);
        b.parameters.push(TypeParameterRecord {
            id: StableTypeParameterRef {
                owner: StableTypeParameterOwnerRef::Declaration(builtin_decl("PrefixUnrelated")),
                index: 0,
            },
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Covariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let mut context = TypingContextData::new(Box::new([]));
        let mut heap = Heap::new();
        let p = heap.alloc_class(crate::heap::ClassObject::bare("PrefixParent"));
        let a = heap.alloc_class(crate::heap::ClassObject::bare("PrefixAlternate"));
        let c = heap.alloc_class(crate::heap::ClassObject::bare("PrefixChild"));
        heap.class_mut(c).set_superclass(Some(p));
        registry.register_nominal_binding(parent.clone(), p);
        registry.register_nominal_binding(alternate, a);
        registry.register_nominal_binding(child.clone(), c);
        let r = |node| RuntimeTypeRef::Base { pool, node };
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(parent_type)),
            Some(true)
        );
        let first = registry.relation_parameter_prefix.get().unwrap().as_ref().unwrap().clone();
        heap.class_mut(c).set_superclass(Some(a));
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(parent_type)),
            Some(false)
        );
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(alternate_type)),
            Some(true)
        );
        assert!(std::sync::Arc::ptr_eq(
            &first,
            registry.relation_parameter_prefix.get().unwrap().as_ref().unwrap()
        ));
        // A query-local unknown must not become a negative cached proof.
        let unknown = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Unrepresented".into()));
        assert_eq!(subtype_with_parameter_prefix(&context, &registry, &heap, unknown, r(parent_type)), None);
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(alternate_type)),
            Some(true)
        );
        registry.register_nominal_binding(child, c);
        assert!(registry.relation_parameter_prefix.get().is_none());
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(alternate_type)),
            Some(true)
        );
        registry.register_module_identity(
            telos_semantic::metadata::stable_identity::from_stable_module(&parent.module).unwrap(),
            parent.module.clone(),
        );
        assert!(registry.relation_parameter_prefix.get().is_none());
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(alternate_type)),
            Some(true)
        );
        let mut extra = BundleBuilder::new();
        extra.decl(builtin_decl("NewPool"), None);
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), extra.build()));
        assert!(registry.relation_parameter_prefix.get().is_none());
        assert_eq!(
            subtype_with_parameter_prefix(&context, &registry, &heap, r(child_type), r(alternate_type)),
            Some(true)
        );
    }

    #[test]
    fn relation_parameter_prefix_preserves_value_lineage_and_query_isolation() {
        let mut b = BundleBuilder::new();
        let owner = builtin_decl("ValueKindOwner");
        let int = b.decl(to_stable_declaration(&universe_declaration(UniverseKey::Int)), None);
        let v = b.val(StaticValueNode::Int(StaticInt::Small(3)));
        let exact = b.ty(TypeNode::Exact(v));
        let dependent_kind = b.kind(KindNode::Row { field: exact });
        let param = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner),
            index: 0,
        };
        b.parameters.push(TypeParameterRecord {
            id: param.clone(),
            name: "R".into(),
            kind: dependent_kind,
            variance: VarianceRef::Invariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });
        let r_type = b.ty(TypeNode::Parameter(param));
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let context = TypingContextData::new(Box::new([]));
        let heap = Heap::new();
        let r = |node| RuntimeTypeRef::Base { pool, node };
        let prefix = RuntimeRelationParameterPrefix::capture(RuntimeTypes::new(&context, &registry)).expect("metadata-only prefix");
        assert!(!prefix.value_memo.is_empty());
        let mut first = prefix.fork(&context, &registry);
        let mut second = prefix.fork(&context, &registry);
        assert_ne!(first.store.id(), second.store.id());
        let original = prefix.value_memo[&(pool, v)];
        let v1 = first.static_value(pool, v).unwrap();
        let v2 = second.static_value(pool, v).unwrap();
        assert_ne!(v1.store_id(), original.store_id());
        assert_ne!(v1.store_id(), v2.store_id());
        assert_eq!(first.value_store.get(v1).unwrap(), prefix.value_store.get(original).unwrap());
        assert_eq!(second.value_store.get(v2).unwrap(), prefix.value_store.get(original).unwrap());
        let initial = prefix.value_store.value_count();
        first.value_store.intern_int(987654);
        assert_eq!(prefix.value_store.value_count(), initial);
        assert_eq!(second.value_store.value_count(), initial);
        assert_eq!(first.value_store.value_count(), initial + 1);
        for (left, right) in [(exact, int), (exact, exact), (r_type, r_type), (int, exact)] {
            assert_eq!(
                subtype_with_parameter_prefix(&context, &registry, &heap, r(left), r(right)),
                subtype(&context, &registry, &heap, r(left), r(right))
            );
        }
    }

    #[cfg(not(feature = "runtime-counters"))]
    #[test]
    #[ignore = "informational debug-only timing pilot; run explicitly"]
    fn relation_parameter_prefix_scaling_pilot() {
        use std::hint::black_box;
        use std::time::Instant;
        // Many unrelated metadata parameters, but one nonidentical query.
        // Timing is an informational debug-only pilot; no timing threshold
        // is a semantic test requirement.
        for unrelated in [0, 128, 1024] {
            let mut b = BundleBuilder::new();
            let animal = b.decl(builtin_decl("PilotAnimal"), None);
            let cat = b.decl(builtin_decl("PilotCat"), Some(animal));
            for index in 0..unrelated {
                let owner = builtin_decl(&format!("Unrelated{index}"));
                b.parameters.push(TypeParameterRecord {
                    id: StableTypeParameterRef {
                        owner: StableTypeParameterOwnerRef::Declaration(owner),
                        index: 0,
                    },
                    name: "T".into(),
                    kind: KindNodeId(0),
                    variance: VarianceRef::Covariant,
                    mode: GenericParameterModeRef::Single,
                    source: None,
                });
            }
            let mut registry = RuntimeTypingRegistry::new();
            let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
            let context = TypingContextData::new(Box::new([]));
            let heap = Heap::new();
            let r = |node| RuntimeTypeRef::Base { pool, node };
            let start = Instant::now();
            assert_eq!(subtype_with_parameter_prefix(&context, &registry, &heap, r(cat), r(animal)), Some(true));
            let cold_ns = start.elapsed().as_nanos();
            assert_eq!(registry.relation_parameter_prefix.get().is_some(), unrelated != 0);
            let mut eager = Vec::new();
            let mut prefix = Vec::new();
            let run = |use_prefix: bool| {
                let start = Instant::now();
                for _ in 0..32 {
                    let outcome = if use_prefix {
                        subtype_with_parameter_prefix(&context, &registry, &heap, black_box(r(cat)), black_box(r(animal)))
                    } else {
                        subtype(&context, &registry, &heap, black_box(r(cat)), black_box(r(animal)))
                    };
                    assert_eq!(black_box(outcome), Some(true));
                }
                start.elapsed().as_nanos()
            };
            for i in 0..5 {
                if i % 2 == 0 {
                    eager.push(run(false));
                    prefix.push(run(true));
                } else {
                    prefix.push(run(true));
                    eager.push(run(false));
                }
            }
            eprintln!("PREFIX_PILOT unrelated={unrelated} queries=32 cold_ns={cold_ns} eager_ns={eager:?} prefix_ns={prefix:?}");
        }
    }

    #[test]
    fn relation_hierarchy_prefix_preserves_ordered_duplicate_contributions() {
        let mut b = BundleBuilder::new();
        let parent = builtin_decl("OrderedParent");
        let alternate = builtin_decl("OrderedAlternate");
        let child = builtin_decl("OrderedChild");
        let mut alias = child.clone();
        alias.module.path = Box::new(["ordered_alias".into()]);
        let parent_type = b.decl(parent.clone(), None);
        let alternate_type = b.decl(alternate.clone(), None);
        let child_type = b.decl(child.clone(), Some(parent_type));
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let mut later = BundleBuilder::new();
        let later_parent = later.decl(alternate.clone(), None);
        later.decl(alias.clone(), Some(later_parent));
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), later.build()));
        // Distinct stable declarations can resolve to one semantic owner.
        let module = from_stable_module(&child.module).unwrap();
        registry.register_module_identity(module, alias.module.clone());
        let context = TypingContextData::new(Box::new([]));
        let mut heap = Heap::new();
        let p = heap.alloc_class(crate::heap::ClassObject::bare("OrderedParent"));
        let a = heap.alloc_class(crate::heap::ClassObject::bare("OrderedAlternate"));
        let c = heap.alloc_class(crate::heap::ClassObject::bare("OrderedChild"));
        let d = heap.alloc_class(crate::heap::ClassObject::bare("OrderedAlias"));
        registry.register_nominal_binding(parent.clone(), p);
        registry.register_nominal_binding(alternate.clone(), a);
        registry.register_nominal_binding(child.clone(), c);
        registry.register_nominal_binding(alias.clone(), d);
        heap.class_mut(d).set_superclass(Some(a));
        let r = |node| RuntimeTypeRef::Base { pool, node };
        let compare = |registry: &RuntimeTypingRegistry, heap: &Heap| {
            let mut eager = RuntimeTypes::new(&context, registry);
            let (old, _) = build_hierarchy(&mut eager, heap);
            let prefix = registry
                .relation_hierarchy_prefix
                .get_or_init(|| RuntimeRelationHierarchyPrefix::build(RuntimeTypes::new(&context, registry)).map(std::sync::Arc::new))
                .as_ref()
                .unwrap();
            let view = OrderedRelationHierarchy { prefix, registry, heap };
            for node in [&parent, &alternate, &child] {
                let decl = eager.declaration(node).unwrap();
                assert_eq!(view.superclass(&decl), old.superclass(&decl));
                assert_eq!(view.supertype_template(&decl), old.supertype_template(&decl));
                for target in [&parent, &alternate, &child] {
                    let target = eager.declaration(target).unwrap();
                    assert_eq!(view.is_subclass(&decl, &target), old.is_subclass(&decl, &target));
                }
            }
            for left in [parent_type, alternate_type, child_type] {
                for right in [parent_type, alternate_type, child_type] {
                    assert_eq!(
                        subtype_with_hierarchy_prefix(&context, registry, heap, r(left), r(right)),
                        subtype(&context, registry, heap, r(left), r(right))
                    );
                }
            }
            view.superclass(&eager.declaration(&child).unwrap()).cloned()
        };
        let parent_id = RuntimeTypes::declaration_identity(&registry, &parent).unwrap();
        let alternate_id = RuntimeTypes::declaration_identity(&registry, &alternate).unwrap();
        assert_eq!(compare(&registry, &heap), Some(parent_id.clone()));
        let retained = registry.relation_hierarchy_prefix.get().unwrap().as_ref().unwrap().clone();
        heap.class_mut(c).set_superclass(Some(a));
        assert_eq!(compare(&registry, &heap), Some(alternate_id));
        assert!(std::sync::Arc::ptr_eq(
            &retained,
            registry.relation_hierarchy_prefix.get().unwrap().as_ref().unwrap()
        ));
        let opaque = heap.alloc_class(crate::heap::ClassObject::bare("Opaque"));
        heap.class_mut(c).set_superclass(Some(opaque));
        assert_eq!(compare(&registry, &heap), Some(parent_id));
        let foreign = builtin_decl("ForeignWithoutMetadata");
        registry.register_nominal_binding(foreign.clone(), opaque);
        assert!(registry.relation_hierarchy_prefix.get().is_none());
        let foreign_id = RuntimeTypes::declaration_identity(&registry, &foreign).unwrap();
        assert_eq!(compare(&registry, &heap), Some(foreign_id));
        // Repeat the admitted module mapping; do not create a conflicting
        // reverse module identity just to test invalidation.
        registry.register_module_identity(from_stable_module(&child.module).unwrap(), alias.module.clone());
        assert!(registry.relation_hierarchy_prefix.get().is_none());
        compare(&registry, &heap);
        let mut extra = BundleBuilder::new();
        extra.decl(builtin_decl("OrderedAdditional"), None);
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), extra.build()));
        assert!(registry.relation_hierarchy_prefix.get().is_none());
        compare(&registry, &heap);
    }

    #[test]
    fn relation_hierarchy_prefix_preserves_cycles_and_unavailable() {
        let mut b = BundleBuilder::new();
        let x = builtin_decl("CycleX");
        let y = builtin_decl("CycleY");
        let z = builtin_decl("CycleZ");
        let xt = b.decl(x.clone(), None);
        let yt = b.decl(y.clone(), None);
        let zt = b.decl(z, None);
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let mut context = TypingContextData::new(Box::new([]));
        let mut heap = Heap::new();
        let xc = heap.alloc_class(crate::heap::ClassObject::bare("CycleX"));
        let yc = heap.alloc_class(crate::heap::ClassObject::bare("CycleY"));
        registry.register_nominal_binding(x, xc);
        registry.register_nominal_binding(y, yc);
        heap.class_mut(xc).set_superclass(Some(yc));
        heap.class_mut(yc).set_superclass(Some(xc));
        let r = |node| RuntimeTypeRef::Base { pool, node };
        let unknown = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Unrepresented".into()));
        for left in [r(xt), r(yt), r(zt), unknown] {
            for right in [r(xt), r(yt), r(zt), unknown] {
                assert_eq!(
                    subtype_with_hierarchy_prefix(&context, &registry, &heap, left, right),
                    subtype(&context, &registry, &heap, left, right)
                );
            }
        }
        assert_eq!(subtype_with_hierarchy_prefix(&context, &registry, &heap, unknown, r(zt)), None);
        heap.class_mut(yc).set_superclass(None);
        assert_eq!(subtype_with_hierarchy_prefix(&context, &registry, &heap, r(yt), r(xt)), Some(false));
    }

    #[cfg(not(feature = "runtime-counters"))]
    #[test]
    #[ignore = "informational debug-only timing pilot; run explicitly"]
    fn relation_hierarchy_prefix_scaling_pilot() {
        use std::hint::black_box;
        use std::time::Instant;
        for unrelated in [0, 128, 1024] {
            let mut b = BundleBuilder::new();
            let animal = b.decl(builtin_decl("HierarchyPilotAnimal"), None);
            let cat = b.decl(builtin_decl("HierarchyPilotCat"), Some(animal));
            b.parameters.push(TypeParameterRecord {
                id: StableTypeParameterRef {
                    owner: StableTypeParameterOwnerRef::Declaration(builtin_decl("HierarchyPilotBinder")),
                    index: 0,
                },
                name: "T".into(),
                kind: KindNodeId(0),
                variance: VarianceRef::Covariant,
                mode: GenericParameterModeRef::Single,
                source: None,
            });
            for index in 0..unrelated {
                b.decl(builtin_decl(&format!("HierarchyUnrelated{index}")), Some(animal));
            }
            let mut registry = RuntimeTypingRegistry::new();
            let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
            let context = TypingContextData::new(Box::new([]));
            let heap = Heap::new();
            let r = |node| RuntimeTypeRef::Base { pool, node };
            let start = Instant::now();
            assert_eq!(subtype_with_hierarchy_prefix(&context, &registry, &heap, r(cat), r(animal)), Some(true));
            let cold_p3 = start.elapsed().as_nanos();
            let start = Instant::now();
            assert_eq!(subtype_with_parameter_prefix(&context, &registry, &heap, r(cat), r(animal)), Some(true));
            let cold_p2 = start.elapsed().as_nanos();
            let mut p2 = Vec::new();
            let mut p3 = Vec::new();
            let run = |ordered: bool| {
                let start = Instant::now();
                for _ in 0..32 {
                    let result = if ordered {
                        subtype_with_hierarchy_prefix(&context, &registry, &heap, black_box(r(cat)), black_box(r(animal)))
                    } else {
                        subtype_with_parameter_prefix(&context, &registry, &heap, black_box(r(cat)), black_box(r(animal)))
                    };
                    assert_eq!(black_box(result), Some(true));
                }
                start.elapsed().as_nanos()
            };
            for i in 0..5 {
                if i % 2 == 0 {
                    p2.push(run(false));
                    p3.push(run(true));
                } else {
                    p3.push(run(true));
                    p2.push(run(false));
                }
            }
            eprintln!("HIERARCHY_PILOT unrelated={unrelated} queries=32 cold_p2_ns={cold_p2} cold_p3_ns={cold_p3} p2_ns={p2:?} p3_ns={p3:?}");
        }
    }

    #[test]
    fn metadata_hierarchy_reuses_baseline_and_observes_live_edges() {
        let mut b = BundleBuilder::new();
        let parent = builtin_decl("Parent");
        let alternate = builtin_decl("Alternate");
        let child = builtin_decl("Child");
        let parent_type = b.decl(parent.clone(), None);
        b.decl(alternate.clone(), None);
        b.decl(child.clone(), Some(parent_type));
        let mut registry = RuntimeTypingRegistry::new();
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let context = TypingContextData::new(Box::new([]));
        let mut heap = Heap::new();
        let parent_class = heap.alloc_class(crate::heap::ClassObject::bare("Parent"));
        let alternate_class = heap.alloc_class(crate::heap::ClassObject::bare("Alternate"));
        let child_class = heap.alloc_class(crate::heap::ClassObject::bare("Child"));
        heap.class_mut(child_class).set_superclass(Some(parent_class));
        registry.register_nominal_binding(parent.clone(), parent_class);
        registry.register_nominal_binding(alternate.clone(), alternate_class);
        registry.register_nominal_binding(child.clone(), child_class);

        let baseline = RuntimeMetadataHierarchy::get(&context, &registry);
        assert!(std::ptr::eq(baseline, RuntimeMetadataHierarchy::get(&context, &registry)));
        let adapter = RuntimeTypes::from_metadata_hierarchy(&context, &registry, baseline);
        let child_id = adapter.declaration(&child).unwrap();
        let parent_id = adapter.declaration(&parent).unwrap();
        let alternate_id = adapter.declaration(&alternate).unwrap();
        let view = RuntimeHierarchyView {
            metadata: &baseline.hierarchy,
            declarations: &baseline.declarations,
            registry: &registry,
            heap: &heap,
            queried_edges: std::cell::RefCell::new(Vec::new()),
        };
        assert!(view.is_subclass(&child_id, &parent_id));
        assert!(view.supertype_template(&child_id).is_some());
        let edges = view.queried_edges.into_inner();
        let key = crate::typing::registry::RuntimeCallableSpecializationKey {
            pool: MetadataPoolId(0),
            record: telos_type_meta::declaration::CallableRecordId(0),
            receiver: None,
            callable_generics: Box::new([]),
            bind_callable_generics: false,
        };
        registry.cache_callable_specialization_with_edges(key.clone(), crate::typing::environment::RuntimeTypeEnvironmentId(7), edges.into_boxed_slice());
        assert!(registry.callable_specialization_with_heap(&key, &heap).is_some());
        heap.class_mut(child_class).set_superclass(Some(alternate_class));
        assert!(registry.callable_specialization_with_heap(&key, &heap).is_none());
        let baseline = RuntimeMetadataHierarchy::get(&context, &registry);
        let view = RuntimeHierarchyView {
            metadata: &baseline.hierarchy,
            declarations: &baseline.declarations,
            registry: &registry,
            heap: &heap,
            queried_edges: std::cell::RefCell::new(Vec::new()),
        };
        assert!(view.is_subclass(&child_id, &alternate_id));
        assert!(!view.is_subclass(&child_id, &parent_id));
        assert!(view.supertype_template(&child_id).is_some());
        let alias = builtin_decl("AliasWithoutMetadata");
        registry.register_nominal_binding(alias.clone(), child_class);
        let adapter = RuntimeTypes::new(&context, &registry);
        let alias_id = adapter.declaration(&alias).unwrap();
        assert_eq!(registry.class_for_semantic_declaration(&child_id), Some(child_class));
        assert_eq!(registry.semantic_declaration_for_class(child_class), Some(&alias_id));
        let baseline = RuntimeMetadataHierarchy::get(&context, &registry);
        let view = RuntimeHierarchyView {
            metadata: &baseline.hierarchy,
            declarations: &baseline.declarations,
            registry: &registry,
            heap: &heap,
            queried_edges: std::cell::RefCell::new(Vec::new()),
        };
        assert!(view.superclass(&alias_id).is_none());
        let replacement = heap.alloc_class(crate::heap::ClassObject::bare("ChildReplacement"));
        registry.register_nominal_binding(child, replacement);
        assert_eq!(registry.semantic_declaration_for_class(child_class), Some(&alias_id));
        assert_eq!(registry.class_for_semantic_declaration(&child_id), Some(replacement));
        assert!(registry.callable_specialization_with_heap(&key, &heap).is_none());
    }

    #[test]
    fn metadata_hierarchy_publications_invalidate_hierarchy_and_specializations() {
        let mut first = BundleBuilder::new();
        let parent = builtin_decl("PublishedParent");
        first.decl(parent.clone(), None);
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), first.build()));
        let context = TypingContextData::new(Box::new([]));
        let key = crate::typing::registry::RuntimeCallableSpecializationKey {
            pool,
            record: telos_type_meta::declaration::CallableRecordId(0),
            receiver: None,
            callable_generics: Box::new([]),
            bind_callable_generics: false,
        };
        let environment = crate::typing::environment::RuntimeTypeEnvironmentId(7);
        let parent_id = RuntimeTypes::new(&context, &registry).declaration(&parent).unwrap();
        assert!(RuntimeMetadataHierarchy::get(&context, &registry).declarations.contains(&parent_id));
        registry.cache_callable_specialization(key.clone(), environment);

        let mut second = BundleBuilder::new();
        let child = builtin_decl("PublishedChild");
        second.decl(child.clone(), None);
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), second.build()));
        assert!(registry.metadata_hierarchy.get().is_none());
        assert_eq!(registry.callable_specialization(&key), None);
        let child_id = RuntimeTypes::new(&context, &registry).declaration(&child).unwrap();
        let rebuilt = RuntimeMetadataHierarchy::get(&context, &registry);
        assert!(rebuilt.declarations.contains(&parent_id));
        assert!(rebuilt.declarations.contains(&child_id));
        registry.cache_callable_specialization(key.clone(), environment);

        registry.register_module_identity(
            telos_semantic::metadata::stable_identity::from_stable_module(&parent.module).unwrap(),
            parent.module.clone(),
        );
        assert!(registry.metadata_hierarchy.get().is_none());
        assert_eq!(registry.callable_specialization(&key), None);
        let rebuilt = RuntimeMetadataHierarchy::get(&context, &registry);
        assert!(rebuilt.declarations.contains(&parent_id));
        assert!(rebuilt.declarations.contains(&child_id));
    }

    #[test]
    fn labeled_tuple_static_value_reconstruction_preserves_lanes() {
        use telos_semantic::static_value::StaticValueData;
        let mut builder = BundleBuilder::new();
        let one = builder.val(StaticValueNode::Int(StaticInt::Small(1)));
        let two = builder.val(StaticValueNode::Int(StaticInt::Small(2)));
        let three = builder.val(StaticValueNode::Int(StaticInt::Small(3)));
        let four = builder.val(StaticValueNode::Int(StaticInt::Small(4)));
        let value = builder.val(StaticValueNode::LabeledTuple {
            positionals: Box::new([one, two]),
            labeled: Box::new([("x".into(), three), ("y".into(), four)]),
        });
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), builder.build()));
        let context = TypingContextData::new(Box::new([]));
        let mut adapter = RuntimeTypes::new(&context, &registry);
        let imported = adapter.static_value(pool, value).unwrap();
        let StaticValueData::Tuple(tuple) = adapter.value_store.get(imported).unwrap() else {
            panic!("expected Tuple");
        };
        let pos = adapter.value_store.tuple_positionals(*tuple).unwrap();
        let labels = adapter.value_store.tuple_labels(*tuple).unwrap();
        let lab_vals = adapter.value_store.tuple_labeled_values(*tuple).unwrap();
        assert_eq!(pos.len(), 2);
        assert_eq!(lab_vals.len(), 2);
        assert_eq!(
            labels.iter().map(|label| adapter.value_store.get_symbol(*label).unwrap()).collect::<Vec<_>>(),
            vec!["x", "y"]
        );
        for (value, expected) in pos.iter().chain(lab_vals.iter()).zip(1..=4) {
            assert_eq!(adapter.value_store.get(*value).unwrap(), &StaticValueData::Int(StaticInt::Small(expected)));
        }
    }

    #[test]
    fn metadata_hierarchy_static_values_survive_and_remain_local_to_forks() {
        use telos_semantic::types::store::{StaticArgument, TypeData};

        let mut b = BundleBuilder::new();
        let parent = b.decl(builtin_decl("ValueParent"), None);
        let value = b.val(StaticValueNode::Int(StaticInt::Small(3)));
        let supertype = b.ty(TypeNode::Applied {
            origin: parent,
            arguments: Box::new([StaticArgumentRef::Value(value)]),
        });
        let child = b.decl(builtin_decl("ValueChild"), Some(supertype));
        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let context = TypingContextData::new(Box::new([]));
        let baseline = RuntimeMetadataHierarchy::get(&context, &registry);
        let baseline_count = baseline.store.values().value_count();
        assert!(baseline_count > 0);
        let child_ref = RuntimeTypeRef::Base { pool, node: child };
        let super_ref = RuntimeTypeRef::Base { pool, node: supertype };
        let mut first = RuntimeTypes::from_metadata_hierarchy(&context, &registry, baseline);
        let mut second = RuntimeTypes::from_metadata_hierarchy(&context, &registry, baseline);
        let receiver = first.ty(child_ref).unwrap();
        let projected = telos_semantic::types::specialization::project_direct_supertype(&mut first.store, &baseline.hierarchy, receiver).unwrap();
        let expected = first.ty(super_ref).unwrap();
        assert_eq!(projected, expected);
        let TypeData::Applied { arguments, .. } = first.store.get(projected) else {
            panic!("projected superclass is applied")
        };
        let [StaticArgument::Value(value_id)] = arguments.as_ref() else {
            panic!("superclass retains its value argument")
        };
        assert_eq!(first.store.value_data(*value_id), baseline.store.value_data(*value_id));
        assert!(first.store.value_data(*value_id).is_some());

        first.store.int_argument(StaticInt::Small(987654));
        assert_eq!(first.store.values().value_count(), baseline_count + 1);
        assert_eq!(second.store.values().value_count(), baseline_count);
        assert_eq!(baseline.store.values().value_count(), baseline_count);
        let receiver = second.ty(child_ref).unwrap();
        let projected = telos_semantic::types::specialization::project_direct_supertype(&mut second.store, &baseline.hierarchy, receiver).unwrap();
        assert_eq!(projected, second.ty(super_ref).unwrap());

        // The ordered relation hierarchy imports value-dependent templates
        // into its own paired prefix, not into the specialization cache.
        let heap = Heap::new();
        assert_eq!(
            subtype_with_hierarchy_prefix(&context, &registry, &heap, child_ref, super_ref),
            subtype(&context, &registry, &heap, child_ref, super_ref)
        );
        let prefix = registry.relation_hierarchy_prefix.get().unwrap().as_ref().unwrap();
        let hierarchy = OrderedRelationHierarchy {
            prefix,
            registry: &registry,
            heap: &heap,
        };
        let mut one = prefix.arena.fork(&context, &registry);
        let mut two = prefix.arena.fork(&context, &registry);
        let retained = prefix.arena.value_memo[&(pool, value)];
        let first_value = one.static_value(pool, value).unwrap();
        let second_value = two.static_value(pool, value).unwrap();
        assert_ne!(first_value.store_id(), retained.store_id());
        assert_ne!(first_value.store_id(), second_value.store_id());
        assert_eq!(one.value_store.get(first_value).unwrap(), prefix.arena.value_store.get(retained).unwrap());
        let receiver = one.ty(child_ref).unwrap();
        let result = telos_semantic::types::specialization::project_direct_supertype(&mut one.store, &hierarchy, receiver).unwrap();
        assert_eq!(result, one.ty(super_ref).unwrap());
        let TypeData::Applied { arguments, .. } = one.store.get(result) else {
            panic!("applied superclass")
        };
        let [StaticArgument::Value(id)] = arguments.as_ref() else {
            panic!("retained value argument")
        };
        assert_eq!(one.store.value_data(*id), prefix.arena.store.value_data(*id));
        let original_count = prefix.arena.store.values().value_count();
        one.store.int_argument(StaticInt::Small(987654));
        assert_eq!(one.store.values().value_count(), original_count + 1);
        assert_eq!(two.store.values().value_count(), original_count);
        assert_eq!(prefix.arena.store.values().value_count(), original_count);
    }

    #[test]
    fn exact_static_data_static_args_and_pack_tuple_forms_relate() {
        let mut b = BundleBuilder::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let opt_decl = to_stable_declaration(&universe_declaration(UniverseKey::Option));
        let carrier_decl = builtin_decl("Carrier");
        let shape_decl = builtin_decl("Shape");

        let int_ty = b.decl(int_decl, None);
        let opt_ty = b.decl(opt_decl.clone(), None);
        let carrier = b.decl(carrier_decl, None);
        b.parameters.push(TypeParameterRecord {
            id: StableTypeParameterRef {
                owner: StableTypeParameterOwnerRef::Declaration(builtin_decl("StaticFormUnrelated")),
                index: 0,
            },
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Covariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });
        let opt_int = b.ty(TypeNode::Applied {
            origin: opt_ty,
            arguments: Box::new([StaticArgumentRef::Term(int_ty)]),
        });

        let v3 = b.val(StaticValueNode::Int(StaticInt::Small(3)));
        let v4 = b.val(StaticValueNode::Int(StaticInt::Small(4)));
        let exact_3 = b.ty(TypeNode::Exact(v3));
        let exact_4 = b.ty(TypeNode::Exact(v4));

        let some_selector = Selector::decode("Some:");
        let some_val = b.val(StaticValueNode::Variant {
            variant: StableVariantRef {
                owner: opt_decl,
                selector: some_selector.encode().into(),
            },
            result_type: opt_int,
            fields: Box::new([(
                StableVariantFieldRef {
                    variant: StableVariantRef {
                        owner: to_stable_declaration(&universe_declaration(UniverseKey::Option)),
                        selector: some_selector.encode().into(),
                    },
                    index: 0,
                },
                v3,
            )]),
        });
        let exact_some = b.ty(TypeNode::Exact(some_val));

        let const_int_kind = b.kind(KindNode::StaticDomain(StaticDomainRef::ConstInt));
        let shape_kind = b.kind(KindNode::StaticDomain(StaticDomainRef::Nominal {
            declaration: shape_decl.clone(),
        }));
        b.static_domains.push(StaticDomainDeclarationRecord {
            declaration: StableStaticDomainDeclarationRef::Nominal(shape_decl.clone()),
            owner_parameters: Box::new([]),
            cases: Box::new([StaticDomainCaseRecord {
                name: "Vec".into(),
                parameter_kinds: Box::new([const_int_kind]),
            }]),
        });
        let const_3 = b.ty_with_kind(const_int_kind, TypeNode::ConstInt(StaticInt::Small(3)));
        let vec_shape_3 = b.ty_with_kind(
            shape_kind,
            TypeNode::StaticData(StaticDataRef {
                domain: StaticDomainRef::Nominal {
                    declaration: shape_decl.clone(),
                },
                constructor: StaticConstructorRef {
                    declaration: shape_decl,
                    case_name: "Vec".into(),
                },
                arguments: Box::new([StaticArgumentRef::Term(const_3)]),
            }),
        );

        let dyn_carrier = b.ty(TypeNode::Applied {
            origin: carrier,
            arguments: Box::new([StaticArgumentRef::DynamicType]),
        });
        let val_carrier = b.ty(TypeNode::Applied {
            origin: carrier,
            arguments: Box::new([StaticArgumentRef::Value(v3)]),
        });
        let row_carrier = b.ty(TypeNode::Applied {
            origin: carrier,
            arguments: Box::new([StaticArgumentRef::RecordRow(RecordRowRef {
                fields: Box::new([RecordFieldRef {
                    key: telos_type_meta::type_node::FieldKeyRef::Symbol("x".into()),
                    ty: int_ty,
                    presence: StructuralMemberPresenceRef::Required,
                }]),
                tail: None,
                remainder: None,
            })]),
        });
        let shape_carrier = b.ty(TypeNode::Applied {
            origin: carrier,
            arguments: Box::new([StaticArgumentRef::Term(vec_shape_3)]),
        });

        let type_pack_kind = b.kind(KindNode::TypePack);
        let labeled_pack_kind = b.kind(KindNode::LabeledTypePack);
        let pos_pack = b.ty_with_kind(type_pack_kind, TypeNode::TypePack(Box::new([exact_3])));
        let lab_pack = b.ty_with_kind(
            labeled_pack_kind,
            TypeNode::LabeledTypePack(Box::new([LabeledTypePackElementRef {
                label: "n".into(),
                element: int_ty,
            }])),
        );
        let tuple_from_packs = b.ty(TypeNode::TupleFromPacks {
            positionals: pos_pack,
            labeled: lab_pack,
        });
        let open_tuple = b.ty(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_ty,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::None,
            labeled_remainder: AnonymousTupleRemainderRef::Typed(int_ty),
        }));
        let closed_pack = b.ty(TypeNode::Pack(PackTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: exact_3,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::None,
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));
        let open_pack = b.ty(TypeNode::Pack(PackTypeRef {
            elements: Box::new([]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(int_ty),
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));
        let closed_rec = b.ty(TypeNode::Record(Box::new([RecordFieldRef {
            key: telos_type_meta::type_node::FieldKeyRef::Symbol("x".into()),
            ty: exact_3,
            presence: StructuralMemberPresenceRef::Required,
        }])));
        let anon_rec = b.ty(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::Typed(int_ty),
        }));

        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let mut context = TypingContextData::new(Box::new([]));
        let heap = Heap::new();

        let r = |node| RuntimeTypeRef::Base { pool, node };
        assert_eq!(subtype(&context, &registry, &heap, r(exact_3), r(int_ty)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(exact_3), r(exact_4)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(exact_some), r(opt_int)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(tuple_from_packs), r(open_tuple)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(closed_pack), r(open_pack)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(closed_rec), r(anon_rec)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(shape_carrier), r(shape_carrier)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(val_carrier), r(dyn_carrier)), Some(false));
        // Include nonidentical exact values, row/pack forms, and Dynamic
        // arguments in the eager-vs-prefix differential matrix.
        let forms = [
            int_ty,
            exact_3,
            exact_4,
            exact_some,
            opt_int,
            tuple_from_packs,
            open_tuple,
            closed_pack,
            open_pack,
            closed_rec,
            anon_rec,
            shape_carrier,
            val_carrier,
            dyn_carrier,
        ];
        for left in forms {
            for right in forms {
                assert_eq!(
                    subtype_with_parameter_prefix(&context, &registry, &heap, r(left), r(right)),
                    subtype(&context, &registry, &heap, r(left), r(right)),
                    "parameter prefix changes subtype decision: {left:?} <: {right:?}"
                );
                assert_eq!(
                    subtype_with_hierarchy_prefix(&context, &registry, &heap, r(left), r(right)),
                    subtype(&context, &registry, &heap, r(left), r(right)),
                    "hierarchy prefix changes subtype decision: {left:?} <: {right:?}"
                );
            }
        }

        let ov_dyn = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: r(carrier),
            arguments: Box::new([RuntimeStaticArgument::DynamicType]),
        });
        let ov_val = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: r(carrier),
            arguments: Box::new([RuntimeStaticArgument::Value { pool, node: v3 }]),
        });
        let ov_row = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: r(carrier),
            arguments: Box::new([RuntimeStaticArgument::RecordRow(RuntimeRecordRow {
                fields: Box::new([RuntimeRecordField {
                    key: FieldKey::Symbol("x".into()),
                    ty: r(int_ty),
                }]),
                tail: None,
            })]),
        });
        let ov_pack = context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Pack(Box::new([RuntimeTupleElement { label: None, ty: r(exact_3) }])));

        assert_eq!(subtype(&context, &registry, &heap, ov_dyn, r(dyn_carrier)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, ov_val, r(val_carrier)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, ov_row, r(row_carrier)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, ov_pack, r(open_pack)), Some(true));
    }

    #[test]
    fn pack_concat_callable_from_packs_and_open_records_relate() {
        let mut b = BundleBuilder::new();
        let animal_decl = builtin_decl("Animal");
        let cat_decl = builtin_decl("Cat");
        let carrier_decl = builtin_decl("RowCarrier");
        let animal = b.decl(animal_decl, None);
        let cat = b.decl(cat_decl, Some(animal));
        let carrier = b.decl(carrier_decl.clone(), None);

        let type_pack_kind = b.kind(KindNode::TypePack);
        let labeled_pack_kind = b.kind(KindNode::LabeledTypePack);
        let row_kind = b.kind(KindNode::RecordRow);
        let row_param_ref = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(carrier_decl),
            index: 0,
        };
        b.parameters.push(TypeParameterRecord {
            id: row_param_ref.clone(),
            name: "R".into(),
            kind: row_kind,
            variance: VarianceRef::Invariant,
            mode: GenericParameterModeRef::LabeledPack,
            source: None,
        });

        let p1 = b.ty_with_kind(type_pack_kind, TypeNode::TypePack(Box::new([animal])));
        let p2 = b.ty_with_kind(type_pack_kind, TypeNode::TypePack(Box::new([cat])));
        let p_cat = b.ty_with_kind(type_pack_kind, TypeNode::TypePack(Box::new([cat])));
        let l1 = b.ty_with_kind(
            labeled_pack_kind,
            TypeNode::LabeledTypePack(Box::new([LabeledTypePackElementRef {
                label: "tag".into(),
                element: animal,
            }])),
        );
        let l2 = b.ty_with_kind(
            labeled_pack_kind,
            TypeNode::LabeledTypePack(Box::new([LabeledTypePackElementRef {
                label: "extra".into(),
                element: cat,
            }])),
        );

        let pos_concat = b.ty_with_kind(type_pack_kind, TypeNode::TypePackConcat(Box::new([p1, p2])));
        let lab_concat = b.ty_with_kind(labeled_pack_kind, TypeNode::LabeledTypePackConcat(Box::new([l1, l2])));
        let complete_pack_kind = b.kind(KindNode::CompleteTypePack);
        let complete = b.ty_with_kind(
            complete_pack_kind,
            TypeNode::CompleteTypePack {
                positionals: pos_concat,
                labeled: lab_concat,
            },
        );
        let _ = complete;

        let empty_lab = b.ty_with_kind(labeled_pack_kind, TypeNode::LabeledTypePack(Box::new([])));
        let pack_from_packs = b.ty(TypeNode::PackFromPacks {
            positionals: pos_concat,
            labeled: lab_concat,
        });
        let direct_pack = b.ty(TypeNode::Pack(PackTypeRef {
            elements: Box::new([
                TupleElementRef {
                    label: None,
                    ty: animal,
                    presence: StructuralMemberPresenceRef::Required,
                },
                TupleElementRef {
                    label: None,
                    ty: cat,
                    presence: StructuralMemberPresenceRef::Required,
                },
                TupleElementRef {
                    label: Some("tag".into()),
                    ty: animal,
                    presence: StructuralMemberPresenceRef::Required,
                },
                TupleElementRef {
                    label: Some("extra".into()),
                    ty: cat,
                    presence: StructuralMemberPresenceRef::Required,
                },
            ]),
            positional_remainder: AnonymousTupleRemainderRef::None,
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));

        let pos_animal = b.ty_with_kind(type_pack_kind, TypeNode::TypePack(Box::new([animal])));
        let callable_sub = b.ty(TypeNode::CallableFromPacks {
            positionals: pos_animal,
            labeled: empty_lab,
            return_type: cat,
        });
        let callable_sup = b.ty(TypeNode::Callable(telos_type_meta::type_node::CallableTypeRef {
            parameters: Box::new([telos_type_meta::type_node::CallableParamRef {
                label: None,
                ty: cat,
                rest: false,
                rest_mode: None,
                rest_value: None,
            }]),
            return_type: animal,
        }));
        let callable_unrelated = b.ty(TypeNode::CallableFromPacks {
            positionals: p_cat,
            labeled: empty_lab,
            return_type: cat,
        });

        let open_record_a = b.ty(TypeNode::OpenRecord(telos_type_meta::type_node::OpenRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: telos_type_meta::type_node::FieldKeyRef::Symbol("x".into()),
                ty: cat,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            tail: row_param_ref.clone(),
        }));
        let general_record_b = b.ty(TypeNode::GeneralRecord(GeneralRecordTypeRef {
            fields: Box::new([telos_type_meta::type_node::GeneralRecordFieldRef {
                key: telos_type_meta::type_node::FieldKeyRef::Symbol("x".into()),
                ty: animal,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            tail: GeneralRecordTailRef::Parameter(row_param_ref.clone()),
        }));
        let row_param_carrier = b.ty(TypeNode::Applied {
            origin: carrier,
            arguments: Box::new([StaticArgumentRef::RecordRow(RecordRowRef {
                fields: Box::new([]),
                tail: Some(row_param_ref),
                remainder: None,
            })]),
        });

        let mut registry = RuntimeTypingRegistry::new();
        let pool = registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), b.build()));
        let context = TypingContextData::new(Box::new([]));
        let heap = Heap::new();
        let r = |node| RuntimeTypeRef::Base { pool, node };

        assert_eq!(subtype(&context, &registry, &heap, r(pack_from_packs), r(direct_pack)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(direct_pack), r(pack_from_packs)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(callable_sub), r(callable_sup)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(callable_sup), r(callable_unrelated)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(open_record_a), r(general_record_b)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(row_param_carrier), r(row_param_carrier)), Some(true));
    }

    #[test]
    fn r07_runtime_relation_decision_never_refutes_non_definitive_outcomes() {
        use telos_semantic::types::id::TypeId;
        use telos_semantic::types::outcome::{BlockReason, RelationFailure, RelationOutcome};

        assert_eq!(relation_outcome_to_decision(RelationOutcome::proven(())), Some(true));
        assert_eq!(
            relation_outcome_to_decision(RelationOutcome::Refuted(RelationFailure::TypeMismatch {
                actual: TypeId(0),
                expected: TypeId(1),
            })),
            Some(false)
        );
        assert_eq!(
            relation_outcome_to_decision(RelationOutcome::Refuted(RelationFailure::CycleDetected {
                sub: TypeId(0),
                sup: TypeId(1),
            })),
            None
        );
        assert_eq!(relation_outcome_to_decision(RelationOutcome::Refuted(RelationFailure::DepthExceeded)), None);
        assert_eq!(
            relation_outcome_to_decision(RelationOutcome::Refuted(RelationFailure::Custom("opaque".into()))),
            None
        );
        assert_eq!(relation_outcome_to_decision(RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)), None);
    }
}
