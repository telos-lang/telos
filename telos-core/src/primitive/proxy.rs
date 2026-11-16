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
/// Builds an intercepting proxy over the target. The exposed surface is the
/// native's first generic argument when the call edge fixed one, and the
/// target's exact runtime type otherwise. The handler is the witness that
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
    vm.synthesize_proxy(*target, Some(*interceptor), handler, surface, None, authority)
}
