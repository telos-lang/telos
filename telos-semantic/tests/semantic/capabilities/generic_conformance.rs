//! Canonical generic conformance constraint ownership, representation, and canonicalization tests.

use crate::semantic::support::Fixture;
use telos_common::selector::SelectorBase;
use telos_semantic::db::fingerprint::callable_signature_product_fingerprint;
use telos_semantic::identity::DispatchSide;
use telos_semantic::metadata::MetadataExporter;
use telos_semantic::types::parameter::{GenericConstraint, TypeParameterOwner, TypeTerm};
use telos_semantic::types::store::TypeData;
use telos_type_meta::generic::GenericConstraintRef;
use telos_type_meta::header::MetadataProfile;
use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

#[test]
fn generic_conformance_constraint_lowering_and_ordering() {
    let fixture = Fixture::new(
        r#"
trait Alpha {}
trait Beta {}

class Probe {
  Self.run<T>(_ value: T) -> T
    where T |= Beta + Alpha
  {
    value
  }
}

"#,
    );

    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let run_sig = fixture.analysis.snapshot.callable_signatures.get(&run.callable).expect("run signature");
    let generics = run_sig.generics.as_ref().expect("generics");
    assert!(matches!(generics.owner, TypeParameterOwner::Callable(ref owner) if owner == &run.callable));
    assert_eq!(generics.parameters.len(), 1);
    // T |= Beta + Alpha should be canonicalized and sorted into Alpha then Beta!
    assert_eq!(generics.constraints.len(), 2);

    let t_param = generics.parameters[0];
    let alpha_trait = fixture.decl("Alpha");
    let beta_trait = fixture.decl("Beta");

    match &generics.constraints[0] {
        GenericConstraint::Conforms { subject, trait_ref } => {
            assert!(matches!(subject, TypeTerm::Canonical(ty) if matches!(fixture.analysis.snapshot.store.get(*ty), TypeData::Parameter(p) if *p == t_param)));
            assert_eq!(trait_ref.declaration, alpha_trait);
        }
        other => panic!("expected Conforms Alpha, got {:?}", other),
    }

    match &generics.constraints[1] {
        GenericConstraint::Conforms { subject, trait_ref } => {
            assert!(matches!(subject, TypeTerm::Canonical(ty) if matches!(fixture.analysis.snapshot.store.get(*ty), TypeData::Parameter(p) if *p == t_param)));
            assert_eq!(trait_ref.declaration, beta_trait);
        }
        other => panic!("expected Conforms Beta, got {:?}", other),
    }
}

#[test]
fn stable_metadata_preserves_direct_conformance_constraint() {
    let fixture = Fixture::new(
        r#"
trait Printable {}

class Probe {
  Self.run<T>(_ value: T) -> T
    where T |= Printable
  {
    value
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
    validate_metadata_bundle(&bundle, &ValidationLimits::default()).expect("valid generic callable metadata");

    let constraint = bundle
        .generic_signatures
        .iter()
        .flat_map(|record| record.constraints.iter())
        .find(|constraint| {
            matches!(
                constraint,
                GenericConstraintRef::Conforms { trait_application, .. }
                    if trait_application.declaration.path.last().map(|name| name.as_ref()) == Some("Printable")
            )
        })
        .expect("direct conformance constraint");
    let GenericConstraintRef::Conforms { subject, trait_application } = constraint else {
        panic!("expected stable conformance relation, got {constraint:?}");
    };
    assert!(bundle.types.get(subject.0 as usize).is_some(), "subject type node must be present");
    assert_eq!(trait_application.declaration.path.last().map(|name| name.as_ref()), Some("Printable"));
    assert!(trait_application.arguments.is_empty());
}

#[test]
fn direct_conformance_proof_preserves_exact_and_terminal_outcomes() {
    let fixture = Fixture::new(
        r#"
trait Alpha {}
trait Beta {}

class User {}

impl Alpha for User {}

class Probe {
  Self.run<T>(_ value: T) -> T
    where T |= Beta
  {
    value
  }
}
"#,
    );

    let user_ty = fixture.ty("User");
    let alpha_trait = fixture.decl("Alpha");
    let beta_trait = fixture.decl("Beta");

    let alpha_ref = telos_semantic::traits::TraitRef::new(alpha_trait.clone(), vec![]);
    let beta_ref = telos_semantic::traits::TraitRef::new(beta_trait.clone(), vec![]);

    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let run_sig = fixture.analysis.snapshot.callable_signatures.get(&run.callable).expect("run signature");
    let generics = run_sig.generics.as_ref().expect("generics");
    let t_param = generics.parameters[0];

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let t_param_ty = store.parameter_form(t_param);

    // Build evidence env from the callable generics
    let env = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &generics.constraints,
        generics.owner.clone(),
        &fixture.analysis.snapshot.trait_surfaces,
    )
    .expect("valid evidence layout");

    // 1. Exact proof for User |= Alpha
    let exact_proof = telos_semantic::generic_evidence::query_generic_conformance_proof(
        &TypeTerm::Canonical(user_ty),
        &alpha_ref,
        Some(&env),
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.derived_conformance_rules),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    );
    match exact_proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(evidence)) => {
            assert_eq!(evidence.exact_target, user_ty);
            assert_eq!(evidence.exact_trait_ref, alpha_ref);
        }
        other => panic!("expected Exact proof for User |= Alpha, got {:?}", other),
    }

    // 2. Assumed proof for T |= Beta
    let assumed_proof = telos_semantic::generic_evidence::query_generic_conformance_proof(
        &TypeTerm::Canonical(t_param_ty),
        &beta_ref,
        Some(&env),
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.derived_conformance_rules),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    );
    match assumed_proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Assumed(assumed)) => {
            assert_eq!(assumed.key.subject, TypeTerm::Canonical(t_param_ty));
            assert_eq!(assumed.key.trait_ref, beta_ref);
        }
        other => panic!("expected Assumed proof for T |= Beta, got {:?}", other),
    }

    // 3. Missing proof for User |= Beta
    let missing_proof = telos_semantic::generic_evidence::query_generic_conformance_proof(
        &TypeTerm::Canonical(user_ty),
        &beta_ref,
        Some(&env),
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.derived_conformance_rules),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    );
    assert_eq!(missing_proof, telos_semantic::generic_evidence::GenericConformanceProof::Missing);
}

#[test]
fn owner_and_callable_conformance_assumptions_compose_lexically() {
    let fixture = Fixture::new(
        r#"
trait Alpha {
  alpha_call -> String
}

trait Beta {
  beta_call -> String
}

class Box<T> where T |= Alpha {
  run<U>(_ value: T, _ other: U) -> String
    where U |= Beta
  {
    let a = value.alpha_call
    let b = other.beta_call
    a
  }
}
"#,
    );

    let run = fixture.callable("Box", "run", DispatchSide::Instance);

    // Check that both alpha_call and beta_call expressions resolved to TraitDispatchSite::Assumed
    let mut assumed_dispatches = Vec::new();
    for expr in run.expressions.values() {
        if let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(selection)) = &expr.trait_dispatch {
            assumed_dispatches.push(selection.clone());
        }
    }

    assert_eq!(
        assumed_dispatches.len(),
        2,
        "expected 2 assumed trait dispatches in body, found {:?}",
        assumed_dispatches
    );

    let alpha_trait = fixture.decl("Alpha");
    let beta_trait = fixture.decl("Beta");

    assert!(assumed_dispatches.iter().any(
        |d| d.conformance.trait_ref.declaration == alpha_trait && matches!(&d.requirement.selector.base, SelectorBase::Named(name) if name == "alpha_call")
    ));
    assert!(
        assumed_dispatches
            .iter()
            .any(|d| d.conformance.trait_ref.declaration == beta_trait
                && matches!(&d.requirement.selector.base, SelectorBase::Named(name) if name == "beta_call"))
    );
}

#[test]
fn generic_evidence_layout_is_order_independent_and_subject_sensitive() {
    let fixture1 = Fixture::new(
        r#"
trait Alpha {
  first -> String
}
trait Beta {
  second -> String
}

class Probe {
  Self.run<T, U>(_ t: T, _ u: U) -> Unit
    where T |= Beta + Alpha, U |= Alpha
  {}
}
"#,
    );

    let fixture2 = Fixture::new(
        r#"
trait Alpha {
  first -> String
}
trait Beta {
  second -> String
}

class Probe {
  Self.run<T, U>(_ t: T, _ u: U) -> Unit
    where U |= Alpha, T |= Alpha, T |= Beta
  {}
}
"#,
    );

    let run1 = fixture1.callable("Probe", "run", DispatchSide::Class);
    let sig1 = fixture1.analysis.snapshot.callable_signatures.get(&run1.callable).expect("sig1");
    let gen1 = sig1.generics.as_ref().expect("gen1");
    let env1 = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &gen1.constraints,
        gen1.owner.clone(),
        &fixture1.analysis.snapshot.trait_surfaces,
    )
    .expect("valid evidence layout");

    let run2 = fixture2.callable("Probe", "run", DispatchSide::Class);
    let sig2 = fixture2.analysis.snapshot.callable_signatures.get(&run2.callable).expect("sig2");
    let gen2 = sig2.generics.as_ref().expect("gen2");
    let env2 = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &gen2.constraints,
        gen2.owner.clone(),
        &fixture2.analysis.snapshot.trait_surfaces,
    )
    .expect("valid evidence layout");

    // Both layouts must have 3 slots: (T, Alpha.first), (T, Beta.second), (U, Alpha.first)
    assert_eq!(env1.layout().len(), 3);
    assert_eq!(env2.layout().len(), 3);

    // Slots must be identical
    assert_eq!(env1.layout().slots, env2.layout().slots);
    assert_eq!(
        callable_signature_product_fingerprint(sig1, &fixture1.analysis.snapshot.store),
        callable_signature_product_fingerprint(sig2, &fixture2.analysis.snapshot.store),
        "reordering direct conformance bounds must preserve the semantic signature fingerprint"
    );
}

#[test]
fn generic_conformance_bound_source_index_targets_trait_declaration() {
    let source = "trait Printable {}\nclass Probe { Self.run<T>(_ value: T) -> T where T |= Printable { value } }\n";
    let fixture = Fixture::new(source);
    let start = source.match_indices("Printable").nth(1).expect("bound trait reference").0;
    let range = (start..start + "Printable".len()).into();
    let module_index = fixture.analysis.snapshot.source_index().module(&fixture.module).expect("source index");
    let occurrence = module_index
        .occurrences
        .all()
        .iter()
        .find(|occurrence| occurrence.range == range)
        .expect("bound trait occurrence");
    assert_eq!(
        module_index.occurrences.target_for(&occurrence.site),
        Some(&telos_semantic::SemanticTargetId::Declaration(fixture.decl("Printable")))
    );
}

#[test]
fn generic_method_assumed_trait_dispatch_positive_and_structural_negative() {
    let positive = Fixture::new(
        r#"
trait Printable {
  print -> String
}

class Renderer {
  Self.render<T>(_ value: T) -> String
    where T |= Printable
  {
    value.print
  }
}
"#,
    );

    let render = positive.callable("Renderer", "render", DispatchSide::Class);
    let mut found_assumed = false;
    for expr in render.expressions.values() {
        if let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(selection)) = &expr.trait_dispatch {
            assert!(matches!(&selection.requirement.selector.base, SelectorBase::Named(name) if name == "print"));
            found_assumed = true;
        }
    }
    assert!(found_assumed, "expected assumed trait dispatch for value.print");

    // Negative: without bound, value.print on unconstrained T cannot resolve to assumed trait dispatch
    let negative = Fixture::new_allowing_internal_incidents(
        r#"
class BadRenderer {
  Self.render<T>(_ value: T) -> String {
    value.print
  }
}
"#,
    );

    let render_bad = negative.callable("BadRenderer", "render", DispatchSide::Class);
    for expr in render_bad.expressions.values() {
        assert!(expr.trait_dispatch.is_none(), "unconstrained T must not have trait dispatch");
    }
}

#[test]
fn generic_method_assumed_trait_dispatch_ambiguity() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
trait Left {
  name -> String
}

trait Right {
  name -> String
}

class AmbiguousProbe {
  Self.run<T>(_ value: T) -> String
    where T |= Left + Right
  {
    value.name
  }
}
"#,
    );

    let ambiguous = fixture.callable("AmbiguousProbe", "run", DispatchSide::Class);
    // Two conflicting assumed traits expose the same selector: no single assumed dispatch site can be formed
    for expr in ambiguous.expressions.values() {
        assert!(
            expr.trait_dispatch.is_none(),
            "ambiguous assumed traits must not resolve to a single dispatch site"
        );
    }
}

#[test]
fn conforming_concrete_argument_discharges_direct_bound() {
    let fixture = Fixture::new(
        r#"
trait Printable {
  print -> String
}

class User {
  init Self() {}
}

impl Printable for User {
  print -> String { "user" }
}

class Discharger {
  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }

  Self.run -> String {
    let u = User()
    Discharger.display(u)
  }
}
"#,
    );

    let run = fixture.callable("Discharger", "run", DispatchSide::Class);
    let mut found_call = false;
    for expr in run.expressions.values() {
        if let Some(spec) = &expr.call_specialization {
            assert_eq!(spec.conformances.len(), 1);
            match &spec.conformances[0].source {
                telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
                    let user_ty = fixture.ty("User");
                    assert_eq!(evidence.exact_target, user_ty);
                    found_call = true;
                }
                other => panic!("expected exact evidence for User |= Printable, got {:?}", other),
            }
        }
    }
    assert!(found_call, "expected CallSpecialization on Discharger.display(u)");
}

#[test]
fn conditional_selected_call_capability_publishes_impl_binding_and_proof() {
    let fixture = Fixture::new(
        r#"
trait Printable {
  print -> String
}

class User {
  init Self() {}
}

impl Printable for User {
  print -> String { "user" }
}

class Box<T> {}

impl<T> Box<T>
  where T |= Printable
{
  render(_ suffix: String) -> String {
    suffix
  }
}

class Probe {
  Self.direct(_ box: Box<User>) -> String {
    box.render("!")
  }

  Self.capture(_ box: Box<User>) -> String {
    let render = &box.render(_)
    render("?")
  }

  Self.forwarded<T>(_ box: Box<T>) -> String
    where T |= Printable
  {
    box.render("!")
  }
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "semantic diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );

    fn assert_capability(
        capability: &telos_semantic::dispatch::ConditionalSelectedCallCapability,
        expected_callable: &telos_semantic::identity::CallableId,
        expected_impl: &telos_semantic::identity::ImplId,
        impl_parameters: &[telos_semantic::types::id::TypeParameterId],
        user_ty: telos_semantic::types::id::TypeId,
    ) {
        assert_eq!(&capability.selection.callable, expected_callable);
        assert_eq!(&capability.selection.impl_id, expected_impl);
        assert_eq!(capability.applicability.impl_id, capability.selection.impl_id);
        assert!(!impl_parameters.is_empty(), "fixture must expose impl-owned generic parameters");
        for parameter in impl_parameters {
            assert_eq!(
                capability.applicability.bindings.get(parameter),
                Some(&user_ty),
                "selected impl applicability must retain its exact impl-owned `T = User` binding"
            );
        }
        let provenance = capability
            .applicability
            .conformance_provenance
            .as_ref()
            .expect("selected applicability must publish proof provenance");
        assert_eq!(provenance.len(), 1, "every selected impl conformance constraint must be represented");
        match &provenance[0].source {
            telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
                assert_eq!(evidence.exact_target, user_ty);
            }
            other => panic!("expected exact impl-bound evidence for User, got {other:?}"),
        }
    }

    let user_ty = fixture.ty("User");
    let box_target = telos_semantic::impls::InherentImplTarget::Declaration(fixture.decl("Box"));
    let impl_member = fixture
        .analysis
        .snapshot
        .dispatch
        .get_conditional_members(&box_target)
        .expect("conditional Box impl")
        .members
        .first()
        .expect("conditional Box member");
    let impl_signature = impl_member.domain.generic_signature.as_ref().expect("impl generic signature");
    assert_eq!(impl_signature.owner, TypeParameterOwner::Impl(impl_member.impl_id.clone()));
    let expected_impl = impl_member.impl_id.clone();
    let impl_parameters = impl_signature.parameters.to_vec();
    let direct = fixture.callable("Probe", "direct", DispatchSide::Class);
    let selected_expression = direct
        .expressions
        .values()
        .find(|expression| expression.conditional_dispatch.is_some())
        .expect("direct conditional send must publish its selected dispatch");
    let direct_capability = selected_expression
        .conditional_capability
        .as_ref()
        .unwrap_or_else(|| panic!("selected expression lost its capability: {selected_expression:?}"));
    let conditional_callable = direct_capability.selection.callable.clone();
    assert_capability(direct_capability, &conditional_callable, &expected_impl, &impl_parameters, user_ty);

    let capture = fixture.callable("Probe", "capture", DispatchSide::Class);
    let captured_capability = capture
        .callable_reference_resolutions
        .values()
        .find_map(|resolution| match &resolution.kind {
            telos_semantic::checker::associated::CallableReferenceResolutionKind::BoundFamily { members, .. } => {
                members.iter().find_map(|member| member.conditional_capability.as_ref())
            }
            _ => None,
        })
        .expect("conditional bound family must carry the canonical selected-call capability");
    assert_capability(captured_capability, &conditional_callable, &expected_impl, &impl_parameters, user_ty);
    assert_eq!(
        direct_capability, captured_capability,
        "direct and captured routes must publish the same semantic capability"
    );

    let activation = capture
        .expressions
        .values()
        .find(|expr| capture.family_applications.contains_key(&expr.id))
        .expect("captured render activation");
    assert!(activation.call_specialization.is_none(), "captured evidence belongs to acquisition");

    let forwarded = fixture.callable("Probe", "forwarded", DispatchSide::Class);
    let forwarded_capability = forwarded
        .expressions
        .values()
        .find_map(|expression| expression.conditional_capability.as_ref())
        .expect("generic conditional call must publish its selected-call capability");
    let forwarded_provenance = forwarded_capability
        .applicability
        .conformance_provenance
        .as_ref()
        .expect("forwarded selected call must publish provenance");
    assert_eq!(forwarded_provenance.len(), 1);
    assert!(matches!(
        &forwarded_provenance[0].source,
        telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance }
            if caller_conformance.trait_ref.declaration == fixture.decl("Printable")
    ));
}

#[test]
fn conditional_selected_call_capability_publishes_derived_impl_proof() {
    let fixture = Fixture::new(
        r#"
trait BaseText {
  base_text -> String
}

trait DerivedText {
  derived_text -> String
}

impl<T> DerivedText for T
  where T |= BaseText
{
  derived_text -> String { self.base_text }
}

class User {
  init Self() {}
}

impl BaseText for User {
  base_text -> String { "user" }
}

class Box<T> {}

impl<T> Box<T>
  where T |= DerivedText
{
  render(_ suffix: String) -> String { suffix }
}

class Probe {
  Self.render(_ box: Box<User>) -> String { box.render("!") }
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "semantic diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let render = fixture.callable("Probe", "render", DispatchSide::Class);
    let capability = render
        .expressions
        .values()
        .find_map(|expression| expression.conditional_capability.as_ref())
        .expect("derived conditional invocation must publish a selected-call capability");
    let provenance = capability
        .applicability
        .conformance_provenance
        .as_ref()
        .expect("selected applicability must retain derived provenance");
    assert_eq!(provenance.len(), 1);
    let telos_semantic::checker::analysis::GenericCallConformanceSource::Derived { evidence } = &provenance[0].source else {
        panic!("expected derived conditional proof provenance, got {:?}", provenance[0].source);
    };
    assert!(!evidence.nested.is_empty(), "derived proof should retain its nested BaseText evidence");
}

#[test]
fn conditional_selected_call_capability_keeps_same_trait_subjects_distinct() {
    let fixture = Fixture::new(
        r#"
trait Printable {
  print -> String
}

class User {
  init Self() {}
}

class Guest {
  init Self() {}
}

impl Printable for User { print -> String { "user" } }
impl Printable for Guest { print -> String { "guest" } }

class Duo<A, B> {}

impl<A, B> Duo<A, B>
  where A |= Printable, B |= Printable
{
  render(_ suffix: String) -> String { suffix }
}

class Probe {
  Self.render(_ duo: Duo<User, Guest>) -> String { duo.render("!") }
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "semantic diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let render = fixture.callable("Probe", "render", DispatchSide::Class);
    let capability = render
        .expressions
        .values()
        .find_map(|expression| expression.conditional_capability.as_ref())
        .expect("two-obligation conditional call must publish a capability");
    let provenance = capability
        .applicability
        .conformance_provenance
        .as_ref()
        .expect("selected applicability must publish proof sources");
    assert_eq!(provenance.len(), 2, "both impl constraints need provenance");
    let subjects = provenance
        .iter()
        .map(|binding| match binding.callee_conformance.subject {
            TypeTerm::Canonical(subject) => subject,
            ref other => panic!("expected canonical selected impl subject, got {other:?}"),
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(subjects, [fixture.ty("User"), fixture.ty("Guest")].into_iter().collect());
    assert!(
        provenance
            .iter()
            .all(|binding| matches!(binding.source, telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { .. }))
    );
}

#[test]
fn generic_helper_binds_fresh_callee_parameter_to_rigid_caller_parameter() {
    let fixture = Fixture::new(
        r#"
class Forwarder {
  Self.inner<T>(_ value: T) -> T { value }
  Self.outer<U>(_ value: U) -> U {
    let forwarded = Forwarder.inner(value)
    forwarded
  }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let outer = fixture.callable("Forwarder", "outer", DispatchSide::Class);
    let inner = fixture.callable("Forwarder", "inner", DispatchSide::Class);
    let signatures = &fixture.analysis.snapshot.callable_signatures;
    let caller = signatures
        .get(&outer.callable)
        .expect("caller signature")
        .generics
        .as_ref()
        .expect("caller generics")
        .parameters[0];
    let callee = signatures
        .get(&inner.callable)
        .expect("callee signature")
        .generics
        .as_ref()
        .expect("callee generics")
        .parameters[0];
    assert_ne!(caller, callee);
    let call = fixture.expression(outer, "Forwarder.inner(value)");
    let specialization = call.call_specialization.as_ref().expect("generic helper specialization");
    assert_eq!(specialization.bindings.len(), 1);
    let (parameter, argument) = specialization.bindings[0];
    assert_eq!(parameter, callee);
    let telos_semantic::types::store::StaticArgument::Term(ty) = argument else {
        panic!("forwarded type parameter must remain a proper type term")
    };
    assert!(matches!(fixture.analysis.snapshot.store.get(ty), TypeData::Parameter(parameter) if *parameter == caller));
    assert_eq!(call.knowledge.ty(), Some(ty));
}

#[test]
fn associated_equality_caller_forwards_evidence_to_generic_helper() {
    for bounds in ["I |= Iterate, <I as Iterate>::Item == Float", "I |= Iterate<Item = Float>"] {
        let fixture = Fixture::new(&format!(
            r#"
trait Iterate {{ type Item }}
class FloatReduction {{
  Self.snapshot<J>(_ input: J) -> Float
    where J |= Iterate, <J as Iterate>::Item == Float {{ 0.0 }}
  Self.reduce<I>(_ input: I) -> Float where {bounds} {{
    let values = FloatReduction.snapshot(input)
    values
  }}
}}
"#
        ));
        fixture.assert_no_error_diagnostics();
        let reduce = fixture.callable("FloatReduction", "reduce", DispatchSide::Class);
        let call = fixture.expression(reduce, "FloatReduction.snapshot(input)");
        let specialization = call.call_specialization.as_ref().expect("helper specialization");
        let caller_parameter = fixture
            .analysis
            .snapshot
            .callable_signatures
            .get(&reduce.callable)
            .expect("caller signature")
            .generics
            .as_ref()
            .expect("caller generics")
            .parameters[0];
        let (_, argument) = specialization.bindings[0];
        let telos_semantic::types::store::StaticArgument::Term(bound_type) = argument else {
            panic!("forwarded associated-equality subject must remain a proper type term")
        };
        assert!(matches!(fixture.analysis.snapshot.store.get(bound_type), TypeData::Parameter(parameter) if *parameter == caller_parameter));
        assert_eq!(specialization.conformances.len(), 1);
        assert!(matches!(
            specialization.conformances[0].source,
            telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { .. }
        ));
        assert_eq!(call.knowledge.ty(), Some(fixture.ty("Float")));
    }
}

#[test]
fn associated_equality_rejects_insufficient_or_contradictory_caller_evidence() {
    use telos_semantic::diagnostic::DiagnosticCode;
    let mut failures = Vec::new();
    for bounds in ["I |= Iterate", "I |= Iterate<Item = Int>"] {
        let fixture = Fixture::new(&format!(
            r#"
trait Iterate {{ type Item }}
class FloatReduction {{
  Self.snapshot<J>(_ input: J) -> Float
    where J |= Iterate<Item = Float> {{ 0.0 }}
  Self.reduce<I>(_ input: I) -> Float where {bounds} {{
    let values = FloatReduction.snapshot(input)
    0.0
  }}
}}
"#
        ));
        if fixture.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied).len() != 1
            || !fixture.diagnostics(DiagnosticCode::GenericInferenceUnderconstrained).is_empty()
        {
            failures.push((
                bounds,
                fixture
                    .analysis
                    .snapshot
                    .all_diagnostics()
                    .map(|diagnostic| diagnostic.code)
                    .collect::<Vec<_>>(),
            ));
        }
    }
    assert!(failures.is_empty(), "incorrect associated-equality rejection diagnostics: {failures:#?}");
}

#[test]
fn bounded_generic_caller_forwards_evidence_to_bounded_callee() {
    let fixture = Fixture::new(
        r#"
trait Printable {
  print -> String
}

class Forwarder {
  Self.inner<T>(_ value: T) -> String
    where T |= Printable
  {
    value.print
  }

  Self.outer<T>(_ value: T) -> String
    where T |= Printable
  {
    Forwarder.inner(value)
  }
}
"#,
    );

    let outer = fixture.callable("Forwarder", "outer", DispatchSide::Class);
    let mut found_forwarded = false;
    for expr in outer.expressions.values() {
        if let Some(spec) = &expr.call_specialization {
            assert_eq!(spec.conformances.len(), 1);
            match &spec.conformances[0].source {
                telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance } => {
                    let printable_decl = fixture.decl("Printable");
                    assert_eq!(caller_conformance.trait_ref.declaration, printable_decl);
                    found_forwarded = true;
                }
                other => panic!("expected forwarded evidence for T |= Printable, got {:?}", other),
            }
        }
    }
    assert!(found_forwarded, "expected forwarded evidence on Forwarder.inner(value)");
}

#[test]
fn class_method_forwards_its_declaration_bound_alongside_local_bounds() {
    use telos_semantic::checker::analysis::GenericCallConformanceSource;

    let fixture = Fixture::new(
        r#"
trait Printable { print -> String }
trait Marker {}

class Helper {
  Self.show<T>(_ value: T) -> String where T |= Printable { value.print }
}

class Box<T |= Printable> {
  Self.render<U>(_ value: T, _ tag: U) -> String where U |= Marker {
    Helper.show(value)
  }
}
"#,
    );
    let render = fixture.callable("Box", "render", DispatchSide::Class);
    let snapshot = &fixture.analysis.snapshot;
    let owner = snapshot.declarations.generic_signature(&fixture.decl("Box")).unwrap();
    let call = render.expressions.values().find_map(|expr| expr.call_specialization.as_ref()).unwrap();
    assert_eq!(call.conformances.len(), 1);
    let GenericCallConformanceSource::Forwarded { caller_conformance } = &call.conformances[0].source else {
        panic!("expected the class declaration's Printable evidence");
    };
    assert_eq!(caller_conformance.trait_ref.declaration, fixture.decl("Printable"));
    let TypeTerm::Canonical(subject) = caller_conformance.subject else {
        panic!("forwarding must retain the declaration parameter");
    };
    assert!(matches!(snapshot.store.get(subject), TypeData::Parameter(id) if *id == owner.parameters[0]));
}

#[test]
fn projected_bound_header_uses_only_the_proven_item_type() {
    use telos_semantic::checker::analysis::GenericCallConformanceSource;
    use telos_semantic::generic_evidence::{
        GenericConformanceEvidence, GenericEvidenceEnvironment, HeaderWitnessEntrySource, HeaderWitnessMaterializationError,
    };
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::substitution::TypeSubstitution;

    let fixture = Fixture::new(
        r#"
trait Source { type Item }
trait Readable { text -> String }
trait Key where Self |= Readable {}
class A {}
class B {}
class First {}
class Other {}
impl Source for First { type Item = A }
impl Source for Other { type Item = B }
impl Readable for A { text -> String = "A" }
impl Readable for B { text -> String = "B" }
impl Key for A {}
impl Key for B {}
class Probe {
  Self.checked<I>(_ items: I) -> I where I |= Source, <I as Source>::Item |= Key { items }
  Self.first(_ value: First) -> First = Probe.checked(value)
  Self.other(_ value: Other) -> Other = Probe.checked(value)
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let checked = fixture.callable("Probe", "checked", DispatchSide::Class);
    let generics = snapshot.callable_signatures.get(&checked.callable).unwrap().generics.as_ref().unwrap();
    let callee = GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let binding = |method| {
        let caller = fixture.callable("Probe", method, DispatchSide::Class);
        let call = caller.expressions.values().find_map(|expr| expr.call_specialization.as_ref()).unwrap();
        let binding = call
            .conformances
            .iter()
            .find(|entry| entry.callee_conformance.trait_ref.declaration == fixture.decl("Key"))
            .unwrap();
        let GenericCallConformanceSource::Exact { evidence } = &binding.source else {
            panic!("expected a concrete key");
        };
        (binding.callee_conformance.clone(), GenericConformanceEvidence::Exact(evidence.clone()))
    };
    let (projection, proof) = binding("first");
    assert_ne!(projection, proof.key());
    let mut substitution = TypeSubstitution::new();
    substitution.bind(generics.parameters[0], fixture.ty("First"));
    let plan = |evidence| {
        callee
            .plan_header_witness_entry_with_source_evidence(
                &GenericEvidenceEnvironment::empty(),
                &substitution,
                &std::collections::BTreeMap::from([(projection.clone(), evidence)]),
                snapshot,
                &mut snapshot.store.as_ref().clone(),
                &mut QueryBudget::default(),
                &CancellationToken::new(),
            )
            .map_err(Box::new)
    };
    let checked_plan = plan(proof).unwrap();
    assert_eq!(checked_plan.entries().len(), 1);
    let HeaderWitnessEntrySource::Evidenced(witness) = &checked_plan.entries()[0].source else {
        panic!("expected a checked prerequisite");
    };
    assert_eq!(witness.prerequisite.key().subject, TypeTerm::Canonical(fixture.ty("A")));
    assert!(matches!(
        plan(binding("other").1).map_err(|error| *error),
        Err(HeaderWitnessMaterializationError::SourceMismatch)
    ));
}

#[test]
fn trait_default_method_forwards_evidence_to_bounded_constructor() {
    use telos_semantic::checker::analysis::GenericCallConformanceSource;
    use telos_semantic::diagnostic::DiagnosticCode;

    let positive = Fixture::new(
        r#"
trait Iter {
  type Item
  skip(_ n: Int) -> SkipIter<Self> { SkipIter(self, n) }
}
class SkipIter<I> {
  init Self(_ upstream: I, _ n: Int) where I |= Iter {}
}
"#,
    );
    positive.assert_no_error_diagnostics();
    let skip = positive.callable("Iter", "skip", DispatchSide::Instance);
    let call = positive.expression(skip, "SkipIter(self, n)");
    let specialization = call
        .call_specialization
        .as_ref()
        .expect("bounded constructor call must publish its specialization");
    let canonical_signature = positive
        .analysis
        .snapshot
        .callable_signatures
        .get(&specialization.callable)
        .expect("canonical constructor signature");
    assert!(
        canonical_signature.generics.as_ref().is_some_and(|signature| signature
            .constraints
            .iter()
            .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }))),
        "constructor constraint must remain in its canonical signature: {canonical_signature:#?}"
    );
    let constructor_selector =
        telos_common::selector::Selector::method("call", vec![telos_common::selector::SelectorSlot::Positional; 2]).expect("constructor selector");
    let dispatch_signature = positive.analysis.snapshot.dispatch.resolve_dispatch_on_owner(
        positive.analysis.snapshot.hierarchy.as_ref(),
        &positive.decl("SkipIter"),
        DispatchSide::Class,
        &constructor_selector,
    );
    let telos_semantic::dispatch::DispatchResult::Found(dispatch_signature) = dispatch_signature else {
        panic!("constructor must be present in the class-side dispatch surface");
    };
    assert!(
        dispatch_signature.generics.as_ref().is_some_and(|signature| signature
            .constraints
            .iter()
            .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }))),
        "dispatch signature must preserve constructor constraints: {dispatch_signature:#?}"
    );
    assert_eq!(specialization.conformances.len(), 1, "{specialization:#?}");
    let GenericCallConformanceSource::Forwarded { caller_conformance } = &specialization.conformances[0].source else {
        panic!("expected the trait receiver conformance to be forwarded: {specialization:#?}");
    };
    assert_eq!(
        caller_conformance.subject,
        TypeTerm::SelfType(telos_semantic::types::parameter::SelfTypeTerm {
            owner: positive.decl("Iter"),
            side: DispatchSide::Instance,
            role: telos_semantic::types::parameter::SelfRole::InstanceType,
        })
    );
    assert_eq!(caller_conformance.trait_ref.declaration, positive.decl("Iter"));

    let negative = Fixture::new_allowing_internal_incidents(
        r#"
trait Iter { type Item }
class SkipIter<I> {
  init Self(_ upstream: I) where I |= Iter {}
}
class Probe {
  Self.run<T>(_ upstream: T) -> SkipIter<T> { SkipIter(upstream) }
}
"#,
    );
    negative.assert_diagnostic(DiagnosticCode::GenericConstraintUnsatisfied, 1);
    let run = negative.callable("Probe", "run", DispatchSide::Class);
    let call = negative.expression(run, "SkipIter(upstream)");
    assert!(
        call.call_specialization.is_none(),
        "unproved constructor constraint must not publish runtime evidence: {call:#?}"
    );
}

#[test]
fn dynamic_does_not_discharge_static_conformance_bound() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
trait Printable {
  print -> String
}

class DynamicCaller {
  Self.consume<T>(_ value: T) -> String
    where T |= Printable
  {
    value.print
  }

  Self.run(_ dyn_val: Dynamic) -> String {
    DynamicCaller.consume(dyn_val)
  }
}
"#,
    );

    fixture.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied, 1);
    fixture.assert_no_internal_incidents();
    let run = fixture.callable("DynamicCaller", "run", DispatchSide::Class);
    let call = fixture.expression(run, "DynamicCaller.consume(dyn_val)");
    assert!(
        call.call_specialization.is_none(),
        "a Dynamic-dependent constraint must not publish a call specialization or runtime witness recipe"
    );
}

#[test]
fn generic_evidence_layout_overflow_is_a_checked_failure() {
    use std::collections::BTreeMap;
    use telos_semantic::generic_evidence::{AssumedConformanceEvidence, GenericConformanceKey, GenericEvidenceLayout, GenericEvidenceLayoutError};

    let fixture = Fixture::new(
        r#"
trait Alpha {
  alpha_req -> String
}
"#,
    );

    let alpha_decl = fixture.decl("Alpha");
    let mut conformances = BTreeMap::new();
    let owner = TypeParameterOwner::Declaration(fixture.decl("Alpha"));

    // Create 65537 conformances with this trait
    for i in 0..=65536 {
        let key = GenericConformanceKey::new(
            TypeTerm::Canonical(telos_semantic::types::id::TypeId(i as u32)),
            telos_semantic::traits::TraitRef::new(alpha_decl.clone(), vec![]),
        );
        conformances.insert(
            key.clone(),
            AssumedConformanceEvidence {
                key,
                origin: telos_semantic::generic_evidence::AssumedConformanceOrigin::GenericParameter { owner: owner.clone() },
            },
        );
    }

    let constraints = conformances
        .keys()
        .map(|key| GenericConstraint::Conforms {
            subject: key.subject.clone(),
            trait_ref: key.trait_ref.clone(),
        })
        .collect::<Vec<_>>();
    let surfaces = &fixture.analysis.snapshot.trait_surfaces;
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    assert!(matches!(
        GenericEvidenceEnvironment::try_from_constraints(&constraints, owner.clone(), surfaces),
        Err(GenericEvidenceLayoutError::SlotCapacityExceeded(65536))
    ));
    let left = GenericEvidenceEnvironment::try_from_constraints(&constraints[..32768], owner.clone(), surfaces).unwrap();
    let right = GenericEvidenceEnvironment::try_from_constraints(&constraints[32768..], owner, surfaces).unwrap();
    assert!(matches!(
        left.try_compose(&right, surfaces),
        Err(GenericEvidenceLayoutError::SlotCapacityExceeded(65536))
    ));

    let layout_res = GenericEvidenceLayout::build(&constraints, &fixture.analysis.snapshot.trait_surfaces);
    assert!(
        matches!(layout_res, Err(GenericEvidenceLayoutError::SlotCapacityExceeded(_))),
        "expected SlotCapacityExceeded, got {:?}",
        layout_res
    );
}

#[test]
fn concrete_missing_conformance_is_rejected_at_call_site() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
trait Printable {
  print -> String
}

class NonPrintable {}

class Discharger {
  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

class Probe {
  Self.run() -> String {
    let item = NonPrintable()
    Discharger.display(item)
  }
}
"#,
    );

    fixture.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied, 1);
}

#[test]
fn failed_bounded_call_does_not_contaminate_later_analysis() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
trait Printable {
  print -> String
}

class NonPrintable {}
class ValidPrintable {}

impl Printable for ValidPrintable {
  print -> String { "valid" }
}

class Discharger {
  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

class Probe {
  Self.run() -> String {
    let bad = NonPrintable()
    let _ = Discharger.display(bad)
    let good = ValidPrintable()
    Discharger.display(good)
  }
}
"#,
    );

    // Only the bad call diagnoses unsatisfied generic constraint; good call proceeds cleanly
    fixture.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied, 1);
}

#[test]
fn receiver_owner_evidence_is_published_without_owner_inference() {
    let fixture = Fixture::new(
        r#"
trait Printable { print -> String }
class User { init Self() {} }
impl Printable for User { print -> String { "user" } }
class Container<T> where T |= Printable {
  _val: T
  init Self(_ val: T) { _val = val }
  show() -> String { _val.print }
  combine<U>(_ other: U) -> String where U |= Printable { _val.print + other.print }
}
class Runner {
  Self.run() -> String {
    const c = Container(User())
    let first = c.show()
    c.combine(User())
  }
  Self.forward<U>(_ c: Container<U>) -> String where U |= Printable { c.show() }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let show = fixture.callable("Container", "show", DispatchSide::Instance);
    assert!(
        show.expressions
            .values()
            .any(|expression| matches!(expression.trait_dispatch, Some(telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)))),
        "owner body retains assumed dispatch"
    );
    let run = fixture.callable("Runner", "run", DispatchSide::Class);
    for (name, expected) in [("show", 1), ("combine", 2)] {
        let specialization = run
            .expressions
            .values()
            .filter_map(|expression| expression.call_specialization.as_ref())
            .find(|specialization| matches!(&specialization.callable.selector.base, SelectorBase::Named(selector) if selector == name))
            .expect("receiver-specialized call");
        assert_eq!(specialization.conformances.len(), expected);
        assert_eq!(specialization.bindings.len(), expected);
        assert!(
            specialization
                .conformances
                .iter()
                .all(|binding| matches!(binding.source, telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { .. }))
        );
    }
    let forward = fixture.callable("Runner", "forward", DispatchSide::Class);
    let specialization = forward
        .expressions
        .values()
        .filter_map(|expression| expression.call_specialization.as_ref())
        .next()
        .expect("forwarded owner call");
    assert_eq!(specialization.conformances.len(), 1);
    assert!(matches!(
        specialization.conformances[0].source,
        telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { .. }
    ));
}

/// Control for the already supported non-trait binder path. The classifier
/// is a proper Tuple value type, not a kinded pack expansion parameter.
#[test]
fn callable_pack_value_classifier_retains_lane_domains() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::parameter::GenericParameterMode;
    use telos_semantic::types::store::AnonymousTupleRemainder;

    let fixture = Fixture::new(
        r#"
class Probe {
  Self.retain<G: (*: Type), A: (***: Type), T>(_ value: T) -> T { value }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let signature = snapshot
        .callable_signatures
        .get(&fixture.callable_id("Probe", "retain", DispatchSide::Class))
        .expect("retain signature");
    let generics = signature.generics.as_ref().expect("retain generic signature");
    assert_eq!(generics.parameters.len(), 3);
    let store = &snapshot.store;
    for (index, expected_labeled) in [(0, AnonymousTupleRemainder::None), (1, AnonymousTupleRemainder::Typed(store.type_classifier()))] {
        let parameter = store.type_parameter(generics.parameters[index]);
        assert_eq!(parameter.kind, KindId::TYPE);
        assert_eq!(parameter.mode, GenericParameterMode::Single);
        let classifier = parameter.value_classifier.expect("proper Tuple value classifier");
        let TypeData::Tuple(pack) = store.get(classifier) else {
            panic!("expected Tuple classifier, got {:?}", store.get(classifier));
        };
        assert!(pack.elements.is_empty());
        assert_eq!(pack.positional_remainder, AnonymousTupleRemainder::Typed(store.type_classifier()));
        assert_eq!(pack.labeled_remainder, expected_labeled);
    }
    assert!(store.type_parameter(generics.parameters[2]).value_classifier.is_none());
}

/// Proper Tuple value classifiers in trait headers must not be mistaken for
/// legacy kinded type-pack binders. Generic conformance bounds must retain
/// their static argument identities, even when no runtime witness is needed.
// F007.07a: generalized static trait evidence now owns this acceptance oracle.
#[test]
fn trait_pack_value_classifier_headers_and_symbolic_bounds() {
    use std::sync::Arc;
    use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};

    let source = r#"
trait AcceptPack<G: (*: Type)> {}
trait ApplyPack<G: (*: Type), A: (***: Type)> {}

class Probe {
  Self.retain<G: (*: Type), A: (***: Type), T>(_ value: T) -> T
    where T |= AcceptPack<G>, T |= ApplyPack<G, A>
  {
    value
  }
}
"#;
    let location = SourceLocation {
        source_id: SourceId("/tmp/telos-trait-pack-classifier-bounds.telos".into()),
        display_path: "/tmp/telos-trait-pack-classifier-bounds.telos".into(),
    };
    let mut session = telos_semantic::SemanticWorkspaceSession::new();
    let snapshot = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: location,
            text: Arc::from(source),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("publish pack classifier regression workspace")
        .snapshot;
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);

    let (_, signature) = snapshot
        .callable_signatures
        .iter()
        .find(|(id, _)| {
            id.owner.declaration().name.as_ref() == "Probe"
                && id.side == DispatchSide::Class
                && matches!(&id.selector.base, SelectorBase::Named(name) if name == "retain")
        })
        .expect("retain signature");
    let generics = signature.generics.as_ref().expect("retain generic signature");
    assert_eq!(generics.parameters.len(), 3);
    let store = &snapshot.store;
    let mut counts = Vec::new();
    for constraint in generics.constraints.iter() {
        if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
            assert!(matches!(subject, TypeTerm::Canonical(ty) if matches!(store.get(*ty), TypeData::Parameter(p) if *p == generics.parameters[2])));
            let expected = match trait_ref.declaration.name.as_ref() {
                "AcceptPack" => &generics.parameters[..1],
                "ApplyPack" => &generics.parameters[..2],
                name => panic!("unexpected conformance: {name}"),
            };
            assert_eq!(trait_ref.arguments.len(), expected.len());
            for (argument, parameter) in trait_ref.arguments.iter().zip(expected) {
                assert!(matches!(store.get(*argument), TypeData::Parameter(p) if p == parameter));
            }
            counts.push(expected.len());
        }
    }
    counts.sort_unstable();
    assert_eq!(counts, [1, 2]);
}

/// A repeated contextual projection in a nested nominal application must
/// retain the same lexical conformance evidence at each argument position.
#[test]
fn repeated_associated_projection_in_applied_field_retains_lexical_evidence() {
    let fixture = Fixture::new(
        r#"
trait Site<S> {}
trait Arm<S> |= Site<S> {}
trait Mapping<S, FA: Type -> Type, FR: Type -> Type> {
  type Source: Arm<S>
}
class Invocation<S, At |= Site<S>, Selected |= Arm<S>> {}
class Probe<S, FA: Type -> Type, FR: Type -> Type, Exposed>
  where Exposed |= Mapping<S, FA, FR>
{
  _source: Invocation<S, Exposed::Source, Exposed::Source>
}
"#,
    );
    fixture.assert_no_error_diagnostics();
}
