//! Nominal variance with selector-keyed protocol fragments.

use super::{MapTypeHierarchy, is_subtype};
use crate::identity::DeclarationId;
use crate::types::id::{KindId, TypeId};
use crate::types::row::{SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail};
use crate::types::store::{CallableType, TypeStore};
use crate::types::variance::Variance;
use telos_common::selector::Selector;
use telos_modules::identity::ModuleId;

fn decl(name: &str) -> DeclarationId {
    DeclarationId::new(ModuleId::universe_root(), name.into())
}

fn generic_form(store: &mut TypeStore, name: &str, variance: &[Variance]) -> TypeId {
    let declaration = decl(name);
    for (index, &parameter) in variance.iter().enumerate() {
        store.set_parameter_variance(declaration.clone(), index as u32, parameter);
    }
    let kind = store.arrow_kind(vec![KindId::TYPE; variance.len()].into_boxed_slice(), KindId::TYPE);
    store.nominal_form(declaration, kind)
}

fn fragment(store: &mut TypeStore, selectors: &[&str], tail: SurfaceRowTail) -> TypeId {
    let result = store.any();
    let signature = store.callable(CallableType {
        parameters: Box::new([]),
        return_type: result,
    });
    let entries = selectors
        .iter()
        .map(|selector| SurfaceRowEntry {
            selector: Selector::try_decode_exact(selector).unwrap(),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature,
                is_final: false,
                routable: true,
            }]),
        })
        .collect();
    store.surface(SurfaceRowData::new(entries, vec![], tail).unwrap())
}

fn applied(store: &mut TypeStore, origin: TypeId, arguments: &[TypeId]) -> TypeId {
    store.apply_type_form(origin, arguments).unwrap()
}

#[test]
fn bound_family_covariance_uses_selector_keyed_fragment_subtyping() {
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let richer = fragment(&mut store, &["render(_)", "flush()"], SurfaceRowTail::Open);
    let smaller = fragment(&mut store, &["render(_)"], SurfaceRowTail::Open);
    let unrelated = fragment(&mut store, &["delete(_)"], SurfaceRowTail::Open);

    for name in ["TestFamily", "TestBoundMethodFamily"] {
        let form = generic_form(&mut store, name, &[Variance::Covariant]);
        let rich = applied(&mut store, form, &[richer]);
        let small = applied(&mut store, form, &[smaller]);
        let other = applied(&mut store, form, &[unrelated]);
        assert!(is_subtype(&mut store, &hierarchy, rich, small));
        assert!(!is_subtype(&mut store, &hierarchy, small, rich));
        assert!(!is_subtype(&mut store, &hierarchy, rich, other), "selector identity must not be erased");
    }
}

#[test]
fn unbound_family_receiver_and_fragment_variance_are_independent() {
    let mut store = TypeStore::new();
    let mut hierarchy = MapTypeHierarchy::new();
    let animal = store.nominal(decl("TestAnimal"));
    let cat = store.nominal(decl("TestCat"));
    hierarchy.insert(decl("TestCat"), decl("TestAnimal"));
    let richer = fragment(&mut store, &["render(_)", "flush()"], SurfaceRowTail::Open);
    let smaller = fragment(&mut store, &["render(_)"], SurfaceRowTail::Open);

    for name in ["TestUnboundFamily", "TestMethodFamily"] {
        let form = generic_form(&mut store, name, &[Variance::Contravariant, Variance::Covariant]);
        let wide_receiver_rich = applied(&mut store, form, &[animal, richer]);
        let narrow_receiver_small = applied(&mut store, form, &[cat, smaller]);
        let narrow_receiver_rich = applied(&mut store, form, &[cat, richer]);
        let wide_receiver_small = applied(&mut store, form, &[animal, smaller]);
        assert!(is_subtype(&mut store, &hierarchy, wide_receiver_rich, narrow_receiver_small));
        assert!(is_subtype(&mut store, &hierarchy, wide_receiver_rich, narrow_receiver_rich));
        assert!(is_subtype(&mut store, &hierarchy, wide_receiver_rich, wide_receiver_small));
        assert!(!is_subtype(&mut store, &hierarchy, narrow_receiver_rich, wide_receiver_rich));
        assert!(!is_subtype(&mut store, &hierarchy, wide_receiver_small, wide_receiver_rich));
    }
}

#[test]
fn family_covariance_respects_closed_surface_exactness() {
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let richer = fragment(&mut store, &["render(_)", "flush()"], SurfaceRowTail::Closed);
    let smaller = fragment(&mut store, &["render(_)"], SurfaceRowTail::Closed);
    let form = generic_form(&mut store, "TestFamily", &[Variance::Covariant]);
    let rich = applied(&mut store, form, &[richer]);
    let small = applied(&mut store, form, &[smaller]);
    assert!(!is_subtype(&mut store, &hierarchy, rich, small));
    assert!(!is_subtype(&mut store, &hierarchy, small, rich));

    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancel = crate::types::outcome::CancellationToken::new();
    assert!(super::check_family_fragment_attenuation(&mut store, &hierarchy, richer, smaller, &mut budget, &cancel).is_proven());
    assert!(!super::check_family_fragment_attenuation(&mut store, &hierarchy, smaller, richer, &mut budget, &cancel).is_proven());
}

#[test]
fn exact_method_parameters_remain_invariant() {
    let mut store = TypeStore::new();
    let mut hierarchy = MapTypeHierarchy::new();
    let animal = store.nominal(decl("TestAnimal"));
    let cat = store.nominal(decl("TestCat"));
    hierarchy.insert(decl("TestCat"), decl("TestAnimal"));
    for name in ["TestMethod", "TestBoundMethod"] {
        let form = generic_form(&mut store, name, &[Variance::Invariant, Variance::Invariant, Variance::Invariant]);
        let wide = applied(&mut store, form, &[animal, animal, animal]);
        for args in [[cat, animal, animal], [animal, cat, animal], [animal, animal, cat]] {
            let narrow = applied(&mut store, form, &args);
            assert!(!is_subtype(&mut store, &hierarchy, narrow, wide));
            assert!(!is_subtype(&mut store, &hierarchy, wide, narrow));
        }
    }
}

#[test]
fn family_restriction_coverage_ignores_optional_requested_entries() {
    use crate::types::store::TypeData;
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let source = fragment(&mut store, &["render(_)", "other()"], SurfaceRowTail::Closed);
    let target = fragment(&mut store, &["render(_)", "flush()"], SurfaceRowTail::Closed);
    let TypeData::Surface(row_id) = store.get(target) else { unreachable!() };
    let mut row = store.surface_row(*row_id).clone();
    let mut entries = row.entries.to_vec();
    entries.iter_mut().find(|entry| entry.selector.encode() == "flush()").unwrap().optional = true;
    row.entries = entries.into_boxed_slice();
    let target = store.surface(row);
    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancel = crate::types::outcome::CancellationToken::new();
    assert!(super::check_family_fragment_attenuation(&mut store, &hierarchy, source, target, &mut budget, &cancel).is_proven());
    assert!(!is_subtype(&mut store, &hierarchy, source, target));
}

#[test]
fn exact_family_restriction_certifies_only_visible_required_scope() {
    use crate::types::family::certify_exact_family_restriction;
    use crate::types::store::TypeData;
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let family_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Family);
    store.set_parameter_variance(family_decl.clone(), 0, Variance::Covariant);
    let kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
    let form = store.nominal_form(family_decl, kind);
    let source = fragment(&mut store, &["read()", "read(_)"], SurfaceRowTail::Closed);
    let requested = fragment(&mut store, &["read()", "flush()"], SurfaceRowTail::Open);
    let TypeData::Surface(row_id) = store.get(requested) else { unreachable!() };
    let mut row = store.surface_row(*row_id).clone();
    let mut entries = row.entries.to_vec();
    entries.iter_mut().find(|entry| entry.selector.encode() == "flush()").unwrap().optional = true;
    row.entries = entries.into_boxed_slice();
    let requested = store.surface(row);
    let family = applied(&mut store, form, &[source]);
    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancel = crate::types::outcome::CancellationToken::new();
    let proof = certify_exact_family_restriction(&mut store, &hierarchy, family, requested, &mut budget, &cancel).unwrap();
    assert_eq!(proof.source_fragment(), source);
    assert_eq!(proof.retained_routes().len(), 1);
    assert_eq!(proof.retained_routes()[0].selector(), &Selector::try_decode_exact("read()").unwrap());
    assert_eq!(proof.retained_routes()[0].source_fragment(), source);
    assert_eq!(proof.scope().single_exact(), Some(&Selector::try_decode_exact("read()").unwrap()));
    assert!(!proof.scope().contains(&Selector::try_decode_exact("read(_)").unwrap()));
    assert!(!proof.scope().contains(&Selector::try_decode_exact("flush()").unwrap()));
    assert!(is_subtype(&mut store, &hierarchy, proof.effective_fragment(), proof.promised_fragment()));
    let viewed = applied(&mut store, form, &[proof.promised_fragment()]);
    assert!(certify_exact_family_restriction(&mut store, &hierarchy, viewed, source, &mut budget, &cancel).is_err());
    assert!(certify_exact_family_restriction(&mut store, &hierarchy, source, requested, &mut budget, &cancel).is_err());
}

#[test]
fn declared_rest_family_restriction_retains_only_authenticated_domains() {
    use crate::types::family::certify_exact_family_restriction;
    use crate::types::row::{SurfaceRestEntry, declared_rest_domain};
    use crate::types::store::{CallableParameterType, TypeData};
    use telos_ast::ast::RestMode;
    use telos_type_meta::declaration::RestValueKindRef as Role;
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let any = store.any();
    let unit = store.unit();
    let make = |store: &mut TypeStore, mode, role, ty| {
        let parameters = Box::new([CallableParameterType::new(ty).with_rest_value(mode, role)]);
        let domain = declared_rest_domain(Selector::try_decode_exact("collect()").unwrap(), parameters.as_ref()).unwrap();
        let signature = store.callable(CallableType { parameters, return_type: unit });
        SurfaceRestEntry {
            domain,
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature,
                is_final: false,
                routable: true,
            }]),
        }
    };
    let wide = make(&mut store, RestMode::Complete, Role::Element, any);
    let narrow = make(&mut store, RestMode::Positional, Role::Element, unit);
    let source = store.surface(SurfaceRowData::new(vec![], vec![wide], SurfaceRowTail::Closed).unwrap());
    let requested = store.surface(SurfaceRowData::new(vec![], vec![narrow.clone()], SurfaceRowTail::Open).unwrap());
    let family_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Family);
    store.set_parameter_variance(family_decl.clone(), 0, Variance::Covariant);
    let kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
    let form = store.nominal_form(family_decl, kind);
    let family = applied(&mut store, form, &[source]);
    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancel = crate::types::outcome::CancellationToken::new();
    let proof = certify_exact_family_restriction(&mut store, &hierarchy, family, requested, &mut budget, &cancel).unwrap();
    assert_eq!(proof.retained_routes().len(), 1);
    assert!(proof.retained_routes()[0].domain().positional_rest());
    assert!(!proof.retained_routes()[0].domain().labeled_rest());
    assert!(proof.scope().contains(&Selector::try_decode_exact("collect(_,_)").unwrap()));
    assert!(!proof.scope().contains(&Selector::try_decode_exact("collect(name)").unwrap()));
    let restricted = applied(&mut store, form, &[proof.effective_fragment()]);
    assert!(certify_exact_family_restriction(&mut store, &hierarchy, restricted, source, &mut budget, &cancel).is_err());

    let mut row = match store.get(requested) {
        TypeData::Surface(id) => store.surface_row(*id).clone(),
        _ => unreachable!(),
    };
    let signature = store.callable(CallableType {
        parameters: Box::new([CallableParameterType::new(unit)]),
        return_type: unit,
    });
    row.entries = Box::new([SurfaceRowEntry {
        selector: Selector::try_decode_exact("collect(_)").unwrap(),
        optional: true,
        arms: Box::new([SurfaceRouteArm {
            signature,
            is_final: false,
            routable: true,
        }]),
    }]);
    assert!(row.confined_selector_scope(&store).is_none());
    let finite_pack = store.pack(Box::new([crate::types::store::PackTypeElement::unlabeled(unit)])).unwrap();
    let lane = make(&mut store, RestMode::Complete, Role::Lane, finite_pack);
    let lane_row = SurfaceRowData::new(vec![], vec![lane], SurfaceRowTail::Closed).unwrap();
    let scope = lane_row.confined_selector_scope(&store).expect("finite whole-Pack scope");
    assert_eq!(scope.single_exact(), Some(&Selector::try_decode_exact("collect(_)").unwrap()));
    let lane_target = store.surface(lane_row);
    let proof = certify_exact_family_restriction(&mut store, &hierarchy, family, lane_target, &mut budget, &cancel).unwrap();
    assert_eq!(proof.scope(), &scope);
    assert_eq!(proof.retained_routes()[0].domain(), &scope.domains()[0]);
    let restricted_lane = applied(&mut store, form, &[proof.effective_fragment()]);
    assert!(certify_exact_family_restriction(&mut store, &hierarchy, restricted_lane, source, &mut budget, &cancel).is_err());
    let pack = store
        .open_pack(
            Box::new([
                crate::types::store::PackTypeElement::unlabeled(unit),
                crate::types::store::PackTypeElement {
                    label: Some("mode".into()),
                    ty: unit,
                },
            ]),
            crate::types::store::AnonymousTupleRemainder::Typed(any),
            crate::types::store::AnonymousTupleRemainder::None,
        )
        .unwrap();
    let lane = make(&mut store, RestMode::Complete, Role::Lane, pack);
    let row = SurfaceRowData::new(vec![], vec![lane], SurfaceRowTail::Closed).unwrap();
    let scope = row.confined_selector_scope(&store).expect("mandatory mixed prefix and open positional lane");
    assert!(scope.contains(&Selector::try_decode_exact("collect(_,_,mode)").unwrap()));
    assert!(!scope.contains(&Selector::try_decode_exact("collect(mode)").unwrap()));
    assert!(!scope.contains(&Selector::try_decode_exact("collect(_,mode,extra)").unwrap()));
}
