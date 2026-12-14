//! LANG007.C1 incremental and cold-parity tests for type-level structural operations.

use super::support::single_module_input;
use telos_common::selector::Selector;
use telos_modules::ModuleId;
use telos_modules::identity::{ModuleComponent, ModulePath, ResolvedProjectId};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::SemanticWorkspaceSession;

fn module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(807),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("type_members").unwrap()]),
    )
}

fn getter_callable(module: &ModuleId, owner: &str, name: &str) -> CallableId {
    CallableId::new(
        DeclarationId::new(module.clone(), owner.into()),
        Selector::getter(name).expect("valid getter selector"),
        DispatchSide::Instance,
    )
}

#[test]
fn canonical_universe_intrinsic_type_members_match_evaluator_catalog() {
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::SelectorBase;
    use telos_semantic::associated::{AssociatedFamilyKind, AssociatedMemberId};
    use telos_semantic::core_surface::{CoreDeclarationIds, StructuralUniverseIds};
    use telos_semantic::types::type_member::{IntrinsicTypeOperation, TypeMemberDomain, lookup_intrinsic_type_operation};

    // SemanticWorkspaceSession bootstraps these products by parsing the actual
    // canonical Universe sources and passing each TypeMemberDef through the
    // production declaration builder; this is deliberately distinct from the
    // hand-installed SimpleTypeResolver catalog used by low-level tests.
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module(), "class Probe {}\n", 1))
        .expect("semantic test update should succeed");
    let snapshot = update.snapshot;
    let mut store = (*snapshot.store).clone();

    let core_ids = CoreDeclarationIds::default();
    let structural_ids = StructuralUniverseIds::new();
    let expected_int = snapshot.declarations.form(&core_ids.int).expect("canonical Int form");
    let expected_field_key = store.field_key_type(&snapshot.declarations);
    let expected_field_lookup = snapshot.declarations.form(&structural_ids.field_lookup).expect("canonical FieldLookup form");
    let expected_shape_view = snapshot
        .declarations
        .form(&structural_ids.unordered_shape_view)
        .expect("canonical UnorderedShapeView form");
    let expected_unordered_tail = snapshot
        .declarations
        .form(&structural_ids.unordered_tail)
        .expect("canonical UnorderedTail form");

    let mut discrepancies = Vec::new();

    for operation in IntrinsicTypeOperation::ALL {
        let mut matching = snapshot
            .type_member_declarations
            .iter()
            .filter(|(_, product)| product.signature.intrinsic == Some(operation));
        if !operation.is_universe_declared() {
            if matching.next().is_some() {
                discrepancies.push(format!(
                    "compiler-derived operation should not have a Universe source declaration: {}",
                    operation.name()
                ));
            }
            continue;
        }
        let Some((member_id, product)) = matching.next() else {
            discrepancies.push(format!("missing source declaration: {}", operation.name()));
            continue;
        };
        if matching.next().is_some() {
            discrepancies.push(format!("duplicate source declaration: {}", operation.name()));
        }

        let Some(canonical_owner) = snapshot.declarations.intrinsic_type_owner_declaration(operation.owner()) else {
            discrepancies.push(format!("missing canonical reverse-lookup owner for {:?}", operation.owner()));
            continue;
        };
        if member_id.owner != canonical_owner {
            discrepancies.push(format!(
                "{} has noncanonical source owner: actual={:?}, canonical={canonical_owner:?}",
                operation.name(),
                member_id.owner
            ));
        }

        let Some(owner) = snapshot.declarations.intrinsic_type_owner(&member_id.owner) else {
            discrepancies.push(format!(
                "owner identity mismatch: {} is not attached to a canonical intrinsic owner ({:?})",
                operation.name(),
                member_id.owner
            ));
            continue;
        };
        if owner != operation.owner() {
            discrepancies.push(format!(
                "owner family mismatch for {}: actual={owner:?}, expected={:?}",
                operation.name(),
                operation.owner()
            ));
        }
        if lookup_intrinsic_type_operation(owner, &member_id.selector) != Some(operation) {
            discrepancies.push(format!(
                "owner/selector lookup mismatch for {}: owner={owner:?}, selector={:?}",
                operation.name(),
                member_id.selector
            ));
        }

        let base = match &member_id.selector {
            telos_semantic::types::type_member::TypeMemberSelector::Named(name) => SelectorBase::Named(name.to_string()),
            telos_semantic::types::type_member::TypeMemberSelector::Subscript => SelectorBase::Subscript,
        };
        let admitted = snapshot
            .associated_surfaces
            .surfaces
            .get(&member_id.owner)
            .and_then(|surface| surface.families.get(&base))
            .is_some_and(|family| {
                family.kind == AssociatedFamilyKind::IntrinsicTypeMember && family.members.contains(&AssociatedMemberId::TypeMember(member_id.clone()))
            });
        if !admitted {
            discrepancies.push(format!(
                "{} is not admitted into its canonical owner's AssociatedSurface ({:?})",
                operation.name(),
                member_id
            ));
        }

        match operation {
            IntrinsicTypeOperation::TupleAt => {
                if product.signature.parameters.len() != 1
                    || product.signature.parameters[0].domain != TypeMemberDomain::ValueType(expected_int)
                    || product.signature.result_domain != TypeMemberDomain::Kind(telos_semantic::types::id::KindId::TYPE)
                {
                    discrepancies.push(format!(
                        "signature domain mismatch for {}: actual={:?} -> {:?}, expected Int -> Type",
                        operation.name(),
                        product.signature.parameters,
                        product.signature.result_domain
                    ));
                }
            }
            IntrinsicTypeOperation::UnorderedShapeLookup => {
                if product.signature.parameters.len() != 1
                    || product.signature.parameters[0].domain != TypeMemberDomain::ValueType(expected_field_key)
                    || product.signature.result_domain != TypeMemberDomain::ValueType(expected_field_lookup)
                {
                    discrepancies.push(format!(
                        "signature domain mismatch for {}: actual={:?} -> {:?}, expected FieldKey -> FieldLookup",
                        operation.name(),
                        product.signature.parameters,
                        product.signature.result_domain
                    ));
                }
            }
            IntrinsicTypeOperation::UnorderedShapeView => {
                if !product.signature.parameters.is_empty() || product.signature.result_domain != TypeMemberDomain::ValueType(expected_shape_view) {
                    discrepancies.push(format!(
                        "signature domain mismatch for {}: actual={:?} -> {:?}, expected () -> UnorderedShapeView",
                        operation.name(),
                        product.signature.parameters,
                        product.signature.result_domain
                    ));
                }
            }
            IntrinsicTypeOperation::UnorderedShapeTail => {
                if !product.signature.parameters.is_empty() || product.signature.result_domain != TypeMemberDomain::ValueType(expected_unordered_tail) {
                    discrepancies.push(format!(
                        "signature domain mismatch for {}: actual={:?} -> {:?}, expected () -> UnorderedTail",
                        operation.name(),
                        product.signature.parameters,
                        product.signature.result_domain
                    ));
                }
            }
            _ => {
                let (expected_parameters, expected_result) = operation.signature_kinds(&mut store);
                let actual_parameters = product
                    .signature
                    .parameters
                    .iter()
                    .filter_map(|parameter| match &parameter.domain {
                        telos_semantic::types::type_member::TypeMemberDomain::Kind(kind) => Some(*kind),
                        telos_semantic::types::type_member::TypeMemberDomain::ValueType(_) => None,
                    })
                    .collect::<Vec<_>>();
                if actual_parameters.len() != product.signature.parameters.len() {
                    discrepancies.push(format!("signature domain mismatch (unexpected ValueType parameter): {}", operation.name()));
                } else if actual_parameters.as_slice() != expected_parameters.as_ref() {
                    discrepancies.push(format!(
                        "signature parameter kinds mismatch for {}: actual={actual_parameters:?}, expected={expected_parameters:?}",
                        operation.name()
                    ));
                }
                match &product.signature.result_domain {
                    telos_semantic::types::type_member::TypeMemberDomain::Kind(actual_result) => {
                        if *actual_result != expected_result {
                            discrepancies.push(format!(
                                "signature result kind mismatch for {}: actual={actual_result:?}, expected={expected_result:?}",
                                operation.name()
                            ));
                        }
                    }
                    telos_semantic::types::type_member::TypeMemberDomain::ValueType(_) => {
                        discrepancies.push(format!("signature result domain mismatch (expected Kind): {}", operation.name()));
                    }
                }
            }
        }
    }

    // Conversely, every actual source declaration marked `intrinsic` on an
    // intrinsic owner must map to precisely the evaluator selected by its
    // canonical owner+selector. There is no separate private evaluator catalog:
    // `IntrinsicTypeOperation::ALL` is the complete source-selectable set.
    let intrinsic_products = snapshot
        .type_member_declarations
        .values()
        .filter(|product| product.signature.implementation == ImplementationKind::Intrinsic)
        .collect::<Vec<_>>();
    for product in intrinsic_products {
        let Some(owner) = snapshot.declarations.intrinsic_type_owner(&product.id.owner) else {
            discrepancies.push(format!("unsupported source intrinsic owner: {:?}", product.id));
            continue;
        };
        let Some(operation) = lookup_intrinsic_type_operation(owner, &product.id.selector) else {
            discrepancies.push(format!(
                "unsupported source intrinsic operation (no evaluator): {:?}::{}",
                owner,
                product.id.selector.name()
            ));
            continue;
        };
        if product.signature.intrinsic != Some(operation) {
            discrepancies.push(format!(
                "intrinsic identity mismatch for {:?}: signature={:?}, evaluator={operation:?}",
                product.id, product.signature.intrinsic
            ));
        }
        if !IntrinsicTypeOperation::ALL.contains(&operation) || !operation.is_universe_declared() {
            discrepancies.push(format!("non-Universe operation published as source intrinsic: {}", operation.name()));
        }
    }

    assert!(
        discrepancies.is_empty(),
        "intrinsic type-member inventory discrepancies ({}):\n  {}",
        discrepancies.len(),
        discrepancies.join("\n  ")
    );
}

#[test]
fn source_type_members_publish_checked_signatures_without_changing_namespace_selection() {
    use std::sync::Arc;
    use telos_semantic::associated::{AssociatedFamilyKind, AssociatedMemberId};
    use telos_semantic::types::type_member::{
        TypeMemberApplicationError, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector, validate_type_member_arguments,
    };

    let module = module();
    let source_a = "data Shape { Scalar }\ndata Other { Point }\nclass Geometry {\n  type Transform<S: Shape>: Shape\n  type Preserve<T: Shape>: Shape\n}\n";
    let source_b = "data Shape { Scalar }\ndata Other { Point }\nclass Geometry {\n  type Transform<S: Shape>: Other\n  type Preserve<T: Shape>: Shape\n}\n";
    let mut session = SemanticWorkspaceSession::new();

    let initial = session
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!initial.snapshot.has_errors(), "initial diagnostics: {:?}", initial.snapshot.diagnostics);
    let owner = DeclarationId::new(module.clone(), "Geometry".into());
    let transform = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Transform"));
    let preserve = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Preserve"));
    let first_transform = initial.snapshot.type_member_declarations.get(&transform).expect("published Transform");
    let first_preserve = initial.snapshot.type_member_declarations.get(&preserve).expect("published Preserve");
    let shape_decl = DeclarationId::new(module.clone(), "Shape".into());
    let shape_form = initial.snapshot.declarations.form(&shape_decl).expect("Shape declaration form");
    let shape = telos_semantic::types::type_member::TypeMemberDomain::ValueType(shape_form);
    assert_eq!(first_transform.signature.parameters[0].domain, shape);
    assert_eq!(first_transform.signature.result_domain, shape);
    let wrong_domain_form = initial.snapshot.declarations.form(&owner).expect("ordinary Type-domain owner form");
    let mut store = (*initial.snapshot.store).clone();
    assert!(matches!(
        validate_type_member_arguments(&mut store, &first_transform.signature, &[TypeMemberArgument::Type(wrong_domain_form)]),
        Err(TypeMemberApplicationError::ArgumentDomainMismatch { index: 0, expected, .. }) if expected == shape
    ));

    let surface = initial.snapshot.associated_surfaces.surfaces.get(&owner).expect("Geometry associated surface");
    let family = surface
        .families
        .get(&telos_common::selector::SelectorBase::Named("Transform".into()))
        .expect("Transform family");
    assert_eq!(family.kind, AssociatedFamilyKind::TypeMember);
    assert_eq!(family.members.as_ref(), &[AssociatedMemberId::TypeMember(transform.clone())]);

    let updated = session
        .update(single_module_input(module, source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!updated.snapshot.has_errors(), "updated diagnostics: {:?}", updated.snapshot.diagnostics);
    let second_transform = updated.snapshot.type_member_declarations.get(&transform).expect("updated Transform");
    let second_preserve = updated.snapshot.type_member_declarations.get(&preserve).expect("retained Preserve");
    assert!(
        !Arc::ptr_eq(first_transform, second_transform),
        "changed signature must recompute its declaration product"
    );
    assert!(Arc::ptr_eq(first_preserve, second_preserve), "unrelated signature should be reused");
    let updated_family = updated
        .snapshot
        .associated_surfaces
        .surfaces
        .get(&owner)
        .unwrap()
        .families
        .get(&telos_common::selector::SelectorBase::Named("Transform".into()))
        .unwrap();
    assert_eq!(family.kind, updated_family.kind);
    assert_eq!(family.members, updated_family.members);
}

#[test]
fn source_type_member_projection_is_available_in_field_annotations() {
    use telos_semantic::types::store::TypeData;
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

    let module = module();
    let source = "class Geometry {\n  type Wrap<T: Type>: Type\n}\nclass Consumer<T: Type> {\n  _value: Geometry::Wrap<T>\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    assert!(
        !result.snapshot.has_errors(),
        "source member projection should be valid in a field annotation: {:?}",
        result.snapshot.diagnostics
    );
    let consumer = DeclarationId::new(module.clone(), "Consumer".into());
    let field = telos_semantic::identity::FieldId::new(consumer, "_value", telos_semantic::identity::DispatchSide::Instance);
    let field_signature = result.snapshot.field_signatures.get(&field).expect("published Consumer.value signature");
    let projection = field_signature
        .declared_type
        .canonical_type()
        .and_then(|field_type| match result.snapshot.store.get(field_type) {
            TypeData::TypeMemberProjection(projection) => Some(projection),
            _ => None,
        })
        .expect("field type should preserve its source type-member projection");
    let expected_member = TypeMemberDeclarationId::new(DeclarationId::new(module.clone(), "Geometry".into()), TypeMemberSelector::named("Wrap"));
    assert_eq!(projection.source_declaration.as_ref(), Some(&expected_member));
}

#[test]
fn source_type_member_projection_is_available_in_alias_annotations() {
    use telos_semantic::types::store::TypeData;
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

    let module = module();
    let source = "class Geometry {\n  type Wrap<T: Type>: Type\n}\ntype Wrapped = Geometry::Wrap<Int>\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    assert!(
        !result.snapshot.has_errors(),
        "alias projection should resolve: {:#?}",
        result.snapshot.diagnostics
    );
    let alias = result
        .snapshot
        .type_aliases
        .get(&DeclarationId::new(module.clone(), "Wrapped".into()))
        .expect("published alias");
    let TypeData::TypeMemberProjection(projection) = result.snapshot.store.get(alias.form) else {
        panic!(
            "alias should preserve its source member projection, got {:?}",
            result.snapshot.store.get(alias.form)
        );
    };
    assert_eq!(
        projection.source_declaration.as_ref(),
        Some(&TypeMemberDeclarationId::new(
            DeclarationId::new(module, "Geometry".into()),
            TypeMemberSelector::named("Wrap")
        ))
    );
}

#[test]
fn source_type_member_projection_is_available_in_generic_header_annotations() {
    let module = module();
    let source = "class Geometry {\n  type Wrap<T: Type>: Type\n}\nclass Consumer<T: Type> where T == Geometry::Wrap<Int> {}\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    assert!(
        !result.snapshot.has_errors(),
        "generic-header projection should resolve through the published surface: {:#?}",
        result.snapshot.diagnostics
    );
}

#[test]
fn source_type_member_projection_is_available_in_callable_parameter_and_return_annotations() {
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_semantic::types::store::TypeData;
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

    let module = module();
    let source = r#"
class Geometry {
  type Wrap<T: Type>: Type
}
class Consumer {
  transform(_ value: Geometry::Wrap<Int>) -> Geometry::Wrap<Int> { value }
}
"#;
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(
        !result.snapshot.has_errors(),
        "callable annotations should retain type-member types: {:?}",
        result.snapshot.diagnostics
    );

    let consumer = DeclarationId::new(module.clone(), "Consumer".into());
    let selector = Selector::method("transform", [SelectorSlot::Positional]).expect("method selector");
    let callable = CallableId::new(consumer, selector, DispatchSide::Instance);
    let signature = result.snapshot.callable_signatures.get(&callable).expect("published transform signature");
    let expected_member = TypeMemberDeclarationId::new(DeclarationId::new(module, "Geometry".into()), TypeMemberSelector::named("Wrap"));

    for ty in [
        signature.parameters[0].declared_type.canonical_type().expect("parameter annotation"),
        signature.declared_return.canonical_type().expect("return annotation"),
    ] {
        let TypeData::TypeMemberProjection(projection) = result.snapshot.store.get(ty) else {
            panic!(
                "callable annotation should preserve the canonical projection, got {:?}",
                result.snapshot.store.get(ty)
            );
        };
        assert_eq!(projection.source_declaration.as_ref(), Some(&expected_member));
    }
}

#[test]
fn alias_application_tracks_nominal_header_domain_edits_and_matches_cold_analysis() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let module = module();
    let source_a = "data Tensor<T: Type, S: Int>()\ntype V: Type = Tensor<Int, 3>\ntype Unrelated = Int\n";
    let source_b = "data Tensor<T: Type, S: Bool>()\ntype V: Type = Tensor<Int, 3>\ntype Unrelated = Int\n";
    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "initial diagnostics: {:?}", first.snapshot.diagnostics);
    let unrelated = DeclarationId::new(module.clone(), "Unrelated".into());
    let unrelated_form = first.snapshot.type_aliases.get(&unrelated).expect("unrelated alias").form;
    assert!(first.snapshot.type_aliases.get(&DeclarationId::new(module.clone(), "V".into())).is_some());

    let updated = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    let mut cold = SemanticWorkspaceSession::new();
    let cold_result = cold
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    let codes =
        |result: &telos_semantic::session::SemanticWorkspaceUpdate| result.snapshot.all_diagnostics().map(|diagnostic| diagnostic.code).collect::<Vec<_>>();
    assert_eq!(codes(&updated), codes(&cold_result), "header edit must match cold diagnostics");
    assert!(codes(&updated).contains(&DiagnosticCode::ApplicationArgumentKindMismatch));
    assert_eq!(
        updated.snapshot.type_aliases.get(&unrelated).expect("retained unrelated alias").form,
        unrelated_form
    );
}

#[test]
fn data_cases_distinguish_singleton_from_empty_constructor() {
    use telos_semantic::identity::VariantId;

    let module = module();
    let source = "data Shape { Scalar; Empty() }\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!result.snapshot.has_errors(), "diagnostics: {:?}", result.snapshot.diagnostics);
    let owner = DeclarationId::new(module, "Shape".into());
    let singleton = VariantId::new(owner.clone(), Selector::getter("Scalar").unwrap());
    let empty = VariantId::new(owner.clone(), Selector::method("Empty", []).unwrap());
    let table = &result.snapshot.enum_semantics;
    assert!(table.variant_info(&singleton).unwrap().constructor.is_none());
    assert!(
        table
            .variant_info(&empty)
            .unwrap()
            .constructor
            .as_ref()
            .is_some_and(|signature| signature.parameters.is_empty())
    );
    assert!(table.variant_info(&VariantId::new(owner, Selector::getter("Empty").unwrap())).is_none());
}

#[test]
fn recursive_data_case_payload_resolves_its_owner() {
    use telos_common::selector::SelectorSlot;
    use telos_semantic::identity::VariantId;

    let module = module();
    let source = "data Tree { Leaf; Branch(_ subtree: Tree) }\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!result.snapshot.has_errors(), "diagnostics: {:?}", result.snapshot.diagnostics);
    let owner = DeclarationId::new(module, "Tree".into());
    let branch = VariantId::new(owner.clone(), Selector::method("Branch", [SelectorSlot::Positional]).unwrap());
    let signature = result
        .snapshot
        .enum_semantics
        .variant_info(&branch)
        .expect("Branch variant")
        .constructor
        .as_ref()
        .expect("constructor");
    assert_eq!(signature.parameters.len(), 1);
    let tree = result.snapshot.declarations.form(&owner).expect("Tree form");
    assert_eq!(signature.parameters[0].declared_type.canonical_type(), Some(tree));
}

#[test]
fn legacy_constructor_as_type_is_rejected_without_signature_cycle() {
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::StaticDomainDeclarationId;

    let module = module();
    let source = "data Shape { Scalar; Wrap(_ value: Alias) }\ntype Alias: Shape = Shape::Wrap<Shape::Scalar>(_)\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(
        result
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::AnnotationUnresolved && diagnostic.message.contains("exact enum case syntax") }),
        "legacy constructor syntax must be rejected: {:?}",
        result.snapshot.diagnostics
    );
    assert!(
        !result
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::TypeSignatureCycle)
    );
    let domain = StaticDomainDeclarationId::Nominal(DeclarationId::new(module.clone(), "Shape".into()));
    assert!(!result.snapshot.static_case_catalogs.contains_key(&domain));
    assert!(!result.snapshot.type_aliases.contains_key(&DeclarationId::new(module, "Alias".into())));
}

#[test]
fn legacy_associated_generic_constructor_as_type_is_rejected_without_signature_cycle() {
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::{AssociatedStaticDomainDeclarationId, StaticDomainDeclarationId};

    let module = module();
    let source = "class Container<T: Type> { data State { Ready; Box(_ value: Alias) } }\ntype Alias: Container<Int>::State = Container<Int>::State::Box<Container<Int>::State::Ready>(_)\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(
        result
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::AnnotationUnresolved && diagnostic.message.contains("exact enum case syntax") }),
        "legacy constructor syntax must be rejected: {:?}",
        result.snapshot.diagnostics
    );
    assert!(
        !result
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::TypeSignatureCycle)
    );
    let domain = StaticDomainDeclarationId::Associated(AssociatedStaticDomainDeclarationId::new(
        DeclarationId::new(module.clone(), "Container".into()),
        "State",
    ));
    assert!(!result.snapshot.static_case_catalogs.contains_key(&domain));
    assert!(!result.snapshot.type_aliases.contains_key(&DeclarationId::new(module, "Alias".into())));
}

#[test]
fn data_case_rename_invalidates_constant_and_matches_cold_analysis() {
    use telos_semantic::static_constant::StaticConstantId;
    let module = ModuleId::universe_root();
    let before = "const data Shape { Scalar }\nconst DefaultShape: Shape = Shape::Scalar\n";
    let after = "const data Shape { Vector }\nconst DefaultShape: Shape = Shape::Scalar\n";
    let mut incremental = SemanticWorkspaceSession::new();
    assert!(
        !incremental
            .update(single_module_input(module.clone(), before, 1))
            .expect("semantic test update should succeed")
            .snapshot
            .has_errors()
    );
    let updated = incremental
        .update(single_module_input(module.clone(), after, 2))
        .expect("semantic test update should succeed");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), after, 1))
        .expect("semantic test update should succeed");
    let codes = |snapshot: &telos_semantic::SemanticSnapshot| snapshot.all_diagnostics().map(|diagnostic| diagnostic.code).collect::<Vec<_>>();
    assert_eq!(codes(&updated.snapshot), codes(&cold.snapshot));
    assert!(updated.snapshot.has_errors(), "removed case must be rejected");
    let constant = StaticConstantId::new(module, "DefaultShape");
    assert!(updated.snapshot.static_constant(&constant).is_none_or(|product| !product.is_successful()));
}

#[test]
fn changing_data_capability_rechecks_unchanged_construction() {
    use telos_semantic::static_constant::StaticConstantId;

    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("main.telos"), "").unwrap();
    let mut projects = telos_modules::ProjectUniverse::new();
    let project = projects.load_synthetic_root("test", root.path(), "main").unwrap();
    let module = ModuleId::resolved(project, ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]));
    let projects = std::sync::Arc::new(projects);
    let input = |source: &str, generation: u64| {
        let input = single_module_input(module.clone(), source, generation);
        let mut linked = (*input.linked).clone();
        linked.universe = projects.clone();
        telos_semantic::workspace::SemanticWorkspaceInput::new(std::sync::Arc::new(linked), input.sources, generation)
    };
    let id = StaticConstantId::new(module.clone(), "answer");
    let suffix = "data Sample(_ value: Int)\nconst answer = Sample(42)\nconst other = 7\n";
    let enabled = format!("const {suffix}");
    let mut session = SemanticWorkspaceSession::new();
    let mut snapshots = Vec::new();

    for (index, (source, expected)) in [(&enabled[..], true), (suffix, false), (&enabled, true)].into_iter().enumerate() {
        let updated = session.update(input(source, index as u64 + 1)).expect("incremental analysis");
        let cold = SemanticWorkspaceSession::new().update(input(source, 1)).expect("cold analysis");
        for snapshot in [&updated.snapshot, &cold.snapshot] {
            assert_eq!(snapshot.static_constant(&id).is_some_and(|product| product.is_successful()), expected);
            let other = StaticConstantId::new(module.clone(), "other");
            assert!(snapshot.static_constant(&other).is_some_and(|product| product.is_successful()));
        }
        snapshots.push(updated.snapshot);
    }

    assert!(snapshots[0].static_constant(&id).is_some_and(|product| product.is_successful()));
    assert!(snapshots[1].static_constant(&id).is_some_and(|product| !product.is_successful()));
}

#[test]
fn editing_consumer_preserves_unchanged_provider_data_capability() {
    use std::sync::Arc;
    use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
    use telos_semantic::algebraic_semantics::AlgebraicStaticCapability;
    use telos_semantic::static_constant::StaticConstantId;
    use telos_semantic::static_value::{StaticInt, StaticValueData};

    let root = tempfile::tempdir().expect("temporary semantic project");
    std::fs::write(root.path().join(".telos"), "").expect("package marker");
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    let provider = "const data Sample(_ value: Int)\ndata RuntimeOnly()\nexport Sample, RuntimeOnly\n";
    let consumer = |value| format!("from .provider import Sample\nconst answer = Sample({value}).value\n");
    std::fs::write(&provider_path, provider).expect("provider source");
    std::fs::write(&consumer_path, consumer(1)).expect("consumer source");
    let overlay = |path: &std::path::Path, text: &str, revision| WorkspaceSourceBatchMutation::SetOverlay {
        source: SourceLocation {
            source_id: SourceId(path.to_string_lossy().into()),
            display_path: path.to_path_buf(),
        },
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };

    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .apply_module_mutations([overlay(&provider_path, provider, 1), overlay(&consumer_path, &consumer(1), 1)])
        .expect("initial analysis");
    assert!(!initial.snapshot.has_errors(), "{:?}", initial.snapshot.diagnostics);
    let updated = session
        .apply_module_mutations([overlay(&consumer_path, &consumer(2), 2)])
        .expect("warm analysis");
    let cold = SemanticWorkspaceSession::new()
        .apply_module_mutations([overlay(&provider_path, provider, 1), overlay(&consumer_path, &consumer(2), 1)])
        .expect("cold analysis");
    for snapshot in [&updated.snapshot, &cold.snapshot] {
        let provider = snapshot.module_for_display_path(&provider_path).expect("provider module");
        for (name, capability) in [
            ("Sample", AlgebraicStaticCapability::DeclaredConst),
            ("RuntimeOnly", AlgebraicStaticCapability::RuntimeOnly),
        ] {
            let declaration = DeclarationId::new(provider.clone(), name.into());
            assert_eq!(snapshot.declarations.algebraic_static_capability(&declaration), Some(capability), "{name}");
        }
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let consumer = snapshot.module_for_display_path(&consumer_path).expect("consumer module");
        let value = snapshot
            .static_constant(&StaticConstantId::new(consumer.clone(), "answer"))
            .and_then(|product| product.value())
            .expect("reduced answer");
        assert_eq!(snapshot.static_values().get(value).unwrap(), &StaticValueData::Int(StaticInt::Small(2)));
    }
}

#[test]
fn editing_consumer_revalidates_bodyless_enum_requirements_from_their_owner() {
    use std::sync::Arc;
    use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
    use telos_semantic::db::QueryKey;

    let root = tempfile::tempdir().expect("temporary semantic project");
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let provider = root.path().join("provider.telos");
    let consumer = root.path().join("consumer.telos");
    let choices = "export data Choice { Left(_ id: Int); Right(_ id: Int) }\nimpl Choice {\n  id -> Int\n  identifier -> Int = id\n}\n";
    let reader = |value| format!("from .provider import Choice\nclass Reader {{ read(_ item: Choice) -> Int {{ item.id + {value} }} }}\n");
    std::fs::write(&provider, choices).unwrap();
    std::fs::write(&consumer, reader(1)).unwrap();
    let overlay = |path: &std::path::Path, text: &str, revision| WorkspaceSourceBatchMutation::SetOverlay {
        source: SourceLocation {
            source_id: SourceId(path.to_string_lossy().into()),
            display_path: path.to_path_buf(),
        },
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let mut retained = SemanticWorkspaceSession::new();
    let initial = retained
        .apply_module_mutations([overlay(&provider, choices, 1), overlay(&consumer, &reader(1), 1)])
        .expect("initial analysis");
    assert!(!initial.snapshot.has_errors(), "{:?}", initial.snapshot.diagnostics);
    let warm = retained.apply_module_mutations([overlay(&consumer, &reader(2), 2)]).expect("edited analysis");
    let mut fresh = SemanticWorkspaceSession::new();
    let cold = fresh
        .apply_module_mutations([overlay(&provider, choices, 1), overlay(&consumer, &reader(2), 2)])
        .expect("cold analysis");
    for (session, snapshot) in [(&retained, &warm.snapshot), (&fresh, &cold.snapshot)] {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let module = snapshot.module_for_display_path(&provider).expect("provider module");
        let getter = getter_callable(module, "Choice", "id");
        assert!(snapshot.callable_definitions.get(&getter).is_none());
        let owner = QueryKey::EnumRequirements(DeclarationId::new(module.clone(), "Choice".into()));
        let contract = QueryKey::CallableDeclarationContract(getter.clone());
        let signature = QueryKey::CallableSignature(getter);
        let db = session.db();
        for key in [&owner, &contract, &signature] {
            assert!(db.is_current(key), "{key:?}");
        }
        for (key, dependency) in [(&contract, &owner), (&signature, &contract), (&signature, &owner)] {
            let fingerprint = db.dependency_fingerprint(dependency).expect("current dependency");
            assert!(
                db.index()
                    .dependencies_of(key)
                    .unwrap()
                    .iter()
                    .any(|edge| { &edge.dependency == dependency && edge.observed_fingerprint == fingerprint }),
                "missing edge from {key:?} to {dependency:?}"
            );
        }
    }
}

#[test]
fn associated_data_type_alias_selects_nominal_not_case_value() {
    use telos_semantic::identity::{AssociatedStaticDomainDeclarationId, StaticDomainDeclarationId, VariantId};

    let module = module();
    let before = "class Parser { data State { Start; Done } }\ntype Initial = Parser::State\n";
    let after = "class Parser { data State { Start; Done } }\ntype Initial = Parser::State::Start\n";
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), before, 1)).expect("initial analysis");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);
    let state = DeclarationId::new(module.clone(), "Parser::State".into());
    let alias = DeclarationId::new(module.clone(), "Initial".into());
    let start = VariantId::new(state.clone(), Selector::getter("Start").unwrap());
    let domain = StaticDomainDeclarationId::Associated(AssociatedStaticDomainDeclarationId::new(
        DeclarationId::new(module.clone(), "Parser".into()),
        "State",
    ));
    assert_eq!(
        first.snapshot.type_aliases.get(&alias).expect("nominal alias").form,
        first.snapshot.declarations.form(&state).expect("associated nominal form")
    );
    assert!(first.snapshot.enum_semantics.variant_info(&start).is_some());
    assert!(!first.snapshot.static_case_catalogs.contains_key(&domain));

    let updated = session.update(single_module_input(module.clone(), after, 2)).expect("updated analysis");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, after, 1))
        .expect("cold analysis");
    for snapshot in [&updated.snapshot, &cold.snapshot] {
        assert!(snapshot.has_errors(), "a bare case value is not a proper type");
        assert!(!snapshot.type_aliases.contains_key(&alias));
        assert!(snapshot.enum_semantics.variant_info(&start).is_some());
        assert!(!snapshot.static_case_catalogs.contains_key(&domain));
    }
    let codes = |snapshot: &telos_semantic::SemanticSnapshot| snapshot.all_diagnostics().map(|diagnostic| diagnostic.code).collect::<Vec<_>>();
    assert_eq!(codes(&updated.snapshot), codes(&cold.snapshot));
    assert!(first.snapshot.type_aliases.contains_key(&alias), "old snapshot retains the valid nominal alias");
}

#[test]
fn alias_and_type_member_signature_cycle_is_rejected_as_one_component() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let module = module();
    let source = "class Geometry {\n  type Wrap<T: Shape>: Shape\n}\ntype Shape = Geometry::Wrap<Shape>\n";
    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    let diagnostics = result.snapshot.diagnostics.get(&module).expect("module diagnostics");
    let cycles = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::TypeSignatureCycle)
        .collect::<Vec<_>>();
    assert_eq!(cycles.len(), 1, "one deterministic cycle diagnostic per component: {diagnostics:#?}");
    assert!(cycles[0].message.contains("Geometry"));
    assert!(cycles[0].message.contains("Shape"));
    assert!(!result.snapshot.type_aliases.contains_key(&DeclarationId::new(module.clone(), "Shape".into())));
    let member = telos_semantic::types::type_member::TypeMemberDeclarationId::new(
        DeclarationId::new(module, "Geometry".into()),
        telos_semantic::types::type_member::TypeMemberSelector::named("Wrap"),
    );
    assert!(!result.snapshot.type_member_declarations.contains_key(&member));
}

#[test]
fn associated_surface_rejects_type_member_collision_with_owner_behavior() {
    use telos_common::selector::SelectorBase;
    use telos_semantic::diagnostic::DiagnosticCode;

    let module = module();
    let source = "data Shape { Scalar }\nclass Geometry {\n  type Transform<S: Shape>: Shape\n  Transform() -> Int { 1 }\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    let owner = DeclarationId::new(module.clone(), "Geometry".into());
    let surface = result.snapshot.associated_surfaces.surfaces.get(&owner).expect("published owner surface");
    assert!(!surface.families.contains_key(&SelectorBase::Named("Transform".into())));
    assert!(
        result.snapshot.diagnostics.get(&module).is_some_and(|diagnostics| diagnostics
            .iter()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::EnumFamilyCategoryConflict })),
        "expected same-owner type-member collision diagnostic: {:?}",
        result.snapshot.diagnostics
    );
}

#[test]
fn associated_collision_introduction_and_removal_refresh_incrementally_with_cold_parity() {
    use telos_common::selector::SelectorBase;
    use telos_semantic::diagnostic::DiagnosticCode;

    let module = module();
    let source_a = "data Shape { Scalar }\nclass Geometry {\n  type Transform<S: Shape>: Shape\n}\n";
    let source_b = "data Shape { Scalar }\nclass Geometry {\n  type Transform<S: Shape>: Shape\n  Transform() -> Int { 1 }\n}\n";
    let mut incremental = SemanticWorkspaceSession::new();
    let revision_a = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    let revision_b = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    let revision_c = incremental
        .update(single_module_input(module.clone(), source_a, 3))
        .expect("semantic test update should succeed");

    let owner = DeclarationId::new(module.clone(), "Geometry".into());
    let family_key = SelectorBase::Named("Transform".into());
    assert!(revision_a.snapshot.associated_surfaces.surfaces[&owner].families.contains_key(&family_key));
    assert!(!revision_b.snapshot.associated_surfaces.surfaces[&owner].families.contains_key(&family_key));
    assert!(revision_c.snapshot.associated_surfaces.surfaces[&owner].families.contains_key(&family_key));

    let codes = |result: &telos_semantic::session::SemanticWorkspacePublication| {
        result
            .snapshot
            .diagnostics
            .get(&module)
            .into_iter()
            .flat_map(|diagnostics| diagnostics.iter())
            .map(|diagnostic| (diagnostic.code, diagnostic.message.clone(), diagnostic.primary_range))
            .collect::<Vec<_>>()
    };
    assert!(
        codes(&revision_b)
            .iter()
            .any(|(code, _, _)| *code == DiagnosticCode::EnumFamilyCategoryConflict)
    );
    let mut cold_b = SemanticWorkspaceSession::new();
    let cold_b = cold_b
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    assert_eq!(codes(&revision_b), codes(&cold_b), "collision diagnostics should match cold analysis");

    let mut cold_c = SemanticWorkspaceSession::new();
    let cold_c = cold_c
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert_eq!(codes(&revision_c), codes(&cold_c), "collision removal should match cold analysis");
    assert!(codes(&revision_c).is_empty());
}

#[test]
fn canonical_duplicate_type_member_selectors_are_not_published() {
    use telos_common::selector::SelectorBase;
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

    let module = module();
    let source = "class Geometry {\n  type At<I: Int>: Type\n  type [I: Int]: Type\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    let owner = DeclarationId::new(module.clone(), "Geometry".into());
    let member_id = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::Subscript);
    assert!(!result.snapshot.type_member_declarations.contains_key(&member_id));
    let surface = result.snapshot.associated_surfaces.surfaces.get(&owner).expect("published Geometry surface");
    assert!(!surface.families.contains_key(&SelectorBase::Subscript));
}

#[test]
fn named_at_and_subscript_have_one_canonical_source_selector_identity() {
    use telos_ast::ast::{ClassMember, Statement};
    use telos_semantic::types::type_member::TypeMemberSelector;

    let parsed = telos_ast::parse("class Named { type At<I: Int>: Type }\nclass Indexed { type [I: Int]: Type }\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    let selectors: Vec<_> = parsed
        .program
        .statements
        .iter()
        .filter_map(|statement| {
            let Statement::Class(class) = statement else { return None };
            class.members.iter().find_map(|member| match member {
                ClassMember::TypeMember(member) => Some(TypeMemberSelector::from_syntax(&member.selector)),
                _ => None,
            })
        })
        .collect();
    assert_eq!(selectors, vec![TypeMemberSelector::Subscript, TypeMemberSelector::Subscript]);
}

#[test]
fn wrong_user_static_domain_argument_is_rejected() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let module = module();
    let source = "const data Shape { Scalar }\ndata Tensor<S: Shape>()\ntype Bad = Tensor<Int>\n";
    let mut session = SemanticWorkspaceSession::new();
    let result = session
        .update(single_module_input(module, source, 1))
        .expect("semantic test update should succeed");
    assert!(result.snapshot.has_errors(), "mismatched Shape argument should be rejected");
    assert!(
        result
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::ApplicationArgumentKindMismatch),
        "expected a domain mismatch diagnostic: {:?}",
        result.snapshot.diagnostics
    );
}

#[test]
fn associated_data_case_edit_invalidates_and_matches_cold_analysis() {
    let module = module();
    let source_a = "data Packet(bytes: Int)\nimpl Packet { data State { Unread; Parsed } }\nclass Geometry { type Keep<T: Type>: Type }\n";
    let source_b = "data Packet(bytes: Int)\nimpl Packet { data State { Unread; Ready } }\nclass Geometry { type Keep<T: Type>: Type }\n";
    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental.update(single_module_input(module.clone(), source_a, 1)).expect("initial analysis");
    assert!(!first.snapshot.has_errors(), "initial diagnostics: {:?}", first.snapshot.diagnostics);
    let packet = DeclarationId::new(module.clone(), "Packet".into());
    let state = DeclarationId::new(module.clone(), "Packet::State".into());
    let first_state = first.snapshot.enum_semantics.enum_info(&state).expect("initial associated data");
    let geometry = DeclarationId::new(module.clone(), "Geometry".into());
    let keep =
        telos_semantic::types::type_member::TypeMemberDeclarationId::new(geometry, telos_semantic::types::type_member::TypeMemberSelector::named("Keep"));
    let first_keep = first.snapshot.type_member_declarations.get(&keep).expect("unrelated Keep product");

    let updated = incremental.update(single_module_input(module.clone(), source_b, 2)).expect("updated analysis");
    assert!(!updated.snapshot.has_errors(), "updated diagnostics: {:?}", updated.snapshot.diagnostics);
    let updated_state = updated.snapshot.enum_semantics.enum_info(&state).expect("updated associated data");
    assert_ne!(first_state.variants, updated_state.variants, "case rename changes published variants");
    let parsed = telos_semantic::identity::VariantId::new(state.clone(), Selector::getter("Parsed").unwrap());
    let ready = telos_semantic::identity::VariantId::new(state.clone(), Selector::getter("Ready").unwrap());
    assert!(first.snapshot.enum_semantics.variant_info(&parsed).is_some());
    assert!(updated.snapshot.enum_semantics.variant_info(&parsed).is_none());
    assert!(updated.snapshot.enum_semantics.variant_info(&ready).is_some());
    assert!(first.snapshot.enum_semantics.variant_info(&ready).is_none());
    assert_ne!(
        first.snapshot.associated_surfaces.surfaces.get(&state),
        updated.snapshot.associated_surfaces.surfaces.get(&state)
    );
    assert_eq!(
        first_keep.signature,
        updated.snapshot.type_member_declarations.get(&keep).expect("Keep product").signature
    );

    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, source_b, 1))
        .expect("cold analysis");
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);
    assert_eq!(
        updated_state.variants,
        cold.snapshot.enum_semantics.enum_info(&state).expect("cold associated data").variants
    );
    assert_eq!(
        updated.snapshot.associated_surfaces.surfaces.get(&packet),
        cold.snapshot.associated_surfaces.surfaces.get(&packet)
    );
    assert_eq!(
        updated.snapshot.associated_surfaces.surfaces.get(&state),
        cold.snapshot.associated_surfaces.surfaces.get(&state)
    );
}

#[test]
fn associated_data_payload_edit_invalidates_and_matches_cold_analysis() {
    assert_associated_data_payload_edit(
        "Parser",
        "class Parser { data State { Value(_ shape: Shape); Stay(_ shape: Shape) } }",
        "class Parser { data State { Value(_ shape: Other); Stay(_ shape: Shape) } }",
        true,
    );
}

fn assert_associated_data_payload_edit(owner: &str, before: &str, after: &str, has_sibling: bool) {
    use telos_common::selector::SelectorSlot;
    use telos_semantic::identity::{AssociatedStaticDomainDeclarationId, StaticDomainDeclarationId, VariantId};

    let module = module();
    let prefix = "data Shape { Scalar }\ndata Other { Point }\n";
    let source_a = format!("{prefix}{before}\n");
    let source_b = format!("{prefix}{after}\n");
    let parent = DeclarationId::new(module.clone(), owner.into());
    let state = DeclarationId::new(module.clone(), format!("{owner}::State").into());
    let shape = DeclarationId::new(module.clone(), "Shape".into());
    let other = DeclarationId::new(module.clone(), "Other".into());
    let value = VariantId::new(state.clone(), Selector::method("Value", [SelectorSlot::Positional]).unwrap());
    let stay = VariantId::new(state.clone(), Selector::method("Stay", [SelectorSlot::Positional]).unwrap());
    let obsolete_domain = StaticDomainDeclarationId::Associated(AssociatedStaticDomainDeclarationId::new(parent.clone(), "State"));

    let mut incremental = SemanticWorkspaceSession::new();
    let initial = incremental.update(single_module_input(module.clone(), &source_a, 1)).expect("initial analysis");
    assert!(!initial.snapshot.has_errors(), "initial diagnostics: {:?}", initial.snapshot.diagnostics);
    let updated = incremental.update(single_module_input(module.clone(), &source_b, 2)).expect("updated analysis");
    assert!(!updated.snapshot.has_errors(), "updated diagnostics: {:?}", updated.snapshot.diagnostics);
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, &source_b, 1))
        .expect("cold analysis");
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);

    for (snapshot, expected) in [(&initial.snapshot, &shape), (&updated.snapshot, &other), (&cold.snapshot, &other)] {
        let info = snapshot.enum_semantics.enum_info(&state).expect("nominal associated data");
        assert!(info.variants.contains(&value));
        let signature = snapshot
            .enum_semantics
            .variant_info(&value)
            .expect("Value variant")
            .constructor
            .as_ref()
            .expect("Value constructor");
        assert_eq!(signature.parameters.len(), 1);
        let expected_type = snapshot.declarations.form(expected).expect("payload type");
        assert_eq!(signature.parameters[0].declared_type.canonical_type(), Some(expected_type));
        if has_sibling {
            let sibling = snapshot
                .enum_semantics
                .variant_info(&stay)
                .expect("Stay variant")
                .constructor
                .as_ref()
                .expect("Stay constructor");
            assert_eq!(sibling.parameters[0].declared_type.canonical_type(), snapshot.declarations.form(&shape));
        }
        assert!(!snapshot.static_case_catalogs.contains_key(&obsolete_domain));
    }
    // A payload edit changes constructor authority, not case membership.
    assert_eq!(
        initial.snapshot.associated_surfaces.surfaces.get(&state),
        updated.snapshot.associated_surfaces.surfaces.get(&state)
    );
    assert_eq!(
        updated.snapshot.associated_surfaces.surfaces.get(&state),
        cold.snapshot.associated_surfaces.surfaces.get(&state)
    );
    assert_eq!(
        initial.snapshot.associated_surfaces.surfaces.get(&parent),
        updated.snapshot.associated_surfaces.surfaces.get(&parent)
    );
}

#[test]
fn associated_data_payload_tracks_generic_owner_kind_edit_with_cold_parity() {
    use telos_common::selector::SelectorSlot;
    use telos_semantic::identity::{AssociatedStaticDomainDeclarationId, StaticDomainDeclarationId, VariantId};
    use telos_semantic::types::id::KindId;

    let module = module();
    let before = "class Container<F: Type -> Type> { data State { Box(_ value: F<Int>) } }\n";
    let after = "class Container<F: Type> { data State { Box(_ value: F) } }\n";
    let owner = DeclarationId::new(module.clone(), "Container".into());
    let state = DeclarationId::new(module.clone(), "Container::State".into());
    let case = VariantId::new(state.clone(), Selector::method("Box", [SelectorSlot::Positional]).unwrap());
    let domain = StaticDomainDeclarationId::Associated(AssociatedStaticDomainDeclarationId::new(owner.clone(), "State"));

    let mut incremental = SemanticWorkspaceSession::new();
    let initial = incremental.update(single_module_input(module.clone(), before, 1)).expect("initial analysis");
    let updated = incremental.update(single_module_input(module.clone(), after, 2)).expect("updated analysis");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, after, 1))
        .expect("cold analysis");

    let mut parameters = Vec::new();
    let mut payloads = Vec::new();
    for (snapshot, higher_kinded) in [(&initial.snapshot, true), (&updated.snapshot, false), (&cold.snapshot, false)] {
        assert!(!snapshot.has_errors(), "diagnostics: {:?}", snapshot.diagnostics);
        let outer = snapshot.declarations.generic_signature(&owner).expect("enclosing signature");
        let nested = snapshot.declarations.generic_signature(&state).expect("captured signature");
        assert_eq!(nested, outer, "the associated data captures the same checked binder identities");
        let parameter = nested.parameters[0];
        assert_eq!(snapshot.store.type_parameter(parameter).kind != KindId::TYPE, higher_kinded);
        let info = snapshot.enum_semantics.enum_info(&state).expect("associated enum");
        assert_eq!(info.generic_signature.as_ref(), Some(nested));
        let constructor = snapshot
            .enum_semantics
            .variant_info(&case)
            .expect("Box variant")
            .constructor
            .as_ref()
            .expect("Box constructor");
        let payload = constructor.parameters[0].declared_type.canonical_type().expect("checked payload");
        assert_eq!(snapshot.store.kind_of(payload), KindId::TYPE);
        if !higher_kinded {
            let mut store = (*snapshot.store).clone();
            assert_eq!(payload, store.parameter_form(parameter));
        }
        assert!(!snapshot.static_case_catalogs.contains_key(&domain));
        parameters.push(parameter);
        payloads.push(snapshot.store.format_type(payload));
    }
    assert_ne!(parameters[0], parameters[1], "a binder kind edit versions its identity");
    assert_ne!(initial.snapshot.declarations.form(&state), updated.snapshot.declarations.form(&state));
    assert_ne!(payloads[0], payloads[1]);
    assert_eq!(payloads[1], payloads[2], "incremental and cold payloads have the same denotation");
    assert_eq!(initial.snapshot.declarations.generic_signature(&state).unwrap().parameters[0], parameters[0]);
}

#[test]
fn associated_data_value_parameter_is_not_a_payload_type() {
    use telos_common::selector::SelectorSlot;
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::VariantId;

    let module = module();
    let owner = DeclarationId::new(module.clone(), "Container".into());
    let state = DeclarationId::new(module.clone(), "Container::State".into());
    let shape = DeclarationId::new(module.clone(), "Shape".into());
    let case = VariantId::new(state.clone(), Selector::method("Box", [SelectorSlot::Positional]).unwrap());
    let invalid = "const data Shape { Scalar }\nclass Container<S: Shape> { data State { Box(_ value: S) } }\n";
    let repaired = "const data Shape { Scalar }\nclass Container<S: Shape> { data State { Box(_ value: Shape) } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let initial = session.update(single_module_input(module.clone(), invalid, 1)).expect("invalid analysis");
    assert!(
        initial
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::KindExpectedType && diagnostic.message.contains("static value parameter") }),
        "a value classified by Shape cannot be used as a proper payload type: {:?}",
        initial.snapshot.diagnostics
    );
    let updated = session.update(single_module_input(module.clone(), repaired, 2)).expect("repaired analysis");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, repaired, 1))
        .expect("cold analysis");

    for snapshot in [&updated.snapshot, &cold.snapshot] {
        assert!(!snapshot.has_errors(), "the value binder itself is legal: {:?}", snapshot.diagnostics);
        let shape_form = snapshot.declarations.form(&shape).expect("Shape form");
        let signature = snapshot.declarations.generic_signature(&owner).expect("owner signature");
        assert_eq!(snapshot.store.type_parameter(signature.parameters[0]).value_classifier, Some(shape_form));
        let variant = snapshot.enum_semantics.variant_info(&case).expect("Box case");
        let constructor = variant.constructor.as_ref().expect("Box constructor");
        assert_eq!(constructor.parameters[0].declared_type.canonical_type(), Some(shape_form));
    }
    assert!(initial.snapshot.has_errors(), "retained snapshot preserves the invalid revision");
}

#[test]
fn associated_data_value_parameter_is_not_a_tuple_element_type() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let module = module();
    let source = "const data Shape { Scalar }\nclass Container<S: Shape> { data State { Box(_ value: (S, Int)) } }\n";
    let result = SemanticWorkspaceSession::new()
        .update(single_module_input(module, source, 1))
        .expect("semantic analysis");
    assert!(
        result
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::KindExpectedType && diagnostic.message.contains("tuple element must be a proper type") }),
        "structural type construction must not conceal a value parameter: {:?}",
        result.snapshot.diagnostics
    );
}

#[test]
fn inherent_impl_data_payload_edit_invalidates_and_matches_cold_analysis() {
    assert_associated_data_payload_edit(
        "Packet",
        "data Packet(bytes: Int)\nimpl Packet { data State { Value(_ shape: Shape) } }",
        "data Packet(bytes: Int)\nimpl Packet { data State { Value(_ shape: Other) } }",
        false,
    );
}

#[test]
fn test_incremental_tuple_at_edit_matches_cold_session() {
    let module = module();
    let source_a = r#"
class Worker {
  first_element -> (Int, String)[0] {
    42
  }
}
"#;
    let source_b = r#"
class Worker {
  first_element -> (Int, String)[1] {
    "hello"
  }
}
"#;

    // 1. Initial incremental run
    let mut incremental = SemanticWorkspaceSession::new();
    let res_a = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!res_a.snapshot.has_errors(), "diagnostics: {:?}", res_a.snapshot.diagnostics);

    let callable = getter_callable(&module, "Worker", "first_element");
    let sig_a = res_a.snapshot.callable_signatures.get(&callable).expect("Worker.first_element signature A");
    let ret_a = sig_a.declared_return.canonical_type().expect("ret A");
    assert_eq!(res_a.snapshot.store.format_type(ret_a), "Int");

    // 2. Incremental update
    let res_b_inc = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!res_b_inc.snapshot.has_errors(), "diagnostics B inc: {:?}", res_b_inc.snapshot.diagnostics);
    let sig_b_inc = res_b_inc
        .snapshot
        .callable_signatures
        .get(&callable)
        .expect("Worker.first_element signature B inc");
    let ret_b_inc = sig_b_inc.declared_return.canonical_type().expect("ret B inc");
    assert_eq!(res_b_inc.snapshot.store.format_type(ret_b_inc), "String");

    // 3. Cold run on source_b
    let mut cold = SemanticWorkspaceSession::new();
    let res_b_cold = cold
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    assert!(!res_b_cold.snapshot.has_errors(), "diagnostics B cold: {:?}", res_b_cold.snapshot.diagnostics);
    let sig_b_cold = res_b_cold
        .snapshot
        .callable_signatures
        .get(&callable)
        .expect("Worker.first_element signature B cold");
    let ret_b_cold = sig_b_cold.declared_return.canonical_type().expect("ret B cold");

    // 4. Parity assertion: semantic type format and diagnostics match
    assert_eq!(
        res_b_inc.snapshot.store.format_type(ret_b_inc),
        res_b_cold.snapshot.store.format_type(ret_b_cold),
        "Incremental and cold return types must have identical formatted types"
    );
    assert_eq!(
        res_b_inc.snapshot.has_errors(),
        res_b_cold.snapshot.has_errors(),
        "Diagnostic error presence must match"
    );
}

#[test]
fn test_incremental_tuple_map_edit_matches_cold_session() {
    let module = module();
    let source_a = r#"
class Transformer {
  mapped_tuple -> (Int, name: String)::Map<List> {
    ([1, 2], name: ["a", "b"])
  }
}
"#;
    let source_b = r#"
class Transformer {
  mapped_tuple -> (Int, name: String)::Map<Option> {
    (Some(1), name: Some("a"))
  }
}
"#;

    // 1. Initial incremental run
    let mut incremental = SemanticWorkspaceSession::new();
    let res_a = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!res_a.snapshot.has_errors(), "diagnostics A: {:?}", res_a.snapshot.diagnostics);

    // 2. Incremental update
    let res_b_inc = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!res_b_inc.snapshot.has_errors(), "diagnostics B inc: {:?}", res_b_inc.snapshot.diagnostics);

    // 3. Cold run
    let mut cold = SemanticWorkspaceSession::new();
    let res_b_cold = cold
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    assert!(!res_b_cold.snapshot.has_errors(), "diagnostics B cold: {:?}", res_b_cold.snapshot.diagnostics);

    let callable = getter_callable(&module, "Transformer", "mapped_tuple");
    let sig_inc = res_b_inc.snapshot.callable_signatures.get(&callable).expect("sig inc");
    let sig_cold = res_b_cold.snapshot.callable_signatures.get(&callable).expect("sig cold");

    let ret_inc = sig_inc.declared_return.canonical_type().expect("ret inc");
    let ret_cold = sig_cold.declared_return.canonical_type().expect("ret cold");

    assert_eq!(
        res_b_inc.snapshot.store.format_type(ret_inc),
        res_b_cold.snapshot.store.format_type(ret_cold),
        "Incremental and cold mapped return types must match"
    );
    assert_eq!(res_b_inc.snapshot.store.format_type(ret_inc), "(Option<Int>, name: Option<String>)");
}

#[test]
fn stable_tuple_g3_nominal_inhabitance_edit_matches_cold_signature() {
    let module = module();
    let source =
        |payload| format!("data Payload(_ value: {payload})\nclass Probe {{\n  pick(_ x: (Int, *: Payload)::At<1>) -> (Int, *: Payload)::At<1> {{ x }}\n}}\n");
    let mut session = SemanticWorkspaceSession::new();
    let check = |snapshot: &telos_semantic::SemanticSnapshot, expected: &str| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let (_, signature) = snapshot
            .callable_signatures
            .iter()
            .find(|(id, _)| id.owner == DeclarationId::new(module.clone(), "Probe".into()) && id.selector.encode() == "pick(_)")
            .expect("checked pick signature");
        let result = signature.declared_return.canonical_type().unwrap();
        assert_eq!(snapshot.store.format_type(result), expected);
    };
    let before = session.update(single_module_input(module.clone(), &source("Int"), 1)).unwrap();
    check(&before.snapshot, "Payload");
    let updated = session.update(single_module_input(module.clone(), &source("Never"), 2)).unwrap();
    check(&updated.snapshot, "Never");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), &source("Never"), 1))
        .unwrap();
    check(&cold.snapshot, "Never");
}

#[test]
fn stable_tuple_g3_published_nominal_inhabitance_edit_matches_cold() {
    use telos_semantic::types::ProjectionNormalizationResult;
    let module = module();
    let source =
        |payload| format!("data Payload(_ value: {payload})\nclass Probe {{\n  pick(_ x: (Int, *: Payload)::At<1>) -> (Int, *: Payload)::At<1> {{ x }}\n}}\n");
    let mut session = SemanticWorkspaceSession::new();
    let check = |snapshot: &telos_semantic::SemanticSnapshot, expected: &str| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let (_, signature) = snapshot
            .callable_signatures
            .iter()
            .find(|(id, _)| id.owner == DeclarationId::new(module.clone(), "Probe".into()) && id.selector.encode() == "pick(_)")
            .expect("checked pick signature");
        let result = signature.declared_return.canonical_type().unwrap();
        let ProjectionNormalizationResult::Normalized(result) = snapshot.normalize_projection_type(result) else {
            panic!("published snapshot must normalize nominal inhabitance");
        };
        assert_eq!(snapshot.store.format_type(result), expected);
    };
    let before = session.update(single_module_input(module.clone(), &source("Int"), 1)).unwrap();
    check(&before.snapshot, "Payload");
    let updated = session.update(single_module_input(module.clone(), &source("Never"), 2)).unwrap();
    check(&updated.snapshot, "Never");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), &source("Never"), 1))
        .unwrap();
    check(&cold.snapshot, "Never");
}

#[test]
fn stable_tuple_g3_cross_module_transitive_inhabitance_replays_exact_owners() {
    use std::sync::Arc;
    use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
    use telos_semantic::db::QueryKey;

    let root = tempfile::tempdir().expect("temporary semantic project");
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");
    // Reverse source order: a product's nominal references require shells,
    // not early inhabitation of its payload.
    let provider = |payload| format!("data Outer(_ inner: Inner)\ndata Inner(_ value: {payload})\nexport Outer\n");
    let consumer = "from .provider import Outer\nclass Probe {\n  pick(_ x: (Int, *: Outer)::At<1>) -> (Int, *: Outer)::At<1> { x }\n}\n";
    std::fs::write(&provider_path, provider("Int")).unwrap();
    std::fs::write(&consumer_path, consumer).unwrap();
    let overlay = |path: &std::path::Path, text: &str, revision| WorkspaceSourceBatchMutation::SetOverlay {
        source: SourceLocation {
            source_id: SourceId(path.to_string_lossy().into()),
            display_path: path.to_path_buf(),
        },
        text: Arc::from(text),
        revision: SourceRevision(revision),
        recovered_program: None,
    };
    let check = |session: &SemanticWorkspaceSession, snapshot: &telos_semantic::SemanticSnapshot, expected: &str| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let consumer = snapshot.module_for_display_path(&consumer_path).expect("consumer module");
        let provider = snapshot.module_for_display_path(&provider_path).expect("provider module");
        let (callable, signature) = snapshot
            .callable_signatures
            .iter()
            .find(|(id, _)| id.owner == DeclarationId::new(consumer.clone(), "Probe".into()) && id.selector.encode() == "pick(_)")
            .expect("checked pick signature");
        assert_eq!(snapshot.store.format_type(signature.declared_return.canonical_type().unwrap()), expected);
        let key = QueryKey::CallableDeclarationContract(callable.clone());
        let edges = session.db().index().dependencies_of(&key).expect("contract dependencies");
        for owner in ["Outer", "Inner"] {
            let dependency = QueryKey::DataDeclaration(DeclarationId::new(provider.clone(), owner.into()));
            let fingerprint = session.db().dependency_fingerprint(&dependency).expect("current data owner");
            assert!(
                edges
                    .iter()
                    .any(|edge| edge.dependency == dependency && edge.observed_fingerprint == fingerprint),
                "missing exact edge {dependency:?}"
            );
        }
    };
    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .apply_module_mutations([overlay(&provider_path, &provider("Int"), 1), overlay(&consumer_path, consumer, 1)])
        .unwrap();
    check(&session, &initial.snapshot, "Outer");
    for (revision, payload, expected) in [(2, "Never", "Never"), (3, "Int", "Outer")] {
        let warm = session.apply_module_mutations([overlay(&provider_path, &provider(payload), revision)]).unwrap();
        check(&session, &warm.snapshot, expected);
        let mut cold = SemanticWorkspaceSession::new();
        let result = cold
            .apply_module_mutations([overlay(&provider_path, &provider(payload), 1), overlay(&consumer_path, consumer, 1)])
            .unwrap();
        check(&cold, &result.snapshot, expected);
    }
    // The initial snapshot remains immutable after all subsequent revisions.
    let (_, initial_signature) = initial
        .snapshot
        .callable_signatures
        .iter()
        .find(|(id, _)| id.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "Probe") && id.selector.encode() == "pick(_)")
        .unwrap();
    assert_eq!(
        initial.snapshot.store.format_type(initial_signature.declared_return.canonical_type().unwrap()),
        "Outer"
    );
}
