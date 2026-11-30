//! Canonical runtime value-membership relation for compiler-certified type
//! tests (`docs/spec/lang/typing/type-tests.md` §9, §20–22, §29, §31).
//!
//! Compiled `is` executes membership through this module directly. It never
//! dispatches a user-visible selector, so an overriding `is` method cannot
//! change a type-test result. Reflection-facing validation is a separate,
//! capability-checked entry point and shares this relation rather than
//! re-implementing it.

use crate::error::RuntimeError;
use crate::heap::{ClassId, ObjRef, Object, TypingPayload};
use crate::method::MethodRoute;
use crate::typing::environment::{RuntimeTypeEnvironment, RuntimeTypeEnvironmentId, instantiate_ground_type_recipe};
use crate::typing::handle::{MetadataPoolId, RuntimeSemanticHandle};
use crate::typing::overlay::RuntimeOverlayTypeNode;
use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef, inspect, reify, relation};
use crate::value::Value;
use crate::vm::VM;
use num_bigint::BigInt;
use std::collections::{HashMap, HashSet};
use telos_common::selector::{Selector, SelectorPattern};
use telos_modules::ModuleId;
use telos_semantic::field_key::FieldKey;
use telos_semantic::identity::VariantId;
use telos_semantic::metadata::stable_identity::{from_field_key_ref, from_stable_module};
use telos_semantic::scalar::StaticInt;
use telos_type_meta::identity::StableDeclarationRef;
use telos_type_meta::static_value::{StaticSequenceFamilyRef, StaticValueNode, StaticValueNodeId};
use telos_type_meta::type_node::{
    AnonymousRecordRemainderRef, AnonymousTupleRemainderRef, GeneralRecordTailRef, StructuralMemberPresenceRef, TupleElementRef, TypeNode,
};

/// Compiler-certified target template and lexical viewer for reified membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReifiedTypeTestSpec {
    /// Target instantiated in the active frame's type environment.
    pub target: RuntimeTypeRecipe,
    /// Authority for viewer-relative behavioral membership.
    pub viewer: ModuleId,
}

/// Certified runtime specification for `is` / `is not` involving structural
/// surfaces, surface-bearing compounds, or mixed unions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SurfaceTestSpec {
    pub classes: Box<[StableDeclarationRef]>,
    pub reified: Box<[RuntimeTypeRecipe]>,
    pub surfaces: Box<[SurfaceRowSpec]>,
    pub terms: Box<[SurfaceTypeTerm]>,
    pub viewer: ModuleId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRowSpec {
    pub is_recursive: bool,
    pub entries: Box<[SurfaceEntrySpec]>,
    pub rest_entries: Box<[SurfaceRestEntrySpec]>,
    pub closed: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceEntrySpec {
    pub selector: Box<str>,
    pub optional: bool,
    pub arms: Box<[SurfaceArmSpec]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRestEntrySpec {
    pub pattern: SelectorPattern,
    pub optional: bool,
    pub arms: Box<[SurfaceArmSpec]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceArmSpec {
    pub is_final: bool,
    pub routable: bool,
    pub parameters: Box<[SurfaceParamSpec]>,
    pub return_type: SurfaceTypeTerm,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceParamSpec {
    pub label: Option<Box<str>>,
    pub rest: SurfaceRestMode,
    pub ty: SurfaceTypeTerm,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceRestMode {
    None,
    Positional,
    Labeled,
    Complete,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceTupleElementSpec {
    pub label: Option<Box<str>>,
    pub ty: SurfaceTypeTerm,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceTupleRemainderSpec {
    None,
    Unconstrained,
    Typed(Box<SurfaceTypeTerm>),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRecordFieldSpec {
    pub key: FieldKey,
    pub ty: SurfaceTypeTerm,
    pub optional: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceRecordTailSpec {
    Closed,
    AnonymousUnconstrained {
        key_type: Box<SurfaceTypeTerm>,
    },
    AnonymousTyped {
        key_type: Box<SurfaceTypeTerm>,
        value_type: Box<SurfaceTypeTerm>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRecordSpec {
    pub fields: Box<[SurfaceRecordFieldSpec]>,
    pub tail: SurfaceRecordTailSpec,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceStaticValueSpec {
    Unit,
    Bool(bool),
    Char(char),
    Int(StaticInt),
    FloatBits(u64),
    String(Box<str>),
    Symbol(Box<str>),
    SelectorPattern(Box<str>),
    Type(Box<SurfaceTypeTerm>),
    Tuple(Box<[SurfaceStaticValueSpec]>),
    Sequence {
        result_type: Box<SurfaceTypeTerm>,
        elements: Box<[SurfaceStaticValueSpec]>,
    },
    Record(Box<[(FieldKey, SurfaceStaticValueSpec)]>),
    Data {
        declaration: StableDeclarationRef,
        result_type: Box<SurfaceTypeTerm>,
        components: Box<[(u32, SurfaceStaticValueSpec)]>,
    },
    Variant {
        variant: telos_type_meta::identity::StableVariantRef,
        result_type: Box<SurfaceTypeTerm>,
        fields: Box<[(u32, SurfaceStaticValueSpec)]>,
    },
    Pack {
        positionals: Box<[SurfaceStaticValueSpec]>,
        labeled: Box<[(Box<str>, SurfaceStaticValueSpec)]>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceStaticArgument {
    Term(SurfaceTypeTerm),
    RecordRow(SurfaceRecordSpec),
    Value(SurfaceStaticValueSpec),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceTypeTerm {
    Reified(RuntimeTypeRecipe),
    Surface(SurfaceRowSpec),
    RecursiveSelf(u32),
    Applied {
        origin: Box<SurfaceTypeTerm>,
        arguments: Box<[SurfaceStaticArgument]>,
    },
    ExactCase {
        declaration: StableDeclarationRef,
        selector: Box<str>,
        enum_type: Box<SurfaceTypeTerm>,
    },
    Union(Box<[SurfaceTypeTerm]>),
    Tuple {
        elements: Box<[SurfaceTupleElementSpec]>,
        positional_remainder: SurfaceTupleRemainderSpec,
        labeled_remainder: SurfaceTupleRemainderSpec,
    },
    Pack {
        elements: Box<[SurfaceTupleElementSpec]>,
        positional_remainder: SurfaceTupleRemainderSpec,
        labeled_remainder: SurfaceTupleRemainderSpec,
    },
    Record(SurfaceRecordSpec),
    Callable {
        parameters: Box<[SurfaceParamSpec]>,
        return_type: Box<SurfaceTypeTerm>,
    },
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

/// Runtime membership result for typed reflection filters and type tests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReflectedMembership {
    Member,
    NotMember,
    /// The runtime has no complete membership plan for this target shape.
    /// Consumers must not turn absence of evidence into a negative answer.
    Unavailable,
}

impl ReflectedMembership {
    fn from_bool(matched: bool) -> Self {
        if matched { Self::Member } else { Self::NotMember }
    }
}

fn any_membership<I>(items: I, mut check: impl FnMut(I::Item) -> ReflectedMembership) -> ReflectedMembership
where
    I: IntoIterator,
{
    let mut saw_unavailable = false;
    for item in items {
        match check(item) {
            ReflectedMembership::Member => return ReflectedMembership::Member,
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }
    if saw_unavailable {
        ReflectedMembership::Unavailable
    } else {
        ReflectedMembership::NotMember
    }
}

fn all_membership<I>(items: I, mut check: impl FnMut(I::Item) -> ReflectedMembership) -> ReflectedMembership
where
    I: IntoIterator,
{
    let mut saw_unavailable = false;
    for item in items {
        match check(item) {
            ReflectedMembership::Member => {}
            ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }
    if saw_unavailable {
        ReflectedMembership::Unavailable
    } else {
        ReflectedMembership::Member
    }
}

fn value_matches_bigint(vm: &VM, value: Value, expected: &BigInt) -> bool {
    if let Some(i) = value.as_int() {
        return BigInt::from(i) == *expected;
    }
    value.as_obj().and_then(|id| vm.heap.as_large_int(id)).is_some_and(|actual| actual == expected)
}

fn reified_value_type_ref(vm: &mut VM, value: Value) -> Option<RuntimeTypeRef> {
    let obj_id = value.as_obj()?;
    match vm.heap.get(obj_id) {
        Object::Class(_) => Some(inspect::nominal_overlay(&mut vm.runtime_typing_context, obj_id)),
        Object::Typing(typing) => match &typing.payload {
            TypingPayload::Descriptor {
                handle: RuntimeSemanticHandle::Type(ty),
                ..
            }
            | TypingPayload::RuntimeDescriptor {
                handle: RuntimeSemanticHandle::Type(ty),
            } => Some(*ty),
            _ => None,
        },
        _ => None,
    }
}

fn field_key_to_value(vm: &mut VM, key: &FieldKey) -> Value {
    match key {
        FieldKey::Symbol(s) => Value::symbol(vm.interner.intern(s)),
        FieldKey::String(s) => Value::obj(vm.heap.alloc_string((&**s).into())),
        FieldKey::Bool(b) => Value::bool(*b),
        FieldKey::Int(i) => {
            let big = i.to_bigint();
            if let Ok(small) = i64::try_from(&big) {
                Value::int(small)
            } else {
                Value::obj(vm.heap.alloc(Object::LargeInt(big)))
            }
        }
    }
}

/// Exact membership of an interception capability. `Invocation` and
/// `Proceed` are invariant, so an applied target matches only when its origin
/// is the capability class and every index is equivalent.
fn interception_membership(vm: &VM, value: Value, target: RuntimeTypeRef) -> Option<ReflectedMembership> {
    let Some(Object::Interception(object)) = value.as_obj().and_then(|id| vm.heap.try_get(id)) else {
        return None;
    };
    let origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if origin != object.class {
        return None;
    }
    let arguments = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if arguments.is_empty() {
        return None;
    }
    let exact = arguments.len() == object.indices.len()
        && arguments
            .iter()
            .zip(object.indices.iter())
            .all(|(expected, actual)| inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, *expected, *actual));
    Some(ReflectedMembership::from_bool(exact))
}

#[derive(Clone, Copy)]
enum ProductKind {
    Tuple,
    Pack,
}

#[derive(Clone)]
enum ProductRemainder<T> {
    None,
    Unconstrained,
    Typed(T),
}

fn check_structural_product<T: Clone>(
    vm: &mut VM,
    value: Value,
    kind: ProductKind,
    expected_elements: &[(Option<Box<str>>, T)],
    pos_remainder: ProductRemainder<T>,
    lab_remainder: ProductRemainder<T>,
    mut check_elem: impl FnMut(&mut VM, Value, &T) -> ReflectedMembership,
) -> ReflectedMembership {
    let (actual_pos, actual_lab_raw) = match kind {
        ProductKind::Tuple => {
            let Some(view) = vm.tuple_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            (view.positionals(), view.labeled_entries())
        }
        ProductKind::Pack => {
            let Some(view) = vm.pack_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            (view.positionals(), view.labeled_entries())
        }
    };
    let actual_lab: Vec<(Box<str>, Value)> = actual_lab_raw
        .into_iter()
        .map(|(sym, val)| (Box::<str>::from(vm.interner.lookup(sym)), val))
        .collect();

    let expected_pos: Vec<&T> = expected_elements.iter().filter_map(|(lbl, t)| lbl.is_none().then_some(t)).collect();
    let expected_lab: Vec<(&str, &T)> = expected_elements.iter().filter_map(|(lbl, t)| lbl.as_deref().map(|name| (name, t))).collect();

    if actual_pos.len() < expected_pos.len() {
        return ReflectedMembership::NotMember;
    }
    match pos_remainder {
        ProductRemainder::None if actual_pos.len() != expected_pos.len() => {
            return ReflectedMembership::NotMember;
        }
        _ => {}
    }
    for (name, _) in &expected_lab {
        if !actual_lab.iter().any(|(actual_name, _)| &**actual_name == *name) {
            return ReflectedMembership::NotMember;
        }
    }
    if matches!(lab_remainder, ProductRemainder::None)
        && actual_lab
            .iter()
            .any(|(actual_name, _)| !expected_lab.iter().any(|(name, _)| *name == &**actual_name))
    {
        return ReflectedMembership::NotMember;
    }

    let fixed_pos_check = all_membership(expected_pos.iter().enumerate(), |(idx, expected_ty)| {
        check_elem(vm, actual_pos[idx], expected_ty)
    });
    if fixed_pos_check == ReflectedMembership::NotMember {
        return ReflectedMembership::NotMember;
    }

    let tail_pos_check = match &pos_remainder {
        ProductRemainder::None | ProductRemainder::Unconstrained => ReflectedMembership::Member,
        ProductRemainder::Typed(rem_ty) => all_membership(actual_pos.iter().skip(expected_pos.len()), |val| check_elem(vm, *val, rem_ty)),
    };
    if tail_pos_check == ReflectedMembership::NotMember {
        return ReflectedMembership::NotMember;
    }

    let fixed_lab_check = all_membership(expected_lab.iter(), |(name, expected_ty)| {
        let val = actual_lab
            .iter()
            .find(|(actual_name, _)| &**actual_name == *name)
            .map(|(_, val)| *val)
            .expect("presence verified above");
        check_elem(vm, val, expected_ty)
    });
    if fixed_lab_check == ReflectedMembership::NotMember {
        return ReflectedMembership::NotMember;
    }

    let tail_lab_check = match &lab_remainder {
        ProductRemainder::None | ProductRemainder::Unconstrained => ReflectedMembership::Member,
        ProductRemainder::Typed(rem_ty) => all_membership(
            actual_lab
                .iter()
                .filter(|(actual_name, _)| !expected_lab.iter().any(|(name, _)| *name == &**actual_name)),
            |(_, val)| check_elem(vm, *val, rem_ty),
        ),
    };

    all_membership([fixed_pos_check, tail_pos_check, fixed_lab_check, tail_lab_check], |m| m)
}

#[derive(Clone)]
enum RecordTailCheck<T> {
    Closed,
    OpenParameter,
    Unconstrained { key_type: Option<T> },
    Typed { key_type: Option<T>, value_type: T },
}

fn check_structural_record<T>(
    vm: &mut VM,
    value: Value,
    fields: &[(FieldKey, T, bool)],
    tail: RecordTailCheck<T>,
    mut check_member: impl FnMut(&mut VM, Value, &T) -> ReflectedMembership,
) -> ReflectedMembership {
    let Some(view) = vm.record_view_value(value) else {
        return ReflectedMembership::NotMember;
    };
    let actual_entries = view.entries();

    for (key, _, optional) in fields {
        if !optional && !actual_entries.iter().any(|(k, _)| k == key) {
            return ReflectedMembership::NotMember;
        }
    }

    if matches!(tail, RecordTailCheck::Closed)
        && actual_entries
            .iter()
            .any(|(actual_key, _)| !fields.iter().any(|(expected_key, _, _)| expected_key == actual_key))
    {
        return ReflectedMembership::NotMember;
    }

    let mut saw_unavailable = false;
    for (expected_key, expected_ty, _) in fields {
        if let Some((_, actual_val)) = actual_entries.iter().find(|(k, _)| k == expected_key) {
            match check_member(vm, *actual_val, expected_ty) {
                ReflectedMembership::Member => {}
                ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                ReflectedMembership::Unavailable => saw_unavailable = true,
            }
        }
    }

    let extra_entries = actual_entries
        .iter()
        .filter(|(actual_key, _)| !fields.iter().any(|(expected_key, _, _)| expected_key == actual_key));

    match &tail {
        RecordTailCheck::Closed => {}
        RecordTailCheck::OpenParameter => saw_unavailable = true,
        RecordTailCheck::Unconstrained { key_type } => {
            if let Some(kt) = key_type {
                for (actual_key, _) in extra_entries {
                    let key_val = field_key_to_value(vm, actual_key);
                    match check_member(vm, key_val, kt) {
                        ReflectedMembership::Member => {}
                        ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                        ReflectedMembership::Unavailable => saw_unavailable = true,
                    }
                }
            }
        }
        RecordTailCheck::Typed { key_type, value_type } => {
            for (actual_key, actual_val) in extra_entries {
                if let Some(kt) = key_type {
                    let key_val = field_key_to_value(vm, actual_key);
                    match check_member(vm, key_val, kt) {
                        ReflectedMembership::Member => {}
                        ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                        ReflectedMembership::Unavailable => saw_unavailable = true,
                    }
                }
                match check_member(vm, *actual_val, value_type) {
                    ReflectedMembership::Member => {}
                    ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                    ReflectedMembership::Unavailable => saw_unavailable = true,
                }
            }
        }
    }

    if saw_unavailable {
        ReflectedMembership::Unavailable
    } else {
        ReflectedMembership::Member
    }
}

fn value_matches_static_value_node(vm: &mut VM, value: Value, pool: MetadataPoolId, node_id: StaticValueNodeId) -> ReflectedMembership {
    let Some(node) = vm
        .typing_registry
        .get_pool(pool)
        .and_then(|loaded| loaded.bundle.static_values.get(node_id.0 as usize))
        .map(|entry| entry.node.clone())
    else {
        return ReflectedMembership::Unavailable;
    };

    match node {
        StaticValueNode::Unit => ReflectedMembership::from_bool(value.is_unit()),
        StaticValueNode::Bool(b) => ReflectedMembership::from_bool(value.as_bool() == Some(b)),
        StaticValueNode::Char(c) => ReflectedMembership::from_bool(value.as_char() == Some(c)),
        StaticValueNode::Int(i) => ReflectedMembership::from_bool(value_matches_bigint(vm, value, &i.to_bigint())),
        StaticValueNode::FloatBits(bits) => {
            let expected = f64::from_bits(bits);
            ReflectedMembership::from_bool(value.as_float().is_some_and(|actual| actual == expected))
        }
        StaticValueNode::String(s) => {
            ReflectedMembership::from_bool(value.as_obj().and_then(|id| vm.heap.as_string(id)).is_some_and(|actual| actual.as_str() == &*s))
        }
        StaticValueNode::Symbol(s) => ReflectedMembership::from_bool(value.as_symbol().ok().is_some_and(|sym| vm.interner.lookup(sym) == &*s)),
        StaticValueNode::SelectorPattern(encoded) => {
            let expected = telos_common::selector::SelectorPattern::try_decode_pattern(&encoded).ok();
            ReflectedMembership::from_bool(
                expected.is_some()
                    && value
                        .as_obj()
                        .and_then(|id| vm.heap.as_selector_pattern(id))
                        .is_some_and(|actual| Some(&actual.pattern) == expected.as_ref()),
            )
        }
        StaticValueNode::Type(ty_node) | StaticValueNode::StaticTerm(ty_node) => {
            let Some(actual_ty) = reified_value_type_ref(vm, value) else {
                return ReflectedMembership::NotMember;
            };
            let expected_ty = RuntimeTypeRef::Base { pool, node: ty_node };
            match relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, actual_ty, expected_ty) {
                Some(eq) => ReflectedMembership::from_bool(eq),
                None => ReflectedMembership::Unavailable,
            }
        }
        StaticValueNode::Tuple(expected_elems) => {
            let Some(view) = vm.tuple_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            if view.labeled_len() != 0 || view.positional_len() != expected_elems.len() {
                return ReflectedMembership::NotMember;
            }
            let actual_pos = view.positionals();
            all_membership(actual_pos.into_iter().zip(expected_elems.iter()), |(val, expected_id)| {
                value_matches_static_value_node(vm, val, pool, *expected_id)
            })
        }
        StaticValueNode::Sequence {
            family,
            result_type: _,
            elements,
        } => {
            let Some(obj_id) = value.as_obj() else {
                return ReflectedMembership::NotMember;
            };
            let actual_elems: Vec<Value> = match family {
                StaticSequenceFamilyRef::Array => {
                    let Some(arr) = vm.heap.as_array(obj_id) else {
                        return ReflectedMembership::NotMember;
                    };
                    arr.elements().to_vec()
                }
                StaticSequenceFamilyRef::Vector => {
                    let Some(vec) = vm.heap.as_vector(obj_id) else {
                        return ReflectedMembership::NotMember;
                    };
                    vec.elements().to_vec()
                }
            };
            if actual_elems.len() != elements.len() {
                return ReflectedMembership::NotMember;
            }
            all_membership(actual_elems.into_iter().zip(elements.iter()), |(val, expected_id)| {
                value_matches_static_value_node(vm, val, pool, *expected_id)
            })
        }
        StaticValueNode::Record(fields) => {
            let Some(view) = vm.record_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            if view.len() != fields.len() {
                return ReflectedMembership::NotMember;
            }
            let pairs: Vec<(Option<Value>, StaticValueNodeId)> = fields
                .iter()
                .map(|(k_ref, v_id)| {
                    let key = from_field_key_ref(k_ref);
                    (view.get(&key), *v_id)
                })
                .collect();
            all_membership(pairs, |(actual_opt, expected_id)| match actual_opt {
                Some(actual_val) => value_matches_static_value_node(vm, actual_val, pool, expected_id),
                None => ReflectedMembership::NotMember,
            })
        }
        StaticValueNode::Pack { positionals, labeled } => {
            let Some(view) = vm.pack_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            if view.positional_len() != positionals.len() || view.labeled_len() != labeled.len() {
                return ReflectedMembership::NotMember;
            }
            let actual_pos = view.positionals();
            let actual_lab: Vec<(Box<str>, Value)> = view
                .labeled_entries()
                .into_iter()
                .map(|(sym, val)| (Box::<str>::from(vm.interner.lookup(sym)), val))
                .collect();
            let pos_res = all_membership(actual_pos.into_iter().zip(positionals.iter()), |(val, id)| {
                value_matches_static_value_node(vm, val, pool, *id)
            });
            if pos_res == ReflectedMembership::NotMember {
                return ReflectedMembership::NotMember;
            }
            let lab_res = all_membership(labeled.iter(), |(expected_name, id)| {
                let Some((_, val)) = actual_lab.iter().find(|(actual_name, _)| **actual_name == **expected_name) else {
                    return ReflectedMembership::NotMember;
                };
                value_matches_static_value_node(vm, *val, pool, *id)
            });
            all_membership([pos_res, lab_res], |m| m)
        }
        StaticValueNode::Data {
            owner,
            result_type: _,
            components,
        } => {
            let Some(expected_class) = vm.typing_registry.resolve_nominal(&owner) else {
                return ReflectedMembership::Unavailable;
            };
            if value.class(vm) != expected_class {
                return ReflectedMembership::NotMember;
            }
            let mut pairs = Vec::with_capacity(components.len());
            for (comp_ref, val_id) in components.iter() {
                let Ok(actual_comp) = vm.get_data_component(value, comp_ref.index) else {
                    return ReflectedMembership::NotMember;
                };
                pairs.push((actual_comp, *val_id));
            }
            all_membership(pairs, |(actual_comp, val_id)| value_matches_static_value_node(vm, actual_comp, pool, val_id))
        }
        StaticValueNode::Variant {
            variant,
            result_type: _,
            fields,
        } => {
            let Some(rid) = vm.runtime_variant_of(value) else {
                return ReflectedMembership::NotMember;
            };
            let Some(descriptor) = vm.adt_registry.variant_descriptor(rid) else {
                return ReflectedMembership::Unavailable;
            };
            let Ok(owner_module) = from_stable_module(&variant.owner.module) else {
                return ReflectedMembership::Unavailable;
            };
            let [owner_name] = variant.owner.path.as_ref() else {
                return ReflectedMembership::Unavailable;
            };
            let Ok(expected_selector) = Selector::try_decode_exact(&variant.selector) else {
                return ReflectedMembership::Unavailable;
            };
            let expected_variant = VariantId::new(
                telos_semantic::identity::DeclarationId::new(owner_module, owner_name.clone()),
                expected_selector,
            );
            if descriptor.semantic_id != expected_variant {
                return ReflectedMembership::NotMember;
            }
            let mut pairs = Vec::with_capacity(fields.len());
            for (field_ref, val_id) in fields.iter() {
                let Ok(actual_field) = vm.case_payload_at(value, field_ref.index as usize) else {
                    return ReflectedMembership::NotMember;
                };
                pairs.push((actual_field, *val_id));
            }
            all_membership(pairs, |(actual_field, val_id)| value_matches_static_value_node(vm, actual_field, pool, val_id))
        }
    }
}

enum CallableCheckTarget<'a> {
    Reified(RuntimeTypeRef),
    Surface {
        term: &'a SurfaceTypeTerm,
        resolved_recipes: &'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    },
}

fn single_arm_method_id(vm: &VM, head_id: ObjRef, route_arms: Option<&[Option<ObjRef>]>) -> Option<ObjRef> {
    if let Some(arms) = route_arms {
        let mut active = arms.iter().flatten().copied();
        let first = active.next()?;
        if active.next().is_some() {
            return None;
        }
        return Some(first);
    }
    let head = vm.heap.method(head_id);
    match head.route.as_deref() {
        Some(MethodRoute::Head { arms }) => {
            let mut active = arms.iter().flatten().copied();
            let first = active.next()?;
            if active.next().is_some() {
                return None;
            }
            Some(first)
        }
        _ => Some(head_id),
    }
}

fn check_method_arm_callable(
    vm: &mut VM,
    arm_id: ObjRef,
    receiver: Value,
    right_target: CallableCheckTarget<'_>,
    viewer: Option<&ModuleId>,
) -> ReflectedMembership {
    let Some(call_ref) = vm.typing_registry.method_semantics.get(arm_id) else {
        return ReflectedMembership::Unavailable;
    };
    let declaring_class = vm.heap.method(arm_id).holder;
    let (receiver_class, is_class_side, receiver_type) = match receiver.as_obj() {
        Some(id) if matches!(vm.heap.get(id), Object::Class(_)) => (id, true, None),
        _ => (receiver.class(vm), false, Some(reify::runtime_type_of_value(vm, receiver))),
    };
    let rel_target = match right_target {
        CallableCheckTarget::Reified(ty) => relation::CallableTarget::Reified(ty),
        CallableCheckTarget::Surface { term, resolved_recipes } => relation::CallableTarget::Surface { term, resolved_recipes },
    };
    let result_override = vm.typing_registry.method_semantics.result_override(arm_id);
    match relation::method_callable_satisfies_target(
        &vm.runtime_typing_context,
        &vm.typing_registry,
        &vm.heap,
        &vm.dispatch_world,
        &vm.module_registry,
        &vm.universe.classes,
        &vm.interner,
        call_ref.pool,
        call_ref.record.0 as usize,
        receiver_type,
        receiver_class,
        is_class_side,
        declaring_class,
        result_override,
        rel_target,
        viewer,
    ) {
        Some(matched) => ReflectedMembership::from_bool(matched),
        None => ReflectedMembership::Unavailable,
    }
}

fn check_callable_membership(vm: &mut VM, value: Value, target: CallableCheckTarget<'_>, viewer: Option<&ModuleId>) -> ReflectedMembership {
    let Some(obj_id) = value.as_obj() else {
        return ReflectedMembership::NotMember;
    };

    let retained = vm.heap.retained_runtime_type(obj_id).or_else(|| match vm.heap.get(obj_id) {
        Object::Block(block) => vm.heap.retained_runtime_type(block.closure),
        _ => None,
    });
    if let Some(actual_ty) = retained {
        let matched = match target {
            CallableCheckTarget::Reified(right_ty) => relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual_ty, right_ty),
            CallableCheckTarget::Surface { term, resolved_recipes } => relation::runtime_type_satisfies_surface_term(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual_ty,
                term,
                resolved_recipes,
                viewer,
            ),
        };
        return match matched {
            Some(b) => ReflectedMembership::from_bool(b),
            None => ReflectedMembership::Unavailable,
        };
    }

    match vm.heap.get(obj_id) {
        Object::Block(_) | Object::Closure(_) | Object::AssociatedFamily(_) => ReflectedMembership::Unavailable,
        Object::BoundMethod(bound) => {
            let bound_method = bound.method;
            let bound_arms = bound.route_arms.clone();
            let bound_receiver = bound.receiver;
            let Some(arm_id) = single_arm_method_id(vm, bound_method, bound_arms.as_deref()) else {
                return ReflectedMembership::Unavailable;
            };
            check_method_arm_callable(vm, arm_id, bound_receiver, target, viewer)
        }
        Object::Family(family) => {
            if !family.conditional.is_empty()
                || family.trait_dispatch.is_some()
                || family
                    .pattern_authority
                    .as_ref()
                    .is_some_and(|authority| !authority.lease.trait_dispatch.is_empty())
            {
                return ReflectedMembership::Unavailable;
            }
            let receiver = family.receiver;
            let crate::heap::FamilySpec::Exact(sym) = family.spec else {
                return ReflectedMembership::Unavailable;
            };
            let lookup_class = match receiver.as_obj() {
                Some(cls_id) if matches!(vm.heap.get(cls_id), Object::Class(_)) => vm.heap.class(cls_id).class,
                _ => receiver.class(vm),
            };
            let Some((binding, _)) = vm.dispatch_world.lookup_method_with_definer(&vm.heap, lookup_class, sym) else {
                return ReflectedMembership::Unavailable;
            };
            let Some(arm_id) = single_arm_method_id(vm, binding.head(), None) else {
                return ReflectedMembership::Unavailable;
            };
            check_method_arm_callable(vm, arm_id, receiver, target, viewer)
        }
        Object::BoundMethodFamily(bound_family) => {
            let family_id = bound_family.family;
            let receiver = bound_family.receiver;
            let fam = vm.heap.method_family(family_id);
            if !fam.rest_candidates.is_empty() || fam.exact_methods.len() != 1 {
                return ReflectedMembership::Unavailable;
            }
            let binding = fam.exact_methods.values().next().expect("length 1").clone();
            let Some(arm_id) = single_arm_method_id(vm, binding.head(), binding.route_arms()) else {
                return ReflectedMembership::Unavailable;
            };
            check_method_arm_callable(vm, arm_id, receiver, target, viewer)
        }
        Object::Interception(obj) => match &obj.payload {
            crate::heap::interception::InterceptionPayload::Proceed { .. } => ReflectedMembership::Unavailable,
            crate::heap::interception::InterceptionPayload::Invocation { .. } => ReflectedMembership::NotMember,
        },
        _ => ReflectedMembership::NotMember,
    }
}

fn base_tuple_elements(pool: MetadataPoolId, elements: &[TupleElementRef]) -> Vec<(Option<Box<str>>, RuntimeTypeRef)> {
    elements.iter().map(|e| (e.label.clone(), RuntimeTypeRef::Base { pool, node: e.ty })).collect()
}

fn base_tuple_remainder(pool: MetadataPoolId, rem: AnonymousTupleRemainderRef) -> ProductRemainder<RuntimeTypeRef> {
    match rem {
        AnonymousTupleRemainderRef::None => ProductRemainder::None,
        AnonymousTupleRemainderRef::Unconstrained => ProductRemainder::Unconstrained,
        AnonymousTupleRemainderRef::Typed(node) => ProductRemainder::Typed(RuntimeTypeRef::Base { pool, node }),
    }
}

/// Checks one retained value against a reified target type with an optional lexical viewer.
pub(crate) fn reflected_value_membership_with_viewer(vm: &mut VM, value: Value, target: RuntimeTypeRef, viewer: Option<&ModuleId>) -> ReflectedMembership {
    match target {
        RuntimeTypeRef::Overlay(id) => {
            let Some(node) = vm.runtime_typing_context.overlay.type_node(id).cloned() else {
                return ReflectedMembership::Unavailable;
            };
            match node {
                RuntimeOverlayTypeNode::Special(name) if &*name == "Any" => ReflectedMembership::Member,
                RuntimeOverlayTypeNode::Special(name) if &*name == "Never" => ReflectedMembership::NotMember,
                RuntimeOverlayTypeNode::Special(name) if &*name == "Unit" => ReflectedMembership::from_bool(value.is_unit()),
                RuntimeOverlayTypeNode::Nominal { class } => ReflectedMembership::from_bool(value_in_class_ancestry(vm, value, class)),
                RuntimeOverlayTypeNode::Union(members) => {
                    any_membership(members.iter(), |member| reflected_value_membership_with_viewer(vm, value, *member, viewer))
                }
                RuntimeOverlayTypeNode::Tuple(elements) => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        ProductRemainder::None,
                        ProductRemainder::None,
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::Pack(elements) => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Pack,
                        &expected,
                        ProductRemainder::None,
                        ProductRemainder::None,
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::OpenPack {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    let remainder = |remainder| match remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => ProductRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => ProductRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => ProductRemainder::Typed(ty),
                    };
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Pack,
                        &expected,
                        remainder(positional_remainder),
                        remainder(labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::Record(fields) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = fields.iter().map(|f| (f.key.clone(), f.ty, false)).collect();
                    check_structural_record(vm, value, &expected, RecordTailCheck::Closed, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                RuntimeOverlayTypeNode::Callable { .. } => check_callable_membership(vm, value, CallableCheckTarget::Reified(target), viewer),
                RuntimeOverlayTypeNode::Applied { .. } => check_applied_membership(vm, value, target),
                RuntimeOverlayTypeNode::SurfaceOf(inner) => {
                    if let Some(proxy_surface) = vm.generated_proxy_source_surface(value)
                        && crate::typing::inspect::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, proxy_surface, target)
                    {
                        return ReflectedMembership::Member;
                    }
                    match reflected_value_membership_with_viewer(vm, value, inner, viewer) {
                        ReflectedMembership::Member => ReflectedMembership::Member,
                        _ => check_reified_surface_membership(vm, value, target, viewer),
                    }
                }
                RuntimeOverlayTypeNode::Surface(_) => check_reified_surface_membership(vm, value, target, viewer),
                RuntimeOverlayTypeNode::Special(_)
                | RuntimeOverlayTypeNode::TypeLambda { .. }
                | RuntimeOverlayTypeNode::SelfType(_)
                | RuntimeOverlayTypeNode::CallKey(_)
                | RuntimeOverlayTypeNode::SurfaceSelf(_) => ReflectedMembership::Unavailable,
            }
        }
        RuntimeTypeRef::Base { pool, node } => {
            let Some(form) = vm
                .typing_registry
                .get_pool(pool)
                .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                .map(|entry| entry.form.clone())
            else {
                return ReflectedMembership::Unavailable;
            };
            match form {
                TypeNode::Any => ReflectedMembership::Member,
                TypeNode::Never => ReflectedMembership::NotMember,
                TypeNode::Unit => ReflectedMembership::from_bool(value.is_unit()),
                TypeNode::ConstInt(n) => ReflectedMembership::from_bool(value_matches_bigint(vm, value, &n.to_bigint())),
                TypeNode::Exact(val_node) => value_matches_static_value_node(vm, value, pool, val_node),
                TypeNode::TypeForm(kind_node) => {
                    let Some(actual_ty) = reified_value_type_ref(vm, value) else {
                        return ReflectedMembership::NotMember;
                    };
                    match relation::runtime_type_kind_matches_base_kind(&vm.runtime_typing_context, &vm.typing_registry, actual_ty, pool, kind_node) {
                        Some(matched) => ReflectedMembership::from_bool(matched),
                        None => ReflectedMembership::Unavailable,
                    }
                }
                TypeNode::Nominal { declaration } => match vm.typing_registry.resolve_nominal(&declaration) {
                    Some(target_class) => ReflectedMembership::from_bool(value_in_class_ancestry(vm, value, target_class)),
                    None => ReflectedMembership::Unavailable,
                },
                TypeNode::Union(members) => any_membership(members.iter(), |member| {
                    reflected_value_membership_with_viewer(vm, value, RuntimeTypeRef::Base { pool, node: *member }, viewer)
                }),
                TypeNode::Tuple(elements) => {
                    let expected = base_tuple_elements(pool, &elements);
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        ProductRemainder::None,
                        ProductRemainder::None,
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                TypeNode::OpenTuple(open) => {
                    let expected = base_tuple_elements(pool, &open.elements);
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        base_tuple_remainder(pool, open.positional_remainder),
                        base_tuple_remainder(pool, open.labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                TypeNode::Pack(pack) => {
                    let expected = base_tuple_elements(pool, &pack.elements);
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Pack,
                        &expected,
                        base_tuple_remainder(pool, pack.positional_remainder),
                        base_tuple_remainder(pool, pack.labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                TypeNode::Record(fields) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = fields
                        .iter()
                        .map(|f| {
                            (
                                from_field_key_ref(&f.key),
                                RuntimeTypeRef::Base { pool, node: f.ty },
                                f.presence == StructuralMemberPresenceRef::Optional,
                            )
                        })
                        .collect();
                    check_structural_record(vm, value, &expected, RecordTailCheck::Closed, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                TypeNode::AnonymousRecord(anon) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = anon
                        .fields
                        .iter()
                        .map(|f| {
                            (
                                from_field_key_ref(&f.key),
                                RuntimeTypeRef::Base { pool, node: f.ty },
                                f.presence == StructuralMemberPresenceRef::Optional,
                            )
                        })
                        .collect();
                    let tail = match anon.remainder {
                        AnonymousRecordRemainderRef::Unconstrained => RecordTailCheck::Unconstrained { key_type: None },
                        AnonymousRecordRemainderRef::Typed(val_node) => RecordTailCheck::Typed {
                            key_type: None,
                            value_type: RuntimeTypeRef::Base { pool, node: val_node },
                        },
                        AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => RecordTailCheck::Unconstrained {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                        },
                        AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => RecordTailCheck::Typed {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                            value_type: RuntimeTypeRef::Base { pool, node: value_type },
                        },
                    };
                    check_structural_record(vm, value, &expected, tail, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                TypeNode::GeneralRecord(gen_rec) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = gen_rec
                        .fields
                        .iter()
                        .map(|f| {
                            (
                                from_field_key_ref(&f.key),
                                RuntimeTypeRef::Base { pool, node: f.ty },
                                f.presence == StructuralMemberPresenceRef::Optional,
                            )
                        })
                        .collect();
                    let tail = match gen_rec.tail {
                        GeneralRecordTailRef::Closed => RecordTailCheck::Closed,
                        GeneralRecordTailRef::Parameter(_) => RecordTailCheck::OpenParameter,
                        GeneralRecordTailRef::AnonymousUnconstrained { key_type } => RecordTailCheck::Unconstrained {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                        },
                        GeneralRecordTailRef::AnonymousTyped { key_type, value_type } => RecordTailCheck::Typed {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                            value_type: RuntimeTypeRef::Base { pool, node: value_type },
                        },
                    };
                    check_structural_record(vm, value, &expected, tail, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                TypeNode::OpenRecord(_) => {
                    if vm.record_view_value(value).is_none() {
                        ReflectedMembership::NotMember
                    } else {
                        ReflectedMembership::Unavailable
                    }
                }
                TypeNode::Callable(_) | TypeNode::CallableFromPacks { .. } => {
                    check_callable_membership(vm, value, CallableCheckTarget::Reified(target), viewer)
                }
                TypeNode::TupleFromPacks { .. } | TypeNode::PackFromPacks { .. } => {
                    let empty_env = RuntimeTypeEnvironment::new(Vec::new());
                    if let Some(normalized) = instantiate_ground_type_recipe(
                        RuntimeTypeRecipe::Template(target),
                        &empty_env,
                        &mut vm.runtime_typing_context,
                        &vm.typing_registry,
                    ) && normalized != target
                    {
                        return reflected_value_membership_with_viewer(vm, value, normalized, viewer);
                    }
                    ReflectedMembership::Unavailable
                }
                TypeNode::Applied { .. } => check_applied_membership(vm, value, target),
                TypeNode::Surface(_) | TypeNode::RecursiveSurface(_) => check_reified_surface_membership(vm, value, target, viewer),
                // A closed `X::Surface` published in a pool is the same type as
                // the runtime `SurfaceOf(X)` that instantiation builds.
                TypeNode::TypeMemberProjection(projection)
                    if projection.arguments.is_empty()
                        && matches!(&projection.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if &**name == "Surface") =>
                {
                    let surface = vm
                        .runtime_typing_context
                        .overlay
                        .type_ref(RuntimeOverlayTypeNode::SurfaceOf(RuntimeTypeRef::Base {
                            pool,
                            node: projection.subject,
                        }));
                    reflected_value_membership_with_viewer(vm, value, surface, viewer)
                }
                TypeNode::SurfaceSelf(_)
                | TypeNode::StaticData(_)
                | TypeNode::BoundType(_)
                | TypeNode::Parameter(_)
                | TypeNode::SelfType(_)
                | TypeNode::TypeLambda(_)
                | TypeNode::AssociatedProjection { .. }
                | TypeNode::TypePack(_)
                | TypeNode::LabeledTypePack(_)
                | TypeNode::CompleteTypePack { .. }
                | TypeNode::TypePackConcat(_)
                | TypeNode::LabeledTypePackConcat(_)
                | TypeNode::TypeMemberProjection(_)
                | TypeNode::StaticApplication(_) => ReflectedMembership::Unavailable,
            }
        }
    }
}

fn check_reified_surface_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef, viewer: Option<&ModuleId>) -> ReflectedMembership {
    let actual = reify::runtime_type_of_value(vm, value);
    let value_class = value.class(vm);
    let class_side_target = value.as_obj().and_then(|id| matches!(vm.heap.get(id), Object::Class(_)).then_some(id));
    match relation::value_satisfies_runtime_surface(
        &vm.runtime_typing_context,
        &vm.typing_registry,
        &vm.heap,
        &vm.dispatch_world,
        &vm.module_registry,
        &vm.universe.classes,
        &vm.interner,
        actual,
        value_class,
        class_side_target,
        target,
        viewer,
    ) {
        Some(true) => ReflectedMembership::Member,
        Some(false) => ReflectedMembership::NotMember,
        None => ReflectedMembership::Unavailable,
    }
}

/// Membership in an application whose every argument is `Dynamic`, such as
/// Universe's `PositionalPackView<Dynamic>`.
///
/// `Dynamic` admits every argument, so the application constrains only the
/// declaration: a value belongs exactly when its class descends from the
/// applied origin. This decides values that retain no type arguments, such as
/// data cases. Returns `None` for any other target.
fn dynamic_application_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> Option<ReflectedMembership> {
    let arguments = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if arguments.is_empty()
        || !arguments
            .iter()
            .all(|argument| matches!(argument, crate::typing::overlay::RuntimeStaticArgument::DynamicType))
    {
        return None;
    }
    let origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    Some(ReflectedMembership::from_bool(value_in_class_ancestry(vm, value, origin)))
}

/// Membership of a native `Option` value in an applied `Option<X>`.
///
/// Native `Some`/`None` carry no retained type arguments (an unspecialized
/// `Some` reifies as its bare variant class), so the applied relation alone
/// cannot decide them. `Option` is an immutable covariant sum: `None` belongs
/// to every `Option<X>`, and `Some(v)` belongs to `Option<X>` exactly when `v`
/// belongs to `X`. Returns `None` when `value` is not a native Option or
/// `target` is not an application of the native Option declaration.
fn native_option_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> Option<ReflectedMembership> {
    if !value.is_option() {
        return None;
    }
    let variants = vm.adt_registry.native_option_variants()?;
    let enum_id = vm.adt_registry.variant_descriptor(variants.some)?.enum_id;
    let root = vm.adt_registry.enum_descriptor(enum_id)?.root_class;
    if inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)? != root {
        return None;
    }
    let arguments = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    let [payload_type] = arguments.as_slice() else {
        return None;
    };
    let payload_type = *payload_type;
    if value.is_none() {
        return Some(ReflectedMembership::Member);
    }
    let payload = value.unwrap_some()?;
    Some(reflected_value_membership(vm, payload, payload_type))
}

fn check_applied_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> ReflectedMembership {
    if let Some(member) = interception_membership(vm, value, target) {
        return member;
    }
    if let Some(member) = native_option_membership(vm, value, target) {
        return member;
    }
    if let Some(member) = dynamic_application_membership(vm, value, target) {
        return member;
    }
    let actual = reify::runtime_type_of_value(vm, value);
    if inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, actual, target) {
        return ReflectedMembership::Member;
    }
    if let Some(member) = relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual, target) {
        return ReflectedMembership::from_bool(member);
    }

    let actual_origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, actual);
    let target_origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target);
    if let (Some(actual_origin), Some(target_origin)) = (actual_origin, target_origin) {
        let mut current = Some(actual_origin);
        let mut related = false;
        while let Some(class) = current {
            if class == target_origin {
                related = true;
                break;
            }
            current = vm.heap.class(class).superclass;
        }
        if !related {
            return ReflectedMembership::NotMember;
        }
    }

    ReflectedMembership::Unavailable
}

/// Checks one retained reflection value against a reified generic target.
pub(crate) fn reflected_value_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> ReflectedMembership {
    reflected_value_membership_with_viewer(vm, value, target, None)
}

/// Executes a compiler-certified generic type test in the active frame.
/// Missing or erased witnesses fail explicitly before a Boolean is published.
pub(crate) fn value_satisfies_reified(
    vm: &mut VM,
    value: Value,
    spec: &ReifiedTypeTestSpec,
    environment: RuntimeTypeEnvironmentId,
) -> Result<bool, RuntimeError> {
    let env = vm
        .runtime_type_environments
        .get(environment)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("missing type-test frame environment".into()))?;
    let target = instantiate_ground_type_recipe(spec.target, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Message("type-test target has no ground runtime witness in this frame".into()))?;
    match reflected_value_membership_with_viewer(vm, value, target, Some(&spec.viewer)) {
        ReflectedMembership::Member => Ok(true),
        ReflectedMembership::NotMember => Ok(false),
        ReflectedMembership::Unavailable => Err(RuntimeError::Message(
            "type-test target requires unavailable runtime membership evidence".into(),
        )),
    }
}

fn collect_recipes_from_row(row: &SurfaceRowSpec, out: &mut HashSet<RuntimeTypeRecipe>) {
    for entry in row.entries.iter() {
        for arm in entry.arms.iter() {
            for param in arm.parameters.iter() {
                collect_recipes_from_term(&param.ty, out);
            }
            collect_recipes_from_term(&arm.return_type, out);
        }
    }
    for rest in row.rest_entries.iter() {
        for arm in rest.arms.iter() {
            for param in arm.parameters.iter() {
                collect_recipes_from_term(&param.ty, out);
            }
            collect_recipes_from_term(&arm.return_type, out);
        }
    }
}

fn collect_recipes_from_record(rec: &SurfaceRecordSpec, out: &mut HashSet<RuntimeTypeRecipe>) {
    for field in rec.fields.iter() {
        collect_recipes_from_term(&field.ty, out);
    }
    match &rec.tail {
        SurfaceRecordTailSpec::Closed => {}
        SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => collect_recipes_from_term(key_type, out),
        SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => {
            collect_recipes_from_term(key_type, out);
            collect_recipes_from_term(value_type, out);
        }
    }
}

fn collect_recipes_from_static_value(val: &SurfaceStaticValueSpec, out: &mut HashSet<RuntimeTypeRecipe>) {
    match val {
        SurfaceStaticValueSpec::Unit
        | SurfaceStaticValueSpec::Bool(_)
        | SurfaceStaticValueSpec::Char(_)
        | SurfaceStaticValueSpec::Int(_)
        | SurfaceStaticValueSpec::FloatBits(_)
        | SurfaceStaticValueSpec::String(_)
        | SurfaceStaticValueSpec::Symbol(_)
        | SurfaceStaticValueSpec::SelectorPattern(_) => {}
        SurfaceStaticValueSpec::Type(term) => collect_recipes_from_term(term, out),
        SurfaceStaticValueSpec::Tuple(elems) => {
            for e in elems.iter() {
                collect_recipes_from_static_value(e, out);
            }
        }
        SurfaceStaticValueSpec::Sequence { result_type, elements } => {
            collect_recipes_from_term(result_type, out);
            for e in elements.iter() {
                collect_recipes_from_static_value(e, out);
            }
        }
        SurfaceStaticValueSpec::Record(fields) => {
            for (_, v) in fields.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
        SurfaceStaticValueSpec::Data { result_type, components, .. } => {
            collect_recipes_from_term(result_type, out);
            for (_, v) in components.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
        SurfaceStaticValueSpec::Variant { result_type, fields, .. } => {
            collect_recipes_from_term(result_type, out);
            for (_, v) in fields.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
        SurfaceStaticValueSpec::Pack { positionals, labeled } => {
            for p in positionals.iter() {
                collect_recipes_from_static_value(p, out);
            }
            for (_, v) in labeled.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
    }
}

fn collect_recipes_from_term(term: &SurfaceTypeTerm, out: &mut HashSet<RuntimeTypeRecipe>) {
    match term {
        SurfaceTypeTerm::Reified(recipe) => {
            out.insert(*recipe);
        }
        SurfaceTypeTerm::Surface(row) => collect_recipes_from_row(row, out),
        SurfaceTypeTerm::RecursiveSelf(_) => {}
        SurfaceTypeTerm::Applied { origin, arguments } => {
            collect_recipes_from_term(origin, out);
            for arg in arguments.iter() {
                match arg {
                    SurfaceStaticArgument::Term(t) => collect_recipes_from_term(t, out),
                    SurfaceStaticArgument::RecordRow(r) => collect_recipes_from_record(r, out),
                    SurfaceStaticArgument::Value(v) => collect_recipes_from_static_value(v, out),
                }
            }
        }
        SurfaceTypeTerm::ExactCase { enum_type, .. } => collect_recipes_from_term(enum_type, out),
        SurfaceTypeTerm::Union(members) => {
            for m in members.iter() {
                collect_recipes_from_term(m, out);
            }
        }
        SurfaceTypeTerm::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }
        | SurfaceTypeTerm::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            for elem in elements.iter() {
                collect_recipes_from_term(&elem.ty, out);
            }
            if let SurfaceTupleRemainderSpec::Typed(rem) = positional_remainder {
                collect_recipes_from_term(rem, out);
            }
            if let SurfaceTupleRemainderSpec::Typed(rem) = labeled_remainder {
                collect_recipes_from_term(rem, out);
            }
        }
        SurfaceTypeTerm::Record(rec) => collect_recipes_from_record(rec, out),
        SurfaceTypeTerm::Callable { parameters, return_type } => {
            for param in parameters.iter() {
                collect_recipes_from_term(&param.ty, out);
            }
            collect_recipes_from_term(return_type, out);
        }
    }
}

impl SurfaceTestSpec {
    /// Remaps every embedded [`RuntimeTypeRecipe`] pool reference inside the spec.
    pub(crate) fn remap_recipes(&mut self, mut map: impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
        for recipe in self.reified.iter_mut() {
            *recipe = map(*recipe);
        }
        for row in self.surfaces.iter_mut() {
            remap_recipes_in_row(row, &mut map);
        }
        for term in self.terms.iter_mut() {
            remap_recipes_in_term(term, &mut map);
        }
    }
}

fn remap_recipes_in_arm(arm: &mut SurfaceArmSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    for param in arm.parameters.iter_mut() {
        remap_recipes_in_term(&mut param.ty, map);
    }
    remap_recipes_in_term(&mut arm.return_type, map);
}

fn remap_recipes_in_row(row: &mut SurfaceRowSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    for entry in row.entries.iter_mut() {
        for arm in entry.arms.iter_mut() {
            remap_recipes_in_arm(arm, map);
        }
    }
    for rest in row.rest_entries.iter_mut() {
        for arm in rest.arms.iter_mut() {
            remap_recipes_in_arm(arm, map);
        }
    }
}

fn remap_recipes_in_record(rec: &mut SurfaceRecordSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    for field in rec.fields.iter_mut() {
        remap_recipes_in_term(&mut field.ty, map);
    }
    match &mut rec.tail {
        SurfaceRecordTailSpec::Closed => {}
        SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => remap_recipes_in_term(key_type, map),
        SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => {
            remap_recipes_in_term(key_type, map);
            remap_recipes_in_term(value_type, map);
        }
    }
}

fn remap_recipes_in_static_value(val: &mut SurfaceStaticValueSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    match val {
        SurfaceStaticValueSpec::Unit
        | SurfaceStaticValueSpec::Bool(_)
        | SurfaceStaticValueSpec::Char(_)
        | SurfaceStaticValueSpec::Int(_)
        | SurfaceStaticValueSpec::FloatBits(_)
        | SurfaceStaticValueSpec::String(_)
        | SurfaceStaticValueSpec::Symbol(_)
        | SurfaceStaticValueSpec::SelectorPattern(_) => {}
        SurfaceStaticValueSpec::Type(term) => remap_recipes_in_term(term, map),
        SurfaceStaticValueSpec::Tuple(elems) => {
            for e in elems.iter_mut() {
                remap_recipes_in_static_value(e, map);
            }
        }
        SurfaceStaticValueSpec::Sequence { result_type, elements } => {
            remap_recipes_in_term(result_type, map);
            for e in elements.iter_mut() {
                remap_recipes_in_static_value(e, map);
            }
        }
        SurfaceStaticValueSpec::Record(fields) => {
            for (_, v) in fields.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
        SurfaceStaticValueSpec::Data { result_type, components, .. } => {
            remap_recipes_in_term(result_type, map);
            for (_, v) in components.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
        SurfaceStaticValueSpec::Variant { result_type, fields, .. } => {
            remap_recipes_in_term(result_type, map);
            for (_, v) in fields.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
        SurfaceStaticValueSpec::Pack { positionals, labeled } => {
            for p in positionals.iter_mut() {
                remap_recipes_in_static_value(p, map);
            }
            for (_, v) in labeled.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
    }
}

fn remap_recipes_in_remainder(rem: &mut SurfaceTupleRemainderSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    if let SurfaceTupleRemainderSpec::Typed(term) = rem {
        remap_recipes_in_term(term, map);
    }
}

fn remap_recipes_in_term(term: &mut SurfaceTypeTerm, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    match term {
        SurfaceTypeTerm::Reified(recipe) => *recipe = map(*recipe),
        SurfaceTypeTerm::Surface(row) => remap_recipes_in_row(row, map),
        SurfaceTypeTerm::RecursiveSelf(_) => {}
        SurfaceTypeTerm::Applied { origin, arguments } => {
            remap_recipes_in_term(origin, map);
            for arg in arguments.iter_mut() {
                match arg {
                    SurfaceStaticArgument::Term(t) => remap_recipes_in_term(t, map),
                    SurfaceStaticArgument::RecordRow(r) => remap_recipes_in_record(r, map),
                    SurfaceStaticArgument::Value(v) => remap_recipes_in_static_value(v, map),
                }
            }
        }
        SurfaceTypeTerm::ExactCase { enum_type, .. } => remap_recipes_in_term(enum_type, map),
        SurfaceTypeTerm::Union(members) => {
            for m in members.iter_mut() {
                remap_recipes_in_term(m, map);
            }
        }
        SurfaceTypeTerm::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }
        | SurfaceTypeTerm::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            for elem in elements.iter_mut() {
                remap_recipes_in_term(&mut elem.ty, map);
            }
            remap_recipes_in_remainder(positional_remainder, map);
            remap_recipes_in_remainder(labeled_remainder, map);
        }
        SurfaceTypeTerm::Record(rec) => remap_recipes_in_record(rec, map),
        SurfaceTypeTerm::Callable { parameters, return_type } => {
            for param in parameters.iter_mut() {
                remap_recipes_in_term(&mut param.ty, map);
            }
            remap_recipes_in_term(return_type, map);
        }
    }
}

fn surface_tuple_remainder(rem: &SurfaceTupleRemainderSpec) -> ProductRemainder<SurfaceTypeTerm> {
    match rem {
        SurfaceTupleRemainderSpec::None => ProductRemainder::None,
        SurfaceTupleRemainderSpec::Unconstrained => ProductRemainder::Unconstrained,
        SurfaceTupleRemainderSpec::Typed(ty) => ProductRemainder::Typed((**ty).clone()),
    }
}

fn value_matches_surface_term(
    vm: &mut VM,
    value: Value,
    term: &SurfaceTypeTerm,
    resolved_recipes: &HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    viewer: &ModuleId,
) -> ReflectedMembership {
    match term {
        SurfaceTypeTerm::Reified(recipe) => {
            let Some(&target) = resolved_recipes.get(recipe) else {
                return ReflectedMembership::Unavailable;
            };
            reflected_value_membership_with_viewer(vm, value, target, Some(viewer))
        }
        SurfaceTypeTerm::Surface(row) => {
            let actual = reify::runtime_type_of_value(vm, value);
            let value_class = value.class(vm);
            let class_side_target = value.as_obj().and_then(|id| matches!(vm.heap.get(id), Object::Class(_)).then_some(id));
            match relation::value_satisfies_surface_row_spec(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual,
                value_class,
                class_side_target,
                row,
                resolved_recipes,
                Some(viewer),
            ) {
                Some(matched) => ReflectedMembership::from_bool(matched),
                None => ReflectedMembership::Unavailable,
            }
        }
        SurfaceTypeTerm::RecursiveSelf(_) => ReflectedMembership::Unavailable,
        SurfaceTypeTerm::Union(members) => any_membership(members.iter(), |member| value_matches_surface_term(vm, value, member, resolved_recipes, viewer)),
        SurfaceTypeTerm::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            let expected: Vec<(Option<Box<str>>, SurfaceTypeTerm)> = elements.iter().map(|e| (e.label.clone(), e.ty.clone())).collect();
            check_structural_product(
                vm,
                value,
                ProductKind::Tuple,
                &expected,
                surface_tuple_remainder(positional_remainder),
                surface_tuple_remainder(labeled_remainder),
                |vm, v, sub_term| value_matches_surface_term(vm, v, sub_term, resolved_recipes, viewer),
            )
        }
        SurfaceTypeTerm::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            let expected: Vec<(Option<Box<str>>, SurfaceTypeTerm)> = elements.iter().map(|e| (e.label.clone(), e.ty.clone())).collect();
            check_structural_product(
                vm,
                value,
                ProductKind::Pack,
                &expected,
                surface_tuple_remainder(positional_remainder),
                surface_tuple_remainder(labeled_remainder),
                |vm, v, sub_term| value_matches_surface_term(vm, v, sub_term, resolved_recipes, viewer),
            )
        }
        SurfaceTypeTerm::Record(rec) => {
            let fields: Vec<(FieldKey, SurfaceTypeTerm, bool)> = rec.fields.iter().map(|f| (f.key.clone(), f.ty.clone(), f.optional)).collect();
            let tail = match &rec.tail {
                SurfaceRecordTailSpec::Closed => RecordTailCheck::Closed,
                SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => RecordTailCheck::Unconstrained {
                    key_type: Some((**key_type).clone()),
                },
                SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => RecordTailCheck::Typed {
                    key_type: Some((**key_type).clone()),
                    value_type: (**value_type).clone(),
                },
            };
            check_structural_record(vm, value, &fields, tail, |vm, v, sub_term| {
                value_matches_surface_term(vm, v, sub_term, resolved_recipes, viewer)
            })
        }
        SurfaceTypeTerm::Callable { .. } => check_callable_membership(vm, value, CallableCheckTarget::Surface { term, resolved_recipes }, Some(viewer)),
        SurfaceTypeTerm::Applied { .. } | SurfaceTypeTerm::ExactCase { .. } => {
            let actual = reify::runtime_type_of_value(vm, value);
            match relation::runtime_type_satisfies_surface_term(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual,
                term,
                resolved_recipes,
                Some(viewer),
            ) {
                Some(matched) => ReflectedMembership::from_bool(matched),
                None => ReflectedMembership::Unavailable,
            }
        }
    }
}

/// Returns whether `value` satisfies `spec` (`REIFY-TYPETEST`:
/// `TypeDescriptor.of(value).surface(viewedFrom: viewer) <: P`, nominal union
/// ancestry, mixed reified subterms, or surface-bearing compound types).
/// Never dispatches a user `is` selector.
pub(crate) fn value_satisfies_surface(vm: &mut VM, value: Value, spec: &SurfaceTestSpec, environment: RuntimeTypeEnvironmentId) -> Result<bool, RuntimeError> {
    let mut recipes = HashSet::new();
    for recipe in spec.reified.iter() {
        recipes.insert(*recipe);
    }
    for row in spec.surfaces.iter() {
        collect_recipes_from_row(row, &mut recipes);
    }
    for term in spec.terms.iter() {
        collect_recipes_from_term(term, &mut recipes);
    }

    let mut resolved_recipes = HashMap::with_capacity(recipes.len());
    if !recipes.is_empty() {
        let env = vm
            .runtime_type_environments
            .get(environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("missing type-test frame environment".into()))?;
        for recipe in recipes {
            let resolved = instantiate_ground_type_recipe(recipe, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
                .ok_or_else(|| RuntimeError::Message("type-test target has no ground runtime witness in this frame".into()))?;
            resolved_recipes.insert(recipe, resolved);
        }
    }

    for decl in spec.classes.iter() {
        if let Some(class_id) = vm.typing_registry.resolve_nominal(decl)
            && value_in_class_ancestry(vm, value, class_id)
        {
            return Ok(true);
        }
    }

    let mut saw_unavailable = false;
    for recipe in spec.reified.iter() {
        let target = resolved_recipes[recipe];
        match reflected_value_membership_with_viewer(vm, value, target, Some(&spec.viewer)) {
            ReflectedMembership::Member => return Ok(true),
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }

    if !spec.surfaces.is_empty() {
        let actual = reify::runtime_type_of_value(vm, value);
        let value_class = value.class(vm);
        let class_side_target = value.as_obj().and_then(|id| matches!(vm.heap.get(id), Object::Class(_)).then_some(id));
        for surface in spec.surfaces.iter() {
            match relation::value_satisfies_surface_row_spec(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual,
                value_class,
                class_side_target,
                surface,
                &resolved_recipes,
                Some(&spec.viewer),
            ) {
                Some(true) => return Ok(true),
                Some(false) => {}
                None => saw_unavailable = true,
            }
        }
    }

    for term in spec.terms.iter() {
        match value_matches_surface_term(vm, value, term, &resolved_recipes, &spec.viewer) {
            ReflectedMembership::Member => return Ok(true),
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }

    if saw_unavailable {
        Err(RuntimeError::Message(
            "type-test target requires unavailable runtime membership evidence".into(),
        ))
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::method::MethodObject;
    use crate::typing::LoadedSemanticMetadata;
    use crate::typing::handle::MetadataPoolId;
    use crate::vm::VM;
    use std::sync::Arc;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath};
    use telos_native_meta::UniverseKey;
    use telos_semantic::core_surface::universe_declaration;
    use telos_semantic::metadata::stable_identity::{to_field_key_ref, to_stable_declaration};
    use telos_semantic::scalar::StaticInt;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::declaration::{
        CallableParameterRecord, CallableSemanticRecord, DeclarationTypeFlags, DeclarationTypeRecord, PublishedTypeAuthority, PublishedTypeSlot, RestModeRef,
        StaticCallContractRef,
    };
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::header::*;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide};
    use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId};
    use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, StaticValueNodeId};
    use telos_type_meta::type_node::{
        AnonymousRecordRemainderRef, AnonymousRecordTypeRef, AnonymousTupleRemainderRef, CallableParamRef, CallableTypeRef, OpenTupleTypeRef, PackTypeRef,
        RecordFieldRef, StructuralMemberPresenceRef, TupleElementRef, TypeNode, TypeNodeEntry, TypeNodeId,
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

    struct MetaBuilder {
        kinds: Vec<KindNodeEntry>,
        types: Vec<TypeNodeEntry>,
        values: Vec<StaticValueNodeEntry>,
        declarations: Vec<DeclarationTypeRecord>,
        callables: Vec<CallableSemanticRecord>,
    }

    impl MetaBuilder {
        fn new() -> Self {
            Self {
                kinds: vec![KindNodeEntry {
                    node: KindNode::Type,
                    structural_fingerprint: Fingerprint128::ZERO,
                }],
                types: Vec::new(),
                values: Vec::new(),
                declarations: Vec::new(),
                callables: Vec::new(),
            }
        }

        fn add_type(&mut self, form: TypeNode) -> TypeNodeId {
            let id = TypeNodeId(self.types.len() as u32);
            self.types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn add_val(&mut self, node: StaticValueNode) -> StaticValueNodeId {
            let id = StaticValueNodeId(self.values.len() as u32);
            self.values.push(StaticValueNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn register_into(&self, vm: &mut VM) -> MetadataPoolId {
            let pool_id = MetadataPoolId(vm.typing_registry.pool_count() as u32);
            let bundle = SemanticMetadataBundle {
                header: test_header(),
                kinds: self.kinds.clone().into_boxed_slice(),
                types: self.types.clone().into_boxed_slice(),
                scoped_types: Box::new([]),
                parameters: Box::new([]),
                generic_signatures: Box::new([]),
                declarations: self.declarations.clone().into_boxed_slice(),
                static_domains: Box::new([]),
                static_values: self.values.clone().into_boxed_slice(),
                static_constants: Box::new([]),
                static_definitions: Box::new([]),
                aliases: Box::new([]),
                callables: self.callables.clone().into_boxed_slice(),
                fields: Box::new([]),
                module_roots: Box::new([]),
                runtime_roots: Box::new([]),
                occurrences: Box::new([]),
                extensions: Box::new([]),
            };
            vm.typing_registry.register_pool(LoadedSemanticMetadata::new(pool_id, Arc::new(bundle)))
        }
    }

    fn make_tuple(vm: &mut VM, elements: Vec<(Option<&str>, Value)>) -> Value {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (label, value) in elements {
            match label {
                None => positionals.push(value),
                Some(name) => labeled.push((vm.interner.intern(name), value)),
            }
        }
        crate::product::finish_tuple(vm, positionals, labeled).expect("tuple")
    }

    fn make_pack(vm: &mut VM, elements: Vec<(Option<&str>, Value)>) -> Value {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (label, value) in elements {
            match label {
                None => positionals.push(value),
                Some(name) => labeled.push((vm.interner.intern(name), value)),
            }
        }
        crate::product::finish_pack(vm, positionals, labeled).expect("pack")
    }

    fn make_record(vm: &mut VM, entries: Vec<(FieldKey, Value)>) -> Value {
        crate::product::finish_record(vm, entries).expect("record")
    }

    #[test]
    fn phase3_reified_structural_and_exact_memberships_are_complete() {
        let mut vm = VM::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let str_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        let bool_decl = to_stable_declaration(&universe_declaration(UniverseKey::Bool));

        vm.typing_registry.register_nominal_binding(int_decl.clone(), vm.universe.classes.int_class);
        vm.typing_registry.register_nominal_binding(str_decl.clone(), vm.universe.classes.string_class);
        vm.typing_registry.register_nominal_binding(bool_decl.clone(), vm.universe.classes.bool_class);

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let str_t = b.add_type(TypeNode::Nominal { declaration: str_decl });
        let bool_t = b.add_type(TypeNode::Nominal { declaration: bool_decl });

        let closed_tuple_t = b.add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: Some("tag".into()),
                ty: str_t,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let open_tuple_t = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(str_t),
            labeled_remainder: AnonymousTupleRemainderRef::Unconstrained,
        }));
        let pack_t = b.add_type(TypeNode::Pack(PackTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(bool_t),
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));
        let rec_t = b.add_type(TypeNode::Record(Box::new([RecordFieldRef {
            key: to_field_key_ref(&FieldKey::symbol("x")),
            ty: int_t,
            presence: StructuralMemberPresenceRef::Required,
        }])));
        let anon_rec_t = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: to_field_key_ref(&FieldKey::symbol("x")),
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            remainder: AnonymousRecordRemainderRef::Typed(str_t),
        }));
        let exact_sym = b.add_val(StaticValueNode::Symbol("ok".into()));
        let exact_sym_t = b.add_type(TypeNode::Exact(exact_sym));
        let const_42_t = b.add_type(TypeNode::ConstInt(StaticInt::from(42)));
        let union_t = b.add_type(TypeNode::Union(Box::new([const_42_t, exact_sym_t])));
        let type_form_t = b.add_type(TypeNode::TypeForm(KindNodeId(0)));

        b.declarations.push(DeclarationTypeRecord {
            declaration: int_decl.clone(),
            flags: DeclarationTypeFlags::default(),
            kind: KindNodeId(0),
            form: int_t,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        let pool = b.register_into(&mut vm);

        let hi = Value::obj(vm.heap.alloc_string("hi".into()));
        let tup_ok = make_tuple(&mut vm, vec![(None, Value::int(7)), (Some("tag"), hi)]);
        let tup_bad = make_tuple(&mut vm, vec![(None, Value::int(7)), (Some("tag"), Value::int(9))]);
        assert_eq!(
            reflected_value_membership(&mut vm, tup_ok, RuntimeTypeRef::Base { pool, node: closed_tuple_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, tup_bad, RuntimeTypeRef::Base { pool, node: closed_tuple_t }),
            ReflectedMembership::NotMember
        );

        let open_tup_ok = make_tuple(&mut vm, vec![(None, Value::int(1)), (None, hi), (Some("extra"), Value::bool(true))]);
        assert_eq!(
            reflected_value_membership(&mut vm, open_tup_ok, RuntimeTypeRef::Base { pool, node: open_tuple_t }),
            ReflectedMembership::Member
        );

        let pack_ok = make_pack(&mut vm, vec![(None, Value::int(5)), (None, Value::bool(false))]);
        let pack_bad = make_pack(&mut vm, vec![(None, Value::int(5)), (Some("k"), Value::bool(false))]);
        assert_eq!(
            reflected_value_membership(&mut vm, pack_ok, RuntimeTypeRef::Base { pool, node: pack_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, pack_bad, RuntimeTypeRef::Base { pool, node: pack_t }),
            ReflectedMembership::NotMember
        );

        let rec_one = make_record(&mut vm, vec![(FieldKey::symbol("x"), Value::int(3))]);
        let rec_two = make_record(&mut vm, vec![(FieldKey::symbol("x"), Value::int(3)), (FieldKey::symbol("y"), hi)]);
        assert_eq!(
            reflected_value_membership(&mut vm, rec_one, RuntimeTypeRef::Base { pool, node: rec_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, rec_two, RuntimeTypeRef::Base { pool, node: rec_t }),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership(&mut vm, rec_two, RuntimeTypeRef::Base { pool, node: anon_rec_t }),
            ReflectedMembership::Member
        );

        let ok_sym = Value::symbol(vm.interner.intern("ok"));
        let bad_sym = Value::symbol(vm.interner.intern("no"));
        assert_eq!(
            reflected_value_membership(&mut vm, Value::int(42), RuntimeTypeRef::Base { pool, node: union_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, ok_sym, RuntimeTypeRef::Base { pool, node: union_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, bad_sym, RuntimeTypeRef::Base { pool, node: union_t }),
            ReflectedMembership::NotMember
        );

        let int_cls_val = Value::obj(vm.universe.classes.int_class);
        assert_eq!(
            reflected_value_membership(&mut vm, int_cls_val, RuntimeTypeRef::Base { pool, node: type_form_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::int(1), RuntimeTypeRef::Base { pool, node: type_form_t }),
            ReflectedMembership::NotMember
        );
    }

    #[test]
    fn keyed_record_metadata_membership_checks_extra_keys_and_values() {
        let mut vm = VM::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let str_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        vm.typing_registry.register_nominal_binding(int_decl.clone(), vm.universe.classes.int_class);
        vm.typing_registry.register_nominal_binding(str_decl.clone(), vm.universe.classes.string_class);
        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl });
        let str_t = b.add_type(TypeNode::Nominal { declaration: str_decl });
        let open = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::KeyedUnconstrained { key_type: int_t },
        }));
        let typed = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::KeyedTyped { key_type: int_t, value_type: str_t },
        }));
        let pool = b.register_into(&mut vm);
        let hi = Value::obj(vm.heap.alloc_string("hi".into()));
        let good = make_record(&mut vm, vec![(FieldKey::int(telos_semantic::scalar::StaticInt::Small(1)), hi)]);
        let wrong_key = make_record(&mut vm, vec![(FieldKey::string("1"), hi)]);
        let wrong_value = make_record(&mut vm, vec![(FieldKey::int(telos_semantic::scalar::StaticInt::Small(1)), Value::int(7))]);
        for (value, ty, expected) in [
            (good, open, ReflectedMembership::Member),
            (good, typed, ReflectedMembership::Member),
            (wrong_key, open, ReflectedMembership::NotMember),
            (wrong_key, typed, ReflectedMembership::NotMember),
            (wrong_value, open, ReflectedMembership::Member),
            (wrong_value, typed, ReflectedMembership::NotMember),
        ] {
            assert_eq!(reflected_value_membership(&mut vm, value, RuntimeTypeRef::Base { pool, node: ty }), expected);
        }
    }

    #[test]
    fn callable_membership_distinguishes_bound_method_and_unbound_method() {
        fn noop_prim(_: &mut VM, _: &Value, _: &[Value]) -> crate::error::VmDriveResult<Value> {
            Ok(Value::unit())
        }

        let mut vm = VM::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        vm.typing_registry.register_nominal_binding(int_decl.clone(), vm.universe.classes.int_class);

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let int_to_int_t = b.add_type(TypeNode::Callable(CallableTypeRef {
            parameters: Box::new([CallableParamRef {
                label: None,
                ty: int_t,
                rest: false,
            }]),
            return_type: int_t,
        }));
        b.callables.push(CallableSemanticRecord {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(int_decl.clone()),
                selector: "inc:".into(),
                side: StableDispatchSide::Instance,
            },
            generic_signature: None,
            parameters: Box::new([CallableParameterRecord {
                index: 0,
                local_name: "x".into(),
                external_label: None,
                rest: RestModeRef::None,
                role: None,
                ty: PublishedTypeSlot::Known {
                    form: int_t,
                    authority: PublishedTypeAuthority::DeclaredAnnotation,
                },
                source: None,
            }]),
            return_type: PublishedTypeSlot::Known {
                form: int_t,
                authority: PublishedTypeAuthority::DeclaredAnnotation,
            },
            declared_return_type: None,
            static_call_contract: Some(StaticCallContractRef::RuntimeOrdinary),
            is_final: Some(false),
            is_intrinsic: Some(false),
            source: None,
        });
        b.declarations.push(DeclarationTypeRecord {
            declaration: int_decl,
            flags: DeclarationTypeFlags::default(),
            kind: KindNodeId(0),
            form: int_t,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        let pool = b.register_into(&mut vm);

        let sel = vm.interner.intern("inc:");
        let method_id = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_positional_primitive(
            sel,
            crate::method::SignatureKind::Method(1),
            noop_prim,
            vm.universe.classes.int_class,
        ))));
        vm.typing_registry.method_semantics.insert(
            method_id,
            crate::typing::side_table::RuntimeCallableRef {
                pool,
                record: telos_type_meta::declaration::CallableRecordId(0),
            },
        );
        let bound_id = vm.heap.alloc(Object::BoundMethod(Box::new(crate::heap::BoundMethodObject {
            method: method_id,
            route_arms: None,
            receiver: Value::int(10),
            conformance_environment: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        })));

        let target = RuntimeTypeRef::Base { pool, node: int_to_int_t };
        let viewer = ModuleId::universe(ModulePath::from_components([ModuleComponent::from_identifier("app").expect("app")]));
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, Value::obj(method_id), target, Some(&viewer)),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, Value::obj(bound_id), target, Some(&viewer)),
            ReflectedMembership::Member
        );
    }

    #[test]
    fn open_pack_membership_validates_fixed_elements_and_typed_remainders() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimePackRemainder, RuntimeTupleElement};

        let mut vm = VM::new();
        let int_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: vm.universe.classes.int_class,
        });
        let string_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: vm.universe.classes.string_class,
        });
        let open_pack_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenPack {
            elements: Box::new([
                RuntimeTupleElement { label: None, ty: int_ty },
                RuntimeTupleElement {
                    label: Some("tag".into()),
                    ty: string_ty,
                },
            ]),
            positional_remainder: RuntimePackRemainder::Typed(int_ty),
            labeled_remainder: RuntimePackRemainder::Typed(string_ty),
        });

        let make_pack = |vm: &mut VM, pos: Vec<Value>, labeled: Vec<(&str, Value)>| {
            let labeled = labeled.into_iter().map(|(k, v)| (vm.interner.intern(k), v)).collect::<Vec<_>>();
            crate::product::finish_pack_value(vm, pos, labeled).expect("pack")
        };

        let tag_str = vm.alloc_string_value("ok".into());
        let extra_str = vm.alloc_string_value("extra".into());

        let valid = make_pack(
            &mut vm,
            vec![Value::int(1), Value::int(2), Value::int(3)],
            vec![("tag", tag_str), ("meta", extra_str)],
        );
        assert_eq!(reflected_value_membership(&mut vm, valid, open_pack_ty), ReflectedMembership::Member);

        let missing_fixed_label = make_pack(&mut vm, vec![Value::int(1)], vec![("meta", extra_str)]);
        assert_eq!(
            reflected_value_membership(&mut vm, missing_fixed_label, open_pack_ty),
            ReflectedMembership::NotMember
        );

        let wrong_pos_tail = make_pack(&mut vm, vec![Value::int(1), extra_str], vec![("tag", tag_str)]);
        assert_eq!(
            reflected_value_membership(&mut vm, wrong_pos_tail, open_pack_ty),
            ReflectedMembership::NotMember
        );

        let wrong_labeled_tail = make_pack(&mut vm, vec![Value::int(1)], vec![("tag", tag_str), ("count", Value::int(7))]);
        assert_eq!(
            reflected_value_membership(&mut vm, wrong_labeled_tail, open_pack_ty),
            ReflectedMembership::NotMember
        );

        let unconstrained_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenPack {
            elements: Box::new([]),
            positional_remainder: RuntimePackRemainder::Unconstrained,
            labeled_remainder: RuntimePackRemainder::None,
        });
        let pos_only = make_pack(&mut vm, vec![Value::int(1), extra_str], vec![]);
        assert_eq!(reflected_value_membership(&mut vm, pos_only, unconstrained_ty), ReflectedMembership::Member);
        let with_unexpected_label = make_pack(&mut vm, vec![Value::int(1)], vec![("tag", tag_str)]);
        assert_eq!(
            reflected_value_membership(&mut vm, with_unexpected_label, unconstrained_ty),
            ReflectedMembership::NotMember
        );
    }
}
