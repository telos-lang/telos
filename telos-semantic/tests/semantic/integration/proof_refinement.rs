use crate::semantic::support::{Fixture, WorkspaceFixture};
use telos_semantic::{
    db::{CancellationToken, QueryBudget},
    diagnostic::DiagnosticCode,
    identity::DispatchSide,
    static_eval::{StaticArgument, StaticEvalError, StaticEvalOutcome, StaticEvaluator},
    static_value::StaticValueData,
    types::id::TypeId,
};

const LAWS: &str = r#"
trait ProductLaw<Rhs: Type> {
  type Output
}

impl ProductLaw<String> for Int {
  type Output = Bool
}

type KindProduct<A: Type, B: Type>: Type {
  if Conforms<A, ProductLaw<B>> {
    return (<A as ProductLaw<B>>::Output)
  }
  throw Error("MissingKindLaw.product")
}

type Expected: Type = Bool
type ConcreteProduct: Type = KindProduct<Int, String>
"#;

fn evaluate_type(fixture: &crate::semantic::support::WorkspaceAnalysisFixture, name: &str) -> Result<TypeId, String> {
    let snapshot = &fixture.analysis.snapshot;
    let Some(checked) = snapshot
        .static_definition(&fixture.decl("main", name))
        .and_then(|definition| definition.checked_body.as_ref())
    else {
        return Err(format!("missing checked static definition {name}"));
    };
    if !checked.diagnostics.is_empty() {
        return Err(format!("diagnostics in {name}: {:?}", checked.diagnostics));
    }
    let mut values = (**snapshot.static_values()).clone();
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut types = std::sync::Arc::clone(&snapshot.store);
    let mut evaluator = StaticEvaluator::new(checked, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref())
        .with_conformance(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
        )
        .with_derived_rules(&snapshot.derived_conformance_rules)
        .with_static_definitions(snapshot.static_definitions())
        .with_static_constants(snapshot.static_constants());
    let outcome = evaluator.evaluate();
    match outcome {
        StaticEvalOutcome::Reduced(value) => match values.get(value) {
            Ok(StaticValueData::Type(ty)) => Ok(*ty),
            other => Err(format!("{name} reduced to a non-type value: {other:?}")),
        },
        StaticEvalOutcome::ReducedKinded(ty) => Ok(ty),
        other => Err(format!("{name} did not reduce: {other:?}; trace: {:?}", evaluator.trace())),
    }
}

#[test]
fn projection_in_proven_conformance_branch_checks_and_reduces() {
    let fixture = WorkspaceFixture::new().module("main", LAWS).analyze();
    let diagnostics = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .map(|d| format!("{:?}: {}", d.code, d.message))
        .collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:#?}");

    let expected = evaluate_type(&fixture, "Expected").expect("Bool type value");
    let product = evaluate_type(&fixture, "ConcreteProduct").expect("proven branch reduces to the law output");
    assert_eq!(product, expected, "Product<Int, String> must reduce to ProductLaw output Bool");
}

#[test]
fn checked_and_canonical_static_resolver_agree_on_proof_branch_and_missing_law() {
    let source = r#"
data A()
data B()
data C()
data D()
data Output()

trait ProductLaw<Rhs: Type> {
  type Output
}

impl ProductLaw<B> for A {
  type Output = Output
}

type Resolve<X: Type, Y: Type>: Type {
  if Conforms<X, ProductLaw<Y>> {
    return (<X as ProductLaw<Y>>::Output)
  }
  throw Error("MissingProductLaw")
}

type Exact: Type = Resolve<A, B>
type Missing: Type = Resolve<C, D>
type Expected: Type = Output
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));

    let snapshot = &fixture.analysis.snapshot;
    let resolve = snapshot
        .static_definition(&fixture.decl("main", "Resolve"))
        .expect("checked Resolve definition");
    let body = resolve.checked_body.as_ref().expect("checked Resolve body");
    let resolve_id = fixture.decl("main", "Resolve");
    let arguments_for = |alias_name: &str| {
        let alias = snapshot
            .static_definition(&fixture.decl("main", alias_name))
            .and_then(|definition| definition.checked_body.as_ref())
            .unwrap_or_else(|| panic!("checked {alias_name} body"));
        let application = alias
            .static_applications
            .iter()
            .find(|application| application.target == resolve_id)
            .unwrap_or_else(|| panic!("checked Resolve application in {alias_name}"));
        application
            .arguments
            .iter()
            .map(|argument| match argument {
                telos_semantic::static_definition::CheckedStaticApplicationArgument::Kinded { term, .. } => StaticArgument::Kinded(*term),
                other => panic!("expected canonical kinded argument, got {other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let evaluate = |canonical: bool, arguments: &[StaticArgument]| {
        let mut values = (**snapshot.static_values()).clone();
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut types = std::sync::Arc::clone(&snapshot.store);
        if canonical {
            let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, snapshot.store())
                .expect("canonical Resolve program");
            let mut evaluator = StaticEvaluator::for_canonical_definition(&resolve.definition, &program, &mut values, &mut budget, &cancellation, arguments)
                .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
                .with_hierarchy(snapshot.hierarchy().as_ref())
                .with_conformance(
                    &snapshot.conformance_index,
                    &snapshot.conformance_witness_plans,
                    &snapshot.trait_surfaces,
                    &snapshot.declarations,
                )
                .with_derived_rules(&snapshot.derived_conformance_rules)
                .with_static_definitions(snapshot.static_definitions())
                .with_static_constants(snapshot.static_constants());
            evaluator.evaluate()
        } else {
            let mut evaluator = StaticEvaluator::new(body, &mut values, &mut budget, &cancellation, arguments)
                .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
                .with_hierarchy(snapshot.hierarchy().as_ref())
                .with_conformance(
                    &snapshot.conformance_index,
                    &snapshot.conformance_witness_plans,
                    &snapshot.trait_surfaces,
                    &snapshot.declarations,
                )
                .with_derived_rules(&snapshot.derived_conformance_rules)
                .with_static_definitions(snapshot.static_definitions())
                .with_static_constants(snapshot.static_constants());
            evaluator.evaluate()
        }
    };

    let expected = evaluate_type(&fixture, "Expected").expect("Output type");
    let exact_arguments = arguments_for("Exact");
    let checked_exact = evaluate(false, &exact_arguments);
    let canonical_exact = evaluate(true, &exact_arguments);
    let result_type = |outcome, mode| match outcome {
        StaticEvalOutcome::ReducedKinded(ty) => ty,
        other => panic!("{mode} resolver did not reduce to a kinded type: {other:?}"),
    };
    let checked_type = result_type(checked_exact, "checked-source");
    let canonical_type = result_type(canonical_exact, "canonical");
    assert_eq!(checked_type, expected, "checked source must select the proven associated Output");
    assert_eq!(canonical_type, checked_type, "canonical execution must match the checked-source result");

    let missing_arguments = arguments_for("Missing");
    let checked_missing = evaluate(false, &missing_arguments);
    let canonical_missing = evaluate(true, &missing_arguments);
    assert!(
        matches!(checked_missing, StaticEvalOutcome::Invalid(StaticEvalError::StaticRaise { .. })),
        "closed unsupported source application must retain its static-raise class: {checked_missing:?}"
    );
    assert!(
        matches!(canonical_missing, StaticEvalOutcome::Invalid(StaticEvalError::StaticRaise { .. })),
        "closed unsupported canonical application must retain its static-raise class: {canonical_missing:?}"
    );
}

#[test]
fn static_type_tuple_iteration_preserves_each_row_for_indexing_and_equivalence() {
    let source = r#"
data Length()
data Area()
data Volume()

type Laws = ((Length, Volume), (Volume, Area))

type Selected: Type {
  for law at i in Laws {
    if Equivalent<law[i], Area> {
      return law[i]
    }
  }
  throw Error("missing law")
}

type Expected: Type = Area
type Result: Type = Selected<>
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));

    let laws = fixture
        .analysis
        .snapshot
        .type_aliases
        .get(&fixture.decl("main", "Laws"))
        .expect("checked law tuple alias");
    let rows = match fixture.analysis.snapshot.store().get(laws.form) {
        telos_semantic::types::store::TypeData::Tuple(tuple) => tuple.elements.iter().map(|entry| entry.ty).collect::<Vec<_>>(),
        other => panic!("expected a tuple of law rows, got {other:?}"),
    };
    let selected = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "Selected"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked static law resolver");
    assert!(
        selected
            .static_iteration_lanes
            .values()
            .any(|lane| lane.item_type_forms.as_deref().is_some_and(|forms| forms == rows)),
        "the checked iteration lane must preserve the ordered canonical row forms: {:?}",
        selected.static_iteration_lanes
    );
    assert_ne!(rows[0], rows[1], "fixture rows must have distinct canonical identities");
    let scoped_results = selected
        .static_iteration_products
        .iter()
        .map(|(path, products)| {
            assert_eq!(path.len(), 1, "top-level rows have a one-step iteration path");
            let item_index = path[0].item_index;
            let proof = products.proof_predicates.values().next().expect("row-specific Equivalent goal");
            let (left, right) = match &proof.goal {
                telos_semantic::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => (*left, *right),
                other => panic!("expected Equivalent, got {other:?}"),
            };
            let indexed_form = products
                .expressions
                .values()
                .find(|analysis| source.get(analysis.range.start..analysis.range.end) == Some("law[i]"))
                .and_then(|analysis| analysis.denotation.as_ref())
                .and_then(|denotation| match denotation {
                    telos_semantic::types::denotation::SemanticDenotation::TypeForm(form)
                    | telos_semantic::types::denotation::SemanticDenotation::StaticTerm(form) => Some(*form),
                    _ => None,
                })
                .expect("row-specific tuple index result");
            assert_eq!(indexed_form, left, "the proof must consume this row's indexed type");
            (item_index, left, left == right)
        })
        .collect::<Vec<_>>();
    assert_eq!(scoped_results.len(), 2, "each exact row has its own checked products");
    assert_eq!(scoped_results[0].0, 0);
    assert_eq!(scoped_results[1].0, 1);
    assert_ne!(scoped_results[0].1, scoped_results[1].1, "tuple indexing selects distinct row elements");
    assert!(!scoped_results[0].2, "the first row does not prove the predicate");
    assert!(scoped_results[1].2, "the second row proves the predicate");
    assert_eq!(evaluate_type(&fixture, "Result"), evaluate_type(&fixture, "Expected"));
}

#[test]
fn static_type_tuple_iteration_rejects_out_of_range_index() {
    let source = r#"
data Length()
data Area()
type Rows = ((Length, Area), (Area, Length))

type InvalidIndex: Type {
  for law in Rows {
    return law[2]
  }
}
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    let errors = diagnostics(&fixture);
    assert!(
        errors.iter().any(|diagnostic| diagnostic.contains("AnnotationUnresolved")),
        "out-of-range type indexing must be diagnosed: {errors:#?}"
    );
}

#[test]
fn projection_without_evidence_does_not_normalize() {
    let source = r#"
trait ProductLaw<Rhs: Type> {
  type Output
}

class Left {}
class Right {}

type Bare: Type = <Left as ProductLaw<Right>>::Output
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    let reduced = evaluate_type(&fixture, "Bare");
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().map(|d| format!("{:?}", d.code)).collect::<Vec<_>>();
    eprintln!("no-evidence projection: reduced={reduced:?} diagnostics={diagnostics:?}");
    let bare = fixture.analysis.snapshot.static_definition(&fixture.decl("main", "Bare"));
    assert!(
        !diagnostics.is_empty() || bare.and_then(|definition| definition.checked_body.as_ref()).is_some(),
        "an unsupported projection must be rejected diagnostically or retain a checked static body; missing definitions are not evidence; source shard contains alias: {}; product exists: {}",
        fixture
            .analysis
            .snapshot
            .semantic_structure_shards
            .get(fixture.module("main"))
            .is_some_and(|shard| shard.alias_sources.contains_key(&fixture.decl("main", "Bare"))),
        bare.is_some(),
    );
    assert!(
        !diagnostics.is_empty() || reduced.is_err(),
        "a projection with no conformance evidence must be rejected or remain unreduced, got {reduced:?}"
    );
}

#[test]
fn closed_static_application_reports_the_resolvers_missing_law() {
    let source = r#"
trait ProductLaw<Rhs: Type> { type Output }

type Resolve<A: Type, B: Type>: Type {
  if Conforms<A, ProductLaw<B>> {
    return (<A as ProductLaw<B>>::Output)
  }
  throw Error("MissingProductLaw")
}

type MissingChoice<A: Type, B: Type>: Type {
  if Conforms<A, ProductLaw<B>> { return Bool }
  return String
}

data Left()
data Right()
type Missing: Type = Resolve<Left, Right>
type MissingChoiceResult: Type = MissingChoice<Left, Right>
type MissingChoiceExpected: Type = String
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(
        diagnostics(&fixture).is_empty(),
        "the resolver and closed application should remain checked: {:#?}",
        diagnostics(&fixture)
    );
    assert_eq!(
        evaluate_type(&fixture, "MissingChoiceResult"),
        evaluate_type(&fixture, "MissingChoiceExpected"),
        "a closed Conforms query without a law must select its false branch"
    );
    let outcome = evaluate_type(&fixture, "Missing");

    assert!(
        matches!(&outcome, Err(error) if error.contains("StaticRaise")),
        "a closed application without a law must take the resolver's static failure path: {outcome:#?}"
    );
}

fn diagnostics(fixture: &crate::semantic::support::WorkspaceAnalysisFixture) -> Vec<String> {
    fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .map(|d| format!("{:?}: {}", d.code, d.message))
        .collect()
}

#[test]
fn closed_false_equivalence_selects_the_next_branch() {
    let source = r#"
data Length()
data Area()
data Speed()

type Chain<A: Type>: Type {
  if Equivalent<A, Speed> { return Length }
  if Equivalent<A, Length> { return Area }
  throw Error("missing")
}
type WithElse<A: Type>: Type {
  if Equivalent<A, Speed> { return Length } else { return Area }
}
type Expected: Type = Area
type ChainResult: Type = Chain<Length>
type ElseResult: Type = WithElse<Length>
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "{:#?}", diagnostics(&fixture));
    let expected = evaluate_type(&fixture, "Expected").unwrap();
    assert_eq!(evaluate_type(&fixture, "ChainResult"), Ok(expected));
    assert_eq!(evaluate_type(&fixture, "ElseResult"), Ok(expected));
}

#[test]
fn law_table_resolver_covers_commuted_quotient_and_third_party_rows() {
    let source = r#"
trait ProductKind<Rhs> { type Output }
trait QuotientKind<Rhs> { type Output }
data Length()
data Area()
data ElapsedTime()
data Velocity()
data GridCell()
data GridArea()
impl ProductKind<GridCell> for GridCell { type Output = GridArea }

type KindProduct<A: Type, B: Type>: Type {
  if Equivalent<A, Length> { if Equivalent<B, Length> { return Area } }
  if Equivalent<A, Velocity> { if Equivalent<B, ElapsedTime> { return Length } }
  if Equivalent<A, ElapsedTime> { if Equivalent<B, Velocity> { return Length } }
  if Conforms<A, ProductKind<B>> { return (<A as ProductKind<B>>::Output) }
  if Conforms<B, ProductKind<A>> { return (<B as ProductKind<A>>::Output) }
  throw Error("MissingKindLaw.product")
}

type KindQuotient<C: Type, D: Type>: Type {
  if Equivalent<C, Length> { if Equivalent<D, ElapsedTime> { return Velocity } }
  if Equivalent<C, Length> { if Equivalent<D, Velocity> { return ElapsedTime } }
  if Conforms<C, QuotientKind<D>> { return (<C as QuotientKind<D>>::Output) }
  throw Error("MissingKindLaw.quotient")
}

type ExpectArea: Type = Area
type ExpectLength: Type = Length
type ExpectTime: Type = ElapsedTime
type ExpectGridArea: Type = GridArea
type Square: Type = KindProduct<Length, Length>
type Forward: Type = KindProduct<Velocity, ElapsedTime>
type Commuted: Type = KindProduct<ElapsedTime, Velocity>
type Inverse: Type = KindQuotient<Length, Velocity>
type ThirdParty: Type = KindProduct<GridCell, GridCell>
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "{:#?}", diagnostics(&fixture));
    let ty = |name| evaluate_type(&fixture, name).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(ty("Square"), ty("ExpectArea"));
    assert_eq!(ty("Forward"), ty("ExpectLength"));
    assert_eq!(ty("Commuted"), ty("ExpectLength"));
    assert_eq!(ty("Inverse"), ty("ExpectTime"));
    assert_eq!(ty("ThirdParty"), ty("ExpectGridArea"));
}

const CANONICAL_KIND_MODEL: &str = r#"
trait QuantityKind {
  Self.canonical -> Self
}

trait ProductKind<Rhs> {
  type Output
}

data Length()
data Area()
data Volume()

impl QuantityKind for Length { Self.canonical -> Length { Length() } }
impl QuantityKind for Area { Self.canonical -> Area { Area() } }
impl QuantityKind for Volume { Self.canonical -> Volume { Volume() } }

impl ProductKind<Length> for Length { type Output = Area }
impl ProductKind<Length> for Area { type Output = Volume }

data Q<K>(_ kind: K, _ magnitude: Int)
where K |= QuantityKind

impl<K> Q<K>
  where K |= QuantityKind
{
  *<R>(_ other: Q<R>) -> Q<<K as ProductKind<R>>::Output>
    where
      R |= QuantityKind,
      K |= ProductKind<R>,
      <K as ProductKind<R>>::Output |= QuantityKind
  {
    Q((<K as ProductKind<R>>::Output).canonical, self.magnitude * other.magnitude)
  }
}

let length = Q(Length(), 2)
let area: Q<Area> = length * length
let volume: Q<Volume> = area * length
"#;

#[test]
fn canonical_kind_laws_need_no_witness_method() {
    let fixture = WorkspaceFixture::new().module("main", CANONICAL_KIND_MODEL).analyze();
    assert!(diagnostics(&fixture).is_empty(), "{:#?}", diagnostics(&fixture));

    let wrong = format!("{CANONICAL_KIND_MODEL}\nlet wrong: Q<Volume> = length * length\n");
    let fixture = WorkspaceFixture::new().module("main", wrong).analyze();
    assert!(!diagnostics(&fixture).is_empty(), "a law output must not be assignable to another kind");

    let missing = format!("{CANONICAL_KIND_MODEL}\nlet missing = volume * volume\n");
    let fixture = WorkspaceFixture::new().module("main", missing).analyze();
    assert!(
        diagnostics(&fixture).iter().any(|d| d.contains("ProductKind")),
        "a product with no law must be rejected: {:#?}",
        diagnostics(&fixture)
    );
}

#[test]
fn const_product_reaches_projected_canonical_statically() {
    // The const operator constructs Q from its arguments. Its product must
    // have a static-eligible constructor as well.
    let source = CANONICAL_KIND_MODEL
        .replace("data Q<K>", "const data Q<K>")
        .replace("  *<R>(_ other: Q<R>)", "  const *<R>(_ other: Q<R>)");
    let fixture = WorkspaceFixture::new().module("main", source.as_str()).analyze();
    assert!(
        diagnostics(&fixture).is_empty(),
        "a class-side send on an evidenced projection must resolve statically: {:#?}",
        diagnostics(&fixture)
    );
}

#[test]
fn generic_static_type_application_preserves_signature_and_assumed_class_side_evidence() {
    let source = r#"
trait CanonicalKind {
  Self.canonical -> Self
}

data KindA()
data KindB()

impl CanonicalKind for KindA {
  Self.canonical -> KindA { KindA() }
}

type Product<A: Type, B: Type>: Type {
  if Equivalent<A, KindA> {
    if Equivalent<B, KindB> {
      return KindA
    }
  }
  throw Error("MissingKindLaw.product")
}

class Resolver {
  Self.resolve<A: Type, B: Type>() -> Product<A, B>
    where Product<A, B> |= CanonicalKind
  {
    Product<A, B>.canonical
  }
}

type ExactProduct: Type = Product<KindA, KindB>
type Expected: Type = KindA
let exact: Product<KindA, KindB> = KindA()
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
    let expected = evaluate_type(&fixture, "Expected").expect("expected kind must reduce");
    assert_eq!(evaluate_type(&fixture, "ExactProduct"), Ok(expected));

    let exact_body = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ExactProduct"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked concrete application body");
    let application = exact_body
        .static_applications
        .iter()
        .find(|application| application.target == fixture.decl("main", "Product"))
        .expect("the evaluator retains the checked Product application");
    let application_expression = exact_body.expressions.get(&application.expression).expect("application expression row");
    assert_eq!(
        source.get(application_expression.range.start..application_expression.range.end),
        Some("Product<KindA, KindB>")
    );

    let resolve_callable_id = fixture
        .analysis
        .snapshot
        .callable_analyses
        .keys()
        .find(|id| format!("{id:?}").contains("resolve"))
        .expect("resolve callable");
    let resolve = &fixture.analysis.snapshot.callable_analyses[resolve_callable_id];

    let receiver_expr = resolve
        .expressions
        .values()
        .find(|expr| source.get(expr.range.start..expr.range.end) == Some("Product<A, B>"))
        .expect("receiver expression Product<A, B>");
    let receiver_form = match &receiver_expr.denotation {
        Some(telos_semantic::types::denotation::SemanticDenotation::TypeForm(form)) => *form,
        other => panic!("expected TypeForm denotation for receiver, got {other:?}"),
    };
    match fixture.analysis.snapshot.store().get(receiver_form) {
        telos_semantic::types::store::TypeData::StaticApplication { definition, arguments, .. } => {
            assert_eq!(definition.name.as_ref(), "Product");
            assert_eq!(arguments.len(), 2);
        }
        other => panic!("expected TypeData::StaticApplication for receiver form, got {other:?}"),
    };

    let send_expr = resolve
        .expressions
        .values()
        .find(|expr| source.get(expr.range.start..expr.range.end) == Some("Product<A, B>.canonical"))
        .expect("send expression Product<A, B>.canonical");
    let callable = send_expr.callable.as_ref().expect("resolved callable for .canonical");
    assert_eq!(callable.owner.try_declaration().map(|d| d.name.as_ref()), Some("CanonicalKind"));
    assert_eq!(callable.side, DispatchSide::Class);

    let trait_dispatch = send_expr.trait_dispatch.as_ref().expect("assumed trait dispatch for .canonical");
    match trait_dispatch {
        telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(assumed) => {
            assert_eq!(assumed.conformance.subject, telos_semantic::types::TypeTerm::Canonical(receiver_form));
            assert_eq!(assumed.conformance.trait_ref.declaration.name.as_ref(), "CanonicalKind");
        }
        other => panic!("expected Assumed trait dispatch, got {other:?}"),
    }
}

#[test]
fn canonical_static_application_requires_imported_program_authority() {
    let source = r#"
type Inner<T: Type>: Type {
  return T
}
type Middle<T: Type>: Type {
  return Inner<T>
}
type Outer: Type {
  return Middle<Int>
}
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));

    let snapshot = &fixture.analysis.snapshot;
    let outer = snapshot
        .static_definition(&fixture.decl("main", "Outer"))
        .expect("checked Outer static definition");
    let body = outer.checked_body.as_ref().expect("checked Outer body");
    let inner_id = fixture.decl("main", "Inner");
    let middle_id = fixture.decl("main", "Middle");
    let source_inner_product = snapshot.static_definition(&inner_id).expect("source Inner definition");
    let source_middle_product = snapshot.static_definition(&middle_id).expect("source Middle definition");
    assert!(source_inner_product.checked_body.is_some(), "the fixture retains source authority for Inner");
    assert!(source_middle_product.checked_body.is_some(), "the fixture retains source authority for Middle");

    let mut program_values = (**snapshot.static_values()).clone();
    let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut program_values, snapshot.store())
        .expect("canonical Outer program");
    let inner_body = source_inner_product.checked_body.as_ref().expect("checked Inner body");
    let inner_program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(inner_body, &mut program_values, snapshot.store())
        .expect("canonical Inner program");
    let middle_body = source_middle_product.checked_body.as_ref().expect("checked Middle body");
    let middle_program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(middle_body, &mut program_values, snapshot.store())
        .expect("canonical Middle program");
    assert!(
        program.applications.iter().any(|application| application.target == middle_id),
        "Outer canonical program must retain its checked Middle application"
    );
    assert!(
        middle_program.applications.iter().any(|application| application.target == inner_id),
        "Middle canonical program must retain its checked Inner application"
    );
    let mut inner_with_program = (**source_inner_product).clone();
    inner_with_program.canonical_program = Some(std::sync::Arc::new(inner_program));
    let source_inner = std::sync::Arc::new(inner_with_program);
    let mut middle_with_program = (**source_middle_product).clone();
    middle_with_program.canonical_program = Some(std::sync::Arc::new(middle_program));
    let source_middle = std::sync::Arc::new(middle_with_program);
    let mut outer_with_program = (**outer).clone();
    outer_with_program.canonical_program = Some(std::sync::Arc::new(program.clone()));
    let source_outer = std::sync::Arc::new(outer_with_program);

    let evaluate_with = |definitions: &telos_semantic::static_definition::StaticDefinitionTable| {
        let mut values = (**snapshot.static_values()).clone();
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut types = std::sync::Arc::clone(&snapshot.store);
        let mut evaluator = StaticEvaluator::for_canonical_definition(&outer.definition, &program, &mut values, &mut budget, &cancellation, &[])
            .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
            .with_hierarchy(snapshot.hierarchy().as_ref())
            .with_conformance(
                &snapshot.conformance_index,
                &snapshot.conformance_witness_plans,
                &snapshot.trait_surfaces,
                &snapshot.declarations,
            )
            .with_derived_rules(&snapshot.derived_conformance_rules)
            .with_static_definitions(definitions)
            .with_static_constants(snapshot.static_constants());
        evaluator.evaluate()
    };

    let missing_definition = evaluate_with(&telos_semantic::static_definition::StaticDefinitionTable::new());
    assert!(
        matches!(&missing_definition, StaticEvalOutcome::Invalid(StaticEvalError::MissingStaticDefinition(id)) if id == &middle_id),
        "missing canonical target must name its authority failure, got {missing_definition:?}"
    );

    let mut definitions = telos_semantic::static_definition::StaticDefinitionTable::new();
    definitions.insert(std::sync::Arc::clone(&source_middle));
    let missing_nested_definition = evaluate_with(&definitions);
    assert!(
        matches!(&missing_nested_definition, StaticEvalOutcome::Invalid(StaticEvalError::MissingStaticDefinition(id)) if id == &inner_id),
        "transitive canonical evaluation must name a missing nested target, got {missing_nested_definition:?}"
    );

    let mut source_product_without_program = (*source_inner).clone();
    source_product_without_program.canonical_program = None;
    let mut definitions = telos_semantic::static_definition::StaticDefinitionTable::new();
    definitions.insert(std::sync::Arc::clone(&source_middle));
    definitions.insert(std::sync::Arc::new(source_product_without_program));
    let missing_program = evaluate_with(&definitions);
    assert!(
        matches!(&missing_program, StaticEvalOutcome::Invalid(StaticEvalError::MissingCanonicalStaticProgram(id)) if id == &inner_id),
        "canonical evaluation must not fall back to the still-present source body, got {missing_program:?}"
    );

    let mut source_middle_without_program = (*source_middle).clone();
    source_middle_without_program.canonical_program = None;
    let mut source_definitions = telos_semantic::static_definition::StaticDefinitionTable::new();
    source_definitions.insert(std::sync::Arc::clone(&source_outer));
    source_definitions.insert(std::sync::Arc::new(source_middle_without_program));
    let mut source_inner_without_program = (*source_inner).clone();
    source_inner_without_program.canonical_program = None;
    source_definitions.insert(std::sync::Arc::new(source_inner_without_program));
    let mut values = (**snapshot.static_values()).clone();
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut types = std::sync::Arc::clone(&snapshot.store);
    let mut source_evaluator = StaticEvaluator::new(body, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref())
        .with_conformance(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
        )
        .with_derived_rules(&snapshot.derived_conformance_rules)
        .with_static_definitions(&source_definitions)
        .with_static_constants(snapshot.static_constants());
    let source_result = source_evaluator.evaluate();
    assert!(
        matches!(&source_result, StaticEvalOutcome::ReducedKinded(_)),
        "source-backed nested evaluation should retain checked-body fallback, got {source_result:?}"
    );

    let mut imported_middle = (*source_middle).clone();
    imported_middle.checked_body = None;
    let mut imported_definitions = telos_semantic::static_definition::StaticDefinitionTable::new();
    imported_definitions.insert(std::sync::Arc::clone(&source_outer));
    imported_definitions.insert(std::sync::Arc::new(imported_middle));
    imported_definitions.insert(std::sync::Arc::clone(&source_inner));
    let mut values = (**snapshot.static_values()).clone();
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut types = std::sync::Arc::clone(&snapshot.store);
    let mut imported_evaluator = StaticEvaluator::new(body, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref())
        .with_conformance(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
        )
        .with_derived_rules(&snapshot.derived_conformance_rules)
        .with_static_definitions(&imported_definitions)
        .with_static_constants(snapshot.static_constants());
    let imported_result = imported_evaluator.evaluate();
    assert!(
        matches!(&imported_result, StaticEvalOutcome::ReducedKinded(_)),
        "source-backed evaluation should still call a canonical-only imported definition, got {imported_result:?}"
    );

    let mut residuals = telos_semantic::static_eval::residual::StaticResidualStore::new();
    let int_type = snapshot
        .declarations
        .form(&telos_semantic::core_surface::identity::CoreDeclarationIds::default().int)
        .expect("canonical Int type");
    let mut residual_budget = QueryBudget::default();
    let apply_residual = residuals
        .apply(
            telos_semantic::static_eval::residual::StaticResidualApplication {
                definition: middle_id.clone(),
                arguments: vec![telos_semantic::static_eval::residual::StaticEvalTerm::Kinded(int_type)].into_boxed_slice(),
                environment: telos_semantic::static_eval::application::StaticSpecializationEnvironmentKey::default(),
            },
            source_middle.definition.signature.result_domain,
            &mut residual_budget,
        )
        .expect("intern closed static-definition Apply residual");
    assert!(
        matches!(
            residuals.get(apply_residual),
            Ok(telos_semantic::static_eval::residual::StaticResidualData::Apply { application, .. })
                if application.definition == middle_id && application.arguments.as_ref()
                    == [telos_semantic::static_eval::residual::StaticEvalTerm::Kinded(int_type)]
        ),
        "the specialization discriminator must be an Apply residual for Middle<Int>"
    );
    let empty_environment = telos_semantic::static_eval::application::StaticSpecializationEnvironmentKey::default();
    let specialize_with = |definitions: &telos_semantic::static_definition::StaticDefinitionTable,
                           residuals: &mut telos_semantic::static_eval::residual::StaticResidualStore| {
        let mut values = (**snapshot.static_values()).clone();
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut types = std::sync::Arc::clone(&snapshot.store);
        let mut evaluator = StaticEvaluator::for_canonical_definition(&outer.definition, &program, &mut values, &mut budget, &cancellation, &[])
            .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
            .with_hierarchy(snapshot.hierarchy().as_ref())
            .with_conformance(
                &snapshot.conformance_index,
                &snapshot.conformance_witness_plans,
                &snapshot.trait_surfaces,
                &snapshot.declarations,
            )
            .with_derived_rules(&snapshot.derived_conformance_rules)
            .with_static_definitions(definitions)
            .with_static_constants(snapshot.static_constants())
            .with_residuals(residuals);
        evaluator.specialize_residual(apply_residual, &empty_environment)
    };
    let missing_definition = specialize_with(&telos_semantic::static_definition::StaticDefinitionTable::new(), &mut residuals);
    assert!(
        matches!(&missing_definition, StaticEvalOutcome::Invalid(StaticEvalError::MissingStaticDefinition(id)) if id == &middle_id),
        "canonical Apply specialization must preserve a missing-target error, got {missing_definition:?}"
    );

    let mut middle_without_program = (*source_middle).clone();
    middle_without_program.canonical_program = None;
    let mut specialization_definitions = telos_semantic::static_definition::StaticDefinitionTable::new();
    specialization_definitions.insert(std::sync::Arc::new(middle_without_program));
    let missing_program = specialize_with(&specialization_definitions, &mut residuals);
    assert!(
        matches!(
            &missing_program,
            StaticEvalOutcome::Invalid(StaticEvalError::MissingCanonicalStaticProgram(id)) if id == &middle_id
        ),
        "canonical Apply specialization must preserve a missing-program error despite the source body, got {missing_program:?}"
    );
}

#[test]
fn checked_application_memo_does_not_satisfy_canonical_descendant() {
    let source = r#"
type Target<N: Int>: Int {
  return N
}
type Bridge<N: Int>: Int {
  return Target<N>
}
type First: Int {
  return Target<42>
}
type Second: Int {
  return Bridge<42>
}
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));

    let snapshot = &fixture.analysis.snapshot;
    let first_id = fixture.decl("main", "First");
    let second_id = fixture.decl("main", "Second");
    let bridge_id = fixture.decl("main", "Bridge");
    let target_id = fixture.decl("main", "Target");

    let source_first = snapshot.static_definition(&first_id).expect("First static definition");
    let source_second = snapshot.static_definition(&second_id).expect("Second static definition");
    let source_bridge = snapshot.static_definition(&bridge_id).expect("Bridge static definition");
    let source_target = snapshot.static_definition(&target_id).expect("Target static definition");

    let first_body = source_first.checked_body.as_ref().expect("checked First body");
    let second_body = source_second.checked_body.as_ref().expect("checked Second body");
    let bridge_body = source_bridge.checked_body.as_ref().expect("checked Bridge body");
    let target_body = source_target.checked_body.as_ref().expect("checked Target body");

    let mut program_values = (**snapshot.static_values()).clone();
    let bridge_program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(bridge_body, &mut program_values, snapshot.store())
        .expect("canonical Bridge program");
    let target_program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(target_body, &mut program_values, snapshot.store())
        .expect("canonical Target program");

    // Bridge is canonical-only to force the descendant call through canonical authority.
    let mut bridge_with_program = (**source_bridge).clone();
    bridge_with_program.canonical_program = Some(std::sync::Arc::new(bridge_program));
    bridge_with_program.checked_body = None;
    let bridge_product = std::sync::Arc::new(bridge_with_program);

    // Target keeps both forms. Its source and canonical bodies are semantically equivalent,
    // so the public memo-hit metric below is the discriminator for accidental cross-authority reuse.
    let mut target_with_program = (**source_target).clone();
    target_with_program.canonical_program = Some(std::sync::Arc::new(target_program));
    let target_product = std::sync::Arc::new(target_with_program);

    let mut definitions = telos_semantic::static_definition::StaticDefinitionTable::new();
    definitions.insert(std::sync::Arc::clone(source_first));
    definitions.insert(std::sync::Arc::clone(source_second));
    definitions.insert(std::sync::Arc::clone(&bridge_product));
    definitions.insert(std::sync::Arc::clone(&target_product));

    let mut values = (**snapshot.static_values()).clone();
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut types = std::sync::Arc::clone(&snapshot.store);

    let mut evaluator = StaticEvaluator::new(first_body, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref())
        .with_conformance(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
        )
        .with_derived_rules(&snapshot.derived_conformance_rules)
        .with_static_definitions(&definitions)
        .with_static_constants(snapshot.static_constants());

    // 1. Evaluate First under checked-source authority: evaluates Target<42> using checked_body.
    let first_outcome = evaluator.evaluate();
    assert!(
        matches!(first_outcome, StaticEvalOutcome::Reduced(_)),
        "checked-source evaluation of First must succeed, got {first_outcome:?}"
    );

    // Verify that Target<42> was memoized under CheckedSource authority.
    let memo = evaluator.take_application_memo();
    let checked_target_application = memo
        .keys()
        .find(|key| key.application.definition == target_id && key.authority == telos_semantic::static_eval::StaticApplicationMemoAuthority::CheckedSource)
        .map(|key| key.application.clone())
        .expect("First evaluation must memoize Target under CheckedSource authority");

    // 2. Evaluate Second in an evaluator that inherits the memo table from step 1.
    // Second calls Bridge<42>. Bridge has a canonical program, so execution enters
    // Bridge under canonical authority. Inside Bridge, Target<N> is called.
    // Target also has a canonical program, so this reaches the memo lookup with the same application
    // identity under Canonical authority. Reusing the CheckedSource entry would increment memo_hits.
    let mut second_evaluator = StaticEvaluator::new(second_body, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref())
        .with_conformance(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
        )
        .with_derived_rules(&snapshot.derived_conformance_rules)
        .with_static_definitions(&definitions)
        .with_static_constants(snapshot.static_constants())
        .with_application_memo(memo);

    let second_outcome = second_evaluator.evaluate();
    assert!(
        matches!(&second_outcome, StaticEvalOutcome::Reduced(_)),
        "canonical descendant evaluation must succeed with Target's canonical program, got: {second_outcome:?}"
    );
    assert_eq!(
        second_evaluator.static_metrics().memo_hits,
        0,
        "canonical Target evaluation must not hit the inherited CheckedSource memo entry"
    );

    let second_memo = second_evaluator.take_application_memo();
    assert!(
        second_memo.keys().any(|key| {
            key.application == checked_target_application && key.authority == telos_semantic::static_eval::StaticApplicationMemoAuthority::Canonical
        }),
        "canonical Target evaluation must create a Canonical memo entry for the same application"
    );
}

#[test]
fn concrete_static_type_application_reads_checked_constant_in_binding_annotation() {
    let source = r#"
data Input()
data Output()
type Validation: Bool = true
const valid: Bool = Validation<>
type Select<T: Type>: Type {
  if not valid { throw Error("invalid") }
  if Equivalent<T, Input> { return Output }
  throw Error("missing")
}
type Exact: Type = Select<Input>
type Expected: Type = Output
let selected: Select<Input> = Output()
"#;
    let positive_guard = source.replace(
        "if not valid { throw Error(\"invalid\") }\n  if Equivalent<T, Input> { return Output }",
        "if valid { if Equivalent<T, Input> { return Output } }",
    );
    let positive_fixture = WorkspaceFixture::new().module("main", positive_guard.as_str()).analyze();
    assert!(
        diagnostics(&positive_fixture).is_empty(),
        "a positive constant guard must reduce: {:#?}",
        diagnostics(&positive_fixture)
    );
    let literal_guard = source.replace("const valid: Bool = Validation<>", "const valid: Bool = true");
    let literal_fixture = WorkspaceFixture::new().module("main", literal_guard.as_str()).analyze();
    assert!(
        diagnostics(&literal_fixture).is_empty(),
        "a literal constant guard must reduce: {:#?}",
        diagnostics(&literal_fixture)
    );
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    let constant_id = telos_semantic::static_constant::StaticConstantId::new(fixture.module("main").clone(), "valid");
    let constant = fixture.analysis.snapshot.static_constant(&constant_id).expect("checked validation constant");
    assert!(constant.value.is_some(), "validation constant must reduce: {:?}", constant.outcome);
    let select = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "Select"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked Select body");
    assert!(
        select.static_constant_bindings.values().any(|symbol| symbol == &constant_id.0),
        "the checked body must retain the constant binding: {:?}",
        select.static_constant_bindings
    );
    let guard = select
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("not valid"))
        .expect("checked guard expression");
    let operand = select
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("valid"))
        .expect("checked guard operand");
    assert!(
        guard.callable.is_some(),
        "the checked guard needs callable authority: {guard:?}; operand: {operand:?}"
    );
    let expected = evaluate_type(&fixture, "Expected").expect("expected type must reduce");
    assert_eq!(evaluate_type(&fixture, "Exact"), Ok(expected));
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
}

#[test]
fn concrete_static_type_application_reads_imported_constant() {
    let fixture = WorkspaceFixture::new()
        .module("validation", "type Validation: Bool = true\nconst valid: Bool = Validation<>\nexport valid\n")
        .module(
            "resolver",
            r#"
from validation import valid
data Input()
data Output()
type Select<T: Type>: Type {
  if not valid { throw Error("invalid") }
  if Equivalent<T, Input> { return Output }
  throw Error("missing")
}
export Input, Output, Select
"#,
        )
        .module(
            "main",
            r#"
from resolver import Input, Output, Select
let selected: Select<Input> = Output()
"#,
        )
        .analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
}

#[test]
fn concrete_static_type_application_specializes_tuple_iteration() {
    let source = r#"
data Input()
data Output()
data Other()
type Rows = ((Other, Input), (Input, Output))
type Lookup<T: Type>: Type {
  for row in Rows {
    if Equivalent<row[0], T> { return row[1] }
  }
  throw Error("missing")
}
type Exact: Type = Lookup<Input>
type Expected: Type = Output
let selected: Lookup<Input> = Output()
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
    let expected = evaluate_type(&fixture, "Expected").expect("expected type must reduce");
    assert_eq!(evaluate_type(&fixture, "Exact"), Ok(expected));
}

#[test]
fn nested_static_tuple_iteration_rejects_unapproved_comparison_in_canonical_lowering() {
    let source = r#"
data A()
data B()
data C()
type Rows = ((A, B), (A, C))
type Validate: Bool {
  for left at i in Rows {
    for right at j in Rows {
      if i < j {
        if Equivalent<left[0], right[0]> and Equivalent<left[1], right[1]> { return false }
        if Equivalent<left[0], right[1]> and Equivalent<left[1], right[0]> { return false }
        if Equivalent<left[0], right[0]> {
          if Equivalent<left[1], right[1]> or Equivalent<left[1], right[0]> { return false }
        }
      }
    }
  }
  true
}
const valid: Bool = Validate<>
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    let id = telos_semantic::static_constant::StaticConstantId::new(fixture.module("main").clone(), "valid");
    let constant = fixture.analysis.snapshot.static_constant(&id).expect("validation constant");
    let value = constant.value.unwrap_or_else(|| panic!("validation must reduce: {:?}", constant.outcome));
    assert_eq!(fixture.analysis.snapshot.static_values().get(value), Ok(&StaticValueData::Bool(true)));
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
    let snapshot = &fixture.analysis.snapshot;
    let definition = snapshot.static_definition(&fixture.decl("main", "Validate")).expect("validation definition");
    let body = definition.checked_body.as_ref().expect("checked validation body");
    let comparison = body
        .expressions
        .values()
        .find(|analysis| source.get(analysis.range.start..analysis.range.end) == Some("i < j"))
        .expect("checked i < j expression");
    assert!(matches!(comparison.status, telos_semantic::checker::analysis::AnalysisStatus::Ready));
    assert!(comparison.callable.is_some(), "formal checking selects the comparison callable");
    assert!(!body.static_operations.contains_key(&comparison.id));
    let mut values = (**snapshot.static_values()).clone();
    let lowering_error = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, snapshot.store())
        .expect_err("canonical lowering must reject a comparison without a checked static intrinsic");
    assert!(
        lowering_error.to_string().contains("checked static intrinsic authorization"),
        "unexpected canonical lowering failure: {lowering_error}"
    );
}

#[test]
fn nested_static_tuple_iteration_budgets_scale_with_the_unrolled_extent() {
    // 27 rows unroll 729 `i < j` comparisons. Relation pairs bound one query
    // and unrolling grants steps per row, so the table must not starve its own
    // comparisons of the shared budgets and degrade them to dynamic.
    let mut source = String::new();
    for i in 0..27 {
        source.push_str(&format!("data K{i}()\n"));
    }
    source.push_str("type Rows = (\n");
    for i in 0..27 {
        source.push_str(&format!("  (K{i}, K{i}),\n"));
    }
    source.push_str(
        ")\n\
type Validate: Bool {\n\
  for left at i in Rows {\n\
    for right at j in Rows {\n\
      if i < j { if Equivalent<left[0], right[0]> { return false } }\n\
    }\n\
  }\n\
  true\n\
}\n\
const valid: Bool = Validate<>\n",
    );
    let fixture = WorkspaceFixture::new().module("main", source.as_str()).analyze();
    let snapshot = &fixture.analysis.snapshot;
    let definition = snapshot.static_definition(&fixture.decl("main", "Validate")).expect("validation definition");
    let body = definition.checked_body.as_ref().expect("validation checked body");
    let comparison = body
        .expressions
        .values()
        .find(|analysis| source.get(analysis.range.start..analysis.range.end) == Some("i < j"))
        .expect("checked i < j expression");
    assert!(
        matches!(comparison.status, telos_semantic::checker::analysis::AnalysisStatus::Ready),
        "comparison must stay ready, got {:?}",
        comparison.status
    );
    assert!(comparison.callable.is_some(), "formal checking selects the comparison callable");
    assert!(!body.static_operations.contains_key(&comparison.id));
    let mut canonical_values = (**snapshot.static_values()).clone();
    let lowering_error = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut canonical_values, snapshot.store())
        .expect_err("canonical lowering must still reject a comparison without a checked static intrinsic");
    assert!(
        lowering_error.to_string().contains("checked static intrinsic authorization"),
        "unexpected canonical lowering failure: {lowering_error}"
    );

    let id = telos_semantic::static_constant::StaticConstantId::new(fixture.module("main").clone(), "valid");
    let constant = snapshot.static_constant(&id).expect("validation constant");
    let value = constant.value.unwrap_or_else(|| panic!("validation must reduce: {:?}", constant.outcome));
    assert_eq!(snapshot.static_values().get(value), Ok(&StaticValueData::Bool(true)));
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
}

#[test]
fn static_while_loop_proof_condition_scope() {
    let source = r#"
trait ProductLaw<Rhs: Type> {
  type Output
}

impl ProductLaw<String> for Int {
  type Output = Bool
}

type WhileProduct<A: Type, B: Type>: Type {
  while Conforms<A, ProductLaw<B>> {
    return (<A as ProductLaw<B>>::Output)
  }
  throw Error("MissingKindLaw.product")
}

type WhileFalse<A: Type, B: Type>: Type {
  while Conforms<A, ProductLaw<B>> {
    return (<A as ProductLaw<B>>::Output)
  }
  return String
}

type WhileContinue<A: Type, B: Type>: Type {
  let mut x = 0
  while Conforms<A, ProductLaw<B>> {
    if x == 0 {
      x = 1
      continue
    }
    return (<A as ProductLaw<B>>::Output)
  }
  throw Error("Missing")
}

type WhileBreak<A: Type, B: Type>: Type {
  while Conforms<A, ProductLaw<B>> {
    break
  }
  return String
}

type ExpectedBool: Type = Bool
type ExpectedString: Type = String
type ReducedProduct: Type = WhileProduct<Int, String>
type ReducedFalse: Type = WhileFalse<String, Int>
type ReducedContinue: Type = WhileContinue<Int, String>
type ReducedBreak: Type = WhileBreak<Int, String>
"#;

    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "{:#?}", diagnostics(&fixture));

    let expected_bool = evaluate_type(&fixture, "ExpectedBool").expect("Bool");
    let expected_string = evaluate_type(&fixture, "ExpectedString").expect("String");

    let product = evaluate_type(&fixture, "ReducedProduct").expect("WhileProduct reduces to Bool");
    assert_eq!(product, expected_bool);

    let false_path = evaluate_type(&fixture, "ReducedFalse").expect("WhileFalse body skipped, returns String");
    assert_eq!(false_path, expected_string);

    let continue_path = evaluate_type(&fixture, "ReducedContinue").expect("WhileContinue reaches second iteration and returns Bool");
    assert_eq!(continue_path, expected_bool);

    let break_path = evaluate_type(&fixture, "ReducedBreak").expect("WhileBreak exits loop and returns String");
    assert_eq!(break_path, expected_string);
}

#[test]
fn open_branch_proof_refinement_typechecks_without_closed_specialization() {
    let source = r#"
trait ProductKind<Rhs: Type> {
  type Output
}

type Resolve<A: Type, B: Type>: Type {
  if Conforms<A, ProductKind<B>> {
    return (<A as ProductKind<B>>::Output)
  }
  return Int
}
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(
        diagnostics(&fixture).is_empty(),
        "open projection inside Conforms branch must typecheck: {:#?}",
        diagnostics(&fixture)
    );
}

#[test]
fn branch_local_proof_refinement_escape_is_rejected_at_join() {
    let source = r#"
trait ProductKind<Rhs: Type> {
  type Output
}

type Escaping<A: Type, B: Type>: Type {
  if Conforms<A, ProductKind<B>> {
    (<A as ProductKind<B>>::Output)
  } else {
    Int
  }
}
"#;
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    let diags = diagnostics(&fixture);
    assert!(
        diags
            .iter()
            .any(|d| d.contains("ProofRefinementEscape") || d.contains("escapes into joined context")),
        "escaping branch proof must be rejected with proof.refinement.escape, got: {diags:#?}"
    );
}

#[test]
fn consumed_branch_proof_does_not_taint_a_later_independent_result() {
    let source = r#"
trait ProductKind<Rhs: Type> {
  type Output
}

type Independent<A: Type, B: Type>: Type {
  if Conforms<A, ProductKind<B>> {
    let projected = (<A as ProductKind<B>>::Output)
  }
  let independent = if true { 1 } else { 2 }
  return Int
}
"#;
    let baseline = source.replace("(<A as ProductKind<B>>::Output)", "Int");
    let baseline_fixture = WorkspaceFixture::new().module("main", baseline.as_str()).analyze();
    assert!(
        diagnostics(&baseline_fixture).is_empty(),
        "independent control case must be valid: {:#?}",
        diagnostics(&baseline_fixture)
    );
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(
        diagnostics(&fixture).is_empty(),
        "an unused branch-local proof must not taint a later result: {:#?}",
        diagnostics(&fixture)
    );
}

#[test]
fn open_runtime_proof_branch_does_not_publish_runtime_evidence() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
trait ProductLaw {}

class Probe {
  Self.consume<T>(_ value: T) -> Unit where T |= ProductLaw {}

  Self.run<T: Type>(_ value: T) -> Unit {
    if Conforms<T, ProductLaw> {
      Probe.consume(value)
    }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let call = fixture.expression(run, "Probe.consume(value)");

    assert!(
        call.call_specialization.is_none(),
        "an open runtime proof condition must not invent a conformance witness or call specialization: {call:#?}"
    );
    fixture.assert_diagnostic(DiagnosticCode::ProofRefinementOpenRuntimeCondition, 1);
    fixture.assert_diagnostic(DiagnosticCode::GenericConstraintUnsatisfied, 1);
    fixture.assert_no_internal_incidents();
}

#[test]
fn tuple_static_application_normalizes_fixed_and_both_tail_payloads() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
type Identity<T: Type>: Type = T
type Bottom<T: Type>: Type = Never
type Shape<T: Type> = (Identity<T>, *: Bottom<T>, name: Identity<T>, **: Bottom<T>)
fn collapse<T>(_ value: Shape<T>) -> (T, name: T) = value
let result: (Int, name: Int) = collapse((1, name: 2))
let empty: (*: Bottom<Int>, **: Bottom<Int>) = ()
"#,
        )
        .analyze();
    assert!(diagnostics(&fixture).is_empty(), "unexpected diagnostics: {:#?}", diagnostics(&fixture));
}
