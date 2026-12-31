//! Acquisition of a checked bilateral operation. The nested prototype is the
//! executable recipe: it already owns both branches, call boundaries, private
//! decline targets and result transforms. Only the world is runtime-only.

use crate::bytecode::Bytecode;
use crate::callable::Callable;
use crate::heap::Heap;
use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide, StableProjectRef};

use super::send::DispatchWorldCapture;

#[derive(Clone, Debug)]
pub(crate) enum BilateralCapture {
    /// Executing the factory materializes its checked operator in a new world lease.
    Factory(std::sync::Arc<StableCallableRef>),
    /// The closure's BlockObject holds the matching type and witness environments.
    Bound(DispatchWorldCapture),
}

/// Both live compilation and validated prototype readmission use the same
/// builtin callable identity. A package with a spelling match has no privilege.
pub(crate) fn is_order_factory(id: &StableCallableRef) -> bool {
    let StableCallableOwnerRef::Declaration(owner) = &id.owner else {
        return false;
    };
    matches!(&owner.module.project, StableProjectRef::Builtin { namespace, .. } if namespace.as_ref() == "universe")
        && matches!(owner.module.path.as_ref(), [collection, module] if collection.as_ref() == "collection" && module.as_ref() == "btree_order")
        && matches!(owner.path.as_ref(), [class] if class.as_ref() == "FrozenOrder")
        && id.side == StableDispatchSide::Class
        && id.selector.as_ref() == "capture()"
}

/// Reject a changed factory body rather than silently freezing an unrelated
/// closure or accepting a comparison with no checked operator dispatch.
pub(crate) fn order_factory(heap: &Heap, factory: &Callable, owner: StableCallableRef) -> Result<BilateralCapture, String> {
    let mut templates = factory.chunk.code.iter().filter_map(|op| match op {
        Bytecode::Closure(slot) => Some(*slot),
        _ => None,
    });
    let (Some(slot), None) = (templates.next(), templates.next()) else {
        return Err("FrozenOrder.capture must construct one operator".into());
    };
    let template = factory
        .chunk
        .constants
        .get(usize::from(slot))
        .and_then(|value| value.as_obj())
        .and_then(|reference| heap.as_closure(reference))
        .ok_or("FrozenOrder.capture is missing its operator prototype")?;
    let operation = &template.callable;
    let code = &operation.chunk.code;
    if operation.arity != 2
        || !operation.upvalues.is_empty()
        || !code.iter().any(|op| matches!(op, Bytecode::ValidateOrdering { .. }))
        || !code.iter().any(|op| matches!(op, Bytecode::RaiseUnsupported { .. }))
    {
        return Err("FrozenOrder.capture requires a checked binary comparison with no value captures".into());
    }
    Ok(BilateralCapture::Factory(std::sync::Arc::new(owner)))
}
