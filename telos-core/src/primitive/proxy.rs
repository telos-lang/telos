//! Native members of the proxy synthesizer `Proxy` and of `Capability`.
//!
//! Covers `packages/universe/src/proxy.telos`. Both source constructors are
//! ordinary Telos members that check their evidence statically and then call
//! the internal natives here, which build the generated proxy type.

use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Proxy::rawSynthesize(_,_)`
///
/// Builds an intercepting proxy over the target. The stub shape is the
/// promised surface `T::Surface` (PROXY-SHAPE-FROM-S): a structural `T`
/// supplies compiler-certified creation evidence on the send that called
/// `Proxy(of:via:)`, and a nominal `T` is shaped from its reified class. The
/// target's own class never shapes the proxy. The handler is the witness that
/// `Proxy(of:via:)` proved for `I |= Intercept<T::Surface>`. The proxy carries
/// the authority of the module that called `Proxy(of:via:)`
/// (PROXY-AUTHORITY).
#[telos_native_macros::primitive(Proxy, "rawSynthesize(_,_)", side = class, visibility = internal, types = "<T, I>(T, I) -> Unknown")]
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
    let handler = vm.proxy_creator_handler_witness("intercept(around)");
    let surface = vm.current_native_generic_type(0);
    let only = vm
        .proxy_creation_site()
        .map(|(spec, _)| spec.selectors.iter().map(|selector| vm.get_or_intern(selector)).collect::<Vec<_>>());
    vm.synthesize_proxy(*target, Some(*interceptor), handler, surface, only.as_deref(), authority)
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
    let Some((spec, authority)) = vm.proxy_creation_site() else {
        return Err(RuntimeError::Message(
            "Capability.attenuate(_) has no compiler-certified surface evidence at this call site".into(),
        )
        .into());
    };
    let only = spec.selectors.iter().map(|selector| vm.get_or_intern(selector)).collect::<Vec<_>>();
    vm.synthesize_proxy(*target, None, None, None, Some(&only), authority)
}
