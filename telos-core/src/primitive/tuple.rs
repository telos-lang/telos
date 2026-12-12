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
    vm.tuple_view_value(receiver).map(|v| v.len()).map(|len| Value::int(len as i64))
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
pub(crate) fn tuple_integer_lookup(vm: &VM, receiver: Value, key: Value) -> PhResult<Option<Value>> {
    use super::index::{NormalizedIndex, normalize_immediate_element_index};
    use num_traits::ToPrimitive;

    let tuple = expect_tuple_view(vm, &receiver)?;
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

    match normalize_immediate_element_index(index, tuple.len()) {
        NormalizedIndex::OutOfRange => Ok(None),
        NormalizedIndex::Valid(index) => tuple
            .get(index)
            .map(Some)
            .ok_or_else(|| RuntimeError::Internal("Tuple carrier is inconsistent with its visible shape".into()).into()),
    }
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
    let enum_id = vm.adt_registry.enum_by_declaration(&owner)
        .ok_or_else(|| RuntimeError::Internal("canonical Option enum is unavailable".into()))?;
    let specialization = vm.adt_registry.get_or_register_specialization(enum_id, result_type);
    match payload {
        Some(value) => vm.wrap_some_value(value, Some(specialization)).map_err(Into::into),
        None => Ok(Value::none_with_specialization(specialization)),
    }
}

/// Runtime portion of a checked native result contract. These recipes are
/// inputs to verification, NOT a certificate of source-site/arm provenance.
/// Only a separately authenticated canonical call edge may consume them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TupleAtCheckedResultRecipes {
    pub receiver: crate::typing::RuntimeTypeRecipe,
    pub key_term: crate::typing::RuntimeTypeRef,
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
    use crate::typing::{environment::{instantiate_reified_type_recipe, instantiate_tuple_key_recipe, instantiate_tuple_observation_with_presence},
        membership::{reflected_value_membership, ReflectedMembership}, relation};
    use telos_semantic::types::tuple_calculus::Presence;

    let depth = vm.temp_root_depth();
    vm.push_temp_root(receiver);
    vm.push_temp_root(key);
    let result = (|| -> PhResult<Value> {
        let expected_key = instantiate_tuple_key_recipe(recipes.key_term, environment, &vm.typing_registry)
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
        let (expected_payload, presence) = instantiate_tuple_observation_with_presence(
            receiver_bound, Some(&expected_key), &mut vm.runtime_typing_context, &vm.typing_registry,
        ).ok_or_else(|| RuntimeError::Internal("Tuple at checked result calculus is unavailable".into()))?;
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

/// Public safe lookup uses the reified source-declared broad result
/// contract. A precise call-site recipe is a separate future authority.
#[telos_native_macros::primitive(
    Tuple, "at(_)", params = [Object], returns = Object,
    types = "(Object) -> Object", signature = abi_erased, abi = shape, effects = pure
)]
pub fn tuple_at_shape(vm: &mut VM, receiver: Value, args: crate::method::ArgumentView) -> crate::error::VmDriveResult<crate::method::CallOutcome> {
    use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef};
    use telos_type_meta::{declaration::{PublishedTypeSlot, PublishedTypeAuthority}, type_node::{TypeNode, StaticArgumentRef}};
    use telos_type_meta::identity::{StableCallableOwnerRef, StableDispatchSide};
    if args.positional_count() != 1 || args.labeled_count() != 0 || args.physical_arity() != 1 {
        return Err(RuntimeError::Arity { signature: "at", expected: 1, found: args.physical_arity() }.into());
    }
    let key = args.positional(vm, 0).ok_or_else(|| RuntimeError::Internal("Tuple at key is unavailable".into()))?;
    let native = vm.native_method_contexts.last().ok_or_else(|| RuntimeError::Internal("Tuple at requires an active native call".into()))?;
    let method = native.method;
    let env_id = native.type_environment;
    let checked_site = native.tuple_at_result;
    if !is_tuple_at_native_method(vm, method) {
        return Err(RuntimeError::Internal("Tuple at native method provenance is invalid".into()).into());
    }
    vm.ensure_method_semantics(method)?;
    let (payload_recipe, result_recipe) = (|| {
        let reference = vm.typing_registry.method_semantics.get(method)?;
        let loaded = vm.typing_registry.get_pool(reference.pool)?;
        let record = loaded.bundle.callables.get(reference.record.0 as usize)?;
        let tuple = telos_semantic::metadata::stable_identity::to_stable_declaration(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple));
        if record.callable.owner != StableCallableOwnerRef::Declaration(tuple.clone())
            || record.callable.side != StableDispatchSide::Instance || record.callable.selector.as_ref() != "at(_)" {
            return None;
        }
        let PublishedTypeSlot::Known { form: result, authority: PublishedTypeAuthority::DeclaredAnnotation } = record.declared_return_type.as_ref()? else { return None; };
        let TypeNode::Applied { origin, arguments } = &loaded.bundle.types.get(result.0 as usize)?.form else { return None; };
        let option = telos_semantic::metadata::stable_identity::to_stable_declaration(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Option));
        if !matches!(&loaded.bundle.types.get(origin.0 as usize)?.form, TypeNode::Nominal { declaration } if declaration == &option) { return None; }
        let [StaticArgumentRef::Term(payload)] = arguments.as_ref() else { return None; };
        let TypeNode::TypeMemberProjection(projection) = &loaded.bundle.types.get(payload.0 as usize)?.form else { return None; };
        if !projection.arguments.is_empty()
            || !matches!(&projection.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if name.as_ref() == "Element")
            || !projection.source_declaration.as_ref().is_some_and(|source| source.owner == tuple && source.selector.as_ref() == "Element") {
            return None;
        }
        let recipe = |node| RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool: reference.pool, node });
        Some((recipe(*payload), recipe(*result)))
    })().ok_or_else(|| RuntimeError::Internal("Tuple at native declaration result authority is unavailable".into()))?;
    if let Some((recipes, caller_env)) = checked_site {
        let env = vm.runtime_type_environments.get(caller_env).cloned()
            .ok_or_else(|| RuntimeError::Internal("Tuple at checked caller environment is unavailable".into()))?;
        let result = tuple_at_with_checked_result(vm, receiver, key, &recipes, &env)
            .map_err(crate::error::VmDriveError::classify)?;
        return Ok(crate::method::CallOutcome::Returned(result));
    }
    let env = vm.runtime_type_environments.get(env_id).cloned()
        .ok_or_else(|| RuntimeError::Internal("Tuple at native type environment is unavailable".into()))?;
    let result = tuple_at_with_result_recipe(vm, receiver, key, payload_recipe, result_recipe, &env)
        .map_err(crate::error::VmDriveError::classify)?;
    Ok(crate::method::CallOutcome::Returned(result))
}

/// Identify the registered primary primitive, never another method by selector.
pub(crate) fn is_tuple_at_native_method(vm: &VM, method: ObjRef) -> bool {
    use telos_native_meta::{ImplementationProvenance, NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    vm.typing_registry.method_implementations.get(method).is_some_and(|implementation|
        implementation.kind == ImplementationProvenance::NativePrimitive
            && implementation.key == Some(PrimitiveKey { owner: UniverseKey::Tuple, side: NativeDispatch::Instance, selector: "at(_)", arm: "" })
            && implementation.abi == Some(PrimitiveAbi::Shape))
        && vm.heap.method(method).holder == Some(vm.universe.classes.resolve(UniverseKey::Tuple))
        && matches!(vm.heap.method(method).kind, crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Shape(_)))
}

#[telos_native_macros::primitive(Tuple, "rawAt(_)", visibility = internal)]
pub fn tuple_raw_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    tuple_integer_lookup(vm, *receiver, args[0])?.ok_or_else(|| RuntimeError::Internal("Tuple rawAt index is out of range".into()).into())
}

#[telos_native_macros::primitive(Tuple, "rawPositionalSize", visibility = internal)]
pub fn tuple_raw_positional_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let len = expect_tuple_view(vm, receiver)?.positional_len();
    Ok(Value::int(len as i64))
}

#[telos_native_macros::primitive(Tuple, "rawLabelAt(_)", visibility = internal)]
pub fn tuple_raw_label_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let tuple = expect_tuple_view(vm, receiver)?;
    let len = tuple.labels().len();
    match super::index::normalize_element_index(&vm.heap, &args[0], len)? {
        super::index::NormalizedIndex::Valid(idx) => {
            let label = tuple
                .labels()
                .get(idx)
                .copied()
                .ok_or_else(|| RuntimeError::Internal("Tuple rawLabelAt index is out of range".to_string()))?;
            Ok(Value::symbol(label))
        }
        super::index::NormalizedIndex::OutOfRange => Err(RuntimeError::Internal("Tuple rawLabelAt index is out of range".to_string()).into()),
    }
}

#[telos_native_macros::primitive(Tuple, "rawPositionals", visibility = internal)]
pub fn tuple_raw_positionals(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let values = expect_tuple_view(vm, receiver)?.positionals();
    finish_tuple(vm, values, Vec::new()).map_err(|error| crate::product::runtime_error(vm, "Tuple label", error).into())
}

#[telos_native_macros::primitive(Tuple, "rawLabeled", visibility = internal)]
pub fn tuple_raw_labeled(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let entries = expect_tuple_view(vm, receiver)?.labeled_entries();
    finish_tuple(vm, Vec::new(), entries).map_err(|error| crate::product::runtime_error(vm, "Tuple label", error).into())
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
            assert_eq!(tuple_integer_lookup(&vm, tuple, Value::int(key)).unwrap(), expected.map(Value::int));
        }
        for index in [BigInt::from(1u8) << 100usize, -(BigInt::from(1u8) << 100usize)] {
            let key = Value::obj(vm.heap.alloc(Object::LargeInt(index)));
            assert_eq!(tuple_integer_lookup(&vm, tuple, key).unwrap(), None);
        }
        assert!(tuple_integer_lookup(&vm, tuple, Value::float(1.0)).is_err());
        assert!(tuple_integer_lookup(&vm, tuple, Value::symbol(label)).is_err());
        assert_eq!(tuple_integer_lookup(&vm, Value::unit(), Value::int(-1)).unwrap(), None);
        assert!(tuple_integer_lookup(&vm, Value::int(0), Value::int(0)).is_err());
    }
}
