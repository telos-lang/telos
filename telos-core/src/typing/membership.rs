//! Canonical runtime value-membership relation for compiler-certified type
//! tests (`docs/specs/typing/type-tests.md` §9, §29, §31).
//!
//! Compiled `is` executes membership through this module directly. It never
//! dispatches a user-visible selector, so an overriding `is` method cannot
//! change a type-test result. Reflection-facing validation is a separate,
//! capability-checked entry point and must share this relation rather than
//! re-implementing it.

use crate::heap::{ClassId, Object};
use crate::method::{MemberVisibility, MethodObject};
use crate::typing::handle::MetadataPoolId;
use crate::typing::inspect;
use crate::value::Value;
use crate::vm::VM;
use std::collections::{HashMap, HashSet};
use telos_modules::ModuleId;
use telos_type_meta::declaration::{
    CallableParameterRoleRef, CallableSemanticRecord, PublishedTypeSlot, RestModeRef,
};
use telos_type_meta::identity::StableDeclarationRef;
use telos_type_meta::type_node::{StaticArgumentRef, TypeNode, TypeNodeId};

/// Compiler-certified target template and lexical viewer for reified membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReifiedTypeTestSpec {
    /// Target instantiated in the active frame's type environment.
    pub target: crate::typing::RuntimeTypeRecipe,
    /// Authority for viewer-relative behavioral membership.
    pub viewer: ModuleId,
}

/// Certified runtime specification for a ground `is` / `is not` over structural
/// surfaces (and optional residual nominal classes in a union).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SurfaceTestSpec {
    pub classes: Box<[StableDeclarationRef]>,
    pub surfaces: Box<[SurfaceRowSpec]>,
    pub viewer: ModuleId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRowSpec {
    pub entries: Box<[SurfaceEntrySpec]>,
    pub closed: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceEntrySpec {
    pub selector: Box<str>,
    pub optional: bool,
    pub arms: Box<[SurfaceArmSpec]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceArmSpec {
    pub is_final: bool,
    pub generic_arity: usize,
    pub parameters: Box<[SurfaceParamSpec]>,
    pub return_type: SurfaceTypeSpec,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceParamSpec {
    pub label: Option<Box<str>>,
    pub rest: SurfaceRestMode,
    pub ty: SurfaceTypeSpec,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceRestMode {
    None,
    Positional,
    Labeled,
    Complete,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceTypeSpec {
    Any,
    Never,
    Unit,
    Dynamic,
    Nominal {
        declaration: StableDeclarationRef,
        args: Box<[SurfaceTypeSpec]>,
    },
    Surface(SurfaceRowSpec),
    RecursiveSelf(u32),
    Union(Box<[SurfaceTypeSpec]>),
    Tuple(Box<[SurfaceTypeSpec]>),
    Callable {
        params: Box<[SurfaceTypeSpec]>,
        return_type: Box<SurfaceTypeSpec>,
    },
    Other,
}

/// Returns whether `value`'s runtime class is `class` or inherits from it.
///
/// This is complete membership evidence only for a non-generic runtime class
/// declaration, which is the only nominal plan the checker certifies.
pub(crate) fn value_in_class_ancestry(vm: &VM, value: Value, class: ClassId) -> bool {
    let mut current = Some(value.class(vm));
    while let Some(candidate) = current {
        if candidate == class {
            return true;
        }
        current = vm.heap.class(candidate).superclass;
    }
    false
}

/// Returns whether `value` satisfies `spec` (`REIFY-TYPETEST`:
/// `TypeDescriptor.of(value).surface(viewedFrom: viewer) <: P`, or nominal
/// union member ancestry). Never dispatches a user `is` selector.
pub(crate) fn value_satisfies_surface(vm: &VM, value: Value, spec: &SurfaceTestSpec) -> bool {
    for decl in spec.classes.iter() {
        if let Some(class_id) = vm.typing_registry.resolve_nominal(decl)
            && value_in_class_ancestry(vm, value, class_id)
        {
            return true;
        }
    }
    let viewer_module_obj = vm.module_registry.get(&spec.viewer).map(|r| r.object);
    let is_class_side = value
        .as_obj()
        .is_some_and(|id| matches!(vm.heap.get(id), Object::Class(_)));
    let runtime_class = value.class(vm);

    spec.surfaces.iter().any(|surface| {
        let mut visited = HashSet::new();
        let mut sub_stack = Vec::new();
        let mut sup_stack = Vec::new();
        class_satisfies_surface_row(
            vm,
            runtime_class,
            is_class_side,
            viewer_module_obj,
            surface,
            &mut sub_stack,
            &mut sup_stack,
            &mut visited,
        )
    })
}

fn class_satisfies_surface_row(
    vm: &VM,
    runtime_class: ClassId,
    is_class_side: bool,
    viewer_module_obj: Option<crate::heap::ObjRef>,
    surface: &SurfaceRowSpec,
    sub_stack: &mut Vec<SurfaceRowSpec>,
    sup_stack: &mut Vec<SurfaceRowSpec>,
    visited: &mut HashSet<(SurfaceTypeSpec, SurfaceTypeSpec)>,
) -> bool {
    let mut visible_methods: HashMap<Box<str>, (ClassId, bool)> = HashMap::new();
    let mut current = Some(runtime_class);
    while let Some(class_id) = current {
        let class_obj = vm.heap.class(class_id);
        for (sym, binding) in vm.dispatch_world.local_methods(class_id) {
            let selector = vm.resolve_symbol(sym);
            if visible_methods.contains_key(selector) {
                continue;
            }
            let method = vm.heap.method(binding.head());
            if method_visible_to_viewer(method, viewer_module_obj) {
                let owner_class = method.holder.unwrap_or(class_id);
                let owner_is_class_side = is_class_side && class_id == runtime_class;
                visible_methods.insert(selector.into(), (owner_class, owner_is_class_side));
            }
        }
        current = class_obj.superclass;
    }

    satisfies_surface_row(vm, &visible_methods, viewer_module_obj, surface, sub_stack, sup_stack, visited)
}

fn method_visible_to_viewer(method: &MethodObject, viewer_module_obj: Option<crate::heap::ObjRef>) -> bool {
    match method.visibility {
        MemberVisibility::Public => true,
        MemberVisibility::Module => viewer_module_obj.is_some() && method.origin.module == viewer_module_obj,
        MemberVisibility::Private | MemberVisibility::Protected | MemberVisibility::Package | MemberVisibility::Internal => false,
    }
}

fn satisfies_surface_row(
    vm: &VM,
    visible_methods: &HashMap<Box<str>, (ClassId, bool)>,
    viewer_module_obj: Option<crate::heap::ObjRef>,
    surface: &SurfaceRowSpec,
    sub_stack: &mut Vec<SurfaceRowSpec>,
    sup_stack: &mut Vec<SurfaceRowSpec>,
    visited: &mut HashSet<(SurfaceTypeSpec, SurfaceTypeSpec)>,
) -> bool {
    if surface.closed {
        for selector in visible_methods.keys() {
            if !surface.entries.iter().any(|entry| entry.selector == *selector) {
                return false;
            }
        }
    }
    sup_stack.push(surface.clone());
    let ok = surface.entries.iter().all(|entry| {
        let Some(&(owner_class, is_class_side)) = visible_methods.get(&entry.selector) else {
            return entry.optional;
        };
        entry_satisfied(vm, owner_class, is_class_side, viewer_module_obj, &entry.selector, &entry.arms, sub_stack, sup_stack, visited)
    });
    sup_stack.pop();
    ok
}

fn entry_satisfied(
    vm: &VM,
    owner_class: ClassId,
    is_class_side: bool,
    viewer_module_obj: Option<crate::heap::ObjRef>,
    selector: &str,
    required_arms: &[SurfaceArmSpec],
    sub_stack: &mut Vec<SurfaceRowSpec>,
    sup_stack: &mut Vec<SurfaceRowSpec>,
    visited: &mut HashSet<(SurfaceTypeSpec, SurfaceTypeSpec)>,
) -> bool {
    let Some((pool, callable_rec)) = lookup_callable_record(vm, owner_class, is_class_side, selector) else {
        // A selector alone cannot establish its parameter and result contracts.
        return false;
    };
    let Some(offered_arm) = arm_from_callable_record(vm, pool, callable_rec) else {
        return false;
    };
    required_arms.iter().all(|req_arm| {
        if req_arm.is_final && !offered_arm.is_final {
            return false;
        }
        arm_is_subtype(vm, viewer_module_obj, &offered_arm, req_arm, sub_stack, sup_stack, visited)
    })
}

fn lookup_callable_record<'a>(
    vm: &'a VM,
    owner_class: ClassId,
    is_class_side: bool,
    selector: &str,
) -> Option<(MetadataPoolId, &'a CallableSemanticRecord)> {
    let mut current = Some(owner_class);
    while let Some(class_id) = current {
        if let Some((pool, decl)) = inspect::declaration_record_for_class(&vm.typing_registry, class_id) {
            let callables = if is_class_side {
                &decl.class_callables
            } else {
                &decl.instance_callables
            };
            if let Some(loaded) = vm.typing_registry.get_pool(pool) {
                for rec in loaded.bundle.callables.iter() {
                    if rec.callable.selector.as_ref() == selector && callables.contains(&rec.callable) {
                        return Some((pool, rec));
                    }
                }
            }
        }
        current = vm.heap.class(class_id).superclass;
    }
    None
}

fn arm_from_callable_record(vm: &VM, pool: MetadataPoolId, rec: &CallableSemanticRecord) -> Option<SurfaceArmSpec> {
    let loaded = vm.typing_registry.get_pool(pool)?;
    let generic_arity = rec
        .generic_signature
        .and_then(|id| loaded.bundle.generic_signatures.get(id.0 as usize))
        .map_or(0, |sig| sig.parameters.len());
    let mut params = Vec::with_capacity(rec.parameters.len());
    for param in rec.parameters.iter() {
        let rest = match &param.role {
            Some(CallableParameterRoleRef::Rest { mode, .. }) => match mode {
                RestModeRef::Positional | RestModeRef::Anonymous => SurfaceRestMode::Positional,
                RestModeRef::Labeled | RestModeRef::Named => SurfaceRestMode::Labeled,
                RestModeRef::Complete => SurfaceRestMode::Complete,
                RestModeRef::None => SurfaceRestMode::None,
            },
            _ => match param.rest {
                RestModeRef::Positional | RestModeRef::Anonymous => SurfaceRestMode::Positional,
                RestModeRef::Labeled | RestModeRef::Named => SurfaceRestMode::Labeled,
                RestModeRef::Complete => SurfaceRestMode::Complete,
                RestModeRef::None => SurfaceRestMode::None,
            },
        };
        let ty = match &param.ty {
            PublishedTypeSlot::Known { form, .. } => type_spec_from_node(vm, pool, *form),
            PublishedTypeSlot::Dynamic { .. } => SurfaceTypeSpec::Dynamic,
            PublishedTypeSlot::Unknown { .. } | PublishedTypeSlot::Unavailable { .. } => SurfaceTypeSpec::Other,
        };
        params.push(SurfaceParamSpec {
            label: param.external_label.clone(),
            rest,
            ty,
        });
    }
    let ret_slot = rec.declared_return_type.as_ref().unwrap_or(&rec.return_type);
    let return_type = match ret_slot {
        PublishedTypeSlot::Known { form, .. } => type_spec_from_node(vm, pool, *form),
        PublishedTypeSlot::Dynamic { .. } => SurfaceTypeSpec::Dynamic,
        PublishedTypeSlot::Unknown { .. } | PublishedTypeSlot::Unavailable { .. } => SurfaceTypeSpec::Other,
    };
    Some(SurfaceArmSpec {
        is_final: rec.is_final == Some(true),
        generic_arity,
        parameters: params.into_boxed_slice(),
        return_type,
    })
}

fn type_spec_from_node(vm: &VM, pool: MetadataPoolId, node_id: TypeNodeId) -> SurfaceTypeSpec {
    let Some(loaded) = vm.typing_registry.get_pool(pool) else {
        return SurfaceTypeSpec::Other;
    };
    let Some(entry) = loaded.bundle.types.get(node_id.0 as usize) else {
        return SurfaceTypeSpec::Other;
    };
    match &entry.form {
        TypeNode::Any => SurfaceTypeSpec::Any,
        TypeNode::Never => SurfaceTypeSpec::Never,
        TypeNode::Unit => SurfaceTypeSpec::Unit,
        TypeNode::Nominal { declaration } => SurfaceTypeSpec::Nominal {
            declaration: declaration.clone(),
            args: Box::new([]),
        },
        TypeNode::Applied { origin, arguments } => {
            let origin_spec = type_spec_from_node(vm, pool, *origin);
            if let SurfaceTypeSpec::Nominal { declaration, .. } = origin_spec {
                let args = arguments
                    .iter()
                    .map(|arg| match arg {
                        StaticArgumentRef::Term(t) => type_spec_from_node(vm, pool, *t),
                        StaticArgumentRef::DynamicType => SurfaceTypeSpec::Dynamic,
                        _ => SurfaceTypeSpec::Other,
                    })
                    .collect();
                SurfaceTypeSpec::Nominal { declaration, args }
            } else {
                SurfaceTypeSpec::Other
            }
        }
        TypeNode::Union(members) => SurfaceTypeSpec::Union(
            members.iter().map(|m| type_spec_from_node(vm, pool, *m)).collect(),
        ),
        TypeNode::Tuple(elements) => SurfaceTypeSpec::Tuple(
            elements.iter().map(|e| type_spec_from_node(vm, pool, e.ty)).collect(),
        ),
        TypeNode::Callable(c) => SurfaceTypeSpec::Callable {
            params: c.parameters.iter().map(|p| type_spec_from_node(vm, pool, p.ty)).collect(),
            return_type: Box::new(type_spec_from_node(vm, pool, c.return_type)),
        },
        _ => SurfaceTypeSpec::Other,
    }
}

fn arm_is_subtype(
    vm: &VM,
    viewer_module_obj: Option<crate::heap::ObjRef>,
    sub: &SurfaceArmSpec,
    sup: &SurfaceArmSpec,
    sub_stack: &mut Vec<SurfaceRowSpec>,
    sup_stack: &mut Vec<SurfaceRowSpec>,
    visited: &mut HashSet<(SurfaceTypeSpec, SurfaceTypeSpec)>,
) -> bool {
    if sub.generic_arity != sup.generic_arity || sub.parameters.len() != sup.parameters.len() {
        return false;
    }
    for (sub_p, sup_p) in sub.parameters.iter().zip(sup.parameters.iter()) {
        if sub_p.rest != sup_p.rest || sub_p.label != sup_p.label {
            return false;
        }
        // Contravariant parameter types: sup_p.ty <: sub_p.ty
        if !type_is_subtype(vm, viewer_module_obj, &sup_p.ty, &sub_p.ty, sup_stack, sub_stack, visited) {
            return false;
        }
    }
    // Covariant return type: sub.return_type <: sup.return_type
    type_is_subtype(vm, viewer_module_obj, &sub.return_type, &sup.return_type, sub_stack, sup_stack, visited)
}

fn type_is_subtype(
    vm: &VM,
    viewer_module_obj: Option<crate::heap::ObjRef>,
    sub: &SurfaceTypeSpec,
    sup: &SurfaceTypeSpec,
    sub_stack: &mut Vec<SurfaceRowSpec>,
    sup_stack: &mut Vec<SurfaceRowSpec>,
    visited: &mut HashSet<(SurfaceTypeSpec, SurfaceTypeSpec)>,
) -> bool {
    if sub == sup {
        return true;
    }
    let resolved_sub = match sub {
        SurfaceTypeSpec::RecursiveSelf(depth) => {
            let idx = sub_stack.len().checked_sub(1 + (*depth as usize));
            idx.and_then(|i| sub_stack.get(i)).cloned().map(SurfaceTypeSpec::Surface)
        }
        _ => None,
    };
    let resolved_sup = match sup {
        SurfaceTypeSpec::RecursiveSelf(depth) => {
            let idx = sup_stack.len().checked_sub(1 + (*depth as usize));
            idx.and_then(|i| sup_stack.get(i)).cloned().map(SurfaceTypeSpec::Surface)
        }
        _ => None,
    };
    let sub_ref = resolved_sub.as_ref().unwrap_or(sub);
    let sup_ref = resolved_sup.as_ref().unwrap_or(sup);

    let key = (sub_ref.clone(), sup_ref.clone());
    if !visited.insert(key.clone()) {
        return true;
    }

    let ok = match (sub_ref, sup_ref) {
        (SurfaceTypeSpec::Never, _) | (_, SurfaceTypeSpec::Any) => true,
        (SurfaceTypeSpec::Dynamic, _) | (_, SurfaceTypeSpec::Dynamic) => true,
        (SurfaceTypeSpec::Union(members), _) => {
            members.iter().all(|m| type_is_subtype(vm, viewer_module_obj, m, sup_ref, sub_stack, sup_stack, visited))
        }
        (_, SurfaceTypeSpec::Union(members)) => {
            members.iter().any(|m| type_is_subtype(vm, viewer_module_obj, sub_ref, m, sub_stack, sup_stack, visited))
        }
        (
            SurfaceTypeSpec::Nominal {
                declaration: sub_decl,
                args: sub_args,
            },
            SurfaceTypeSpec::Nominal {
                declaration: sup_decl,
                args: sup_args,
            },
        ) => {
            if sub_decl == sup_decl {
                sub_args.len() == sup_args.len()
                    && sub_args
                        .iter()
                        .zip(sup_args.iter())
                        .all(|(a, b)| {
                            type_is_subtype(vm, viewer_module_obj, a, b, sub_stack, sup_stack, visited)
                                && type_is_subtype(vm, viewer_module_obj, b, a, sup_stack, sub_stack, visited)
                        })
            } else if sub_args.is_empty() && sup_args.is_empty() {
                if let (Some(sub_cls), Some(sup_cls)) = (
                    vm.typing_registry.resolve_nominal(sub_decl),
                    vm.typing_registry.resolve_nominal(sup_decl),
                ) {
                    let mut cur = vm.heap.class(sub_cls).superclass;
                    let mut found = false;
                    while let Some(c) = cur {
                        if c == sup_cls {
                            found = true;
                            break;
                        }
                        cur = vm.heap.class(c).superclass;
                    }
                    found
                } else {
                    false
                }
            } else {
                false
            }
        }
        (SurfaceTypeSpec::Nominal { declaration: sub_decl, .. }, SurfaceTypeSpec::Surface(sup_row)) => {
            if let Some(sub_cls) = vm.typing_registry.resolve_nominal(sub_decl) {
                class_satisfies_surface_row(vm, sub_cls, false, viewer_module_obj, sup_row, sub_stack, sup_stack, visited)
            } else {
                false
            }
        }
        (SurfaceTypeSpec::Surface(sub_row), SurfaceTypeSpec::Surface(sup_row)) => {
            surface_row_is_subtype(vm, viewer_module_obj, sub_row, sup_row, sub_stack, sup_stack, visited)
        }
        (SurfaceTypeSpec::Tuple(a), SurfaceTypeSpec::Tuple(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|(x, y)| type_is_subtype(vm, viewer_module_obj, x, y, sub_stack, sup_stack, visited))
        }
        (
            SurfaceTypeSpec::Callable {
                params: a_params,
                return_type: a_ret,
            },
            SurfaceTypeSpec::Callable {
                params: b_params,
                return_type: b_ret,
            },
        ) => {
            a_params.len() == b_params.len()
                && a_params
                    .iter()
                    .zip(b_params.iter())
                    .all(|(ap, bp)| type_is_subtype(vm, viewer_module_obj, bp, ap, sup_stack, sub_stack, visited))
                && type_is_subtype(vm, viewer_module_obj, a_ret, b_ret, sub_stack, sup_stack, visited)
        }
        _ => false,
    };

    visited.remove(&key);
    ok
}

fn surface_row_is_subtype(
    vm: &VM,
    viewer_module_obj: Option<crate::heap::ObjRef>,
    sub: &SurfaceRowSpec,
    sup: &SurfaceRowSpec,
    sub_stack: &mut Vec<SurfaceRowSpec>,
    sup_stack: &mut Vec<SurfaceRowSpec>,
    visited: &mut HashSet<(SurfaceTypeSpec, SurfaceTypeSpec)>,
) -> bool {
    if sup.closed {
        if !sub.closed
            || sub
                .entries
                .iter()
                .any(|e| !sup.entries.iter().any(|s| s.selector == e.selector))
        {
            return false;
        }
    }
    sub_stack.push(sub.clone());
    sup_stack.push(sup.clone());
    let ok = sup.entries.iter().all(|sup_entry| {
        let Some(sub_entry) = sub.entries.iter().find(|e| e.selector == sup_entry.selector) else {
            return sup_entry.optional && sub.closed;
        };
        if sub_entry.optional && !sup_entry.optional {
            return false;
        }
        sup_entry.arms.iter().all(|sup_arm| {
            sub_entry
                .arms
                .iter()
                .filter(|sub_arm| sub_arm.is_final || !sup_arm.is_final)
                .any(|sub_arm| arm_is_subtype(vm, viewer_module_obj, sub_arm, sup_arm, sub_stack, sup_stack, visited))
        })
    });
    sup_stack.pop();
    sub_stack.pop();
    ok
}

/// Exact membership of an interception capability. `Invocation` and
/// `Proceed` are invariant, so an applied target matches only when its origin
/// is the capability class and every index is equivalent.
fn interception_membership(vm: &VM, value: Value, target: crate::typing::RuntimeTypeRef) -> Option<ReflectedMembership> {
    let Some(crate::heap::Object::Interception(object)) = value.as_obj().and_then(|id| vm.heap.try_get(id)) else {
        return None;
    };
    let origin = crate::typing::inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if origin != object.class {
        return None;
    }
    let arguments = crate::typing::inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if arguments.is_empty() {
        // The unapplied capability class: ordinary nominal membership decides.
        return None;
    }
    let exact = arguments.len() == object.indices.len()
        && arguments.iter().zip(object.indices.iter()).all(|(expected, actual)| {
            crate::typing::inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, *expected, *actual)
        });
    Some(if exact { ReflectedMembership::Member } else { ReflectedMembership::NotMember })
}

/// Runtime membership result for typed reflection filters.
pub(crate) enum ReflectedMembership {
    Member,
    NotMember,
    /// The current runtime has no complete membership plan for this target
    /// shape. Reflection must not turn that absence into a negative answer.
    Unavailable,
}

/// Checks one retained reflection value against a reified generic target.
///
/// Exact runtime type equality is authoritative for specialized data values.
/// A non-generic nominal target uses the one canonical class-ancestry
/// membership kernel. Applied/structural targets can prove an obvious negative
/// when their nominal origins are unrelated; otherwise the runtime lacks a
/// complete generic membership plan and reports Unavailable.
pub(crate) fn reflected_value_membership(
    vm: &mut VM,
    value: Value,
    target: crate::typing::RuntimeTypeRef,
) -> ReflectedMembership {
    if let crate::typing::RuntimeTypeRef::Base { pool, node } = target
        && let Some(form) = vm
            .typing_registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
            .map(|entry| &entry.form)
    {
        match form {
            telos_type_meta::type_node::TypeNode::Any => return ReflectedMembership::Member,
            telos_type_meta::type_node::TypeNode::Never => return ReflectedMembership::NotMember,
            _ => {}
        }
    }
    if let Some(member) = interception_membership(vm, value, target) {
        return member;
    }
    let actual = crate::typing::reify::runtime_type_of_value(vm, value);
    if crate::typing::inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, actual, target) {
        return ReflectedMembership::Member;
    }
    if let Some(member) = crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual, target) {
        return if member { ReflectedMembership::Member } else { ReflectedMembership::NotMember };
    }

    if let Some(target_class) = crate::typing::inspect::nominal_class(&vm.runtime_typing_context, &vm.typing_registry, target) {
        return if crate::typing::membership::value_in_class_ancestry(vm, value, target_class) {
            ReflectedMembership::Member
        } else {
            ReflectedMembership::NotMember
        };
    }

    let actual_origin = crate::typing::inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, actual);
    let target_origin = crate::typing::inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target);
    if let (Some(actual_origin), Some(target_origin)) = (actual_origin, target_origin) {
        let mut current = Some(actual_origin);
        let mut related = false;
        while let Some(class) = current {
            if class == target_origin { related = true; break; }
            current = vm.heap.class(class).superclass;
        }
        if !related {
            return ReflectedMembership::NotMember;
        }
    }

    ReflectedMembership::Unavailable
}


/// Executes a compiler-certified generic type test in the active frame.
/// Missing or erased witnesses fail explicitly before a Boolean is published.
pub(crate) fn value_satisfies_reified(
    vm: &mut VM,
    value: Value,
    spec: &ReifiedTypeTestSpec,
    environment: crate::typing::RuntimeTypeEnvironmentId,
) -> Result<bool, crate::error::RuntimeError> {
    let env = vm.runtime_type_environments.get(environment).cloned()
        .ok_or_else(|| crate::error::RuntimeError::Internal("missing type-test frame environment".into()))?;
    let target = crate::typing::instantiate_ground_type_recipe(spec.target, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| crate::error::RuntimeError::Message("type-test target has no ground runtime witness in this frame".into()))?;
    match reflected_value_membership(vm, value, target) {
        ReflectedMembership::Member => Ok(true),
        ReflectedMembership::NotMember => Ok(false),
        ReflectedMembership::Unavailable => Err(crate::error::RuntimeError::Message(
            "type-test target requires unavailable runtime membership evidence".into(),
        )),
    }
}
