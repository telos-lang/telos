use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath};
use telos_native_meta::universe::UniverseKey;
use telos_semantic::core_surface::universe_declaration;
use telos_semantic::declarations::bootstrap_universe_declarations;
use telos_semantic::identity::DeclarationId;
use telos_semantic::types::id::KindId;
use telos_semantic::types::parameter::TypeParameterOwner;
use telos_semantic::types::store::TypeStore;

fn test_universe_resolver(key: UniverseKey) -> DeclarationId {
    universe_declaration(key)
}

#[test]
fn declaration_kinds_and_forms_are_correct() {
    let mut store = TypeStore::new();
    let table = bootstrap_universe_declarations(&mut store, &test_universe_resolver);

    let int_decl = test_universe_resolver(UniverseKey::Int);
    let list_decl = test_universe_resolver(UniverseKey::List);
    let set_decl = test_universe_resolver(UniverseKey::Set);
    let map_decl = test_universe_resolver(UniverseKey::Map);
    let opt_decl = test_universe_resolver(UniverseKey::Option);

    assert_eq!(table.kind(&int_decl), Some(KindId::TYPE));
    let int_form = table.form(&int_decl).unwrap();
    assert_eq!(store.kind_of(int_form), KindId::TYPE);
    assert!(store.is_proper_type(int_form));

    let list_kind = table.kind(&list_decl).unwrap();
    assert_eq!(list_kind, store.arrow_kind([KindId::TYPE], KindId::TYPE));

    let set_kind = table.kind(&set_decl).unwrap();
    assert_eq!(set_kind, store.arrow_kind([KindId::TYPE], KindId::TYPE));

    let map_kind = table.kind(&map_decl).unwrap();
    assert_eq!(map_kind, store.arrow_kind([KindId::TYPE, KindId::TYPE], KindId::TYPE));

    let opt_kind = table.kind(&opt_decl).unwrap();
    assert_eq!(opt_kind, store.arrow_kind([KindId::TYPE], KindId::TYPE));

    let int_class_obj = table.class_object_type(&int_decl).unwrap();
    assert_ne!(int_class_obj, int_form);
    assert_eq!(store.kind_of(int_class_obj), KindId::TYPE);

    let list_form = table.form(&list_decl).unwrap();
    let list_class_obj = table.class_object_type(&list_decl).unwrap();
    assert_ne!(list_class_obj, list_form);
    assert_eq!(store.kind_of(list_class_obj), KindId::TYPE);

    let list_sig = table.generic_signature(&list_decl).unwrap();
    assert_eq!(list_sig.parameters.len(), 1);
    let p_info = store.type_parameter(list_sig.parameters[0]);
    assert_eq!(p_info.owner, TypeParameterOwner::Declaration(list_decl));
    assert_eq!(p_info.index, 0);
    assert_eq!(p_info.name.as_ref(), "T");
    assert_eq!(p_info.kind, KindId::TYPE);
}

#[test]
fn option_case_behavior_classes_are_not_semantic_declarations() {
    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);

    let option = universe_declaration(UniverseKey::Option);
    let some = universe_declaration(UniverseKey::Some);
    let none = universe_declaration(UniverseKey::None);

    assert!(declarations.get(&option).is_some());
    assert!(declarations.get(&some).is_none());
    assert!(declarations.get(&none).is_none());
}

#[test]
fn unit_is_not_a_separate_intrinsic_semantic_declaration() {
    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);
    let unit_module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("unit").unwrap()]));
    let unit = DeclarationId::new(unit_module, "Unit".into());

    assert!(
        declarations.get(&unit).is_none(),
        "Unit is a source alias of Tuple<> rather than an intrinsic nominal declaration"
    );
    assert_eq!(declarations.intrinsic_runtime_owner(&unit), None);
}

#[test]
fn runtime_structural_declarations_bind_canonical_platform_owners() {
    use telos_semantic::declarations::{DeclarationSemanticForm, IntrinsicRuntimeOwner, IntrinsicTypeApplication};

    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);

    for (key, owner, application) in [
        (UniverseKey::Tuple, IntrinsicRuntimeOwner::Tuple, IntrinsicTypeApplication::Tuple),
        (UniverseKey::Record, IntrinsicRuntimeOwner::Record, IntrinsicTypeApplication::Record),
    ] {
        let declaration = universe_declaration(key);
        assert_eq!(declarations.intrinsic_runtime_owner(&declaration), Some(owner));
        assert_eq!(declarations.semantic_form(&declaration), Some(DeclarationSemanticForm::Intrinsic(application)));
        assert_eq!(declarations.get(&declaration).unwrap().binding.runtime_owner, Some(owner));
        assert!(
            declarations.contains(&declaration),
            "runtime source facade retains both declaration projections"
        );
        let expected_runtime_form = store.nominal_type(declaration.clone());
        assert_eq!(declarations.runtime_form(&mut store, &declaration), Some(expected_runtime_form));
    }
    let unit_module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("unit").unwrap()]));
    let unit = DeclarationId::new(unit_module, "Unit".into());
    assert_eq!(declarations.runtime_form(&mut store, &unit), None);
}

#[test]
fn runtime_owner_registration_preserves_intrinsic_semantic_application() {
    use telos_semantic::declarations::{DeclarationSemanticForm, DeclarationTypeBinding, DeclarationTypeInfo, IntrinsicRuntimeOwner, IntrinsicTypeApplication};

    let mut store = TypeStore::new();
    let mut declarations = telos_semantic::declarations::DeclarationTypeTable::new();
    let tuple = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().tuple.clone();
    let form = store.nominal_type(tuple.clone());
    declarations.replace_authoritative(DeclarationTypeInfo {
        declaration: tuple.clone(),
        form,
        class_object_type: Some(store.class_object_type(tuple.clone())),
        kind: KindId::TYPE,
        binding: DeclarationTypeBinding {
            semantic_form: DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Tuple),
            runtime_owner: None,
        },
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    });

    assert!(declarations.register_intrinsic_runtime_owner(&tuple, IntrinsicRuntimeOwner::Tuple));
    let binding = &declarations.get(&tuple).unwrap().binding;
    assert_eq!(binding.semantic_form, DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Tuple));
    assert_eq!(binding.runtime_owner, Some(IntrinsicRuntimeOwner::Tuple));
    assert_eq!(declarations.form(&tuple), Some(form));

    declarations.refresh_shell_preserving_registered_projections(DeclarationTypeInfo {
        declaration: tuple.clone(),
        form,
        class_object_type: Some(store.class_object_type(tuple.clone())),
        kind: KindId::TYPE,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    });
    let refreshed = &declarations.get(&tuple).unwrap().binding;
    assert_eq!(refreshed.semantic_form, DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Tuple));
    assert_eq!(refreshed.runtime_owner, Some(IntrinsicRuntimeOwner::Tuple));

    declarations.replace_authoritative(DeclarationTypeInfo {
        declaration: tuple.clone(),
        form,
        class_object_type: Some(store.class_object_type(tuple.clone())),
        kind: KindId::TYPE,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    });
    let replaced = &declarations.get(&tuple).unwrap().binding;
    assert_eq!(replaced.semantic_form, DeclarationSemanticForm::Ordinary);
    assert_eq!(replaced.runtime_owner, None, "authoritative replacement retires stale projections");
    assert_eq!(declarations.intrinsic_type_owner(&tuple), None);
}

#[test]
fn static_domain_projection_survives_shell_refresh_and_authoritative_replacement_retires_it() {
    use telos_semantic::declarations::{DeclarationTypeBinding, DeclarationTypeInfo, IntrinsicTypeOwner};

    let mut store = TypeStore::new();
    let mut declarations = telos_semantic::declarations::DeclarationTypeTable::new();
    let fields = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().record_fields.clone();
    declarations.register_intrinsic_static_domain(fields.clone(), KindId::RECORD_ROW);

    let mut ordinary_shell = || DeclarationTypeInfo {
        declaration: fields.clone(),
        form: store.nominal_type(fields.clone()),
        class_object_type: Some(store.class_object_type(fields.clone())),
        kind: KindId::TYPE,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    };

    declarations.refresh_shell_preserving_registered_projections(ordinary_shell());
    assert_eq!(declarations.intrinsic_static_domain_kind(&fields), Some(KindId::RECORD_ROW));
    assert_eq!(declarations.intrinsic_type_owner(&fields), Some(IntrinsicTypeOwner::RecordRow));

    declarations.replace_authoritative(ordinary_shell());
    assert_eq!(declarations.intrinsic_static_domain_kind(&fields), None);
    assert_eq!(declarations.intrinsic_type_owner(&fields), None);
}

#[test]
fn production_universe_declarations_keep_source_owned_identity() {
    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);

    for key in [
        UniverseKey::Int,
        UniverseKey::List,
        UniverseKey::Option,
        UniverseKey::Result,
        UniverseKey::Ordering,
    ] {
        let declaration = universe_declaration(key);
        let info = declarations
            .get(&declaration)
            .unwrap_or_else(|| panic!("missing source-owned semantic declaration for {key:?}: {declaration:?}"));
        assert_eq!(info.declaration, declaration);
        assert_ne!(
            info.declaration.module,
            ModuleId::universe_root(),
            "{key:?} must be owned by its canonical source module, not fabricated in the Universe root"
        );
    }
}

#[test]
fn intrinsic_structural_source_facades_bind_existing_authorities_without_nominal_forms() {
    use telos_modules::identity::{ModuleComponent, ModulePath};
    use telos_semantic::types::store::StaticDomainData;
    use telos_semantic::types::type_member::IntrinsicTypeOwner;

    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);
    let source_module = |parts: &[&str]| {
        ModuleId::universe(ModulePath::from_components(
            parts
                .iter()
                .map(|part| ModuleComponent::from_identifier(part).expect("canonical component"))
                .collect::<Vec<_>>(),
        ))
    };
    let facades = [
        (DeclarationId::new(source_module(&["tuple"]), "TypePack".into()), KindId::TYPE_PACK),
        (
            DeclarationId::new(source_module(&["tuple"]), "LabeledTypePack".into()),
            KindId::LABELED_TYPE_PACK,
        ),
        (
            DeclarationId::new(source_module(&["tuple"]), "CompleteTypePack".into()),
            KindId::COMPLETE_TYPE_PACK,
        ),
        (DeclarationId::new(source_module(&["record"]), "RecordFields".into()), KindId::RECORD_ROW),
    ];

    for (declaration, expected_kind) in &facades {
        assert_eq!(declarations.intrinsic_static_domain_kind(declaration), Some(*expected_kind));
        let expected_owner = match *expected_kind {
            KindId::TYPE_PACK => IntrinsicTypeOwner::TypePack,
            KindId::LABELED_TYPE_PACK => IntrinsicTypeOwner::LabeledTypePack,
            KindId::COMPLETE_TYPE_PACK => IntrinsicTypeOwner::CompleteTypePack,
            KindId::RECORD_ROW => IntrinsicTypeOwner::RecordRow,
            _ => unreachable!(),
        };
        assert_eq!(declarations.intrinsic_type_owner(declaration), Some(expected_owner));
        assert!(declarations.form(declaration).is_none(), "facades do not acquire TypeId forms");
        assert!(declarations.get(declaration).is_none(), "facades do not acquire nominal declaration records");
        assert!(
            store
                .static_domain_ids()
                .all(|id| !matches!(store.static_domain(id), Some(StaticDomainData::Nominal { declaration: owner }) if owner == declaration)),
            "facades do not allocate nominal static domains"
        );
    }
    assert_eq!(
        declarations.intrinsic_type_owner(&universe_declaration(UniverseKey::Tuple)),
        Some(IntrinsicTypeOwner::Tuple)
    );
    assert_eq!(
        declarations.intrinsic_type_owner(&universe_declaration(UniverseKey::Record)),
        Some(IntrinsicTypeOwner::Record)
    );
}

#[test]
fn complete_type_pack_kind_resolution_uses_its_canonical_facade_declaration() {
    use telos_semantic::types::annotation::{GenericBinderSite, SimpleTypeResolver, TypeFormationOutcome, TypeFormationSite, resolve_generic_signature};

    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);
    let tuple_module = ModuleId::universe(telos_modules::identity::ModulePath::from_components(
        ["tuple"]
            .into_iter()
            .map(|part| telos_modules::identity::ModuleComponent::from_identifier(part).unwrap())
            .collect::<Vec<_>>(),
    ));
    let complete_type_pack = DeclarationId::new(tuple_module, "CompleteTypePack".into());
    let parsed = telos_ast::parse_source("class Carrier<T: CompleteTypePack> {}\n", 0).expect("carrier parses");
    let telos_ast::ast::Statement::Class(class) = &parsed.statements[0] else {
        panic!("expected class declaration");
    };
    let mut resolver = SimpleTypeResolver::new();
    resolver.insert("CompleteTypePack", complete_type_pack);
    let owner = DeclarationId::new(ModuleId::universe_root(), "Carrier".into());
    let mut diagnostics = Vec::new();
    let signature = resolve_generic_signature(
        &mut store,
        &declarations,
        &resolver,
        &TypeFormationSite::module(ModuleId::universe_root()),
        TypeParameterOwner::Declaration(owner),
        GenericBinderSite::NominalDeclaration,
        &class.generic_parameters,
        None,
        &mut diagnostics,
    );
    let TypeFormationOutcome::Ready(signature) = signature else {
        panic!("CompleteTypePack binder kind must resolve: {signature:?}; diagnostics={diagnostics:?}");
    };
    assert_eq!(store.type_parameter(signature.parameters[0]).kind, KindId::COMPLETE_TYPE_PACK);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn register_same_owner_same_declaration_is_idempotent() {
    use telos_semantic::declarations::{DeclarationTypeTable, IntrinsicTypeOwner};

    let mut table = DeclarationTypeTable::new();
    let decl = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().type_pack.clone();
    assert_eq!(table.try_register_intrinsic_type_owner(decl.clone(), IntrinsicTypeOwner::TypePack), Ok(()));
    assert_eq!(table.try_register_intrinsic_type_owner(decl.clone(), IntrinsicTypeOwner::TypePack), Ok(()));
    assert_eq!(table.intrinsic_type_owner(&decl), Some(IntrinsicTypeOwner::TypePack));
    assert_eq!(table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::TypePack), Some(decl));
}

#[test]
fn register_same_owner_different_declaration_is_rejected() {
    use telos_semantic::declarations::{DeclarationTypeTable, IntrinsicOwnerRegistrationError, IntrinsicTypeOwner};

    let mut table = DeclarationTypeTable::new();
    let canonical = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical()
        .complete_type_pack
        .clone();
    let obsolete_module = ModuleId::universe(ModulePath::from_components(vec![
        ModuleComponent::from_identifier("collection").unwrap(),
        ModuleComponent::from_identifier("tuple").unwrap(),
    ]));
    let obsolete = DeclarationId::new(obsolete_module, "CompleteTypePack".into());

    table
        .try_register_intrinsic_type_owner(canonical.clone(), IntrinsicTypeOwner::CompleteTypePack)
        .expect("canonical owner succeeds");
    let err = table
        .try_register_intrinsic_type_owner(obsolete.clone(), IntrinsicTypeOwner::CompleteTypePack)
        .expect_err("non-canonical owner on distinct declaration must be rejected");
    assert_eq!(
        err,
        IntrinsicOwnerRegistrationError::NonCanonicalOwner {
            owner: IntrinsicTypeOwner::CompleteTypePack,
            expected: canonical.clone(),
            actual: obsolete.clone(),
        }
    );
    assert_eq!(table.intrinsic_type_owner(&obsolete), None);
    assert_eq!(
        table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::CompleteTypePack),
        Some(canonical)
    );
}

#[test]
fn register_same_declaration_different_owner_is_rejected() {
    use telos_semantic::declarations::{DeclarationTypeTable, IntrinsicOwnerRegistrationError, IntrinsicTypeOwner};

    let mut table = DeclarationTypeTable::new();
    let decl = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().type_pack.clone();
    let canonical_labeled = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical()
        .labeled_type_pack
        .clone();
    table
        .try_register_intrinsic_type_owner(decl.clone(), IntrinsicTypeOwner::TypePack)
        .expect("initial registration succeeds");
    let err = table
        .try_register_intrinsic_type_owner(decl.clone(), IntrinsicTypeOwner::LabeledTypePack)
        .expect_err("non-canonical owner for declaration must be rejected");
    assert_eq!(
        err,
        IntrinsicOwnerRegistrationError::NonCanonicalOwner {
            owner: IntrinsicTypeOwner::LabeledTypePack,
            expected: canonical_labeled,
            actual: decl.clone(),
        }
    );
    assert_eq!(table.intrinsic_type_owner(&decl), Some(IntrinsicTypeOwner::TypePack));
}

#[test]
fn compiler_derived_owner_cannot_be_registered_as_source() {
    use telos_semantic::declarations::{DeclarationTypeTable, IntrinsicOwnerRegistrationError, IntrinsicTypeOwner};

    let mut table = DeclarationTypeTable::new();
    for derived in [IntrinsicTypeOwner::Behavioral, IntrinsicTypeOwner::Protocol] {
        let decl = DeclarationId::new(ModuleId::universe_root(), format!("{derived:?}").into());
        let err = table
            .try_register_intrinsic_type_owner(decl, derived)
            .expect_err("derived owner cannot be registered as authored source");
        assert_eq!(err, IntrinsicOwnerRegistrationError::DerivedOwnerCannotBeSourceRegistered { owner: derived });
    }
}

#[test]
fn parent_intrinsic_owner_conflict_is_rejected() {
    use std::sync::Arc;
    use telos_semantic::declarations::{DeclarationTypeTable, IntrinsicOwnerRegistrationError, IntrinsicTypeOwner};

    let mut parent = DeclarationTypeTable::new();
    let canonical = telos_semantic::core_surface::StructuralDomainUniverseIds::canonical().record_fields.clone();
    parent
        .try_register_intrinsic_type_owner(canonical.clone(), IntrinsicTypeOwner::RecordRow)
        .expect("parent registration succeeds");

    let mut child = DeclarationTypeTable::with_parent(Arc::new(parent));
    let other = DeclarationId::new(ModuleId::universe_root(), "OtherRecordFields".into());
    let err = child
        .try_register_intrinsic_type_owner(other.clone(), IntrinsicTypeOwner::RecordRow)
        .expect_err("child must not register non-canonical owner");
    assert_eq!(
        err,
        IntrinsicOwnerRegistrationError::NonCanonicalOwner {
            owner: IntrinsicTypeOwner::RecordRow,
            expected: canonical.clone(),
            actual: other.clone(),
        }
    );
    assert_eq!(child.intrinsic_type_owner(&other), None);
    assert_eq!(child.intrinsic_type_owner_declaration(IntrinsicTypeOwner::RecordRow), Some(canonical));
}

#[test]
fn shell_refresh_preserves_intrinsic_owner() {
    use telos_semantic::declarations::{DeclarationTypeBinding, DeclarationTypeInfo, DeclarationTypeTable, IntrinsicTypeOwner};

    let mut store = TypeStore::new();
    let mut table = DeclarationTypeTable::new();
    let shape = telos_semantic::core_surface::StructuralUniverseIds::new().unordered_shape;
    let info = DeclarationTypeInfo {
        declaration: shape.clone(),
        form: store.nominal_type(shape.clone()),
        class_object_type: Some(store.class_object_type(shape.clone())),
        kind: KindId::TYPE,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    };
    table.replace_authoritative(info.clone());
    table
        .try_register_intrinsic_type_owner(shape.clone(), IntrinsicTypeOwner::UnorderedShape)
        .expect("initial registration");

    table.refresh_shell_preserving_registered_projections(info);
    assert_eq!(table.intrinsic_type_owner(&shape), Some(IntrinsicTypeOwner::UnorderedShape));
    assert_eq!(table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::UnorderedShape), Some(shape));
}
