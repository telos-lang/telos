use super::{SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail};
use crate::types::id::TypeId;
use crate::types::projection::pick_known_surface;
use crate::types::store::{TypeData, TypeStore};
use telos_common::selector::{Selector, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};

fn arm(signature: u32) -> SurfaceRouteArm {
    SurfaceRouteArm {
        signature: TypeId(signature),
        is_final: false,
        routable: true,
    }
}

fn entry(selector: &str, signature: u32) -> SurfaceRowEntry {
    SurfaceRowEntry {
        selector: Selector::try_decode_exact(selector).unwrap(),
        optional: false,
        arms: vec![arm(signature)].into_boxed_slice(),
    }
}

fn rest(pattern: SelectorPattern) -> SurfaceRestEntry {
    SurfaceRestEntry {
        pattern,
        optional: false,
        arms: vec![arm(3)].into_boxed_slice(),
    }
}

fn pick(row: SurfaceRowData, pattern: &SelectorPattern) -> Option<SurfaceRowData> {
    let mut store = TypeStore::new();
    let surface = store.surface(row);
    let selected = pick_known_surface(&mut store, surface, pattern)?;
    let TypeData::Surface(row) = store.get(selected) else {
        panic!("fragment must be a surface")
    };
    Some(store.surface_row(*row).clone())
}

#[test]
fn exact_required_pick_preserves_full_selector_and_closes_open_tail() {
    let selected = entry("render(_)", 1);
    let source = SurfaceRowData::new(vec![selected.clone(), entry("other(_)", 2)], vec![], SurfaceRowTail::Open).unwrap();
    let fragment = pick(source, &SelectorPattern::exact(&selected.selector)).unwrap();
    assert_eq!(fragment.entries.as_ref(), &[selected]);
    assert!(fragment.rest_entries.is_empty());
    assert_eq!(fragment.tail, SurfaceRowTail::Closed);
}

#[test]
fn broad_pick_keeps_only_matching_entries_and_contained_symbolic_rest() {
    let retained = rest(SelectorPattern::named_method("render", vec![SelectorSlot::Positional], vec![], true).unwrap());
    let ignored = rest(SelectorPattern::named_method("other", vec![], vec![], true).unwrap());
    let selected = entry("render(_)", 1);
    let row = SurfaceRowData::new(
        vec![selected.clone(), entry("other(_)", 2)],
        vec![retained.clone(), ignored],
        SurfaceRowTail::Closed,
    )
    .unwrap();
    let pattern = SelectorPattern::named("render", SelectorKindPattern::AnyNamed, vec![], vec![], true).unwrap();
    let fragment = pick(row, &pattern).unwrap();
    assert_eq!(fragment.entries.as_ref(), &[selected]);
    assert_eq!(fragment.rest_entries.as_ref(), &[retained]);
    assert_eq!(fragment.tail, SurfaceRowTail::Closed);
}

#[test]
fn partial_rest_intersection_and_exact_rest_route_remain_unresolved() {
    let declaration = rest(SelectorPattern::named_method("render", vec![], vec![], true).unwrap());
    let row = SurfaceRowData::new(vec![], vec![declaration], SurfaceRowTail::Closed).unwrap();
    let narrower = SelectorPattern::named_method("render", vec![SelectorSlot::Positional], vec![], true).unwrap();
    assert!(pick(row.clone(), &narrower).is_none());
    let exact = Selector::try_decode_exact("render(_)").unwrap();
    assert!(pick(row, &SelectorPattern::exact(&exact)).is_none());
}

#[test]
fn disjoint_rest_domains_do_not_hide_an_empty_fragment() {
    let declaration = rest(SelectorPattern::named_method("render", vec![SelectorSlot::Label("left".into())], vec![], true).unwrap());
    let row = SurfaceRowData::new(vec![], vec![declaration], SurfaceRowTail::Closed).unwrap();
    let pattern = SelectorPattern::named_method("render", vec![SelectorSlot::Label("right".into())], vec![], true).unwrap();
    let fragment = pick(row, &pattern).unwrap();
    assert!(fragment.entries.is_empty());
    assert!(fragment.rest_entries.is_empty());
}

#[test]
fn unknown_tail_and_optional_exact_entry_do_not_prove_a_route() {
    let pattern = SelectorPattern::named("render", SelectorKindPattern::Exact(SelectorKind::Method), vec![], vec![], true).unwrap();
    assert!(pick(SurfaceRowData::open(vec![]).unwrap(), &pattern).is_none());
    let mut optional = entry("render(_)", 1);
    optional.optional = true;
    let exact = SelectorPattern::exact(&optional.selector);
    assert!(pick(SurfaceRowData::closed(vec![optional]).unwrap(), &exact).is_none());
}
