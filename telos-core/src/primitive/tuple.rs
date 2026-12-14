//! Native primitives on `Tuple`.
//!
//! Realizes the [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)
//! floor for [ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md)'s
//! native `Tuple`: freeze a `List`'s elements into a fixed slice, length, and
//! indexed get. These are internal-only (`size_`/`at_`), wrapped by the
//! `.telos`-defined public protocol (`size`/`at(_)`/`each(_)`/`==`/`hash`) in
//! `core.telos`. Literal construction uses `BuildTuple`; `rawFromList` exists only
//! as an internal conversion bridge for native-backed library values.
//!
//! **No mutation primitive exists** — `Tuple`'s immutability is a
//! representation guarantee ([`crate::heap::TupleObject`]'s `Box<[Value]>`),
//! not merely an absent selector.

use crate::error::{PhResult, RuntimeError};
use crate::heap::ObjRef;
use crate::primitive::{expect_list, expect_tuple_view};
use crate::product::finish_tuple;
use crate::value::Value;
use crate::vm::VM;

/// Extracts a non-negative integer index from `value` (mirrors
/// `primitive::list`'s identically-named helper).
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `value` is not a non-negative integer
/// `Number`.
pub(crate) fn expect_index(value: &Value) -> PhResult<usize> {
    if let Some(n) = value.as_int() {
        if n < 0 {
            Err(RuntimeError::Type {
                expected: "a non-negative integer index",
                found: "int",
            }
            .into())
        } else {
            Ok(n as usize)
        }
    } else if let Some(n) = value.as_float() {
        if !n.is_finite() || n < 0.0 || n.fract() != 0.0 {
            Err(RuntimeError::Type {
                expected: "a non-negative integer index",
                found: "float",
            }
            .into())
        } else {
            Ok(n as usize)
        }
    } else {
        Err(RuntimeError::Type {
            expected: "a non-negative integer index",
            found: value.type_name(),
        }
        .into())
    }
}

/// Internal `Tuple.class::rawFromList(_)` conversion bridge.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `args[0]` is not a `List`.
#[telos_native_macros::primitive(Tuple, "rawFromList(_)" , side = class, visibility = internal)]
pub fn tuple_from_list_internal(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let list_id: ObjRef = expect_list(vm, &args[0])?;
    let elements = vm.heap.list(list_id).elements().to_vec();
    finish_tuple(vm, elements, Vec::new()).map_err(|error| crate::product::runtime_error(vm, "Tuple label", error).into())
}

/// Signature: `Tuple::size_` — the tuple's fixed arity.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Tuple`.
#[inline]
pub(crate) fn tuple_raw_size_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    if let Some(meta) = receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)) {
        return Some(Value::int(meta.len as i64));
    }
    vm.tuple_view_value(receiver).map(|v| v.len()).map(|len| Value::int(len as i64))
}

#[inline]
pub(crate) fn tuple_raw_positional_size_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    if let Some(meta) = receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)) {
        return Some(Value::int(meta.len as i64));
    }
    vm.tuple_view_value(receiver).map(|v| Value::int(v.positional_len() as i64))
}

#[inline]
pub(crate) fn tuple_raw_labeled_size_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    if receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)).is_some() {
        return Some(Value::int(0));
    }
    vm.tuple_view_value(receiver).map(|v| Value::int(v.labeled_len() as i64))
}

pub(crate) fn tuple_raw_label_at_immediate_kernel(vm: &VM, receiver: Value, index: i64) -> PhResult<Option<Value>> {
    use super::index::{NormalizedIndex, normalize_immediate_element_index};
    if receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)).is_some() {
        return Err(RuntimeError::Internal("Tuple rawLabelAt index is out of range".to_string()).into());
    }
    let Some(tuple) = vm.tuple_view_value(receiver) else {
        return Ok(None);
    };
    let len = tuple.labels().len();
    match normalize_immediate_element_index(index, len) {
        NormalizedIndex::Valid(idx) => {
            let label = tuple
                .labels()
                .get(idx)
                .copied()
                .ok_or_else(|| RuntimeError::Internal("Tuple rawLabelAt index is out of range".to_string()))?;
            Ok(Some(Value::symbol(label)))
        }
        NormalizedIndex::OutOfRange => Err(RuntimeError::Internal("Tuple rawLabelAt index is out of range".to_string()).into()),
    }
}

#[telos_native_macros::primitive(Tuple, "rawSize", params = [], returns = Int, types = "() -> Int", visibility = internal, effects = pure, runtime_intrinsic = TupleSize)]
pub fn tuple_raw_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    tuple_raw_size_kernel(vm, *receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "Tuple",
            found: receiver.type_name(),
        }
        .into()
    })
}

/// Strict Int-only lookup over the visible total-order Tuple coordinates.
///
/// A valid key outside the visible shape is an ordinary miss. Invalid key
/// representations and inconsistent carrier storage are errors, not misses.
/// The source-typed native path must not inherit the Float compatibility
/// accepted by the general sequence-index helper.
pub(crate) fn tuple_integer_lookup(vm: &mut VM, receiver: Value, key: Value) -> PhResult<Option<Value>> {
    use super::index::{NormalizedIndex, normalize_immediate_element_index};
    use num_traits::ToPrimitive;

    let meta_info = receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id).cloned());
    let total_len = if let Some(ref meta) = meta_info {
        meta.len as usize
    } else {
        expect_tuple_view(vm, &receiver)?.len()
    };
    let index = if let Some(index) = key.as_int() {
        index
    } else if let Some(index) = key.as_obj().and_then(|id| vm.heap.as_large_int(id)) {
        // Materialized Tuple lengths are bounded by u32. An integer outside
        // i64 cannot address a component even after negative normalization.
        let Some(index) = index.to_i64() else { return Ok(None) };
        index
    } else {
        return Err(RuntimeError::Type {
            expected: "Int",
            found: key.type_name(),
        }
        .into());
    };

    match normalize_immediate_element_index(index, total_len) {
        NormalizedIndex::OutOfRange => Ok(None),
        NormalizedIndex::Valid(index) => {
            if let Some(meta) = meta_info {
                let abs_index = meta
                    .start
                    .checked_add(index as u32)
                    .ok_or_else(|| RuntimeError::Internal("MetadataTuple index overflow".into()))?;
                crate::typing::descriptor_materialize::materialize_metadata_tuple_element(vm, &meta.sequence, abs_index).map(Some)
            } else {
                expect_tuple_view(vm, &receiver)?
                    .get(index)
                    .map(Some)
                    .ok_or_else(|| RuntimeError::Internal("Tuple carrier is inconsistent with its visible shape".into()).into())
            }
        }
    }
}

/// Strict Symbol-only lookup over the Tuple's labeled lane.
pub(crate) fn tuple_symbol_lookup(vm: &VM, receiver: Value, key: Value) -> PhResult<Option<Value>> {
    if receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)).is_some() {
        let _ = key.as_symbol().map_err(|_| RuntimeError::Type {
            expected: "Symbol",
            found: key.type_name(),
        })?;
        return Ok(None);
    }
    let tuple = expect_tuple_view(vm, &receiver)?;
    let label = key.as_symbol().map_err(|_| RuntimeError::Type {
        expected: "Symbol",
        found: key.type_name(),
    })?;
    Ok(tuple.get_label(label))
}

/// Native safe lookup construction kernel. The payload classifier comes from
/// a separately authenticated, instantiated checked result recipe, not from
/// the receiver's runtime shape or the selected value. This is not yet a
/// public native entry or a call-site recipe authority.
pub(crate) fn tuple_at_with_payload(vm: &mut VM, receiver: Value, key: Value, payload_type: crate::typing::RuntimeTypeRef) -> PhResult<Value> {
    let payload = tuple_integer_lookup(vm, receiver, key)?;
    crate::typing::membership::build_exact_option(vm, payload_type, payload).map_err(Into::into)
}

/// Prepare an authenticated result recipe in the caller's active environment.
///
/// The caller must still establish exact call-site/operation authority. This
/// boundary checks that the independently supplied payload and result recipes
/// instantiate to the same canonical Option contract, including on a miss.
/// No type arguments are inferred from the physical Tuple or its payload.
pub(crate) fn tuple_at_with_result_recipe(
    vm: &mut VM,
    receiver: Value,
    key: Value,
    payload_recipe: crate::typing::RuntimeTypeRecipe,
    result_recipe: crate::typing::RuntimeTypeRecipe,
    environment: &crate::typing::RuntimeTypeEnvironment,
) -> PhResult<Value> {
    use crate::typing::environment::instantiate_reified_type_recipe;

    // Resolve the physical access first, so a malformed operand cannot be
    // classified as a miss. Root the selected value across recipe acquisition.
    let payload = tuple_integer_lookup(vm, receiver, key)?;
    let depth = vm.temp_root_depth();
    if let Some(value) = payload {
        vm.push_temp_root(value);
    }
    let result = (|| -> PhResult<Value> {
        let payload_type = instantiate_reified_type_recipe(payload_recipe, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple at payload recipe is not reified".into()))?;
        let result_type = instantiate_reified_type_recipe(result_recipe, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple at result recipe is not reified".into()))?;

        construct_reified_tuple_at_result(vm, payload, payload_type, result_type)
    })();
    vm.truncate_temp_roots(depth);
    result
}

pub(crate) fn tuple_get_with_result_recipe(
    vm: &mut VM,
    receiver: Value,
    key: Value,
    payload_recipe: crate::typing::RuntimeTypeRecipe,
    result_recipe: crate::typing::RuntimeTypeRecipe,
    environment: &crate::typing::RuntimeTypeEnvironment,
) -> PhResult<Value> {
    use crate::typing::environment::instantiate_reified_type_recipe;

    let payload = tuple_symbol_lookup(vm, receiver, key)?;
    let depth = vm.temp_root_depth();
    if let Some(value) = payload {
        vm.push_temp_root(value);
    }
    let result = (|| -> PhResult<Value> {
        let payload_type = instantiate_reified_type_recipe(payload_recipe, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple get payload recipe is not reified".into()))?;
        let result_type = instantiate_reified_type_recipe(result_recipe, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple get result recipe is not reified".into()))?;
        construct_reified_tuple_at_result(vm, payload, payload_type, result_type)
    })();
    vm.truncate_temp_roots(depth);
    result
}

/// Shared carrier construction. The caller must root the payload and
/// establish the authority of both reified type arguments.
fn construct_reified_tuple_at_result(
    vm: &mut VM,
    payload: Option<Value>,
    payload_type: crate::typing::RuntimeTypeRef,
    result_type: crate::typing::RuntimeTypeRef,
) -> PhResult<Value> {
    use crate::typing::{inspect, relation};
    let owner = telos_semantic::core_surface::CoreDeclarationIds::default().option;
    vm.ensure_canonical_universe_enum_registered(&owner)?;
    let option_root = vm
        .adt_registry
        .enum_by_declaration(&owner)
        .and_then(|id| vm.adt_registry.enum_descriptor(id))
        .map(|descriptor| descriptor.root_class)
        .ok_or_else(|| RuntimeError::Internal("canonical Option descriptor is unavailable".into()))?;
    use crate::typing::{RuntimeOverlayTypeNode, RuntimeStaticArgument, RuntimeTypeRef};
    use telos_type_meta::type_node::TypeNode;
    // Require an actual application, not an exact Some/None case. Base
    // metadata carries stable declaration identity even before a forward
    // runtime-class binding is installed; overlay nominals carry the
    // registered canonical enum root directly.
    let origin = match result_type {
        RuntimeTypeRef::Base { pool, node } => vm
            .typing_registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
            .and_then(|entry| match &entry.form {
                TypeNode::Applied { origin, .. } => Some(RuntimeTypeRef::Base { pool, node: *origin }),
                _ => None,
            }),
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id) {
            Some(RuntimeOverlayTypeNode::Applied { origin, .. }) => Some(*origin),
            _ => None,
        },
    }
    .ok_or_else(|| RuntimeError::Internal("Tuple at result recipe is not an applied Option".into()))?;
    let stable_owner = telos_semantic::metadata::stable_identity::to_stable_declaration(&owner);
    let canonical_origin = match origin {
        RuntimeTypeRef::Base { pool, node } => vm
            .typing_registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
            .is_some_and(|entry| matches!(&entry.form, TypeNode::Nominal { declaration } if declaration == &stable_owner)),
        RuntimeTypeRef::Overlay(id) => matches!(vm.runtime_typing_context.overlay.type_node(id),
            Some(RuntimeOverlayTypeNode::Nominal { class }) if *class == option_root),
    };
    if !canonical_origin {
        return Err(RuntimeError::Internal("Tuple at result recipe is not canonical Option".into()).into());
    }
    let arguments = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, result_type)
        .ok_or_else(|| RuntimeError::Internal("Tuple at Option recipe has no type arguments".into()))?;
    let [RuntimeStaticArgument::Term(argument)] = arguments.as_slice() else {
        return Err(RuntimeError::Internal("Tuple at Option recipe has invalid arguments".into()).into());
    };
    {
        let mut adapter = relation::RuntimeTypes::new(&vm.runtime_typing_context, &vm.typing_registry);
        let payload_id = adapter
            .ty(payload_type)
            .ok_or_else(|| RuntimeError::Internal("Tuple at payload type is unavailable".into()))?;
        if adapter.store.kind_of(payload_id) != telos_semantic::types::KindId::TYPE || adapter.ty(*argument) != Some(payload_id) {
            return Err(RuntimeError::Internal("Tuple at result recipe disagrees with its payload classifier".into()).into());
        }
    }

    // This is the defensive acquisition path, not a substitute for the
    // checked application's semantic proof. Unavailable membership cannot
    // authenticate an untrusted recipe. A qualified trusted execution
    // path may later elide this check using the published proof.
    if let Some(value) = payload {
        use crate::typing::membership::{ReflectedMembership, reflected_value_membership};
        if reflected_value_membership(vm, value, payload_type) != ReflectedMembership::Member {
            return Err(RuntimeError::Internal("Tuple at payload does not establish membership in its result classifier".into()).into());
        }
    }
    // Preserve the validated applied result itself. Reconstructing an
    // application through the runtime class's reverse nominal alias
    // would discard the stable declaration identity in the recipe.
    let enum_id = vm
        .adt_registry
        .enum_by_declaration(&owner)
        .ok_or_else(|| RuntimeError::Internal("canonical Option enum is unavailable".into()))?;
    let specialization = vm.adt_registry.get_or_register_specialization(enum_id, result_type);
    match payload {
        Some(value) => vm.wrap_some_value(value, Some(specialization)).map_err(Into::into),
        None => Ok(Value::none_with_specialization(specialization)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TupleCheckedOperation {
    SafeInteger,
    SafeSymbol,
    RaisingInteger,
    RaisingSymbol,
    RangeSlice,
}

impl TupleCheckedOperation {
    pub fn expected_selector(self) -> &'static str {
        match self {
            Self::SafeInteger => "at(_)",
            Self::SafeSymbol => "get(_)",
            Self::RaisingInteger | Self::RaisingSymbol | Self::RangeSlice => "[_]",
        }
    }
}

/// Runtime portion of a checked native result contract. These recipes are
/// inputs to verification, NOT a certificate of source-site/arm provenance.
/// Only a separately authenticated canonical call edge may consume them.
#[derive(Clone, Debug, PartialEq)]
pub enum TupleCheckedKeyRecipe {
    Integer(crate::typing::RuntimeTypeRef),
    Symbol(std::sync::Arc<str>),
    Range {
        lower: Option<crate::typing::RuntimeTypeRef>,
        upper: Option<crate::typing::RuntimeTypeRef>,
        upper_inclusive: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TupleAtCheckedResultRecipes {
    pub receiver: crate::typing::RuntimeTypeRecipe,
    pub key: TupleCheckedKeyRecipe,
    pub payload: crate::typing::RuntimeTypeRecipe,
    pub result: crate::typing::RuntimeTypeRecipe,
}

/// Defensive execution boundary for a precise Tuple integer lookup. Recheck
/// the static key, receiver bound and calculus result even on a physical miss.
/// The broad native method uses its declared recipe instead; source/portable
/// site authority must be established before routing a send to this function.
pub(crate) fn tuple_at_with_checked_result(
    vm: &mut VM,
    receiver: Value,
    key: Value,
    recipes: &TupleAtCheckedResultRecipes,
    environment: &crate::typing::RuntimeTypeEnvironment,
) -> PhResult<Value> {
    use crate::typing::{
        environment::{instantiate_reified_type_recipe, instantiate_tuple_key_recipe, instantiate_tuple_observation_with_presence},
        membership::{ReflectedMembership, reflected_value_membership},
        relation,
    };
    use telos_semantic::types::tuple_calculus::Presence;

    let depth = vm.temp_root_depth();
    vm.push_temp_root(receiver);
    vm.push_temp_root(key);
    let result = (|| -> PhResult<Value> {
        let TupleCheckedKeyRecipe::Integer(key_term) = &recipes.key else {
            return Err(RuntimeError::Internal("Tuple at checked site carries a non-Int key recipe".into()).into());
        };
        let expected_key = instantiate_tuple_key_recipe(*key_term, environment, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple at checked key term is not reified".into()))?;
        let actual_key = super::int::expect_int_big(&key, vm)?;
        if actual_key != expected_key {
            return Err(RuntimeError::Internal("Tuple at runtime key disagrees with its checked key".into()).into());
        }
        let receiver_bound = instantiate_reified_type_recipe(recipes.receiver, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple at checked receiver recipe is not reified".into()))?;
        if reflected_value_membership(vm, receiver, receiver_bound) != ReflectedMembership::Member {
            return Err(RuntimeError::Internal("Tuple at receiver does not establish membership in its checked bound".into()).into());
        }
        let (expected_payload, presence) =
            instantiate_tuple_observation_with_presence(receiver_bound, Some(&expected_key), &mut vm.runtime_typing_context, &vm.typing_registry)
                .ok_or_else(|| RuntimeError::Internal("Tuple at checked result calculus is unavailable".into()))?;
        let presence = presence.ok_or_else(|| RuntimeError::Internal("Tuple at checked receiver is uninhabited".into()))?;
        let payload_type = instantiate_reified_type_recipe(recipes.payload, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple at checked payload recipe is not reified".into()))?;
        if relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, payload_type, expected_payload) != Some(true) {
            return Err(RuntimeError::Internal("Tuple at checked payload disagrees with receiver/key calculus".into()).into());
        }
        let result_type = instantiate_reified_type_recipe(recipes.result, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple at checked Option recipe is not reified".into()))?;
        let payload = tuple_integer_lookup(vm, receiver, key)?;
        if matches!((presence, payload), (Presence::Guaranteed, None) | (Presence::Impossible, Some(_))) {
            return Err(RuntimeError::Internal("Tuple at physical presence disagrees with checked lookup facts".into()).into());
        }
        if let Some(value) = payload {
            vm.push_temp_root(value);
        }
        construct_reified_tuple_at_result(vm, payload, payload_type, result_type)
    })();
    vm.truncate_temp_roots(depth);
    result
}

pub(crate) fn tuple_get_with_checked_result(
    vm: &mut VM,
    receiver: Value,
    key: Value,
    recipes: &TupleAtCheckedResultRecipes,
    environment: &crate::typing::RuntimeTypeEnvironment,
) -> PhResult<Value> {
    use crate::typing::{
        environment::{instantiate_reified_type_recipe, instantiate_tuple_symbol_observation_with_presence},
        membership::{ReflectedMembership, reflected_value_membership},
        relation,
    };
    use telos_semantic::types::tuple_calculus::Presence;

    let TupleCheckedKeyRecipe::Symbol(expected_key) = &recipes.key else {
        return Err(RuntimeError::Internal("Tuple get checked site carries a non-Symbol key recipe".into()).into());
    };
    let actual_symbol = key.as_symbol().map_err(|_| RuntimeError::Type {
        expected: "Symbol",
        found: key.type_name(),
    })?;
    if vm.interner.lookup(actual_symbol) != expected_key.as_ref() {
        return Err(RuntimeError::Internal("Tuple get runtime key disagrees with its checked key".into()).into());
    }

    let depth = vm.temp_root_depth();
    vm.push_temp_root(receiver);
    vm.push_temp_root(key);
    let result = (|| -> PhResult<Value> {
        let receiver_bound = instantiate_reified_type_recipe(recipes.receiver, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple get checked receiver recipe is not reified".into()))?;
        if reflected_value_membership(vm, receiver, receiver_bound) != ReflectedMembership::Member {
            return Err(RuntimeError::Internal("Tuple get receiver does not establish membership in its checked bound".into()).into());
        }
        let (expected_payload, presence) =
            instantiate_tuple_symbol_observation_with_presence(receiver_bound, expected_key, &mut vm.runtime_typing_context, &vm.typing_registry)
                .ok_or_else(|| RuntimeError::Internal("Tuple get checked result calculus is unavailable".into()))?;
        let presence = presence.ok_or_else(|| RuntimeError::Internal("Tuple get checked receiver is uninhabited".into()))?;
        let payload_type = instantiate_reified_type_recipe(recipes.payload, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple get checked payload recipe is not reified".into()))?;
        if relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, payload_type, expected_payload) != Some(true) {
            return Err(RuntimeError::Internal("Tuple get checked payload disagrees with receiver/key calculus".into()).into());
        }
        let result_type = instantiate_reified_type_recipe(recipes.result, environment, &mut vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Tuple get checked Option recipe is not reified".into()))?;
        let payload = tuple_symbol_lookup(vm, receiver, key)?;
        if matches!((presence, payload), (Presence::Guaranteed, None) | (Presence::Impossible, Some(_))) {
            return Err(RuntimeError::Internal("Tuple get physical presence disagrees with checked lookup facts".into()).into());
        }
        if let Some(value) = payload {
            vm.push_temp_root(value);
        }
        construct_reified_tuple_at_result(vm, payload, payload_type, result_type)
    })();
    vm.truncate_temp_roots(depth);
    result
}

fn tuple_safe_lookup_declared_recipes(
    vm: &VM,
    method: ObjRef,
    selector: &str,
    labeled_only: bool,
) -> Option<(crate::typing::RuntimeTypeRecipe, crate::typing::RuntimeTypeRecipe)> {
    use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef};
    use telos_type_meta::{
        declaration::{PublishedTypeAuthority, PublishedTypeSlot},
        identity::{StableCallableOwnerRef, StableDispatchSide},
        type_node::{StaticArgumentRef, TypeMemberSelectorRef, TypeNode},
    };

    let reference = vm.typing_registry.method_semantics.get(method)?;
    let loaded = vm.typing_registry.get_pool(reference.pool)?;
    let record = loaded.bundle.callables.get(reference.record.0 as usize)?;
    let tuple = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
        telos_native_meta::UniverseKey::Tuple,
    ));
    if record.callable.owner != StableCallableOwnerRef::Declaration(tuple.clone())
        || record.callable.side != StableDispatchSide::Instance
        || record.callable.selector.as_ref() != selector
    {
        return None;
    }
    let PublishedTypeSlot::Known {
        form: result,
        authority: PublishedTypeAuthority::DeclaredAnnotation,
    } = record.declared_return_type.as_ref()?
    else {
        return None;
    };
    let TypeNode::Applied { origin, arguments } = &loaded.bundle.types.get(result.0 as usize)?.form else {
        return None;
    };
    let option = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
        telos_native_meta::UniverseKey::Option,
    ));
    if !matches!(&loaded.bundle.types.get(origin.0 as usize)?.form,
        TypeNode::Nominal { declaration } if declaration == &option)
    {
        return None;
    }
    let [StaticArgumentRef::Term(payload)] = arguments.as_ref() else {
        return None;
    };
    let TypeNode::TypeMemberProjection(projection) = &loaded.bundle.types.get(payload.0 as usize)?.form else {
        return None;
    };
    if !projection.arguments.is_empty()
        || !matches!(&projection.selector, TypeMemberSelectorRef::Named(name) if name.as_ref() == "Element")
        || !projection
            .source_declaration
            .as_ref()
            .is_some_and(|source| source.owner == tuple && source.selector.as_ref() == "Element")
    {
        return None;
    }
    if labeled_only {
        let TypeNode::TupleFromPacks { positionals, labeled } = &loaded.bundle.types.get(projection.subject.0 as usize)?.form else {
            return None;
        };
        if !matches!(&loaded.bundle.types.get(positionals.0 as usize)?.form,
            TypeNode::TypePack(elements) if elements.is_empty())
        {
            return None;
        }
        let TypeNode::TypeMemberProjection(labeled) = &loaded.bundle.types.get(labeled.0 as usize)?.form else {
            return None;
        };
        let complete_pack = telos_semantic::metadata::stable_identity::to_stable_declaration(
            &telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().complete_type_pack,
        );
        if !labeled.arguments.is_empty()
            || !matches!(&labeled.selector, TypeMemberSelectorRef::Named(name) if name.as_ref() == "Labeled")
            || labeled
                .source_declaration
                .as_ref()
                .is_some_and(|source| source.owner != complete_pack || source.selector.as_ref() != "Labeled")
        {
            return None;
        }
        let TypeNode::Parameter(parameter) = &loaded.bundle.types.get(labeled.subject.0 as usize)?.form else {
            return None;
        };
        if parameter.index != 0 || parameter.owner != telos_type_meta::generic::StableTypeParameterOwnerRef::Declaration(tuple.clone()) {
            return None;
        }
    }
    let recipe = |node| RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool: reference.pool, node });
    Some((recipe(*payload), recipe(*result)))
}

/// Public safe lookup uses the reified source-declared broad result
/// contract. A precise call-site recipe is a separate future authority.
#[telos_native_macros::primitive(
    Tuple, "at(_)", params = [Object], returns = Object,
    types = "(Object) -> Object", signature = abi_erased, abi = shape, effects = pure
)]
pub fn tuple_at_shape(vm: &mut VM, receiver: Value, args: crate::method::ArgumentView) -> crate::error::VmDriveResult<crate::method::CallOutcome> {
    if args.positional_count() != 1 || args.labeled_count() != 0 || args.physical_arity() != 1 {
        return Err(RuntimeError::Arity {
            signature: "at",
            expected: 1,
            found: args.physical_arity(),
        }
        .into());
    }
    let key = args
        .positional(vm, 0)
        .ok_or_else(|| RuntimeError::Internal("Tuple at key is unavailable".into()))?;
    let native = vm
        .native_method_contexts
        .last()
        .ok_or_else(|| RuntimeError::Internal("Tuple at requires an active native call".into()))?;
    let method = native.method;
    let env_id = native.type_environment;
    let checked_site = native.tuple_at_result.clone();
    if !is_tuple_at_native_method(vm, method) {
        return Err(RuntimeError::Internal("Tuple at native method provenance is invalid".into()).into());
    }
    vm.ensure_method_semantics(method)?;
    let (payload_recipe, result_recipe) = tuple_safe_lookup_declared_recipes(vm, method, "at(_)", false)
        .ok_or_else(|| RuntimeError::Internal("Tuple at native declaration result authority is unavailable".into()))?;
    if let Some((recipes, caller_env)) = checked_site {
        let env = vm
            .runtime_type_environments
            .get(caller_env)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("Tuple at checked caller environment is unavailable".into()))?;
        let result = tuple_at_with_checked_result(vm, receiver, key, recipes.as_ref(), &env).map_err(crate::error::VmDriveError::classify)?;
        return Ok(crate::method::CallOutcome::Returned(result));
    }
    let env = vm
        .runtime_type_environments
        .get(env_id)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("Tuple at native type environment is unavailable".into()))?;
    let result = tuple_at_with_result_recipe(vm, receiver, key, payload_recipe, result_recipe, &env).map_err(crate::error::VmDriveError::classify)?;
    Ok(crate::method::CallOutcome::Returned(result))
}

#[telos_native_macros::primitive(
    Tuple, "get(_)", params = [Object], returns = Object,
    types = "(Object) -> Object", signature = abi_erased, abi = shape, effects = pure
)]
pub fn tuple_get_shape(vm: &mut VM, receiver: Value, args: crate::method::ArgumentView) -> crate::error::VmDriveResult<crate::method::CallOutcome> {
    if args.positional_count() != 1 || args.labeled_count() != 0 || args.physical_arity() != 1 {
        return Err(RuntimeError::Arity {
            signature: "get",
            expected: 1,
            found: args.physical_arity(),
        }
        .into());
    }
    let key = args
        .positional(vm, 0)
        .ok_or_else(|| RuntimeError::Internal("Tuple get key is unavailable".into()))?;
    let native = vm
        .native_method_contexts
        .last()
        .ok_or_else(|| RuntimeError::Internal("Tuple get requires an active native call".into()))?;
    let method = native.method;
    let env_id = native.type_environment;
    let checked_site = native.tuple_at_result.clone();
    if !is_tuple_get_native_method(vm, method) {
        return Err(RuntimeError::Internal("Tuple get native method provenance is invalid".into()).into());
    }
    vm.ensure_method_semantics(method)?;
    let (payload_recipe, result_recipe) = tuple_safe_lookup_declared_recipes(vm, method, "get(_)", true)
        .ok_or_else(|| RuntimeError::Internal("Tuple get native declaration result authority is unavailable".into()))?;
    if let Some((recipes, caller_env)) = checked_site {
        let env = vm
            .runtime_type_environments
            .get(caller_env)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("Tuple get checked caller environment is unavailable".into()))?;
        let result = tuple_get_with_checked_result(vm, receiver, key, recipes.as_ref(), &env).map_err(crate::error::VmDriveError::classify)?;
        return Ok(crate::method::CallOutcome::Returned(result));
    }
    let env = vm
        .runtime_type_environments
        .get(env_id)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("Tuple get native type environment is unavailable".into()))?;
    let result = tuple_get_with_result_recipe(vm, receiver, key, payload_recipe, result_recipe, &env).map_err(crate::error::VmDriveError::classify)?;
    Ok(crate::method::CallOutcome::Returned(result))
}

/// Identify the registered primary primitive, never another method by selector.
pub(crate) fn is_tuple_at_native_method(vm: &VM, method: ObjRef) -> bool {
    use telos_native_meta::{ImplementationProvenance, NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    vm.typing_registry.method_implementations.get(method).is_some_and(|implementation| {
        implementation.kind == ImplementationProvenance::NativePrimitive
            && implementation.key
                == Some(PrimitiveKey {
                    owner: UniverseKey::Tuple,
                    side: NativeDispatch::Instance,
                    selector: "at(_)",
                    arm: "",
                })
            && implementation.abi == Some(PrimitiveAbi::Shape)
    }) && vm.heap.method(method).holder == Some(vm.universe.classes.resolve(UniverseKey::Tuple))
        && matches!(
            vm.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Shape(_))
        )
}

pub(crate) fn is_tuple_get_native_method(vm: &VM, method: ObjRef) -> bool {
    use telos_native_meta::{ImplementationProvenance, NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    vm.typing_registry.method_implementations.get(method).is_some_and(|implementation| {
        implementation.kind == ImplementationProvenance::NativePrimitive
            && implementation.key
                == Some(PrimitiveKey {
                    owner: UniverseKey::Tuple,
                    side: NativeDispatch::Instance,
                    selector: "get(_)",
                    arm: "",
                })
            && implementation.abi == Some(PrimitiveAbi::Shape)
    }) && vm.heap.method(method).holder == Some(vm.universe.classes.resolve(UniverseKey::Tuple))
        && matches!(
            vm.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Shape(_))
        )
}

pub(crate) fn is_tuple_subscript_int_native_method(vm: &VM, method: ObjRef) -> bool {
    use telos_native_meta::{ImplementationProvenance, NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    vm.typing_registry.method_implementations.get(method).is_some_and(|implementation| {
        implementation.kind == ImplementationProvenance::NativePrimitive
            && implementation.key
                == Some(PrimitiveKey {
                    owner: UniverseKey::Tuple,
                    side: NativeDispatch::Instance,
                    selector: "[_]",
                    arm: "Int",
                })
            && implementation.abi == Some(PrimitiveAbi::Value)
    }) && vm.heap.method(method).holder == Some(vm.universe.classes.resolve(UniverseKey::Tuple))
        && matches!(
            vm.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(_))
        )
}

pub(crate) fn is_tuple_subscript_symbol_native_method(vm: &VM, method: ObjRef) -> bool {
    use telos_native_meta::{ImplementationProvenance, NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    vm.typing_registry.method_implementations.get(method).is_some_and(|implementation| {
        implementation.kind == ImplementationProvenance::NativePrimitive
            && implementation.key
                == Some(PrimitiveKey {
                    owner: UniverseKey::Tuple,
                    side: NativeDispatch::Instance,
                    selector: "[_]",
                    arm: "Symbol",
                })
            && implementation.abi == Some(PrimitiveAbi::Value)
    }) && vm.heap.method(method).holder == Some(vm.universe.classes.resolve(UniverseKey::Tuple))
        && matches!(
            vm.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(_))
        )
}

pub(crate) fn is_tuple_subscript_range_native_method(vm: &VM, method: ObjRef) -> bool {
    use telos_native_meta::{ImplementationProvenance, NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    vm.typing_registry.method_implementations.get(method).is_some_and(|implementation| {
        implementation.kind == ImplementationProvenance::NativePrimitive
            && implementation.key
                == Some(PrimitiveKey {
                    owner: UniverseKey::Tuple,
                    side: NativeDispatch::Instance,
                    selector: "[_]",
                    arm: "Range",
                })
            && implementation.abi == Some(PrimitiveAbi::Value)
    }) && vm.heap.method(method).holder == Some(vm.universe.classes.resolve(UniverseKey::Tuple))
        && matches!(
            vm.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(_))
        )
}

/// Authenticate the native leaf selected for an admitted checked Tuple lookup.
/// The operation is derived from the already-authenticated operation kind,
/// never from selector spelling or the physical key value.
pub(crate) fn is_checked_tuple_lookup_native_method(vm: &VM, method: ObjRef, operation: TupleCheckedOperation) -> bool {
    match operation {
        TupleCheckedOperation::SafeInteger => is_tuple_at_native_method(vm, method),
        TupleCheckedOperation::SafeSymbol => is_tuple_get_native_method(vm, method),
        TupleCheckedOperation::RaisingInteger => is_tuple_subscript_int_native_method(vm, method),
        TupleCheckedOperation::RaisingSymbol => is_tuple_subscript_symbol_native_method(vm, method),
        TupleCheckedOperation::RangeSlice => is_tuple_subscript_range_native_method(vm, method),
    }
}

fn tuple_lookup_error(vm: &mut VM, class_name: &str, rendered: &str) -> RuntimeError {
    let rendered = rendered.to_string();
    let class_name = vm.interner.intern(class_name);
    let binding = vm
        .prelude_bindings
        .get(&class_name)
        .copied()
        .expect("Tuple lookup error class is defined by the Universe sources");
    let class_value = vm
        .heap
        .module(binding.module)
        .get_by_slot(binding.slot as usize)
        .expect("Tuple lookup error prelude binding is initialized");
    let class_id = crate::primitive::expect_class(vm, &class_value).expect("Tuple lookup error global is a class");
    let field_count = vm.heap.class(class_id).field_count;
    let mut instance = crate::heap::InstanceObject::new(class_id, field_count);
    instance.slots[0] = vm.alloc_string_value(rendered.clone());
    let error = Value::obj(vm.heap.alloc(crate::heap::Object::Instance(instance)));
    RuntimeError::Raise {
        error,
        rendered,
        traceback: None,
        help: None,
    }
}

#[telos_native_macros::primitive(
    Tuple, "[_]", arm = "Int",
    types = "(Int) -> Self::Element",
    effects = pure
)]
pub fn tuple_subscript_int(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    tuple_integer_lookup(vm, *receiver, args[0])?.ok_or_else(|| tuple_lookup_error(vm, "IndexError", "Tuple index out of range").into())
}

#[telos_native_macros::primitive(
    Tuple, "[_]", arm = "Symbol",
    types = "(Symbol) -> Self::Labeled::Element",
    effects = pure
)]
pub fn tuple_subscript_symbol(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    tuple_symbol_lookup(vm, *receiver, args[0])?.ok_or_else(|| tuple_lookup_error(vm, "KeyError", "Tuple label not found").into())
}

fn range_slice_coordinate_big(vm: &VM, value: Value) -> Option<num_bigint::BigInt> {
    use num_bigint::BigInt;
    use num_traits::FromPrimitive;
    if let Some(n) = value.as_obj().and_then(|id| vm.heap.as_large_int(id)) {
        Some(n.clone())
    } else if let Some(f) = value.as_float() {
        (f.is_finite() && f.fract() == 0.0).then(|| BigInt::from_f64(f)).flatten()
    } else {
        None
    }
}

#[inline]
pub(crate) fn normalize_range_slice_bound_i64(coord: i64, size: usize, inclusive: bool) -> usize {
    let size_i = size as i128;
    let c = coord as i128;
    let inc = i128::from(inclusive);
    if c < 0 {
        let shifted = size_i + c + inc;
        if shifted <= 0 {
            0
        } else if shifted >= size_i {
            size
        } else {
            shifted as usize
        }
    } else {
        let adjusted = c + inc;
        if adjusted >= size_i { size } else { adjusted as usize }
    }
}

pub(crate) fn normalize_range_slice_bound(coord: num_bigint::BigInt, size: usize, inclusive: bool) -> usize {
    use num_bigint::BigInt;
    use num_traits::ToPrimitive;
    let size_big = BigInt::from(size);
    let adjusted = if coord < BigInt::from(0) {
        let shifted = if inclusive { &size_big + &coord + 1 } else { &size_big + &coord };
        if shifted <= BigInt::from(0) {
            return 0;
        }
        shifted
    } else if inclusive {
        coord + 1
    } else {
        coord
    };
    if adjusted >= size_big { size } else { adjusted.to_usize().unwrap_or(0) }
}

fn normalize_range_slice_value(vm: &VM, value: Value, size: usize, inclusive: bool) -> Option<usize> {
    if let Some(n) = value.as_int() {
        return Some(normalize_range_slice_bound_i64(n, size, inclusive));
    }
    if let Some(f) = value.as_float() {
        if !f.is_finite() || f.fract() != 0.0 {
            return None;
        }
        if f.abs() > (i64::MAX as f64) {
            return Some(if f.is_sign_negative() { 0 } else { size });
        }
        return Some(normalize_range_slice_bound_i64(f as i64, size, inclusive));
    }
    range_slice_coordinate_big(vm, value).map(|coord| normalize_range_slice_bound(coord, size, inclusive))
}

#[telos_native_macros::primitive(
    Tuple, "[_]", arm = "Range",
    types = "(Range) -> (*: Self::Positionals::Element, **: Self::Labeled::Element)",
    effects = pure
)]
pub fn tuple_subscript_range(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let meta_info = receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id).cloned());
    let size = if let Some(ref meta) = meta_info {
        meta.len as usize
    } else {
        expect_tuple_view(vm, receiver)?.len()
    };
    let Some(range) = args[0].as_obj().and_then(|id| vm.heap.as_range(id)).copied() else {
        return Err(RuntimeError::Type {
            expected: "Range",
            found: args[0].type_name(),
        }
        .into());
    };
    // Validate and normalize both bounds before any empty/identity short-circuit
    // so invalid non-integral bounds on empty tuples still raise SliceError.
    let start = match range.lower() {
        None => 0,
        Some(lower) => match normalize_range_slice_value(vm, lower, size, false) {
            Some(bound) => bound,
            None => return Err(tuple_lookup_error(vm, "SliceError", "Range lower bound must be an integer coordinate").into()),
        },
    };
    let end = match range.upper() {
        None => size,
        Some(upper) => match normalize_range_slice_value(vm, upper, size, range.upper_inclusive()) {
            Some(bound) => bound,
            None => return Err(tuple_lookup_error(vm, "SliceError", "Range upper bound must be an integer coordinate").into()),
        },
    };
    if start >= end {
        return Ok(Value::unit());
    }
    if start == 0 && end == size {
        return Ok(*receiver);
    }

    if let Some(meta) = meta_info {
        let new_start = meta
            .start
            .checked_add(start as u32)
            .ok_or_else(|| RuntimeError::Internal("MetadataTuple slice offset overflow".into()))?;
        return Ok(Value::obj(vm.heap.alloc_metadata_tuple(std::sync::Arc::clone(&meta.sequence), new_start, (end - start) as u32)));
    }

    let tuple = expect_tuple_view(vm, receiver)?;
    let positional_len = tuple.positional_len();
    let pos_start = start.min(positional_len);
    let pos_end = end.min(positional_len);
    let lab_start = start.saturating_sub(positional_len);
    let lab_end = end.saturating_sub(positional_len);
    crate::product::finish_tuple_slice(
        vm,
        *receiver,
        pos_start as u32,
        (pos_end - pos_start) as u32,
        lab_start as u32,
        (lab_end - lab_start) as u32,
    )
    .map_err(|error| crate::product::runtime_error(vm, "Tuple slice", error).into())
}

#[telos_native_macros::primitive(Tuple, "rawAt(_)", visibility = internal)]
pub fn tuple_raw_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    tuple_integer_lookup(vm, *receiver, args[0])?.ok_or_else(|| RuntimeError::Internal("Tuple rawAt index is out of range".into()).into())
}

#[telos_native_macros::primitive(Tuple, "rawPositionalSize", params = [], returns = Int, types = "() -> Int", visibility = internal, effects = pure, runtime_intrinsic = TuplePositionalSize)]
pub fn tuple_raw_positional_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    tuple_raw_positional_size_kernel(vm, *receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "Tuple",
            found: receiver.type_name(),
        }
        .into()
    })
}

#[telos_native_macros::primitive(Tuple, "rawLabelAt(_)", params = [Int], returns = Symbol, types = "(Int) -> Symbol", visibility = internal, effects = pure, runtime_intrinsic = TupleLabelAt)]
pub fn tuple_raw_label_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    use num_traits::ToPrimitive;
    let len = if let Some(id) = receiver.as_obj().filter(|id| vm.heap.as_metadata_tuple(*id).is_some()) {
        let _ = id;
        0usize
    } else {
        expect_tuple_view(vm, receiver)?.labels().len()
    };
    let idx_opt = if let Some(n) = args[0].as_int() {
        (n >= 0).then_some(n as usize).filter(|&i| i < len)
    } else if let Some(bi) = args[0].as_obj().and_then(|id| vm.heap.as_large_int(id)) {
        (bi.sign() != num_bigint::Sign::Minus)
            .then(|| bi.to_usize())
            .flatten()
            .filter(|&i| i < len)
    } else {
        return Err(RuntimeError::Type {
            expected: "Int",
            found: args[0].type_name(),
        }
        .into());
    };
    let Some(idx) = idx_opt else {
        return Err(tuple_lookup_error(vm, "IndexError", "Tuple label index out of range").into());
    };
    let tuple = expect_tuple_view(vm, receiver)?;
    let label = tuple
        .labels()
        .get(idx)
        .copied()
        .ok_or_else(|| tuple_lookup_error(vm, "IndexError", "Tuple label index out of range"))?;
    Ok(Value::symbol(label))
}

#[telos_native_macros::primitive(Tuple, "rawPositionals", visibility = internal)]
pub fn tuple_raw_positionals(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)).is_some() {
        return Ok(*receiver);
    }
    let pos_len = expect_tuple_view(vm, receiver)?.positional_len() as u32;
    crate::product::finish_tuple_slice(vm, *receiver, 0, pos_len, 0, 0)
        .map_err(|error| crate::product::runtime_error(vm, "Tuple positionals", error).into())
}

#[telos_native_macros::primitive(Tuple, "rawLabeled", visibility = internal)]
pub fn tuple_raw_labeled(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)).is_some() {
        return Ok(Value::unit());
    }
    let lab_len = expect_tuple_view(vm, receiver)?.labeled_len() as u32;
    crate::product::finish_tuple_slice(vm, *receiver, 0, 0, 0, lab_len)
        .map_err(|error| crate::product::runtime_error(vm, "Tuple labeled", error).into())
}

/// Signature: `Tuple::slice_(_,_)` — rebuild a canonical half-open total-order slice.
///
/// `Range#sliceBounds_` owns bound interpretation. This primitive receives only
/// canonical coordinates and reconstructs through `finish_tuple` so a zero-length
/// result is the canonical `Unit` value. Values selected from the labeled suffix retain
/// their labels and encounter order.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] when the receiver is not a `Tuple`, either bound is
/// malformed, or the bounds do not satisfy `0 <= start <= end <= tuple size`.
#[telos_native_macros::primitive(Tuple, "rawSlice(_,_)" , visibility = internal)]
pub fn tuple_raw_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let tuple = expect_tuple_view(vm, receiver)?;
    let start = expect_index(&args[0])?;
    let end = expect_index(&args[1])?;
    if start > end || end > tuple.len() {
        return Err(RuntimeError::Type {
            expected: "slice bounds satisfying 0 <= start <= end <= tuple size",
            found: "invalid slice bounds",
        }
        .into());
    }

    let positional_len = tuple.positional_len();
    let values = tuple.values();
    let labels = tuple.labels().to_vec();
    let mut positionals = Vec::with_capacity(end.saturating_sub(start).min(positional_len.saturating_sub(start)));
    let mut labeled = Vec::with_capacity(end.saturating_sub(positional_len).min(labels.len()));
    for index in start..end {
        if index < positional_len {
            positionals.push(values[index]);
        } else {
            labeled.push((labels[index - positional_len], values[index]));
        }
    }
    finish_tuple(vm, positionals, labeled).map_err(|error| crate::product::runtime_error(vm, "Tuple label", error).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::Object;
    use num_bigint::BigInt;

    #[test]
    fn stable_tuple_g4_strict_integer_lookup_kernel() {
        let mut vm = VM::new_kernel();
        let label = vm.interner.intern("last");
        let tuple = finish_tuple(&mut vm, vec![Value::int(10), Value::int(20)], vec![(label, Value::int(30))]).unwrap();
        for (key, expected) in [
            (0, Some(10)),
            (1, Some(20)),
            (2, Some(30)),
            (-1, Some(30)),
            (-3, Some(10)),
            (-4, None),
            (3, None),
        ] {
            assert_eq!(tuple_integer_lookup(&mut vm, tuple, Value::int(key)).unwrap(), expected.map(Value::int));
        }
        for index in [BigInt::from(1u8) << 100usize, -(BigInt::from(1u8) << 100usize)] {
            let key = Value::obj(vm.heap.alloc(Object::LargeInt(index)));
            assert_eq!(tuple_integer_lookup(&mut vm, tuple, key).unwrap(), None);
        }
        assert!(tuple_integer_lookup(&mut vm, tuple, Value::float(1.0)).is_err());
        assert!(tuple_integer_lookup(&mut vm, tuple, Value::symbol(label)).is_err());
        assert_eq!(tuple_integer_lookup(&mut vm, Value::unit(), Value::int(-1)).unwrap(), None);
        assert!(tuple_integer_lookup(&mut vm, Value::int(0), Value::int(0)).is_err());
    }

    #[test]
    fn stable_tuple_g4c_runtime_slice_preserves_labels_and_bounds() {
        let mut vm = VM::new_kernel();
        let ready = vm.interner.intern("ready");
        let name = vm.interner.intern("name");
        let telos = vm.alloc_string_value("telos".to_string());
        let tuple = finish_tuple(&mut vm, vec![Value::int(7)], vec![(ready, Value::bool(true)), (name, telos)]).unwrap();

        let make_range = |vm: &mut VM, lower: Option<Value>, upper: Option<Value>, upper_inclusive: bool| {
            Value::obj(vm.heap.alloc(Object::Range(crate::heap::RangeObject::new(lower, upper, upper_inclusive))))
        };

        // Prefix across positional + labeled preserves the `#ready` label.
        let r02 = make_range(&mut vm, Some(Value::int(0)), Some(Value::int(2)), false);
        let sliced = tuple_subscript_range(&mut vm, &tuple, &[r02]).unwrap();
        let view = expect_tuple_view(&vm, &sliced).unwrap();
        assert_eq!(view.positional_len(), 1);
        assert_eq!(view.labels(), &[ready]);
        assert_eq!(view.values(), &[Value::int(7), Value::bool(true)]);

        // Inclusive labeled suffix preserves both labels and order.
        let r12i = make_range(&mut vm, Some(Value::int(1)), Some(Value::int(2)), true);
        let sliced = tuple_subscript_range(&mut vm, &tuple, &[r12i]).unwrap();
        let view = expect_tuple_view(&vm, &sliced).unwrap();
        assert_eq!(view.positional_len(), 0);
        assert_eq!(view.labels(), &[ready, name]);
        assert_eq!(view.values(), &[Value::bool(true), telos]);

        // Negative bounds: `-1..`, `..=-1`, `-2..-1`.
        let r_neg1_open = make_range(&mut vm, Some(Value::int(-1)), None, false);
        let sliced = tuple_subscript_range(&mut vm, &tuple, &[r_neg1_open]).unwrap();
        let view = expect_tuple_view(&vm, &sliced).unwrap();
        assert_eq!(view.positional_len(), 0);
        assert_eq!(view.labels(), &[name]);
        assert_eq!(view.values(), &[telos]);

        let r_open_neg1i = make_range(&mut vm, None, Some(Value::int(-1)), true);
        assert_eq!(tuple_subscript_range(&mut vm, &tuple, &[r_open_neg1i]).unwrap(), tuple);

        let r_neg2_neg1 = make_range(&mut vm, Some(Value::int(-2)), Some(Value::int(-1)), false);
        let sliced = tuple_subscript_range(&mut vm, &tuple, &[r_neg2_neg1]).unwrap();
        let view = expect_tuple_view(&vm, &sliced).unwrap();
        assert_eq!(view.positional_len(), 0);
        assert_eq!(view.labels(), &[ready]);
        assert_eq!(view.values(), &[Value::bool(true)]);

        // Whole fast path returns identical value (zero-copy).
        let r_whole = make_range(&mut vm, None, None, false);
        assert_eq!(tuple_subscript_range(&mut vm, &tuple, &[r_whole]).unwrap(), tuple);
        let r03 = make_range(&mut vm, Some(Value::int(0)), Some(Value::int(3)), false);
        assert_eq!(tuple_subscript_range(&mut vm, &tuple, &[r03]).unwrap(), tuple);

        // Empty / descending fast path returns Unit.
        for (lower, upper, inc) in [
            (Some(Value::int(2)), Some(Value::int(1)), false),
            (Some(Value::int(3)), Some(Value::int(3)), false),
            (Some(Value::int(-5)), Some(Value::int(-4)), false),
            (Some(Value::int(0)), Some(Value::float(-0.0)), false),
        ] {
            let range = make_range(&mut vm, lower, upper, inc);
            assert_eq!(tuple_subscript_range(&mut vm, &tuple, &[range]).unwrap(), Value::unit());
        }

        // Exact integral Float bound works at runtime; BigInt bounds clamp cleanly.
        let r_float = make_range(&mut vm, Some(Value::int(0)), Some(Value::float(2.0)), false);
        let sliced = tuple_subscript_range(&mut vm, &tuple, &[r_float]).unwrap();
        let view = expect_tuple_view(&vm, &sliced).unwrap();
        assert_eq!(view.positional_len(), 1);
        assert_eq!(view.labels(), &[ready]);

        let big_neg = Value::obj(vm.heap.alloc(Object::LargeInt(-(BigInt::from(1u8) << 100usize))));
        let big_pos = Value::obj(vm.heap.alloc(Object::LargeInt(BigInt::from(1u8) << 100usize)));
        let r_big = make_range(&mut vm, Some(big_neg), Some(big_pos), false);
        assert_eq!(tuple_subscript_range(&mut vm, &tuple, &[r_big]).unwrap(), tuple);

        // Non-Range key raises Type error.
        assert!(tuple_subscript_range(&mut vm, &tuple, &[Value::int(0)]).is_err());
    }

    #[test]
    fn stable_tuple_g4c_slice_bound_normalization_matches_reference() {
        // Direct reference translation of `Range.sliceBoundary` & `Range.sliceInclusiveEnd`
        // in `packages/universe/src/collection/range.telos`.
        let reference = |coord: &BigInt, size: usize, inclusive: bool| -> usize {
            use num_traits::ToPrimitive;
            let size_big = BigInt::from(size);
            let neg_size = -&size_big;
            if inclusive {
                if coord < &BigInt::from(0) {
                    if coord < &neg_size {
                        0
                    } else {
                        (&size_big + coord + 1u8).to_usize().unwrap()
                    }
                } else if coord >= &size_big {
                    size
                } else {
                    (coord + 1u8).to_usize().unwrap()
                }
            } else if coord < &BigInt::from(0) {
                if coord < &neg_size { 0 } else { (&size_big + coord).to_usize().unwrap() }
            } else if coord > &size_big {
                size
            } else {
                coord.to_usize().unwrap()
            }
        };

        for size in [0usize, 1, 2, 3, 7, 100] {
            let s = size as i64;
            let coords = [
                i64::MIN,
                i64::MIN + 1,
                -1000,
                -s - 2,
                -s - 1,
                -s,
                -s + 1,
                -2,
                -1,
                0,
                1,
                2,
                s - 1,
                s,
                s + 1,
                1000,
                i64::MAX - 1,
                i64::MAX,
            ];
            for inclusive in [false, true] {
                for &c in &coords {
                    let big = BigInt::from(c);
                    let expected = reference(&big, size, inclusive);
                    assert_eq!(
                        normalize_range_slice_bound_i64(c, size, inclusive),
                        expected,
                        "i64 mismatch for size={size}, coord={c}, inclusive={inclusive}"
                    );
                    assert_eq!(
                        normalize_range_slice_bound(big, size, inclusive),
                        expected,
                        "BigInt mismatch for size={size}, coord={c}, inclusive={inclusive}"
                    );
                }
                for huge in [
                    BigInt::from(1u8) << 100usize,
                    -(BigInt::from(1u8) << 100usize),
                    BigInt::from(i64::MAX) + 1,
                    BigInt::from(i64::MIN) - 1,
                ] {
                    let expected = reference(&huge, size, inclusive);
                    assert_eq!(
                        normalize_range_slice_bound(huge.clone(), size, inclusive),
                        expected,
                        "Huge BigInt mismatch for size={size}, coord={huge}, inclusive={inclusive}"
                    );
                }
            }
        }
    }

    #[test]
    fn stable_tuple_g7_tuple_slice_root_view_gc_exactness_and_parity() {
        let mut vm = VM::new();
        let ready = vm.interner.intern("ready");
        let hidden = vm.interner.intern("hidden");
        let name = vm.interner.intern("name");
        let name_str = vm.alloc_string_value("telos".into());
        let tuple = crate::product::finish_tuple(
            &mut vm,
            vec![Value::int(10), Value::int(20)],
            vec![(hidden, Value::int(99)), (ready, Value::bool(true)), (name, name_str)],
        )
        .unwrap();
        let root_id = tuple.as_obj().unwrap();
        assert!(vm.heap.as_tuple(root_id).is_some(), "root must be compact TupleObject");

        let make_range = |vm: &mut VM, lower: Option<Value>, upper: Option<Value>, upper_inclusive: bool| {
            Value::obj(vm.heap.alloc(Object::Range(crate::heap::RangeObject::new(lower, upper, upper_inclusive))))
        };
        // Cross-lane slice [1, 4) -> (20, hidden: 99, ready: true)
        let r14 = make_range(&mut vm, Some(Value::int(1)), Some(Value::int(4)), false);
        let slice1 = tuple_subscript_range(&mut vm, &tuple, &[r14]).unwrap();
        let slice1_id = slice1.as_obj().unwrap();
        assert!(vm.heap.as_tuple_slice(slice1_id).is_some(), "slice must be TupleSliceObject");
        assert_eq!(slice1.class(&vm), vm.universe.classes.tuple_class);

        // Nested slice [1, 3) on slice1 -> (hidden: 99, ready: true)
        // Must compose directly to root_id (no slice-of-slice chain)!
        let r13 = make_range(&mut vm, Some(Value::int(1)), Some(Value::int(3)), false);
        let slice2 = tuple_subscript_range(&mut vm, &slice1, &[r13]).unwrap();
        let slice2_id = slice2.as_obj().unwrap();
        let slice2_obj = vm.heap.as_tuple_slice(slice2_id).expect("nested slice must be TupleSliceObject");
        assert_eq!(slice2_obj.root(), root_id, "nested slice must point directly to ultimate root");
        assert_eq!(slice2_obj.positional_start(), 2);
        assert_eq!(slice2_obj.positional_len(), 0);
        assert_eq!(slice2_obj.labeled_start(), 0);
        assert_eq!(slice2_obj.labeled_len(), 2);

        // Hidden label `name` must NOT be visible on slice2.
        let view2 = expect_tuple_view(&vm, &slice2).unwrap();
        assert_eq!(view2.positional_len(), 0);
        assert_eq!(view2.labeled_len(), 2);
        assert_eq!(view2.labels(), &[hidden, ready]);
        assert_eq!(view2.get_label(name), None);
        assert_eq!(view2.get_label(ready), Some(Value::bool(true)));

        // Structural exactness / equality parity with dense Tuple (hidden: 99, ready: true).
        let dense_eq = crate::product::finish_tuple(&mut vm, vec![], vec![(hidden, Value::int(99)), (ready, Value::bool(true))]).unwrap();
        assert!(vm.semantic_same(slice2, dense_eq).unwrap(), "slice must be semantically equal to dense tuple");
        assert!(vm.semantic_same(dense_eq, slice2).unwrap());
        assert!(!vm.semantic_same(slice2, tuple).unwrap());

        // Lazy runtime type reconstruction must match visible shape, not root.
        let slice2_ty = crate::typing::reify::runtime_type_of_value(&mut vm, slice2);
        let dense_ty = crate::typing::reify::runtime_type_of_value(&mut vm, dense_eq);
        assert!(
            crate::typing::inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, slice2_ty, dense_ty),
            "slice runtime type must match visible dense tuple shape"
        );

        // Malformed slice offsets fail cleanly at finish_tuple_slice and tuple_view.
        assert!(crate::product::finish_tuple_slice(&mut vm, tuple, 2, 1, 0, 0).is_err());
        assert!(crate::product::finish_tuple_slice(&mut vm, tuple, 0, 0, 3, 1).is_err());
        assert!(crate::product::finish_tuple_slice(&mut vm, Value::int(1), 0, 1, 0, 0).is_err());

        // GC stress: keep only slice2 rooted (drop root tuple and slice1); root_id must survive!
        vm.push_root_for_test(slice2);
        vm.force_gc();
        let popped = vm.pop_root_for_test().unwrap();
        assert_eq!(popped, slice2);
        let view_after_gc = expect_tuple_view(&vm, &popped).unwrap();
        assert_eq!(view_after_gc.get_label(ready), Some(Value::bool(true)));
        assert_eq!(view_after_gc.get_label(hidden), Some(Value::int(99)));
    }
}
