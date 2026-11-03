use crate::semantic::support::{Fixture, WorkspaceFixture};
use telos_semantic::{
    db::{CancellationToken, QueryBudget},
    diagnostic::DiagnosticCode,
    identity::DispatchSide,
    static_eval::{StaticEvalOutcome, StaticEvaluator},
    static_value::{StaticValueData, StaticValueStore},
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
  throw Error.new("MissingKindLaw.product")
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
    let mut values = StaticValueStore::new();
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut types = std::sync::Arc::clone(&snapshot.store);
    let outcome = StaticEvaluator::new(checked, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(std::sync::Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref())
        .with_conformance(
            &snapshot.conformance_index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
        )
        .with_static_definitions(snapshot.static_definitions())
        .evaluate();
    match outcome {
        StaticEvalOutcome::Reduced(value) => match values.get(value) {
            Ok(StaticValueData::Type(ty)) => Ok(*ty),
            other => Err(format!("{name} reduced to a non-type value: {other:?}")),
        },
        StaticEvalOutcome::ReducedKinded(ty) => Ok(ty),
        other => Err(format!("{name} did not reduce: {other:?}")),
    }
}

#[test]
fn projection_in_proven_conformance_branch_checks_and_reduces() {
    let fixture = WorkspaceFixture::new().module("main", LAWS).analyze();
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().map(|d| format!("{:?}: {}", d.code, d.message)).collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:#?}");

    let expected = evaluate_type(&fixture, "Expected").expect("Bool type value");
    let product = evaluate_type(&fixture, "ConcreteProduct").expect("proven branch reduces to the law output");
    assert_eq!(product, expected, "Product<Int, String> must reduce to ProductLaw output Bool");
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
        fixture.analysis.snapshot.semantic_structure_shards.get(fixture.module("main"))
            .is_some_and(|shard| shard.alias_sources.contains_key(&fixture.decl("main", "Bare"))),
        bare.is_some(),
    );
    assert!(
        !diagnostics.is_empty() || reduced.is_err(),
        "a projection with no conformance evidence must be rejected or remain unreduced, got {reduced:?}"
    );
}


fn diagnostics(fixture: &crate::semantic::support::WorkspaceAnalysisFixture) -> Vec<String> {
    fixture.analysis.snapshot.all_diagnostics().map(|d| format!("{:?}: {}", d.code, d.message)).collect()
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
  throw Error.new("missing")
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
  throw Error.new("MissingKindLaw.product")
}

type KindQuotient<C: Type, D: Type>: Type {
  if Equivalent<C, Length> { if Equivalent<D, ElapsedTime> { return Velocity } }
  if Equivalent<C, Length> { if Equivalent<D, Velocity> { return ElapsedTime } }
  if Conforms<C, QuotientKind<D>> { return (<C as QuotientKind<D>>::Output) }
  throw Error.new("MissingKindLaw.quotient")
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
  @class canonical -> Self
}

trait ProductKind<Rhs> {
  type Output
}

data Length()
data Area()
data Volume()

impl QuantityKind for Length { @class canonical -> Length { Length() } }
impl QuantityKind for Area { @class canonical -> Area { Area() } }
impl QuantityKind for Volume { @class canonical -> Volume { Volume() } }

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
    let source = CANONICAL_KIND_MODEL.replace("  *<R>(_ other: Q<R>)", "  const *<R>(_ other: Q<R>)");
    let fixture = WorkspaceFixture::new().module("main", source.as_str()).analyze();
    assert!(
        diagnostics(&fixture).is_empty(),
        "a class-side send on an evidenced projection must resolve statically: {:#?}",
        diagnostics(&fixture)
    );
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
  throw Error.new("MissingKindLaw.product")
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
  throw Error.new("Missing")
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
    assert!(diagnostics(&fixture).is_empty(), "open projection inside Conforms branch must typecheck: {:#?}", diagnostics(&fixture));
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
        diags.iter().any(|d| d.contains("ProofRefinementEscape") || d.contains("escapes into joined context")),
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
    assert!(diagnostics(&baseline_fixture).is_empty(), "independent control case must be valid: {:#?}", diagnostics(&baseline_fixture));
    let fixture = WorkspaceFixture::new().module("main", source).analyze();
    assert!(diagnostics(&fixture).is_empty(), "an unused branch-local proof must not taint a later result: {:#?}", diagnostics(&fixture));
}

#[test]
fn open_runtime_proof_branch_does_not_publish_runtime_evidence() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
trait ProductLaw {}

class Probe {
  @class
  consume<T>(_ value: T) -> Unit where T |= ProductLaw {}

  @class
  run<T: Type>(_ value: T) -> Unit {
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
