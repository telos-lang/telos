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
