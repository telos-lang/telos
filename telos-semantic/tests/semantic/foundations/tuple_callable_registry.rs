use num_bigint::BigInt;
use telos_common::modifier::ImplementationKind;
use telos_common::selector::{Selector, SelectorSlot};
use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec, UniverseKey};
use telos_semantic::core_surface::tuple_calls::{CanonicalTupleCallOperation, tuple_callable_contract};
use telos_semantic::core_surface::universe_declaration;
use telos_semantic::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact};
use telos_semantic::identity::{CallableId, CallableLocalId, CallableParameterId, DispatchSide};
use telos_semantic::signature::{CallableParameterSemantic, CallableSemanticSignature, ReturnContractValidation, StaticCallContract};
use telos_semantic::types::evidence::EvidenceStatus;
use telos_semantic::types::id::KindId;
use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
use telos_semantic::types::parameter::{GenericParameterMode, SelfRole, SelfTypeTerm, TypeParameterData, TypeParameterOwner, TypeTerm};
use telos_semantic::types::store::{StaticArgument, TupleTypeElement, TypeData, TypeStore};
use telos_semantic::types::tuple_calculus::{CalculusControl, Observation, Presence};
use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberDeclarationId, TypeMemberSelector};

#[test]
fn exact_tuple_at_contract_and_lookup_are_not_selector_only() {
    let mut store = TypeStore::new();
    let tuple_owner = universe_declaration(UniverseKey::Tuple);
    let int_owner = universe_declaration(UniverseKey::Int);
    let option_owner = universe_declaration(UniverseKey::Option);
    let int = store.nominal_type(int_owner);
    let unit = store.unit();
    let receiver = store.tuple(Box::new([TupleTypeElement::unlabeled(unit)]));
    let subject = store.intern_with_kind(
        TypeData::SelfType(SelfTypeTerm {
            owner: tuple_owner.clone(),
            side: DispatchSide::Instance,
            role: SelfRole::InstanceType,
        }),
        KindId::TYPE,
    );
    let element = TypeMemberSelector::named("Element");
    let payload = store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(subject),
            selector: element.clone(),
            arguments: Box::new([]),
            source_declaration: Some(TypeMemberDeclarationId::new(tuple_owner.clone(), element)),
            viewer: None,
        },
        KindId::TYPE,
    );
    let option_kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
    let option_origin = store.nominal_form(option_owner, option_kind);
    let result = store.apply_type_form(option_origin, &[payload]).unwrap();
    let selector = Selector::method("at", vec![SelectorSlot::Positional]).unwrap();
    let callable = CallableId::new(tuple_owner.clone(), selector.clone(), DispatchSide::Instance);
    let fact = |ty| DeclaredTypeFact::known(TypeTerm::Canonical(ty), DeclaredTypeBasis::SourceAnnotation);
    let signature = CallableSemanticSignature {
        callable: callable.clone(),
        owner: tuple_owner.clone(),
        side: DispatchSide::Instance,
        selector,
        generics: None,
        parameters: Box::new([CallableParameterSemantic::new(
            CallableParameterId::new(callable.clone(), 0),
            "index",
            fact(int),
        )]),
        declared_return: fact(result),
        return_validation: ReturnContractValidation::Satisfied(EvidenceStatus::Established),
        inferred_return: None,
        source: None,
        implementation: ImplementationKind::Telos,
        native_id: None,
        effects: EffectSpec::Unknown,
        raises: RaisesSpec::Unknown,
        flow: ReturnFlowSpec::Value,
        lifecycle: NativeLifecycleSpec::UNKNOWN,
        static_call_contract: StaticCallContract::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
    };
    let contract = tuple_callable_contract(&store, &callable, &signature).expect("canonical at contract");
    assert_eq!(contract.operation(), CanonicalTupleCallOperation::SafeIntegerLookup);
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut control = CalculusControl {
        budget: &mut budget,
        cancel: &cancellation,
        authority: None,
    };
    let Observation::Resolved(facts) = contract.observe_integer(&mut store, receiver, &BigInt::from(-1), &mut control).unwrap() else {
        panic!("concrete Tuple lookup must resolve");
    };
    assert_eq!((facts.payload, facts.presence), (unit, Presence::Guaranteed));
    let Observation::Resolved(checked) = contract.form_integer_result(&mut store, receiver, &BigInt::from(9), &mut control).unwrap() else {
        panic!("impossible safe lookup has a checked result");
    };
    assert_eq!(checked.presence(), Presence::Impossible);
    assert_eq!(checked.payload(), store.never());
    assert_eq!(checked.contract(), &contract);
    assert_eq!(checked.receiver(), receiver);
    assert_eq!(checked.key(), &BigInt::from(9));
    assert_eq!(checked.slot(), None);
    assert!(matches!(store.get(checked.result()), TypeData::Applied { origin, arguments }
        if *origin == option_origin && &**arguments == [StaticArgument::Term(store.never())]));

    // Mixed receiver alternatives must form one Option of the joined payload.
    // A miss in one inhabited alternative cannot erase a hit in another.
    let alternative = store.tuple(Box::new([TupleTypeElement::unlabeled(int)]));
    let mixed = store.union(&[receiver, alternative]);
    let expected_payload = store.union(&[unit, int]);
    let Observation::Resolved(joined) = contract.form_integer_result(&mut store, mixed, &BigInt::from(0), &mut control).unwrap() else {
        panic!("mixed Tuple lookup must resolve");
    };
    assert_eq!(joined.payload(), expected_payload);
    assert_eq!(joined.presence(), Presence::Guaranteed);
    assert!(matches!(store.get(joined.result()), TypeData::Applied { origin, arguments }
        if *origin == option_origin && &**arguments == [StaticArgument::Term(expected_payload)]));
    let conditional = store.union(&[unit, alternative]);
    let Observation::Resolved(partial) = contract.form_integer_result(&mut store, conditional, &BigInt::from(0), &mut control).unwrap() else {
        panic!("Unit/Tuple lookup must resolve");
    };
    assert_eq!(partial.payload(), int);
    assert_eq!(partial.presence(), Presence::Conditional);

    let other = CallableId::new(universe_declaration(UniverseKey::List), callable.selector.clone(), DispatchSide::Instance);
    assert!(tuple_callable_contract(&store, &other, &signature).is_none());
    assert!(tuple_callable_contract(&store, &callable.with_local(CallableLocalId(1)), &signature).is_none());
    let mut invalid = signature.clone();
    invalid.return_validation = ReturnContractValidation::Unchecked;
    assert!(
        tuple_callable_contract(&store, &callable, &invalid).is_some(),
        "declaration recognition must not fabricate body validation"
    );
    assert!(contract.matches_current_declaration(&store, &invalid));
    let mut other_arm = signature.clone();
    other_arm.callable = callable.with_local(CallableLocalId(1));
    other_arm.parameters[0].id.callable = other_arm.callable.clone();
    assert!(tuple_callable_contract(&store, &other_arm.callable, &other_arm).is_none());
    let mut changed = signature.clone();
    changed.is_final = !changed.is_final;
    assert!(tuple_callable_contract(&store, &callable, &changed).is_some());
    assert!(!contract.matches_current_declaration(&store, &changed));
    let mut inferred = signature.clone();
    inferred.declared_return.basis = DeclaredTypeBasis::BodyInference;
    assert!(tuple_callable_contract(&store, &callable, &inferred).is_none());
    let mut invalid = signature.clone();
    invalid.declared_return = fact(unit);
    assert!(tuple_callable_contract(&store, &callable, &invalid).is_none());
    let concrete_payload = store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(receiver),
            selector: TypeMemberSelector::named("Element"),
            arguments: Box::new([]),
            source_declaration: Some(TypeMemberDeclarationId::new(tuple_owner, TypeMemberSelector::named("Element"))),
            viewer: None,
        },
        KindId::TYPE,
    );
    let concrete_result = store.intern_with_kind(
        TypeData::Applied {
            origin: option_origin,
            arguments: Box::new([StaticArgument::Term(concrete_payload)]),
        },
        KindId::TYPE,
    );
    let mut invalid = signature.clone();
    invalid.declared_return = fact(concrete_result);
    assert!(tuple_callable_contract(&store, &callable, &invalid).is_none());
    let mut unrelated_store = TypeStore::new();
    assert!(
        contract
            .observe_integer(&mut unrelated_store, receiver, &BigInt::from(0), &mut control)
            .is_err()
    );
}

#[test]
fn exact_tuple_get_contract_and_symbol_lookup_are_not_selector_only() {
    let mut store = TypeStore::new();
    let tuple_owner = universe_declaration(UniverseKey::Tuple);
    let symbol_owner = universe_declaration(UniverseKey::Symbol);
    let option_owner = universe_declaration(UniverseKey::Option);
    let symbol = store.nominal_type(symbol_owner);
    let unit = store.unit();
    let receiver = store.tuple(Box::new([TupleTypeElement::labeled("ready".into(), unit)]));
    let complete_parameter = store.intern_type_parameter(
        TypeParameterData::new(TypeParameterOwner::Declaration(tuple_owner.clone()), 0, "Es", KindId::COMPLETE_TYPE_PACK)
            .with_mode(GenericParameterMode::CompletePack),
    );
    let complete = store.intern_with_kind(TypeData::Parameter(complete_parameter), KindId::COMPLETE_TYPE_PACK);
    let labeled = store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(complete),
            selector: TypeMemberSelector::named("Labeled"),
            arguments: Box::new([]),
            source_declaration: None,
            viewer: None,
        },
        KindId::LABELED_TYPE_PACK,
    );
    let empty_positionals = store.type_pack(Box::new([])).unwrap();
    let labeled_tuple = store.tuple_from_packs(empty_positionals, labeled).unwrap();
    let element_selector = TypeMemberSelector::named("Element");
    let payload = store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(labeled_tuple),
            selector: element_selector.clone(),
            arguments: Box::new([]),
            source_declaration: Some(TypeMemberDeclarationId::new(tuple_owner.clone(), element_selector)),
            viewer: None,
        },
        KindId::TYPE,
    );
    let option_kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
    let option_origin = store.nominal_form(option_owner, option_kind);
    let result = store.apply_type_form(option_origin, &[payload]).unwrap();
    let selector = Selector::method("get", vec![SelectorSlot::Positional]).unwrap();
    let callable = CallableId::new(tuple_owner.clone(), selector.clone(), DispatchSide::Instance);
    let fact = |ty| DeclaredTypeFact::known(TypeTerm::Canonical(ty), DeclaredTypeBasis::SourceAnnotation);
    let signature = CallableSemanticSignature {
        callable: callable.clone(),
        owner: tuple_owner,
        side: DispatchSide::Instance,
        selector,
        generics: None,
        parameters: Box::new([CallableParameterSemantic::new(
            CallableParameterId::new(callable.clone(), 0),
            "label",
            fact(symbol),
        )]),
        declared_return: fact(result),
        return_validation: ReturnContractValidation::Satisfied(EvidenceStatus::Established),
        inferred_return: None,
        source: None,
        implementation: ImplementationKind::Telos,
        native_id: None,
        effects: EffectSpec::Unknown,
        raises: RaisesSpec::Unknown,
        flow: ReturnFlowSpec::Value,
        lifecycle: NativeLifecycleSpec::UNKNOWN,
        static_call_contract: StaticCallContract::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
    };
    let contract = tuple_callable_contract(&store, &callable, &signature).expect("canonical get contract");
    assert_eq!(contract.operation(), CanonicalTupleCallOperation::SafeSymbolLookup);

    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut control = CalculusControl {
        budget: &mut budget,
        cancel: &cancellation,
        authority: None,
    };
    let Observation::Resolved(found) = contract.form_symbol_result(&mut store, receiver, "ready", &mut control).unwrap() else {
        panic!("fixed labeled lookup must resolve");
    };
    assert_eq!(found.payload(), unit);
    assert_eq!(found.presence(), Presence::Guaranteed);
    assert!(
        matches!(found.key(), telos_semantic::core_surface::tuple_calls::TupleLookupKeyValue::Symbol(value)
        if value.as_ref() == "ready")
    );

    let Observation::Resolved(missing) = contract.form_symbol_result(&mut store, receiver, "missing", &mut control).unwrap() else {
        panic!("closed missing label still has an exact safe result");
    };
    assert_eq!(missing.payload(), store.never());
    assert_eq!(missing.presence(), Presence::Impossible);

    let mut wrong = signature.clone();
    wrong.parameters[0].declared_type = fact(store.nominal_type(universe_declaration(UniverseKey::Int)));
    wrong.parameters[0].contract = telos_semantic::signature::ParameterContract::Fixed(wrong.parameters[0].declared_type.clone());
    assert!(tuple_callable_contract(&store, &callable, &wrong).is_none());
}

#[test]
fn canonical_tuple_get_source_contract_is_recognized() {
    let fixture = crate::semantic::support::WorkspaceFixture::new()
        .module("main", "let value = (ready: true,)\n")
        .analyze();
    let callable = CallableId::new(
        universe_declaration(UniverseKey::Tuple),
        Selector::method("get", vec![SelectorSlot::Positional]).unwrap(),
        DispatchSide::Instance,
    );
    let snapshot = &fixture.analysis.snapshot;
    let signature = snapshot.callable_signatures.get(&callable).expect("canonical Tuple get signature");
    let native = telos_native_surface::find_native_surface(UniverseKey::Tuple, telos_native_meta::NativeDispatch::Instance, "get(_)")
        .expect("canonical Tuple get native row");
    assert_eq!(signature.native_id, Some(native.id()));
    assert_eq!(signature.implementation, ImplementationKind::Native);
    assert!(signature.source.is_some());
    assert_eq!(signature.return_validation, ReturnContractValidation::NotApplicable);
    let contract =
        tuple_callable_contract(&snapshot.store, &callable, signature).unwrap_or_else(|| panic!("unrecognized canonical Tuple get signature: {signature:?}"));
    assert_eq!(contract.operation(), CanonicalTupleCallOperation::SafeSymbolLookup);
}

#[test]
fn canonical_tuple_at_source_contract_is_recognized() {
    let fixture = crate::semantic::support::WorkspaceFixture::new().module("main", "let value = (1,)\n").analyze();
    let callable = CallableId::new(
        universe_declaration(UniverseKey::Tuple),
        Selector::method("at", vec![SelectorSlot::Positional]).unwrap(),
        DispatchSide::Instance,
    );
    let snapshot = &fixture.analysis.snapshot;
    let member = TypeMemberDeclarationId::new(universe_declaration(UniverseKey::Tuple), TypeMemberSelector::named("Element"));
    assert!(
        snapshot.type_member_declarations.get(&member).is_some(),
        "Tuple::Element declaration must be ready"
    );
    let signature = snapshot.callable_signatures.get(&callable).expect("canonical Tuple at signature");
    let native = telos_native_surface::find_native_surface(UniverseKey::Tuple, telos_native_meta::NativeDispatch::Instance, "at(_)")
        .expect("canonical Tuple at native row");
    assert_eq!(signature.native_id, Some(native.id()));
    assert_eq!(signature.implementation, ImplementationKind::Native);
    assert!(signature.source.is_some());
    assert_eq!(
        signature.return_validation,
        ReturnContractValidation::NotApplicable,
        "native declaration is not a source body proof"
    );
    assert!(
        tuple_callable_contract(&snapshot.store, &callable, signature).is_some(),
        "unrecognized canonical signature: {signature:?}"
    );
    let surface = snapshot
        .dispatch
        .surface(&universe_declaration(UniverseKey::Tuple))
        .expect("Tuple dispatch surface");
    for selector in [
        Selector::method("at", vec![SelectorSlot::Positional]).unwrap(),
        Selector::method("rawAt", vec![SelectorSlot::Positional]).unwrap(),
        Selector::getter("positionals").unwrap(),
        Selector::getter("labeled").unwrap(),
    ] {
        let id = CallableId::new(universe_declaration(UniverseKey::Tuple), selector.clone(), DispatchSide::Instance);
        let declared = snapshot
            .callable_signatures
            .get(&id)
            .unwrap_or_else(|| panic!("missing source signature for {selector}"));
        let ty = declared
            .declared_return
            .canonical_type()
            .unwrap_or_else(|| panic!("unresolved return for {selector}: {:?}", declared.declared_return));
        let dispatch = surface
            .get_callable(DispatchSide::Instance, &selector)
            .unwrap_or_else(|| panic!("missing dispatch entry for {selector}"));
        assert_eq!(dispatch.return_type.ty(), Some(ty), "signature and dispatch differ for {selector}");
    }
}

#[test]
fn stable_tuple_g4_prefix_rejects_absent_and_changed_native_declaration() {
    use std::sync::Arc;
    use telos_semantic::core_surface::tuple_calls::{has_tuple_at_observations, validate_tuple_at_observation_prefix};
    use telos_semantic::signature::CallableSignatureTable;
    let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("tuple_at_prefix_test").unwrap(),
    ]));
    let source: Arc<str> = Arc::from(
        r#"
const key: Int = 0
class Probe {
    Self.read(_ t: (Int, *: String, ready: Bool), _ index: Int) -> Unit {
        let first = t.at(0)
        let last = t.at(-1)
        let fromConstant = t.at(key)
        let runtime = t.at(index)
    }
}
"#,
    );
    let parsed = telos_ast::parse_source(&source, 0).unwrap();
    let analysis = telos_semantic::workspace::try_analyze_single_module_with_request(
        module,
        source,
        Arc::new(parsed),
        telos_semantic::request::SemanticProductRequest::canonical_compiler_image(),
    )
    .unwrap();
    let snapshot = &analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
    assert!(has_tuple_at_observations(snapshot));
    let validate = |prefix: &telos_semantic::SemanticSnapshot| {
        validate_tuple_at_observation_prefix(snapshot, prefix, &mut QueryBudget::new(1_000_000), &CancellationToken::new())
    };
    validate(snapshot).expect("source observations agree with current prefix");
    let callable = CallableId::new(
        universe_declaration(UniverseKey::Tuple),
        Selector::method("at", vec![SelectorSlot::Positional]).unwrap(),
        DispatchSide::Instance,
    );
    let signature = snapshot.callable_signatures.get(&callable).unwrap();
    for mutation in 0..3 {
        let mut hostile = (**snapshot).clone();
        let mut signatures = CallableSignatureTable::new();
        for (id, original) in snapshot.callable_signatures.iter() {
            if id != &callable {
                signatures.insert(original.clone());
            }
        }
        if mutation != 0 {
            let mut changed = signature.clone();
            if mutation == 1 {
                changed.native_id = None;
            } else {
                // Preserve the native row but change the source declaration revision.
                changed.is_final = !changed.is_final;
            }
            signatures.insert(changed);
        }
        hostile.callable_signatures = Arc::new(signatures);
        assert!(validate(&hostile).is_err(), "accepted prefix mutation {mutation}");
    }
    let mut no_constants = (**snapshot).clone();
    no_constants.static_constants = Arc::new(telos_semantic::static_constant::StaticConstantTable::new());
    assert!(validate(&no_constants).is_err(), "accepted missing constant owner");
    assert!(validate_tuple_at_observation_prefix(snapshot, snapshot, &mut QueryBudget::new(0), &CancellationToken::new()).is_err());
}
