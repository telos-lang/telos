//! Native members of the proxy synthesizer `Proxy` and of `Capability`.
//!
//! Covers `packages/universe/src/proxy.telos`. Both source constructors are
//! ordinary Telos members that check their evidence statically and then call
//! the internal natives here, which build the generated proxy type.

use crate::error::{PhResult, RuntimeError};
use crate::modules::semantic_lowering::InterceptionHandlerKind;
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Proxy::rawSynthesize(_,_)`
///
/// Builds an intercepting proxy over the target. Generic slot 0 is the
/// caller-selected source protocol `S` of `Proxy<S, T, I>(of:via:)`
/// (PROXY-SHAPE-FROM-S). A ground structural `S` may also supply
/// compiler-certified selector evidence; otherwise the runtime reifies `S`
/// (including `T::Surface` as `SurfaceOf(T)`). The target's own class never
/// widens the proxy. The handler is the witness already proved for
/// `I |= Intercept<S>`. The proxy carries the authority of the module that
/// called `Proxy(of:via:)` (PROXY-AUTHORITY).
#[telos_native_macros::primitive(Proxy, "rawSynthesize(_,_)", side = class, visibility = internal, types = "<S, T, I>(T, I) -> Unknown")]
pub fn proxy_raw_synthesize(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [target, interceptor] = args else {
        return Err(RuntimeError::Arity {
            signature: "Proxy.rawSynthesize(_,_)",
            found: args.len(),
            expected: 2,
        }
        .into());
    };
    let authority = vm.proxy_creator_authority();
    let surface = vm.current_native_generic_type(0).ok_or_else(|| {
        RuntimeError::Message(
            "Proxy.rawSynthesize has no reified source surface S in its runtime generic environment".into(),
        )
    })?;
    let creation = vm.proxy_creation_site().map(|(spec, _, _, closure)| (spec, closure));
    let only = creation
        .as_ref()
        .and_then(|(spec, _)| spec.selectors.as_ref())
        .map(|selectors| selectors.iter().map(|selector| vm.get_or_intern(selector)).collect::<Vec<_>>());
    let handler = vm.proxy_creation_handler(
        creation.as_ref().map(|(spec, closure)| (spec.as_ref(), *closure)),
        InterceptionHandlerKind::Interceptor,
    )?;
    vm.synthesize_proxy(*target, Some((*interceptor, handler)), None, Some(surface), only.as_deref(), authority)
}

/// Signature: `Proxy::rawTransform(_,_)`
///
/// Builds a transforming proxy over the target for
/// `Proxy.transforming<S, T, FA, FR, X>(of:via:)`. The exposed surface is
/// `TransformedSurface<S, FA, FR>`; the stub shape is that of `S`
/// (PROXY-SHAPE-FROM-S). The creating send must carry compiler-certified
/// creation evidence: the exact `TransformSend<S, FA, FR>` handler witness
/// with its stable `Site`/`ExposedArm` roles and the closed maps. The
/// mapped-result recipe is the canonical law `Proxy.mappedResult`, grounded
/// against each selected source arm. Without that evidence creation fails
/// closed; a non-identity argument map also fails closed, because this VM
/// selects exposed arms only where `FA` leaves the source domains unchanged.
#[telos_native_macros::primitive(Proxy, "rawTransform(_,_)", side = class, visibility = internal, types = "<S, T, X>(T, X) -> Unknown")]
pub fn proxy_raw_transform(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [target, transformer] = args else {
        return Err(RuntimeError::Arity {
            signature: "Proxy.rawTransform(_,_)",
            found: args.len(),
            expected: 2,
        }
        .into());
    };
    let authority = vm.proxy_creator_authority();
    let surface = vm.current_native_generic_type(0).ok_or_else(|| {
        RuntimeError::Message(
            "Proxy.rawTransform has no reified source surface S in its runtime generic environment".into(),
        )
    })?;
    let Some((creation, _, creator_env, creator_closure)) = vm.proxy_creation_site() else {
        return Err(RuntimeError::Message("Proxy.transforming has no compiler-certified creation evidence at this call site".into()).into());
    };
    if !creation.argument_map_identity {
        return Err(RuntimeError::Message(
            "Proxy.transforming with a non-identity argument map is not supported: exposed-arm selection over mapped domains is unimplemented".into(),
        )
        .into());
    }
    let only = creation
        .selectors
        .as_ref()
        .map(|selectors| selectors.iter().map(|selector| vm.get_or_intern(selector)).collect::<Vec<_>>());
    let handler = vm.proxy_creation_handler(Some((creation.as_ref(), creator_closure)), InterceptionHandlerKind::Transformer)?;
    let law = vm.proxy_mapped_result_law(*receiver)?;
    vm.synthesize_proxy(
        *target,
        Some((*transformer, handler)),
        Some((&creation, creator_env, law)),
        Some(surface),
        only.as_deref(),
        authority,
    )
}

/// Signature: `Proxy::mappedResultLawUnreachable()`
///
/// Body of the type-level law `Proxy.mappedResult`. The law's published
/// return type is the canonical mapped-result recipe `FR<Arm::Result>`; the
/// law itself is never a runtime operation, so reaching it always fails.
#[telos_native_macros::primitive(Proxy, "mappedResultLawUnreachable()", side = class, visibility = internal, types = "() -> Never")]
pub fn proxy_mapped_result_law_unreachable(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(RuntimeError::Message("Proxy.mappedResult is a type-level law and cannot be called".into()).into())
}

/// Signature: `Capability::rawAttenuate(_)`
///
/// Builds a closed attenuated capability over the target. The stub shape is
/// the selector set of the compiler-certified creation evidence attached to
/// the send that called `Capability.attenuate(_)`: `P`'s required, routable,
/// non-reserved entries (CAP-CLOSED, CAP-NO-EXTRA). `P` is never a runtime
/// generic argument. The capability carries the authority of the module whose
/// frame issued that send (PROXY-AUTHORITY). A call without evidence fails
/// closed rather than returning the target (CAP-NO-RECOVER).
#[telos_native_macros::primitive(Capability, "rawAttenuate(_)", side = class, visibility = internal, types = "<T>(T) -> Unknown")]
pub fn capability_raw_attenuate(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [target] = args else {
        return Err(RuntimeError::Arity {
            signature: "Capability.rawAttenuate(_)",
            found: args.len(),
            expected: 1,
        }
        .into());
    };
    let Some((spec, authority, _, _)) = vm.proxy_creation_site() else {
        return Err(RuntimeError::Message("Capability.attenuate(_) has no compiler-certified surface evidence at this call site".into()).into());
    };
    let Some(selectors) = spec.selectors.as_ref() else {
        return Err(RuntimeError::Message("Capability.attenuate(_) has no compiler-certified surface selectors at this call site".into()).into());
    };
    let only = selectors.iter().map(|selector| vm.get_or_intern(selector)).collect::<Vec<_>>();
    vm.synthesize_proxy(*target, None, None, None, Some(&only), authority)
}
