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
        domain: pattern.into(),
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
fn contained_rest_intersection_narrows_symbolically_while_exact_rest_needs_specialization() {
    let declaration = rest(SelectorPattern::named_method("render", vec![], vec![], true).unwrap());
    let row = SurfaceRowData::new(vec![], vec![declaration], SurfaceRowTail::Closed).unwrap();
    let narrower = SelectorPattern::named_method("render", vec![SelectorSlot::Positional], vec![], true).unwrap();
    let fragment = pick(row.clone(), &narrower).expect("contained symbolic intersection is representable");
    assert_eq!(fragment.rest_entries.len(), 1);
    assert_eq!(fragment.rest_entries[0].domain, narrower.into());

    // Exact selection through a rest declaration still needs callable-route
    // specialization; structural domain narrowing alone cannot invent it.
    let exact = Selector::try_decode_exact("render(_)").unwrap();
    assert!(pick(row, &SelectorPattern::exact(&exact)).is_none());
}

#[test]
fn crossing_rest_intersection_remains_explicitly_unresolved() {
    let declaration = rest(
        SelectorPattern::named_method(
            "render",
            vec![SelectorSlot::Positional, SelectorSlot::Label("mode".into())],
            vec![SelectorSlot::Label("end".into())],
            true,
        )
        .unwrap(),
    );
    let row = SurfaceRowData::new(vec![], vec![declaration], SurfaceRowTail::Closed).unwrap();
    let crossing = SelectorPattern::named_method(
        "render",
        vec![SelectorSlot::Positional],
        vec![SelectorSlot::Label("mode".into()), SelectorSlot::Label("end".into())],
        true,
    )
    .unwrap();
    assert!(pick(row, &crossing).is_none());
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

/// Constructs a compiler-owned projection directly so symbolic normalization
/// is tested independently of source parsing and type-member lookup.
fn projection(store: &mut TypeStore, subject: TypeId, name: &str) -> TypeId {
    use crate::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberSelector};
    store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(subject),
            selector: TypeMemberSelector::named(name),
            arguments: Box::new([]),
            source_declaration: None,
            viewer: None,
        },
        crate::types::id::KindId::TYPE,
    )
}

fn normalize(store: &mut TypeStore, ty: TypeId) -> TypeId {
    use crate::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, normalize_type};
    let evidence = crate::generic_evidence::GenericEvidenceEnvironment::empty();
    let declarations = crate::declarations::DeclarationTypeTable::new();
    let surfaces = crate::traits::TraitSurfaceTable::new();
    let hierarchy = crate::types::MapTypeHierarchy::new();
    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancellation = crate::types::outcome::CancellationToken::new();
    let mut context = ProjectionNormalizationContext::new(
        ProjectionNormalizationMode::Generic {
            evidence: &evidence,
            conformance_index: None,
            witness_plans: None,
            trait_surfaces: &surfaces,
            derived_rules: None,
            declarations: &declarations,
            hierarchy: &hierarchy,
        },
        &mut budget,
        &cancellation,
    );
    normalize_type(store, ty, &mut context)
        .type_id()
        .expect("projection normalization succeeds or remains symbolic")
}

#[test]
fn protocol_coverage_symbolic_projection_laws() {
    use crate::types::id::KindId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    let mut store = TypeStore::new();
    let owner = TypeParameterOwner::Declaration(crate::identity::DeclarationId::new(
        telos_modules::identity::ModuleId::universe_root(),
        "Coverage".into(),
    ));
    let parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "S", KindId::TYPE));
    let subject = store.parameter_form(parameter);
    for (a, b, expected) in [
        ("Open", "Open", vec!["Open"]),
        ("Closed", "Closed", vec!["Closed"]),
        ("Open", "Closed", vec!["Closed"]),
        ("Closed", "Open", vec!["Open"]),
        ("Requirements", "Requirements", vec!["Requirements"]),
        ("Open", "Requirements", vec!["Requirements", "Open"]),
        ("Closed", "Requirements", vec!["Requirements", "Closed"]),
    ] {
        let inner = projection(&mut store, subject, a);
        let nested = projection(&mut store, inner, b);
        let expected = expected.iter().fold(subject, |ty, op| projection(&mut store, ty, op));
        assert_eq!(normalize(&mut store, nested), normalize(&mut store, expected), "{a}::{b}");
    }
}

#[test]
fn protocol_coverage_filters_optional_exact_and_rest_and_preserves_tail() {
    use crate::types::id::KindId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    let mut store = TypeStore::new();
    let owner = TypeParameterOwner::Declaration(crate::identity::DeclarationId::new(
        telos_modules::identity::ModuleId::universe_root(),
        "Coverage".into(),
    ));
    let parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "R", KindId::SELECTOR_ROW));
    let required = entry("read()", 1);
    let mut optional = entry("flush()", 1);
    optional.optional = true;
    let required_rest = rest(SelectorPattern::named_method("readMany", vec![], vec![], true).unwrap());
    let mut optional_rest = rest(SelectorPattern::named_method("flushMany", vec![], vec![], true).unwrap());
    optional_rest.optional = true;
    let tail = SurfaceRowTail::Parameter(parameter);
    let row = SurfaceRowData::new(vec![required.clone(), optional], vec![required_rest.clone(), optional_rest], tail).unwrap();
    let subject = store.surface(row);
    let requirements = projection(&mut store, subject, "Requirements");
    let requirements = normalize(&mut store, requirements);
    let TypeData::Surface(row) = store.get(requirements) else {
        panic!("expected concrete row")
    };
    let row = store.surface_row(*row);
    assert_eq!(row.entries.as_ref(), &[required]);
    assert_eq!(row.rest_entries.as_ref(), &[required_rest]);
    assert_eq!(row.tail, tail);
    for (op, tail) in [("Open", SurfaceRowTail::Open), ("Closed", SurfaceRowTail::Closed)] {
        let projected = projection(&mut store, requirements, op);
        let projected = normalize(&mut store, projected);
        let TypeData::Surface(row) = store.get(projected) else {
            panic!("expected concrete row")
        };
        assert_eq!(store.surface_row(*row).tail, tail);
    }
}

#[test]
fn protocol_coverage_confined_result_rejects_optional_rest_overlap() {
    let exact = entry("render(_)", 1);
    let mut optional_rest = rest(SelectorPattern::named_method("render", vec![], vec![], true).unwrap());
    optional_rest.optional = true;
    let row = SurfaceRowData::new(vec![exact.clone()], vec![optional_rest], SurfaceRowTail::Open).unwrap();
    assert!(row.confined_requirements().is_none());
    assert_eq!(row.requirements().entries.as_ref(), std::slice::from_ref(&exact));

    let mut optional = exact;
    optional.optional = true;
    let required_rest = rest(SelectorPattern::named_method("render", vec![], vec![], true).unwrap());
    let row = SurfaceRowData::new(vec![optional], vec![required_rest], SurfaceRowTail::Open).unwrap();
    assert!(row.confined_requirements().is_none());

    let mut disjoint = rest(SelectorPattern::named_method("flush", vec![], vec![], true).unwrap());
    disjoint.optional = true;
    let row = SurfaceRowData::new(vec![entry("render(_)", 1)], vec![disjoint], SurfaceRowTail::Open).unwrap();
    let confined = row.confined_requirements().expect("disjoint optional domain can be omitted");
    assert_eq!(confined.tail, SurfaceRowTail::Closed);
    assert_eq!(confined.entries.len(), 1);
    assert!(confined.rest_entries.is_empty());
}

#[test]
fn protocol_coverage_symbolic_projections_survive_artifact_round_trip() {
    use crate::types::id::KindId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::store::artifact::TypeExportContext;
    use telos_compiler_artifact::{ValidationLimits, semantic::type_store::TypeGraphV1};

    let mut store = TypeStore::new();
    let owner = TypeParameterOwner::Declaration(crate::identity::DeclarationId::new(
        telos_modules::identity::ModuleId::universe_root(),
        "Coverage".into(),
    ));
    let parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "S", KindId::TYPE));
    let subject = store.parameter_form(parameter);
    let required = projection(&mut store, subject, "Requirements");
    let open = projection(&mut store, required, "Open");
    let closed = projection(&mut store, required, "Closed");
    let projects = telos_modules::ProjectUniverse::new();
    let limits = ValidationLimits::default();
    let export = TypeExportContext::new_full(&store, crate::metadata::stable_identity::StableIdentityContext::new(&projects)).unwrap();
    let ids = [subject, required, open, closed].map(|ty| export.ty(ty).unwrap());
    let bytes = export.project_graph(&store, &limits).unwrap().encode().unwrap();
    let decoded = TypeGraphV1::decode(&bytes, &limits).unwrap();
    let (mut restored, relocation) = TypeStore::import_type_graph(&decoded, &limits).unwrap();
    let [subject, required, open, closed] = ids.map(|id| relocation.ty(id).unwrap());
    assert_eq!(projection(&mut restored, subject, "Requirements"), required);
    assert_eq!(projection(&mut restored, required, "Open"), open);
    assert_eq!(projection(&mut restored, required, "Closed"), closed);
    let reversed = projection(&mut restored, subject, "Open");
    let reversed = projection(&mut restored, reversed, "Requirements");
    assert_eq!(normalize(&mut restored, reversed), open);
}

#[test]
fn declared_rest_pick_preserves_original_authority_and_rejects_partial_specialization() {
    use telos_common::selector::{SelectorDomain, SurfaceRestDomain};
    let fixed = Selector::try_decode_exact("route(_,mode)").unwrap();
    let declared = SurfaceRestDomain::declared(SelectorDomain::with_rest(fixed, true, true)).unwrap();
    let entry = SurfaceRestEntry {
        domain: declared,
        optional: false,
        arms: Box::new([arm(3)]),
    };
    let row = SurfaceRowData::new(vec![], vec![entry.clone()], SurfaceRowTail::Closed).unwrap();
    let broad = SelectorPattern::try_decode_pattern("route(...)").unwrap();
    assert_eq!(pick(row.clone(), &broad).unwrap().rest_entries.as_ref(), &[entry]);
    let exact = Selector::try_decode_exact("route(_,_,mode,extra)").unwrap();
    assert!(pick(row.clone(), &SelectorPattern::exact(&exact)).is_none());
    let partial = SelectorPattern::try_decode_pattern("route(_,_,...)").unwrap();
    assert!(pick(row.clone(), &partial).is_none());
    let outside = SelectorPattern::try_decode_pattern("route(_,other,...)").unwrap();
    assert!(pick(row, &outside).unwrap().rest_entries.is_empty());
}

#[test]
fn declared_rest_exact_pick_confines_a_concrete_pack_contract() {
    use super::declared_rest_domain;
    use crate::types::store::{AnonymousTupleRemainder as Remainder, CallableParameterType, CallableType, PackTypeElement};
    use telos_ast::ast::RestMode;
    use telos_type_meta::declaration::RestValueKindRef as Role;
    let mut store = TypeStore::new();
    let unit = store.unit();
    let any = store.any();
    let pack = store
        .open_pack(Box::new([PackTypeElement::unlabeled(unit)]), Remainder::Typed(any), Remainder::Unconstrained)
        .unwrap();
    let positional = store.project_proper_rest_pack(pack, RestMode::Positional).unwrap().unwrap();
    let TypeData::Pack(positional) = store.get(positional) else {
        panic!("proper Pack expected")
    };
    assert_eq!(positional.elements.as_ref(), &[PackTypeElement::unlabeled(unit)]);
    assert_eq!(positional.positional_remainder, Remainder::Typed(any));
    assert_eq!(positional.labeled_remainder, Remainder::None);
    let parameters = Box::new([CallableParameterType::new(pack).with_rest_value(RestMode::Complete, Role::Lane)]);
    let domain = declared_rest_domain(Selector::try_decode_exact("take()").unwrap(), parameters.as_ref()).unwrap();
    let signature = store.callable(CallableType { parameters, return_type: unit });
    let rest = SurfaceRestEntry {
        domain,
        optional: false,
        arms: Box::new([SurfaceRouteArm {
            signature,
            is_final: false,
            routable: true,
        }]),
    };
    let row = SurfaceRowData::new(vec![], vec![rest.clone()], SurfaceRowTail::Closed).unwrap();
    let surface = store.surface(row);
    let selector = Selector::try_decode_exact("take(_,_,extra)").unwrap();
    let pattern = SelectorPattern::exact(&selector);
    let selected = pick_known_surface(&mut store, surface, &pattern).expect("specialized rest fragment");
    let TypeData::Surface(id) = store.get(selected) else {
        panic!("surface expected")
    };
    let fragment = store.surface_row(*id);
    assert_eq!(fragment.tail, SurfaceRowTail::Closed);
    assert!(fragment.rest_entries.is_empty());
    assert_eq!(fragment.entries.len(), 1);
    assert_eq!(fragment.entries[0].selector, selector);
    let TypeData::Callable(exact) = store.get(fragment.entries[0].arms[0].signature) else {
        panic!("callable expected")
    };
    assert_eq!(
        exact.parameters.as_ref(),
        &[
            CallableParameterType::new(unit),
            CallableParameterType::new(any),
            CallableParameterType::new(any).with_label("extra"),
        ]
    );
    assert!(pick_known_surface(&mut store, surface, &SelectorPattern::exact(&Selector::try_decode_exact("take()").unwrap())).is_none());
    let open = store.surface(SurfaceRowData::new(vec![], vec![rest.clone()], SurfaceRowTail::Open).unwrap());
    assert!(pick_known_surface(&mut store, open, &pattern).is_none());
    let optional = SurfaceRowEntry {
        selector,
        optional: true,
        arms: Box::new([SurfaceRouteArm {
            signature,
            is_final: false,
            routable: true,
        }]),
    };
    let shadowed = store.surface(SurfaceRowData::new(vec![optional], vec![rest], SurfaceRowTail::Closed).unwrap());
    assert!(pick_known_surface(&mut store, shadowed, &pattern).is_none());
}

#[test]
fn incomplete_exact_presence_never_grants_pick_authority() {
    let selector = Selector::try_decode_exact("probe(_)").unwrap();
    let unavailable = SurfaceRowEntry {
        selector: selector.clone(),
        optional: false,
        arms: Box::new([]),
    };
    let row = SurfaceRowData::closed(vec![unavailable]).unwrap();
    assert!(matches!(row.effective_route(&selector), super::EffectiveSurfaceRoute::Exact(entry) if entry.arms.is_empty()));
    assert!(row.confined_requirements().is_none());
    let mut store = TypeStore::new();
    let surface = store.surface(row.clone());
    assert!(crate::core_surface::identity::ground_attenuation_surface(&store, surface).is_none());
    assert!(pick(row.clone(), &SelectorPattern::exact(&selector)).is_none());
    assert!(pick(row, &SelectorPattern::try_decode_pattern("probe(...)").unwrap()).is_none());
}

#[test]
fn partial_declared_rest_pick_residualizes_element_and_concrete_pack_contracts() {
    use super::declared_rest_domain;
    use crate::types::store::{AnonymousTupleRemainder as Rem, CallableParameterType as P, CallableType, PackTypeElement as E};
    use telos_ast::ast::RestMode;
    use telos_common::selector::SurfaceRestDomain;
    use telos_type_meta::declaration::RestValueKindRef as R;
    let mut store = TypeStore::new();
    let unit = store.unit();
    let any = store.any();
    let pattern = SelectorPattern::try_decode_pattern("take(_,_,...)").unwrap();
    let make = |store: &mut TypeStore, parameters: Vec<P>| {
        let domain = declared_rest_domain(Selector::try_decode_exact("take()").unwrap(), &parameters).unwrap();
        let signature = store.callable(CallableType {
            parameters: parameters.into_boxed_slice(),
            return_type: unit,
        });
        store.surface(
            SurfaceRowData::new(
                vec![],
                vec![SurfaceRestEntry {
                    domain,
                    optional: false,
                    arms: Box::new([SurfaceRouteArm {
                        signature,
                        is_final: false,
                        routable: true,
                    }]),
                }],
                SurfaceRowTail::Closed,
            )
            .unwrap(),
        )
    };
    let element = make(&mut store, vec![P::new(unit).with_rest_value(RestMode::Complete, R::Element)]);
    let confined = pick_known_surface(&mut store, element, &pattern).expect("prefix intersection");
    let TypeData::Surface(id) = store.get(confined) else { panic!() };
    let entry = &store.surface_row(*id).rest_entries[0];
    let SurfaceRestDomain::Declared(domain) = &entry.domain else { panic!() };
    assert_eq!(domain.fixed().encode(), "take(_,_)");
    assert!(domain.positional_rest() && domain.labeled_rest());
    let TypeData::Callable(sig) = store.get(entry.arms[0].signature) else {
        panic!()
    };
    assert_eq!(
        sig.parameters.as_ref(),
        &[P::new(unit), P::new(unit), P::new(unit).with_rest_value(RestMode::Complete, R::Element)]
    );
    let exact = SelectorPattern::exact(&Selector::try_decode_exact("take(_,_,extra)").unwrap());
    assert_eq!(
        pick_known_surface(&mut store, element, &exact),
        pick_known_surface(&mut store, confined, &exact)
    );
    let excluded = pick_known_surface(&mut store, confined, &SelectorPattern::exact(&Selector::try_decode_exact("take(_)").unwrap())).unwrap();
    let TypeData::Surface(id) = store.get(excluded) else { panic!() };
    assert!(store.surface_row(*id).entries.is_empty() && store.surface_row(*id).rest_entries.is_empty());

    let pack = store.open_pack(Box::new([E::unlabeled(unit)]), Rem::Typed(any), Rem::Unconstrained).unwrap();
    let lane = make(&mut store, vec![P::new(pack).with_rest_value(RestMode::Complete, R::Lane)]);
    let confined = pick_known_surface(&mut store, lane, &pattern).expect("residual concrete Pack");
    let TypeData::Surface(id) = store.get(confined) else { panic!() };
    let entry = &store.surface_row(*id).rest_entries[0];
    let TypeData::Callable(sig) = store.get(entry.arms[0].signature) else {
        panic!()
    };
    assert_eq!(sig.parameters[0], P::new(unit));
    assert_eq!(sig.parameters[1], P::new(any));
    assert_eq!(sig.parameters[2].rest_value, Some(R::Lane));
    let TypeData::Pack(residual) = store.get(sig.parameters[2].ty) else {
        panic!()
    };
    assert!(residual.elements.is_empty());
    assert_eq!(residual.positional_remainder, Rem::Typed(any));
    assert_eq!(residual.labeled_remainder, Rem::Unconstrained);
    assert_eq!(pick_known_surface(&mut store, lane, &exact), pick_known_surface(&mut store, confined, &exact));
    let labeled = SelectorPattern::try_decode_pattern("take(_,extra,...)").unwrap();
    let narrowed = pick_known_surface(&mut store, lane, &labeled).expect("label prefix closes positional lane");
    let TypeData::Surface(id) = store.get(narrowed) else { panic!() };
    let entry = &store.surface_row(*id).rest_entries[0];
    let SurfaceRestDomain::Declared(domain) = &entry.domain else { panic!() };
    assert!(!domain.positional_rest() && domain.labeled_rest());
    let TypeData::Callable(sig) = store.get(entry.arms[0].signature) else {
        panic!()
    };
    assert_eq!(sig.parameters[0], P::new(unit));
    assert_eq!(sig.parameters[1], P::new(any).with_label("extra"));
    assert_eq!(sig.parameters[2].rest, RestMode::Labeled);
    let TypeData::Pack(residual) = store.get(sig.parameters[2].ty) else {
        panic!()
    };
    assert_eq!(residual.positional_remainder, Rem::None);
    assert_eq!(residual.labeled_remainder, Rem::Unconstrained);
}
