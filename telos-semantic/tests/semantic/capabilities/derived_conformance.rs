//! Tests for trait generic contracts, derived conformance, and associated projection normalization.

use crate::semantic::support::Fixture;
use telos_semantic::DiagnosticCode;
use telos_semantic::types::parameter::{GenericConstraint, TypeTerm};
use telos_semantic::types::store::TypeData;

#[test]
fn trait_contract_where_self_forms() {
    let fixture = Fixture::new(
        r#"
trait Base {
    type Item
}

trait Sub
    where Self |= Base
{
    type Item
}
"#,
    );

    let sub_decl = fixture.decl("Sub");
    let base_decl = fixture.decl("Base");
    let sub_info = fixture.analysis.snapshot.trait_headers.get(&sub_decl).expect("sub trait header");
    let generics = sub_info.generic_signature.as_ref().expect("generics on Sub");

    assert_eq!(generics.constraints.len(), 1);
    match &generics.constraints[0] {
        GenericConstraint::Conforms { subject, trait_ref } => {
            assert!(matches!(subject, TypeTerm::Canonical(ty) if matches!(fixture.analysis.snapshot.store.get(*ty), TypeData::SelfType(_))));
            assert_eq!(trait_ref.declaration, base_decl);
        }
        other => panic!("expected Conforms constraint, got {:?}", other),
    }
}

#[test]
fn trait_contract_where_self_associated_projection_forms() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where Self::Cursor |= Stepper
{
    type Item
    type Cursor
}
"#,
    );

    let stream_decl = fixture.decl("Stream");
    let stepper_decl = fixture.decl("Stepper");
    let stream_info = fixture.analysis.snapshot.trait_headers.get(&stream_decl).expect("stream trait header");
    let generics = stream_info.generic_signature.as_ref().expect("generics on Stream");

    assert_eq!(generics.constraints.len(), 1);
    match &generics.constraints[0] {
        GenericConstraint::Conforms { subject, trait_ref } => {
            match subject {
                TypeTerm::Canonical(ty) => match fixture.analysis.snapshot.store.get(*ty) {
                    TypeData::AssociatedProjection(proj) => {
                        assert_eq!(proj.trait_ref.declaration, stream_decl);
                        assert_eq!(proj.requirement.owner, stream_decl);
                        assert_eq!(proj.requirement.index, 1); // Iterator is index 1
                        assert!(matches!(fixture.analysis.snapshot.store.get(proj.subject), TypeData::SelfType(_)));
                    }
                    other => panic!("expected AssociatedProjection on Self, got {:?}", other),
                },
                _ => panic!("expected canonical term"),
            }
            assert_eq!(trait_ref.declaration, stepper_decl);
        }
        other => panic!("expected Conforms constraint, got {:?}", other),
    }
}

#[test]
fn exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments() {
    let fixture = Fixture::new(
        r#"
trait Gate<T> { marker -> String }
trait Owner where Self::Item |= Gate<Int> {
    type Item
    owner -> String
}

class Int {}
class Float {}
class Box<T> {}
class Carrier {}

impl Gate<Int> for Box<Int> { marker -> String { "int box" } }
impl Gate<Int> for Box<Float> { marker -> String { "float box" } }
impl Gate<Float> for Box<Int> { marker -> String { "float gate" } }
impl Owner for Carrier {
    type Item = Box<Int>
    owner -> String { "owner" }
}
"#,
    );

    let owner_ref = telos_semantic::traits::TraitRef::new(fixture.decl("Owner"), Vec::new());
    let gate_int_ref = telos_semantic::traits::TraitRef::new(fixture.decl("Gate"), vec![fixture.ty("Int")]);
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let box_int = store.apply_type_form(fixture.ty("Box"), &[fixture.ty("Int")]).expect("Box<Int> application");
    let box_float = store
        .apply_type_form(fixture.ty("Box"), &[fixture.ty("Float")])
        .expect("Box<Float> application");
    let carrier = fixture.ty("Carrier");

    let exact_int_gate = fixture.analysis.snapshot.conformance_index.query_exact(&mut store, box_int, &gate_int_ref);
    let wrong_target_gate = fixture.analysis.snapshot.conformance_index.query_exact(&mut store, box_float, &gate_int_ref);
    let wrong_trait_gate = fixture.analysis.snapshot.conformance_index.query_exact(
        &mut store,
        box_int,
        &telos_semantic::traits::TraitRef::new(fixture.decl("Gate"), vec![fixture.ty("Float")]),
    );
    assert_eq!(exact_int_gate.len(), 1);
    assert_eq!(wrong_target_gate.len(), 1);
    assert_eq!(wrong_trait_gate.len(), 1);

    let owner_key = telos_semantic::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(carrier), owner_ref.clone());
    let mut proof_context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));
    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&owner_key, &mut proof_context);
    let telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(owner_evidence)) =
        proof
    else {
        panic!("expected exact Owner proof with its trait contract discharged, got {proof:?}");
    };

    let normalized_obligation = owner_evidence
        .trait_header_contract
        .iter()
        .find_map(|constraint| match constraint {
            GenericConstraint::Conforms { subject, trait_ref } => Some((subject, trait_ref)),
            _ => None,
        })
        .expect("instantiated Gate conformance obligation");
    assert_eq!(normalized_obligation.0, &TypeTerm::Canonical(box_int));
    assert_eq!(normalized_obligation.1, &gate_int_ref);

    let header_proofs = owner_evidence
        .trait_header_conformance_proofs
        .as_ref()
        .expect("proof-complete exact evidence publishes header proofs");
    let expected_key = telos_semantic::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(box_int), gate_int_ref);
    assert_eq!(header_proofs.len(), 1);
    let telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(selected_gate) =
        header_proofs.get(&expected_key).expect("canonical Box<Int> |= Gate<Int> proof")
    else {
        panic!("expected direct exact prerequisite evidence");
    };
    assert_eq!(selected_gate.source_head, exact_int_gate[0].head_id);
    assert_ne!(selected_gate.source_head, wrong_target_gate[0].head_id);
    assert_ne!(selected_gate.source_head, wrong_trait_gate[0].head_id);
    assert!(!header_proofs.contains_key(&telos_semantic::generic_evidence::GenericConformanceKey::new(
        TypeTerm::Canonical(box_float),
        expected_key.trait_ref.clone(),
    )));
    assert!(!header_proofs.contains_key(&telos_semantic::generic_evidence::GenericConformanceKey::new(
        TypeTerm::Canonical(box_int),
        telos_semantic::traits::TraitRef::new(fixture.decl("Gate"), vec![fixture.ty("Float")]),
    )));
}

#[test]
fn header_witness_entry_forwards_canonical_self_argument_to_lexical_self_coordinate() {
    use telos_semantic::generic_evidence::{GenericEvidenceEnvironment, HeaderWitnessEntrySource};
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::parameter::{SelfRole, SelfTypeTerm};
    use telos_semantic::types::substitution::TypeSubstitution;

    let fixture = Fixture::new(
        r#"
trait Cursor {
    next -> Int
}

trait Iterable
    where Self::Cursor |= Cursor
{
    type Cursor
}

class Helper {
    Self.consume<I>(_ source: I) -> Int
        where I |= Iterable
    {
        0
    }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let iterable = fixture.decl("Iterable");
    let surface = snapshot.trait_surfaces.get(&iterable).expect("Iterable surface");
    let caller =
        GenericEvidenceEnvironment::try_for_trait_default(surface, snapshot.store.as_ref(), &snapshot.trait_surfaces).expect("trait-default lexical evidence");

    let consume = fixture.callable("Helper", "consume", DispatchSide::Class);
    let generics = snapshot
        .callable_signatures
        .get(&consume.callable)
        .and_then(|signature| signature.generics.as_ref())
        .expect("consume generics");
    let callee =
        GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces).expect("callee evidence");

    let self_term = SelfTypeTerm {
        owner: iterable,
        side: DispatchSide::Instance,
        role: SelfRole::InstanceType,
    };
    let mut store = snapshot.store.as_ref().clone();
    let self_type = store.self_type(self_term.clone());
    let mut substitution = TypeSubstitution::new();
    substitution.bind(generics.parameters[0], self_type);

    let cancellation = CancellationToken::new();
    let caller_layout = caller
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &cancellation)
        .expect("caller header layout");
    let plan = callee
        .plan_header_witness_entry(&caller, &substitution, snapshot, &mut store, &mut QueryBudget::default(), &cancellation)
        .expect("Self-specialized header entry must forward");

    assert_eq!(plan.layout().direct_len(), callee.len());
    assert_eq!(plan.entries().len(), caller_layout.slots().len());
    for (entry, (caller_coordinate, caller_slot)) in plan.entries().iter().zip(caller_layout.slots()) {
        assert_eq!(
            entry.source,
            HeaderWitnessEntrySource::Forwarded {
                caller_coordinate: caller_coordinate.clone(),
                caller_slot: *caller_slot,
            }
        );
        assert_eq!(
            caller_coordinate.header.source.subject,
            TypeTerm::SelfType(self_term.clone()),
            "lexical caller authority must retain owner-relative Self identity"
        );
    }
}

#[test]
fn exact_header_witness_materializes_marker_source_and_correlated_prerequisite() {
    use telos_semantic::generic_evidence::{GenericEvidenceEnvironment, HeaderWitnessMaterializationError as E};
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::substitution::TypeSubstitution;

    let fixture = Fixture::new(
        r#"
trait Gate<T> { marker -> String }
trait Owner<T> where Self::Item |= Gate<T>, Self::Other |= Gate<T> {
    type Item
    type Other
}

class Int {}
class Float {}
class Box<T> {}
class Carrier {}
class Unrelated {}

impl Gate<Int> for Box<Int> { marker -> String { "right" } }
impl Gate<Int> for Box<Float> { marker -> String { "wrong subject" } }
impl Gate<Float> for Box<Int> { marker -> String { "wrong argument" } }
impl Gate<Float> for Box<Float> { marker -> String { "other subject and argument" } }
impl Owner<Int> for Carrier {
    type Item = Box<Int>
    type Other = Box<Float>
}
impl Owner<Float> for Carrier {
    type Item = Box<Int>
    type Other = Box<Float>
}

class Probe {
    Self.check<S, T>(_ value: S) -> S where S |= Owner<T> { value }
    Self.replay<R, U>(_ value: R) -> R where R |= Gate<U>, R |= Owner<U> { value }
    Self.both<S, T, R, U>(_ first: S, _ second: R) -> S where R |= Gate<U>, S |= Owner<T>, R |= Owner<U> { first }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let callable = fixture.callable("Probe", "check", telos_semantic::identity::DispatchSide::Class);
    let generics = snapshot.callable_signatures.get(&callable.callable).unwrap().generics.as_ref().unwrap();
    let env = GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let mut store = snapshot.store.as_ref().clone();
    let cancellation = CancellationToken::new();
    let layout = env
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &cancellation)
        .unwrap();
    assert!(env.layout().is_empty(), "marker source has no direct requirements");
    assert_eq!(layout.slots().len(), 2);
    let GenericConstraint::Conforms {
        subject: TypeTerm::Canonical(subject),
        trait_ref,
    } = &generics.constraints[0]
    else {
        panic!("expected canonical lexical source");
    };
    let item_projection = store.associated_projection(
        *subject,
        trait_ref.clone(),
        telos_semantic::traits::AssociatedTypeRequirementId::new(fixture.decl("Owner"), 0),
    );
    let (coordinate, item_slot) = layout
        .slots()
        .iter()
        .find(|(coordinate, _)| coordinate.header.instantiated.subject == TypeTerm::Canonical(item_projection))
        .expect("Item header coordinate");
    let coordinate = coordinate.clone();
    let (other_coordinate, other_slot) = layout
        .slots()
        .iter()
        .find(|(candidate, _)| candidate.header.constraint_index != coordinate.header.constraint_index)
        .expect("distinct Other header coordinate");
    let other_coordinate = other_coordinate.clone();
    let mut substitution = TypeSubstitution::new();
    substitution.bind(generics.parameters[0], fixture.ty("Carrier"));
    substitution.bind(generics.parameters[1], fixture.ty("Int"));
    #[allow(clippy::result_large_err)]
    let materialize = |store: &mut telos_semantic::types::store::TypeStore, coordinate: &_, substitution: &_, budget: &mut _, cancel: &_| {
        env.materialize_exact_header_witness(coordinate, substitution, snapshot, store, budget, cancel)
    };
    let witness = materialize(&mut store, &coordinate, &substitution, &mut QueryBudget::default(), &cancellation).unwrap();
    let box_int = store.apply_type_form(fixture.ty("Box"), &[fixture.ty("Int")]).unwrap();
    assert_eq!(witness.slot, *item_slot);
    assert!(witness.source.requirements.is_empty());
    assert_eq!(witness.source.exact_target, fixture.ty("Carrier"));
    assert_eq!(witness.prerequisite.exact_target, box_int);
    assert_eq!(&*witness.prerequisite.exact_trait_ref.arguments, &[fixture.ty("Int")]);
    assert_eq!(witness.requirement, coordinate.requirement);
    assert_eq!(witness.selection, *witness.prerequisite.requirements.get(&witness.requirement).unwrap());
    let expected = snapshot
        .conformance_index
        .query_exact(&mut store, box_int, &witness.prerequisite.exact_trait_ref);
    assert_eq!(expected.len(), 1);
    assert_eq!(witness.prerequisite.source_head, expected[0].head_id);

    let other_subject = materialize(&mut store, &other_coordinate, &substitution, &mut QueryBudget::default(), &cancellation).unwrap();
    let box_float = store.apply_type_form(fixture.ty("Box"), &[fixture.ty("Float")]).unwrap();
    assert_eq!(other_subject.slot, *other_slot);
    assert_ne!(witness.slot, other_subject.slot);
    assert_eq!(other_subject.prerequisite.exact_target, box_float);
    assert_eq!(other_subject.requirement, witness.requirement);
    assert_eq!(other_subject.prerequisite.exact_trait_ref, witness.prerequisite.exact_trait_ref);
    assert_ne!(other_subject.prerequisite.source_head, witness.prerequisite.source_head);

    // Entry construction must publish the whole suffix in layout order,
    // retaining each lexical coordinate and its own concrete proof.
    use telos_semantic::generic_evidence::HeaderWitnessEntrySource as Source;
    let empty = GenericEvidenceEnvironment::empty();
    let exact = env
        .plan_header_witness_entry(&empty, &substitution, snapshot, &mut store, &mut QueryBudget::default(), &cancellation)
        .unwrap();
    assert_eq!(exact.layout(), &layout);
    assert_eq!(exact.entries().len(), 2);
    for (entry, (coordinate, slot)) in exact.entries().iter().zip(layout.slots()) {
        assert_eq!((&entry.coordinate, entry.slot), (coordinate, *slot));
        let Source::Exact(materialized) = &entry.source else {
            panic!("expected exact proof");
        };
        assert_eq!(
            materialized,
            &materialize(&mut store, coordinate, &substitution, &mut QueryBudget::default(), &cancellation).unwrap()
        );
    }
    // Exercise the checked-source lane independently of closed discovery.
    let checked_source = telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(witness.source.clone());
    let checked_sources = std::collections::BTreeMap::from([(checked_source.key(), checked_source.clone())]);
    let evidenced = env
        .plan_header_witness_entry_with_source_evidence(
            &empty,
            &substitution,
            &checked_sources,
            snapshot,
            &mut store,
            &mut QueryBudget::default(),
            &cancellation,
        )
        .unwrap();
    assert_eq!(evidenced.layout(), &layout);
    for (entry, expected) in evidenced.entries().iter().zip(exact.entries()) {
        let Source::Evidenced(actual) = &entry.source else {
            panic!("expected checked source transport");
        };
        let Source::Exact(expected) = &expected.source else {
            panic!("expected exact baseline");
        };
        assert_eq!(actual.source, checked_source);
        assert_eq!(
            actual.prerequisite,
            telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(expected.prerequisite.clone())
        );
        assert_eq!(actual.selection, expected.selection);
        assert_eq!(actual.requirement, expected.requirement);
    }
    let replay = fixture.callable("Probe", "replay", telos_semantic::identity::DispatchSide::Class);
    let replay_generics = snapshot.callable_signatures.get(&replay.callable).unwrap().generics.as_ref().unwrap();
    let caller =
        GenericEvidenceEnvironment::try_from_constraints(&replay_generics.constraints, replay_generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let mut forwarding = TypeSubstitution::new();
    for (&callee_parameter, &caller_parameter) in generics.parameters.iter().zip(replay_generics.parameters.iter()) {
        forwarding.bind(callee_parameter, store.find_parameter_form(caller_parameter).unwrap());
    }
    let caller_layout = caller
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &cancellation)
        .unwrap();
    assert_eq!(caller_layout.direct_len(), 1);
    let mut budget = QueryBudget::default();
    let forwarded = env
        .plan_header_witness_entry(&caller, &forwarding, snapshot, &mut store, &mut budget, &cancellation)
        .unwrap();
    assert_eq!(forwarded.layout(), &layout);
    for (entry, (caller_coordinate, caller_slot)) in forwarded.entries().iter().zip(caller_layout.slots()) {
        assert_eq!(
            entry.source,
            Source::Forwarded {
                caller_coordinate: caller_coordinate.clone(),
                caller_slot: *caller_slot
            }
        );
        assert_eq!(entry.slot + 1, *caller_slot);
        assert_eq!(entry.coordinate.header.constraint_index, caller_coordinate.header.constraint_index);
        assert_ne!(entry.coordinate.header.source, caller_coordinate.header.source);
    }
    // A direct witness for another proposition cannot stand in for the
    // header source, even when it uses the same subject and trait argument.
    let unrelated =
        GenericEvidenceEnvironment::try_from_constraints(&replay_generics.constraints[..1], replay_generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    assert_eq!(
        env.plan_header_witness_entry(&unrelated, &forwarding, snapshot, &mut store, &mut QueryBudget::default(), &cancellation),
        Err(E::UnresolvedSource)
    );
    // Branch-local source proof is not an entry witness even if its
    // proposition exactly matches a source coordinate.
    let mut facts = telos_semantic::proof_fact::ProofFactSet::new();
    facts.insert_positive(
        telos_semantic::proof_fact::ProofFact::Conforms {
            key: caller_layout.slots()[0].0.header.source.clone(),
        },
        telos_semantic::identity::ExpressionId::new(telos_semantic::identity::BodyId(8), telos_semantic::identity::LocalExpressionId(1)),
    );
    let branch = unrelated.with_branch_assumptions(&facts);
    assert_eq!(
        env.plan_header_witness_entry(&branch, &forwarding, snapshot, &mut store, &mut QueryBudget::default(), &cancellation),
        Err(E::UnresolvedSource)
    );

    // A single entry may mix independently selected exact witnesses with
    // forwarded witnesses. The direct prefix remains separate.
    let both = fixture.callable("Probe", "both", telos_semantic::identity::DispatchSide::Class);
    let both_generics = snapshot.callable_signatures.get(&both.callable).unwrap().generics.as_ref().unwrap();
    let both_env = GenericEvidenceEnvironment::try_from_constraints(&both_generics.constraints, both_generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let mut mixed = TypeSubstitution::new();
    mixed.bind(both_generics.parameters[0], fixture.ty("Carrier"));
    mixed.bind(both_generics.parameters[1], fixture.ty("Int"));
    mixed.bind(both_generics.parameters[2], store.find_parameter_form(replay_generics.parameters[0]).unwrap());
    mixed.bind(both_generics.parameters[3], store.find_parameter_form(replay_generics.parameters[1]).unwrap());
    let mixed_plan = both_env
        .plan_header_witness_entry(&caller, &mixed, snapshot, &mut store, &mut QueryBudget::default(), &cancellation)
        .unwrap();
    assert_eq!(mixed_plan.layout().direct_len(), 1);
    assert_eq!(mixed_plan.entries().len(), 4);
    let exact_subject = TypeTerm::Canonical(store.find_parameter_form(both_generics.parameters[0]).unwrap());
    let mut exact_count = 0;
    let mut forwarded_count = 0;
    for (entry, (coordinate, slot)) in mixed_plan.entries().iter().zip(mixed_plan.layout().slots()) {
        assert_eq!((&entry.coordinate, entry.slot), (coordinate, *slot));
        let same_ordinal = |expected: &&telos_semantic::generic_evidence::HeaderWitnessEntry| {
            expected.coordinate.header.constraint_index == coordinate.header.constraint_index && expected.coordinate.requirement == coordinate.requirement
        };
        if coordinate.header.source.subject == exact_subject {
            let expected = exact.entries().iter().find(same_ordinal).unwrap();
            let (Source::Exact(actual), Source::Exact(expected)) = (&entry.source, &expected.source) else {
                panic!("expected independently proven exact witness");
            };
            assert_eq!(actual.source, expected.source);
            assert_eq!(actual.prerequisite, expected.prerequisite);
            assert_eq!(actual.selection, expected.selection);
            assert_eq!(actual.slot, *slot);
            exact_count += 1;
        } else {
            let expected = forwarded.entries().iter().find(same_ordinal).unwrap();
            assert_eq!(entry.source, expected.source);
            forwarded_count += 1;
        }
    }
    assert_eq!((exact_count, forwarded_count), (2, 2));
    // Deliberately place the concrete source before the unresolved source
    // in an explicit lexical contract. Failure of the later source must
    // invalidate the whole plan, not return the two already proven slots.
    let mut ordered = both_generics.constraints.to_vec();
    ordered.sort_by_key(|constraint| !matches!(constraint, GenericConstraint::Conforms { subject, .. } if *subject == exact_subject));
    let ordered_env = GenericEvidenceEnvironment::try_from_constraints(&ordered, both_generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let ordered_layout = ordered_env
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &cancellation)
        .unwrap();
    assert_eq!(ordered_layout.slots()[0].0.header.source.subject, exact_subject);
    assert_eq!(
        ordered_env.plan_header_witness_entry(&unrelated, &mixed, snapshot, &mut store, &mut QueryBudget::default(), &cancellation),
        Err(E::UnresolvedSource)
    );
    let mut insufficient = QueryBudget::new(budget.steps_taken - 1);
    assert!(matches!(
        env.plan_header_witness_entry(&caller, &forwarding, snapshot, &mut store, &mut insufficient, &cancellation),
        Err(E::Layout(telos_semantic::generic_evidence::HeaderWitnessLayoutError::BudgetExceeded(_)))
    ));
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert!(matches!(
        env.plan_header_witness_entry(&caller, &forwarding, snapshot, &mut store, &mut QueryBudget::default(), &cancelled),
        Err(E::Layout(telos_semantic::generic_evidence::HeaderWitnessLayoutError::Cancelled))
    ));

    // Same source type, different trait argument: select the other actual
    // prerequisite rather than reusing the first specialization.
    let mut other = TypeSubstitution::new();
    other.bind(generics.parameters[0], fixture.ty("Carrier"));
    other.bind(generics.parameters[1], fixture.ty("Float"));
    let other_witness = materialize(&mut store, &coordinate, &other, &mut QueryBudget::default(), &cancellation).unwrap();
    assert_eq!(&*other_witness.prerequisite.exact_trait_ref.arguments, &[fixture.ty("Float")]);
    assert_ne!(witness.prerequisite.source_head, other_witness.prerequisite.source_head);

    let mut forged = coordinate.clone();
    forged.header.constraint_index = other_coordinate.header.constraint_index;
    assert_eq!(
        materialize(&mut store, &forged, &substitution, &mut QueryBudget::default(), &cancellation),
        Err(E::MissingCoordinate)
    );
    forged = coordinate.clone();
    forged.header.instantiated.subject = TypeTerm::Canonical(fixture.ty("Carrier"));
    assert_eq!(
        materialize(&mut store, &forged, &substitution, &mut QueryBudget::default(), &cancellation),
        Err(E::MissingCoordinate)
    );
    forged = coordinate.clone();
    forged.requirement.owner = fixture.decl("Owner");
    assert_eq!(
        materialize(&mut store, &forged, &substitution, &mut QueryBudget::default(), &cancellation),
        Err(E::MissingCoordinate)
    );
    assert_eq!(
        materialize(&mut store, &coordinate, &TypeSubstitution::new(), &mut QueryBudget::default(), &cancellation),
        Err(E::UnresolvedSource)
    );
    let mut absent = TypeSubstitution::new();
    absent.bind(generics.parameters[0], fixture.ty("Unrelated"));
    absent.bind(generics.parameters[1], fixture.ty("Int"));
    assert!(matches!(
        materialize(&mut store, &coordinate, &absent, &mut QueryBudget::default(), &cancellation),
        Err(E::SourceProof(_))
    ));
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert!(matches!(
        materialize(&mut store, &coordinate, &substitution, &mut QueryBudget::default(), &cancelled),
        Err(E::Layout(telos_semantic::generic_evidence::HeaderWitnessLayoutError::Cancelled))
    ));
    assert!(matches!(
        materialize(&mut store, &coordinate, &substitution, &mut QueryBudget::new(0), &cancellation),
        Err(E::Layout(telos_semantic::generic_evidence::HeaderWitnessLayoutError::BudgetExceeded(_)))
    ));
}

#[test]
fn trait_contract_qualified_nested_projection_forms() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}
"#,
    );

    let stream_decl = fixture.decl("Stream");
    let stepper_decl = fixture.decl("Stepper");
    let stream_info = fixture.analysis.snapshot.trait_headers.get(&stream_decl).expect("stream trait header");
    let generics = stream_info.generic_signature.as_ref().expect("generics on Stream");

    assert_eq!(generics.constraints.len(), 2);
    let mut found_conforms = false;
    let mut found_equiv = false;

    for constraint in &generics.constraints {
        match constraint {
            GenericConstraint::Conforms { subject: _, trait_ref } => {
                assert_eq!(trait_ref.declaration, stepper_decl);
                found_conforms = true;
            }
            GenericConstraint::Equivalent { left, right } => {
                // One side should be < <Self as Stream>::Iterator as Stepper>::Item
                // The other side should be <Self as Stream>::Item
                let mut found_nested = false;
                let mut found_stream_item = false;
                for term in [left, right] {
                    if let TypeTerm::Canonical(ty) = term {
                        match fixture.analysis.snapshot.store.get(*ty) {
                            TypeData::AssociatedProjection(proj) => {
                                if proj.trait_ref.declaration == stepper_decl {
                                    assert_eq!(proj.requirement.owner, stepper_decl);
                                    assert_eq!(proj.requirement.index, 0); // Item is index 0 in Stepper
                                    // Subject of stepper projection is <Self as Stream>::Iterator
                                    match fixture.analysis.snapshot.store.get(proj.subject) {
                                        TypeData::AssociatedProjection(inner_proj) => {
                                            assert_eq!(inner_proj.trait_ref.declaration, stream_decl);
                                            assert_eq!(inner_proj.requirement.owner, stream_decl);
                                            assert_eq!(inner_proj.requirement.index, 1); // Iterator is index 1 in Stream
                                            found_nested = true;
                                        }
                                        other => panic!("expected inner AssociatedProjection, got {:?}", other),
                                    }
                                } else if proj.trait_ref.declaration == stream_decl {
                                    assert_eq!(proj.requirement.owner, stream_decl);
                                    assert_eq!(proj.requirement.index, 0); // Item is index 0 in Stream
                                    assert!(matches!(fixture.analysis.snapshot.store.get(proj.subject), TypeData::SelfType(_)));
                                    found_stream_item = true;
                                }
                            }
                            other => panic!("unexpected term: {:?}", other),
                        }
                    }
                }
                assert!(found_nested, "expected nested projection term");
                assert!(found_stream_item, "expected Self::Item projection term");
                assert!(left <= right, "Equality must be canonically oriented");
                found_equiv = true;
            }
            other => panic!("unexpected constraint: {:?}", other),
        }
    }

    assert!(found_conforms);
    assert!(found_equiv);
}

#[test]
fn trait_contract_constraint_order_is_canonical() {
    let fixture1 = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}
"#,
    );

    let fixture2 = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        <Self::Cursor as Stepper>::Item == Self::Item,
        Self::Cursor |= Stepper
{
    type Item
    type Cursor
}
"#,
    );

    let s1 = fixture1.analysis.snapshot.trait_headers.get(&fixture1.decl("Stream")).unwrap();
    let s2 = fixture2.analysis.snapshot.trait_headers.get(&fixture2.decl("Stream")).unwrap();

    let sig1 = s1.generic_signature.as_ref().unwrap();
    let sig2 = s2.generic_signature.as_ref().unwrap();

    assert_eq!(sig1.constraints, sig2.constraints);
}

#[test]
fn trait_contract_unknown_own_associated_projection_diagnoses() {
    let fixture = Fixture::new(
        r#"
trait Stream
    where Self::UnknownType |= Stream
{
    type Item
}
"#,
    );

    let diags = fixture.diagnostics(DiagnosticCode::AssociatedTypeUnknown);
    assert!(
        !diags.is_empty(),
        "expected AssociatedTypeUnknown diagnostic, got: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
}

#[test]
fn trait_contract_does_not_require_associated_declaration_bound_syntax() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Iterate
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}
"#,
    );

    let diags = &fixture.analysis.snapshot.diagnostics;
    assert!(diags.is_empty(), "expected clean analysis without inline bound syntax, got: {:?}", diags);
}

#[test]
fn explicit_trait_contract_validates_successfully() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}

class IntStepper {}

impl Stepper for IntStepper {
    type Item = Int
}

class IntStream {}

impl Stream for IntStream {
    type Item = Int
    type Cursor = IntStepper
}
"#,
    );

    let diags = &fixture.analysis.snapshot.diagnostics;
    assert!(diags.is_empty(), "expected valid explicit contract to have no diagnostics, got: {:?}", diags);
}

#[test]
fn trait_contract_rejects_nonconforming_associated_iterator() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}

class NotStepper {}

class BadStream {}

impl Stream for BadStream {
    type Item = Int
    type Cursor = NotStepper
}
"#,
    );

    let diags = fixture.diagnostics(DiagnosticCode::ImplConformanceIncomplete);
    assert!(
        !diags.is_empty(),
        "expected ImplConformanceIncomplete diagnostic for non-conforming associated iterator, got: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
}

#[test]
fn trait_contract_rejects_associated_item_mismatch() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}

class StringStepper {}

impl Stepper for StringStepper {
    type Item = String
}

class BadStream {}

impl Stream for BadStream {
    type Item = Int
    type Cursor = StringStepper
}
"#,
    );

    let diags = fixture.diagnostics(DiagnosticCode::ImplConformanceIncomplete);
    assert!(
        !diags.is_empty(),
        "expected ImplConformanceIncomplete diagnostic for mismatched Item, got: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
}

#[test]
fn header_assumed_dispatch_retains_projection_coordinate_and_direct_precedence() {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};

    let fixture = Fixture::new(
        r#"
trait Stepper { next -> String }
trait Stream where Self::Cursor |= Stepper { type Cursor }

class Inspector {
    Self.read<S>(_ cursor: <S as Stream>::Cursor) -> String where S |= Stream {
        cursor.next
    }
    Self.direct<S>(_ cursor: <S as Stream>::Cursor) -> String where S |= Stream, <S as Stream>::Cursor |= Stepper {
        cursor.next
    }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let read = fixture.callable("Inspector", "read", DispatchSide::Class);
    let expression = fixture.expression(read, "cursor.next");
    let Some(TraitDispatchSite::HeaderAssumed { coordinate, signature }) = &expression.trait_dispatch else {
        panic!("expected explicit header dispatch, got {:?}", expression.trait_dispatch);
    };
    assert_eq!(coordinate.header.source.trait_ref.declaration, fixture.decl("Stream"));
    assert_eq!(coordinate.header.instantiated.trait_ref.declaration, fixture.decl("Stepper"));
    assert_eq!(coordinate.header.constraint_index, 0);
    assert_eq!(coordinate.requirement.selector.encode(), "next");
    assert_eq!(signature.callable, coordinate.requirement.source_callable());
    let generics = snapshot.callable_signatures.get(&read.callable).unwrap().generics.as_ref().unwrap();
    let environment = GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let mut store = snapshot.store.as_ref().clone();
    let layout = environment
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &CancellationToken::new())
        .unwrap();
    assert_eq!(layout.direct_len(), 0);
    assert_eq!(layout.slot_for(coordinate), Some(0));
    assert_eq!(layout.headers(), std::slice::from_ref(&coordinate.header));
    assert!(
        matches!(
            telos_semantic::static_callable::checked_call(expression, expression.range),
            Err(telos_semantic::static_callable::StaticBlockReason::MissingAuthority)
        ),
        "header dispatch must not degrade to a direct static call"
    );

    let direct = fixture.callable("Inspector", "direct", DispatchSide::Class);
    assert!(matches!(
        fixture.expression(direct, "cursor.next").trait_dispatch,
        Some(TraitDispatchSite::Assumed(_))
    ));
}

#[test]
fn header_assumed_dispatch_preserves_nested_associated_result() {
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    let fixture = Fixture::new(
        r#"
class Wrapped<T> {}
trait Stepper {
    type Item
    next -> Wrapped<Self::Item>
}
trait Stream where Self::Cursor |= Stepper, <Self::Cursor as Stepper>::Item == Self::Item {
    type Item
    type Cursor
}
class Inspector {
    Self.read<S>(_ cursor: <S as Stream>::Cursor) -> Wrapped<<S as Stream>::Item> where S |= Stream {
        cursor.next
    }
    Self.direct<S>(_ cursor: S) -> Wrapped<<S as Stepper>::Item> where S |= Stepper {
        cursor.next
    }
}
"#,
    );
    for name in ["read", "direct"] {
        let callable = fixture.callable("Inspector", name, DispatchSide::Class);
        let expr = fixture.expression(callable, "cursor.next");
        let store = &fixture.analysis.snapshot.store;
        eprintln!(
            "NESTED {name}: {:?} {:?} diagnostics={:?}",
            expr.knowledge,
            expr.knowledge.ty().map(|ty| store.format_type(ty)),
            fixture.analysis.snapshot.diagnostics
        );
        assert!(expr.knowledge.ty().is_some(), "{name}: unresolved result");
        assert!(matches!(
            &expr.trait_dispatch,
            Some(TraitDispatchSite::HeaderAssumed { .. } | TraitDispatchSite::Assumed(_))
        ));
    }
    fixture.assert_no_error_diagnostics();
}

#[test]
fn header_assumed_dispatch_chains_cursor_and_item_equality() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
    next -> Option<Self::Item>
}
trait Stream where Self::Cursor |= Stepper, <Self::Cursor as Stepper>::Item == Self::Item {
    type Item
    type Cursor
    iter -> Self::Cursor
}
class Sink<T> {
    adding(_ value: T) -> Sink<T> { self }
    Self.read<S>(_ source: S, _ initial: Sink<T>) -> Sink<T> where S |= Stream, <S as Stream>::Item == T {
        let mut result = initial
        let mut cursor = source.iter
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
    let read = fixture.callable("Sink", "read", telos_semantic::identity::DispatchSide::Class);
    let store = &fixture.analysis.snapshot.store;
    for name in ["cursor", "step", "value"] {
        let binding = fixture.binding(read, name);
        eprintln!("CHAIN {name}: {:?}", binding.current.ty().map(|ty| store.format_type(ty)));
    }
    let value = fixture.binding(read, "value").current.ty().expect("unwrapped item");
    let signature = fixture.analysis.snapshot.declarations.generic_signature(&fixture.decl("Sink")).unwrap();
    let mut store = store.as_ref().clone();
    let expected = store.parameter_form(signature.parameters[0]);
    assert_eq!(value, expected, "item did not retain its lexical equality: {}", store.format_type(value));
}

#[test]
fn header_assumed_dispatch_does_not_choose_between_distinct_requirements() {
    let fixture = Fixture::new(
        r#"
trait First { next -> String }
trait Second { next -> String }
trait Stream where Self::Cursor |= First, Self::Cursor |= Second { type Cursor }
class Inspector {
    Self.read<S>(_ cursor: <S as Stream>::Cursor) -> String where S |= Stream {
        cursor.next
    }
}
"#,
    );
    assert!(
        !fixture.diagnostics(DiagnosticCode::TraitDispatchAmbiguous).is_empty(),
        "distinct header requirement candidates cannot be selected by layout order: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let read = fixture.callable("Inspector", "read", telos_semantic::identity::DispatchSide::Class);
    assert!(fixture.expression(read, "cursor.next").trait_dispatch.is_none());
}

#[test]
fn assumed_trait_evidence_entails_associated_conformance() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
    next -> Self::Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}

class Inspector {
    Self.check<S>(_ stream: S) -> Dynamic
        where S |= Stream
    {
        nil
    }
}
"#,
    );

    let inspector = fixture.callable("Inspector", "check", telos_semantic::identity::DispatchSide::Class);
    let signature = fixture.analysis.snapshot.callable_signatures.get(&inspector.callable).expect("signature");
    let generics = signature.generics.as_ref().expect("generics");
    let stream_decl = fixture.decl("Stream");
    let stepper_decl = fixture.decl("Stepper");

    let env = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &generics.constraints,
        telos_semantic::types::parameter::TypeParameterOwner::Callable(inspector.callable.clone()),
        &fixture.analysis.snapshot.trait_surfaces,
    )
    .expect("env");

    let GenericConstraint::Conforms { subject: s_term, .. } = &generics.constraints[0] else {
        panic!("expected Conforms constraint");
    };
    let TypeTerm::Canonical(s_ty) = *s_term else {
        panic!("expected canonical term")
    };

    let mut store = fixture.analysis.snapshot.store.as_ref().clone();
    let s_iter_proj = store.associated_projection(
        s_ty,
        telos_semantic::traits::TraitRef::new(stream_decl.clone(), Vec::new()),
        telos_semantic::traits::AssociatedTypeRequirementId::new(stream_decl, 1),
    );

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(
        TypeTerm::Canonical(s_iter_proj),
        telos_semantic::traits::TraitRef::new(stepper_decl, Vec::new()),
    );

    // The source trait has only associated types: its direct runtime layout
    // is empty, but its declared header authenticates a behavioral witness
    // on the distinct cursor subject.
    use telos_semantic::generic_evidence::GenericConformanceKey;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    assert!(env.layout().is_empty());
    let layout = env
        .plan_header_witness_layout(
            &mut store,
            &fixture.analysis.snapshot.trait_surfaces,
            &mut QueryBudget::default(),
            &CancellationToken::new(),
        )
        .expect("source-derived header layout");
    assert_eq!(layout.direct_len(), 0);
    assert_eq!(layout.slots().len(), 1);
    let (coordinate, slot) = &layout.slots()[0];
    let GenericConstraint::Conforms { subject, trait_ref } = &generics.constraints[0] else {
        unreachable!()
    };
    assert_eq!(coordinate.header.source, GenericConformanceKey::new(subject.clone(), trait_ref.clone()));
    assert_eq!(coordinate.header.constraint_index, 0);
    assert_eq!(coordinate.header.instantiated, key);
    assert_eq!(coordinate.requirement.selector.encode(), "next");
    assert_eq!(*slot, 0);

    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        Some(&env),
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    use telos_semantic::generic_evidence::{AssumedConformanceOrigin, GenericConformanceEvidence, GenericConformanceProof, HeaderAssumptionSource};
    let GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(assumed)) = proof else {
        panic!("expected assumed Stream to entail cursor |= Stepper, got: {proof:?}");
    };
    assert_eq!(assumed.key, key);
    let AssumedConformanceOrigin::Header { coordinate: published, source } = &assumed.origin else {
        panic!("header proof must not erase its source path");
    };
    assert_eq!(published.as_ref(), &coordinate.header);
    assert_eq!(source, &HeaderAssumptionSource::GenericParameter { owner: generics.owner.clone() });
    assert!(!assumed.has_direct_runtime_authority());
    assert!(assumed.branch_dependency().is_none());
}

#[test]
fn assumed_trait_evidence_entails_associated_equality() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}

class Inspector {
    Self.check<S>(_ stream: S) -> Dynamic
        where S |= Stream
    {
        nil
    }
}
"#,
    );

    let inspector = fixture.callable("Inspector", "check", telos_semantic::identity::DispatchSide::Class);
    let signature = fixture.analysis.snapshot.callable_signatures.get(&inspector.callable).expect("signature");
    let generics = signature.generics.as_ref().expect("generics");
    let stream_decl = fixture.decl("Stream");
    let stepper_decl = fixture.decl("Stepper");

    let env = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &generics.constraints,
        telos_semantic::types::parameter::TypeParameterOwner::Callable(inspector.callable.clone()),
        &fixture.analysis.snapshot.trait_surfaces,
    )
    .expect("env");

    let GenericConstraint::Conforms { subject: s_term, .. } = &generics.constraints[0] else {
        panic!("expected Conforms constraint");
    };
    let TypeTerm::Canonical(s_ty) = *s_term else {
        panic!("expected canonical term")
    };

    let mut store = fixture.analysis.snapshot.store.as_ref().clone();

    // Left: <<S as Stream>::Iterator as Stepper>::Item
    let s_iter_proj = store.associated_projection(
        s_ty,
        telos_semantic::traits::TraitRef::new(stream_decl.clone(), Vec::new()),
        telos_semantic::traits::AssociatedTypeRequirementId::new(stream_decl.clone(), 1),
    );
    let nested_item_proj = store.associated_projection(
        s_iter_proj,
        telos_semantic::traits::TraitRef::new(stepper_decl.clone(), Vec::new()),
        telos_semantic::traits::AssociatedTypeRequirementId::new(stepper_decl, 0),
    );

    // Right: <S as Stream>::Item
    let stream_item_proj = store.associated_projection(
        s_ty,
        telos_semantic::traits::TraitRef::new(stream_decl.clone(), Vec::new()),
        telos_semantic::traits::AssociatedTypeRequirementId::new(stream_decl, 0),
    );

    let constraint = GenericConstraint::Equivalent {
        left: TypeTerm::Canonical(nested_item_proj),
        right: TypeTerm::Canonical(stream_item_proj),
    };

    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        Some(&env),
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let proof = telos_semantic::generic_evidence::prove_constraint(&constraint, &telos_semantic::types::substitution::TypeSubstitution::new(), &mut context);
    assert!(
        proof.is_proven(),
        "expected assumed Stream to entail Item equality constraint, got: {:?}",
        proof
    );
}

#[test]
fn dynamic_does_not_satisfy_trait_contract() {
    let fixture = Fixture::new(
        r#"
trait Stepper {
    type Item
}

trait Stream
    where
        Self::Cursor |= Stepper,
        <Self::Cursor as Stepper>::Item == Self::Item
{
    type Item
    type Cursor
}
"#,
    );

    let stepper_decl = fixture.decl("Stepper");
    let int_ty = fixture.ty("Int");
    let mut store = fixture.analysis.snapshot.store.as_ref().clone();

    // Query on an unconstrained Nominal type that doesn't conform
    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(
        TypeTerm::Canonical(int_ty),
        telos_semantic::traits::TraitRef::new(stepper_decl, Vec::new()),
    );

    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    assert!(!proof.is_proven(), "Int must not statically satisfy Stepper proof");
}

#[test]
fn trait_contract_recursive_implication_terminates_without_success() {
    let fixture = Fixture::new(
        r#"
trait LoopNode
    where Self |= LoopNode
{
    type Item
}

class Probe<T> {
    Self.check(_ node: T) -> Dynamic {
        nil
    }
}
"#,
    );

    let loop_decl = fixture.decl("LoopNode");
    let probe_decl = fixture.decl("Probe");
    let probe_info = fixture.analysis.snapshot.declarations.get(&probe_decl).expect("Probe declaration");
    let t_param = probe_info.generic_signature.as_ref().unwrap().parameters[0];

    let mut store = fixture.analysis.snapshot.store.as_ref().clone();
    let t_ty = store.parameter_form(t_param);

    let key =
        telos_semantic::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(t_ty), telos_semantic::traits::TraitRef::new(loop_decl, Vec::new()));

    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    assert!(!proof.is_proven(), "Recursive trait contract must terminate as non-proven, got: {:?}", proof);
}

#[test]
fn guarded_generic_target_conformance_forms_rule() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Item
    type Cursor
    iterator() -> Self::Cursor
}

impl<T> Iterate for T
    where T |= Iter
{
    type Item = T::Item
    type Cursor = T

    iterator() -> T {
        self
    }
}
"#,
    );

    let diags = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diags.is_empty(), "unexpected diagnostics: {:?}", diags);

    let iterable_decl = fixture.decl("Iterate");
    let rules = fixture.analysis.snapshot.derived_conformance_rules.rules_for_trait(&iterable_decl);
    assert_eq!(rules.len(), 1, "expected 1 derived conformance rule for Iterate");
    let rule = &rules[0];
    assert_eq!(rule.trait_ref.declaration, iterable_decl);
    assert_eq!(rule.requirements.len(), 1);
    assert_eq!(rule.associated_type_plan.bindings.len(), 2);
}

#[test]
fn unguarded_generic_target_conformance_is_rejected() {
    let fixture = Fixture::new(
        r#"
trait Target {
    ping() -> Int
}

impl<T> Target for T {
    ping() -> Int {
        42
    }
}
"#,
    );

    let codes: Vec<_> = fixture.analysis.snapshot.all_diagnostics().map(|d| d.code).collect();
    assert!(
        codes.contains(&DiagnosticCode::DerivedConformanceUnguarded),
        "expected DerivedConformanceUnguarded, got: {:?}",
        codes
    );
}

#[test]
fn generic_target_rule_requires_consequent_trait_ownership() {
    use crate::semantic::support::WorkspaceFixture;

    let fixture = WorkspaceFixture::new()
        .module(
            "upstream",
            r#"
trait OwnedTrait {
    ping() -> Int
}
export OwnedTrait

trait GuardTrait {}
export GuardTrait
"#,
        )
        .module(
            "downstream",
            r#"
from upstream import OwnedTrait
from upstream import GuardTrait

impl<T> OwnedTrait for T
    where T |= GuardTrait
{
    ping() -> Int {
        0
    }
}
"#,
        )
        .analyze();

    let codes: Vec<_> = fixture.analysis.snapshot.all_diagnostics().map(|d| d.code).collect();
    assert!(
        codes.contains(&DiagnosticCode::DerivedConformanceUnauthorized),
        "expected DerivedConformanceUnauthorized for external trait rule, got: {:?}",
        codes
    );
}

#[test]
fn generic_target_rule_parameter_renaming_is_semantically_equal() {
    let fixture1 = Fixture::new(
        r#"
trait Guard {}
trait Target {
    type Assoc
}

impl<U> Target for U
    where U |= Guard
{
    type Assoc = U
}
"#,
    );

    let fixture2 = Fixture::new(
        r#"
trait Guard {}
trait Target {
    type Assoc
}

impl<V> Target for V
    where V |= Guard
{
    type Assoc = V
}
"#,
    );

    let target_decl1 = fixture1.decl("Target");
    let target_decl2 = fixture2.decl("Target");

    let rule1 = &fixture1.analysis.snapshot.derived_conformance_rules.rules_for_trait(&target_decl1)[0];
    let rule2 = &fixture2.analysis.snapshot.derived_conformance_rules.rules_for_trait(&target_decl2)[0];

    assert_eq!(
        rule1.target_template, rule2.target_template,
        "target templates should be structurally equal regardless of parameter name"
    );
}

#[test]
fn generic_target_rule_constraint_order_is_fingerprint_stable() {
    let fixture1 = Fixture::new(
        r#"
trait GuardA {}
trait GuardB {}
trait Target {}

impl<T> Target for T
    where T |= GuardA, T |= GuardB
{}
"#,
    );

    let fixture2 = Fixture::new(
        r#"
trait GuardA {}
trait GuardB {}
trait Target {}

impl<T> Target for T
    where T |= GuardB, T |= GuardA
{}
"#,
    );

    let target_decl1 = fixture1.decl("Target");
    let target_decl2 = fixture2.decl("Target");

    let rule1 = &fixture1.analysis.snapshot.derived_conformance_rules.rules_for_trait(&target_decl1)[0];
    let rule2 = &fixture2.analysis.snapshot.derived_conformance_rules.rules_for_trait(&target_decl2)[0];

    assert_eq!(
        rule1.fingerprint, rule2.fingerprint,
        "fingerprints should be stable under constraint order permutation"
    );
}

#[test]
fn generic_target_rule_associated_binding_uses_trait_owned_requirement() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Item
    type Cursor
}

impl<T> Iterate for T
    where T |= Iter
{
    type Item = T::Item
    type Cursor = T
}
"#,
    );

    let iterable_decl = fixture.decl("Iterate");
    let rule = &fixture.analysis.snapshot.derived_conformance_rules.rules_for_trait(&iterable_decl)[0];

    for req in rule.associated_type_plan.bindings.keys() {
        assert_eq!(req.owner, iterable_decl, "associated type requirement must be owned by the consequent trait");
    }
}

#[test]
fn generic_target_rule_witness_does_not_enter_inherent_surface() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    iterator() -> Self
}

impl<T> Iterate for T
    where T |= Iter
{
    iterator() -> T {
        self
    }
}

class NumberStream {}
"#,
    );

    let stream_decl = fixture.decl("NumberStream");
    let stream_surface = fixture.analysis.snapshot.surfaces.get(&stream_decl).expect("stream surface");
    assert!(
        !stream_surface
            .instance
            .callables_by_selector
            .keys()
            .any(|s| matches!(&s.base, telos_common::selector::SelectorBase::Named(name) if name == "iter")),
        "rule witness must not leak into inherent surface of arbitrary types"
    );
}

#[test]
fn overlapping_generic_target_rules_are_rejected() {
    let fixture = Fixture::new(
        r#"
trait GuardA {}
trait GuardB {}
trait Target {}

impl<T> Target for T
    where T |= GuardA
{}

impl<T> Target for T
    where T |= GuardB
{}
"#,
    );

    let codes: Vec<_> = fixture.analysis.snapshot.all_diagnostics().map(|d| d.code).collect();
    assert!(
        codes.contains(&DiagnosticCode::DerivedConformanceOverlap),
        "expected DerivedConformanceOverlap, got: {:?}",
        codes
    );
}

#[test]
fn generic_target_rule_order_does_not_select_winner() {
    let fixture1 = Fixture::new(
        r#"
trait GuardA {}
trait GuardB {}
trait Target {}

impl<T> Target for T
    where T |= GuardA
{}

impl<T> Target for T
    where T |= GuardB
{}
"#,
    );

    let fixture2 = Fixture::new(
        r#"
trait GuardA {}
trait GuardB {}
trait Target {}

impl<T> Target for T
    where T |= GuardB
{}

impl<T> Target for T
    where T |= GuardA
{}
"#,
    );

    let codes1: Vec<_> = fixture1.analysis.snapshot.all_diagnostics().map(|d| d.code).collect();
    let codes2: Vec<_> = fixture2.analysis.snapshot.all_diagnostics().map(|d| d.code).collect();

    assert!(codes1.contains(&DiagnosticCode::DerivedConformanceOverlap));
    assert!(codes2.contains(&DiagnosticCode::DerivedConformanceOverlap));
}

#[test]
fn exact_iterator_derives_iterable() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class ItemType {}
class Counter {}

impl Iter for Counter {
    type Item = ItemType
}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let counter_ty = fixture.ty("Counter");
    let iterable_decl = fixture.decl("Iterate");
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(counter_ty), trait_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived)) => {
            match &derived.origin {
                telos_semantic::generic_evidence::DerivedConformanceOrigin::GuardedRule { exact_subject, .. } => {
                    assert_eq!(*exact_subject, counter_ty);
                }
                _ => panic!("expected GuardedRule origin"),
            }
            assert_eq!(derived.nested.len(), 1);
        }
        other => panic!("expected Proven(Derived) proof, got {:?}", other),
    }
}

#[test]
fn non_iterator_does_not_derive_iterable() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class User {}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let user_ty = fixture.ty("User");
    let iterable_decl = fixture.decl("Iterate");
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(user_ty), trait_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    assert_eq!(proof, telos_semantic::generic_evidence::GenericConformanceProof::Missing);
}

#[test]
fn assumed_iterator_derives_iterable() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class Container<T>
    where T |= Iter
{}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let container_decl = fixture.decl("Container");
    let iterable_decl = fixture.decl("Iterate");
    let iterator_decl = fixture.decl("Iter");

    let container_info = fixture.analysis.snapshot.declarations.get(&container_decl).expect("container decl");
    let generics = container_info.generic_signature.as_ref().expect("generics on Container");
    let t_param = generics.parameters[0];

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let t_param_ty = store.parameter_form(t_param);

    let env = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &generics.constraints,
        generics.owner.clone(),
        &fixture.analysis.snapshot.trait_surfaces,
    )
    .expect("evidence env");

    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        Some(&env),
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(t_param_ty), trait_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived)) => {
            assert_eq!(derived.nested.len(), 1);
            match &derived.nested[0] {
                telos_semantic::generic_evidence::NestedGenericEvidence::Conformance(
                    telos_semantic::generic_evidence::GenericConformanceEvidence::Assumed(assumed),
                ) => {
                    assert_eq!(assumed.key.trait_ref.declaration, iterator_decl);
                }
                other => panic!("expected nested Assumed evidence, got {:?}", other),
            }
        }
        other => panic!("expected Proven(Derived) proof, got {:?}", other),
    }
}

#[test]
fn conditional_iterator_feeds_derived_iterable() {
    let fixture = Fixture::new(
        r#"
trait Element {}

trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class Box<T> {}

impl<T> Iter for Box<T>
    where T |= Element
{
    type Item = T
}

class GoodElem {}

impl Element for GoodElem {}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let box_form = fixture.ty("Box");
    let good_elem_ty = fixture.ty("GoodElem");
    let iterable_decl = fixture.decl("Iterate");
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let box_elem_ty = store.apply_type_form(box_form, &[good_elem_ty]).unwrap();

    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(box_elem_ty), trait_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived)) => {
            assert_eq!(derived.nested.len(), 1);
            match &derived.nested[0] {
                telos_semantic::generic_evidence::NestedGenericEvidence::Conformance(
                    telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(cond_derived),
                ) => {
                    assert!(cond_derived.exact_source().is_some());
                }
                other => panic!("expected nested conditional Derived evidence, got {:?}", other),
            }
        }
        other => panic!("expected Proven(Derived), got {:?}", other),
    }
}

#[test]
fn nested_derived_chain_works() {
    let fixture = Fixture::new(
        r#"
trait Base {}
trait Middle {}
trait Top {}

impl<T> Middle for T
    where T |= Base
{}

impl<T> Top for T
    where T |= Middle
{}

class Leaf {}

impl Base for Leaf {}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let leaf_ty = fixture.ty("Leaf");
    let top_decl = fixture.decl("Top");
    let top_ref = telos_semantic::traits::TraitRef::new(top_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(leaf_ty), top_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(
            top_derived,
        )) => {
            assert_eq!(top_derived.nested.len(), 1);
            match &top_derived.nested[0] {
                telos_semantic::generic_evidence::NestedGenericEvidence::Conformance(
                    telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(mid_derived),
                ) => {
                    assert_eq!(mid_derived.nested.len(), 1);
                    match &mid_derived.nested[0] {
                        telos_semantic::generic_evidence::NestedGenericEvidence::Conformance(
                            telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(_),
                        ) => {}
                        other => panic!("expected innermost Exact evidence, got {:?}", other),
                    }
                }
                other => panic!("expected nested Middle Derived evidence, got {:?}", other),
            }
        }
        other => panic!("expected Proven(Derived) proof, got {:?}", other),
    }
}

#[test]
fn self_cycle_blocks_proof() {
    let fixture = Fixture::new(
        r#"
trait SelfLoop {}

impl<T> SelfLoop for T
    where T |= SelfLoop
{}

class Candidate {}
"#,
    );

    let candidate_ty = fixture.ty("Candidate");
    let loop_decl = fixture.decl("SelfLoop");
    let loop_ref = telos_semantic::traits::TraitRef::new(loop_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(candidate_ty), loop_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Blocked(telos_semantic::types::outcome::BlockReason::RecursiveFixpoint) => {}
        other => panic!("expected Blocked(RecursiveFixpoint), got {:?}", other),
    }
}

#[test]
fn mutual_cycle_blocks_proof() {
    let fixture = Fixture::new(
        r#"
trait TraitA {}
trait TraitB {}

impl<T> TraitA for T
    where T |= TraitB
{}

impl<T> TraitB for T
    where T |= TraitA
{}

class Candidate {}
"#,
    );

    let candidate_ty = fixture.ty("Candidate");
    let a_decl = fixture.decl("TraitA");
    let a_ref = telos_semantic::traits::TraitRef::new(a_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(candidate_ty), a_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Blocked(telos_semantic::types::outcome::BlockReason::RecursiveFixpoint) => {}
        other => panic!("expected Blocked(RecursiveFixpoint), got {:?}", other),
    }
}

#[test]
fn budget_and_cancellation_preserved_in_rule_proof() {
    let fixture = Fixture::new(
        r#"
trait TraitA {}
trait TraitB {}

impl<T> TraitA for T
    where T |= TraitB
{}

class Candidate {}

impl TraitB for Candidate {}
"#,
    );

    let candidate_ty = fixture.ty("Candidate");
    let a_decl = fixture.decl("TraitA");
    let a_ref = telos_semantic::traits::TraitRef::new(a_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(candidate_ty), a_ref);

    // 1. Budget exceeded
    let budget = telos_semantic::types::outcome::QueryBudget::new(0);
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules))
    .with_budget_and_cancellation(budget, cancel);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    assert!(matches!(proof, telos_semantic::generic_evidence::GenericConformanceProof::BudgetExceeded(_)));

    // 2. Cancellation
    let budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    cancel.cancel();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules))
    .with_budget_and_cancellation(budget, cancel);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    assert_eq!(proof, telos_semantic::generic_evidence::GenericConformanceProof::Cancelled);
}

#[test]
fn derived_rule_failed_has_no_partial_evidence() {
    let fixture = Fixture::new(
        r#"
trait Req1 {}
trait Req2 {}
trait DerivedTarget {}

impl<T> DerivedTarget for T
    where
        T |= Req1,
        T |= Req2
{}

class HalfCandidate {}

impl Req1 for HalfCandidate {}
"#,
    );

    let half_ty = fixture.ty("HalfCandidate");
    let target_decl = fixture.decl("DerivedTarget");
    let target_ref = telos_semantic::traits::TraitRef::new(target_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(half_ty), target_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    assert_eq!(proof, telos_semantic::generic_evidence::GenericConformanceProof::Missing);
}

#[test]
fn definitive_guard_failure_excludes_candidate_after_recursive_guard() {
    use telos_semantic::generic_evidence::{ConformanceProofContext, GenericConformanceKey, GenericConformanceProof, prove_conformance_with_context};
    let fixture = Fixture::new(
        r#"
trait Guard {}
trait AbsentGuard {}
trait Target {}
trait Reversed {}
trait BlockedOnly {}
impl<T> Guard for T where T |= Guard {}
impl<T> Target for T where T |= Guard, T |= AbsentGuard {}
impl<T> Reversed for T where T |= AbsentGuard, T |= Guard {}
impl<T> BlockedOnly for T where T |= Guard {}
class Carrier {}
impl Target for Carrier {}
impl Reversed for Carrier {}
impl BlockedOnly for Carrier {}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    for name in ["Target", "Reversed", "BlockedOnly"] {
        let declaration = fixture.decl(name);
        assert_eq!(snapshot.derived_conformance_rules.rules_for_trait(&declaration).len(), 1);
        let key = GenericConformanceKey::new(
            TypeTerm::Canonical(fixture.ty("Carrier")),
            telos_semantic::traits::TraitRef::new(declaration, vec![]),
        );
        let mut store = (*snapshot.store).clone();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(&mut store),
        )
        .with_derived_rules(Some(&snapshot.derived_conformance_rules));
        let proof = prove_conformance_with_context(&key, &mut context);
        if name == "BlockedOnly" {
            assert_eq!(
                proof,
                GenericConformanceProof::Blocked(telos_semantic::types::outcome::BlockReason::RecursiveFixpoint)
            );
        } else {
            assert!(
                matches!(
                    proof,
                    GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(_))
                ),
                "{name}: {proof:?}"
            );
        }
    }
}

#[test]
fn exact_witness_requires_exclusion_of_unresolved_derived_competitor() {
    use telos_semantic::derived_conformance::DerivedConformanceRuleIndex;
    use telos_semantic::generic_evidence::{ConformanceProofContext, GenericConformanceKey, GenericConformanceProof, prove_conformance_with_context};
    use telos_semantic::types::outcome::BlockReason;
    let fixture = Fixture::new(
        r#"
trait Guard {}
trait Target {}
impl<T> Guard for T where T |= Guard {}
impl<T> Target for T where T |= Guard {}
class Carrier {}
impl Target for Carrier {}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let target = fixture.decl("Target");
    let guard = fixture.decl("Guard");
    let target_rule = snapshot.derived_conformance_rules.rules_for_trait(&target)[0].as_ref().clone();
    let guard_rule = snapshot.derived_conformance_rules.rules_for_trait(&guard)[0].as_ref().clone();
    let key = GenericConformanceKey::new(
        TypeTerm::Canonical(fixture.ty("Carrier")),
        telos_semantic::traits::TraitRef::new(target, vec![]),
    );
    let run = |rules: &DerivedConformanceRuleIndex| {
        let mut store = (*snapshot.store).clone();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(&mut store),
        )
        .with_derived_rules(Some(rules));
        prove_conformance_with_context(&key, &mut context)
    };
    // With a complete empty Guard bucket the competing rule is excluded.
    let mut rules = DerivedConformanceRuleIndex::new();
    rules.insert(target_rule);
    assert!(run(&rules).is_proven());
    // Adding the recursive guard changes exclusion to unresolved. The
    // exact witness can no longer certify unique candidate selection.
    rules.insert(guard_rule);
    assert_eq!(run(&rules), GenericConformanceProof::Blocked(BlockReason::RecursiveFixpoint));
}

#[test]
fn explicit_and_derived_exact_relation_conflict() {
    let fixture = Fixture::new(
        r#"
trait Iter {}
trait Iterate {}

impl<T> Iterate for T
    where T |= Iter
{}

class MyType {}

impl Iter for MyType {}
impl Iterate for MyType {}
"#,
    );

    let my_ty = fixture.ty("MyType");
    let iterable_decl = fixture.decl("Iterate");
    let iterable_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(my_ty), iterable_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::CoherenceConflict(impls) => {
            assert_eq!(impls.len(), 2);
        }
        other => panic!("expected CoherenceConflict proof result, got {:?}", other),
    }
}

#[test]
fn derived_associated_item_normalizes_through_antecedent_evidence() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class ItemType {}
class Counter {}

impl Iter for Counter {
    type Item = ItemType
}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let counter_ty = fixture.ty("Counter");
    let item_ty = fixture.ty("ItemType");
    let iterable_decl = fixture.decl("Iterate");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&iterable_decl).expect("Iterate surface");
    let item_req = surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);
    let proj = store.associated_projection(counter_ty, trait_ref, item_req);

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: Some(&fixture.analysis.snapshot.derived_conformance_rules),
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );

    let norm_res = telos_semantic::types::normalize_type(&mut store, proj, &mut context);
    assert_eq!(norm_res, telos_semantic::types::ProjectionNormalizationResult::Normalized(item_ty));
}

#[test]
fn derived_associated_iterator_is_exact_subject() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class ItemType {}
class Counter {}

impl Iter for Counter {
    type Item = ItemType
}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let counter_ty = fixture.ty("Counter");
    let iterable_decl = fixture.decl("Iterate");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&iterable_decl).expect("Iterate surface");
    let iter_req = surface.associated_type_by_name("Cursor").expect("Iter requirement").requirement.clone();

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);
    let proj = store.associated_projection(counter_ty, trait_ref, iter_req);

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: Some(&fixture.analysis.snapshot.derived_conformance_rules),
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );

    let norm_res = telos_semantic::types::normalize_type(&mut store, proj, &mut context);
    assert_eq!(norm_res, telos_semantic::types::ProjectionNormalizationResult::Normalized(counter_ty));
}

#[test]
fn exact_value_classifier_proof_preserves_operational_outcomes() {
    use telos_semantic::generic_evidence::{ConformanceProofContext, GenericConformanceKey, GenericConformanceProof, prove_conformance_with_context};
    use telos_semantic::types::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
    let fixture = Fixture::new(
        r#"
trait Flag<On: Bool> {}
class Carrier {}
impl Flag<true> for Carrier {}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let declaration = fixture.decl("Flag");
    let trait_ref = snapshot
        .conformance_index
        .iter()
        .find_map(|(_, contribution)| (contribution.trait_ref.declaration == declaration).then(|| contribution.trait_ref.clone()))
        .expect("exact Boolean trait argument");
    let key = GenericConformanceKey::new(TypeTerm::Canonical(fixture.ty("Carrier")), trait_ref);
    let run = |budget| {
        let mut store = (*snapshot.store).clone();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(&mut store),
        )
        .with_derived_rules(Some(&snapshot.derived_conformance_rules))
        .with_budget_and_cancellation(budget, CancellationToken::new());
        let proof = prove_conformance_with_context(&key, &mut context);
        (proof, context.budget)
    };
    let (proof, used) = run(QueryBudget::default());
    assert!(proof.is_proven(), "{proof:?}");
    assert!(used.steps_taken >= 4, "proof, witness, classifier and relation entries must charge");
    for limit in [2, 3] {
        let (proof, budget) = run(QueryBudget::new(limit));
        assert_eq!(
            proof,
            GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1))
        );
        assert_eq!(budget.steps_taken, limit + 1);
    }
    let (proof, _) = run(QueryBudget {
        max_type_depth: 2,
        ..QueryBudget::default()
    });
    assert_eq!(proof, GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 2, 3)));
}

#[test]
fn exact_witness_normalization_consumes_proof_control() {
    use telos_semantic::generic_evidence::{ConformanceProofContext, GenericConformanceKey, GenericConformanceProof, prove_conformance_with_context};
    use telos_semantic::types::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
    let fixture = Fixture::new(
        r#"
trait Gate {}
trait Source where Self::First |= Gate {
    type First
    type Second
    get(_ value: Self::First) -> Self::First
}
class Carrier {}
class Item {}
impl Gate for Item {}
impl Source for Carrier {
    type First = Item
    type Second = Item
    get(_ value: Item) -> Item { value }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let key = GenericConformanceKey::new(
        TypeTerm::Canonical(fixture.ty("Carrier")),
        telos_semantic::traits::TraitRef::new(fixture.decl("Source"), vec![]),
    );
    let run = |budget, cancel| {
        let mut store = (*snapshot.store).clone();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(&mut store),
        )
        .with_derived_rules(Some(&snapshot.derived_conformance_rules))
        .with_budget_and_cancellation(budget, cancel);
        let proof = prove_conformance_with_context(&key, &mut context);
        (proof, context.budget)
    };
    let (proof, consumed) = run(QueryBudget::default(), CancellationToken::new());
    assert!(proof.is_proven(), "{proof:?}");
    assert!(consumed.steps_taken >= 5, "witness entry, two bindings and requirement must charge");
    for limit in 1..consumed.steps_taken {
        let (proof, budget) = run(QueryBudget::new(limit), CancellationToken::new());
        assert_eq!(
            proof,
            GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1))
        );
        assert_eq!(budget.steps_taken, limit + 1);
    }
    let (proof, _) = run(
        QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        },
        CancellationToken::new(),
    );
    assert_eq!(proof, GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 1, 2)));
    let cancel = CancellationToken::new();
    cancel.cancel();
    let (proof, budget) = run(QueryBudget::default(), cancel);
    assert_eq!(proof, GenericConformanceProof::Cancelled);
    assert_eq!(budget.steps_taken, 0);
}

#[test]
fn inherited_exact_witness_resolution_cannot_reset_depth_or_steps() {
    use telos_semantic::generic_evidence::{ConformanceProofContext, GenericConformanceKey, GenericConformanceProof, prove_conformance_with_context};
    use telos_semantic::types::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
    let fixture = Fixture::new(
        r#"
trait Parent {
    ping() -> Int
}
trait Child |= Parent {
    pong() -> Int
}
class Carrier {}
impl Child for Carrier {
    ping() -> Int { 1 }
    pong() -> Int { 2 }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let key = GenericConformanceKey::new(
        TypeTerm::Canonical(fixture.ty("Carrier")),
        telos_semantic::traits::TraitRef::new(fixture.decl("Parent"), vec![]),
    );
    let run = |budget| {
        let mut store = (*snapshot.store).clone();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(&mut store),
        )
        .with_derived_rules(Some(&snapshot.derived_conformance_rules))
        .with_budget_and_cancellation(budget, CancellationToken::new());
        let proof = prove_conformance_with_context(&key, &mut context);
        (proof, context.budget)
    };
    let (proof, consumed) = run(QueryBudget::default());
    assert!(proof.is_proven(), "{proof:?}");
    let limit = consumed.steps_taken - 1;
    let (proof, budget) = run(QueryBudget::new(limit));
    assert_eq!(
        proof,
        GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1))
    );
    assert_eq!(budget.steps_taken, limit + 1);
    let (proof, _) = run(QueryBudget {
        max_type_depth: 2,
        ..QueryBudget::default()
    });
    assert_eq!(proof, GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 2, 3)));
}

#[test]
fn associated_projection_requires_unique_conformance_selection() {
    use telos_semantic::derived_conformance::DerivedConformanceRuleIndex;
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::types::outcome::{BlockReason, CancellationToken, QueryBudget};
    use telos_semantic::types::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    let fixture = Fixture::new(
        r#"
trait Gate {}
trait Target {
    type Item
}
impl<T> Gate for T where T |= Gate {}
impl<T> Target for T where T |= Gate {
    type Item = T
}
class Carrier {}
class Other {}
impl Target for Carrier {
    type Item = Carrier
}
impl Gate for Other {}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let target = fixture.decl("Target");
    let gate = fixture.decl("Gate");
    let carrier = fixture.ty("Carrier");
    let other = fixture.ty("Other");
    let requirement = snapshot
        .trait_surfaces
        .get(&target)
        .unwrap()
        .associated_type_by_name("Item")
        .unwrap()
        .requirement
        .clone();
    let target_rule = snapshot.derived_conformance_rules.rules_for_trait(&target)[0].as_ref().clone();
    let gate_rule = snapshot.derived_conformance_rules.rules_for_trait(&gate)[0].as_ref().clone();
    let env = GenericEvidenceEnvironment::empty();
    let run = |rules: &DerivedConformanceRuleIndex, subject, generic| {
        let mut store = (*snapshot.store).clone();
        let projection = store.associated_projection(subject, telos_semantic::traits::TraitRef::new(target.clone(), vec![]), requirement.clone());
        let mode = if generic {
            ProjectionNormalizationMode::Generic {
                evidence: &env,
                conformance_index: Some(&snapshot.conformance_index),
                witness_plans: Some(&snapshot.conformance_witness_plans),
                trait_surfaces: &snapshot.trait_surfaces,
                derived_rules: Some(rules),
                declarations: &snapshot.declarations,
                hierarchy: snapshot.hierarchy.as_ref(),
            }
        } else {
            ProjectionNormalizationMode::Exact {
                conformance_index: &snapshot.conformance_index,
                witness_plans: &snapshot.conformance_witness_plans,
                trait_surfaces: &snapshot.trait_surfaces,
                derived_rules: Some(rules),
                declarations: &snapshot.declarations,
                hierarchy: snapshot.hierarchy.as_ref(),
            }
        };
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        normalize_type(&mut store, projection, &mut ProjectionNormalizationContext::new(mode, &mut budget, &cancel))
    };
    for generic in [false, true] {
        let mut rules = DerivedConformanceRuleIndex::new();
        rules.insert(target_rule.clone());
        assert_eq!(run(&rules, carrier, generic), ProjectionNormalizationResult::Normalized(carrier));
        assert_eq!(run(&rules, other, generic), ProjectionNormalizationResult::Normalized(other));
        rules.insert(gate_rule.clone());
        assert_eq!(
            run(&rules, carrier, generic),
            ProjectionNormalizationResult::Blocked(BlockReason::RecursiveFixpoint)
        );
        // Inject two distinct matching rule identities into a local proof
        // index to exercise runtime proof selection independently of source
        // coherence rejection. Even identical associated values do not
        // establish unique implementation evidence.
        let mut duplicate = target_rule.clone();
        duplicate.impl_id = gate_rule.impl_id.clone();
        duplicate.head_id = gate_rule.head_id.clone();
        let mut overlapping = DerivedConformanceRuleIndex::new();
        overlapping.insert(target_rule.clone());
        overlapping.insert(duplicate);
        match run(&overlapping, other, generic) {
            ProjectionNormalizationResult::Ambiguous(ids) => {
                assert_eq!(ids.len(), 2);
                assert!(ids.contains(&target_rule.impl_id));
                assert!(ids.contains(&gate_rule.impl_id));
            }
            result => panic!("expected two competing witnesses, got {result:?}"),
        }
    }
}

#[test]
fn derived_projection_guards_share_budget_and_absolute_depth() {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::types::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
    use telos_semantic::types::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    let fixture = Fixture::new(
        r#"
trait Base {}
trait Iter {}
impl<T> Iter for T where T |= Base {}
trait Iterate {
    type Cursor
}
impl<T> Iterate for T where T |= Iter {
    type Cursor = T
}
class Counter {}
impl Base for Counter {}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let counter = fixture.ty("Counter");
    let declaration = fixture.decl("Iterate");
    let requirement = snapshot
        .trait_surfaces
        .get(&declaration)
        .unwrap()
        .associated_type_by_name("Cursor")
        .unwrap()
        .requirement
        .clone();
    let mut store = (*snapshot.store).clone();
    let projection = store.associated_projection(counter, telos_semantic::traits::TraitRef::new(declaration, vec![]), requirement);
    let env = GenericEvidenceEnvironment::empty();
    let mode = |generic| {
        if generic {
            ProjectionNormalizationMode::Generic {
                evidence: &env,
                conformance_index: Some(&snapshot.conformance_index),
                witness_plans: Some(&snapshot.conformance_witness_plans),
                trait_surfaces: &snapshot.trait_surfaces,
                derived_rules: Some(&snapshot.derived_conformance_rules),
                declarations: &snapshot.declarations,
                hierarchy: snapshot.hierarchy.as_ref(),
            }
        } else {
            ProjectionNormalizationMode::Exact {
                conformance_index: &snapshot.conformance_index,
                witness_plans: &snapshot.conformance_witness_plans,
                trait_surfaces: &snapshot.trait_surfaces,
                derived_rules: Some(&snapshot.derived_conformance_rules),
                declarations: &snapshot.declarations,
                hierarchy: snapshot.hierarchy.as_ref(),
            }
        }
    };
    for generic in [false, true] {
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget::new(3);
        let result = normalize_type(
            &mut store,
            projection,
            &mut ProjectionNormalizationContext::new(mode(generic), &mut budget, &cancel),
        );
        assert_eq!(
            result,
            ProjectionNormalizationResult::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 3, 4)),
            "generic={generic}"
        );
        assert_eq!(budget.steps_taken, 4);
        let mut budget = QueryBudget::default();
        assert_eq!(
            normalize_type(
                &mut store,
                projection,
                &mut ProjectionNormalizationContext::new(mode(generic), &mut budget, &cancel)
            ),
            ProjectionNormalizationResult::Normalized(counter)
        );
        assert!(budget.steps_taken > 3, "guard work must be charged");
        // Root, subject and first guard fit the cap, but its nested Base
        // obligation must retain the inherited proof depth.
        let mut budget = QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        };
        assert_eq!(
            normalize_type(
                &mut store,
                projection,
                &mut ProjectionNormalizationContext::new(mode(generic), &mut budget, &cancel)
            ),
            ProjectionNormalizationResult::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 1, 2))
        );
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert_eq!(
            normalize_type(
                &mut store,
                projection,
                &mut ProjectionNormalizationContext::new(mode(generic), &mut budget, &cancel)
            ),
            ProjectionNormalizationResult::Cancelled
        );
        assert_eq!(budget.steps_taken, 0);
    }
}

#[test]
fn derived_projection_normalizes_inside_nested_type() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class ItemType {}
class Counter {}

impl Iter for Counter {
    type Item = ItemType
}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let counter_ty = fixture.ty("Counter");
    let item_ty = fixture.ty("ItemType");
    let iterable_decl = fixture.decl("Iterate");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&iterable_decl).expect("Iterate surface");
    let item_req = surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);
    let proj = store.associated_projection(counter_ty, trait_ref, item_req);

    let tuple_ty = store.tuple(
        vec![
            telos_semantic::types::store::TupleTypeElement::unlabeled(counter_ty),
            telos_semantic::types::store::TupleTypeElement::unlabeled(proj),
        ]
        .into_boxed_slice(),
    );

    let expected_tuple = store.tuple(
        vec![
            telos_semantic::types::store::TupleTypeElement::unlabeled(counter_ty),
            telos_semantic::types::store::TupleTypeElement::unlabeled(item_ty),
        ]
        .into_boxed_slice(),
    );

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: Some(&fixture.analysis.snapshot.derived_conformance_rules),
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );

    let norm_res = telos_semantic::types::normalize_type(&mut store, tuple_ty, &mut context);
    assert_eq!(norm_res, telos_semantic::types::ProjectionNormalizationResult::Normalized(expected_tuple));
}

#[test]
fn generic_derived_associated_projection_remains_symbolic() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class Container<T>
    where T |= Iter
{}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let container_decl = fixture.decl("Container");
    let iterable_decl = fixture.decl("Iterate");
    let iterator_decl = fixture.decl("Iter");

    let container_info = fixture.analysis.snapshot.declarations.get(&container_decl).expect("container decl");
    let generics = container_info.generic_signature.as_ref().expect("generics on Container");
    let t_param = generics.parameters[0];

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let t_param_ty = store.parameter_form(t_param);

    let env = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &generics.constraints,
        generics.owner.clone(),
        &fixture.analysis.snapshot.trait_surfaces,
    )
    .expect("evidence env");

    let iter_surface = fixture.analysis.snapshot.trait_surfaces.get(&iterable_decl).expect("Iterate surface");
    let iterator_surface = fixture.analysis.snapshot.trait_surfaces.get(&iterator_decl).expect("Iter surface");

    let item_req = iter_surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();
    let iter_req = iter_surface.associated_type_by_name("Cursor").expect("Iter requirement").requirement.clone();
    let iter_item_req = iterator_surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();

    let iterable_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);
    let iterator_ref = telos_semantic::traits::TraitRef::new(iterator_decl, vec![]);

    let proj_item = store.associated_projection(t_param_ty, iterable_ref.clone(), item_req);
    let proj_iter = store.associated_projection(t_param_ty, iterable_ref, iter_req);

    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Generic {
            evidence: &env,
            conformance_index: Some(&fixture.analysis.snapshot.conformance_index),
            witness_plans: Some(&fixture.analysis.snapshot.conformance_witness_plans),
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: Some(&fixture.analysis.snapshot.derived_conformance_rules),
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );

    // <T as Iterable>::Iterator normalizes to T
    let iter_res = telos_semantic::types::normalize_type(&mut store, proj_iter, &mut context);
    assert_eq!(iter_res, telos_semantic::types::ProjectionNormalizationResult::Normalized(t_param_ty));

    // <T as Iterable>::Item normalizes to <T as Iterator>::Item (symbolic)
    let expected_sym = store.associated_projection(t_param_ty, iterator_ref, iter_item_req);
    let item_res = telos_semantic::types::normalize_type(&mut store, proj_item, &mut context);
    assert_eq!(item_res, telos_semantic::types::ProjectionNormalizationResult::Symbolic(expected_sym));
}

#[test]
fn derived_equality_solver_consumes_rule_binding() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate {
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class ItemType {}
class Counter {}

impl Iter for Counter {
    type Item = ItemType
}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let counter_ty = fixture.ty("Counter");
    let item_ty = fixture.ty("ItemType");
    let iterable_decl = fixture.decl("Iterate");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&iterable_decl).expect("Iterate surface");
    let item_req = surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);
    let proj = store.associated_projection(counter_ty, trait_ref, item_req);

    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let constraint = telos_semantic::types::parameter::GenericConstraint::Equivalent {
        left: telos_semantic::types::parameter::TypeTerm::Canonical(proj),
        right: telos_semantic::types::parameter::TypeTerm::Canonical(item_ty),
    };
    let subst = telos_semantic::types::substitution::TypeSubstitution::new();
    let proof = telos_semantic::generic_evidence::prove_constraint(&constraint, &subst, &mut context);
    assert!(proof.is_proven(), "expected equivalence proof to succeed, got {:?}", proof);
}

#[test]
fn derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
}

trait Iterate
    where
        Self::Cursor |= Iter,
        <Self::Cursor as Iter>::Item == Self::Item
{
    type Cursor
    type Item
}

impl<T> Iterate for T
    where T |= Iter
{
    type Cursor = T
    type Item = T::Item
}

class ItemType {}
class Counter {}

impl Iter for Counter {
    type Item = ItemType
}
"#,
    );

    fixture.assert_no_error_diagnostics();

    let counter_ty = fixture.ty("Counter");
    let iterable_decl = fixture.decl("Iterate");
    let trait_ref = telos_semantic::traits::TraitRef::new(iterable_decl, vec![]);

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        None,
        Some(&fixture.analysis.snapshot.conformance_index),
        Some(&fixture.analysis.snapshot.conformance_witness_plans),
        Some(&fixture.analysis.snapshot.trait_surfaces),
        Some(&fixture.analysis.snapshot.declarations),
        Some(fixture.analysis.snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));

    let key = telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(counter_ty), trait_ref);

    let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
    match proof {
        telos_semantic::generic_evidence::GenericConformanceProof::Proven(telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived)) => {
            assert_eq!(derived.nested.len(), 1);
        }
        other => panic!("expected Proven(Derived) proof, got {:?}", other),
    }
}

#[test]
fn header_witness_entry_plans_derived_prerequisite_without_weakening_exact_lane() {
    use telos_semantic::generic_evidence::{
        GenericConformanceEvidence, GenericEvidenceEnvironment, HeaderWitnessEntrySource, HeaderWitnessMaterializationError,
    };
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::substitution::TypeSubstitution;

    let fixture = Fixture::new(
        r#"
trait Source {
    type Element
    readAt(_ index: Int) -> Self::Element
}

trait Cursor {
    type Item
    next -> Self::Item
}

trait Seq where Self::Cur |= Cursor, <Self::Cur as Cursor>::Item == Self::Item {
    type Item
    type Cur
    cursor -> Self::Cur
}

class SeqCursor<S>() {}

impl<S> Cursor for SeqCursor<S> where S |= Source {
    type Item = <S as Source>::Element
    next -> <S as Source>::Element { self.next }
}

class Bag<T> {}

impl<T> Source for Bag<T> {
    type Element = T
    readAt(_ index: Int) -> T { self.readAt(index) }
}

impl<T> Seq for Bag<T> {
    type Item = T
    type Cur = SeqCursor<Bag<T>>
    cursor -> SeqCursor<Bag<T>> { SeqCursor<Bag<T>>() }
}

class Probe {
    Self.useSeq<C>(_ c: C) -> C::Item where C |= Seq { c.cursor.next }
}
"#,
    );

    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let mut store = (*snapshot.store).clone();
    let use_seq = fixture.callable("Probe", "useSeq", telos_semantic::identity::DispatchSide::Class);
    let generics = snapshot.callable_signatures.get(&use_seq.callable).unwrap().generics.as_ref().unwrap();
    let env = GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let layout = env
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &CancellationToken::new())
        .unwrap();
    assert_eq!(layout.slots().len(), 1);
    let (coordinate, slot) = &layout.slots()[0];

    let bag_int = store.apply_type_form(fixture.ty("Bag"), &[fixture.ty("Int")]).unwrap();
    let mut substitution = TypeSubstitution::new();
    substitution.bind(generics.parameters[0], bag_int);
    let cancellation = CancellationToken::new();

    // The strict exact-only lane still rejects a derived prerequisite.
    assert_eq!(
        env.materialize_exact_header_witness(coordinate, &substitution, snapshot, &mut store, &mut QueryBudget::default(), &cancellation),
        Err(HeaderWitnessMaterializationError::UnsupportedPrerequisiteEvidence)
    );

    // Entry planning transports the derived prerequisite through the evidenced lane.
    let empty = GenericEvidenceEnvironment::empty();
    let plan = env
        .plan_header_witness_entry(&empty, &substitution, snapshot, &mut store, &mut QueryBudget::default(), &cancellation)
        .expect("entry planning must materialize derived header prerequisites");
    assert_eq!(plan.entries().len(), 1);
    let entry = &plan.entries()[0];
    assert_eq!(entry.slot, *slot);
    let HeaderWitnessEntrySource::Evidenced(witness) = &entry.source else {
        panic!("expected evidenced header witness, got {:?}", entry.source);
    };
    assert!(matches!(witness.prerequisite, GenericConformanceEvidence::Derived(_)));
}

#[test]
fn exact_case_header_witness_keeps_case_identity_and_uses_the_selected_impl_receiver() {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::substitution::TypeSubstitution;

    let fixture = Fixture::new(
        r#"
trait Render { text -> String }
trait Report where Self |= Render {}
data Status {
    Ready
    Waiting
}
impl Render for Status { text -> String = "status" }
impl Report for Status {}
class Probe {
    Self.report<T>(_ value: T) -> T where T |= Report { value }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let mut store = (*snapshot.store).clone();
    let method = fixture.callable("Probe", "report", telos_semantic::identity::DispatchSide::Class);
    let generics = snapshot.callable_signatures.get(&method.callable).unwrap().generics.as_ref().unwrap();
    let env = GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces).unwrap();
    let cancel = CancellationToken::new();
    let layout = env
        .plan_header_witness_layout(&mut store, &snapshot.trait_surfaces, &mut QueryBudget::default(), &cancel)
        .unwrap();
    assert_eq!(layout.slots().len(), 1);
    let status = fixture.ty("Status");
    let cases = &snapshot.enum_semantics.enums.get(&fixture.decl("Status")).unwrap().variants;
    assert_eq!(cases.len(), 2);
    for variant in cases {
        let exact = store.exact_case_type(variant, status).unwrap();
        let mut substitution = TypeSubstitution::new();
        substitution.bind(generics.parameters[0], exact);
        let witness = env
            .materialize_exact_header_witness(&layout.slots()[0].0, &substitution, snapshot, &mut store, &mut QueryBudget::default(), &cancel)
            .unwrap();
        assert_eq!(witness.source.exact_target, exact);
        assert_eq!(witness.prerequisite.exact_target, status);
        assert_eq!(witness.prerequisite.exact_trait_ref.declaration, fixture.decl("Render"));
    }
}
