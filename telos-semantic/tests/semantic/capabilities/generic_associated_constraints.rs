//! Tests for generic associated constraints, associated specialization elaboration, kind facts, and equality orientation.

use crate::semantic::support::Fixture;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::parameter::{GenericConstraint, TypeTerm};
use telos_semantic::types::store::TypeData;

#[test]
fn associated_specialization_elaborates_to_conforms_and_equivalent() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class Tools {
  Self.first<I, T>(_ iterator: I) -> Option<T>
    where I |= Iter<Item = T>
  {
    nil
  }
}
"#,
    );

    let first = fixture.callable("Tools", "first", DispatchSide::Class);
    let first_sig = fixture.analysis.snapshot.callable_signatures.get(&first.callable).expect("first signature");
    let generics = first_sig.generics.as_ref().expect("generics");

    assert_eq!(generics.parameters.len(), 2);
    let i_param = generics.parameters[0];
    let t_param = generics.parameters[1];
    let iter_trait = fixture.decl("Iter");

    // We expect: Conforms(I, Iterator) and Equivalent(<I as Iterator>::Item, T)
    let mut has_conforms = false;
    let mut has_equivalent = false;

    for constraint in generics.constraints.iter() {
        match constraint {
            GenericConstraint::Conforms { subject, trait_ref } => {
                assert!(
                    matches!(subject, TypeTerm::Canonical(ty) if matches!(fixture.analysis.snapshot.store.get(*ty), TypeData::Parameter(p) if *p == i_param))
                );
                assert_eq!(trait_ref.declaration, iter_trait);
                has_conforms = true;
            }
            GenericConstraint::Equivalent { left, right } => {
                // One side should be projection <I as Iterator>::Item, the other side should be T
                let check_term = |term: &TypeTerm| -> (&str, bool) {
                    match term {
                        TypeTerm::Canonical(ty) => match fixture.analysis.snapshot.store.get(*ty) {
                            TypeData::AssociatedProjection(proj) => {
                                assert_eq!(proj.trait_ref.declaration, iter_trait);
                                ("proj", true)
                            }
                            TypeData::Parameter(p) if *p == t_param => ("t", true),
                            other => panic!("unexpected term data: {:?}", other),
                        },
                        _ => panic!("unexpected non-canonical term"),
                    }
                };
                let (l_kind, _) = check_term(left);
                let (r_kind, _) = check_term(right);
                assert_ne!(l_kind, r_kind);
                has_equivalent = true;
            }
            other => panic!("unexpected constraint: {:?}", other),
        }
    }

    assert!(has_conforms, "Expected Conforms(I, Iter)");
    assert!(has_equivalent, "Expected Equivalent(<I as Iter>::Item, T)");
}

#[test]
fn where_clause_kind_fact_unifies_with_generic_parameter() {
    let fixture = Fixture::new(
        r#"
class Container<F: Type -> Type>
{
}
"#,
    );

    let container_decl = fixture.decl("Container");
    let container_info = fixture.analysis.snapshot.declarations.get(&container_decl).expect("container declaration");
    let generics = container_info.generic_signature.as_ref().expect("generics");
    assert_eq!(generics.parameters.len(), 1);
    let f_param_id = generics.parameters[0];
    let f_param = fixture.analysis.snapshot.store.type_parameter(f_param_id);
    assert_eq!(fixture.analysis.snapshot.store.format_kind(f_param.kind), "(Type) -> Type");
}

#[test]
fn canonical_equality_orientation_is_symmetric() {
    let fixture_1 = Fixture::new(
        r#"
class Probe {
  Self.run<A, B>(_ a: A, _ b: B) -> A
    where A == B
  {
    a
  }
}
"#,
    );

    let fixture_2 = Fixture::new(
        r#"
class Probe {
  Self.run<A, B>(_ a: A, _ b: B) -> A
    where B == A
  {
    a
  }
}
"#,
    );

    let run_1 = fixture_1.callable("Probe", "run", DispatchSide::Class);
    let sig_1 = fixture_1.analysis.snapshot.callable_signatures.get(&run_1.callable).expect("sig 1");
    let generics_1 = sig_1.generics.as_ref().expect("generics 1");

    let run_2 = fixture_2.callable("Probe", "run", DispatchSide::Class);
    let sig_2 = fixture_2.analysis.snapshot.callable_signatures.get(&run_2.callable).expect("sig 2");
    let generics_2 = sig_2.generics.as_ref().expect("generics 2");

    assert_eq!(generics_1.constraints.len(), 1);
    assert_eq!(generics_2.constraints.len(), 1);

    // Compare parameter identities within each store. TypeIds are store-local.
    let operands = |fixture: &Fixture, generics: &telos_semantic::types::parameter::GenericSignature| {
        let GenericConstraint::Equivalent { left, right } = &generics.constraints[0] else {
            panic!("Expected Equivalent constraint");
        };
        let index = |term: &TypeTerm| match term {
            TypeTerm::Canonical(ty) => match fixture.analysis.snapshot.store.get(*ty) {
                TypeData::Parameter(parameter) => generics.parameters.iter().position(|p| p == parameter).expect("bound parameter"),
                other => panic!("expected parameter, got {other:?}"),
            },
            other => panic!("expected canonical term, got {other:?}"),
        };
        let mut indices = [index(left), index(right)];
        indices.sort();
        indices
    };
    assert_eq!(operands(&fixture_1, generics_1), [0, 1]);
    assert_eq!(operands(&fixture_2, generics_2), [0, 1]);
}

#[test]
fn generic_evidence_environment_tracks_equivalences_and_refinements() {
    use telos_semantic::generic_evidence::{GenericEquivalenceProof, GenericEvidenceEnvironment};
    use telos_semantic::traits::{AssociatedTypeRequirementId, TraitRef};
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};

    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class Tools {
  Self.first<I, T>(_ iterator: I) -> Option<T>
    where I |= Iter<Item = T>
  {
    nil
  }
}
"#,
    );

    let first = fixture.callable("Tools", "first", DispatchSide::Class);
    let first_sig = fixture.analysis.snapshot.callable_signatures.get(&first.callable).expect("first signature");
    let generics = first_sig.generics.as_ref().expect("generics");

    let env = GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &fixture.analysis.snapshot.trait_surfaces)
        .expect("valid evidence env");

    let i_param = generics.parameters[0];
    let t_param = generics.parameters[1];
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let i_ty = store.parameter_form(i_param);
    let t_ty = store.parameter_form(t_param);
    let iter_trait = fixture.decl("Iter");
    let trait_ref = TraitRef::new(iter_trait.clone(), vec![].into_boxed_slice());
    let req_id = AssociatedTypeRequirementId::new(iter_trait, 0);

    let proj_ty = store.associated_projection(i_ty, trait_ref.clone(), req_id);

    let proj_term = TypeTerm::Canonical(proj_ty);
    let t_term = TypeTerm::Canonical(t_ty);

    assert_eq!(env.are_equivalent(&proj_term, &t_term), GenericEquivalenceProof::Proven);
    assert_eq!(env.unique_refinement(&proj_term), Some(&t_term));

    // Test normalize_type in Generic mode
    let mut budget = QueryBudget::new(100);
    let cancel = CancellationToken::new();
    let mut context = ProjectionNormalizationContext::new(
        ProjectionNormalizationMode::Generic {
            evidence: &env,
            conformance_index: Some(&fixture.analysis.snapshot.conformance_index),
            witness_plans: Some(&fixture.analysis.snapshot.conformance_witness_plans),
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: None,
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: &*fixture.analysis.snapshot.hierarchy,
        },
        &mut budget,
        &cancel,
    );

    let norm_res = normalize_type(&mut store, proj_ty, &mut context);
    assert_eq!(norm_res, ProjectionNormalizationResult::Normalized(t_ty));
}

#[test]
fn contextual_projection_in_method_signature_forms_with_generic_evidence() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class Tools {
  Self.copy<I>(_ iterator: I, _ value: I::Item) -> I::Item
    where I |= Iter
  {
    value
  }
}
"#,
    );

    let copy = fixture.callable("Tools", "copy", DispatchSide::Class);
    let copy_sig = fixture.analysis.snapshot.callable_signatures.get(&copy.callable).expect("copy signature");
    assert_eq!(copy_sig.parameters.len(), 2);

    let val_ty = copy_sig.parameters[1].declared_type.to_knowledge().ty().expect("value type");
    let ret_ty = copy_sig.declared_return.to_knowledge().ty().expect("return type");

    assert_eq!(val_ty, ret_ty);
    match fixture.analysis.snapshot.store.get(val_ty) {
        TypeData::AssociatedProjection(proj) => {
            assert_eq!(proj.trait_ref.declaration, fixture.decl("Iter"));
        }
        other => panic!("expected AssociatedProjection, got {:?}", other),
    }
}

#[test]
fn owner_and_method_evidence_compose_for_projection() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class Pipeline<I>
  where I |= Iter
{
  @instance
  transform<U>(_ value: I::Item, _ mapper: (I::Item) -> U) -> U {
    mapper(value)
  }
}
"#,
    );

    let transform = fixture.callable("Pipeline", "transform", DispatchSide::Instance);
    let transform_sig = fixture
        .analysis
        .snapshot
        .callable_signatures
        .get(&transform.callable)
        .expect("transform signature");
    assert_eq!(transform_sig.parameters.len(), 2);

    let val_ty = transform_sig.parameters[0].declared_type.to_knowledge().ty().expect("value type");
    match fixture.analysis.snapshot.store.get(val_ty) {
        TypeData::AssociatedProjection(proj) => {
            assert_eq!(proj.trait_ref.declaration, fixture.decl("Iter"));
        }
        other => panic!("expected AssociatedProjection, got {:?}", other),
    }
}

#[test]
fn infer_generic_method_call_with_associated_specialization() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class User {}

class UserIter {}

impl Iter for UserIter {
  type Item = User
}

class Tools {
  Self.first<I, T>(_ iter: I) -> Option<T>
    where I |= Iter<Item = T>
  {
    None
  }

  Self.testCall() -> Unit {
    let it = UserIter()
    let res = Tools.first(it)
  }
}
"#,
    );

    let diags = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diags.is_empty(), "expected 0 diagnostics, got: {:?}", diags);
}

#[test]
fn projection_in_parameter_participates_in_inference() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class User {}

class UserIter {}

impl Iter for UserIter {
  type Item = User
}

class Tools {
  Self.consume<I>(_ iter: I, _ item: I::Item) -> I::Item
    where I |= Iter
  {
    item
  }

  Self.testCall() -> Unit {
    let it = UserIter()
    let u = User()
    let res = Tools.consume(it, u)
  }
}
"#,
    );

    let diags = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diags.is_empty(), "expected 0 diagnostics, got: {:?}", diags);
}

#[test]
fn unconstrained_projection_subject_does_not_reverse_search() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class User {}

class UserIter {}

impl Iter for UserIter {
  type Item = User
}

class Tools {
  Self.produce<I>(_ dummy: Int) -> I::Item
    where I |= Iter
  {
    User()
  }

  Self.testCall() -> Unit {
    let res = Tools.produce(42)
  }
}
"#,
    );

    let diags = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(!diags.is_empty(), "expected underconstrained diagnostic for unconstrained I");
}

#[test]
fn stable_metadata_roundtrips_associated_projections() {
    use telos_semantic::metadata::MetadataExporter;
    use telos_type_meta::header::MetadataProfile;
    use telos_type_meta::type_node::TypeNode;
    use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class Tools {
  Self.first<I, T>(_ iterator: I) -> Option<T>
    where I |= Iter<Item = T>
  {
    nil
  }
}
"#,
    );

    let exporter = MetadataExporter::new(
        &fixture.analysis.snapshot.store,
        None,
        Some(&fixture.analysis.snapshot.callable_signatures),
        None,
        MetadataProfile::RuntimePublic,
    );
    let bundle = exporter.build_bundle(&[]).expect("generic callable metadata");
    validate_metadata_bundle(&bundle, &ValidationLimits::default()).expect("valid metadata bundle");

    let has_associated_projection = bundle.types.iter().any(|entry| matches!(entry.form, TypeNode::AssociatedProjection { .. }));
    assert!(has_associated_projection, "bundle must contain an AssociatedProjection TypeNode");
}

#[test]
fn projection_equality_is_non_injective_for_type_member_projections() {
    let mut store = telos_semantic::types::store::TypeStore::new();
    let mod_id = telos_modules::ModuleId::universe_root();
    let decl_p = telos_modules::DeclarationId::new(mod_id.clone(), "P".into());
    let decl_q = telos_modules::DeclarationId::new(mod_id, "Q".into());
    let p = store.intern_type_parameter(
        telos_semantic::types::parameter::TypeParameterData::new(
            telos_semantic::types::parameter::TypeParameterOwner::Declaration(decl_p),
            0,
            "P",
            telos_semantic::KindId::COMPLETE_TYPE_PACK,
        )
        .with_mode(telos_semantic::types::parameter::GenericParameterMode::CompletePack),
    );
    let q = store.intern_type_parameter(
        telos_semantic::types::parameter::TypeParameterData::new(
            telos_semantic::types::parameter::TypeParameterOwner::Declaration(decl_q),
            0,
            "Q",
            telos_semantic::KindId::COMPLETE_TYPE_PACK,
        )
        .with_mode(telos_semantic::types::parameter::GenericParameterMode::CompletePack),
    );
    let p_ty = store.parameter_form(p);
    let q_ty = store.parameter_form(q);

    let p_pos = store.project_positionals(p_ty).unwrap();
    let q_pos = store.project_positionals(q_ty).unwrap();

    // In a solver or unification context, P.Positionals == Q.Positionals must NOT unify P and Q.
    assert_ne!(p_ty, q_ty);
    assert_ne!(p_pos, q_pos);
    assert_eq!(store.canonical_complete_pack_subject(p_pos, q_pos), None);
}

#[test]
fn canonical_complete_pack_subject_roundtrips_only_congruent_lanes() {
    let mut store = telos_semantic::types::store::TypeStore::new();
    let mod_id = telos_modules::ModuleId::universe_root();
    let decl_p = telos_modules::DeclarationId::new(mod_id.clone(), "P".into());
    let decl_q = telos_modules::DeclarationId::new(mod_id, "Q".into());
    let p = store.intern_type_parameter(
        telos_semantic::types::parameter::TypeParameterData::new(
            telos_semantic::types::parameter::TypeParameterOwner::Declaration(decl_p),
            0,
            "P",
            telos_semantic::KindId::COMPLETE_TYPE_PACK,
        )
        .with_mode(telos_semantic::types::parameter::GenericParameterMode::CompletePack),
    );
    let q = store.intern_type_parameter(
        telos_semantic::types::parameter::TypeParameterData::new(
            telos_semantic::types::parameter::TypeParameterOwner::Declaration(decl_q),
            0,
            "Q",
            telos_semantic::KindId::COMPLETE_TYPE_PACK,
        )
        .with_mode(telos_semantic::types::parameter::GenericParameterMode::CompletePack),
    );
    let p_ty = store.parameter_form(p);
    let q_ty = store.parameter_form(q);

    let p_pos = store.project_positionals(p_ty).unwrap();
    let p_lab = store.project_labeled(p_ty).unwrap();
    let q_lab = store.project_labeled(q_ty).unwrap();

    // Complete(Positionals(P), Labeled(P)) ≡ P
    assert_eq!(store.canonical_complete_pack_subject(p_pos, p_lab), Some(p_ty));

    // Complete(Positionals(P), Labeled(Q)) with P != Q must NOT collapse to P or Q
    assert_eq!(store.canonical_complete_pack_subject(p_pos, q_lab), None);
}

#[test]
fn match_impl_domain_head_matches_tuple_and_unit_against_tuple_from_packs() {
    let mut store = telos_semantic::types::store::TypeStore::new();
    let mod_id = telos_modules::ModuleId::universe_root();
    let impl_id = telos_semantic::identity::ImplId::new(mod_id.clone(), telos_semantic::identity::ImplLocalId(0));
    let es = store.intern_type_parameter(
        telos_semantic::types::parameter::TypeParameterData::new(
            telos_semantic::types::parameter::TypeParameterOwner::Impl(impl_id.clone()),
            0,
            "Es",
            telos_semantic::KindId::COMPLETE_TYPE_PACK,
        )
        .with_mode(telos_semantic::types::parameter::GenericParameterMode::CompletePack),
    );
    let es_ty = store.parameter_form(es);
    let es_pos = store.project_positionals(es_ty).unwrap();
    let es_lab = store.project_labeled(es_ty).unwrap();
    let tuple_head = store.tuple_from_packs(es_pos, es_lab).unwrap();

    let int_decl = telos_modules::DeclarationId::new(mod_id.clone(), "Int".into());
    let str_decl = telos_modules::DeclarationId::new(mod_id, "String".into());
    let int_ty = store.intern_with_kind(TypeData::Nominal { declaration: int_decl }, telos_semantic::KindId::TYPE);
    let str_ty = store.intern_with_kind(TypeData::Nominal { declaration: str_decl }, telos_semantic::KindId::TYPE);
    let concrete_tuple = store.tuple(Box::new([
        telos_semantic::types::store::TupleTypeElement::unlabeled(int_ty),
        telos_semantic::types::store::TupleTypeElement::unlabeled(str_ty),
    ]));
    let unit_ty = store.unit();

    let mut bindings_tuple = std::collections::HashMap::new();
    assert!(telos_semantic::impls::match_impl_domain_head(
        &mut store,
        tuple_head,
        concrete_tuple,
        &impl_id,
        &mut bindings_tuple
    ));
    assert_eq!(bindings_tuple.len(), 1);
    let bound_complete = bindings_tuple.get(&es).copied().unwrap();
    let expected_complete = store.project_complete(concrete_tuple).unwrap();
    assert_eq!(bound_complete, expected_complete);

    let mut bindings_unit = std::collections::HashMap::new();
    assert!(telos_semantic::impls::match_impl_domain_head(
        &mut store,
        tuple_head,
        unit_ty,
        &impl_id,
        &mut bindings_unit
    ));
    assert_eq!(bindings_unit.len(), 1);
    let bound_unit_complete = bindings_unit.get(&es).copied().unwrap();
    let expected_unit_complete = store.project_complete(unit_ty).unwrap();
    assert_eq!(bound_unit_complete, expected_unit_complete);
}

#[test]
fn deferred_projection_with_generic_substitution_normalizes_to_symbolic() {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::traits::{AssociatedTypeRequirementId, TraitRef};
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};

    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
}

class ListIter<T> {}

impl<T> Iter for ListIter<T> {
  type Item = T
}

class TestBox<T> {
  Self.testProj<I>(_ it: I, _ x: I::Item) -> I::Item
    where I |= Iter
  {
    x
  }
}
"#,
    );

    let diags = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diags.is_empty(), "expected 0 diagnostics, got: {:?}", diags);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mod_id = telos_modules::ModuleId::universe_root();
    let decl_t = telos_modules::DeclarationId::new(mod_id, "T".into());
    let t_param = store.intern_type_parameter(telos_semantic::types::parameter::TypeParameterData::new(
        telos_semantic::types::parameter::TypeParameterOwner::Declaration(decl_t),
        0,
        "T",
        telos_semantic::KindId::TYPE,
    ));
    let t_ty = store.parameter_form(t_param);
    let list_iter_decl = fixture.decl("ListIter");
    let list_iter_kind = fixture.analysis.snapshot.declarations.get(&list_iter_decl).unwrap().kind;
    let list_iter_nominal = store.intern_with_kind(TypeData::Nominal { declaration: list_iter_decl }, list_iter_kind);
    let applied_list_iter = store.apply_type_form(list_iter_nominal, &[t_ty]).unwrap();

    let iter_trait = fixture.decl("Iter");
    let trait_ref = TraitRef::new(iter_trait.clone(), vec![].into_boxed_slice());
    let req_id = AssociatedTypeRequirementId::new(iter_trait, 0);

    let proj_ty = store.associated_projection(applied_list_iter, trait_ref, req_id);

    let env = GenericEvidenceEnvironment::empty();
    let mut budget = QueryBudget::new(100);
    let cancel = CancellationToken::new();
    let mut context = ProjectionNormalizationContext::new(
        ProjectionNormalizationMode::Generic {
            evidence: &env,
            conformance_index: Some(&fixture.analysis.snapshot.conformance_index),
            witness_plans: Some(&fixture.analysis.snapshot.conformance_witness_plans),
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: None,
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: &*fixture.analysis.snapshot.hierarchy,
        },
        &mut budget,
        &cancel,
    );

    let norm_res = normalize_type(&mut store, proj_ty, &mut context);
    assert_eq!(norm_res, ProjectionNormalizationResult::Normalized(t_ty));
}

#[test]
fn exact_associated_binding_survives_a_concrete_generic_conformance_assumption() {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::traits::{AssociatedTypeRequirementId, TraitRef};
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::parameter::TypeParameterOwner;
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::store::TypeData;

    let fixture = Fixture::new(
        r#"
trait Iterate {
  type Item
}

class Item {}
class Iter<T> {}
class Owner {}

impl<T> Iterate for Iter<T> {
  type Item = T
}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let mut store = (*snapshot.store).clone();
    let iter_decl = fixture.decl("Iter");
    let iter_kind = snapshot.declarations.get(&iter_decl).expect("Iter declaration").kind;
    let iter_form = store.intern_with_kind(TypeData::Nominal { declaration: iter_decl }, iter_kind);
    let item_ty = store.nominal(fixture.decl("Item"));
    let iter_ty = store.apply_type_form(iter_form, &[item_ty]).expect("Iter<Item>");
    let trait_ref = TraitRef::new(fixture.decl("Iterate"), Vec::<telos_semantic::types::id::TypeId>::new().into_boxed_slice());
    let item_requirement = AssociatedTypeRequirementId::new(trait_ref.declaration.clone(), 0);
    let projection = store.associated_projection(iter_ty, trait_ref.clone(), item_requirement);
    let conformance = GenericConstraint::Conforms {
        subject: TypeTerm::Canonical(iter_ty),
        trait_ref,
    };
    let evidence =
        GenericEvidenceEnvironment::try_from_constraints(&[conformance], TypeParameterOwner::Declaration(fixture.decl("Owner")), &snapshot.trait_surfaces)
            .expect("generic evidence layout");
    let mut budget = QueryBudget::new(100);
    let cancel = CancellationToken::new();
    let mut context = ProjectionNormalizationContext::new(
        ProjectionNormalizationMode::Generic {
            evidence: &evidence,
            conformance_index: Some(&snapshot.conformance_index),
            witness_plans: Some(&snapshot.conformance_witness_plans),
            trait_surfaces: &snapshot.trait_surfaces,
            derived_rules: Some(&snapshot.derived_conformance_rules),
            declarations: &snapshot.declarations,
            hierarchy: &*snapshot.hierarchy,
        },
        &mut budget,
        &cancel,
    );

    assert_eq!(
        normalize_type(&mut store, projection, &mut context),
        ProjectionNormalizationResult::Normalized(item_ty)
    );
}

#[test]
fn trait_method_binders_do_not_become_associated_projection_trait_arguments() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
  chain<I, J>(_ first: I, _ second: J) -> ChainIter<I, J>
    where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item
}

class ChainIter<I, J> {
  init Self(_ first: I, _ second: J)
    where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item
  {}
}
"#,
    );

    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "diagnostics: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );

    let iterator = fixture.decl("Iter");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&iterator).expect("Iter surface");
    let chain = surface
        .members
        .values()
        .find(|member| member.signature.generics.is_some())
        .expect("generic chain member");
    let generics = chain.signature.generics.as_ref().expect("chain generics");
    let equivalent = generics
        .constraints
        .iter()
        .find_map(|constraint| match constraint {
            GenericConstraint::Equivalent { left, right } => Some((left, right)),
            _ => None,
        })
        .expect("associated equality");
    for term in [equivalent.0, equivalent.1] {
        let TypeTerm::Canonical(ty) = term else {
            panic!("associated equality must use canonical terms: {term:?}");
        };
        let TypeData::AssociatedProjection(projection) = fixture.analysis.snapshot.store.get(*ty) else {
            panic!("expected associated projection, got {:?}", fixture.analysis.snapshot.store.get(*ty));
        };
        assert!(
            projection.trait_ref.arguments.is_empty(),
            "the non-generic Iter application must remain empty for method-local J: {projection:#?}"
        );
    }
}

#[test]
fn matching_associated_equality_proves_generic_constructor_call() {
    let fixture = Fixture::new(
        r#"
trait Iter { type Item }

class NumberValue {}
class LeftIter { init Self() {} }
class RightIter { init Self() {} }

impl Iter for LeftIter { type Item = NumberValue }
impl Iter for RightIter { type Item = NumberValue }

class ChainIter<I, J> {
  init Self(_ first: I, _ second: J)
    where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item
  {}
}

class Probe {
  Self.build() -> ChainIter<LeftIter, RightIter> {
    ChainIter<LeftIter, RightIter>(LeftIter(), RightIter())
  }
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "diagnostics: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );
    let callable = fixture.callable("Probe", "build", DispatchSide::Class);
    let constructor_call = fixture.expression(callable, "ChainIter<LeftIter, RightIter>(LeftIter(), RightIter())");
    assert!(
        constructor_call.call_specialization.is_some(),
        "the constructor equality should be proven from concrete associated types: {constructor_call:#?}"
    );
}

#[test]
fn generic_iterator_chain_uses_distinct_argument_bindings_with_lexical_equality() {
    let fixture = Fixture::new(
        r#"
trait Iter {
  type Item
  chain<J>(_ other: J) -> ChainIter<Self, J>
    where J |= Iter, <J as Iter>::Item == Self::Item
  { ChainIter(self, other) }
}

class ChainIter<I, J> {
  init Self(_ first: I, _ second: J)
    where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item
  {}
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "diagnostics: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );
    let chain = fixture.callable("Iter", "chain", DispatchSide::Instance);
    let call = fixture.expression(chain, "ChainIter(self, other)");
    let specialization = call.call_specialization.as_ref().expect("chain constructor specialization");
    assert_eq!(
        specialization.bindings.len(),
        2,
        "both constructor parameters must be inferred: {specialization:#?}"
    );
    let arguments = specialization
        .bindings
        .iter()
        .map(|(_, argument)| match argument {
            telos_semantic::types::store::StaticArgument::Term(ty) => *ty,
            other => panic!("constructor type parameter must have a proper type binding: {other:?}"),
        })
        .collect::<Vec<_>>();
    assert_ne!(arguments[0], arguments[1], "the I and J constructor bindings must remain distinct");
}

#[test]
fn associated_projection_identity_keeps_generic_trait_arguments_with_method_binders() {
    let fixture = Fixture::new(
        r#"
trait Converter<Target> {
  type Item
  compare<J>(_ other: J) -> Bool
    where J |= Converter<Target>, <J as Converter<Target>>::Item == Self::Item
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "diagnostics: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );

    let surface = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&fixture.decl("Converter"))
        .expect("Converter surface");
    let target = surface.generic_signature.as_ref().expect("trait generics").parameters[0];
    let compare = surface.members.values().next().expect("compare member");
    let method_generics = compare.signature.generics.as_ref().expect("method-local J");
    let method_parameter = method_generics.parameters[0];
    let equivalent = method_generics
        .constraints
        .iter()
        .find_map(|constraint| match constraint {
            GenericConstraint::Equivalent { left, right } => Some((left, right)),
            _ => None,
        })
        .expect("associated equality");

    let mut projection_count = 0;
    for term in [equivalent.0, equivalent.1] {
        let TypeTerm::Canonical(ty) = term else {
            panic!("associated equality must use canonical terms: {term:?}");
        };
        let TypeData::AssociatedProjection(projection) = fixture.analysis.snapshot.store.get(*ty) else {
            panic!("expected associated projection, got {:?}", fixture.analysis.snapshot.store.get(*ty));
        };
        assert_eq!(projection.trait_ref.declaration, fixture.decl("Converter"));
        assert_eq!(projection.trait_ref.arguments.len(), 1, "trait application must be retained: {projection:#?}");
        let trait_argument = projection.trait_ref.arguments[0];
        assert!(
            matches!(fixture.analysis.snapshot.store.get(trait_argument), TypeData::Parameter(parameter) if *parameter == target),
            "trait argument must remain Target and must not be replaced by method-local J: {projection:#?}"
        );
        assert_ne!(target, method_parameter);
        projection_count += 1;
    }
    assert_eq!(projection_count, 2, "both sides of the equality should be associated projections");
}

#[test]
fn chain_constructor_equality_without_caller_evidence_is_rejected() {
    let fixture = Fixture::new(
        r#"
trait Iter { type Item }

class ChainIter<I, J> {
  init Self(_ first: I, _ second: J)
    where I |= Iter, J |= Iter, <J as Iter>::Item == <I as Iter>::Item
  {}
}

class Probe {
  Self.build<I, J>(_ first: I, _ second: J) -> ChainIter<I, J>
    where I |= Iter, J |= Iter
  { ChainIter<I, J>(first, second) }
}
"#,
    );

    let callable = fixture.callable("Probe", "build", DispatchSide::Class);
    let constructor_call = fixture.expression(callable, "ChainIter<I, J>(first, second)");
    assert!(
        constructor_call.call_specialization.is_none(),
        "rejected constructor must not publish specialization: {constructor_call:#?}"
    );
    let diagnostics = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied)
        .collect::<Vec<_>>();
    assert_eq!(
        diagnostics.len(),
        1,
        "expected one failed constructor equality: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );
    assert_eq!(
        diagnostics[0].primary_range, constructor_call.range,
        "failure must point to the constructor call: {:#?}",
        diagnostics[0]
    );
}

/// LAW: a trait default's method-level equality naming `Self::Item` is
/// discharged against the concrete receiver, so equal items are proven and
/// unequal items are still rejected.
#[test]
fn trait_default_equality_clause_substitutes_receiver_for_self() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let source = |right_item: &str| {
        format!(
            r#"
trait Stepper {{
  type Item
  step -> Option<Self::Item>
  joined<J>(_ other: J) -> Joined<Self, J> where J |= Stepper, <J as Stepper>::Item == Self::Item {{ Joined(self, other) }}
}}
class Num {{}}
class Text {{}}
class Left {{ init Self() {{}} }}
impl Stepper for Left {{
  type Item = Num
  step -> Option<Num> {{ None }}
}}
class Right {{ init Self() {{}} }}
impl Stepper for Right {{
  type Item = {right_item}
  step -> Option<{right_item}> {{ None }}
}}
class Joined<I, J> {{
  init Self(_ first: I, _ second: J) where I |= Stepper, J |= Stepper, <J as Stepper>::Item == <I as Stepper>::Item {{}}
}}
class Probe {{
  chained(_ left: Left, _ right: Right) -> Joined<Left, Right> {{ left.joined(right) }}
}}
"#
        )
    };

    let equal = Fixture::new(&source("Num"));
    equal.assert_no_error_diagnostics();

    let unequal = Fixture::new(&source("Text"));
    assert!(
        !unequal.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied).is_empty(),
        "unequal items must still fail the equality clause"
    );
}

/// LAW: a call result publishes concrete associated projections in reduced form
/// wherever they occur, including inside a tuple payload.
#[test]
fn call_result_reduces_projections_nested_in_tuple() {
    let f = Fixture::new(
        r#"
trait Stepper {
  type Item
  step -> Option<Self::Item>
}
class Num {}
class Text {}
class Left { init Self() {} }
impl Stepper for Left {
  type Item = Num
  step -> Option<Num> { None }
}
class Right { init Self() {} }
impl Stepper for Right {
  type Item = Text
  step -> Option<Text> { None }
}
class Zipped<I, J> {
  init Self(_ left: I, _ right: J) where I |= Stepper, J |= Stepper {}
  step -> Option<(<I as Stepper>::Item, <J as Stepper>::Item)> { None }
}
class Probe {
  Self.run(_ source: Zipped<Left, Right>) -> Unit {
    let got = source.step
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let got = f.binding(run, "got").current.ty().expect("step result is typed");
    let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(got) else {
        panic!("expected Option application");
    };
    let payload = arguments[0].as_type_id().expect("Option argument is a type");
    let TypeData::Tuple(tuple) = f.analysis.snapshot.store.get(payload) else {
        panic!("expected tuple payload");
    };
    assert_eq!(tuple.elements[0].ty, f.ty("Num"));
    assert_eq!(tuple.elements[1].ty, f.ty("Text"));
}

/// A direct runtime witness for the cursor does not by itself reduce its
/// associated result. The source header and the declared item equality
/// together supply the additional semantic refinement.
#[test]
fn explicit_cursor_witness_reduces_header_item_equality_inside_option() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
    next -> Option<Self::Item>
}
trait Stream where Self::Cursor |= Stepper, <Self::Cursor as Stepper>::Item == Self::Item {
    type Item
    type Cursor
}
class Sink<T> {
    adding(_ value: T) -> Sink<T> { self }
    Self.read<S>(_ cursor: <S as Stream>::Cursor, _ initial: Sink<T>) -> Sink<T>
        where S |= Stream, <S as Stream>::Cursor |= Stepper, <S as Stream>::Item == T
    {
        let mut result = initial
        let mut step = cursor.next
        while step.isSome {
            let value = step.unwrap
            result = result.adding(value)
            step = cursor.next
        }
        return result
    }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let read = fixture.callable("Sink", "read", DispatchSide::Class);
    let snapshot = &fixture.analysis.snapshot;
    let mut store = snapshot.store.as_ref().clone();
    let parameter = snapshot.declarations.generic_signature(&fixture.decl("Sink")).unwrap().parameters[0];
    let expected = store.parameter_form(parameter);
    let item = fixture.binding(read, "value").current.ty().expect("unwrapped item");
    assert_eq!(item, expected, "expected T, got {}", store.format_type(item));
    let step = fixture.binding(read, "step").current.ty().expect("typed step");
    let TypeData::Applied { arguments, .. } = store.get(step) else {
        panic!("expected Option application");
    };
    assert_eq!(arguments[0].as_type_id(), Some(expected));
    assert!(matches!(
        fixture.expression(read, "cursor.next").trait_dispatch,
        Some(telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_))
    ));
}

/// Source conformance contracts must specialize their own associated item
/// in method constraints, not only in value parameter and result types.
#[test]
fn source_conformance_method_constraint_reduces_implementation_item() {
    use telos_semantic::identity::CallableOwnerId;
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
    next -> Option<Self::Item>
}
trait Stream where Self::Cursor |= Stepper, <Self::Cursor as Stepper>::Item == Self::Item {
    type Item
    type Cursor
}
trait Collector {
    type Item
    Self.read<S>(_ cursor: <S as Stream>::Cursor) -> Option<Self::Item>
        where S |= Stream, <S as Stream>::Cursor |= Stepper, <S as Stream>::Item == Self::Item
}
class Sink<T> {}
impl<T> Collector for Sink<T> {
    type Item = T
    Self.read<S>(_ cursor: <S as Stream>::Cursor) -> Option<T>
        where S |= Stream, <S as Stream>::Cursor |= Stepper, <S as Stream>::Item == Self::Item
    {
        cursor.next
    }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let (callable, signature) = snapshot
        .callable_signatures
        .iter()
        .find(|(id, _)| matches!(id.owner, CallableOwnerId::Conformance(_)) && id.selector.encode() == "read(_)")
        .expect("source conformance method");
    let generics = signature.generics.as_ref().expect("method generic contract");
    let (left, right) = generics
        .constraints
        .iter()
        .find_map(|constraint| match constraint {
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(left),
                right: TypeTerm::Canonical(right),
            } => Some((*left, *right)),
            _ => None,
        })
        .expect("item equality");
    let (parameter, item) = match (snapshot.store.get(left), snapshot.store.get(right)) {
        (TypeData::Parameter(_), TypeData::AssociatedProjection(_)) => (left, right),
        (TypeData::AssociatedProjection(_), TypeData::Parameter(_)) => (right, left),
        _ => panic!(
            "implementation item binding was not reduced: {} == {}",
            snapshot.store.format_type(left),
            snapshot.store.format_type(right)
        ),
    };
    assert_eq!(snapshot.store.format_type(parameter), "T");
    assert!(matches!(snapshot.store.get(item), TypeData::AssociatedProjection(projection) if projection.trait_ref.declaration == fixture.decl("Stream")));
    let body = snapshot.callable_analyses.get(callable).expect("checked method");
    let next = body.expressions.values().find(|expression| matches!(expression.trait_dispatch.as_ref(), Some(telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(selection)) if selection.requirement.selector.encode() == "next")).expect("direct cursor witness");
    assert_eq!(snapshot.store.format_type(next.knowledge.ty().expect("next result")), "Option<T>");
    assert!(body.expressions.values().all(|expression| expression.contextual_realization.is_none()));
    assert!(
        !body.semantic_dependencies.iter().any(|dependency| matches!(
            dependency, telos_semantic::checker::analysis::SemanticDependency::GenericConformance(key)
                if key.trait_ref.declaration.name.as_ref() == "EmbedReal"
        )),
        "declared item equality must not request scalar realization"
    );
}

/// Header equality must admit two still-symbolic associated projections
/// without choosing either projection as a canonical representative.
///
/// The cursor conformance is repeated directly on the method so the next call
/// uses ordinary direct runtime authority. The equality between the nested
/// cursor item and the outer stream item exists only in the Stream header.
#[test]
fn symbolic_header_item_equality_admits_callback_without_scalar_realization() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
    next -> Option<Self::Item>
}
trait Stream where Self::Cursor |= Stepper, <Self::Cursor as Stepper>::Item == Self::Item {
    type Item
    type Cursor
}
class Probe {
    Self.consume<S>(
        _ cursor: <S as Stream>::Cursor,
        using f: (<S as Stream>::Item) -> Unit
    ) -> Unit
        where S |= Stream, <S as Stream>::Cursor |= Stepper
    {
        let value = cursor.next.unwrap
        f.call(value)
    }
}
"#,
    );
    fixture.assert_no_error_diagnostics();

    let consume = fixture.callable("Probe", "consume", DispatchSide::Class);
    let value = fixture.binding(consume, "value").current.ty().expect("callback value is typed");
    assert!(
        matches!(fixture.analysis.snapshot.store.get(value), TypeData::AssociatedProjection(_)),
        "header equality must admit the symbolic projection without rewriting it"
    );
    assert!(
        consume.expressions.values().all(|expression| expression.contextual_realization.is_none()),
        "header equality must be consumed before contextual scalar realization"
    );
    assert!(
        !consume.semantic_dependencies.iter().any(|dependency| matches!(
            dependency,
            telos_semantic::checker::analysis::SemanticDependency::GenericConformance(key)
                if key.trait_ref.declaration.name.as_ref() == "EmbedReal"
        )),
        "symbolic header equality must not publish an EmbedReal dependency"
    );
    assert!(
        consume.semantic_dependencies.iter().any(|dependency| matches!(
            dependency,
            telos_semantic::checker::analysis::SemanticDependency::TraitSurface(declaration)
                if declaration == &fixture.decl("Stream")
        )),
        "the declaration-owned Stream header surface must be tracked"
    );
}
