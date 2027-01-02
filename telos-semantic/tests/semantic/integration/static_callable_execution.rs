//! Static execution of checked Telos-bodied callables from `const` initializers
//! (Static Evaluation §15–§18).
//!
//! Every assertion reads the compiler's published constant product: its
//! outcome, its exact static value, and its diagnostics.

use crate::semantic::support::{Fixture, WorkspaceFixture};
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath};
use telos_modules::interface::InterfaceBuilder;
use telos_modules::linker::ModuleLinker;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::{ModuleKind, ParsedModuleUnit};
use telos_semantic::db::{CancellationToken, QueryBudget};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::static_constant::StaticConstantId;
use telos_semantic::static_eval::budget::StaticEvalLimits;
use telos_semantic::static_eval::{StaticEvalOutcome, StaticEvaluator};
use telos_semantic::static_value::{StaticValueData, StaticValueRef, StaticValueStore};
use telos_semantic::{SemanticWorkspaceInput, analyze_workspace};

/// Renders a static value structurally: `Owner(components…)` for data,
/// `Selector(fields…)` for variants, quoted strings, and plain scalars.
fn render(values: &StaticValueStore, value: StaticValueRef) -> String {
    match values.get(value).expect("published static value") {
        StaticValueData::Unit => "()".into(),
        StaticValueData::Bool(value) => value.to_string(),
        StaticValueData::Symbol(id) => format!("#{}", values.get_symbol(*id).expect("symbol")),
        StaticValueData::Int(value) => value.to_bigint().to_string(),
        StaticValueData::String(id) => format!("{:?}", values.get_string(*id).expect("string")),
        StaticValueData::Data(id) => {
            let data = values.get_data(*id).expect("data value");
            let components = data.components.iter().map(|(_, component)| render(values, *component)).collect::<Vec<_>>();
            format!("{}({})", data.owner.name, components.join(", "))
        }
        StaticValueData::Variant(id) => {
            let variant = values.get_variant(*id).expect("variant value");
            let fields = variant.fields.iter().map(|(_, field)| render(values, *field)).collect::<Vec<_>>();
            format!("{}::{}({})", variant.variant.owner.name, variant.variant.selector.encode(), fields.join(", "))
        }
        other => format!("{other:?}"),
    }
}

/// The reduced value of `const name`, rendered.
fn reduced(fixture: &Fixture, name: &str) -> String {
    let id = StaticConstantId::new(fixture.module.clone(), name);
    let product = fixture
        .analysis
        .snapshot
        .static_constant(&id)
        .unwrap_or_else(|| panic!("missing constant `{name}`"));
    let StaticEvalOutcome::Reduced(value) = product.outcome else {
        panic!("`const {name}` did not reduce: {:?}\ndiagnostics: {:#?}", product.outcome, product.diagnostics);
    };
    render(&fixture.analysis.snapshot.static_values, value)
}

/// Messages of every published diagnostic with `code`.
fn diagnostics(fixture: &Fixture, code: DiagnosticCode) -> Vec<String> {
    fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == code)
        .map(|diagnostic| diagnostic.message.clone())
        .collect()
}

fn evaluate_constant_with_limits(
    fixture: &Fixture,
    name: &str,
    values: &mut StaticValueStore,
    limits: StaticEvalLimits,
) -> (StaticEvalOutcome, telos_semantic::static_eval::machine::StaticEvalMetrics) {
    let id = StaticConstantId::new(fixture.module.clone(), name);
    let product = fixture.analysis.snapshot.static_constant(&id).expect("static constant product");
    let checked = product.checked.as_deref().expect("checked static initializer");
    let snapshot = &fixture.analysis.snapshot;
    let mut query_budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut type_store = snapshot.store.clone();
    let mut evaluator = StaticEvaluator::for_constant(checked, values, &mut query_budget, &cancellation)
        .with_static_limits(limits)
        .with_callable_programs(snapshot.static_callable_programs.as_ref())
        .with_static_constants(snapshot.static_constants.as_ref())
        .with_static_definitions(snapshot.static_definitions.as_ref())
        .with_semantic_tables_mut(
            Arc::make_mut(&mut type_store),
            snapshot.data_semantics.as_ref(),
            snapshot.enum_semantics.as_ref(),
        )
        .with_hierarchy(snapshot.hierarchy.as_ref());
    let outcome = evaluator.evaluate();
    let metrics = evaluator.static_metrics();
    (outcome, metrics)
}

fn limits(max_fuel: u64, max_semantic_bytes: u64, max_call_depth: u32) -> StaticEvalLimits {
    StaticEvalLimits {
        max_fuel,
        max_semantic_bytes,
        max_call_depth,
        ..StaticEvalLimits::default()
    }
}

#[test]
fn data_methods_and_constructions_run_through_checked_callables() {
    let fixture = Fixture::new(
        r#"
const data Pair(_ left: Int, _ right: Int)

impl Pair {
  Self.of(_ a: Int) -> Pair { Pair(a, a % 3) }
  sum -> Int { self.left + self.right }
}

const p = Pair.of(7)
const s = p.sum
"#,
    );

    assert_eq!(reduced(&fixture, "p"), "Pair(7, 1)");
    assert_eq!(reduced(&fixture, "s"), "8");
}

#[test]
fn const_data_components_execute_through_implicit_and_nested_receivers() {
    let fixture = Fixture::new(
        r#"
const data Name(_ first: String, _ last: String)
const data Person(_ name: Name)

impl Person {
  const fullName -> String { "\(name.first) \(self.name.last)" }
}

const fullName = Person(Name("Ada", "Lovelace")).fullName
"#,
    );

    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "fullName"), r#""Ada Lovelace""#);
}

#[test]
fn runtime_only_product_and_variant_are_rejected_inside_const_data() {
    let fixture = Fixture::new(
        r#"
data RuntimeProduct(_ value: Int)
data RuntimeSum { Case(_ value: Int) }
const data Wrapper(_ value: Any)

const good = Wrapper(42)
const badProduct = Wrapper(RuntimeProduct(42))
const badVariant = Wrapper(RuntimeSum::Case(42))
"#,
    );

    assert_eq!(reduced(&fixture, "good"), "Wrapper(42)");
    for (name, owner) in [("badProduct", "RuntimeProduct"), ("badVariant", "RuntimeSum")] {
        let id = StaticConstantId::new(fixture.module.clone(), name);
        let product = fixture.analysis.snapshot.static_constant(&id).expect("rejected constant product");
        assert!(
            matches!(
                &product.outcome,
                StaticEvalOutcome::Invalid(telos_semantic::static_eval::StaticEvalError::RuntimeOnlyData(declaration))
                    if declaration.name.as_ref() == owner
            ),
            "{name}: {:?}",
            product.outcome
        );
    }
}

#[test]
fn generic_receiver_values_execute_their_checked_call_target() {
    let fixture = Fixture::new(
        r#"
const data Generic<T>(_ kind: T, _ value: Int)

impl<T> Generic<T> {
  self(_ value: Int) -> Generic<T> { Generic(self.kind, value) }
}

const unit = Generic(1, 2)
const direct = unit(10)
const explicit = unit.call(10)
"#,
    );

    assert_eq!(reduced(&fixture, "unit"), "Generic(1, 2)");
    assert_eq!(reduced(&fixture, "direct"), "Generic(1, 10)");
    assert_eq!(reduced(&fixture, "explicit"), "Generic(1, 10)");

    let checked = |name: &str| {
        let id = StaticConstantId::new(fixture.module.clone(), name);
        fixture
            .analysis
            .snapshot
            .static_constant(&id)
            .and_then(|product| product.checked.as_ref())
            .unwrap_or_else(|| panic!("missing checked initializer for `{name}`"))
    };
    let direct = checked("direct");
    let explicit = checked("explicit");
    let direct_root = direct.expression.root.range();
    let explicit_root = explicit.expression.root.range();
    let direct_call = direct
        .expression
        .expressions
        .iter()
        .find(|(_, analysis)| analysis.range == direct_root)
        .map(|(_, analysis)| analysis)
        .expect("direct call analysis");
    let explicit_call = explicit
        .expression
        .expressions
        .iter()
        .find(|(_, analysis)| analysis.range == explicit_root)
        .map(|(_, analysis)| analysis)
        .expect("explicit call analysis");
    assert_eq!(direct_call.callable, explicit_call.callable);
    assert_eq!(direct_call.call_specialization, explicit_call.call_specialization);

    let telos_ast::ast::Expr::UnqualifiedCall(call) = &direct.expression.root else {
        panic!("expected the direct call syntax");
    };
    let name_range = call.name_range.expect("callee name range");
    let callee_read = direct
        .expression
        .expressions
        .iter()
        .find(|(_, analysis)| analysis.range == name_range)
        .map(|(_, analysis)| analysis)
        .expect("callee binding read analysis");
    let binding = callee_read.binding_read.expect("callee binding identity");
    let unit_symbol = telos_modules::linker::SymbolId {
        module: fixture.module.clone(),
        name: "unit".into(),
    };
    assert_eq!(direct.expression.static_constant_bindings.get(&binding), Some(&unit_symbol));
    assert!(direct.expression.static_constant_reads.contains(&unit_symbol));
}

#[test]
fn same_project_nested_packages_allow_unannotated_static_helper_inference() {
    let module = |parts: &[&str]| {
        ModuleId::universe(ModulePath::from_components(
            parts
                .iter()
                .map(|part| ModuleComponent::from_identifier(part).expect("valid package module component"))
                .collect::<Vec<_>>(),
        ))
    };
    let package = module(&["catalog"]);
    let nested_package = module(&["catalog", "nested"]);
    let provider = module(&["catalog", "nested", "api"]);
    let consumer = module(&["catalog", "client"]);

    let mut sources = BTreeMap::new();
    let mut interfaces = BTreeMap::new();
    for (id, kind, text) in [
        (package, ModuleKind::Package, ""),
        (nested_package, ModuleKind::Package, ""),
        (
            provider.clone(),
            ModuleKind::Module,
            "class Builder {\n  Self.build(_ value: Int) -> Int { value + 1 }\n}\nexport Builder\n",
        ),
        (
            consumer.clone(),
            ModuleKind::Module,
            "from catalog.nested.api import Builder\nconst answer = Builder.build(41)\n",
        ),
    ] {
        let source: Arc<str> = Arc::from(text);
        let parsed = telos_ast::parse(&source, 0);
        assert!(parsed.errors.is_empty(), "parse errors in {id:?}: {:#?}", parsed.errors);
        let program = Arc::new(parsed.program);
        let interface = InterfaceBuilder::build(id.clone(), kind, &program).expect("build module interface");
        sources.insert(id.clone(), Arc::new(ParsedModuleUnit::new(id.clone(), kind, None, source, program)));
        interfaces.insert(id, interface);
    }

    let resolved = BTreeMap::from([((consumer.clone(), "catalog.nested.api".to_owned()), provider.clone())]);
    let linked = Arc::new(
        ModuleLinker::new(Arc::new(ProjectUniverse::new()), interfaces)
            .link_all(consumer.clone(), &resolved)
            .expect("link same-project nested package fixture"),
    );
    let analysis = analyze_workspace(SemanticWorkspaceInput::new(linked, sources, 1)).expect("semantic analysis");

    let id = StaticConstantId::new(consumer, "answer");
    let product = analysis.snapshot.static_constant(&id).expect("answer static constant");
    let StaticEvalOutcome::Reduced(value) = &product.outcome else {
        panic!(
            "unannotated same-project helper did not reduce: {:?}\n{:#?}",
            product.outcome, product.diagnostics
        );
    };
    assert_eq!(render(&analysis.snapshot.static_values, *value), "42");

    let checked = product.checked.as_ref().expect("checked initializer");
    let root_range = checked.expression.root.range();
    let call = checked
        .expression
        .expressions
        .iter()
        .find(|(_, expression)| expression.range == root_range)
        .map(|(_, expression)| expression)
        .expect("root call analysis");
    let target = call.callable.as_ref().expect("ordinary checked target");
    assert_eq!(target.module(), &provider);
    let signature = analysis.snapshot.callable_signatures.get(target).expect("provider callable signature");
    assert_eq!(signature.static_call_contract, telos_semantic::signature::StaticCallContract::RuntimeOrdinary);
}

// A real registered project is required for source-owned portable
// constant fingerprints. Keep the temporary source root alive through analysis.
fn registered_workspace_projects() -> (tempfile::TempDir, Arc<telos_modules::ProjectUniverse>) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("main.telos"), "").unwrap();
    let mut projects = telos_modules::ProjectUniverse::new();
    let project = projects.load_synthetic_root("test", root.path(), "main").unwrap();
    assert_eq!(project, telos_modules::identity::ResolvedProjectId::from_raw(1));
    (root, Arc::new(projects))
}

#[test]
fn static_callable_frontier_cross_module_constant_reads_and_producer_edits() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::session::SemanticWorkspaceSession;
    let (_root, projects) = registered_workspace_projects();
    let input_at = |revision, literal: &str, route: &str| {
        WorkspaceFixture::new()
            .with_projects(projects.clone())
            .module(
                "provider",
                format!(
                    r#"
const token: Symbol = #{literal}
class Keys {{
  Self.read() -> Symbol {{ token }}
  Self.fixed() -> Symbol {{ #fixed }}
  Self.label() -> Symbol {{ Keys.{route}() }}
}}
export Keys
"#
                ),
            )
            .module(
                "main",
                "from provider import Keys
const key: Symbol = Keys.label()
const unrelated: Int = 7
",
            )
            .entry("main")
            .input(revision)
    };
    let mut session = SemanticWorkspaceSession::new();
    for (revision, literal, route, expected) in [
        (1, "first", "read", "first"),
        (2, "other", "read", "other"),
        (3, "other", "fixed", "fixed"),
        (4, "third", "fixed", "fixed"),
    ] {
        let (input, modules) = input_at(revision, literal, route);
        let main = &modules["main"];
        let provider = &modules["provider"];
        let key = StaticConstantId::new(main.clone(), "key");
        let token = StaticConstantId::new(provider.clone(), "token");
        let warm = session.update(input).expect("warm cross-module update");
        assert!(!warm.snapshot.has_errors(), "{:?}", warm.snapshot.diagnostics);
        let product = warm.snapshot.static_constant(&key).expect("consumer constant");
        assert_eq!(render(&warm.snapshot.static_values, product.value().unwrap()), format!("#{expected}"));
        let edges = session.db().index().dependencies_of(&QueryKey::StaticConstant(key.clone())).unwrap();
        let body_names = edges
            .iter()
            .filter_map(|edge| match &edge.dependency {
                QueryKey::CallableBody(body) if body.module() == provider => Some(body.selector.encode()),
                _ => None,
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(body_names.len(), 2, "{body_names:?}");
        assert!(edges.iter().any(|edge| edge.dependency == QueryKey::StaticConstant(token.clone())) == (route == "read"));
        assert_eq!(
            product.checked.as_ref().unwrap().static_constant_reads.contains(token.symbol()),
            route == "read"
        );
        let (input, _) = input_at(1, literal, route);
        let cold = SemanticWorkspaceSession::new().update(input).expect("independent cold update");
        let cold_product = cold.snapshot.static_constant(&key).unwrap();
        assert_eq!(render(&cold.snapshot.static_values, cold_product.value().unwrap()), format!("#{expected}"));
    }
}

#[test]
fn static_type_test_constant_initializers_retain_checked_authority() {
    let (_root, projects) = registered_workspace_projects();
    let fixture = WorkspaceFixture::new()
        .with_projects(projects)
        .module(
            "main",
            "const hit: Bool = 41 is Int\nconst miss: Bool = 41 is String\nconst negated: Bool = 41 is not String\n",
        )
        .analyze();
    let module = fixture.module("main");
    for (name, expected) in [("hit", "true"), ("miss", "false"), ("negated", "true")] {
        let id = StaticConstantId::new(module.clone(), name);
        let product = fixture.analysis.snapshot.static_constant(&id).expect("static membership constant");
        let StaticEvalOutcome::Reduced(value) = &product.outcome else {
            panic!("{name} did not reduce: {:?}", product.outcome);
        };
        assert_eq!(render(&fixture.analysis.snapshot.static_values, *value), expected);
        assert_eq!(product.checked.as_ref().expect("checked initializer").type_tests.len(), 1);
    }
}

#[test]
fn static_type_membership_inside_checked_callable_bodies() {
    let fixture = Fixture::new(
        r#"
class Kernel {
    const Self.member(_ value: Int | String) -> Bool { value is Int }
    const Self.nonmember(_ value: Int | String) -> Bool { value is not Int }
    const Self.once(_ value: Int) -> Bool {
        let mut counter = value
        let member = { counter = counter + 1
            counter } is Int
        member and counter == 42
    }
}
const hit = Kernel.member(41)
const miss = Kernel.member("text")
const negatedHit = Kernel.nonmember(41)
const negatedMiss = Kernel.nonmember("text")
const once = Kernel.once(41)
"#,
    );
    for (name, expected) in [
        ("hit", "true"),
        ("miss", "false"),
        ("negatedHit", "false"),
        ("negatedMiss", "true"),
        ("once", "true"),
    ] {
        assert_eq!(reduced(&fixture, name), expected, "{name}");
    }
}

#[test]
fn foreign_project_const_native_equality_reduces_by_exact_registry_target() {
    let (_root, projects) = registered_workspace_projects();
    let fixture = WorkspaceFixture::new()
        .with_projects(projects)
        .module("main", "const equal: Bool = 1 == 1\n")
        .analyze();
    let module = fixture.module("main");
    let id = StaticConstantId::new(module.clone(), "equal");
    let product = fixture.analysis.snapshot.static_constant(&id).expect("equal static constant");
    let StaticEvalOutcome::Reduced(value) = &product.outcome else {
        panic!("registered native equality did not reduce: {:?}", product.outcome);
    };
    assert_eq!(render(&fixture.analysis.snapshot.static_values, *value), "true");

    let checked = product.checked.as_ref().expect("checked initializer");
    let root_range = checked.expression.root.range();
    let call = checked
        .expression
        .expressions
        .values()
        .find(|expression| expression.range == root_range)
        .expect("root equality call analysis");
    let target = call.callable.as_ref().expect("ordinary checked equality target");
    assert_ne!(
        module.project,
        target.module().project,
        "native equality must come from the foreign Universe project"
    );
    assert_eq!(
        telos_semantic::const_native::ConstNativeRegistry::canonical().operation(target),
        Some(telos_semantic::const_native::ConstNativeOperation::ObjectEqual),
        "static native authority is tied to the exact checked callable"
    );
}

#[test]
fn public_string_byte_operations_preserve_utf8_bytes_and_bounds() {
    let fixture = Fixture::new(
        r#"
const count = "aé".byteCount
const first = "aé".byte(at: 0)
const lead = "aé".byte(at: 1)
const continuation = "aé".byte(at: 2)
const negative = "aé".byte(at: -1)
const pastEnd = "aé".byte(at: 3)
const scalar = "aé".byteSlice(1, 3)
const empty = "aé".byteSlice(3, 3)
"#,
    );
    for (name, expected) in [
        ("count", "3"),
        ("first", "Option::Some(_)(97)"),
        ("lead", "Option::Some(_)(195)"),
        ("continuation", "Option::Some(_)(169)"),
        ("negative", "Option::None()"),
        ("pastEnd", "Option::None()"),
        ("scalar", "\"é\""),
        ("empty", "\"\""),
    ] {
        assert_eq!(reduced(&fixture, name), expected, "public String byte operation `{name}`");
    }
}

#[test]
fn public_string_byte_slices_reject_invalid_utf8_ranges_statically() {
    let fixture = Fixture::new(
        r#"
const split = "aé".byteSlice(1, 2)
const reversed = "aé".byteSlice(3, 1)
const negative = "aé".byteSlice(-1, 1)
const pastEnd = "aé".byteSlice(0, 4)
"#,
    );
    assert_eq!(diagnostics(&fixture, DiagnosticCode::StaticRaise).len(), 4);
    for name in ["split", "reversed", "negative", "pastEnd"] {
        let id = StaticConstantId::new(fixture.module.clone(), name);
        let product = fixture.analysis.snapshot.static_constant(&id).expect("invalid slice constant");
        assert!(
            matches!(product.outcome, StaticEvalOutcome::Invalid(_)),
            "`{name}` must fail instead of slicing invalid bytes"
        );
    }
}

#[test]
fn interpolation_runs_its_checked_getters_and_concatenation() {
    let fixture = Fixture::new(
        r#"
const data Pair(_ left: Int, _ right: Int)

impl Pair {
  label -> String { "\(self.left)/\(self.right)" }
}

const l = Pair(7, -1).label
"#,
    );

    assert_eq!(reduced(&fixture, "l"), "\"7/-1\"");
}

#[test]
fn while_loops_update_mutable_locals() {
    let fixture = Fixture::new(
        r#"
data Math()

impl Math {
  Self.gcd(_ a: Int, _ b: Int) -> Int {
    let mut x = a
    let mut y = b
    while y != 0 {
      let next = x % y
      x = y
      y = next
    }
    return x
  }
}

const g = Math.gcd(12, 18)
"#,
    );

    assert_eq!(reduced(&fixture, "g"), "6");
}

#[test]
fn operator_syntax_runs_the_selected_user_overload() {
    let fixture = Fixture::new(
        r#"
const data Digits(_ value: Int)

impl Digits {
  +(_ other: Digits) -> Digits { Digits(self.value * 10 + other.value) }
}

const joined = Digits(1) + Digits(2) + Digits(3)
"#,
    );

    assert_eq!(reduced(&fixture, "joined"), "Digits(123)");
}

#[test]
fn recursion_over_a_sum_type_runs_checked_match_arms() {
    let fixture = Fixture::new(
        r#"
const data Nat {
  Zero
  Succ(_ previous: Nat)
}

impl Nat {
  Self.count(_ n: Nat) -> Int {
    match n {
      Nat::Zero => 0
      Nat::Succ(previous) => 1 + Nat.count(previous)
    }
  }
}

const three = Nat.count(Nat::Succ(Nat::Succ(Nat::Succ(Nat::Zero))))
"#,
    );

    assert_eq!(reduced(&fixture, "three"), "3");
}

#[test]
fn int_operations_use_the_shared_floor_kernel() {
    let fixture = Fixture::new(
        r#"
const negativeRemainder = -7 % 3
const negativeDivisorRemainder = 7 % -3
const floorQuotient = -7 ~/ 2
const ordered = (3 <=> 5) === Ordering::Less
const wide = 123456789012345678901234567890 * 123456789012345678901234567890
"#,
    );

    assert_eq!(reduced(&fixture, "negativeRemainder"), "2");
    assert_eq!(reduced(&fixture, "negativeDivisorRemainder"), "-2");
    assert_eq!(reduced(&fixture, "floorQuotient"), "-4");
    assert_eq!(reduced(&fixture, "ordered"), "true");
    assert_eq!(reduced(&fixture, "wide"), "15241578753238836750495351562536198787501905199875019052100");
}

#[test]
fn float_comparison_reduces_through_the_number_operator() {
    let fixture = Fixture::new("const ordered = (1.5 <=> 2.5) === Ordering::Less\nconst equal = (2.5 <=> 2.5) === Ordering::Equal\n");
    assert_eq!(reduced(&fixture, "ordered"), "true");
    assert_eq!(reduced(&fixture, "equal"), "true");
}

#[test]
fn reaching_throw_reports_a_static_raise() {
    let fixture = Fixture::new(
        r#"
data Check()

impl Check {
  Self.positive(_ n: Int) -> Int {
    if n < 0 {
      throw Error("negative")
    }
    n
  }
}

const accepted = Check.positive(2)
const rejected = Check.positive(-1)
"#,
    );

    assert_eq!(reduced(&fixture, "accepted"), "2");
    assert_eq!(
        diagnostics(&fixture, DiagnosticCode::StaticRaise),
        ["`const rejected` does not reduce statically: static evaluation reached `throw` in `positive(_)`"]
    );
}

#[test]
fn reading_a_runtime_binding_blocks_the_static_call() {
    let fixture = Fixture::new(
        r#"
let factor = 3

const data Scale(_ value: Int)

impl Scale {
  scaled -> Int { self.value * factor }
}

const tripled = Scale(2).scaled
"#,
    );

    assert_eq!(
        diagnostics(&fixture, DiagnosticCode::ConstBodyNotStatic),
        ["`const tripled` does not reduce statically: static call reaches `scaled`: reads runtime module binding `factor`"]
    );
}

#[test]
fn a_declared_const_body_outside_the_static_subset_is_rejected_at_its_definition() {
    let fixture = Fixture::new(
        r#"
data Probe()

impl Probe {
  const reflect(_ value: Dynamic) -> Int { value.size }
}
"#,
    );

    assert_eq!(
        diagnostics(&fixture, DiagnosticCode::ConstBodyNotStatic),
        ["`const` callable `reflect(_)` is not static: a Dynamic send is not static"]
    );
}

#[test]
fn applied_static_value_data_construction_lowers_as_checked_construction() {
    let fixture = Fixture::new(
        r#"
const data Currency { USD EUR }
const data Amount<C: Currency>(_ value: Int)

const fn usd(_ value: Int) -> Amount<Currency::USD> {
  Amount<Currency::USD>(value)
}

const amount = usd(7)
const direct = Amount<Currency::USD>(8)
"#,
    );

    assert_eq!(diagnostics(&fixture, DiagnosticCode::ConstBodyNotStatic), Vec::<String>::new());
    assert_eq!(reduced(&fixture, "amount"), "Amount(7)");
    assert_eq!(reduced(&fixture, "direct"), "Amount(8)");
}

#[test]
fn reflected_bilateral_const_call_uses_right_receiver_and_left_argument() {
    let fixture = Fixture::new(
        r#"
const data Left(_ value: Int)
const data Right(_ value: Int)

impl Right {
  const +(from left: Left) -> Int {
    left.value + value
  }
}

const result = Left(2) + Right(3)
"#,
    );

    assert_eq!(diagnostics(&fixture, DiagnosticCode::ConstBodyNotStatic), Vec::<String>::new());
    assert_eq!(reduced(&fixture, "result"), "5");
}

#[test]
fn reflected_bilateral_operator_inside_const_callable_uses_checked_receiver() {
    let fixture = Fixture::new(
        r#"
const data Left(_ value: Int)
const data Right(_ value: Int)

impl Right {
  const +(from left: Left) -> Int { left.value + value }
}

const fn combine(_ left: Left, _ right: Right) -> Int { left + right }
const result = combine(Left(2), Right(3))
"#,
    );

    assert_eq!(diagnostics(&fixture, DiagnosticCode::ConstBodyNotStatic), Vec::<String>::new());
    assert_eq!(reduced(&fixture, "result"), "5");
}

#[test]
fn const_generic_enum_value_sameness_selects_matching_branch() {
    let fixture = Fixture::new(
        r#"
const data Jurisdiction { Domestic Export }
const data Policy<J: Jurisdiction>()

impl<J: Jurisdiction> Policy<J> {
  const rate -> Int {
    if J === Jurisdiction::Export { 1 } else { 2 }
  }
}

const domestic = Policy<Jurisdiction::Domestic>().rate
const exported = Policy<Jurisdiction::Export>().rate
"#,
    );

    assert_eq!(diagnostics(&fixture, DiagnosticCode::ConstBodyNotStatic), Vec::<String>::new());
    assert_eq!(reduced(&fixture, "domestic"), "2");
    assert_eq!(reduced(&fixture, "exported"), "1");
}

#[test]
fn generic_impl_members_run_with_the_callers_conformance_evidence() {
    let fixture = Fixture::new(
        r#"
trait Kind {
  weight -> Int
}

const data Heavy()

impl Kind for Heavy {
  weight -> Int { 10 }
}

const data Scale<K> private(_ kind: K, _ factor: Int)
  where K |= Kind

impl<K> Scale<K>
  where K |= Kind
{
  Self.base(_ kind: K) -> Scale<K> { Scale(kind, kind.weight * 2) }
  factor -> Int { self.factor }
}

const heavy = Scale<Heavy>.base(Heavy())
const factor = heavy.factor
"#,
    );

    assert_eq!(reduced(&fixture, "heavy"), "Scale(Heavy(), 20)");
    assert_eq!(reduced(&fixture, "factor"), "20");
}

#[test]
fn an_associated_output_selects_the_witness_of_the_normalized_kind() {
    let fixture = Fixture::new(
        r#"
trait Kind {
  weight -> Int
}

trait Combine<R> {
  type Output
  combine(_ other: R) -> Self::Output
}

const data Left()
const data Right()
const data Joined()

impl Kind for Left { weight -> Int { 1 } }
impl Kind for Right { weight -> Int { 2 } }
impl Kind for Joined { weight -> Int { 100 } }

impl Combine<Right> for Left {
  type Output = Joined
  combine(_ other: Right) -> Joined { Joined() }
}

const data Measure<K>(_ kind: K, _ amount: Int)
  where K |= Kind

impl<K> Measure<K>
  where K |= Kind
{
  *<R>(_ other: Measure<R>) -> Measure<<K as Combine<R>>::Output>
    where
      R |= Kind,
      K |= Combine<R>,
      <K as Combine<R>>::Output |= Kind
  {
    let joined = self.kind.combine(other.kind)
    Measure(joined, self.amount * other.amount + joined.weight)
  }
}

const product = Measure(Left(), 3) * Measure(Right(), 5)
"#,
    );

    assert_eq!(reduced(&fixture, "product"), "Measure(Joined(), 115)");
    let id = StaticConstantId::new(fixture.module.clone(), "product");
    let product = fixture.analysis.snapshot.static_constant(&id).expect("product constant");
    let StaticEvalOutcome::Reduced(value) = product.outcome else {
        unreachable!("reduced above")
    };
    let values = &fixture.analysis.snapshot.static_values;
    let StaticValueData::Data(data) = values.get(value).expect("value") else {
        panic!("expected data value");
    };
    let data = values.get_data(*data).expect("data");
    assert_eq!(
        fixture.analysis.snapshot.store.format_type(data.result_type),
        "Measure<Joined>",
        "the constructed value carries its normalized specialization"
    );
}

#[test]
fn a_relation_operand_of_or_runs_its_own_checked_call() {
    let fixture = Fixture::new(
        r#"
const data Ratio(_ n: Int, _ d: Int)

impl Ratio {
  compare(_ other: Ratio) -> Ordering {
    (self.n * other.d) <=> (other.n * self.d)
  }
  <=(_ other: Ratio) -> Bool {
    let order = self.compare(other)
    order === Ordering::Less or order === Ordering::Equal
  }
}

const le = Ratio(1, 2) <= Ratio(2, 3)
"#,
    );
    assert_eq!(reduced(&fixture, "le"), "true");
}

#[test]
fn logical_operators_do_not_evaluate_a_short_circuited_rhs() {
    let fixture = Fixture::new(
        r#"
data Check()

impl Check {
  Self.fail() -> Bool { throw Error("unexpected") }
  Self.falseAnd() -> Bool { 1 === 2 and Check.fail() }
  Self.trueOr() -> Bool { 1 === 1 or Check.fail() }
}

const falseAnd = Check.falseAnd()
const trueOr = Check.trueOr()
"#,
    );

    assert_eq!(reduced(&fixture, "falseAnd"), "false");
    assert_eq!(reduced(&fixture, "trueOr"), "true");
    assert!(diagnostics(&fixture, DiagnosticCode::StaticRaise).is_empty());
}

#[test]
fn configurable_static_limits_report_known_guest_fuel() {
    let fixture = Fixture::new("const answer = 1\n");

    let mut values = StaticValueStore::new();
    let (exact_outcome, exact_metrics) = evaluate_constant_with_limits(&fixture, "answer", &mut values, limits(2, u64::MAX, 16));
    let StaticEvalOutcome::Reduced(value) = exact_outcome else {
        panic!("two logical fuel units should reduce the integer literal: {exact_outcome:?}");
    };
    assert_eq!(render(&values, value), "1");
    assert_eq!(exact_metrics.usage.fuel, 2, "one guest-node unit plus one digit-work unit");
    assert!(exact_metrics.usage.semantic_bytes > 0);

    let mut limited_values = StaticValueStore::new();
    let (limited_outcome, limited_metrics) = evaluate_constant_with_limits(&fixture, "answer", &mut limited_values, limits(1, u64::MAX, 16));
    let StaticEvalOutcome::BudgetExceeded(report) = limited_outcome else {
        panic!("one fuel unit must not cover both guest-node and digit work: {limited_outcome:?}");
    };
    assert_eq!(report.kind, telos_semantic::db::BudgetKind::StaticFuel);
    assert_eq!((report.limit, report.used), (1, 2));
    assert_eq!(limited_metrics.usage.fuel, 1, "the rejected charge does not mutate usage");
}

#[test]
fn nested_static_calls_share_one_root_call_depth_limit() {
    let fixture = Fixture::new(
        r#"
data Counter()

impl Counter {
  Self.increment(_ value: Int) -> Int { value + 1 }
  Self.twice(_ value: Int) -> Int {
    let first = Counter.increment(value)
    Counter.increment(first)
  }
}

const answer = Counter.twice(0)
"#,
    );

    // The checked callable programs in the snapshot embed StaticValueRefs from
    // its canonical value-store lineage. Start each evaluator fork from that
    // prefix so nested calls can safely read their canonical constants.
    let mut values = fixture.analysis.snapshot.static_values.as_ref().clone();
    let (outcome, metrics) = evaluate_constant_with_limits(&fixture, "answer", &mut values, limits(10_000, u64::MAX, 2));
    let StaticEvalOutcome::Reduced(value) = outcome else {
        panic!("depth two should permit the nested static calls: {outcome:?}");
    };
    assert_eq!(render(&values, value), "2");
    assert_eq!(metrics.usage.current_call_depth, 0);
    assert_eq!(metrics.usage.peak_call_depth, 2);
    assert!(metrics.usage.fuel > 0);

    let mut limited_values = fixture.analysis.snapshot.static_values.as_ref().clone();
    let (limited_outcome, limited_metrics) = evaluate_constant_with_limits(&fixture, "answer", &mut limited_values, limits(10_000, u64::MAX, 1));
    let StaticEvalOutcome::BudgetExceeded(report) = limited_outcome else {
        panic!("the nested call must share and exhaust the root depth limit: {limited_outcome:?}");
    };
    assert_eq!(report.kind, telos_semantic::db::BudgetKind::StaticCallDepth);
    assert_eq!((report.limit, report.used), (1, 2));
    assert_eq!(limited_metrics.usage.peak_call_depth, 1);
}

#[test]
fn string_memory_cost_is_independent_of_value_store_interning() {
    let fixture = Fixture::new("const text = \"shared\"\n");
    let evaluate = |prewarm: bool, semantic_byte_limit: u64| {
        let mut values = StaticValueStore::new();
        if prewarm {
            values.intern_string("shared");
        }
        let (outcome, metrics) = evaluate_constant_with_limits(&fixture, "text", &mut values, limits(1_000, semantic_byte_limit, 16));
        (outcome, metrics)
    };

    let (cold_outcome, cold_metrics) = evaluate(false, u64::MAX);
    let (warm_outcome, warm_metrics) = evaluate(true, u64::MAX);
    assert!(matches!(cold_outcome, StaticEvalOutcome::Reduced(_)));
    assert!(matches!(warm_outcome, StaticEvalOutcome::Reduced(_)));
    assert_eq!(cold_metrics.usage.semantic_bytes, warm_metrics.usage.semantic_bytes);
    assert_eq!(cold_metrics.usage.fuel, warm_metrics.usage.fuel);
    assert!(cold_metrics.usage.semantic_bytes >= "shared".len() as u64);

    let exact_limit = cold_metrics.usage.semantic_bytes;
    let (cold_exact, cold_exact_metrics) = evaluate(false, exact_limit);
    let (warm_exact, warm_exact_metrics) = evaluate(true, exact_limit);
    assert!(matches!(cold_exact, StaticEvalOutcome::Reduced(_)));
    assert!(matches!(warm_exact, StaticEvalOutcome::Reduced(_)));
    assert_eq!(cold_exact_metrics.usage.semantic_bytes, exact_limit);
    assert_eq!(warm_exact_metrics.usage.semantic_bytes, exact_limit);

    let below_limit = exact_limit.checked_sub(1).expect("string construction has a positive semantic size");
    let (cold_limited, _) = evaluate(false, below_limit);
    let (warm_limited, _) = evaluate(true, below_limit);
    let StaticEvalOutcome::BudgetExceeded(cold_report) = cold_limited else {
        panic!("cold string construction must exceed the lower memory limit: {cold_limited:?}");
    };
    let StaticEvalOutcome::BudgetExceeded(warm_report) = warm_limited else {
        panic!("interned string construction must still exceed the same logical limit: {warm_limited:?}");
    };
    assert_eq!(cold_report, warm_report);
    assert_eq!(cold_report.kind, telos_semantic::db::BudgetKind::StaticSemanticBytes);
}

#[test]
fn bound_data_getter_families_reduce_for_const_data_and_reject_runtime_data_statically() {
    let fixture = Fixture::new(
        r#"
data PlainVersion(_ major: Int, minor: Int)
const data ConstVersion(_ major: Int, minor: Int)

impl ConstVersion {
  const sumRefs -> Int {
    let boundRef = &self.major
    let secondBoundRef = &self.minor
    boundRef.value + secondBoundRef.get()
  }
}

const cv = ConstVersion(2, minor: 5)
const pv = PlainVersion(1, minor: 2)
const directBound = (&cv.major).value + (&cv.minor).get()
const helperSum = ConstVersion(4, minor: 6).sumRefs
const badRuntimeBound = (&pv.major).value
"#,
    );

    assert_eq!(reduced(&fixture, "directBound"), "7");
    assert_eq!(reduced(&fixture, "helperSum"), "10");

    let id = StaticConstantId::new(fixture.module.clone(), "badRuntimeBound");
    let product = fixture.analysis.snapshot.static_constant(&id).expect("rejected constant product");
    assert!(
        !matches!(product.outcome, StaticEvalOutcome::Reduced(_)),
        "`const badRuntimeBound` must not statically reduce a runtime-only getter family: {product:?}"
    );
    assert!(
        matches!(&product.outcome, StaticEvalOutcome::Invalid(telos_semantic::static_eval::StaticEvalError::RuntimeOnlyData(owner)) if owner.name.as_ref() == "PlainVersion"),
        "runtime-only receiver must retain the actual dependency rejection: {:?}",
        product.outcome
    );
    assert!(
        product
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::ConstBodyNotStatic),
        "`const badRuntimeBound` should emit a static error diagnostic: {:?}",
        product.outcome
    );
}

#[test]
fn local_static_bound_family_acquisitions_preserve_generative_identity_and_aliases() {
    let fixture = Fixture::new(
        r#"
const data Counter(_ count: Int)
impl Counter {
  const distinctRefs -> Bool {
    let first = &self.count
    let second = &self.count
    let alias = first
    (first === alias) and not (first === second)
  }
}
const answer = Counter(42).distinctRefs
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "answer"), "true");
}

#[test]
fn static_bound_family_acquisitions_preserve_generative_identity_and_aliases() {
    let fixture = Fixture::new(
        r#"
const data Counter(_ count: Int)
const counter = Counter(42)
const first = &counter.count
const second = &counter.count
const alias = first
const activation = alias.value + second.get()
const same = first === alias
const different = first === second
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "activation"), "84");
    assert_eq!(reduced(&fixture, "same"), "true");
    assert_eq!(reduced(&fixture, "different"), "false");
    let snapshot = &fixture.analysis.snapshot;
    let family = |name: &str| {
        let id = StaticConstantId::new(fixture.module.clone(), name);
        let product = snapshot.static_constant(&id).expect("family constant");
        let StaticEvalOutcome::Reduced(value) = product.outcome else {
            panic!("family constant {name} did not reduce: {:?}", product.outcome);
        };
        let StaticValueData::BoundFamily(family) = snapshot.static_values.get(value).expect("family value") else {
            panic!("constant {name} was not a bound Family");
        };
        (value, family.allocation.clone(), family.receiver)
    };
    let (first, first_allocation, receiver) = family("first");
    let (second, second_allocation, second_receiver) = family("second");
    let (alias, alias_allocation, alias_receiver) = family("alias");
    assert_ne!(first, second);
    assert_ne!(first_allocation, second_allocation);
    assert_eq!(first, alias);
    assert_eq!(first_allocation, alias_allocation);
    assert_eq!(receiver, second_receiver);
    assert_eq!(receiver, alias_receiver);
}

#[test]
fn static_bound_family_getter_authority_checks_producer_and_alias_bindings() {
    use telos_semantic::static_constant::getter::certified_static_getter_constants;
    let fixture = Fixture::new(
        r#"
const data Counter(_ count: Int)
const counter = Counter(42)
const first = &counter.count
const second = &counter.count
const alias = first
const again = alias
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let id = |name: &str| StaticConstantId::new(fixture.module.clone(), name);
    let proofs = certified_static_getter_constants(&fixture.module, snapshot).expect("both getters and their aliases");
    assert_eq!(proofs.len(), 4);
    assert_eq!(proofs[&id("again")], proofs[&id("first")]);
    assert_ne!(proofs[&id("first")], proofs[&id("second")]);

    // Both values have the same receiver, selector and structural type. Only
    // the checked allocation root or the exact lexical read distinguishes them.
    for (binding, reason) in [("first", "allocation"), ("alias", "alias")] {
        let mut table = snapshot.static_constants().as_ref().clone();
        let mut product = table.get(&id(binding)).unwrap().as_ref().clone();
        if binding == "first" {
            let authority = product.authority.as_mut().unwrap();
            authority.input_fingerprint = telos_semantic::db::InputFingerprint::new(authority.input_fingerprint.raw() ^ 1);
        } else {
            let stale = proofs[&id("second")];
            product.value = Some(stale);
            product.outcome = StaticEvalOutcome::Reduced(stale);
        }
        table.insert(Arc::new(product));
        let inconsistent = snapshot.as_ref().clone().with_static_constants(Arc::new(table));
        let error = certified_static_getter_constants(&fixture.module, &inconsistent).expect_err("binding must agree with its own initializer");
        assert!(error.contains(reason), "{binding}: {error}");
    }
}

#[test]
fn static_bound_family_type_validation_rejects_inconsistent_acquisition_inventory() {
    use telos_semantic::static_value::StaticValueStoreError;

    let fixture = Fixture::new(
        r#"
const data Counter(_ count: Int)
const counter = Counter(42)
const bound = &counter.count
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let id = StaticConstantId::new(fixture.module.clone(), "bound");
    let product = snapshot.static_constant(&id).expect("bound constant");
    let StaticEvalOutcome::Reduced(value) = product.outcome else {
        panic!("bound Family did not reduce");
    };
    let StaticValueData::BoundFamily(family) = snapshot.static_values.get(value).expect("family value") else {
        panic!("expected bound Family");
    };

    let mut values = snapshot.static_values.as_ref().clone();
    let mut types = snapshot.store.as_ref().clone();
    let data = snapshot.data_semantics.as_ref();
    let enums = snapshot.enum_semantics.as_ref();
    assert_eq!(values.static_value_type(value, &mut types, data, enums).unwrap(), family.family_type);

    let mut wrong_type = (**family).clone();
    wrong_type.allocation.ordinal = u64::MAX;
    wrong_type.family_type = types.unit();
    let mut missing_member = (**family).clone();
    missing_member.allocation.ordinal = u64::MAX - 1;
    missing_member.members = Box::new([]);
    let mut duplicate_member = (**family).clone();
    duplicate_member.allocation.ordinal = u64::MAX - 2;
    duplicate_member.members = vec![family.members[0].clone(), family.members[0].clone()].into_boxed_slice();

    for forged in [wrong_type, missing_member, duplicate_member] {
        let value = values.intern_bound_family(forged).expect("intern raw acquisition");
        assert!(matches!(
            values.static_value_type(value, &mut types, data, enums),
            Err(StaticValueStoreError::InvalidBoundFamily)
        ));
    }
}

#[test]
fn generic_static_bound_family_activation_uses_the_executing_specialization() {
    let fixture = Fixture::new(
        r#"
const data Cell<T>(_ value: T)
impl<T> Cell<T> {
  const readRef -> T {
    let bound = &self.value
    bound.get()
  }
}
const intResult = Cell(42).readRef
const stringResult = Cell("answer").readRef
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "intResult"), "42");
    assert_eq!(reduced(&fixture, "stringResult"), r#""answer""#);
}

#[test]
fn generated_data_getter_methods_reduce_in_const_initializers() {
    let fixture = Fixture::new(
        r#"
const data ConstVersion(_ major: Int, minor: Int)
impl ConstVersion {
  const combined -> Int { self.major + self.minor }
}

const directGetter = ConstVersion(7, minor: 9).major + ConstVersion(7, minor: 9).minor
const methodGetter = ConstVersion(4, minor: 5).combined
"#,
    );

    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "directGetter"), "16");
    assert_eq!(reduced(&fixture, "methodGetter"), "9");
}

#[test]
fn data_components_do_not_resolve_as_associated_values_or_references() {
    let fixture = Fixture::new(
        r#"
data Version(major: Int)
class Probe {
  Self.lookup() -> Unit { let missing = Version::major }
  Self.reference() -> Unit { let missing = &Version::major }
}
"#,
    );

    let missing = diagnostics(&fixture, DiagnosticCode::AssociatedFamilyMissing);
    assert_eq!(missing.len(), 2, "both associated forms must reject data components: {missing:#?}");
}

#[test]
fn exact_case_owned_slots_execute_statically() {
    let fixture = Fixture::new(
        r#"
const data Secret {
    Item(_ value: Int, _secret: Int)
}
impl Secret::Item(_, secret: _) {
    const reveal -> Int = _secret
    const visible -> Int = _value
}
const item: Secret::Item(_, secret: _) = Secret::Item(7, secret: 1000)
const hidden = item.reveal
const visible = item.visible
const inlineHidden = Secret::Item(7, secret: 1000).reveal
"#,
    );
    assert_eq!(reduced(&fixture, "hidden"), "1000");
    assert_eq!(reduced(&fixture, "visible"), "7");
    assert_eq!(reduced(&fixture, "inlineHidden"), "1000");
}

#[test]
fn static_variant_match_observes_canonical_fields_after_hidden_state() {
    let fixture = Fixture::new(
        r#"
const data Event {
    Item { _secret: Int, value: Int }
}
impl Event {
    Self.read(_ item: Event) -> Int {
        match item {
            Event::Item(value: value) => value
        }
    }
}
const result = Event.read(Event::Item(secret: 1000, value: 7))
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "result"), "7");
}

#[test]
fn contextual_nominal_product_patterns_execute_statically() {
    let fixture = Fixture::new(
        r#"
const data Account { _credential: Int, id: Int, tag: Char }
impl Account {
    Self.read(_ account: Account) -> Int {
        match account {
            {tag: 'x', id} => id
            {tag: _, id} => 0
        }
    }
}
const account = Account(credential: 1000, id: 7, tag: 'x')
const result = Account.read(account)
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "result"), "7");
}

#[test]
fn explicit_applied_product_patterns_distinguish_static_specializations() {
    let fixture = Fixture::new(
        r#"
const data Pair<T>(_ first: T, _ second: Int)
const data Reader(_ marker: Int)
impl Reader {
    Self.read(_ pair: Pair<Int> | Pair<Char>) -> Int {
        match pair {
            Pair<Int>(first, second) => first + second
            Pair<Char>(_, second) => second
        }
    }
}
const ints: Pair<Int> = Pair(2, 5)
const chars: Pair<Char> = Pair('x', 11)
const integer = Reader.read(ints)
const character = Reader.read(chars)
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "integer"), "7");
    assert_eq!(reduced(&fixture, "character"), "11");
}

#[test]
fn const_native_test_carriers_evaluate_statically_and_distinguish_certified_types() {
    use telos_modules::{ModuleId, ModulePath, SourceId, SourceLocation, SourceRevision, SyntheticProjectIdAllocator, WorkspaceSourceBatchMutation};
    use telos_semantic::canonical_image::canonical_universe_formal_image;
    use telos_semantic::diagnostic::DiagnosticSeverity;
    use telos_semantic::session::SemanticWorkspaceSession;

    let image = canonical_universe_formal_image().expect("canonical Universe image");
    let mut ids = SyntheticProjectIdAllocator;
    let module = ModuleId::synthetic(ids.allocate(), ModulePath::root());
    let source_loc = SourceLocation {
        source_id: SourceId("static-carriers.telos".into()),
        display_path: "/tmp/static-carriers.telos".into(),
    };
    let snap = SemanticWorkspaceSession::from_image(telos_semantic::identity::WorkspaceId::from_raw(2), image.clone())
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlayForModule {
            module,
            source: source_loc,
            text: Arc::from(
                r#"
from universe.type import Type, SubtypeOf, TestOf
from universe.type.boundary import Dynamic

class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}

const pairSub: SubtypeOf<Int | String> = Int | String
const pairTestOpt: Option<TestOf<Int | String>> = pairSub.asTest
const dynamicBoxSub: SubtypeOf<Any> = Box<Dynamic>
const dynamicBoxOpt: Option<TestOf<Any>> = dynamicBoxSub.asTest
const uncertifiedSub: SubtypeOf<Any> = Box<Int>
const uncertifiedOpt: Option<TestOf<Any>> = uncertifiedSub.asTest

const admitsStr = match pairTestOpt {
    Some(tt) => tt.admits("ok")
    None => false
}
const admitsBool = match pairTestOpt {
    Some(tt) => tt.admits(true)
    None => true
}
const narrowedInt = match pairTestOpt {
    Some(tt) => match tt.narrow(42) {
        Some(v) => v
        None => 0
    }
    None => -1
}
const narrowedMiss = match pairTestOpt {
    Some(tt) => match tt.narrow(true) {
        Some(_) => 1
        None => 0
    }
    None => -1
}
const carrierIsTestOf = match pairTestOpt {
    Some(tt) => tt is TestOf<Any>
    None => false
}
const intDirectAdmits = Int.admits(7)
const intDirectMiss = Int.admits("no")
const intDirectNarrow = match Int.narrow(9) {
    Some(n) => n
    None => 0
}
const boxCertified = match dynamicBoxOpt {
    Some(_) => true
    None => false
}
const concreteRefused = match uncertifiedOpt {
    Some(_) => true
    None => false
}

// Cold field formation forces the transitive constant dependency before
// ordinary constant evaluation, including union construction and admission.
const CarrierKey: Symbol = if admitsStr { #accepted } else { #rejected }
class CarrierKeyRecord {
    _computed: { [CarrierKey]: Int }
    _direct: { [if Int.admits(7) { #direct } else { #wrong }]: Int }
}

// The later constant-annotation projection uses the same evaluator authority.
const LateRecord: { [if Int.admits(7) { #late } else { #wrong }]: Int } = { [#late]: 9 }
"#,
            ),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .unwrap()
        .snapshot;

    let errors = snap.all_diagnostics().filter(|d| d.severity == DiagnosticSeverity::Error).collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected errors: {errors:#?}");

    let main_module = snap
        .static_constants
        .iter()
        .find(|(id, _)| id.name() == "admitsStr")
        .map(|(id, _)| id.module().clone())
        .expect("static constants published");
    let reduced_ws = |name: &str| {
        let id = StaticConstantId::new(main_module.clone(), name);
        let product = snap.static_constant(&id).unwrap_or_else(|| panic!("missing constant `{name}`"));
        let StaticEvalOutcome::Reduced(value) = product.outcome else {
            panic!("`const {name}` did not reduce: {:?}\ndiagnostics: {:#?}", product.outcome, product.diagnostics);
        };
        render(&snap.static_values, value)
    };
    assert_eq!(reduced_ws("admitsStr"), "true");
    assert_eq!(reduced_ws("admitsBool"), "false");
    assert_eq!(reduced_ws("narrowedInt"), "42");
    assert_eq!(reduced_ws("narrowedMiss"), "0");
    assert_eq!(reduced_ws("carrierIsTestOf"), "true");
    assert_eq!(reduced_ws("intDirectAdmits"), "true");
    assert_eq!(reduced_ws("intDirectMiss"), "false");
    assert_eq!(reduced_ws("intDirectNarrow"), "9");
    assert_eq!(reduced_ws("boxCertified"), "true");
    assert_eq!(reduced_ws("concreteRefused"), "false");
    use telos_semantic::identity::{DeclarationId, DispatchSide, FieldId};
    use telos_semantic::types::store::TypeData;
    let owner = DeclarationId::new(main_module.clone(), "CarrierKeyRecord".into());
    for (field, key) in [("_computed", "accepted"), ("_direct", "direct")] {
        let id = FieldId::new(owner.clone(), field, DispatchSide::Instance);
        let signature = snap.field_signatures.get(&id).expect("checked field signature");
        let ty = signature.declared_type.to_knowledge().ty().expect("computed-key field type");
        let TypeData::Record(row) = snap.store.get(ty) else {
            panic!("expected Record");
        };
        assert_eq!(snap.store.record_row(*row).fields[0].key, telos_semantic::field_key::FieldKey::symbol(key));
    }
    let late = snap
        .static_constant(&StaticConstantId::new(main_module, "LateRecord"))
        .expect("late computed-key constant");
    assert!(late.is_successful(), "{late:#?}");
}

#[test]
fn bare_trait_constant_rejection_observes_trait_header_not_nominal_shell() {
    use telos_modules::{ModuleId, ModulePath, SourceId, SourceLocation, SourceRevision, SyntheticProjectIdAllocator, WorkspaceSourceBatchMutation};
    use telos_semantic::canonical_image::canonical_universe_formal_image;
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::{DeclarationId, WorkspaceId};
    use telos_semantic::session::SemanticWorkspaceSession;

    let image = canonical_universe_formal_image().expect("canonical Universe image");
    let module = ModuleId::synthetic(SyntheticProjectIdAllocator.allocate(), ModulePath::root());
    let source = SourceLocation {
        source_id: SourceId("trait-value-rejection.telos".into()),
        display_path: "/tmp/trait-value-rejection.telos".into(),
    };
    let mut session = SemanticWorkspaceSession::from_image(WorkspaceId::from_raw(29), image.clone());
    let publication = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlayForModule {
            module: module.clone(),
            source: source.clone(),
            text: Arc::from("trait Marker { id -> Int }\nconst bad = Marker\nconst good = 7\n"),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("invalid trait value must publish diagnostics rather than block the workspace");
    let marker = DeclarationId::new(module.clone(), "Marker".into());
    let bad = StaticConstantId::new(module.clone(), "bad");
    assert!(publication.snapshot.trait_headers.contains(&marker));
    assert!(publication.snapshot.declarations.get(&marker).is_none());
    let product = publication.snapshot.static_constant(&bad).expect("rejected constant product");
    assert!(product.value().is_none());
    assert!(
        product
            .diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::AnnotationUnsupported && d.message.contains("not a proper type value")),
        "{:#?}",
        product.diagnostics
    );
    let dependencies = session
        .db()
        .index()
        .dependencies_of(&QueryKey::StaticConstant(bad))
        .expect("recorded dependencies");
    assert!(dependencies.iter().any(|edge| edge.dependency == QueryKey::TraitHeader(marker.clone())));
    assert!(!dependencies.iter().any(|edge| edge.dependency == QueryKey::DeclarationShell(marker.clone())));
    let good = publication
        .snapshot
        .static_constant(&StaticConstantId::new(module.clone(), "good"))
        .expect("unrelated constant");
    assert_eq!(render(&publication.snapshot.static_values, good.value().unwrap()), "7");

    let repaired = session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlayForModule {
            module: module.clone(),
            source,
            text: Arc::from("trait Marker { id -> Int }\nconst bad = 42\nconst good = 7\n"),
            revision: SourceRevision(2),
            recovered_program: None,
        }])
        .expect("repair after invalid trait value");
    assert!(!repaired.snapshot.has_errors(), "{:#?}", repaired.snapshot.diagnostics);
    let product = repaired
        .snapshot
        .static_constant(&StaticConstantId::new(module, "bad"))
        .expect("repaired constant");
    assert_eq!(render(&repaired.snapshot.static_values, product.value().unwrap()), "42");
}

#[test]
fn static_bound_family_getter_authority_specializes_value_indexed_nested_data() {
    use telos_semantic::static_constant::getter::certified_static_getter_constants;
    let fixture = Fixture::new(
        r#"
const data Currency { USD EUR }
const data Amount<C: Currency>(_ minorUnits: Int)
const data Quote<C: Currency>(_ net: Amount<C>, _ tax: Amount<C>)
const quote = Quote<Currency::USD>(Amount<Currency::USD>(100), Amount<Currency::USD>(20))
const getter = &quote.tax
const alias = getter
"#,
    );
    fixture.assert_no_error_diagnostics();
    let proofs = certified_static_getter_constants(&fixture.module, &fixture.analysis.snapshot).expect("closed specialized getter authority");
    assert_eq!(proofs.len(), 2);
    assert_eq!(
        proofs[&StaticConstantId::new(fixture.module.clone(), "getter")],
        proofs[&StaticConstantId::new(fixture.module.clone(), "alias")]
    );
}

#[test]
fn tuple_shared_symbol_authority_reduces_exact_record_keys() {
    let fixture = Fixture::new(
        r#"
const exact = {[#move(_)]: 1, [#move(_,to)]: 2, [#[_]]: 3}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let product = snapshot.static_constant(&StaticConstantId::new(fixture.module.clone(), "exact")).unwrap();
    let StaticEvalOutcome::Reduced(value) = product.outcome else {
        panic!("expected static Record: {:?}", product.outcome)
    };
    let values = &snapshot.static_values;
    let StaticValueData::Record(id) = values.get(value).unwrap() else {
        panic!("expected Record")
    };
    let names = values
        .get_record(*id)
        .unwrap()
        .iter()
        .map(|field| field.key.as_symbol().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["[_]", "move(_)", "move(_,to)"]);
}

#[test]
fn attribute_family_static_getter_constructs_typed_policy_value() {
    let fixture = Fixture::new(
        r#"
const data Isolation { InProcess, VirtualMachine, Subprocess }
const data isolationPolicy(_ mode: Isolation)
impl isolationPolicy {
  const Self.inProcess -> isolationPolicy = isolationPolicy(Isolation::InProcess)
  const Self.subprocess -> isolationPolicy = isolationPolicy(Isolation::Subprocess)
}
const selected = isolationPolicy.subprocess
const direct = isolationPolicy(Isolation::Subprocess)
const other = isolationPolicy.inProcess
"#,
    );
    fixture.assert_no_error_diagnostics();
    assert_eq!(reduced(&fixture, "selected"), reduced(&fixture, "direct"));
    assert_ne!(reduced(&fixture, "selected"), reduced(&fixture, "other"));
    let lookup = |name| {
        let product = fixture
            .analysis
            .snapshot
            .static_constant(&StaticConstantId::new(fixture.module.clone(), name))
            .unwrap();
        match product.outcome {
            StaticEvalOutcome::Reduced(value) => value,
            ref other => panic!("{other:?}"),
        }
    };
    assert_eq!(lookup("selected"), lookup("direct"), "same canonical static value");
}

#[test]
fn static_if_let_without_else_and_trailing_semicolon_reduce_to_unit() {
    let fixture = Fixture::new(
        r#"
const ifLetMatchedUnit: Unit = if let (1, n) = (1, 88) { n * 2 }
const ifLetMissedUnit: Unit = if let (2, n) = (1, 88) { n * 2 }
const ifLetWithElseValue: Int = if let (1, n) = (1, 88) { n * 2 } else { 0 }
const trailingSemiUnit: Unit = { 1 + 2; }
const fn semiFn() -> Unit {
  1 + 2;
}
const semiFnResult: Unit = semiFn()
"#,
    );
    fixture.assert_no_error_diagnostics();
    let assert_unit = |name: &str| {
        let product = fixture
            .analysis
            .snapshot
            .static_constant(&StaticConstantId::new(fixture.module.clone(), name))
            .unwrap_or_else(|| panic!("missing constant `{name}`"));
        let StaticEvalOutcome::Reduced(value) = product.outcome else {
            panic!("`const {name}` did not reduce: {:?}", product.outcome);
        };
        assert!(
            matches!(fixture.analysis.snapshot.static_values.get(value), Ok(StaticValueData::Unit)),
            "`const {name}` expected Unit, got {:?}",
            fixture.analysis.snapshot.static_values.get(value)
        );
    };
    assert_unit("ifLetMatchedUnit");
    assert_unit("ifLetMissedUnit");
    assert_unit("trailingSemiUnit");
    assert_unit("semiFnResult");
    assert_eq!(reduced(&fixture, "ifLetWithElseValue"), "176");
}
