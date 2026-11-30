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
    RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeRecordRow, RuntimeStaticArgument, RuntimeTupleElement,
    RuntimeTypingOverlay,
};
use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef, RuntimeTypingRegistry, TypingContextData};
use crate::universe::core_classes::CoreClasses;
use crate::vm::dispatch_world::DispatchWorld;
use std::collections::{BTreeSet, HashMap, HashSet};
use telos_common::selector::Selector;
use telos_modules::identity::ModuleId;
use telos_semantic::declarations::GenericSupertypeTemplate;
use telos_semantic::identity::{
    AssociatedStaticDomainDeclarationId, CallableId, CallableOwnerId, DataComponentId, DataConstructorId, DeclarationId, DispatchSide, ImplId, ImplLocalId,
    VariantFieldId, VariantId,
};
use telos_semantic::metadata::stable_identity::{from_field_key_ref, from_stable_module};
use telos_semantic::static_value::{StaticFloat, StaticValueRef, StaticValueStore};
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

/// Decides the shared subtype judgment for runtime-representable ground forms.
/// `None` retains an unsupported representation or incomplete proof explicitly.
pub(crate) fn subtype(context: &TypingContextData, registry: &RuntimeTypingRegistry, heap: &Heap, left: RuntimeTypeRef, right: RuntimeTypeRef) -> Option<bool> {
    let mut adapter = RuntimeTypes::new(context, registry);
    let (hierarchy, _) = build_hierarchy(&mut adapter, heap);

    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    match check_subtype_bounded(&mut adapter.store, &hierarchy, left, right, &mut budget, &cancellation) {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(_) => Some(false),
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

/// Viewer-aware runtime hierarchy projecting nominal and metaclass behavioral
/// surfaces into `TypeStore` on demand for `check_subtype_bounded`.
pub(crate) struct RuntimeBehavioralHierarchy<'a> {
    map: MapTypeHierarchy,
    decl_to_class: HashMap<DeclarationId, ClassId>,
    context: &'a TypingContextData,
    registry: &'a RuntimeTypingRegistry,
    heap: &'a Heap,
    dispatch_world: &'a DispatchWorld,
    interner: &'a Interner,
    any_class: ClassId,
    object_class: ClassId,
    viewer_origin: RuntimeAccessOrigin,
    parameter_records: &'a HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>,
    static_domains: &'a HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>,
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
        subst: &TypeSubstitution,
        result_override: Option<RuntimeTypeRef>,
    ) -> Option<SurfaceRouteArm> {
        if rec.generic_signature.is_some() {
            return None;
        }
        let mut parameters = Vec::with_capacity(rec.parameters.len());
        for param in rec.parameters.iter() {
            let rest = match &param.role {
                Some(telos_type_meta::declaration::CallableParameterRoleRef::Rest { mode, .. }) => Self::rest_mode_from_meta(*mode),
                _ => Self::rest_mode_from_meta(param.rest),
            };
            let PublishedTypeSlot::Known { form, .. } = &param.ty else {
                return None;
            };
            let param_ty = adapter.ty(RuntimeTypeRef::Base { pool, node: *form })?;
            let param_ty = subst.apply(&mut adapter.store, param_ty);
            parameters.push(CallableParameterType {
                label: param.external_label.clone(),
                ty: param_ty,
                rest,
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
        let return_type = subst.apply(&mut adapter.store, return_type);
        let signature = adapter.store.callable(CallableType {
            parameters: parameters.into_boxed_slice(),
            return_type,
        });
        Some(SurfaceRouteArm {
            signature,
            is_final: rec.is_final == Some(true),
            routable: true,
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
            let mut seen_selectors = BTreeSet::new();
            let mut visited_classes = HashSet::new();
            let any_meta = self.heap.class(self.any_class).class;
            let object_meta = self.heap.class(self.object_class).class;
            let first_walk_class = if is_class_side { self.heap.class(start_class).class } else { start_class };
            let mut current_walk = Some(first_walk_class);
            let mut current_instance = Some(start_class);
            let mut current_ty = self_ty;

            while let Some(walk_cls) = current_walk {
                if !visited_classes.insert(walk_cls)
                    || walk_cls == self.any_class
                    || walk_cls == self.object_class
                    || walk_cls == any_meta
                    || walk_cls == object_meta
                {
                    break;
                }
                let semantic_cls = current_instance.unwrap_or(walk_cls);
                let decl_record = inspect::declaration_record_for_class(self.registry, semantic_cls);
                let inherited_uninstantiated_generic = walk_cls != first_walk_class
                    && current_ty.is_none()
                    && decl_record.as_ref().is_some_and(|(pool, decl)| {
                        decl.generic_signature
                            .and_then(|sig| self.registry.get_pool(*pool)?.bundle.generic_signatures.get(sig.0 as usize))
                            .is_some_and(|sig| !sig.parameters.is_empty())
                    });

                let subst = self.class_substitution(&mut adapter, semantic_cls, current_ty);

                for (sym, binding) in self.dispatch_world.local_methods(walk_cls) {
                    let selector_str = self.interner.lookup(sym);
                    if crate::modules::semantic_lowering::is_initializer_body_selector(selector_str) {
                        continue;
                    }
                    let Ok(selector) = Selector::try_decode_exact(selector_str) else {
                        continue;
                    };
                    if !seen_selectors.insert(selector_str.to_owned()) || inherited_uninstantiated_generic {
                        continue;
                    }
                    let head_id = binding.head();
                    let head_method = self.heap.method(head_id);
                    if !Self::method_visible(head_method, &self.viewer_origin) {
                        continue;
                    }
                    let arm_ids: Vec<crate::heap::ObjRef> = match head_method.route.as_deref() {
                        Some(MethodRoute::Head { arms }) => arms.iter().flatten().copied().collect(),
                        _ => vec![head_id],
                    };
                    let mut arms = Vec::new();
                    let mut arm_ok = !arm_ids.is_empty();
                    for arm_id in arm_ids {
                        let arm_method = self.heap.method(arm_id);
                        if !Self::method_visible(arm_method, &self.viewer_origin) {
                            arm_ok = false;
                            break;
                        }
                        let found_rec = if let Some(call_ref) = self.registry.method_semantics.get(arm_id) {
                            self.registry
                                .get_pool(call_ref.pool)
                                .and_then(|loaded| loaded.bundle.callables.get(call_ref.record.0 as usize))
                                .map(|rec| (call_ref.pool, rec))
                        } else {
                            let holder = arm_method.holder.unwrap_or(semantic_cls);
                            self.lookup_callable_record(holder, is_class_side, selector_str)
                        };
                        let Some((pool, rec)) = found_rec else {
                            arm_ok = false;
                            break;
                        };
                        let result_override = self.registry.method_semantics.result_override(arm_id);
                        let Some(arm) = self.lower_callable_record_arm(&mut adapter, pool, rec, &subst, result_override) else {
                            arm_ok = false;
                            break;
                        };
                        arms.push(arm);
                    }
                    let final_arms = if arm_ok { arms.into_boxed_slice() } else { Box::new([]) };
                    entries.push(SurfaceRowEntry {
                        selector,
                        optional: false,
                        arms: final_arms,
                    });
                }

                let next_walk = self.heap.class(walk_cls).superclass;
                let next_instance = current_instance.and_then(|c| self.heap.class(c).superclass);
                let next_ty = if !is_class_side
                    && let Some(decl_ref) = self.registry.declaration_for_nominal(semantic_cls)
                    && let Some(decl_id) = adapter.declaration(decl_ref)
                    && let Some(template) = self.map.supertype_template(&decl_id)
                {
                    Some(subst.apply(&mut adapter.store, template.supertype))
                } else {
                    None
                };
                current_walk = next_walk;
                current_instance = next_instance;
                current_ty = next_ty;
            }

            let row = SurfaceRowData::new(entries, Vec::new(), SurfaceRowTail::Closed).ok()?;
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
        let start_class = self.decl_to_class.get(&start_decl).copied()?;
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
        map,
        decl_to_class,
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: &adapter.parameter_records,
        static_domains: &adapter.static_domains,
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
    match check_subtype_bounded(&mut adapter.store, &hierarchy, left_id, right_id, &mut budget, &cancellation) {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(_) => Some(false),
        _ => None,
    }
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

    let surface_of_class = match target_surface {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id) {
            Some(RuntimeOverlayTypeNode::SurfaceOf(inner)) => crate::typing::inspect::surface_origin_class(context, registry, *inner),
            _ => None,
        },
        _ => None,
    };
    let direct_right_id = if surface_of_class.is_some() {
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
        map,
        decl_to_class,
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: &adapter.parameter_records,
        static_domains: &adapter.static_domains,
    };

    let right_id = if let Some(cls) = surface_of_class {
        hierarchy.behavioral_surface_for_class(&mut adapter.store, cls, false, None)?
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
    match check_subtype_bounded(&mut adapter.store, &hierarchy, left_id, right_id, &mut budget, &cancellation) {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(_) => Some(false),
        _ => None,
    }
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
        map,
        decl_to_class,
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: &adapter.parameter_records,
        static_domains: &adapter.static_domains,
    };

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    match check_subtype_bounded(&mut adapter.store, &hierarchy, left_id, right_id, &mut budget, &cancellation) {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(_) => Some(false),
        _ => None,
    }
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
        map,
        decl_to_class,
        context,
        registry,
        heap,
        dispatch_world,
        interner,
        any_class: core_classes.any_class,
        object_class: core_classes.object_class,
        viewer_origin,
        parameter_records: &adapter.parameter_records,
        static_domains: &adapter.static_domains,
    };

    let subst = matched_subst.unwrap_or_default();
    let mut arm_adapter = RuntimeTypes::new_borrowed(context, registry, hierarchy.parameter_records, hierarchy.static_domains, self_ty);
    std::mem::swap(&mut arm_adapter.store, &mut adapter.store);
    let arm_opt = hierarchy.lower_callable_record_arm(&mut arm_adapter, pool, &rec, &subst, result_override);
    std::mem::swap(&mut arm_adapter.store, &mut adapter.store);
    let arm = arm_opt?;

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    match check_subtype_bounded(&mut adapter.store, &hierarchy, arm.signature, right_id, &mut budget, &cancellation) {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(_) => Some(false),
        _ => None,
    }
}

pub(crate) struct RuntimeTypes<'a> {
    pub(crate) context: &'a TypingContextData,
    pub(crate) registry: &'a RuntimeTypingRegistry,
    pub(crate) store: TypeStore,
    value_store: StaticValueStore,
    parameter_records: HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>,
    static_domains: HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>,
    borrowed_parameter_records: Option<&'a HashMap<StableTypeParameterRef, (MetadataPoolId, usize)>>,
    borrowed_static_domains: Option<&'a HashMap<StableStaticDomainDeclarationRef, (MetadataPoolId, usize)>>,
    resolved_recipes: Option<&'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>>,
    pub(crate) self_replacement: Option<TypeId>,
    pub(crate) preserve_symbolic_self: bool,
    memo: HashMap<RuntimeTypeRef, TypeId>,
    reverse_memo: HashMap<TypeId, RuntimeTypeRef>,
    declaration_type_nodes: HashMap<StableDeclarationRef, RuntimeTypeRef>,
    parameter_type_nodes: HashMap<StableTypeParameterRef, RuntimeTypeRef>,
    reverse_declarations: HashMap<DeclarationId, StableDeclarationRef>,
    reverse_parameters: HashMap<TypeParameterId, StableTypeParameterRef>,
    active_types: HashSet<RuntimeTypeRef>,
    kind_memo: HashMap<(MetadataPoolId, KindNodeId), KindId>,
    active_kinds: HashSet<(MetadataPoolId, KindNodeId)>,
    parameter_memo: HashMap<StableTypeParameterRef, TypeParameterId>,
    active_parameters: HashSet<StableTypeParameterRef>,
    value_memo: HashMap<(MetadataPoolId, StaticValueNodeId), StaticValueRef>,
    active_values: HashSet<(MetadataPoolId, StaticValueNodeId)>,
}

impl<'a> RuntimeTypes<'a> {
    pub(crate) fn new(context: &'a TypingContextData, registry: &'a RuntimeTypingRegistry) -> Self {
        Self::new_with_recipes_and_snapshot(context, registry, None, None)
    }

    pub(crate) fn from_snapshot(
        context: &'a TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        snapshot: Option<&telos_semantic::SemanticSnapshot>,
    ) -> Self {
        Self::new_with_recipes_and_snapshot(context, registry, None, snapshot)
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
        let mut parameter_records = HashMap::new();
        let mut static_domains = HashMap::new();
        let mut param_refs = Vec::new();
        let mut declaration_type_nodes = HashMap::new();
        let mut parameter_type_nodes = HashMap::new();
        for loaded in registry.pools() {
            for (index, record) in loaded.bundle.parameters.iter().enumerate() {
                if parameter_records.entry(record.id.clone()).or_insert((loaded.id, index)) == &(loaded.id, index) {
                    param_refs.push(record.id.clone());
                }
            }
            for (index, record) in loaded.bundle.static_domains.iter().enumerate() {
                static_domains.entry(record.declaration.clone()).or_insert((loaded.id, index));
            }
            for (index, entry) in loaded.bundle.types.iter().enumerate() {
                let node_ref = RuntimeTypeRef::Base {
                    pool: loaded.id,
                    node: telos_type_meta::type_node::TypeNodeId(index as u32),
                };
                match &entry.form {
                    TypeNode::Nominal { declaration } => {
                        declaration_type_nodes.entry(declaration.clone()).or_insert(node_ref);
                    }
                    TypeNode::Parameter(param) => {
                        parameter_type_nodes.entry(param.clone()).or_insert(node_ref);
                    }
                    _ => {}
                }
            }
        }
        let mut adapter = Self {
            context,
            registry,
            store: snapshot.map(|s| (*s.store).clone()).unwrap_or_else(TypeStore::new),
            value_store: snapshot.map(|s| (*s.static_values).clone()).unwrap_or_else(StaticValueStore::new),
            parameter_records,
            static_domains,
            borrowed_parameter_records: None,
            borrowed_static_domains: None,
            resolved_recipes,
            self_replacement: None,
            preserve_symbolic_self: false,
            memo: HashMap::new(),
            reverse_memo: HashMap::new(),
            declaration_type_nodes,
            parameter_type_nodes,
            reverse_declarations: HashMap::new(),
            reverse_parameters: HashMap::new(),
            active_types: HashSet::new(),
            kind_memo: HashMap::new(),
            active_kinds: HashSet::new(),
            parameter_memo: HashMap::new(),
            active_parameters: HashSet::new(),
            value_memo: HashMap::new(),
            active_values: HashSet::new(),
        };
        let decl_refs: Vec<_> = adapter
            .registry
            .pools()
            .iter()
            .flat_map(|loaded| loaded.bundle.declarations.iter().map(|d| d.declaration.clone()))
            .collect();
        for decl_ref in decl_refs {
            if let Some(decl_id) = adapter.declaration(&decl_ref) {
                adapter.reverse_declarations.entry(decl_id).or_insert(decl_ref);
            }
        }
        // Pre-intern declared parameters so nominal variance and superclass
        // template lookups (`TypeStore::find_type_parameter_id`) always resolve
        // even when a type parameter does not appear directly in an applied node.
        for param_ref in param_refs {
            if let Some(param_id) = adapter.intern_parameter(&param_ref) {
                adapter.reverse_parameters.entry(param_id).or_insert(param_ref);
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
            parameter_records: HashMap::new(),
            static_domains: HashMap::new(),
            borrowed_parameter_records: Some(borrowed_parameter_records),
            borrowed_static_domains: Some(borrowed_static_domains),
            resolved_recipes: None,
            self_replacement,
            preserve_symbolic_self: false,
            memo: HashMap::new(),
            reverse_memo: HashMap::new(),
            declaration_type_nodes: HashMap::new(),
            parameter_type_nodes: HashMap::new(),
            reverse_declarations: HashMap::new(),
            reverse_parameters: HashMap::new(),
            active_types: HashSet::new(),
            kind_memo: HashMap::new(),
            active_kinds: HashSet::new(),
            parameter_memo: HashMap::new(),
            active_parameters: HashSet::new(),
            value_memo: HashMap::new(),
            active_values: HashSet::new(),
        }
    }

    pub(crate) fn module(&self, module: &StableModuleRef) -> Option<ModuleId> {
        self.registry
            .runtime_module_identity(module)
            .cloned()
            .or_else(|| from_stable_module(module).ok())
    }

    pub(crate) fn declaration(&self, declaration: &StableDeclarationRef) -> Option<DeclarationId> {
        let [name] = declaration.path.as_ref() else { return None };
        let module = self.module(&declaration.module)?;
        Some(DeclarationId::new(module, name.clone()))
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

    pub(crate) fn impl_id(&self, implementation: &StableImplRef) -> Option<ImplId> {
        let module = self.module(&implementation.module)?;
        Some(ImplId::new(module, ImplLocalId(implementation.local_id)))
    }

    pub(crate) fn callable(&self, callable: &StableCallableRef) -> Option<CallableId> {
        let owner = match &callable.owner {
            StableCallableOwnerRef::Declaration(declaration) => CallableOwnerId::Declaration(self.declaration(declaration)?),
            StableCallableOwnerRef::Variant(variant) => CallableOwnerId::Variant(self.variant(variant)?),
            StableCallableOwnerRef::Conformance(implementation) => CallableOwnerId::Conformance(self.impl_id(implementation)?),
        };
        let (selector_text, local) = telos_semantic::identity::split_source_callable_selector(&callable.selector)?;
        let selector = Selector::try_decode_exact(selector_text).ok()?;
        let side = match callable.side {
            telos_type_meta::identity::StableDispatchSide::Instance => DispatchSide::Instance,
            telos_type_meta::identity::StableDispatchSide::Class => DispatchSide::Class,
        };
        Some(CallableId {
            owner,
            selector,
            side,
            local,
        })
    }

    pub(crate) fn associated_type_requirement(
        &self,
        req: &telos_type_meta::generic::StableAssociatedTypeRequirementRef,
    ) -> Option<telos_semantic::traits::AssociatedTypeRequirementId> {
        let owner = self.declaration(&req.owner)?;
        Some(telos_semantic::traits::AssociatedTypeRequirementId::new(owner, req.index))
    }

    pub(crate) fn parameter_owner(&self, owner: &StableTypeParameterOwnerRef) -> Option<TypeParameterOwner> {
        match owner {
            StableTypeParameterOwnerRef::Declaration(declaration) => self.declaration(declaration).map(TypeParameterOwner::Declaration),
            StableTypeParameterOwnerRef::Callable(callable) => self.callable(callable).map(TypeParameterOwner::Callable),
            StableTypeParameterOwnerRef::Impl(implementation) => self.impl_id(implementation).map(TypeParameterOwner::Impl),
        }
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

    pub(crate) fn intern_parameter(&mut self, param_ref: &StableTypeParameterRef) -> Option<TypeParameterId> {
        if let Some(&id) = self.parameter_memo.get(param_ref) {
            return Some(id);
        }
        if !self.active_parameters.insert(param_ref.clone()) {
            return None;
        }
        let result = (|| {
            let &(pool, index) = self.borrowed_parameter_records.unwrap_or(&self.parameter_records).get(param_ref)?;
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
        if let Some(&known) = self.kind_memo.get(&key) {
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

    fn static_arg(&mut self, pool: MetadataPoolId, argument: &StaticArgumentRef) -> Option<StaticArgument> {
        let child = |node| RuntimeTypeRef::Base { pool, node };
        match argument {
            StaticArgumentRef::Term(ty) => self.ty(child(*ty)).map(StaticArgument::Term),
            StaticArgumentRef::RecordRow(row) => self.record_row(pool, row.clone()).map(StaticArgument::RecordRow),
            StaticArgumentRef::GeneralRecordRow(row) => self.general_record_row(pool, row.clone()).map(StaticArgument::RecordRow),
            StaticArgumentRef::DynamicType => Some(StaticArgument::DynamicType),
            StaticArgumentRef::Value(val) => {
                let val_ref = self.static_value(pool, *val)?;
                self.store.value_argument(&self.value_store, val_ref).ok()
            }
        }
    }

    fn overlay_static_arg(&mut self, argument: &RuntimeStaticArgument) -> Option<StaticArgument> {
        match argument {
            RuntimeStaticArgument::Term(ty) => self.ty(*ty).map(StaticArgument::Term),
            RuntimeStaticArgument::RecordRow(row) => self.overlay_record_row(row.clone()).map(StaticArgument::RecordRow),
            RuntimeStaticArgument::DynamicType => Some(StaticArgument::DynamicType),
            RuntimeStaticArgument::Value { pool, node } => {
                let val_ref = self.static_value(*pool, *node)?;
                self.store.value_argument(&self.value_store, val_ref).ok()
            }
        }
    }

    fn lookup_static_domain_record(&self, domain: &StaticDomainRef) -> Option<(MetadataPoolId, &StaticDomainDeclarationRecord)> {
        let key = match domain {
            StaticDomainRef::ConstInt => return None,
            StaticDomainRef::Nominal { declaration } => StableStaticDomainDeclarationRef::Nominal(declaration.clone()),
            StaticDomainRef::Associated { declaration, .. } => StableStaticDomainDeclarationRef::Associated(declaration.clone()),
        };
        let &(record_pool, index) = self.borrowed_static_domains.unwrap_or(&self.static_domains).get(&key)?;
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

    pub(crate) fn ty(&mut self, ty: RuntimeTypeRef) -> Option<TypeId> {
        if let Some(known) = self.memo.get(&ty) {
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
                        self.store.tuple(elements)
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
                        self.store.open_tuple(elements, pos, lab)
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
                                    rest: if parameter.rest {
                                        telos_ast::ast::RestMode::Positional
                                    } else {
                                        telos_ast::ast::RestMode::None
                                    },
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
                        let arguments = application.arguments.iter().map(|&arg| self.ty(child(arg))).collect::<Option<Box<[_]>>>()?;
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
                            let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(&rest.pattern).ok()?;
                            let mut arms = Vec::with_capacity(rest.arms.len());
                            for arm in rest.arms.iter() {
                                arms.push(telos_semantic::types::row::SurfaceRouteArm {
                                    signature: self.ty(child(arm.signature))?,
                                    is_final: arm.is_final,
                                    routable: arm.routable,
                                });
                            }
                            rest_entries.push(telos_semantic::types::row::SurfaceRestEntry {
                                pattern,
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
                    TypeNode::AssociatedProjection {
                        subject,
                        trait_application,
                        requirement,
                    } => {
                        let subject = self.ty(child(subject))?;
                        let trait_decl = self.declaration(&trait_application.declaration)?;
                        let trait_args = trait_application
                            .arguments
                            .iter()
                            .map(|&arg| self.ty(child(arg)))
                            .collect::<Option<Vec<_>>>()?;
                        let trait_ref = telos_semantic::traits::TraitRef::new(trait_decl, trait_args);
                        let req_id = self.associated_type_requirement(&requirement)?;
                        self.store.associated_projection(subject, trait_ref, req_id)
                    }
                    TypeNode::TypeMemberProjection(proj) if proj.arguments.is_empty() => {
                        let subject = self.ty(child(proj.subject))?;
                        match &proj.selector {
                            TypeMemberSelectorRef::Named(name) if name.as_ref() == "Positionals" => self.store.project_positionals(subject).ok()?,
                            TypeMemberSelectorRef::Named(name) if name.as_ref() == "Labeled" => self.store.project_labeled(subject).ok()?,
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
                    Some(self.store.tuple(elements))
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
                                rest: if parameter.rest {
                                    telos_ast::ast::RestMode::Positional
                                } else {
                                    telos_ast::ast::RestMode::None
                                },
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
                        let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(&rest.pattern).ok()?;
                        let mut arms = Vec::with_capacity(rest.arms.len());
                        for arm in rest.arms.iter() {
                            arms.push(telos_semantic::types::row::SurfaceRouteArm {
                                signature: self.ty(arm.signature)?,
                                is_final: arm.is_final,
                                routable: arm.routable,
                            });
                        }
                        rest_entries.push(telos_semantic::types::row::SurfaceRestEntry {
                            pattern,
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
                StableTypeParameterOwnerRef::Impl(StableImplRef {
                    module,
                    local_id: imp.local.0,
                })
            }
        };
        Some(StableTypeParameterRef {
            owner,
            index: param_data.index,
        })
    }

    pub(crate) fn to_runtime_type_ref(&self, overlay: &mut RuntimeTypingOverlay, id: TypeId) -> Option<RuntimeTypeRef> {
        self.to_runtime_type_ref_depth(overlay, id, 0)
    }

    fn to_runtime_type_ref_depth(&self, overlay: &mut RuntimeTypingOverlay, id: TypeId, depth: usize) -> Option<RuntimeTypeRef> {
        if depth > 64 {
            return None;
        }
        if let Some(&known) = self.reverse_memo.get(&id) {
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
                        StaticArgument::Value(_) => return None,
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
            TypeData::Tuple(tuple) => {
                if !tuple.is_closed() {
                    return None;
                }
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
                Some(overlay.type_ref(RuntimeOverlayTypeNode::Tuple(elements)))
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
                pattern: rest.pattern.clone(),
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
                Some(self.store.open_tuple(elements, pos, lab))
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
        assert_eq!(subtype(&context, &registry, &heap, r(cat), r(animal)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(child_cat), r(cov_animal)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(cov_cat), r(cov_animal)), Some(true));
        assert_eq!(subtype(&context, &registry, &heap, r(cov_animal), r(cov_cat)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(cov_cat), r(inv_animal)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(inv_cat), r(inv_animal)), Some(false));
        assert_eq!(subtype(&context, &registry, &heap, r(inv_cat), r(inv_cat)), Some(true));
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
}
