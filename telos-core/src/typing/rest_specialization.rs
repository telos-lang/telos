//! Exact source-owned rest callable specialization, shared by runtime consumers.

use telos_common::selector::{Selector, SurfaceRestDomain};
use telos_semantic::types::row::{RestSpecializationError, SurfaceRouteArm, specialize_declared_rest_arm};

use super::context::TypingContextData;
use super::overlay::RuntimeSurfaceRouteArm;
use super::registry::RuntimeTypingRegistry;
use super::relation::RuntimeTypes;

/// Specialization failure retains the distinction between definite exclusion
/// and missing evidence. Only the former can discard a candidate arm.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RuntimeRestSpecializationError {
    OutsideDomain,
    IncompatibleCapture,
    InvalidDeclaration,
    Unavailable,
}

impl From<RestSpecializationError> for RuntimeRestSpecializationError {
    fn from(error: RestSpecializationError) -> Self {
        match error {
            RestSpecializationError::OutsideDomain => Self::OutsideDomain,
            RestSpecializationError::IncompatibleCapture => Self::IncompatibleCapture,
            RestSpecializationError::InvalidDeclaration => Self::InvalidDeclaration,
            RestSpecializationError::Unresolved => Self::Unavailable,
        }
    }
}

/// Authenticate the declaration layout and specialize its callable contract
/// to an exact incoming selector. This does not admit values or select an
/// executable target. Failed conversions publish no overlay nodes.
pub(crate) fn specialize_runtime_rest_arm(
    context: &mut TypingContextData,
    registry: &RuntimeTypingRegistry,
    domain: &SurfaceRestDomain,
    arm: RuntimeSurfaceRouteArm,
    selector: &Selector,
) -> Result<RuntimeSurfaceRouteArm, RuntimeRestSpecializationError> {
    use RuntimeRestSpecializationError as E;
    let SurfaceRestDomain::Declared(declared) = domain else {
        return Err(E::InvalidDeclaration);
    };
    if !declared.contains(selector) {
        return Err(E::OutsideDomain);
    }
    let (signature, delta) = {
        let mut adapter = RuntimeTypes::new_lazy(context, registry);
        let signature = adapter.ty(arm.signature).ok_or(E::Unavailable)?;
        let specialized = specialize_declared_rest_arm(
            &mut adapter.store,
            domain,
            SurfaceRouteArm {
                signature,
                is_final: arm.is_final,
                routable: arm.routable,
            },
            selector,
        )?;
        let mut overlay = context.overlay.type_transaction();
        let signature = adapter.to_runtime_type_ref(&mut overlay, specialized.signature).ok_or(E::Unavailable)?;
        (signature, overlay.finish())
    };
    context.overlay.commit_type_delta(delta);
    Ok(RuntimeSurfaceRouteArm { signature, ..arm })
}

fn specialize_one_arm_in_tx(
    adapter: &mut RuntimeTypes<'_>,
    overlay: &mut crate::typing::overlay::RuntimeTypingOverlayTypeTransaction<'_>,
    domain: &SurfaceRestDomain,
    arm: RuntimeSurfaceRouteArm,
    selector: &Selector,
) -> Result<Option<RuntimeSurfaceRouteArm>, RuntimeRestSpecializationError> {
    use RuntimeRestSpecializationError as E;
    let signature = adapter.ty(arm.signature).ok_or(E::Unavailable)?;
    match specialize_declared_rest_arm(
        &mut adapter.store,
        domain,
        SurfaceRouteArm {
            signature,
            is_final: arm.is_final,
            routable: arm.routable,
        },
        selector,
    ) {
        Ok(specialized) => {
            let signature = adapter.to_runtime_type_ref(overlay, specialized.signature).ok_or(E::Unavailable)?;
            Ok(Some(RuntimeSurfaceRouteArm { signature, ..arm }))
        }
        Err(RestSpecializationError::IncompatibleCapture) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Batch-specialize all viable source arms in one lazy `RuntimeTypes` adapter
/// and commit one overlay type transaction. When `effective_domains` is supplied
/// (1:1 with `arms`), arms whose effective shape excludes `selector` are
/// skipped before any `TypeStore` work.
pub(crate) fn specialize_runtime_rest_arms(
    context: &mut TypingContextData,
    registry: &RuntimeTypingRegistry,
    domain: &SurfaceRestDomain,
    arms: &[RuntimeSurfaceRouteArm],
    effective_domains: Option<&[telos_common::selector::SelectorDomain]>,
    selector: &Selector,
) -> Result<Box<[RuntimeSurfaceRouteArm]>, RuntimeRestSpecializationError> {
    use RuntimeRestSpecializationError as E;
    let SurfaceRestDomain::Declared(declared) = domain else {
        return Err(E::InvalidDeclaration);
    };
    if !declared.contains(selector) {
        return Err(E::OutsideDomain);
    }
    if let Some(effective) = effective_domains {
        if effective.len() != arms.len() {
            return Err(E::InvalidDeclaration);
        }
        if !effective.iter().any(|candidate| candidate.contains(selector)) {
            return Ok(Box::new([]));
        }
    }
    let (specialized_arms, delta) = {
        let mut adapter = RuntimeTypes::new_lazy(context, registry);
        let mut overlay = context.overlay.type_transaction();
        let mut results = Vec::with_capacity(arms.len());
        for (index, &arm) in arms.iter().enumerate() {
            if effective_domains.is_some_and(|effective| !effective[index].contains(selector)) {
                continue;
            }
            if let Some(specialized) = specialize_one_arm_in_tx(&mut adapter, &mut overlay, domain, arm, selector)? {
                results.push(specialized);
            }
        }
        (results.into_boxed_slice(), overlay.finish())
    };
    if !specialized_arms.is_empty() {
        context.overlay.commit_type_delta(delta);
    }
    Ok(specialized_arms)
}

/// Batch-specialize paired `(exposed, source)` rest arms in one transaction,
/// preserving exact 1:1 index alignment for correspondence-aware selection.
pub(crate) fn specialize_runtime_rest_arm_pairs(
    context: &mut TypingContextData,
    registry: &RuntimeTypingRegistry,
    domain: &SurfaceRestDomain,
    exposed_arms: &[RuntimeSurfaceRouteArm],
    source_arms: &[RuntimeSurfaceRouteArm],
    effective_domains: Option<&[telos_common::selector::SelectorDomain]>,
    selector: &Selector,
) -> Result<(Box<[RuntimeSurfaceRouteArm]>, Box<[RuntimeSurfaceRouteArm]>), RuntimeRestSpecializationError> {
    use RuntimeRestSpecializationError as E;
    let SurfaceRestDomain::Declared(declared) = domain else {
        return Err(E::InvalidDeclaration);
    };
    if exposed_arms.len() != source_arms.len() {
        return Err(E::InvalidDeclaration);
    }
    if !declared.contains(selector) {
        return Err(E::OutsideDomain);
    }
    if let Some(effective) = effective_domains {
        if effective.len() != exposed_arms.len() {
            return Err(E::InvalidDeclaration);
        }
        if !effective.iter().any(|candidate| candidate.contains(selector)) {
            return Ok((Box::new([]), Box::new([])));
        }
    }
    let ((exposed_out, source_out), delta) = {
        let mut adapter = RuntimeTypes::new_lazy(context, registry);
        let mut overlay = context.overlay.type_transaction();
        let mut exposed_results = Vec::with_capacity(exposed_arms.len());
        let mut source_results = Vec::with_capacity(source_arms.len());
        for (index, (&exp_arm, &src_arm)) in exposed_arms.iter().zip(source_arms.iter()).enumerate() {
            if effective_domains.is_some_and(|effective| !effective[index].contains(selector)) {
                continue;
            }
            match (
                specialize_one_arm_in_tx(&mut adapter, &mut overlay, domain, exp_arm, selector)?,
                specialize_one_arm_in_tx(&mut adapter, &mut overlay, domain, src_arm, selector)?,
            ) {
                (Some(exp_spec), Some(src_spec)) => {
                    exposed_results.push(exp_spec);
                    source_results.push(src_spec);
                }
                (None, None) => {}
                _ => return Err(E::InvalidDeclaration),
            }
        }
        ((exposed_results.into_boxed_slice(), source_results.into_boxed_slice()), overlay.finish())
    };
    if !exposed_out.is_empty() {
        context.overlay.commit_type_delta(delta);
    }
    Ok((exposed_out, source_out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typing::handle::{RuntimeOverlayTypeId, RuntimeTypeRef};
    use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode as Node, RuntimeTupleElement};
    use telos_common::selector::SelectorDomain;
    use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};

    fn exact(text: &str) -> Selector {
        Selector::try_decode_exact(text).unwrap()
    }

    fn domain(text: &str, pos: bool, lab: bool) -> SurfaceRestDomain {
        SurfaceRestDomain::declared(SelectorDomain::with_rest(exact(text), pos, lab)).unwrap()
    }

    fn fixed(label: Option<&str>, ty: RuntimeTypeRef) -> RuntimeCallableParameter {
        RuntimeCallableParameter {
            label: label.map(Into::into),
            ty,
            rest: false,
            rest_mode: None,
            rest_value: None,
        }
    }

    fn capture(mode: M, role: R, ty: RuntimeTypeRef) -> RuntimeCallableParameter {
        RuntimeCallableParameter {
            label: None,
            ty,
            rest: true,
            rest_mode: Some(mode),
            rest_value: Some(role),
        }
    }

    fn arm(context: &mut TypingContextData, parameters: Vec<RuntimeCallableParameter>, result: RuntimeTypeRef) -> RuntimeSurfaceRouteArm {
        RuntimeSurfaceRouteArm {
            signature: context.overlay.type_ref(Node::Callable {
                parameters: parameters.into_boxed_slice(),
                return_type: result,
            }),
            is_final: true,
            routable: false,
        }
    }

    fn assert_contract(
        context: &mut TypingContextData,
        registry: &RuntimeTypingRegistry,
        domain: &SurfaceRestDomain,
        arm: RuntimeSurfaceRouteArm,
        selector: &str,
        expected: Vec<RuntimeCallableParameter>,
        result: RuntimeTypeRef,
    ) {
        let actual = specialize_runtime_rest_arm(context, registry, domain, arm, &exact(selector)).unwrap();
        assert_eq!((actual.is_final, actual.routable), (arm.is_final, arm.routable));
        let expected = context.overlay.type_ref(Node::Callable {
            parameters: expected.into_boxed_slice(),
            return_type: result,
        });
        assert_eq!(actual.signature, expected);
        assert_eq!(specialize_runtime_rest_arm(context, registry, domain, arm, &exact(selector)), Ok(actual));
    }

    #[test]
    fn all_capture_layouts_specialize_in_raw_selector_order() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let any = context.overlay.type_ref(Node::Special("Any".into()));
        let unit = context.overlay.type_ref(Node::Special("Unit".into()));
        let pos = arm(
            &mut context,
            vec![fixed(None, unit), capture(M::Positional, R::Element, any), fixed(Some("mode"), unit)],
            unit,
        );
        let d = domain("collect(_,mode)", true, false);
        assert_contract(
            &mut context,
            &registry,
            &d,
            pos,
            "collect(_,mode)",
            vec![fixed(None, unit), fixed(Some("mode"), unit)],
            unit,
        );
        assert_contract(
            &mut context,
            &registry,
            &d,
            pos,
            "collect(_,_,_,mode)",
            vec![fixed(None, unit), fixed(None, any), fixed(None, any), fixed(Some("mode"), unit)],
            unit,
        );
        assert_eq!(
            specialize_runtime_rest_arm(&mut context, &registry, &d, pos, &exact("collect(_,mode,extra)")),
            Err(RuntimeRestSpecializationError::OutsideDomain)
        );

        let lab = arm(&mut context, vec![fixed(Some("mode"), unit), capture(M::Labeled, R::Element, any)], unit);
        let d = domain("collect(mode)", false, true);
        assert_contract(&mut context, &registry, &d, lab, "collect(mode)", vec![fixed(Some("mode"), unit)], unit);
        assert_contract(
            &mut context,
            &registry,
            &d,
            lab,
            "collect(mode,extra)",
            vec![fixed(Some("mode"), unit), fixed(Some("extra"), any)],
            unit,
        );

        let complete = arm(&mut context, vec![capture(M::Complete, R::Unconstrained, any)], unit);
        let split = arm(
            &mut context,
            vec![capture(M::Positional, R::Element, unit), capture(M::Labeled, R::Element, any)],
            unit,
        );
        let d = domain("collect()", true, true);
        for source in [complete, split] {
            assert_contract(&mut context, &registry, &d, source, "collect()", vec![], unit);
        }
        assert_contract(
            &mut context,
            &registry,
            &d,
            complete,
            "collect(_,extra)",
            vec![fixed(None, any), fixed(Some("extra"), any)],
            unit,
        );
        assert_contract(
            &mut context,
            &registry,
            &d,
            split,
            "collect(_,extra)",
            vec![fixed(None, unit), fixed(Some("extra"), any)],
            unit,
        );
    }

    #[test]
    fn pack_element_and_lane_roles_do_not_share_authority() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let any = context.overlay.type_ref(Node::Special("Any".into()));
        let unit = context.overlay.type_ref(Node::Special("Unit".into()));
        let pack = context.overlay.type_ref(Node::Pack(Box::new([RuntimeTupleElement { label: None, ty: unit }])));
        let element = arm(&mut context, vec![capture(M::Positional, R::Element, pack)], any);
        let lane = arm(&mut context, vec![capture(M::Positional, R::Lane, pack)], any);
        let d = domain("collect()", true, false);
        assert_contract(
            &mut context,
            &registry,
            &d,
            element,
            "collect(_,_)",
            vec![fixed(None, pack), fixed(None, pack)],
            any,
        );
        assert_contract(&mut context, &registry, &d, lane, "collect(_)", vec![fixed(None, unit)], any);
        for selector in ["collect()", "collect(_,_)"] {
            assert_eq!(
                specialize_runtime_rest_arm(&mut context, &registry, &d, lane, &exact(selector)),
                Err(RuntimeRestSpecializationError::IncompatibleCapture)
            );
        }
        let wrong_domain = domain("collect()", true, true);
        assert_eq!(
            specialize_runtime_rest_arm(&mut context, &registry, &wrong_domain, lane, &exact("collect(_)")),
            Err(RuntimeRestSpecializationError::InvalidDeclaration)
        );
        let unavailable = RuntimeSurfaceRouteArm {
            signature: RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(u32::MAX)),
            ..lane
        };
        assert_eq!(
            specialize_runtime_rest_arm(&mut context, &registry, &d, unavailable, &exact("collect(_)")),
            Err(RuntimeRestSpecializationError::Unavailable)
        );
    }
    #[test]
    fn malformed_opposite_lanes_and_unresolved_products_fail_closed() {
        use crate::typing::overlay::RuntimePackRemainder as Tail;
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let any = context.overlay.type_ref(Node::Special("Any".into()));
        let unit = context.overlay.type_ref(Node::Special("Unit".into()));
        let opposite_label = context.overlay.type_ref(Node::OpenPack {
            elements: Box::new([]),
            positional_remainder: Tail::None,
            labeled_remainder: Tail::Typed(any),
        });
        let opposite_pos = context.overlay.type_ref(Node::OpenPack {
            elements: Box::new([]),
            positional_remainder: Tail::Typed(any),
            labeled_remainder: Tail::None,
        });
        for (mode, pos, lab, pack) in [(M::Positional, true, false, opposite_label), (M::Labeled, false, true, opposite_pos)] {
            let d = domain("collect()", pos, lab);
            let source = arm(&mut context, vec![capture(mode, R::Lane, pack)], unit);
            assert_eq!(
                specialize_runtime_rest_arm(&mut context, &registry, &d, source, &exact("collect()")),
                Err(RuntimeRestSpecializationError::InvalidDeclaration)
            );
        }
        let unbound_self = context.overlay.type_ref(Node::SelfType(None));
        let source = arm(&mut context, vec![capture(M::Complete, R::Lane, unbound_self)], unit);
        assert_eq!(
            specialize_runtime_rest_arm(&mut context, &registry, &domain("collect()", true, true), source, &exact("collect()")),
            Err(RuntimeRestSpecializationError::Unavailable)
        );
    }
}
