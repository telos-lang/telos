use crate::semantic::support::WorkspaceFixture;
use telos_ast::ast::{BehaviorMember, Statement};
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::checker::body::{BodyAnalysisContext, CallableBodyRequest};
use telos_semantic::checker::{CallableAnalysisStatus, analyze_callable_body};
use telos_semantic::core_surface::CoreDeclarationIds;
use telos_semantic::db::{CancellationToken, QueryBudget};
use telos_semantic::identity::{CallableId, CallableOwnerId, DispatchSide, ImplId, ImplLocalId};
use telos_semantic::types::annotation::SimpleTypeResolver;
use telos_semantic::types::parameter::TypeParameterOwner;
use telos_semantic::{TraitRef, TraitRefFormationError, TraitRequirementId};

#[test]
fn source_universe_integer_constants_and_trait_defaults_publish_to_clients() {
    use std::sync::Arc;
    use telos_modules::{
        ModuleComponent, ModuleId, ModulePath, SourceId, SourceLocation, SourceRevision, UniverseSourceProvider, WorkspaceSourceBatchMutation,
    };
    use telos_semantic::session::SemanticWorkspaceSession;
    let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("random").unwrap()]));
    let provider = UniverseSourceProvider::with_test_source_override(
        module.clone(),
        Arc::<str>::from(format!(
            "{}\n{}",
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/universe/src/random/.telos")),
            r#"
const WORD_MODULUS: Int = 18446744073709551616
const WORD_MASK: Int = 18446744073709551615
trait SourceGenerator {
  nextU64 -> Int
  nextBool -> Bool { self.nextU64 > 0 }
}
class SourceSequence {
  Self.seed(_ value: Int) -> SourceSequence { SourceSequence() }
  nextU64 -> Int { WORD_MASK }
}
impl SourceGenerator for SourceSequence {}
export SourceGenerator, SourceSequence, WORD_MASK
"#
        )),
    )
    .unwrap();
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let path = root.path().join("main.telos");
    let mut session = SemanticWorkspaceSession::with_universe_source_provider(telos_semantic::identity::WorkspaceId::from_raw(1), provider);
    let result = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: SourceLocation {
                source_id: SourceId(path.to_string_lossy().into()),
                display_path: path,
            },
            text: Arc::from(
                "from universe.random import SourceGenerator, SourceSequence, WORD_MASK\nlet rng = SourceSequence.seed(0)\nlet result = rng.nextBool\n",
            ),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .unwrap();
    assert!(!result.snapshot.has_errors(), "diagnostics: {:#?}", result.snapshot.diagnostics);
    assert!(
        result
            .snapshot
            .conformance_witness_plans
            .keys()
            .any(|head_id| head_id.source_impl.module == module)
    );
    assert!(result.snapshot.callable_analyses.values().flat_map(|analysis| analysis.expressions.values()).any(|expression| matches!(expression.trait_dispatch.as_ref(), Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) if selection.requirement.selector.encode() == "nextBool")), "source Universe default has executable selected evidence");
    assert!(result.snapshot.static_constants().iter().any(|(id, _)| id.name() == "WORD_MASK"));
    assert!(
        result
            .snapshot
            .static_constants()
            .iter()
            .filter(|(id, _)| id.module() == &module)
            .all(|(_, product)| product.materialization_descriptor(result.snapshot.static_values()).is_some())
    );
}

#[test]
fn generic_trait_call_publishes_selected_witness_binders_and_checked_proofs() {
    let source = r#"
trait Supplies { value -> Int }
class Input {}
impl Supplies for Input { value -> Int { 9 } }
trait Apply { apply<A>(_ input: A) -> Int where A |= Supplies }
class Worker {}
impl Apply for Worker { apply<B>(_ input: B) -> Int where B |= Supplies { input.value } }
class Caller {
  Self.run(_ worker: Worker, _ input: Input) -> Int { worker.apply(input) }
}

let result = Worker().apply(Input())
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    let mut count = 0;
    for (_, analysis) in snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.module() == fixture.module("main"))
    {
        for expression in analysis.expressions.values() {
            let Some(specialization) = expression
                .call_specialization
                .as_ref()
                .filter(|specialization| specialization.callable.selector.encode() == "apply(_)")
            else {
                continue;
            };
            let signature = snapshot.callable_signatures.get(&specialization.callable).expect("selected source signature");
            let selected = signature.generics.as_ref().unwrap();
            assert_eq!(specialization.bindings.len(), 1);
            assert_eq!(specialization.bindings[0].0, selected.parameters[0]);
            assert!(matches!(selected.owner, TypeParameterOwner::Callable(ref callable) if callable == &specialization.callable));
            assert_eq!(specialization.conformances.len(), 1);
            let telos_semantic::types::store::StaticArgument::Term(bound_type) = specialization.bindings[0].1 else {
                panic!("exact conformance subject must remain a proper type term")
            };
            assert_eq!(
                specialization.conformances[0].callee_conformance.subject,
                telos_semantic::types::parameter::TypeTerm::Canonical(bound_type)
            );
            assert!(matches!(
                specialization.conformances[0].source,
                telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { .. }
            ));
            count += 1;
        }
    }
    assert_eq!(count, 2, "top-level and member-body application retain the same canonical binder contract");
}

#[test]
fn generic_trait_witness_binding_transport_does_not_bypass_requirement_bounds() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Supplies { value -> Int }
trait Apply { apply<A>(_ input: A) -> Int where A |= Supplies }
class Worker {}
impl Apply for Worker { apply<B>(_ input: B) -> Int where B |= Supplies { input.value } }
class Missing {}
let rejected = Worker().apply(Missing())
"#,
        )
        .analyze();
    assert!(
        fixture
            .analysis
            .snapshot
            .diagnostics
            .values()
            .flat_map(|diagnostics| diagnostics.iter())
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied),
        "missing proof must be rejected before publishing a witness binding: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
}

#[test]
fn generic_trait_publishes_declaration_owned_header_without_nominal_type_entry() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Display<T> where T <: Object {
  render(_ value: T) -> T
}

"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Display");
    let header = fixture.analysis.snapshot.trait_headers.get(&declaration).expect("trait header");
    let signature = header.generic_signature.as_ref().expect("generic trait signature");
    assert_eq!(signature.owner, TypeParameterOwner::Declaration(declaration.clone()));
    assert_eq!(signature.parameters.len(), 1);
    assert!(
        fixture.analysis.snapshot.declarations.get(&declaration).is_none(),
        "traits must not enter nominal type metadata"
    );
    assert_eq!(
        fixture
            .analysis
            .snapshot
            .source_index
            .declaration_source(&declaration)
            .map(|source| source.kind),
        Some(telos_semantic::source_index::SourceDeclarationKind::Trait)
    );

    let shard = fixture
        .analysis
        .snapshot
        .semantic_structure_shards
        .get(fixture.module("main"))
        .expect("semantic shard");
    assert!(
        shard
            .declarations
            .iter()
            .any(|blueprint| blueprint.id == declaration && blueprint.kind == telos_modules::DeclarationKind::Trait)
    );
}

#[test]
fn generic_trait_header_prerequisite_unblocks_qualified_projection_alias() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait ProductLaw<Rhs: Type> { type Output }
class Left {}
class Right {}
type Bare: Type = <Left as ProductLaw<Right>>::Output
"#,
        )
        .analyze();
    let trait_declaration = fixture.decl("main", "ProductLaw");
    let header = fixture
        .analysis
        .snapshot
        .trait_headers
        .get(&trait_declaration)
        .expect("generic trait header is published");
    assert_eq!(header.generic_signature.as_ref().expect("generic signature").parameters.len(), 1);
    assert!(
        fixture.analysis.snapshot.type_aliases.get(&fixture.decl("main", "Bare")).is_some(),
        "the qualified projection alias must not remain blocked on the trait header"
    );
}

#[test]
fn trait_header_waits_for_alias_signature_prerequisite() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
type Upper: Type = Object
trait Bounded<T: Type> where T <: Upper {}
"#,
        )
        .analyze();
    let alias = fixture.decl("main", "Upper");
    assert!(fixture.analysis.snapshot.type_aliases.get(&alias).is_some(), "alias prerequisite is published");
    let trait_declaration = fixture.decl("main", "Bounded");
    let signature = fixture
        .analysis
        .snapshot
        .trait_headers
        .get(&trait_declaration)
        .and_then(|header| header.generic_signature.as_ref())
        .expect("trait signature resolves after its alias prerequisite");
    assert_eq!(signature.constraints.len(), 1, "where-clause contract is retained");
}

#[test]
fn runtime_only_data_trait_classifier_is_rejected_before_evidence_publication() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"data Shape { Scalar }
trait Tagged<S: Shape> {}
class Box {}
impl Tagged<Shape::Scalar> for Box {}
"#,
        )
        .analyze();
    let trait_declaration = fixture.decl("main", "Tagged");
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();

    assert!(
        diagnostics.iter().any(|diagnostic| {
            diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::DomainNoStaticInhabitants && diagnostic.message.contains("runtime-only")
        }),
        "expected runtime-only classifier diagnostic, got {diagnostics:#?}"
    );
    assert!(
        !fixture.analysis.snapshot.trait_headers.contains(&trait_declaration),
        "invalid trait header must not be published as a zero-parameter trait"
    );
    assert!(
        !fixture
            .analysis
            .snapshot
            .conformance_index
            .iter()
            .any(|(_, contribution)| contribution.trait_ref.declaration == trait_declaration),
        "an invalid trait header must not publish conformance evidence"
    );
    assert!(
        fixture.analysis.snapshot.internal_incidents.is_empty(),
        "unexpected internal incidents: {:#?}",
        fixture.analysis.snapshot.internal_incidents
    );
}

#[test]
fn distinct_literal_trait_arguments_select_distinct_coherent_heads() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Width<N: Int> {}
class Matrix {}
impl Width<3> for Matrix {}
impl Width<4> for Matrix {}
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    let width = fixture.decl("main", "Width");
    let target = snapshot.declarations.form(&fixture.decl("main", "Matrix")).expect("Matrix type");
    let mut store = (*snapshot.store).clone();
    let mut heads = Vec::new();
    for value in [3, 4] {
        let argument = store.exact_int(value);
        let trait_ref = TraitRef::new(width.clone(), [argument]);
        let matches = snapshot.conformance_index.query_exact(&mut store, target, &trait_ref);
        let [head] = matches.as_slice() else {
            panic!("expected one head for {value}, got {matches:?}")
        };
        assert_eq!(head.exact_trait_ref, trait_ref);
        heads.push(head.head_id.clone());
    }
    assert_ne!(heads[0], heads[1]);
}

#[test]
fn trait_literal_is_validated_against_its_value_classifier() {
    use telos_semantic::static_value::StaticValueData;
    use telos_semantic::types::store::TypeData;

    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Flag<On: Bool> {}
class Toggle {}
impl Flag<true> for Toggle {}
impl Flag<3> for Toggle {}
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let flag = fixture.decl("main", "Flag");
    let matching_heads: Vec<_> = snapshot
        .conformance_index
        .iter()
        .filter(|(_, contribution)| contribution.trait_ref.declaration == flag)
        .collect();
    let [(_, head)] = matching_heads.as_slice() else {
        panic!(
            "only the Boolean application should be published, found {matching_heads:?} with diagnostics {:?}",
            snapshot.diagnostics
        )
    };
    let [argument] = head.trait_ref.arguments.as_ref() else {
        panic!("expected one trait argument")
    };
    let TypeData::Exact(value) = snapshot.store.get(*argument) else {
        panic!("the argument should carry an exact value")
    };
    assert_eq!(snapshot.store.value_data(*value), Some(&StaticValueData::Bool(true)));
    assert!(snapshot.all_diagnostics().any(|diagnostic| {
        diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::TypeMismatch && diagnostic.message.contains("does not inhabit classifier")
    }));
}

#[test]
fn generic_trait_bounds_preserve_and_validate_literal_arguments() {
    use telos_semantic::types::parameter::GenericConstraint;
    use telos_semantic::types::store::TypeData;

    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Flag<On: Bool> {}
trait Good<T> where T |= Flag<true> {}
trait Early<T |= Flag<true>> {}
trait Bad<T> where T |= Flag<3> {}
trait BadTerm<T> where T |= Flag<Int> {}
trait Symbolic<T, On: Bool> where T |= Flag<On> {}
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    for name in ["Good", "Early"] {
        let header = snapshot
            .trait_headers
            .get(&fixture.decl("main", name))
            .unwrap_or_else(|| panic!("valid bound on {name} should publish a trait header: {:#?}", snapshot.diagnostics));
        let constraints = &header.generic_signature.as_ref().unwrap().constraints;
        let [GenericConstraint::Conforms { trait_ref, .. }] = constraints.as_ref() else {
            panic!("expected a single conformance constraint, got {constraints:?}");
        };
        let [argument] = trait_ref.arguments.as_ref() else {
            panic!("expected a single canonical trait argument");
        };
        let TypeData::Exact(value) = snapshot.store.get(*argument) else {
            panic!("expected an exact Boolean argument");
        };
        assert_eq!(
            snapshot.store.value_data(*value),
            Some(&telos_semantic::static_value::StaticValueData::Bool(true))
        );
    }
    assert!(!snapshot.trait_headers.contains(&fixture.decl("main", "Bad")));
    assert!(!snapshot.trait_headers.contains(&fixture.decl("main", "BadTerm")));
    assert!(snapshot.trait_headers.contains(&fixture.decl("main", "Symbolic")));
    assert!(
        snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.message.contains("does not inhabit classifier"))
    );
}

#[test]
fn const_data_trait_argument_matches_the_same_value_in_a_generic_target() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::store::{StaticArgument, TypeData};

    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
const data Shape { Scalar; Vector }
trait Tagged<S: Shape> { value -> Int { 7 } }
data Carrier<S: Shape>()
impl<S: Shape> Tagged<S> for Carrier<S> {}

const scalar = Shape::Scalar
const vector = Shape::Vector
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    let mut store = (*snapshot.store).clone();
    let tagged = fixture.decl("main", "Tagged");
    let carrier = snapshot.declarations.form(&fixture.decl("main", "Carrier")).expect("carrier declaration");
    let mut target_and_argument = |name| {
        use telos_semantic::static_constant::StaticConstantId;
        use telos_semantic::static_eval::StaticEvalOutcome;

        let constant = snapshot
            .static_constant(&StaticConstantId::new(fixture.module("main").clone(), name))
            .expect("published shape constant");
        let StaticEvalOutcome::Reduced(value) = constant.outcome else {
            panic!("expected a reduced shape value, got {:?}", constant.outcome);
        };
        let argument = store.value_argument(snapshot.static_values(), value).expect("canonical value argument");
        let StaticArgument::Value(value) = argument else {
            panic!("expected a value argument")
        };
        let target = store.apply_static_form(carrier, &[argument]).expect("concrete carrier application");
        (target, value)
    };
    let (scalar, scalar_value) = target_and_argument("scalar");
    let (vector, vector_value) = target_and_argument("vector");
    let scalar_argument = store.intern_with_kind(TypeData::Exact(scalar_value), KindId::TYPE);
    let vector_argument = store.intern_with_kind(TypeData::Exact(vector_value), KindId::TYPE);
    let scalar_trait = TraitRef::new(tagged.clone(), [scalar_argument]);
    let vector_trait = TraitRef::new(tagged, [vector_argument]);

    let heads = snapshot.conformance_index.query_exact(&mut store, scalar, &scalar_trait);
    let [head] = heads.as_slice() else {
        panic!("expected one matching head, got {heads:?}")
    };
    assert_eq!(head.exact_target, scalar);
    assert_eq!(head.exact_trait_ref, scalar_trait);
    let (&parameter, &binding) = head.impl_bindings.iter().next().expect("implementation parameter");
    assert_eq!(head.impl_bindings.len(), 1);
    assert_eq!(binding, scalar_argument);
    let mut resolve = |target, trait_ref| {
        telos_semantic::impls::resolve_conformance_evidence_with_surfaces(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
            &mut store,
            snapshot.hierarchy.as_ref(),
            target,
            trait_ref,
        )
    };
    use telos_semantic::impls::{ConformanceResolution, RequirementSelectionTemplate};
    let ConformanceResolution::Proven(scalar_evidence) = resolve(scalar, &scalar_trait) else {
        panic!("expected scalar evidence");
    };
    let ConformanceResolution::Proven(vector_evidence) = resolve(vector, &vector_trait) else {
        panic!("expected vector evidence");
    };
    assert_eq!(scalar_evidence.source_head, head.head_id);
    assert_eq!(scalar_evidence.exact_trait_ref, scalar_trait);
    assert_eq!(scalar_evidence.impl_environment.argument(parameter), Some(StaticArgument::Value(scalar_value)));
    assert_eq!(vector_evidence.impl_environment.argument(parameter), Some(StaticArgument::Value(vector_value)));
    assert_ne!(scalar_evidence.fingerprint, vector_evidence.fingerprint);
    assert!(matches!(
        scalar_evidence.requirements.values().next(),
        Some(RequirementSelectionTemplate::TraitDefault { .. })
    ));
    assert!(matches!(resolve(scalar, &vector_trait), ConformanceResolution::NotDeclared));
}

#[test]
fn const_data_qualified_variant_source_form_matches_canonical_value_and_bounds() {
    use telos_semantic::static_constant::StaticConstantId;
    use telos_semantic::static_eval::StaticEvalOutcome;
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::store::{StaticArgument, TypeData};

    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
const data Shape { Scalar; Vector }
trait Tagged<S: Shape> { value -> Int { 7 } }
data Carrier<S: Shape>()
impl<S: Shape> Tagged<S> for Carrier<S> {}
data Plain()
impl Tagged<Shape::Scalar> for Plain {}

type ScalarCarrier = Carrier<Shape::Scalar>
class ScalarHolder {
  field: Carrier<Shape::Scalar>
  useScalar(value: Carrier<Shape::Scalar>) -> Carrier<Shape::Scalar> { value }
}
trait Bound<T> where T |= Tagged<Shape::Scalar> {}

const scalar = Shape::Scalar
const vector = Shape::Vector
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);

    let mut store = (*snapshot.store).clone();
    let tagged = fixture.decl("main", "Tagged");
    let carrier = snapshot.declarations.form(&fixture.decl("main", "Carrier")).expect("Carrier form");
    let constant = snapshot
        .static_constant(&StaticConstantId::new(fixture.module("main").clone(), "scalar"))
        .expect("scalar const");
    let StaticEvalOutcome::Reduced(scalar_value) = constant.outcome else {
        panic!("expected reduced scalar value, got {:?}", constant.outcome);
    };
    let vector_const = snapshot
        .static_constant(&StaticConstantId::new(fixture.module("main").clone(), "vector"))
        .expect("vector const");
    let StaticEvalOutcome::Reduced(vector_value) = vector_const.outcome else {
        panic!("expected reduced vector value, got {:?}", vector_const.outcome);
    };

    let expected_scalar_arg = store.value_argument(snapshot.static_values(), scalar_value).expect("scalar value arg");
    let StaticArgument::Value(scalar_id) = expected_scalar_arg else {
        panic!("expected a value argument")
    };
    let expected_scalar_carrier = store
        .apply_static_form(carrier, &[expected_scalar_arg])
        .expect("canonical Carrier<Shape::Scalar>");
    let alias_ty = snapshot
        .type_aliases
        .get(&fixture.decl("main", "ScalarCarrier"))
        .expect("ScalarCarrier alias")
        .form;
    assert_eq!(alias_ty, expected_scalar_carrier);

    let StaticArgument::Value(vector_id) = store.value_argument(snapshot.static_values(), vector_value).expect("vector value arg") else {
        panic!("expected a vector value argument")
    };
    let scalar_exact = store.intern_with_kind(TypeData::Exact(scalar_id), KindId::TYPE);
    let vector_exact = store.intern_with_kind(TypeData::Exact(vector_id), KindId::TYPE);
    let scalar_tagged = TraitRef::new(tagged.clone(), [scalar_exact]);
    let vector_tagged = TraitRef::new(tagged, [vector_exact]);

    let bound_header = snapshot.trait_headers.get(&fixture.decl("main", "Bound")).expect("Bound header");
    let bound_sig = bound_header.generic_signature.as_ref().expect("Bound signature");
    assert!(bound_sig.constraints.iter().any(|c| matches!(
        c,
        telos_semantic::types::parameter::GenericConstraint::Conforms { trait_ref, .. } if trait_ref == &scalar_tagged
    )));

    use telos_semantic::impls::ConformanceResolution;
    let ConformanceResolution::Proven(_) = telos_semantic::impls::resolve_conformance_evidence_with_surfaces(
        &snapshot.conformance_index,
        &snapshot.conformance_witness_plans,
        &snapshot.trait_surfaces,
        &snapshot.declarations,
        &mut store,
        snapshot.hierarchy.as_ref(),
        alias_ty,
        &scalar_tagged,
    ) else {
        panic!("expected Carrier<Shape::Scalar> to conform to Tagged<Shape::Scalar>");
    };
    assert!(matches!(
        telos_semantic::impls::resolve_conformance_evidence_with_surfaces(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
            &mut store,
            snapshot.hierarchy.as_ref(),
            alias_ty,
            &vector_tagged,
        ),
        ConformanceResolution::NotDeclared
    ));
    let plain = snapshot.declarations.form(&fixture.decl("main", "Plain")).expect("Plain form");
    assert!(matches!(
        telos_semantic::impls::resolve_conformance_evidence_with_surfaces(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
            &mut store,
            snapshot.hierarchy.as_ref(),
            plain,
            &scalar_tagged,
        ),
        ConformanceResolution::Proven(_)
    ));
    let _ = StaticArgument::Value(scalar_id);
}

#[test]
fn qualified_variant_source_form_rejects_runtime_data_constructors_and_type_positions() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
const data Shape { Scalar; Wrap(_ value: Int) }
data RuntimeShape { Scalar }
const data Other { Only }

data Carrier<S: Shape>()
class TypeBox<T> {}

type BadRuntime = Carrier<RuntimeShape::Scalar>
type BadConstructor = Carrier<Shape::Wrap>
type BadWrongDomain = Carrier<Other::Only>
type BadTypePos = TypeBox<Shape::Scalar>
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    for alias in ["BadRuntime", "BadConstructor", "BadWrongDomain", "BadTypePos"] {
        assert!(
            !snapshot.type_aliases.contains_key(&fixture.decl("main", alias)),
            "expected `{alias}` to be rejected, diagnostics: {:#?}",
            snapshot.diagnostics
        );
    }
    assert!(snapshot.has_errors());
}

#[test]
fn trait_ref_forms_non_generic_and_generic_contracts_with_canonical_arguments() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Marker {
  mark() -> Unit
}

trait Display<T> where T <: Int {
  render(_ value: T) -> T
}
"#,
        )
        .analyze();

    let marker = fixture.decl("main", "Marker");
    let display = fixture.decl("main", "Display");
    let core = CoreDeclarationIds::default();
    let int = fixture.analysis.snapshot.declarations.form(&core.int).expect("Int type form");
    let mut store = (*fixture.analysis.snapshot.store).clone();

    let marker_ref = TraitRef::form(
        &mut store,
        &fixture.analysis.snapshot.trait_headers,
        fixture.analysis.snapshot.hierarchy.as_ref(),
        marker.clone(),
        &[],
    )
    .expect("non-generic trait reference");
    let display_ref = TraitRef::form(
        &mut store,
        &fixture.analysis.snapshot.trait_headers,
        fixture.analysis.snapshot.hierarchy.as_ref(),
        display.clone(),
        &[int],
    )
    .expect("generic trait reference");

    assert_eq!(marker_ref, TraitRef::new(marker, Box::<[telos_semantic::TypeId]>::default()));
    assert_eq!(display_ref, TraitRef::new(display, vec![int].into_boxed_slice()));
}

#[test]
fn trait_ref_rejects_wrong_category_arity_kind_and_constraint() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"class Concrete {
}

trait Display<T> where T <: Int {
  render(_ value: T) -> T
}
"#,
        )
        .analyze();
    let display = fixture.decl("main", "Display");
    let concrete = fixture.decl("main", "Concrete");
    let core = CoreDeclarationIds::default();
    let int = fixture.analysis.snapshot.declarations.form(&core.int).expect("Int type form");
    let list = fixture.analysis.snapshot.declarations.form(&core.list).expect("List type form");
    let string = fixture.analysis.snapshot.declarations.form(&core.string).expect("String type form");

    let form = |declaration, arguments: &[telos_semantic::TypeId]| {
        let mut store = (*fixture.analysis.snapshot.store).clone();
        TraitRef::form(
            &mut store,
            &fixture.analysis.snapshot.trait_headers,
            fixture.analysis.snapshot.hierarchy.as_ref(),
            declaration,
            arguments,
        )
    };

    assert!(matches!(form(concrete, &[]), Err(TraitRefFormationError::NotTrait(_))));
    assert!(matches!(
        form(display.clone(), &[]),
        Err(TraitRefFormationError::Arity { expected: 1, actual: 0, .. })
    ));
    assert!(matches!(
        form(display.clone(), &[int, int]),
        Err(TraitRefFormationError::Arity { expected: 1, actual: 2, .. })
    ));
    assert!(matches!(form(display.clone(), &[list]), Err(TraitRefFormationError::Kind { index: 0, .. })));
    let constraint_result = form(display, &[string]);
    assert!(
        matches!(constraint_result, Err(TraitRefFormationError::ConstraintUnsatisfied { index: 0 })),
        "unexpected constraint result: {constraint_result:?}"
    );
}

#[test]
fn trait_requirement_identity_is_stable_across_default_presence_and_separate_from_source_callable() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Display {
  render(_ value: Int) -> Int
}
"#,
        )
        .analyze();
    let display = fixture.decl("main", "Display");
    let selector = Selector::method("render", [SelectorSlot::Positional]).expect("render selector");
    let bodyless = TraitRequirementId::new(display.clone(), selector.clone(), DispatchSide::Instance);
    let bodyful = TraitRequirementId::new(display.clone(), selector, DispatchSide::Instance);
    let source = bodyless.source_callable();

    assert_eq!(bodyless, bodyful, "default presence must not alter requirement identity");
    assert_eq!(source.owner, CallableOwnerId::Declaration(display));
    assert_eq!(source.side, DispatchSide::Instance);
    assert_eq!(source.selector, bodyful.selector);
}

#[test]
fn traits_are_not_ordinary_inhabitable_type_forms() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Marker {
  mark() -> Unit
}
"#,
        )
        .analyze();
    let marker = fixture.decl("main", "Marker");

    assert!(fixture.analysis.snapshot.trait_headers.contains(&marker));
    assert!(fixture.analysis.snapshot.declarations.get(&marker).is_none());
}

#[test]
fn trait_surface_publishes_all_behavior_shapes_before_default_body_analysis() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Surface {
  required(_ value: Int) -> Int
  name -> String
  value=(_ next: Int) -> Int
  [_ index: Int] -> Int
  fallback() -> Int { 1 }
}

"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Surface");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");

    assert_eq!(surface.members.len(), 5);
    for (selector, default_present) in [
        (Selector::method("required", [SelectorSlot::Positional]).unwrap(), false),
        (Selector::getter("name").unwrap(), false),
        (Selector::setter("value").unwrap(), false),
        (Selector::subscript_get([SelectorSlot::Positional]).unwrap(), false),
        (Selector::method("fallback", []).unwrap(), true),
    ] {
        let member = surface.get_by_selector(&selector, DispatchSide::Instance).expect("trait surface member");
        assert_eq!(member.default_present, default_present);
        assert_eq!(member.callable, member.requirement.source_callable());
        assert_eq!(member.signature.callable, member.callable);
        let analysis = fixture.analysis.snapshot.callable_analyses.get(&member.callable);
        assert_eq!(analysis.is_some(), default_present, "only bodyful trait members receive default analysis");
        if let Some(analysis) = analysis {
            assert!(analysis.diagnostics.is_empty(), "default body diagnostics: {:?}", analysis.diagnostics);
        }
    }
    assert!(
        fixture.analysis.snapshot.surfaces.get(&declaration).is_none(),
        "trait surface must not enter ordinary dispatch surfaces"
    );
}

#[test]
fn associated_type_surface_uses_trait_owned_identity_and_exact_binding_evidence() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iterate {
  type Item
}

class Box<T> {
}

class Use {
  take(_ box: Box<Int>) -> Unit
  take_text(_ box: Box<String>) -> Unit
}

impl<T> Iterate for Box<T> {
  type Item = T
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "associated binding diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );

    let trait_declaration = fixture.decl("main", "Iterate");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&trait_declaration).expect("trait surface");
    assert_eq!(surface.associated_types.len(), 1);
    let requirement = surface.associated_type_by_name("Item").expect("Item requirement");
    assert_eq!(requirement.requirement.owner, trait_declaration);
    assert_eq!(requirement.requirement.index, 0);
    assert_eq!(requirement.kind(), Some(telos_semantic::types::id::KindId::TYPE));
    assert!(surface.members.is_empty(), "associated types are not callable requirements");

    let plan = fixture.analysis.snapshot.conformance_witness_plans.values().next().expect("conformance plan");
    assert!(plan.associated_type_plan.failures.is_empty());
    assert_eq!(plan.associated_type_plan.bindings.len(), 1);

    let int = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().int)
        .expect("Int form");
    let string = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().string)
        .expect("String form");
    let use_decl = fixture.decl("main", "Use");
    let take = fixture
        .analysis
        .snapshot
        .surfaces()
        .get(&use_decl)
        .expect("Use surface")
        .instance
        .get_callable(&Selector::method("take", [SelectorSlot::Positional]).expect("take selector"))
        .expect("take signature");
    let target = take.parameters[0].ty.ty().expect("Box<Int> type");
    let take_text = fixture
        .analysis
        .snapshot
        .surfaces()
        .get(&use_decl)
        .expect("Use surface")
        .instance
        .get_callable(&Selector::method("take_text", [SelectorSlot::Positional]).expect("take_text selector"))
        .expect("take_text signature");
    let text_target = take_text.parameters[0].ty.ty().expect("Box<String> type");
    let trait_ref = TraitRef::new(trait_declaration, Vec::new().into_boxed_slice());
    let evidence = fixture.analysis.snapshot.conformance_evidence_for(target, &trait_ref).expect("exact evidence");
    let binding = evidence.associated_types.get(&requirement.requirement).expect("exact Item binding");
    assert_eq!(binding.value, telos_semantic::impls::AssociatedTypeBindingValue::Type(int));
    let text_evidence = fixture
        .analysis
        .snapshot
        .conformance_evidence_for(text_target, &trait_ref)
        .expect("exact String evidence");
    assert_eq!(
        text_evidence.associated_types[&requirement.requirement].value,
        telos_semantic::impls::AssociatedTypeBindingValue::Type(string)
    );
}

#[test]
fn associated_type_binding_validation_is_part_of_conformance_completeness() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iterate {
  type Item
}

class Box {
}

impl Iterate for Box {
}
"#,
        )
        .analyze();
    let plan = fixture.analysis.snapshot.conformance_witness_plans.values().next().expect("conformance plan");
    let telos_semantic::impls::ConformanceCompleteness::Incomplete { failures } = &plan.completeness else {
        panic!("missing associated binding must be incomplete: {:?}", plan.completeness);
    };
    assert!(failures.iter().any(|failure| {
        matches!(failure, telos_semantic::impls::ConformanceFailure::AssociatedType(failure) if failure.reason.contains("no conformance binding"))
    }));
    let missing = failures
        .iter()
        .find_map(|failure| {
            let telos_semantic::impls::ConformanceFailure::AssociatedType(failure) = failure else {
                return None;
            };
            (failure.kind == telos_semantic::impls::AssociatedTypeBindingFailureKind::Missing).then_some(failure)
        })
        .expect("missing associated binding failure");
    assert_eq!(missing.source.module, fixture.decl("main", "Box").module);
    assert!(
        fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeMissing)
    );
    assert!(
        fixture
            .analysis
            .snapshot
            .conformance_evidence_for(
                fixture.analysis.snapshot.declarations.form(&fixture.decl("main", "Box")).expect("Box form"),
                &TraitRef::new(fixture.decl("main", "Iterate"), Vec::new().into_boxed_slice()),
            )
            .is_none()
    );
}

#[test]
fn associated_type_binding_is_rejected_in_inherent_impls() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"class Box {
}

impl Box {
  type Item = Int
}
"#,
        )
        .analyze();
    assert!(
        fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeInherentUnsupported)
    );
}

#[test]
fn enum_root_conformance_allows_class_side_trait_requirement() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait ProbeIdentity {
  Self.empty -> Self
}

data ProbeEnum {
  Empty
}

impl ProbeIdentity for ProbeEnum {
  Self.empty -> ProbeEnum { ProbeEnum::Empty }
}
"#,
        )
        .analyze();

    assert!(
        !fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::EnumCaseStaticBehaviorUnsupported),
        "enum-root conformances must allow class-side trait requirements; diagnostics: {:?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn enum_inherent_class_side_requirement_remains_rejected() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"data ProbeEnum {
  Empty
}

impl ProbeEnum {
  Self.empty -> ProbeEnum
}
"#,
        )
        .analyze();

    assert!(
        fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::EnumCaseStaticBehaviorUnsupported),
        "bodyless inherent class-side requirements on enum roots must remain rejected"
    );
}

#[test]
fn associated_type_names_are_trait_local_and_duplicate_declarations_are_rejected() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait First {
  type Item
  type Item
}

trait Second {
  type Item
}
"#,
        )
        .analyze();
    let first = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&fixture.decl("main", "First"))
        .expect("First surface");
    let second = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&fixture.decl("main", "Second"))
        .expect("Second surface");
    assert_eq!(first.associated_types.len(), 1);
    assert_eq!(second.associated_types.len(), 1);
    assert_ne!(
        first.associated_type_by_name("Item").expect("First Item").requirement,
        second.associated_type_by_name("Item").expect("Second Item").requirement
    );
    assert!(
        fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeDuplicate)
    );
}

#[test]
fn associated_type_binding_negative_matrix_is_deterministic() {
    let duplicate = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iterate {
  type Item
}

class Box {
}

impl Iterate for Box {
  type Item = Int
  type Item = String
}
"#,
        )
        .analyze();
    assert!(
        duplicate
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeDuplicate)
    );

    let unknown = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iterate {
  type Item
}

class Box {
}

impl Iterate for Box {
  type Extra = Int
}
"#,
        )
        .analyze();
    assert!(
        unknown
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeUnknown)
    );

    let invalid = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iterate {
  type Item
}

class Box {
}

impl Iterate for Box {
  type Item = Missing
}
"#,
        )
        .analyze();
    assert!(
        invalid
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeBindingInvalid)
    );
}

#[test]
fn direct_field_delegation_negative_matrix_is_deterministic() {
    let missing = WorkspaceFixture::new().module("main", "class Counter { count via _missing }\n").analyze();
    assert!(
        missing
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::DelegationFieldNotFound)
    );
    let missing_getter = CallableId::new(
        missing.decl("main", "Counter"),
        Selector::getter("count").expect("count getter"),
        DispatchSide::Instance,
    );
    assert!(
        missing.analysis.snapshot.callable_signatures.get(&missing_getter).is_none(),
        "a missing backing field must not publish a getter signature"
    );

    let untyped = WorkspaceFixture::new()
        .module("main", "class Counter { _count\n count via _count }\n")
        .analyze();
    assert!(
        untyped
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::DelegationFieldTypeRequired)
    );
    let untyped_getter = CallableId::new(
        untyped.decl("main", "Counter"),
        Selector::getter("count").expect("count getter"),
        DispatchSide::Instance,
    );
    assert!(
        untyped.analysis.snapshot.callable_signatures.get(&untyped_getter).is_none(),
        "an untyped backing field must not publish a getter signature"
    );

    let immutable = WorkspaceFixture::new()
        .module("main", "class Counter { _count: Int\n count=(_) via _count }\n")
        .analyze();
    assert!(
        immutable
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::DelegationSetterRequiresMutableField)
    );
    let immutable_setter = CallableId::new(
        immutable.decl("main", "Counter"),
        Selector::setter("count").expect("count setter"),
        DispatchSide::Instance,
    );
    assert!(
        immutable.analysis.snapshot.callable_signatures.get(&immutable_setter).is_none(),
        "an invalid immutable backing field must not publish a setter signature"
    );

    let superclass = WorkspaceFixture::new()
        .module("main", "class Base { mut _count: Int }\nclass Child is Base { count via _count }\n")
        .analyze();
    assert!(
        superclass
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::DelegationFieldNotFound)
    );
}

#[test]
fn delegated_accessors_conflict_with_explicit_ordinary_accessors() {
    let getter = WorkspaceFixture::new()
        .module("main", "class Counter { mut _count: Int\n count -> Int { _count }\n count via _count }\n")
        .analyze();
    assert!(
        getter
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::ImplMemberConflict)
    );

    let setter = WorkspaceFixture::new()
        .module(
            "main",
            "class Counter { mut _count: Int\n count=(_ value: Int) { _count = value }\n mut count via _count }\n",
        )
        .analyze();
    assert!(
        setter
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::ImplMemberConflict)
    );
}

#[test]
fn trait_property_and_class_via_publish_ordinary_accessor_surface() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Counter {
  count: Int
  mut total: Int
}

class CounterImpl {
  mut _count: Int
  count via _count
  mut total via _count
}
"#,
        )
        .analyze();
    assert!(!fixture.analysis.snapshot.has_errors(), "class/property semantic update produced errors");

    let class = fixture.decl("main", "CounterImpl");
    let surface = fixture.analysis.snapshot.surfaces().get(&class).expect("class surface");
    let count = Selector::getter("count").expect("count getter");
    let total_getter = Selector::getter("total").expect("total getter");
    let total_setter = Selector::setter("total").expect("total setter");
    assert!(surface.instance.get_callable(&count).is_some());
    assert!(surface.instance.get_callable(&total_getter).is_some());
    assert!(surface.instance.get_callable(&total_setter).is_some());

    let trait_surface = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&fixture.decl("main", "Counter"))
        .expect("trait surface");
    assert!(trait_surface.get_by_selector(&count, DispatchSide::Instance).is_some());
    assert!(trait_surface.get_by_selector(&total_getter, DispatchSide::Instance).is_some());
    assert!(trait_surface.get_by_selector(&total_setter, DispatchSide::Instance).is_some());
}

#[test]
fn stored_property_accessors_publish_canonical_signatures() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"class Stored {
  mut _name: String
  name via _name
  mut writable_name via _name

  readonly_prop: Int = 1
  mut writable_prop: Int = 2
  inferred_prop = 1
  mut inferred_mut = 2

  read_name -> String { self.name }
  write_name(_ value: String) -> Unit { self.writable_name = value }
  read_readonly -> Int { self.readonly_prop }
  write_writable(_ value: Int) -> Unit { self.writable_prop = value }
  read_inferred -> Int { self.inferred_prop }
  write_inferred_mut(_ value: Int) -> Unit { self.inferred_mut = value }
}
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "stored property callers produced errors: {:#?}", snapshot.diagnostics);

    let class = fixture.decl("main", "Stored");
    let surface = snapshot.surfaces().get(&class).expect("Stored declaration surface");
    for (property, writable) in [
        ("name", false),
        ("writable_name", true),
        ("readonly_prop", false),
        ("writable_prop", true),
        ("inferred_prop", false),
        ("inferred_mut", true),
    ] {
        let getter = Selector::getter(property).expect("property getter selector");
        let getter_id = surface
            .instance
            .get_callable_id(&getter)
            .unwrap_or_else(|| panic!("{property} getter is on the declaration surface"));
        let expected_getter = CallableId::new(class.clone(), getter.clone(), DispatchSide::Instance);
        assert_eq!(getter_id, &expected_getter, "{property} getter identity");
        let getter_signature = snapshot
            .callable_signatures
            .get(getter_id)
            .unwrap_or_else(|| panic!("{property} getter has a canonical callable signature"));
        assert_eq!(getter_signature.callable, expected_getter, "{property} getter signature identity");

        let setter = Selector::setter(property).expect("property setter selector");
        let expected_setter = CallableId::new(class.clone(), setter.clone(), DispatchSide::Instance);
        if writable {
            let setter_id = surface
                .instance
                .get_callable_id(&setter)
                .unwrap_or_else(|| panic!("writable {property} setter is on the declaration surface"));
            assert_eq!(setter_id, &expected_setter, "{property} setter identity");
            let setter_signature = snapshot
                .callable_signatures
                .get(setter_id)
                .unwrap_or_else(|| panic!("writable {property} setter has a canonical callable signature"));
            assert_eq!(setter_signature.callable, expected_setter, "{property} setter signature identity");
        } else {
            assert!(
                surface.instance.get_callable_id(&setter).is_none(),
                "read-only {property} has no setter surface"
            );
            assert!(
                snapshot.callable_signatures.get(&expected_setter).is_none(),
                "read-only {property} has no setter signature"
            );
        }
    }

    for caller in [
        "read_name",
        "write_name",
        "read_readonly",
        "write_writable",
        "read_inferred",
        "write_inferred_mut",
    ] {
        assert!(
            snapshot
                .callable_analyses
                .keys()
                .any(|callable| callable.declaration_owner() == &class && callable.selector.encode().contains(caller)),
            "{caller} body was checked"
        );
    }
}

#[test]
fn trait_property_accepts_explicit_ordinary_getter_and_setter_witnesses() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Counter {
  mut count: Int
}

class CounterImpl {
  mut _count: Int
  count -> Int { _count }
  count=(_ value: Int) { _count = value }
}

impl Counter for CounterImpl {
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "explicit property witnesses produced errors: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let target = fixture
        .analysis
        .snapshot
        .declarations
        .form(&fixture.decl("main", "CounterImpl"))
        .expect("CounterImpl form");
    let trait_ref = TraitRef::new(fixture.decl("main", "Counter"), Vec::new().into_boxed_slice());
    let evidence = fixture
        .analysis
        .snapshot
        .conformance_evidence_for(target, &trait_ref)
        .expect("complete property conformance");
    assert_eq!(evidence.requirements.len(), 2, "getter and setter should be ordinary witness selections");
}

#[test]
fn conformance_local_via_is_rejected_without_target_private_field_access() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait CounterTrait {
  mut count: Int
}

class Counter {
  mut _count: Int
}

impl CounterTrait for Counter {
  mut count via _count
}
"#,
        )
        .analyze();
    assert!(
        fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::DelegationInConformanceUnsupported)
    );
}

#[test]
fn trait_surface_reuses_actual_trait_and_member_generic_binders() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Mapper<T> {
  map<U>(_ value: T) -> U
}
"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Mapper");
    let header = fixture.analysis.snapshot.trait_headers.get(&declaration).expect("trait header");
    let trait_parameter = header.generic_signature.as_ref().expect("trait generic signature").parameters[0];
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    let selector = Selector::method("map", [SelectorSlot::Positional]).unwrap();
    let member = surface.get_by_selector(&selector, DispatchSide::Instance).expect("map member");
    let parameter_type = member.signature.parameters[0].declared_type.canonical_type().expect("T parameter type");
    assert!(matches!(fixture.analysis.snapshot.store.get(parameter_type), telos_semantic::TypeData::Parameter(id) if *id == trait_parameter));
    let member_generics = member.signature.generics.as_ref().expect("member generic signature");
    assert_eq!(member_generics.owner, telos_semantic::TypeParameterOwner::Callable(member.callable.clone()));
    assert_eq!(member_generics.parameters.len(), 1);
}

#[test]
fn trait_associated_projection_formation_is_source_order_independent_and_nested() {
    let before = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Before {
  type Item
  get -> Option<Self::Item>
}
"#,
        )
        .analyze();
    let after = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait After {
  get -> Option<Self::Item>
  type Item
}
"#,
        )
        .analyze();

    for (fixture, trait_name) in [(&before, "Before"), (&after, "After")] {
        assert!(
            !fixture.analysis.snapshot.has_errors(),
            "projection diagnostics: {:?}",
            fixture.analysis.snapshot.diagnostics
        );
        let declaration = fixture.decl("main", trait_name);
        let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");
        let member = surface
            .get_by_selector(&Selector::getter("get").expect("getter selector"), DispatchSide::Instance)
            .expect("get requirement");
        let option = member.signature.declared_return.canonical_type().expect("Option<Self::Item> type");
        let telos_semantic::TypeData::Applied { arguments, .. } = fixture.analysis.snapshot.store.get(option) else {
            panic!("expected nested Option application");
        };
        assert_eq!(arguments.len(), 1);
        let argument = arguments[0].as_type_id().expect("type-only Option argument");
        let telos_semantic::TypeData::AssociatedProjection(projection) = fixture.analysis.snapshot.store.get(argument) else {
            panic!("expected nested associated projection");
        };
        assert_eq!(projection.trait_ref.declaration, declaration);
        assert_eq!(projection.trait_ref.arguments.len(), 0);
        assert_eq!(projection.requirement.owner, declaration);
        assert_eq!(projection.requirement.index, 0);
        assert!(matches!(
            fixture.analysis.snapshot.store.get(projection.subject),
            telos_semantic::TypeData::SelfType(_)
        ));
    }
}

#[test]
fn trait_associated_projection_same_spelling_is_trait_owned() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait First {
  type Item
  get -> Self::Item
}

trait Second {
  type Item
  get -> Self::Item
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "projection diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );

    let projection = |trait_name: &str| {
        let declaration = fixture.decl("main", trait_name);
        let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");
        let member = surface
            .get_by_selector(&Selector::getter("get").expect("getter selector"), DispatchSide::Instance)
            .expect("get requirement");
        let ty = member.signature.declared_return.canonical_type().expect("projection type");
        let telos_semantic::TypeData::AssociatedProjection(projection) = fixture.analysis.snapshot.store.get(ty) else {
            panic!("expected associated projection");
        };
        projection.clone()
    };
    let first = projection("First");
    let second = projection("Second");
    assert_ne!(first, second);
    assert_ne!(first.trait_ref.declaration, second.trait_ref.declaration);
    assert_ne!(first.requirement.owner, second.requirement.owner);
    assert_eq!(first.requirement.index, second.requirement.index);
}

#[test]
fn generic_trait_associated_projection_retains_abstract_trait_arguments() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Converter<Target> {
  type Output
  convert -> Self::Output
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "projection diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let declaration = fixture.decl("main", "Converter");
    let header = fixture.analysis.snapshot.trait_headers.get(&declaration).expect("trait header");
    let parameter = header.generic_signature.as_ref().expect("generic signature").parameters[0];
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    let member = surface
        .get_by_selector(&Selector::getter("convert").expect("getter selector"), DispatchSide::Instance)
        .expect("convert requirement");
    let ty = member.signature.declared_return.canonical_type().expect("projection type");
    let telos_semantic::TypeData::AssociatedProjection(projection) = fixture.analysis.snapshot.store.get(ty) else {
        panic!("expected associated projection");
    };
    let mut expected_store = (*fixture.analysis.snapshot.store).clone();
    let expected_parameter_form = expected_store.parameter_form(parameter);
    assert_eq!(projection.trait_ref.declaration, declaration);
    assert_eq!(projection.trait_ref.arguments.as_ref(), &[expected_parameter_form]);
    assert_eq!(projection.requirement.owner, declaration);
    assert_eq!(projection.requirement.index, 0);
}

#[test]
fn unknown_trait_associated_projection_reports_written_name() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait MissingAssociation {
  get -> Self::Missing
}
"#,
        )
        .analyze();
    let diagnostics = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::AssociatedTypeUnknown)
        .collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 1, "unexpected associated projection diagnostics: {diagnostics:?}");
    assert!(diagnostics[0].message.contains("Missing"));
    assert!(diagnostics[0].primary.range.start < diagnostics[0].primary.range.end);
}

#[test]
fn source_conformance_projection_normalizes_sibling_bindings_and_local_signatures() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Sequence {
  type Element
  type Collection
  next -> Option<Self::Element>
}

class List<T> {
}

impl<T> Sequence for List<T> {
  type Element = T
  type Collection = List<Self::Element>
  next -> Option<Self::Element> { None }
}
"#,
        )
        .analyze();
    assert!(!fixture.analysis.snapshot.all_diagnostics().any(|diagnostic| matches!(
        diagnostic.code,
        telos_semantic::DiagnosticCode::AssociatedTypeUnknown | telos_semantic::DiagnosticCode::AssociatedTypeBindingInvalid
    )));

    let declaration = fixture.decl("main", "Sequence");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    let element = surface.associated_type_by_name("Element").expect("Element requirement");
    let collection = surface.associated_type_by_name("Collection").expect("Collection requirement");
    let impl_id = ImplId::new(fixture.module("main").clone(), ImplLocalId(2));
    let plan = fixture
        .analysis
        .snapshot
        .conformance_witness_plans
        .get(&telos_semantic::identity::ConformanceHeadId::new(impl_id.clone(), 0))
        .expect("conformance plan");
    let element_binding = plan.associated_type_plan.bindings.get(&element.requirement).expect("Element binding");
    let collection_binding = plan.associated_type_plan.bindings.get(&collection.requirement).expect("Collection binding");
    let telos_semantic::impls::AssociatedTypeBindingValue::Type(element_type) = &element_binding.value_template else {
        panic!("expected concrete Element binding");
    };
    let telos_semantic::TypeData::Parameter(element_parameter) = fixture.analysis.snapshot.store.get(*element_type) else {
        panic!("expected Element = T source parameter");
    };
    assert!(matches!(
        fixture.analysis.snapshot.store.type_parameter(*element_parameter).owner,
        telos_semantic::TypeParameterOwner::Impl(_)
    ));
    let telos_semantic::impls::AssociatedTypeBindingValue::Type(collection_type) = &collection_binding.value_template else {
        panic!("expected concrete Collection binding");
    };
    let telos_semantic::TypeData::Applied { arguments, .. } = fixture.analysis.snapshot.store.get(*collection_type) else {
        panic!("expected Collection = List<T> source application");
    };
    assert_eq!(arguments.len(), 1);
    assert_eq!(
        fixture
            .analysis
            .snapshot
            .store
            .get(arguments[0].as_type_id().expect("type-only Collection argument")),
        fixture.analysis.snapshot.store.get(*element_type)
    );

    let next = telos_semantic::CallableId::new(
        CallableOwnerId::Conformance(impl_id.clone()),
        Selector::getter("next").expect("next selector"),
        DispatchSide::Instance,
    );
    let signature = fixture.analysis.snapshot.callable_signatures.get(&next).expect("source conformance signature");
    let option = signature.declared_return.canonical_type().expect("Option<T> source return");
    let telos_semantic::TypeData::Applied { arguments, .. } = fixture.analysis.snapshot.store.get(option) else {
        panic!("expected Option<T> source return");
    };
    assert_eq!(arguments.len(), 1);
    assert_eq!(
        fixture
            .analysis
            .snapshot
            .store
            .get(arguments[0].as_type_id().expect("type-only Option argument")),
        fixture.analysis.snapshot.store.get(*element_type)
    );
    assert_eq!(plan.associated_type_plan.failures.len(), 0);
}

#[test]
fn source_conformance_projection_is_order_independent_and_cycles_are_incomplete() {
    let make_fixture = |bindings: &str| {
        WorkspaceFixture::new()
            .module(
                "main",
                format!(
                    "trait Sequence {{\n  type Element\n  type Collection\n  next -> Option<Self::Element>\n}}\n\nclass List<T> {{\n}}\n\nimpl<T> Sequence for List<T> {{\n{bindings}\n  next -> Option<Self::Element> {{ None }}\n}}\n"
                ),
            )
            .analyze()
    };
    let forward = make_fixture("  type Element = T\n  type Collection = List<Self::Element>");
    let reverse = make_fixture("  type Collection = List<Self::Element>\n  type Element = T");

    for fixture in [&forward, &reverse] {
        assert!(!fixture.analysis.snapshot.all_diagnostics().any(|diagnostic| matches!(
            diagnostic.code,
            telos_semantic::DiagnosticCode::AssociatedTypeUnknown | telos_semantic::DiagnosticCode::AssociatedTypeBindingInvalid
        )));
        let plan = fixture.analysis.snapshot.conformance_witness_plans.values().next().expect("conformance plan");
        assert!(plan.associated_type_plan.failures.is_empty());
        assert_eq!(plan.associated_type_plan.bindings.len(), 2);
    }
    let forward_plan = forward.analysis.snapshot.conformance_witness_plans.values().next().expect("forward plan");
    let reverse_plan = reverse.analysis.snapshot.conformance_witness_plans.values().next().expect("reverse plan");
    assert_eq!(
        forward_plan
            .associated_type_plan
            .bindings
            .values()
            .map(|binding| binding.value_template.clone())
            .collect::<Vec<_>>()
            .len(),
        2
    );
    assert_eq!(
        reverse_plan
            .associated_type_plan
            .bindings
            .values()
            .map(|binding| binding.value_template.clone())
            .collect::<Vec<_>>()
            .len(),
        2
    );

    let cycle = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Cyclic {
  type A
  type B
}

class Box {
}

impl Cyclic for Box {
  type A = Self::B
  type B = Self::A
}
"#,
        )
        .analyze();
    let cycle_plan = cycle.analysis.snapshot.conformance_witness_plans.values().next().expect("cycle plan");
    assert!(matches!(
        cycle_plan.completeness,
        telos_semantic::impls::ConformanceCompleteness::Incomplete { .. }
    ));
    assert!(
        cycle_plan
            .associated_type_plan
            .failures
            .iter()
            .any(|failure| failure.reason.contains("cyclic associated type binding"))
    );
}

#[test]
fn exact_projection_normalization_consumes_published_associated_evidence() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iterate {
  type Item
}

class Box<T> {
}

impl<T> Iterate for Box<T> {
  type Item = T
}
"#,
        )
        .analyze();
    let trait_declaration = fixture.decl("main", "Iterate");
    let target_declaration = fixture.decl("main", "Box");
    let int = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().int)
        .expect("Int form");
    let box_form = fixture.analysis.snapshot.declarations.form(&target_declaration).expect("Box form");
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let target = store.apply_type_form(box_form, &[int]).expect("Box<Int>");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&trait_declaration).expect("trait surface");
    let requirement = surface.associated_type_by_name("Item").expect("Item requirement");
    let trait_ref = TraitRef::new(trait_declaration, Vec::new().into_boxed_slice());
    let projection = store.associated_projection(target, trait_ref, requirement.requirement.clone());

    let mut budget = telos_semantic::QueryBudget::default();
    let cancel = telos_semantic::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: None,
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );
    assert_eq!(
        telos_semantic::types::normalize_type(&mut store, projection, &mut context),
        telos_semantic::types::ProjectionNormalizationResult::Normalized(int)
    );

    let option_form = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().option)
        .expect("Option type form");
    let nested = store.apply_type_form(option_form, &[projection]).expect("Option projection");
    let nested_result = telos_semantic::types::normalize_type(&mut store, nested, &mut context);
    let telos_semantic::types::ProjectionNormalizationResult::Normalized(nested) = nested_result else {
        panic!("expected nested exact projection normalization, got {nested_result:?}");
    };
    let telos_semantic::TypeData::Applied { arguments, .. } = store.get(nested) else {
        panic!("expected normalized Option application, got {:?}", store.get(nested));
    };
    assert_eq!(arguments.as_ref(), &[telos_semantic::types::store::StaticArgument::Term(int)]);
}

#[test]
fn exact_projection_integration_normalizes_parameter_and_return_witness_contracts() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Iter {
  type Item
  next -> Option<Self::Item>
  accept(_ value: Self::Item) -> Self::Item
}

class List<T> {
}

impl<T> Iter for List<T> {
  type Item = T
  next -> Option<T> { None }
  accept(_ value: T) -> T { value }
}
"#,
        )
        .analyze();
    let iterator = fixture.decl("main", "Iter");
    let list = fixture.decl("main", "List");
    let int = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().int)
        .expect("Int form");
    let list_form = fixture.analysis.snapshot.declarations.form(&list).expect("List form");
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let target = store.apply_type_form(list_form, &[int]).expect("List<Int>");
    let trait_ref = TraitRef::new(iterator.clone(), Vec::new().into_boxed_slice());
    let evidence = match telos_semantic::impls::resolve_conformance_evidence_with_surfaces(
        &fixture.analysis.snapshot.conformance_index,
        &fixture.analysis.snapshot.conformance_witness_plans,
        &fixture.analysis.snapshot.trait_surfaces,
        &fixture.analysis.snapshot.declarations,
        &mut store,
        fixture.analysis.snapshot.hierarchy.as_ref(),
        target,
        &trait_ref,
    ) {
        telos_semantic::impls::ConformanceResolution::Proven(evidence) => evidence,
        other => panic!("expected exact Iter evidence, got {other:?}"),
    };
    let item = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&iterator)
        .expect("Iter surface")
        .associated_type_by_name("Item")
        .expect("Item requirement")
        .requirement
        .clone();
    assert_eq!(
        evidence.associated_types.get(&item).expect("exact Item binding").value,
        telos_semantic::impls::AssociatedTypeBindingValue::Type(int)
    );

    let surface = fixture.analysis.snapshot.trait_surfaces.get(&iterator).expect("Iter surface");
    let next = surface
        .get_by_selector(&Selector::getter("next").expect("next selector"), DispatchSide::Instance)
        .expect("next requirement")
        .requirement
        .clone();
    let accept = surface
        .get_by_selector(
            &Selector::method("accept", vec![SelectorSlot::Positional]).expect("accept selector"),
            DispatchSide::Instance,
        )
        .expect("accept requirement")
        .requirement
        .clone();
    let next_return = evidence
        .requirement_views
        .get(&next)
        .expect("next view")
        .signature
        .declared_return
        .canonical_type()
        .expect("next return");
    let telos_semantic::TypeData::Applied { arguments, .. } = store.get(next_return) else {
        panic!("expected normalized Option<Int>, got {:?}", store.get(next_return));
    };
    assert_eq!(arguments.as_ref(), &[telos_semantic::types::store::StaticArgument::Term(int)]);
    assert_eq!(
        evidence.requirement_views.get(&accept).expect("accept view").signature.parameters[0]
            .declared_type
            .canonical_type(),
        Some(int)
    );
    assert_eq!(
        evidence
            .requirement_views
            .get(&accept)
            .expect("accept view")
            .signature
            .declared_return
            .canonical_type(),
        Some(int)
    );
}

#[test]
fn trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Defaulted {
  type Item
  echo(_ value: Self::Item) -> Self::Item { value }
}

class Box {
}

impl Defaulted for Box {
  type Item = Int
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "unexpected diagnostics: {:?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
    let defaulted = fixture.decl("main", "Defaulted");
    let target = fixture.analysis.snapshot.declarations.form(&fixture.decl("main", "Box")).expect("Box form");
    let int = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().int)
        .expect("Int form");
    let trait_ref = TraitRef::new(defaulted.clone(), Vec::new().into_boxed_slice());
    let evidence = fixture
        .analysis
        .snapshot
        .conformance_evidence_for(target, &trait_ref)
        .expect("default-backed evidence");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&defaulted).expect("Defaulted surface");
    let requirement = surface
        .get_by_selector(
            &Selector::method("echo", vec![SelectorSlot::Positional]).expect("echo selector"),
            DispatchSide::Instance,
        )
        .expect("echo requirement")
        .requirement
        .clone();
    assert!(matches!(
        evidence.requirements.get(&requirement),
        Some(telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. })
    ));
    assert_eq!(
        evidence.requirement_views.get(&requirement).expect("echo view").signature.parameters[0]
            .declared_type
            .canonical_type(),
        Some(int)
    );
    assert_eq!(
        evidence
            .requirement_views
            .get(&requirement)
            .expect("echo view")
            .signature
            .declared_return
            .canonical_type(),
        Some(int)
    );
}

#[test]
fn normalized_associated_projection_rejects_incompatible_witness() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Typed {
  type Item
  echo(_ value: Self::Item) -> Self::Item
}

class Box {
}

impl Typed for Box {
  type Item = Int
  echo(_ value: String) -> String { value }
}
"#,
        )
        .analyze();
    let plan = fixture
        .analysis
        .snapshot
        .conformance_witness_plans
        .values()
        .next()
        .expect("Typed conformance plan");
    assert!(
        matches!(
            plan.completeness,
            telos_semantic::impls::ConformanceCompleteness::Incomplete { ref failures }
                if failures.iter().any(|failure| matches!(failure, telos_semantic::impls::ConformanceFailure::Behavioral(failure) if failure.reason.contains("subtype") || failure.reason.contains("type")))
        ),
        "expected normalized witness incompatibility, got {:?}",
        plan.completeness
    );
}

#[test]
fn projection_normalization_modes_preserve_symbolic_source_and_unknown_states() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Abstract {
  type Item
  get -> Self::Item
}

trait Other {
  type Item
}

class Box<T> {
}

impl<T> Abstract for Box<T> {
  type Item = T
}
"#,
        )
        .analyze();
    let abstract_declaration = fixture.decl("main", "Abstract");
    let abstract_surface = fixture.analysis.snapshot.trait_surfaces.get(&abstract_declaration).expect("Abstract surface");
    let abstract_member = abstract_surface
        .get_by_selector(&Selector::getter("get").expect("get selector"), DispatchSide::Instance)
        .expect("get requirement");
    let abstract_projection = abstract_member.signature.declared_return.canonical_type().expect("abstract projection");
    let abstract_trait_ref = match fixture.analysis.snapshot.store.get(abstract_projection) {
        telos_semantic::TypeData::AssociatedProjection(projection) => projection.trait_ref.clone(),
        other => panic!("expected abstract projection, got {other:?}"),
    };
    let mut abstract_store = (*fixture.analysis.snapshot.store).clone();
    let mut abstract_budget = telos_semantic::QueryBudget::default();
    let abstract_cancel = telos_semantic::CancellationToken::new();
    let mut abstract_context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::AbstractTrait {
            trait_ref: &abstract_trait_ref,
        },
        &mut abstract_budget,
        &abstract_cancel,
    );
    assert_eq!(
        telos_semantic::types::normalize_type(&mut abstract_store, abstract_projection, &mut abstract_context),
        telos_semantic::types::ProjectionNormalizationResult::Symbolic(abstract_projection)
    );

    let source_plan = fixture.analysis.snapshot.conformance_witness_plans.values().next().expect("source plan");
    let source_requirement = source_plan
        .associated_type_plan
        .bindings
        .keys()
        .next()
        .expect("source associated requirement")
        .clone();
    let source_binding = source_plan.associated_type_plan.bindings.get(&source_requirement).expect("source binding");
    let source_target = source_plan.target_template;
    let source_trait_ref = source_plan.trait_ref_template.clone();
    let mut source_store = (*fixture.analysis.snapshot.store).clone();
    let source_projection = source_store.associated_projection(source_target, source_trait_ref.clone(), source_requirement);
    let mut source_budget = telos_semantic::QueryBudget::default();
    let source_cancel = telos_semantic::CancellationToken::new();
    let mut source_context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::SourceConformance {
            trait_ref: &source_trait_ref,
            target: source_target,
            plan: &source_plan.associated_type_plan,
        },
        &mut source_budget,
        &source_cancel,
    );
    let telos_semantic::impls::AssociatedTypeBindingValue::Type(source_type) = &source_binding.value_template else {
        panic!("expected concrete source binding");
    };
    assert_eq!(
        telos_semantic::types::normalize_type(&mut source_store, source_projection, &mut source_context),
        telos_semantic::types::ProjectionNormalizationResult::Normalized(*source_type)
    );

    let other_declaration = fixture.decl("main", "Other");
    let other_requirement = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&other_declaration)
        .expect("Other surface")
        .associated_type_by_name("Item")
        .expect("Other Item")
        .requirement
        .clone();
    let box_declaration = fixture.decl("main", "Box");
    let box_form = fixture.analysis.snapshot.declarations.form(&box_declaration).expect("Box form");
    let int = fixture
        .analysis
        .snapshot
        .declarations
        .form(&CoreDeclarationIds::default().int)
        .expect("Int form");
    let mut exact_store = (*fixture.analysis.snapshot.store).clone();
    let exact_target = exact_store.apply_type_form(box_form, &[int]).expect("Box<Int>");
    let other_ref = TraitRef::new(other_declaration, Vec::new().into_boxed_slice());
    let other_projection = exact_store.associated_projection(exact_target, other_ref, other_requirement);
    let mut exact_budget = telos_semantic::QueryBudget::default();
    let exact_cancel = telos_semantic::CancellationToken::new();
    let mut exact_context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: None,
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut exact_budget,
        &exact_cancel,
    );
    assert_eq!(
        telos_semantic::types::normalize_type(&mut exact_store, other_projection, &mut exact_context),
        telos_semantic::types::ProjectionNormalizationResult::Unknown(telos_semantic::UnknownReason::UnderconstrainedTypeVariable)
    );
}

#[test]
fn projection_normalization_propagates_cancellation_and_budget_states() {
    let mut store = telos_semantic::TypeStore::new();
    let ty = store.unit();
    let cancel = telos_semantic::CancellationToken::new();
    cancel.cancel();
    let mut budget = telos_semantic::QueryBudget::default();
    let trait_ref = TraitRef::new(fixture_module(), Vec::new().into_boxed_slice());
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::AbstractTrait { trait_ref: &trait_ref },
        &mut budget,
        &cancel,
    );
    assert_eq!(
        telos_semantic::types::normalize_type(&mut store, ty, &mut context),
        telos_semantic::types::ProjectionNormalizationResult::Cancelled
    );

    let cancel = telos_semantic::CancellationToken::new();
    let mut budget = telos_semantic::QueryBudget::new(0);
    let trait_ref = TraitRef::new(fixture_module(), Vec::new().into_boxed_slice());
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::AbstractTrait { trait_ref: &trait_ref },
        &mut budget,
        &cancel,
    );
    assert!(matches!(
        telos_semantic::types::normalize_type(&mut store, ty, &mut context),
        telos_semantic::types::ProjectionNormalizationResult::BudgetExceeded(_)
    ));
}

#[test]
fn source_projection_normalization_detects_recursive_binding_cycles() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Cyclic {
  type A
  type B
}

class Box {
}

impl Cyclic for Box {
  type A = Self::B
  type B = Self::A
}
"#,
        )
        .analyze();
    let plan = fixture.analysis.snapshot.conformance_witness_plans.values().next().expect("cycle plan");
    let requirement = plan.associated_type_plan.bindings.keys().next().expect("cycle requirement").clone();
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let projection = store.associated_projection(plan.target_template, plan.trait_ref_template.clone(), requirement);
    let mut budget = telos_semantic::QueryBudget::default();
    let cancel = telos_semantic::CancellationToken::new();
    let trait_ref = plan.trait_ref_template.clone();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::SourceConformance {
            trait_ref: &trait_ref,
            target: plan.target_template,
            plan: &plan.associated_type_plan,
        },
        &mut budget,
        &cancel,
    );
    assert_eq!(
        telos_semantic::types::normalize_type(&mut store, projection, &mut context),
        telos_semantic::types::ProjectionNormalizationResult::Recursive
    );
}

#[test]
fn exact_projection_normalization_preserves_exact_enum_case_identity() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Tagged {
  type Item
}

data Status {
  Ready
  Waiting
}

impl Tagged for Status::Ready {
  type Item = Self
}
"#,
        )
        .analyze();
    let trait_declaration = fixture.decl("main", "Tagged");
    let status_declaration = fixture.decl("main", "Status");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&trait_declaration).expect("Tagged surface");
    let requirement = surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();
    let (_, contribution) = fixture.analysis.snapshot.conformance_index.iter().next().expect("case conformance");
    let telos_semantic::impls::ConformanceTarget::ExactEnumCase(variant) = &contribution.target else {
        panic!("expected exact enum-case conformance");
    };
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let status = fixture.analysis.snapshot.declarations.form(&status_declaration).expect("Status type");
    let target = store.exact_case_type(variant, status).expect("Status::Ready type");
    let trait_ref = TraitRef::new(trait_declaration, Vec::new().into_boxed_slice());
    let projection = store.associated_projection(target, trait_ref, requirement);
    let mut budget = telos_semantic::QueryBudget::default();
    let cancel = telos_semantic::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: None,
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );
    let normalized = match telos_semantic::types::normalize_type(&mut store, projection, &mut context) {
        telos_semantic::types::ProjectionNormalizationResult::Normalized(ty) => ty,
        other => panic!("expected exact enum-case normalization, got {other:?}"),
    };
    assert!(matches!(store.get(normalized), telos_semantic::TypeData::ExactCase { .. }));
    assert_eq!(normalized, target);
}

#[test]
fn exact_projection_normalization_preserves_ambiguity() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Tagged {
  type Item
}

class Value<T> {
}

class Marker {
}

impl<T> Tagged for Value<T> {
  type Item = T
}

impl Tagged for Value<Marker> {
  type Item = Int
}
"#,
        )
        .analyze();
    let trait_declaration = fixture.decl("main", "Tagged");
    let value_declaration = fixture.decl("main", "Value");
    let marker_declaration = fixture.decl("main", "Marker");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&trait_declaration).expect("Tagged surface");
    let requirement = surface.associated_type_by_name("Item").expect("Item requirement").requirement.clone();
    let value_form = fixture.analysis.snapshot.declarations.form(&value_declaration).expect("Value form");
    let marker = fixture.analysis.snapshot.declarations.form(&marker_declaration).expect("Marker form");
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let target = store.apply_type_form(value_form, &[marker]).expect("Value<Marker>");
    let trait_ref = TraitRef::new(trait_declaration, Vec::new().into_boxed_slice());
    let projection = store.associated_projection(target, trait_ref, requirement);
    let mut budget = telos_semantic::QueryBudget::default();
    let cancel = telos_semantic::CancellationToken::new();
    let mut context = telos_semantic::types::ProjectionNormalizationContext::new(
        telos_semantic::types::ProjectionNormalizationMode::Exact {
            conformance_index: &fixture.analysis.snapshot.conformance_index,
            witness_plans: &fixture.analysis.snapshot.conformance_witness_plans,
            trait_surfaces: &fixture.analysis.snapshot.trait_surfaces,
            derived_rules: None,
            declarations: &fixture.analysis.snapshot.declarations,
            hierarchy: fixture.analysis.snapshot.hierarchy.as_ref(),
        },
        &mut budget,
        &cancel,
    );
    let result = telos_semantic::types::normalize_type(&mut store, projection, &mut context);
    assert!(
        matches!(result, telos_semantic::types::ProjectionNormalizationResult::Ambiguous(ref candidates) if candidates.len() == 2),
        "expected ambiguity, got {result:?}"
    );
}

fn fixture_module() -> telos_semantic::DeclarationId {
    telos_semantic::DeclarationId::new(telos_semantic::ModuleId::universe_root(), "SyntheticTrait".into())
}

#[test]
fn trait_surface_reports_duplicate_selector_and_preserves_source_visibility() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Surface {
  private hidden() -> Int
  protected semi() -> Int
  internal hiddenInternal() -> Int
  run() -> Int
  run() -> String
}
"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Surface");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&declaration).expect("trait surface");

    assert_eq!(surface.members.len(), 4, "duplicate selectors are one contract conflict");
    assert_eq!(
        surface
            .get_by_selector(&Selector::method("hidden", []).unwrap(), DispatchSide::Instance)
            .expect("hidden member")
            .visibility,
        telos_semantic::MemberVisibility::Private
    );
    assert_eq!(
        surface
            .get_by_selector(&Selector::method("semi", []).unwrap(), DispatchSide::Instance)
            .expect("semi member")
            .visibility,
        telos_semantic::MemberVisibility::Protected
    );
    assert_eq!(
        surface
            .get_by_selector(&Selector::method("hiddenInternal", []).unwrap(), DispatchSide::Instance)
            .expect("internal member")
            .visibility,
        telos_semantic::MemberVisibility::Internal
    );
    assert!(
        surface
            .get_by_selector(&Selector::method("run", []).unwrap(), DispatchSide::Instance)
            .expect("run member")
            .source
            .range
            .start
            < surface
                .get_by_selector(&Selector::method("run", []).unwrap(), DispatchSide::Instance)
                .expect("run member")
                .source
                .range
                .end
    );
    assert_eq!(
        fixture
            .analysis
            .snapshot
            .all_diagnostics()
            .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::TraitMemberConflict)
            .count(),
        1
    );
}

#[test]
fn callable_body_accepts_explicit_trait_owner_generics_without_nominal_entry() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Mapper<T> {
  map<U>(_ owner_value: T, _ member_value: U) -> U {
    let owner_typed: T = owner_value
    let member_typed: U = member_value
    member_typed
  }
}
"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Mapper");
    let snapshot = &fixture.analysis.snapshot;
    let header = snapshot.trait_headers.get(&declaration).expect("trait header");
    let surface = snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    let callable = surface
        .get_by_selector(
            &Selector::method("map", [SelectorSlot::Positional, SelectorSlot::Positional]).unwrap(),
            DispatchSide::Instance,
        )
        .expect("map member");
    let unit = snapshot.sources.get(fixture.module("main")).expect("source unit");
    let (body, body_range) = match &unit.program.statements[0] {
        Statement::Trait(trait_def) => match &trait_def.members[0] {
            telos_ast::ast::TraitMember::Behavior(BehaviorMember::Method(method)) => (method.body.statements().expect("default method body"), method.range),
            member => panic!("expected trait method, got {member:?}"),
        },
        statement => panic!("expected trait declaration, got {statement:?}"),
    };
    let mut store = (*snapshot.store).clone();
    let resolver = SimpleTypeResolver::new();
    let cancel = CancellationToken::new();
    let declaration_contract = callable.signature.declaration_contract();
    let analysis = analyze_callable_body(
        BodyAnalysisContext {
            store: &mut store,
            hierarchy: snapshot.hierarchy.as_ref(),
            resolver: &resolver,
            declarations: snapshot.declarations.as_ref(),
            dispatch: snapshot.dispatch.as_ref(),
            trait_surface: None,
            conformance_semantics: None,
            observation_db: None,
            module: fixture.module("main").clone(),
            caller_package: None,
            access_topology: None,
            module_values: None,
            linked_module: None,
            semantic_linked_module: None,
        },
        CallableBodyRequest {
            callable: callable.callable.clone(),
            body,
            body_range,
            owner_generic_signature: header.generic_signature.as_ref(),
            receiver_value_override: None,
            instance_self_override: None,
            declared_contract: Some((&callable.callable, &declaration_contract)),
            budget: QueryBudget::default(),
            cancel: &cancel,
            field_signatures: None,
            field_lifecycle: None,
            constructor_initializations: None,
            callable_signatures: None,
            enum_semantics: None,
            data_semantics: None,
            associated_families: None,
            conformance_semantics: None,
        },
    );

    assert!(snapshot.declarations.get(&declaration).is_none(), "trait must remain outside nominal metadata");
    assert_eq!(analysis.status, CallableAnalysisStatus::Complete);
    assert!(analysis.diagnostics.is_empty(), "trait default body diagnostics: {:?}", analysis.diagnostics);
}

#[test]
fn trait_defaults_call_complete_abstract_surface_without_runtime_targets() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Display<T> {
  render(_ value: T) -> T
  later(_ value: T) -> T
  helper(_ value: T) -> T { value }
  render_default(_ value: T) -> T { self.render(value) }
  later_default(_ value: T) -> T { self.later(value) }
  helper_default(_ value: T) -> T { self.helper(value) }
}
"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Display");
    let snapshot = &fixture.analysis.snapshot;
    let surface = snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    let render = surface
        .get_by_selector(&Selector::method("render", [SelectorSlot::Positional]).unwrap(), DispatchSide::Instance)
        .expect("render requirement");
    let later = surface
        .get_by_selector(&Selector::method("later", [SelectorSlot::Positional]).unwrap(), DispatchSide::Instance)
        .expect("later requirement");
    let helper = surface
        .get_by_selector(&Selector::method("helper", [SelectorSlot::Positional]).unwrap(), DispatchSide::Instance)
        .expect("helper default");

    for (name, requirement) in [("render_default", render), ("later_default", later), ("helper_default", helper)] {
        let callable = surface
            .get_by_selector(&Selector::method(name, [SelectorSlot::Positional]).unwrap(), DispatchSide::Instance)
            .expect("default member");
        let analysis = snapshot.callable_analyses.get(&callable.callable).expect("default analysis");
        assert!(analysis.diagnostics.is_empty(), "{name} diagnostics: {:?}", analysis.diagnostics);
        assert!(analysis.dependencies.iter().any(|dependency| dependency == &requirement.callable));
        assert!(
            analysis
                .expressions
                .values()
                .any(|expression| expression.callable.as_ref() == Some(&requirement.callable))
        );
        assert!(snapshot.declarations.get(&declaration).is_none(), "trait must not gain nominal metadata");
    }
}

#[test]
fn trait_defaults_preserve_abstract_self_and_use_canonical_argument_checking() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Contracts {
  make() -> Self
  accepts(_ value: Int) -> Int
  generic<U>(_ value: U) -> U
  use_self(_ value: Self) -> Self { self.make() }
  use_generic() -> Int { self.generic(1) }
  bad_argument() -> Int { self.accepts("wrong") }
}

"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Contracts");
    let snapshot = &fixture.analysis.snapshot;
    let surface = snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    let make = surface
        .get_by_selector(&Selector::method("make", []).unwrap(), DispatchSide::Instance)
        .expect("make requirement");
    let self_type = make.signature.declared_return.canonical_type().expect("Self return");
    assert!(matches!(snapshot.store.get(self_type), telos_semantic::TypeData::SelfType(term) if term.owner == declaration));

    let use_self = surface
        .get_by_selector(&Selector::method("use_self", [SelectorSlot::Positional]).unwrap(), DispatchSide::Instance)
        .expect("use_self default");
    let use_self_analysis = snapshot.callable_analyses.get(&use_self.callable).expect("use_self analysis");
    assert!(
        use_self_analysis.diagnostics.is_empty(),
        "Self default diagnostics: {:?}",
        use_self_analysis.diagnostics
    );
    assert!(use_self_analysis.dependencies.iter().any(|dependency| dependency == &make.callable));
    assert!(
        use_self_analysis
            .semantic_dependencies
            .iter()
            .any(|dependency| dependency == &telos_semantic::checker::analysis::SemanticDependency::TraitSurface(declaration.clone()))
    );
    assert!(!use_self_analysis.semantic_dependencies.iter().any(|dependency| {
        matches!(dependency, telos_semantic::checker::analysis::SemanticDependency::CallableSignature(callable) if callable == &make.callable)
    }));

    let use_generic = surface
        .get_by_selector(&Selector::method("use_generic", []).unwrap(), DispatchSide::Instance)
        .expect("use_generic default");
    let use_generic_analysis = snapshot.callable_analyses.get(&use_generic.callable).expect("use_generic analysis");
    assert!(
        use_generic_analysis.diagnostics.is_empty(),
        "generic default diagnostics: {:?}",
        use_generic_analysis.diagnostics
    );

    let accepts = surface
        .get_by_selector(&Selector::method("accepts", [SelectorSlot::Positional]).unwrap(), DispatchSide::Instance)
        .expect("accepts requirement");
    let bad_argument = surface
        .get_by_selector(&Selector::method("bad_argument", []).unwrap(), DispatchSide::Instance)
        .expect("bad_argument default");
    let bad_analysis = snapshot.callable_analyses.get(&bad_argument.callable).expect("bad_argument analysis");
    assert!(bad_analysis.dependencies.iter().any(|dependency| dependency == &accepts.callable));
    assert!(
        bad_analysis
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::ArgumentMismatch),
        "argument mismatch must use the canonical call diagnostic: {:?}",
        bad_analysis.diagnostics
    );
}

#[test]
fn trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"trait Restricted {
  unknown() -> Int { self.missing() }
  field() -> Int { self.value }
  parent() -> Int { super.value() }
}
"#,
        )
        .analyze();
    let declaration = fixture.decl("main", "Restricted");
    let snapshot = &fixture.analysis.snapshot;
    let surface = snapshot.trait_surfaces.get(&declaration).expect("trait surface");
    for name in ["unknown", "field", "parent"] {
        let callable = surface
            .get_by_selector(&Selector::method(name, []).unwrap(), DispatchSide::Instance)
            .expect("restricted default");
        let analysis = snapshot.callable_analyses.get(&callable.callable).expect("restricted analysis");
        assert!(
            analysis.exits.normal_returns.iter().any(|exit| exit.knowledge.is_unknown()),
            "{name} must not prove a concrete result"
        );
        assert!(analysis.dependencies.is_empty(), "{name} must not resolve a concrete callable");
        assert_eq!(
            analysis.semantic_dependencies.as_ref(),
            &[telos_semantic::checker::analysis::SemanticDependency::TraitSurface(declaration.clone())],
            "{name} must depend only on its trait contract surface"
        );
    }
}

#[test]
fn trait_default_replays_external_nominal_callable_dependencies() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"class Api {
  Self.value() -> Int { 1 }
}

trait UsesApi {
  run() -> Int { Api.value() }
}
"#,
        )
        .analyze();
    let trait_declaration = fixture.decl("main", "UsesApi");
    let api_declaration = fixture.decl("main", "Api");
    let api_callable = telos_semantic::identity::CallableId::new(api_declaration.clone(), Selector::method("value", []).unwrap(), DispatchSide::Class);
    let run = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&trait_declaration)
        .expect("trait surface")
        .get_by_selector(&Selector::method("run", []).unwrap(), DispatchSide::Instance)
        .expect("run default");
    let analysis = fixture.analysis.snapshot.callable_analyses.get(&run.callable).expect("run analysis");
    assert!(analysis.diagnostics.is_empty(), "external call diagnostics: {:?}", analysis.diagnostics);
    assert!(
        analysis
            .semantic_dependencies
            .iter()
            .any(|dependency| { dependency == &telos_semantic::checker::analysis::SemanticDependency::DeclarationSurface(api_declaration.clone()) })
    );
    assert!(
        analysis
            .semantic_dependencies
            .iter()
            .any(|dependency| { dependency == &telos_semantic::checker::analysis::SemanticDependency::CallableSignature(api_callable.clone()) })
    );
    assert!(
        analysis
            .semantic_dependencies
            .iter()
            .any(|dependency| { dependency == &telos_semantic::checker::analysis::SemanticDependency::TraitSurface(trait_declaration.clone()) })
    );
    assert!(!analysis.semantic_dependencies.iter().any(|dependency| {
        matches!(
            dependency,
            telos_semantic::checker::analysis::SemanticDependency::DeclarationShell(declaration)
                if declaration.module.project == telos_modules::ProjectIdentity::Universe
        )
    }));
}

#[test]
fn trait_associated_type_declaration_publishes_explicit_static_domain() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
class ShapeInfo {}
trait TargetTrait {
    type Unannotated
    type WithDomain: ShapeInfo
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "unexpected errors: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let trait_declaration = fixture.decl("main", "TargetTrait");
    let surface = fixture.analysis.snapshot.trait_surfaces.get(&trait_declaration).expect("trait surface");
    let unannotated = surface.associated_type_by_name("Unannotated").expect("unannotated");
    assert!(matches!(unannotated.domain, telos_semantic::types::type_member::TypeMemberDomain::Kind(k) if k == telos_semantic::KindId::TYPE));

    let with_domain = surface.associated_type_by_name("WithDomain").expect("with domain");
    assert!(matches!(with_domain.domain, telos_semantic::types::type_member::TypeMemberDomain::ValueType(_)));
}

#[test]
fn trait_rest_methods_resolve_across_direct_generic_existential_and_default_routes() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Sink<T> {
  put(*items: T) -> Int
  tag(**kv: T) -> Int
  mix(_ head: Int, ***rest: T) -> Int
  defaultPut(_ first: T, *items: T) -> Int {
    self.put(first, first) + items.size
  }
}

class Box {}

impl Sink<Int> for Box {
  put(*items: Int) -> Int { items.size }
  tag(**kv: Int) -> Int { kv.size }
  mix(_ head: Int, ***rest: Int) -> Int { head + rest.size }
}

class Probe {
  Self.genericPut<T>(_ x: T) -> Int where T |= Sink<Int> {
    x.put() + x.put(1) + x.put(1, 2, 3) + x.tag(a: 1, b: 2) + x.mix(10, 1, k: 2) + x.defaultPut(4, 5)
  }

  Self.existentialPut(_ x: any Sink<Int>) -> Int {
    x.put() + x.put(1) + x.put(1, 2, 3) + x.tag(a: 1, b: 2) + x.mix(10, 1, k: 2) + x.defaultPut(4, 5)
  }

  Self.directOk(_ b: Box) -> Int {
    b.put() + b.put(1) + b.put(1, 2, 3) + b.tag() + b.tag(a: 1, b: 2) + b.mix(10, 1, k: 2) + b.defaultPut(4, 5)
  }
}
"#,
        )
        .analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "valid trait rest calls must pass checking without diagnostics: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
    let direct_ok = CallableId::new(
        telos_semantic::identity::CallableOwnerId::Declaration(fixture.decl("main", "Probe")),
        Selector::method("directOk", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let direct_analysis = fixture.analysis.snapshot.callable_analyses.get(&direct_ok).expect("directOk analysis");
    let evidenced_count = direct_analysis
        .expressions
        .values()
        .filter(|expr| matches!(expr.trait_dispatch, Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(_))))
        .count();
    assert_eq!(
        evidenced_count, 7,
        "directOk must publish Evidenced trait dispatches for all 7 rest calls: {:?}",
        direct_analysis.expressions.values().map(|e| (e.range, &e.knowledge, &e.trait_dispatch)).collect::<Vec<_>>()
    );

    let bad = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Sink<T> {
  put(*items: T) -> Int
  tag(**kv: T) -> Int
}

class Box {}

impl Sink<Int> for Box {
  put(*items: Int) -> Int { items.size }
  tag(**kv: Int) -> Int { kv.size }
}

class Probe {
  Self.badDirectType(_ b: Box) -> Int { b.put(1, "bad") }
  Self.badGenericType<T>(_ x: T) -> Int where T |= Sink<Int> { x.put(1, "bad") }
  Self.badExistentialType(_ x: any Sink<Int>) -> Int { x.put(1, "bad") }
  Self.badDirectShape(_ b: Box) -> Int { b.put(a: 1) }
  Self.badLabeledShape(_ b: Box) -> Int { b.tag(1) }
}
"#,
        )
        .analyze();
    let probe_decl = bad.decl("main", "Probe");
    let bad_direct = CallableId::new(
        telos_semantic::identity::CallableOwnerId::Declaration(probe_decl.clone()),
        Selector::method("badDirectType", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let bad_direct_analysis = bad.analysis.snapshot.callable_analyses.get(&bad_direct).expect("badDirectType analysis");
    let arg_mismatches = bad
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|d| d.code == telos_semantic::DiagnosticCode::ArgumentMismatch)
        .count();
    assert_eq!(
        arg_mismatches, 3,
        "ill-typed extras on direct/generic/existential trait rest calls must all be rejected; badDirectType exprs={:?}; diags={:?}",
        bad_direct_analysis.expressions.values().map(|e| (e.range, &e.knowledge, &e.trait_dispatch)).collect::<Vec<_>>(),
        bad.analysis.snapshot.diagnostics
    );
    let bad_direct_shape = CallableId::new(
        telos_semantic::identity::CallableOwnerId::Declaration(probe_decl.clone()),
        Selector::method("badDirectShape", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let bad_direct_shape_analysis = bad.analysis.snapshot.callable_analyses.get(&bad_direct_shape).expect("badDirectShape analysis");
    assert!(
        bad_direct_shape_analysis.expressions.values().all(|e| e.trait_dispatch.is_none()),
        "labeled extra on positional-only trait rest must not resolve via trait dispatch"
    );
    let bad_labeled_shape = CallableId::new(
        telos_semantic::identity::CallableOwnerId::Declaration(probe_decl),
        Selector::method("badLabeledShape", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let bad_labeled_shape_analysis = bad.analysis.snapshot.callable_analyses.get(&bad_labeled_shape).expect("badLabeledShape analysis");
    assert!(
        bad_labeled_shape_analysis.expressions.values().all(|e| e.trait_dispatch.is_none()),
        "positional extra on labeled-only trait rest must not resolve via trait dispatch"
    );
}
