//! Source-owned certification of symbolic structural Proxy routes.
//!
//! This is shape/contract evidence, not a target lookup or an executable
//! capture layout. Publication and value admission must consume it separately.

use telos_common::selector::{RestParameterShape, Selector, SelectorDomain, SurfaceRestDomain};
use telos_semantic::types::row::{SurfaceRouteArm, effective_declared_rest_arm_domain};
use telos_semantic::types::{
    id::TypeId,
    store::{TypeData, TypeStore},
};

use super::context::TypingContextData;
use super::environment::{RuntimeTypeEnvironment, RuntimeTypeRecipe, instantiate_ground_type_recipe};
use super::overlay::{RuntimeSurfaceRouteArm, RuntimeSurfaceRow};
use super::registry::RuntimeTypingRegistry;
use super::relation::RuntimeTypes;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CertifiedProxyRestArm {
    pub arm: RuntimeSurfaceRouteArm,
    pub effective_domain: SelectorDomain,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CertifiedProxyRestEntry {
    pub domain: SelectorDomain,
    pub arms: Box<[CertifiedProxyRestArm]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProxyRestCertificationError {
    RecursiveSurface,
    LegacyDomain,
    CompetingDomain,
    UnavailableExactShadow,
    UnavailableArm,
    InvalidArm,
    MultipleDomainsPerBase,
    ReservedDomain,
}

/// A ground recipe must preserve the actual published signature. The
/// certificate never substitutes a different normalized promise for S.
fn with_ground_callable<T>(
    context: &mut TypingContextData,
    registry: &RuntimeTypingRegistry,
    arm: RuntimeSurfaceRouteArm,
    check: impl FnOnce(&TypeStore, TypeId) -> Option<T>,
) -> Result<T, ProxyRestCertificationError> {
    use ProxyRestCertificationError as E;
    let grounded = instantiate_ground_type_recipe(
        RuntimeTypeRecipe::Closed(arm.signature),
        &RuntimeTypeEnvironment::new(Vec::new()),
        context,
        registry,
    )
    .ok_or(E::UnavailableArm)?;
    let mut adapter = RuntimeTypes::new_lazy(context, registry);
    let signature = adapter.ty(arm.signature).ok_or(E::UnavailableArm)?;
    if adapter.ty(grounded) != Some(signature) {
        return Err(E::UnavailableArm);
    }
    let TypeData::Callable(callable) = adapter.store.get(signature) else {
        return Err(E::InvalidArm);
    };
    if !adapter.store.is_proper_type(callable.return_type) || callable.parameters.iter().any(|parameter| !adapter.store.is_proper_type(parameter.ty)) {
        return Err(E::InvalidArm);
    }
    check(&adapter.store, signature).ok_or(E::InvalidArm)
}

/// Certify all required symbolic entries, retaining each arm's effective
/// selector domain independently of its declaration envelope. Optional entries
/// do not contribute authority, but must not be reopened by a required rest
/// entry. A currently unrepresentable publication is rejected before allocation.
pub(crate) fn certify_proxy_rest_entries(
    context: &mut TypingContextData,
    registry: &RuntimeTypingRegistry,
    row: &RuntimeSurfaceRow,
) -> Result<Box<[CertifiedProxyRestEntry]>, ProxyRestCertificationError> {
    use ProxyRestCertificationError as E;
    let mut certified = Vec::new();
    for (index, entry) in row.rest_entries.iter().enumerate().filter(|(_, entry)| !entry.optional) {
        if row.is_recursive {
            return Err(E::RecursiveSurface);
        }
        let SurfaceRestDomain::Declared(domain) = &entry.domain else {
            return Err(E::LegacyDomain);
        };
        if row
            .rest_entries
            .iter()
            .enumerate()
            .any(|(other_index, other)| other_index != index && entry.domain.overlaps(&other.domain))
        {
            return Err(E::CompetingDomain);
        }
        if crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS
            .iter()
            .any(|text| Selector::try_decode_exact(text).ok().is_some_and(|selector| domain.contains(&selector)))
        {
            return Err(E::ReservedDomain);
        }
        // The dispatch world has a single executable rest binding per base.
        // Even disjoint required domains of the same base cannot yet publish
        // separate generated stubs without losing one binding.
        if certified
            .iter()
            .any(|previous: &CertifiedProxyRestEntry| previous.domain.fixed().base == domain.fixed().base)
        {
            return Err(E::MultipleDomainsPerBase);
        }
        for exact in row.entries.iter() {
            let selector = Selector::try_decode_exact(&exact.selector).map_err(|_| E::UnavailableExactShadow)?;
            if !domain.contains(&selector) {
                continue;
            }
            if exact.optional || exact.arms.is_empty() || exact.arms.iter().any(|arm| !arm.routable) {
                return Err(E::UnavailableExactShadow);
            }
            let exact_domain = SelectorDomain::exact(selector);
            for &arm in exact.arms.iter() {
                with_ground_callable(context, registry, arm, |store, signature| {
                    let TypeData::Callable(callable) = store.get(signature) else {
                        return None;
                    };
                    exact_domain
                        .matches_parameter_layout(callable.parameters.iter().map(|p| {
                            (
                                p.label.as_deref(),
                                (p.rest == telos_ast::ast::RestMode::None && p.rest_value.is_none()).then_some(RestParameterShape::Fixed),
                            )
                        }))
                        .then_some(())
                })
                .map_err(|_| E::UnavailableExactShadow)?;
            }
        }
        if entry.arms.is_empty() || entry.arms.iter().any(|arm| !arm.routable) {
            return Err(E::UnavailableArm);
        }
        let mut arms = Vec::with_capacity(entry.arms.len());
        for &arm in entry.arms.iter() {
            let effective_domain = with_ground_callable(context, registry, arm, |store, signature| {
                effective_declared_rest_arm_domain(
                    store,
                    &entry.domain,
                    SurfaceRouteArm {
                        signature,
                        is_final: arm.is_final,
                        routable: arm.routable,
                    },
                )
            })?;
            arms.push(CertifiedProxyRestArm { arm, effective_domain });
        }
        certified.push(CertifiedProxyRestEntry {
            domain: domain.clone(),
            arms: arms.into_boxed_slice(),
        });
    }
    Ok(certified.into_boxed_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typing::handle::RuntimeTypeRef;
    use crate::typing::overlay::{
        RuntimeCallableParameter, RuntimeOverlayTypeNode as Node, RuntimePackRemainder as Tail, RuntimeSurfaceEntry, RuntimeSurfaceRestEntry,
        RuntimeTupleElement,
    };
    use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};

    fn domain(text: &str, pos: bool, lab: bool) -> SurfaceRestDomain {
        SurfaceRestDomain::declared(SelectorDomain::with_rest(Selector::try_decode_exact(text).unwrap(), pos, lab)).unwrap()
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
            is_final: false,
            routable: true,
        }
    }

    fn rest(domain: SurfaceRestDomain, arms: Vec<RuntimeSurfaceRouteArm>) -> RuntimeSurfaceRestEntry {
        RuntimeSurfaceRestEntry {
            domain,
            optional: false,
            arms: arms.into_boxed_slice(),
        }
    }

    fn row(rest_entries: Vec<RuntimeSurfaceRestEntry>) -> RuntimeSurfaceRow {
        RuntimeSurfaceRow {
            is_recursive: false,
            entries: Box::new([]),
            rest_entries: rest_entries.into_boxed_slice(),
            closed: false,
        }
    }

    #[test]
    fn certificate_preserves_declared_envelope_and_each_effective_arm() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let any = context.overlay.type_ref(Node::Special("Any".into()));
        let unit = context.overlay.type_ref(Node::Special("Unit".into()));
        let pack = context.overlay.type_ref(Node::Pack(Box::new([RuntimeTupleElement { label: None, ty: unit }])));
        let element = arm(&mut context, vec![capture(M::Complete, R::Element, pack)], unit);
        let finite = arm(&mut context, vec![capture(M::Complete, R::Lane, pack)], unit);
        let split = arm(
            &mut context,
            vec![capture(M::Positional, R::Element, unit), capture(M::Labeled, R::Unconstrained, any)],
            unit,
        );
        let d = domain("collect()", true, true);
        let source = row(vec![rest(d.clone(), vec![element, finite, split])]);
        let plan = certify_proxy_rest_entries(&mut context, &registry, &source).unwrap();
        let SurfaceRestDomain::Declared(declared) = d else { unreachable!() };
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].domain, declared);
        assert_eq!(plan[0].arms[0].arm, element);
        assert_eq!(plan[0].arms[0].effective_domain, declared);
        assert_eq!(plan[0].arms[1].arm, finite);
        assert_eq!(
            plan[0].arms[1].effective_domain,
            SelectorDomain::exact(Selector::try_decode_exact("collect(_)").unwrap())
        );
        assert_eq!(plan[0].arms[2].arm, split);
        assert_eq!(plan[0].arms[2].effective_domain, declared);
    }

    #[test]
    fn optional_unavailable_and_competing_entries_do_not_grant_authority() {
        use ProxyRestCertificationError as E;
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let any = context.overlay.type_ref(Node::Special("Any".into()));
        let unit = context.overlay.type_ref(Node::Special("Unit".into()));
        let source_arm = arm(&mut context, vec![capture(M::Positional, R::Element, any)], unit);
        let d = domain("collect()", true, false);
        let entry = rest(d.clone(), vec![source_arm]);
        let mut source = row(vec![RuntimeSurfaceRestEntry {
            optional: true,
            ..entry.clone()
        }]);
        assert!(certify_proxy_rest_entries(&mut context, &registry, &source).unwrap().is_empty());
        source.rest_entries = Box::new([entry.clone()]);
        let shadow = RuntimeSurfaceEntry {
            selector: "collect(_)".into(),
            optional: true,
            arms: Box::new([]),
        };
        source.entries = Box::new([shadow.clone()]);
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::UnavailableExactShadow));
        source.entries = Box::new([RuntimeSurfaceEntry {
            optional: false,
            ..shadow.clone()
        }]);
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::UnavailableExactShadow));
        source.entries = Box::new([RuntimeSurfaceEntry {
            optional: false,
            arms: Box::new([source_arm]),
            ..shadow.clone()
        }]);
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::UnavailableExactShadow));
        let fixed = arm(
            &mut context,
            vec![RuntimeCallableParameter {
                label: None,
                ty: any,
                rest: false,
                rest_mode: None,
                rest_value: None,
            }],
            unit,
        );
        source.entries = Box::new([RuntimeSurfaceEntry {
            optional: false,
            arms: Box::new([fixed]),
            ..shadow
        }]);
        assert!(certify_proxy_rest_entries(&mut context, &registry, &source).is_ok());
        source.entries = Box::new([]);
        source.rest_entries = Box::new([
            entry.clone(),
            RuntimeSurfaceRestEntry {
                optional: true,
                ..entry.clone()
            },
        ]);
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::CompetingDomain));
        source.rest_entries = Box::new([rest(d.clone(), vec![source_arm, RuntimeSurfaceRouteArm { routable: false, ..source_arm }])]);
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::UnavailableArm));
        source.rest_entries = Box::new([entry.clone()]);
        source.is_recursive = true;
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::RecursiveSurface));
        source.is_recursive = false;
        source.rest_entries = Box::new([entry, rest(domain("collect(named)", false, true), vec![source_arm])]);
        assert_eq!(certify_proxy_rest_entries(&mut context, &registry, &source), Err(E::MultipleDomainsPerBase));
    }

    #[test]
    fn missing_roles_unresolved_products_and_malformed_lanes_fail_closed() {
        use ProxyRestCertificationError as E;
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let any = context.overlay.type_ref(Node::Special("Any".into()));
        let unit = context.overlay.type_ref(Node::Special("Unit".into()));
        let unknown = context.overlay.type_ref(Node::SelfType(None));
        let opposite = context.overlay.type_ref(Node::OpenPack {
            elements: Box::new([]),
            positional_remainder: Tail::None,
            labeled_remainder: Tail::Typed(any),
        });
        let d = domain("collect()", true, false);
        for (parameter, expected) in [
            (capture(M::Positional, R::Lane, opposite), E::InvalidArm),
            (capture(M::Positional, R::Unconstrained, unit), E::InvalidArm),
            (capture(M::Positional, R::Lane, unknown), E::UnavailableArm),
            (
                RuntimeCallableParameter {
                    rest_value: None,
                    ..capture(M::Positional, R::Element, any)
                },
                E::InvalidArm,
            ),
        ] {
            let candidate = arm(&mut context, vec![parameter], unit);
            assert_eq!(
                certify_proxy_rest_entries(&mut context, &registry, &row(vec![rest(d.clone(), vec![candidate])])),
                Err(expected)
            );
        }
        let candidate = arm(&mut context, vec![capture(M::Positional, R::Element, any)], unit);
        let legacy = SurfaceRestDomain::try_decode("collect(...)").unwrap();
        assert_eq!(
            certify_proxy_rest_entries(&mut context, &registry, &row(vec![rest(legacy, vec![candidate])])),
            Err(E::LegacyDomain)
        );
        assert_eq!(
            certify_proxy_rest_entries(
                &mut context,
                &registry,
                &row(vec![rest(domain("doesNotUnderstand()", true, false), vec![candidate])])
            ),
            Err(E::ReservedDomain)
        );
    }
}
