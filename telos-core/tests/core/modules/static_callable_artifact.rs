//! Source-denied package-chain proof for portable checked static callable bodies.

use super::modules_package_chain_support::{full_universe, package};
use std::path::Path;
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;
use telos_compiler_artifact::semantic::static_value::StaticValueV1;
use telos_compiler_artifact::semantic::type_store::{ArtifactTypeId, StaticArgumentV1, TypeV1};
use telos_compiler_artifact::semantic::world::{SemanticWorldV4, StaticConstantOutcomeV1};
use telos_core::modules::canonical_artifact::TeloscArtifactError;
use telos_core::modules::compile::ProgramCompileError;
use telos_core::modules::package_image::PackageCompilerImageError;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::BufferedOutput;
use telos_semantic::diagnostic::{DiagnosticCode, SemanticDiagnostic};

fn build_diagnostics(error: TeloscArtifactError) -> Vec<SemanticDiagnostic> {
    let diagnostics = match error {
        TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(ProgramCompileError::Semantic(diagnostics))) => diagnostics,
        other => panic!("expected source semantic diagnostics, got {other:?}"),
    };
    diagnostics.by_module.into_values().flatten().collect()
}

fn consumer(root: &Path, name: &str, expression: &str) -> std::path::PathBuf {
    let source = format!("from constprovider.api import Kernel\nconst answer: Int = {expression}\nSystem.print(answer)\n");
    package(root, name, &["constprovider"], &[(".telos", "expose .main\n"), ("main.telos", &source)])
}

fn copy_directory(source: &Path, destination: &Path) {
    std::fs::create_dir_all(destination).expect("create copied source directory");
    for entry in std::fs::read_dir(source).expect("read source directory") {
        let entry = entry.expect("read source directory entry");
        let source_path = entry.path();
        if entry.file_name() == ".DS_Store" {
            continue;
        }
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_directory(&source_path, &destination_path);
        } else {
            std::fs::copy(source_path, destination_path).expect("copy package source file");
        }
    }
}

fn semantic_world(bytes: &[u8], limits: &ValidationLimits) -> SemanticWorldV4 {
    let container = TeloscContainerView::parse(bytes, limits).expect("parse compiler artifact");
    let section = container.require_section(SectionKind::SemanticWorld).expect("artifact semantic world");
    SemanticWorldV4::decode(section, limits).expect("decode artifact semantic world")
}

fn nominal_name(world: &SemanticWorldV4, ty: ArtifactTypeId) -> &str {
    let entry = world.type_graph.types.get(ty.0 as usize).expect("type graph node exists");
    let TypeV1::Nominal { declaration } = &entry.form else {
        panic!("expected nominal type node, got {:?}", entry.form);
    };
    declaration.path.last().expect("nominal declaration path has a name")
}

fn assert_quantity_force_rational(world: &SemanticWorldV4, ty: ArtifactTypeId) {
    let entry = world.type_graph.types.get(ty.0 as usize).expect("quantity type graph node exists");
    let TypeV1::Applied { origin, arguments } = &entry.form else {
        panic!("expected applied Quantity type, got {:?}", entry.form);
    };
    assert_eq!(nominal_name(world, *origin), "Quantity");
    assert_eq!(arguments.len(), 2, "Quantity has kind and magnitude type arguments");
    let StaticArgumentV1::Term { term: kind } = &arguments[0] else {
        panic!("Quantity kind must be an exact type argument, got {:?}", arguments[0]);
    };
    let StaticArgumentV1::Term { term: magnitude } = &arguments[1] else {
        panic!("Quantity magnitude must be an exact type argument, got {:?}", arguments[1]);
    };
    assert_eq!(nominal_name(world, *kind), "Force");
    assert_eq!(nominal_name(world, *magnitude), "Rational");
}

fn assert_measure_weight_artifact(bytes: &[u8], limits: &ValidationLimits) {
    let world = semantic_world(bytes, limits);
    let weight = world
        .static_constants
        .iter()
        .find(|constant| constant.symbol.name.as_ref() == "weight")
        .expect("consumer artifact publishes its weight constant");
    let value = match &weight.outcome {
        StaticConstantOutcomeV1::Reduced { value } => value,
    };
    let weight_type = weight.result_type.expect("weight constant has a checked result type");
    assert_quantity_force_rational(&world, weight_type);
    let StaticValueV1::Data { id } = world.static_values.values.get(value.0 as usize).expect("weight value exists") else {
        panic!("weight must be a declared Quantity value");
    };
    let quantity = world.static_values.data_values.get(id.0 as usize).expect("weight Quantity data node exists");
    assert_eq!(quantity.result_type, weight_type, "the reduced Quantity value retains the checked result type");
    assert_eq!(quantity.owner.path.last().map(|part| part.as_ref()), Some("Quantity"));
    let magnitude_ref = quantity
        .components
        .iter()
        .find(|component| component.index == 1)
        .expect("Quantity magnitude component")
        .value;
    let StaticValueV1::Data { id: rational_id } = world.static_values.values.get(magnitude_ref.0 as usize).expect("weight magnitude exists") else {
        panic!("weight magnitude must be Rational data");
    };
    let rational = world.static_values.data_values.get(rational_id.0 as usize).expect("Rational data node exists");
    assert_eq!(rational.owner.path.last().map(|part| part.as_ref()), Some("Rational"));
    assert_eq!(nominal_name(&world, rational.result_type), "Rational");
    for (index, expected) in [(0, "15000"), (1, "1")] {
        let component = rational
            .components
            .iter()
            .find(|component| component.index == index)
            .unwrap_or_else(|| panic!("Rational component {index} exists"));
        let StaticValueV1::Int { decimal } = world.static_values.values.get(component.value.0 as usize).expect("Rational component exists") else {
            panic!("Rational component {index} must be Int");
        };
        assert_eq!(decimal.as_str(), expected, "Rational component {index}");
    }
}

fn assert_reduced_true(world: &SemanticWorldV4, name: &str) {
    let constant = world
        .static_constants
        .iter()
        .find(|constant| constant.symbol.name.as_ref() == name)
        .unwrap_or_else(|| panic!("consumer artifact publishes its {name} constant"));
    let StaticConstantOutcomeV1::Reduced { value } = &constant.outcome;
    assert!(
        matches!(world.static_values.values.get(value.0 as usize), Some(StaticValueV1::Bool { value: true })),
        "{name} must be the reduced static value true"
    );
}

fn assert_static_constants_reduced(world: &SemanticWorldV4, names: &[&str]) {
    for name in names {
        let constant = world
            .static_constants
            .iter()
            .find(|constant| constant.symbol.name.as_ref() == *name)
            .unwrap_or_else(|| panic!("consumer artifact publishes its {name} constant"));
        assert!(
            matches!(&constant.outcome, StaticConstantOutcomeV1::Reduced { .. }),
            "{name} must be reduced in the consumer artifact"
        );
    }
}

fn assert_version_core_artifact(world: &SemanticWorldV4) {
    let constant = world
        .static_constants
        .iter()
        .find(|constant| constant.symbol.name.as_ref() == "compiler")
        .expect("consumer artifact publishes its compiler constant");
    let value = match &constant.outcome {
        StaticConstantOutcomeV1::Reduced { value } => value,
    };
    let result_type = constant.result_type.expect("compiler constant retains its checked Version type");
    assert_eq!(nominal_name(world, result_type), "Version");
    let StaticValueV1::Data { id } = world.static_values.values.get(value.0 as usize).expect("compiler value exists") else {
        panic!("compiler must be a Version data value");
    };
    let version = world.static_values.data_values.get(id.0 as usize).expect("Version data node exists");
    assert_eq!(version.result_type, result_type, "the Version value retains the exact checked result type");
    assert_eq!(version.owner.path.last().map(|part| part.as_ref()), Some("Version"));
    for (index, expected) in [(0, "1"), (1, "8"), (2, "3")] {
        let component = version
            .components
            .iter()
            .find(|component| component.index == index)
            .unwrap_or_else(|| panic!("Version core field {index} exists"));
        let StaticValueV1::Int { decimal } = world
            .static_values
            .values
            .get(component.value.0 as usize)
            .expect("Version core field value exists")
        else {
            panic!("Version core field {index} must be Int");
        };
        assert_eq!(decimal.as_str(), expected, "Version core field {index}");
    }
}

fn contains_proof_predicate(op: &telos_compiler_artifact::semantic::operational::OperationalOpV1) -> bool {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1 as Op;
    match op {
        Op::ProofPredicate { .. } => true,
        Op::WriteLocal { value, .. }
        | Op::Unary { operand: value, .. }
        | Op::MemberProjection { target: value, .. }
        | Op::BoundFamily { receiver: value, .. }
        | Op::ComponentProjection { target: value, .. } => contains_proof_predicate(value),
        Op::Binary { left, right, .. } => contains_proof_predicate(left) || contains_proof_predicate(right),
        Op::StaticApplication { arguments, .. }
        | Op::StaticConstruction { arguments, .. }
        | Op::Sequence { elements: arguments, .. }
        | Op::Tuple { elements: arguments } => arguments.iter().any(contains_proof_predicate),
        Op::If {
            condition,
            then_branch,
            else_branch,
        } => contains_proof_predicate(condition) || contains_proof_predicate(then_branch) || else_branch.as_deref().is_some_and(contains_proof_predicate),
        Op::Block { statements, result, .. } => statements.iter().any(contains_proof_predicate) || result.as_deref().is_some_and(contains_proof_predicate),
        Op::Return { value } => value.as_deref().is_some_and(contains_proof_predicate),
        Op::Call { receiver, arguments, .. } => receiver.as_deref().is_some_and(contains_proof_predicate) || arguments.iter().any(contains_proof_predicate),
        Op::FamilyCall { family, arguments, .. } => contains_proof_predicate(family) || arguments.iter().any(contains_proof_predicate),
        Op::TypeMemberProjection { subject, arguments, .. } => contains_proof_predicate(subject) || arguments.iter().any(contains_proof_predicate),
        Op::While { condition, body } => contains_proof_predicate(condition) || contains_proof_predicate(body),
        Op::Match { scrutinee, arms } => contains_proof_predicate(scrutinee) || arms.iter().any(|arm| contains_proof_predicate(&arm.body)),
        Op::Constant { .. }
        | Op::ReadParameter { .. }
        | Op::ReadLocal { .. }
        | Op::TypeForm { .. }
        | Op::ReadStaticConstant { .. }
        | Op::ReadReceiver
        | Op::Break
        | Op::Continue
        | Op::Raise => false,
    }
}

#[test]
fn imported_generic_runtime_call_preserves_owner_and_method_evidence_slots() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "evidenceprovider",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            (
                "api.telos",
                r#"
trait Kind { name -> String }
trait Like { expression -> Expr }
data Expr(_ symbol: String)
data SampleKind()
data LinearUnit<K>(_ kind: K, _ expression: Expr)
where K |= Kind
data Argument(_ expression: Expr)
impl Kind for SampleKind { name -> String { "SampleKind" } }
impl Like for Argument { expression -> Expr { self.expression } }
impl<K> LinearUnit<K>
  where K |= Kind
{
  forward<T>(_ other: T) -> Expr
    where T |= Like
  { other.expression }

  *<U>(_ other: U) -> Expr
    where U |= Like
  { self.forward(other) }
}
export Kind, Like, Expr, SampleKind, LinearUnit, Argument
"#,
            ),
            ("main.telos", ""),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("provider compiles its generic body and evidence slots");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources");
    let consumer = package(
        &root,
        "evidenceconsumer",
        &["evidenceprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from evidenceprovider.api import Expr, SampleKind, LinearUnit, Argument\nlet result = (LinearUnit<SampleKind>(SampleKind(), Expr(\"unit\")) * Argument(Expr(\"argument\"))).symbol\nSystem.print(result)\n",
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer constructs evidence from the imported generic contracts");
    std::fs::remove_dir_all(consumer.join("src")).expect("remove consumer sources");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free generic package chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded
        .install_into(&mut vm)
        .expect("imported generic method uses the matching caller and body slots");
    assert_eq!(captured.bytes(), b"argument\n");
}

#[test]
fn const_entry_executes_reachable_private_helper_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "constprovider",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            (
                "api.telos",
                r#"
const data Pair(_ left: Int, _ right: Int)
impl Pair {
  const total -> Int { left + self.right }
}

class Kernel {
  const Self.entry(_ value: Int) -> Int { Kernel.ordinary(Kernel.hidden(value)) }
  private Self.hidden(_ value: Int) -> Int {
    if (value <=> 0) === Ordering::Less { return 0 }
    let input: Option<Int> = Option::Some(value)
    match input {
      Option::Some(item) => Pair(item, item).total
      Option::None => 0
    }
  }
  Self.ordinary(_ value: Int) -> Int { value + 1 }
}

let runtimeValue = 7
export Kernel, runtimeValue
"#,
            ),
            ("main.telos", ""),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("provider publishes its const entry and reachable helper");

    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources before consumer compilation");
    assert!(!provider.join("src/api.telos").exists(), "consumer compilation has no provider source");

    let consumer_root = package(
        &root,
        "constconsumer",
        &["constprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from constprovider.api import Kernel
const answer: Int = Kernel.entry(21)
const order: Ordering = 21 <=> 0
if not (Kernel.entry(21) === answer) { throw Error("static and runtime Kernel.entry disagree") }
if not (order === Ordering::Greater) { throw Error("materialized comparison and Ordering case disagree") }
System.print(answer)
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer_root, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer executes the public const entry from provider artifact bodies");
    std::fs::remove_dir_all(consumer_root.join("src")).expect("remove consumer sources before loading");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free consumer over source-free provider");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free static-callable package chain");
    assert_eq!(
        captured.bytes(),
        b"43\n",
        "the imported helpers construct and match Option and evaluate both Pair component projections"
    );

    let private_consumer = consumer(&root, "privateconsumer", "Kernel.hidden(21)");
    let private_error = build_full_package_telosc(&private_consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect_err("a reachable helper stays private at the package boundary");
    let private_diagnostics = build_diagnostics(private_error);
    assert!(
        private_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "the helper must remain inaccessible to consumers: {:?}",
        private_diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code.as_str(), diagnostic.message.as_str()))
            .collect::<Vec<_>>()
    );

    let nonconst_consumer = consumer(&root, "nonconstconsumer", "Kernel.ordinary(41)");
    let nonconst_error = build_full_package_telosc(&nonconst_consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect_err("foreign public non-const call in a const initializer is rejected");
    let nonconst_diagnostics = build_diagnostics(nonconst_error);
    let nonconst_codes: Vec<_> = nonconst_diagnostics.iter().map(|diagnostic| diagnostic.code.as_str()).collect();
    assert_eq!(
        nonconst_codes,
        vec![DiagnosticCode::StaticCalleeNotConst.as_str()],
        "the cross-package const boundary must report only static.callee-not-const"
    );

    let runtime_consumer = package(
        &root,
        "runtimevalueconsumer",
        &["constprovider"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from constprovider.api import runtimeValue\nconst answer: Int = runtimeValue\n"),
        ],
    );
    let runtime_error = build_full_package_telosc(&runtime_consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect_err("a source-denied imported runtime value is rejected in a static initializer");
    let runtime_diagnostics = build_diagnostics(runtime_error);
    assert!(
        runtime_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::TypeOnlyRuntimeValue),
        "the imported runtime binding must retain its phase and report TypeOnlyRuntimeValue: {:?}",
        runtime_diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code.as_str(), diagnostic.message.as_str()))
            .collect::<Vec<_>>()
    );
    assert!(
        !runtime_diagnostics.iter().any(|diagnostic| diagnostic.code == DiagnosticCode::NameUnresolved),
        "the source-free runtime binding must not degrade to an unresolved name: {:?}",
        runtime_diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code.as_str(), diagnostic.message.as_str()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn open_proof_resolver_specializes_from_source_denied_provider_artifact() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "proofprovider",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            (
                "api.telos",
                r#"
trait ProductLaw<Rhs: Type> { type Output }
impl ProductLaw<String> for Int { type Output = Bool }

type Product<A: Type, B: Type>: Type {
  if Conforms<A, ProductLaw<B>> {
    return (<A as ProductLaw<B>>::Output)
  }
  throw Error("MissingProductLaw")
}

export ProductLaw, Product
"#,
            ),
            ("main.telos", ""),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("provider publishes its open static resolver");
    let provider_world = semantic_world(&provider_artifact.bytes, &limits);
    let product = provider_world
        .static_definitions
        .iter()
        .find(|definition| definition.id.path.last().is_some_and(|part| part.as_ref() == "Product"))
        .expect("provider artifact retains Product's canonical static definition");
    assert_eq!(
        product.signature.parameters.len(),
        2,
        "provider publishes Product as an open two-parameter resolver"
    );
    assert!(
        contains_proof_predicate(&product.canonical_program.root),
        "provider's portable resolver program must retain its conformance proof goal"
    );

    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source before consumer compilation");
    assert!(!provider.join("src").exists(), "consumer compilation has no provider source tree");

    let consumer_source = r#"
from proofprovider.api import Product

const answer: Product<Int, String> = true
System.print(answer)
"#;
    let consumer = package(
        &root,
        "proofconsumer",
        &["proofprovider"],
        &[(".telos", "expose .main\n"), ("main.telos", consumer_source)],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer specializes the provider's open proof goal and associated projection from artifact data");
    let consumer_world = semantic_world(&consumer_artifact.bytes, &limits);
    let answer = consumer_world
        .static_constants
        .iter()
        .find(|constant| constant.symbol.name.as_ref() == "answer")
        .expect("consumer artifact publishes its checked answer constant");
    let answer_type = answer.result_type.expect("answer retains its checked result type");
    assert_eq!(
        nominal_name(&consumer_world, answer_type),
        "Bool",
        "Product<Int, String> resolves through the imported law projection"
    );

    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source before loading");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free consumer over source-free resolver provider");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free proof-resolver package chain");
    assert_eq!(captured.bytes(), b"true\n", "the specialized Bool result is available without provider source");
}

#[test]
fn measure_static_algebra_reduces_from_source_denied_provider_artifact() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(&root, "measure", &[], &[(".telos", "expose .main\n"), ("main.telos", "")]);
    let measure_source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/measure/src");
    copy_directory(&measure_source, &provider.join("src"));
    let provider_artifact =
        build_full_package_telosc(&provider, &universe, &[], &limits).expect("build a full measure package artifact from the copied provider source");

    std::fs::remove_dir_all(provider.join("src")).expect("remove copied measure sources before consumer compilation");
    assert!(!provider.join("src").exists(), "consumer compilation has no measure source tree");

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/measure/tests/projects/static-algebra/src/main.telos");
    let source = std::fs::read_to_string(fixture).expect("read canonical static-algebra consumer fixture");
    let consumer_root = package(
        &root,
        "measurealgebraconsumer",
        &["measure"],
        &[(".telos", "expose .main\n"), ("main.telos", &source)],
    );
    let consumer_artifact = build_full_package_telosc(&consumer_root, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer statically reduces measure algebra using only the measure artifact");
    assert_measure_weight_artifact(&consumer_artifact.bytes, &limits);
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(
        &world,
        &[
            "distance",
            "distanceInKm",
            "thermal",
            "thermalInDeltaC",
            "weightInNewtons",
            "measuredDistance",
            "measuredDistanceInMeters",
            "measuredTemperature",
            "measuredTemperatureInKelvin",
        ],
    );

    std::fs::remove_dir_all(consumer_root.join("src")).expect("remove consumer sources before loading");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free consumer over source-free measure provider");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free measure static-callable package chain");
    assert_eq!(
        captured.bytes(),
        b"15000\n180\n10\n15000\n5000\n5863/20\n",
        "Measure initializes before the artifact-only consumer prints its static observations"
    );
}

#[test]
fn semver_static_consumer_reduces_from_source_denied_provider_artifact() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(&root, "semver", &[], &[(".telos", "expose .main\n"), ("main.telos", "")]);
    let semver_source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/semver/src");
    copy_directory(&semver_source, &provider.join("src"));
    let provider_artifact =
        build_full_package_telosc(&provider, &universe, &[], &limits).expect("build a full semver package artifact from the copied provider source");

    std::fs::remove_dir_all(provider.join("src")).expect("remove copied semver sources before consumer compilation");
    assert!(!provider.join("src").exists(), "consumer compilation has no semver source tree");

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/semver/tests/projects/static-consumer/src/main.telos");
    let source = std::fs::read_to_string(fixture).expect("read canonical semver static-consumer fixture");
    let consumer_root = package(&root, "semverconsumer", &["semver"], &[(".telos", "expose .main\n"), ("main.telos", &source)]);
    let consumer_artifact = build_full_package_telosc(&consumer_root, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer statically evaluates semver code using only the provider artifact");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_reduced_true(&world, "accepted");
    assert_reduced_true(&world, "parsedAccepted");
    assert_version_core_artifact(&world);

    std::fs::remove_dir_all(consumer_root.join("src")).expect("remove consumer sources before loading");
    assert!(!consumer_root.join("src").exists(), "source-free loading has no consumer source tree");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free semver consumer over source-free provider");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free semver package chain");
    assert_eq!(
        captured.bytes(),
        b"1.8.3\n>=1.5.0 <2.0.0 [stable]\ntrue\n1.8.4-alpha.2+f39ca1\ntrue\ntrue\n",
        "source-free provider and consumer output matches the artifact-only semver program"
    );
}

#[test]
fn parse_kernel_static_consumer_reduces_from_source_denied_provider_artifact() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(&root, "parse_kernel", &[], &[(".telos", "expose .main\n"), ("main.telos", "")]);
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/parse-kernel/src");
    copy_directory(&source, &provider.join("src"));
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build parse kernel provider artifact");
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/parse-kernel/tests/projects/static-consumer/src/main.telos");
    let source = std::fs::read_to_string(fixture).expect("read static consumer fixture");
    let consumer = package(
        &root,
        "parseconsumer",
        &["parse_kernel"],
        &[(".telos", "expose .main\n"), ("main.telos", &source)],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("reduce scanner calls using only provider artifact");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(&world, &["staticScan"]);
    assert_reduced_true(&world, "staticOk");
    assert_reduced_true(&world, "staticHexOk");
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");

    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free consumer and provider");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free package chain");
    assert_eq!(captured.bytes(), b"true\n");
}

#[test]
fn imported_aggregate_capture_aliases_preserve_order_and_record_identity_without_sources() {
    use telos_compiler_artifact::semantic::aggregates::{DeclaredTypeStateV1, TypeTermV1};
    use telos_compiler_artifact::semantic::type_store::{FieldKeyV1, RowTailV1, TupleRemainderV1};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "aggregateprovider",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            ("api.telos", r#"
type Ordered<**Ps> = (id: Int, **Ps)
type Fields<**Fs> where Fs: RecordFields = { id: Int, **Fs }
type Forwarded<**Fs> where Fs: RecordFields = Fields<**Fs>
export Ordered, Fields, Forwarded
"#),
            ("main.telos", ""),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("provider publishes both aggregate capture domains");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources");
    assert!(!provider.join("src").exists());

    let consumer = package(
        &root,
        "aggregateconsumer",
        &["aggregateprovider"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", r#"
from aggregateprovider.api import Ordered, Fields, Forwarded

class OrderedZA {
    Self.identity(_ value: Ordered<**(z: Int, a: String)>) -> (id: Int, z: Int, a: String) { value }
}
class OrderedAZ {
    Self.identity(_ value: Ordered<**(a: String, z: Int)>) -> (id: Int, a: String, z: Int) { value }
}
class FieldsZA {
    Self.identity(_ value: Fields<**{ z: Int, a: String }>) -> { id: Int, a: String, z: Int } { value }
}
class FieldsAZ {
    Self.identity(_ value: Fields<**{ a: String, z: Int }>) -> { id: Int, z: Int, a: String } { value }
}
class ForwardedFields {
    Self.identity(_ value: Forwarded<**{ a: String, z: Int }>) -> { id: Int, z: Int, a: String } { value }
}
export OrderedZA, OrderedAZ, FieldsZA, FieldsAZ, ForwardedFields
System.print(42)
"#),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer applies both imported aliases without provider sources");

    // Inspect the actual consuming callable contracts, rather than merely
    // searching for an unrelated tuple or row in the shared type graph.
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    let parameter_type = |owner: &str| {
        let signature = world.callable_signatures.iter().find(|signature| {
            signature.owner.path.last().is_some_and(|name| name.as_ref() == owner)
                && signature.parameters.len() == 1
        }).unwrap_or_else(|| panic!("missing consuming signature for {owner}"));
        let DeclaredTypeStateV1::Known { term: TypeTermV1::Canonical { ty } } = &signature.parameters[0].declared_type.state else {
            panic!("consumer parameter must retain its checked canonical type");
        };
        *ty
    };
    let ordered_za = parameter_type("OrderedZA");
    let ordered_az = parameter_type("OrderedAZ");
    assert_ne!(ordered_za, ordered_az, "ordered capture preserves encounter order");
    for (ty, labels) in [(ordered_za, ["id", "z", "a"]), (ordered_az, ["id", "a", "z"])] {
        let TypeV1::Tuple { tuple } = &world.type_graph.types[ty.0 as usize].form else {
            panic!("ordered capture must materialize a tuple");
        };
        assert_eq!(tuple.elements.iter().map(|element| element.label.as_deref().expect("labeled element")).collect::<Vec<_>>(), labels);
        assert!(matches!(tuple.positionals, TupleRemainderV1::None));
        assert!(matches!(tuple.labeled, TupleRemainderV1::None));
        for element in &tuple.elements {
            assert_eq!(nominal_name(&world, element.ty), if element.label.as_deref() == Some("a") { "String" } else { "Int" });
        }
    }
    let fields_za = parameter_type("FieldsZA");
    let fields_az = parameter_type("FieldsAZ");
    assert_eq!(fields_za, fields_az, "record capture canonicalizes field order");
    assert_eq!(parameter_type("ForwardedFields"), fields_za, "imported row forwarding must preserve the exact canonical record");
    let TypeV1::Record { row } = &world.type_graph.types[fields_za.0 as usize].form else {
        panic!("record capture must materialize a record");
    };
    let row = &world.type_graph.rows[row.0 as usize];
    assert!(matches!(row.tail, RowTailV1::Closed));
    assert_eq!(row.fields.len(), 3);
    for (label, expected) in [("id", "Int"), ("a", "String"), ("z", "Int")] {
        let field = row.fields.iter().find(|field| matches!(&field.key, FieldKeyV1::Symbol { value } if value == label))
            .unwrap_or_else(|| panic!("missing record field {label}"));
        assert_eq!(nominal_name(&world, field.ty), expected);
    }

    std::fs::remove_dir_all(consumer.join("src")).expect("remove consumer sources");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free aggregate package chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("install source-free aggregate package chain");
    assert_eq!(captured.bytes(), b"42\n");
}

#[test]
fn component_references_preserve_identity_and_reduce_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "versions",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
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

export PlainVersion, ConstVersion
"#,
            ),
        ],
    );
    let provider_artifact =
        build_full_package_telosc(&provider, &universe, &[], &limits).expect("build provider package with component references");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources");

    let consumer = package(
        &root,
        "consumer",
        &["versions"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from versions.main import PlainVersion, ConstVersion

const cv = ConstVersion(1, minor: 2)
const directConst = (&cv.major).value + (&cv.minor).get()
const directGetter = cv.major + cv.minor
const helperConst = ConstVersion(4, minor: 5).sumRefs

let plain = PlainVersion(7, minor: 8)
let plainBound = &plain.major
let plainMinor = &plain.minor
let runtimeSum = plainBound.get() + plainMinor.value

System.print(directConst)
System.print(directGetter)
System.print(helperConst)
System.print(runtimeSum)
"#,
            ),
        ],
    );
    let consumer_artifact =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
            .expect("build consumer package using imported component references without provider sources");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(&world, &["directConst", "directGetter", "helperConst"]);

    std::fs::remove_dir_all(consumer.join("src")).expect("remove consumer sources");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-free component-reference package chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free component-reference package chain");
    assert_eq!(captured.bytes(), b"3\n3\n9\n15\n");
}
