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

fn assert_console_image(image: &telos_compiler_artifact::executable::image::ExecutableImageV1) {
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V49, PORTABLE_BYTECODE_ABI_V21};
    assert!(image.requires_executable_schema_v49());
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V49);
    assert_eq!(image.compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V21);
}

fn build_diagnostics(error: TeloscArtifactError) -> Vec<SemanticDiagnostic> {
    let diagnostics = match error {
        TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(ProgramCompileError::Semantic(diagnostics))) => diagnostics,
        other => panic!("expected source semantic diagnostics, got {other:?}"),
    };
    diagnostics.by_module.into_values().flatten().collect()
}

fn consumer(root: &Path, name: &str, expression: &str) -> std::path::PathBuf {
    let source = format!("from constprovider.api import Kernel\nconst answer: Int = {expression}\nprint(answer)\n");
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
        | Op::Membership { subject: value, .. }
        | Op::MemberProjection { target: value, .. }
        | Op::BoundFamily { receiver: value, .. }
        | Op::ComponentProjection { target: value, .. }
        | Op::DenoteTypeValue { inner: value, .. }
        | Op::ReifyKindedResult { inner: value } => contains_proof_predicate(value),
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
        | Op::TypeValue { .. }
        | Op::ReadStaticConstant { .. }
        | Op::ReadReceiver
        | Op::Break
        | Op::Continue
        | Op::VariantSlotRead { .. }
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
                "from evidenceprovider.api import Expr, SampleKind, LinearUnit, Argument\nlet result = (LinearUnit<SampleKind>(SampleKind(), Expr(\"unit\")) * Argument(Expr(\"argument\"))).symbol\nprint(result)\n",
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
fn reflected_const_callable_runs_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "reflectprovider",
        &[],
        &[
            (".telos", "expose .api\nexpose .main\n"),
            (
                "api.telos",
                r#"
const data Left(_ value: Int)
const data Right(_ value: Int)
impl Right {
  const +(from left: Left) -> Int { left.value + value }
}
class Kernel {
  const Self.combine(_ left: Left, _ right: Right) -> Int { left + right }
}
export Left, Right, Kernel
"#,
            ),
            ("main.telos", ""),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("provider publishes its static callable");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider source before consumer compilation");
    let consumer = package(
        &root,
        "reflectconsumer",
        &["reflectprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from reflectprovider.api import Left, Right, Kernel\nconst answer: Int = Kernel.combine(Left(2), Right(3))\nprint(answer)\n",
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer evaluates the source-denied callable");
    std::fs::remove_dir_all(consumer.join("src")).expect("remove consumer source before execution");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load the source-free package chain");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute the reduced constant");
    assert_eq!(captured.bytes(), b"5\n");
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
print(answer)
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
print(answer)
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
    // The package binary is an interactive CLI. Exercise the library with
    // deterministic initialization before the source-denied consumer runs.
    std::fs::write(
        provider.join("src/main.telos"),
        r#"
from .version import Version
from .requirement import Requirement

const compiler = Version.of(1, 8, 3)
const supported = Requirement.compatibleWith(Version.of(1, 5, 0))
const accepted = supported.matches(compiler)

print(compiler.toString)
print(supported.toString)
print(accepted)

const parsed = Version.parse("1.8.4-alpha.2+f39ca1")
const rendered = match parsed {
  Result::Ok(version) => version.toString
  Result::Error(_) => "invalid version"
}
print(rendered)
"#,
    )
    .expect("write static semver provider driver");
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
            (
                "api.telos",
                r#"
type Ordered<**Ps> = (id: Int, **Ps)
type Fields<**Fs> where Fs: RecordFields = { id: Int, **Fs }
type Forwarded<**Fs> where Fs: RecordFields = Fields<**Fs>
export Ordered, Fields, Forwarded
"#,
            ),
            ("main.telos", ""),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("provider publishes both aggregate capture domains");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources");
    assert!(!provider.join("src").exists());

    let consumer = package(
        &root,
        "aggregateconsumer",
        &["aggregateprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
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
print(42)
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("consumer applies both imported aliases without provider sources");

    // Inspect the actual consuming callable contracts, rather than merely
    // searching for an unrelated tuple or row in the shared type graph.
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    let parameter_type = |owner: &str| {
        let signature = world
            .callable_signatures
            .iter()
            .find(|signature| signature.owner.path.last().is_some_and(|name| name.as_ref() == owner) && signature.parameters.len() == 1)
            .unwrap_or_else(|| panic!("missing consuming signature for {owner}"));
        let DeclaredTypeStateV1::Known {
            term: TypeTermV1::Canonical { ty },
        } = &signature.parameters[0].declared_type.state
        else {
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
        assert_eq!(
            tuple
                .elements
                .iter()
                .map(|element| element.label.as_deref().expect("labeled element"))
                .collect::<Vec<_>>(),
            labels
        );
        assert!(matches!(tuple.positionals, TupleRemainderV1::None));
        assert!(matches!(tuple.labeled, TupleRemainderV1::None));
        for element in &tuple.elements {
            assert_eq!(
                nominal_name(&world, element.ty),
                if element.label.as_deref() == Some("a") { "String" } else { "Int" }
            );
        }
    }
    let fields_za = parameter_type("FieldsZA");
    let fields_az = parameter_type("FieldsAZ");
    assert_eq!(fields_za, fields_az, "record capture canonicalizes field order");
    assert_eq!(
        parameter_type("ForwardedFields"),
        fields_za,
        "imported row forwarding must preserve the exact canonical record"
    );
    let TypeV1::Record { row } = &world.type_graph.types[fields_za.0 as usize].form else {
        panic!("record capture must materialize a record");
    };
    let row = &world.type_graph.rows[row.0 as usize];
    assert!(matches!(row.tail, RowTailV1::Closed));
    assert_eq!(row.fields.len(), 3);
    for (label, expected) in [("id", "Int"), ("a", "String"), ("z", "Int")] {
        let field = row
            .fields
            .iter()
            .find(|field| matches!(&field.key, FieldKeyV1::Symbol { value } if value == label))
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
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build provider package with component references");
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

print(directConst)
print(directGetter)
print(helperConst)
print(runtimeSum)
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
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

#[test]
fn exact_case_slot_reads_execute_from_source_denied_provider() {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1;
    use telos_compiler_artifact::semantic::world::CallableAssociatedResolutionKindV1;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "secrets",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const data Secret {
    Item(_ value: Int, _secret: Int)
}
impl Secret::Item(_, secret: _) {
    const reveal -> Int = _secret
    const visible -> Int = _value
}
export Secret
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build provider with exact-case slot reads");
    let world = semantic_world(&provider_artifact.bytes, &limits);
    let reads = world
        .callable_analyses
        .iter()
        .flat_map(|analysis| &analysis.associated_resolutions)
        .filter_map(|resolution| match &resolution.kind {
            CallableAssociatedResolutionKindV1::VariantSlotRead { index, .. } => Some(*index),
            _ => None,
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(reads, [0, 1].into_iter().collect());
    assert!(
        world
            .static_callable_bodies
            .iter()
            .any(|body| matches!(body.program.root, OperationalOpV1::VariantSlotRead { index: 1, .. }))
    );
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider sources");

    let consumer = package(
        &root,
        "consumer",
        &["secrets"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from secrets.main import Secret
const item = Secret::Item(7, secret: 1000)
const hidden = item.reveal
const visible = item.visible
let runtime = Secret::Item(11, secret: 42)
print(hidden)
print(visible)
print(runtime.reveal)
print(runtime.visible)
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile against portable exact-case slot reads");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(&world, &["hidden", "visible"]);
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer sources");

    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied package chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied slot reads");
    assert_eq!(captured.bytes(), b"1000\n7\n42\n11\n");
}

#[test]
fn labeled_tuple_field_executes_from_source_denied_package() {
    use telos_compiler_artifact::semantic::world::{CallableAssociatedResolutionKindV1, CallableTupleAtSlotV1};
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "tuplefield",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
fn currency() -> String {
    let arguments = (7, currency: "USD")
    arguments.currency
}
print(currency())
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build package with labeled Tuple projection");
    let world = semantic_world(&artifact.bytes, &limits);
    assert!(
        world
            .callable_analyses
            .iter()
            .flat_map(|analysis| &analysis.associated_resolutions)
            .any(|resolution| matches!(
                &resolution.kind,
                CallableAssociatedResolutionKindV1::TupleProjection {
                    named: true, key, slot: CallableTupleAtSlotV1::Labeled { index: 0 }, ..
                } if key == "currency"
            )),
        "portable callable analysis must retain the labeled slot"
    );
    std::fs::remove_dir_all(provider.join("src")).expect("deny package sources");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load package without sources");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied Tuple projection");
    assert_eq!(captured.bytes(), b"USD\n");
}

#[test]
fn nominal_product_patterns_execute_from_source_denied_provider() {
    use telos_compiler_artifact::semantic::world::CallablePatternV1;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "accounts",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const data Account { _credential: Int, id: Int, tag: Char }
impl Account {
    const Self.read(_ account: Account) -> Int {
        match account {
            {tag: 'x', id} => id
            {tag: _, id: _} => 0
        }
    }
}
export Account
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build provider with nominal product patterns");
    let mut world = semantic_world(&provider_artifact.bytes, &limits);
    let product = world
        .callable_analyses
        .iter_mut()
        .flat_map(|analysis| &mut analysis.match_resolutions)
        .flat_map(|resolution| &mut resolution.arms)
        .find_map(|arm| match &mut arm.pattern {
            CallablePatternV1::Product { fields, .. } => Some(fields),
            _ => None,
        })
        .expect("portable Product pattern");
    assert_eq!(product.iter().map(|field| field.component).collect::<Vec<_>>(), vec![2, 1]);
    // Replacing a visible component with slot-only state must fail validation.
    product[0].component = 0;
    assert!(world.validate(&limits).is_err());

    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");
    let consumer = package(
        &root,
        "consumer",
        &["accounts"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from accounts.main import Account
const result = Account.read(Account(credential: 1000, id: 7, tag: 'x'))
let runtime = Account(credential: 9000, id: 11, tag: 'x')
print(result)
print(Account.read(runtime))
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile consumer using source-denied Product patterns");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(&world, &["result"]);
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied product chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute portable Product patterns");
    assert_eq!(captured.bytes(), b"7\n11\n");
}

fn contains_membership(op: &telos_compiler_artifact::semantic::operational::OperationalOpV1) -> bool {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1 as Op;
    match op {
        Op::Membership { .. } => true,
        Op::Block { statements, result, .. } => statements.iter().any(contains_membership) || result.as_deref().is_some_and(contains_membership),
        Op::Return { value } => value.as_deref().is_some_and(contains_membership),
        Op::If {
            condition,
            then_branch,
            else_branch,
        } => contains_membership(condition) || contains_membership(then_branch) || else_branch.as_deref().is_some_and(contains_membership),
        _ => false,
    }
}

#[test]
fn portable_static_membership_executes_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "membershipprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
type Classify<V: Int | String>: Bool { V is Int }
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
export Classify, Kernel
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish checked static membership");
    let provider_world = semantic_world(&provider_artifact.bytes, &limits);
    assert!(provider_world.static_callable_bodies.iter().any(|body| contains_membership(&body.program.root)));
    assert!(
        provider_world
            .static_definitions
            .iter()
            .any(|definition| contains_membership(&definition.canonical_program.root))
    );
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");

    let consumer = package(
        &root,
        "membershipconsumer",
        &["membershipprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from membershipprovider.main import Classify, Kernel
const first = Classify<41>
const second = Classify<"text">
const hit = Kernel.member(41)
const miss = Kernel.member("text")
const negatedHit = Kernel.nonmember(41)
const negatedMiss = Kernel.nonmember("text")
const once = Kernel.once(41)
print(first)
print(second)
print(hit)
print(miss)
print(negatedHit)
print(negatedMiss)
print(once)
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile against source-denied membership provider");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(&world, &["first", "second", "hit", "miss", "negatedHit", "negatedMiss", "once"]);
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied membership chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute membership results");
    assert_eq!(captured.bytes(), b"true\nfalse\ntrue\nfalse\nfalse\ntrue\ntrue\n");
}

#[test]
fn runtime_test_carriers_and_runtime_is_execute_from_source_denied_provider() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::semantic::world::CallableTypeTestClassificationV1;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "carrierprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type, SubtypeOf, TestOf, Meta

base class Animal {
    speak -> Int { 1 }
}

class Dog() is Animal {
    speak -> Int { 2 }
}

class Cat() is Animal {
    speak -> Int { 3 }
}

class CarrierOps {
    Self.check<B: Type>(_ value: Any, against target: TestOf<B>) -> Bool {
        value is target
    }

    Self.checkNot<B: Type>(_ value: Any, against target: TestOf<B>) -> Bool {
        value is not target
    }

    Self.admitAndAdmits<B: Type>(_ candidate: SubtypeOf<B>, _ value: Any) -> Bool {
        if let Some(tt) = candidate.asTest {
            return tt.admits(value)
        }
        false
    }

    Self.admitAndNarrow<B: Type>(_ candidate: SubtypeOf<B>, _ value: Any) -> Option<B> {
        if let Some(tt) = candidate.asTest {
            return tt.narrow(value)
        }
        None
    }

    Self.fromPlainType(_ candidate: Type, _ value: Any) -> Bool {
        if let Some(tt) = candidate.asTest {
            return value is tt
        }
        false
    }

    Self.fromMeta(_ meta: Meta<Animal>, _ value: Any) -> (Bool, Bool, Option<Animal>) {
        (value is meta, meta.admits(value), meta.narrow(value))
    }

    Self.positiveRefine(_ value: Animal | String, _ target: TestOf<Animal>) -> Int {
        if value is target {
            let animal: Animal = value
            return animal.speak
        }
        0
    }

    Self.negatedElseRefine(_ value: Animal | String, _ target: TestOf<Animal>) -> Int {
        if value is not target {
            return 0
        } else {
            let animal: Animal = value
            return animal.speak
        }
    }

    Self.subjectEvaluatedOnce(_ target: TestOf<Animal>) -> (Bool, Int) {
        let mut count = 0
        let hit = {
            count = count + 1
            Dog()
        } is target
        (hit, count)
    }
}

export Animal, Dog, Cat, CarrierOps
"#,
            ),
        ],
    );

    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build carrier provider artifact");

    // Verify V37 semantic world carries RuntimeCarrier evidence.
    let provider_world = semantic_world(&provider_artifact.bytes, &limits);
    assert!(
        provider_world.callable_analyses.iter().any(|analysis| {
            analysis
                .type_tests
                .iter()
                .any(|test| matches!(test.classification, CallableTypeTestClassificationV1::RuntimeCarrier { .. }))
        }),
        "provider semantic world must persist V37 RuntimeCarrier type-test evidence"
    );

    // The provider combines carrier operations with runtime intrinsics.
    let container = TeloscContainerView::parse(&provider_artifact.bytes, &limits).expect("parse provider container");
    let exec_section = container.require_section(SectionKind::Executable).expect("provider executable section");
    let mut budget = AllocationBudget::new(64 * 1024 * 1024);
    let exec_image =
        ExecutableImageV1::decode(exec_section, &limits, &ExecutableImageLimitsV1::default(), &mut budget).expect("decode carrier executable image");
    assert_eq!(
        exec_image.compatibility.executable_schema,
        telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V37
    );
    assert_eq!(
        exec_image.compatibility.portable_bytecode_abi,
        telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V19
    );
    let all_ops: Vec<_> = exec_image.prototypes.iter().flat_map(|p| p.code.iter()).collect();
    assert!(all_ops.iter().any(|op| matches!(op, PortableInstructionV1::TypeTestRuntime { .. })));
    assert!(all_ops.iter().any(|op| matches!(op, PortableInstructionV1::RuntimeTestAsTest { .. })));
    assert!(all_ops.iter().any(|op| matches!(op, PortableInstructionV1::RuntimeTestAdmits { .. })));
    assert!(all_ops.iter().any(|op| matches!(op, PortableInstructionV1::RuntimeTestNarrow { .. })));

    // Deny provider source before compiling consumer.
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");

    let consumer = package(
        &root,
        "carrierconsumer",
        &["carrierprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type, SubtypeOf, TestOf, Meta
from carrierprovider.main import Animal, Dog, Cat, CarrierOps

let dog = Dog()
let cat = Cat()

// Actual denotation is Dog, upper bound is Animal: Cat must be rejected!
let dogSub: SubtypeOf<Animal> = Dog
let dogTestOpt: Option<TestOf<Dog>> = dogSub.asTest
let dogTest: TestOf<Animal> = match dogTestOpt {
    Some(tt) => tt
    None => throw Error("Dog must admit as TestOf<Animal>")
}

print(CarrierOps.check<Animal>(dog, against: dogTest))
print(CarrierOps.check<Animal>(cat, against: dogTest))
print(CarrierOps.checkNot<Animal>(dog, against: dogTest))
print(CarrierOps.checkNot<Animal>(cat, against: dogTest))

// SubtypeOf<B>.asTest + admits + narrow preserving exact object identity (===)
print(CarrierOps.admitAndAdmits<Animal>(dogSub, dog))
print(CarrierOps.admitAndAdmits<Animal>(dogSub, cat))
let narrowedDog = CarrierOps.admitAndNarrow<Animal>(dogSub, dog)
let narrowedSame = match narrowedDog {
    Some(found) => found === dog
    None => false
}
let narrowedCatNone = match CarrierOps.admitAndNarrow<Animal>(dogSub, cat) {
    Some(_) => false
    None => true
}
print(narrowedSame)
print(narrowedCatNone)

// Plain Type -> asTest -> runtime `is`
let plainDog: Type = Dog
print(CarrierOps.fromPlainType(plainDog, dog))
print(CarrierOps.fromPlainType(plainDog, cat))

// Meta<Animal> inherits admits, narrow, and works directly in `is`
let metaDog: Meta<Animal> = Dog
let (metaIsDog, metaAdmitsDog, metaNarrowDog) = CarrierOps.fromMeta(metaDog, dog)
let (metaIsCat, metaAdmitsCat, metaNarrowCat) = CarrierOps.fromMeta(metaDog, cat)
let metaNarrowSame = match metaNarrowDog {
    Some(found) => found === dog
    None => false
}
let metaNarrowCatNone = match metaNarrowCat {
    Some(_) => false
    None => true
}
print(metaIsDog)
print(metaAdmitsDog)
print(metaNarrowSame)
print(metaIsCat)
print(metaAdmitsCat)
print(metaNarrowCatNone)

// Positive-only flow refinement and negated-else refinement
print(CarrierOps.positiveRefine(dog, dogTest))
print(CarrierOps.positiveRefine(cat, dogTest))
print(CarrierOps.positiveRefine("text", dogTest))
print(CarrierOps.negatedElseRefine(dog, dogTest))
print(CarrierOps.negatedElseRefine(cat, dogTest))

// Exactly-once subject evaluation
let (onceHit, onceCount) = CarrierOps.subjectEvaluatedOnce(dogTest)
print(onceHit)
print(onceCount)
"#,
            ),
        ],
    );

    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile consumer against source-denied carrier provider");

    // Deny consumer source before loading and executing.
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied carrier chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute runtime carrier chain");
    let expected = concat!(
        "true\nfalse\nfalse\ntrue\n",
        "true\nfalse\ntrue\ntrue\n",
        "true\nfalse\n",
        "true\ntrue\ntrue\nfalse\nfalse\ntrue\n",
        "2\n0\n0\n2\n0\n",
        "true\n1\n",
    );
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), expected);
}

#[test]
fn runtime_carrier_negative_refinement_and_non_testable_targets_are_rejected() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    // 1. Negative branch of `value is target` (where target: TestOf<Animal>) MUST NOT refine away Animal!
    let neg_branch = package(
        &root,
        "negbranch",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import TestOf
base class Animal {}
class Probe {
    Self.unsoundNeg(_ value: Animal | String, _ target: TestOf<Animal>) -> String {
        if value is target {
            return "hit"
        } else {
            let s: String = value
            return s
        }
    }
}
"#,
            ),
        ],
    );
    let neg_err = build_full_package_telosc(&neg_branch, &universe, &[], &limits)
        .expect_err("negative branch of runtime TestOf<Animal> test must not refine away Animal");
    let neg_diags = build_diagnostics(neg_err);
    assert!(!neg_diags.is_empty(), "expected type mismatch error in negative branch");

    // 2. Ordinary `target.admits(value)` must NOT grant compiler-owned flow refinement!
    let admits_no_refine = package(
        &root,
        "admitsnorefine",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import TestOf
base class Animal {
    speak -> Int { 1 }
}
class Probe {
    Self.noRefine(_ value: Animal | String, _ target: TestOf<Animal>) -> Int {
        if target.admits(value) {
            let animal: Animal = value
            return animal.speak
        }
        0
    }
}
"#,
            ),
        ],
    );
    let admits_err =
        build_full_package_telosc(&admits_no_refine, &universe, &[], &limits).expect_err("target.admits(value) must not grant trusted flow refinement");
    let admits_diags = build_diagnostics(admits_err);
    assert!(!admits_diags.is_empty(), "expected missing member/type error without flow refinement");

    // 3. Plain Type and SubtypeOf<Animal> are not directly testable in `is` RHS!
    let untestable_rhs = package(
        &root,
        "untestablerhs",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type, SubtypeOf
base class Animal {}
class Probe {
    Self.plainType(_ value: Any, _ t: Type) -> Bool { value is t }
    Self.subtypeOnly(_ value: Any, _ s: SubtypeOf<Animal>) -> Bool { value is s }
}
"#,
            ),
        ],
    );
    let untestable_err =
        build_full_package_telosc(&untestable_rhs, &universe, &[], &limits).expect_err("plain Type and SubtypeOf<B> must be rejected as runtime `is` RHS");
    let untestable_diags = build_diagnostics(untestable_err);
    let invalid_count = untestable_diags.iter().filter(|d| d.code == DiagnosticCode::TypeTestInvalidTargetKind).count();
    assert_eq!(invalid_count, 2, "expected 2 TypeTestInvalidTargetKind diagnostics, got: {untestable_diags:#?}");
}

#[test]
fn runtime_selected_type_patterns_and_const_test_carriers_execute_across_source_denied_artifacts() {
    use telos_compiler_artifact::semantic::world::{CallablePatternV1, CallableTypeTestClassificationV1};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "patterncarrierprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type, SubtypeOf, TestOf
from universe.type.boundary import Dynamic

base class Animal {
    speak -> Int { 1 }
}

class Dog() is Animal {
    speak -> Int { 2 }
}

class Cat() is Animal {
    speak -> Int { 3 }
}

class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
    Self.marker -> Int { 99 }
    value -> T { _value }
}

class Pair<A, B> {
    init Self() {}
}

const MIXED_SUB: SubtypeOf<Int | String> = Int | String
const MIXED_TEST_OPT: Option<TestOf<Int | String>> = MIXED_SUB.asTest
const DYNAMIC_BOX_SUB: SubtypeOf<Any> = Box<Dynamic>
const DYNAMIC_BOX_OPT: Option<TestOf<Any>> = DYNAMIC_BOX_SUB.asTest
const DIRECT_BOX_SUB: SubtypeOf<Box<Dynamic>> = Box<Dynamic>
const DIRECT_BOX_OPT: Option<TestOf<Box<Dynamic>>> = DIRECT_BOX_SUB.asTest
const INT_TYPE: Type = Int

class PatternOps {
    Self.matchArm(_ value: Animal | String, _ target: TestOf<Animal>) -> Int {
        match value {
            a is target => a.speak
            _ => 0
        }
    }

    Self.selfShadow(_ value: Animal | String, _ target: TestOf<Animal>) -> Int {
        match value {
            target is target => target.speak
            _ => 0
        }
    }

    Self.ifLetCheck(_ value: Animal | String, _ target: TestOf<Animal>) -> Int {
        if let a is target = value {
            return a.speak
        }
        0
    }

    Self.whileLetCheck(_ first: Animal | String, _ second: Animal | String, _ target: TestOf<Animal>) -> Int {
        let mut step = 0
        let mut sum = 0
        while let chosen is target = {
            step = step + 1
            if step == 1 { first } else if step == 2 { second } else { "stop" }
        } {
            sum = sum + chosen.speak
        }
        sum
    }
}

export Animal, Dog, Cat, Box, Pair, MIXED_TEST_OPT, DYNAMIC_BOX_OPT, DIRECT_BOX_OPT, INT_TYPE, PatternOps
"#,
            ),
        ],
    );

    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build pattern and const carrier provider");

    // Verify V37 proof graph encodes RuntimeCarrier in pattern resolutions.
    let provider_world = semantic_world(&provider_artifact.bytes, &limits);
    for name in ["MIXED_TEST_OPT", "DYNAMIC_BOX_OPT", "DIRECT_BOX_OPT"] {
        let constant = provider_world
            .static_constants
            .iter()
            .find(|constant| constant.symbol.name.as_ref() == name)
            .expect("provider publishes exported carrier constant");
        let result = constant.result_type.expect("carrier constant result type");
        let TypeV1::Applied { origin, arguments } = &provider_world.type_graph.types[result.0 as usize].form else {
            panic!("{name}: expected applied Option result type");
        };
        assert_eq!(nominal_name(&provider_world, *origin), "Option");
        let [StaticArgumentV1::Term { term: carrier }] = arguments.as_slice() else {
            panic!("{name}: expected a single proper type argument");
        };
        let TypeV1::Applied { origin, .. } = &provider_world.type_graph.types[carrier.0 as usize].form else {
            panic!("{name}: expected applied TestOf result argument");
        };
        assert_eq!(nominal_name(&provider_world, *origin), "TestOf");
        let StaticConstantOutcomeV1::Reduced { value } = constant.outcome;
        let StaticValueV1::Variant { id } = &provider_world.static_values.values[value.0 as usize] else {
            panic!("{name}: expected Option variant");
        };
        let variant = &provider_world.static_values.variant_values[id.0 as usize];
        assert_eq!(variant.fields.len(), 1, "{name}: expected Some, got {:?}", variant.variant);
        assert!(
            matches!(
                provider_world.static_values.values[variant.fields[0].value.0 as usize],
                StaticValueV1::TestCarrier { .. }
            ),
            "{name}: expected a certified carrier, not a plain denotation"
        );
    }

    assert!(
        provider_world.callable_analyses.iter().any(|analysis| {
            analysis.match_resolutions.iter().any(|resolution| {
                resolution.arms.iter().any(|arm| {
                    matches!(
                        arm.pattern,
                        CallablePatternV1::TypeTest {
                            classification: Ok(CallableTypeTestClassificationV1::RuntimeCarrier { .. }),
                            ..
                        }
                    )
                })
            })
        }),
        "provider V37 semantic world must carry RuntimeCarrier in CallablePatternV1::TypeTest"
    );

    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");

    let consumer = package(
        &root,
        "patterncarrierconsumer",
        &["patterncarrierprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from patterncarrierprovider.main import Animal, Dog, Cat, Box, Pair, MIXED_TEST_OPT, DYNAMIC_BOX_OPT, DIRECT_BOX_OPT, INT_TYPE, PatternOps
from universe.type import Type, SubtypeOf, TestOf
from universe.type.boundary import Dynamic

let dog = Dog()
let cat = Cat()

let dogSub: SubtypeOf<Animal> = Dog
let dogTest = match dogSub.asTest {
    Some(t) => t
    None => throw Error("Dog must admit")
}
let animalSub: SubtypeOf<Animal> = Animal
let animalTest = match animalSub.asTest {
    Some(t) => t
    None => throw Error("Animal must admit")
}

print(PatternOps.matchArm(dog, dogTest))
print(PatternOps.matchArm(cat, dogTest))
print(PatternOps.matchArm("other", animalTest))

print(PatternOps.selfShadow(dog, dogTest))
print(PatternOps.selfShadow(cat, dogTest))

print(PatternOps.ifLetCheck(dog, dogTest))
print(PatternOps.ifLetCheck(cat, dogTest))

print(PatternOps.whileLetCheck(dog, dog, dogTest))
print(PatternOps.whileLetCheck(dog, cat, dogTest))

let mixedTest = match MIXED_TEST_OPT {
    Some(t) => t
    None => throw Error("const MIXED_TEST_OPT must admit")
}
print(mixedTest.admits(7))
print(mixedTest.admits("hi"))
print(mixedTest.admits(true))
print(7 is mixedTest)
class ConsumerProbe {
    Self.accept<T>(_ value: Any) -> Bool { value is T }
    Self.reify<T>() -> SubtypeOf<Box<T>> {
        let result: SubtypeOf<Box<T>> = Box<T>
        result
    }
    Self.matchMixed(_ value: Any, _ target: TestOf<Int | String>) -> Int {
        match value {
            n is target => 1
            _ => 0
        }
    }
}
print(ConsumerProbe.matchMixed(true, mixedTest))
print(match mixedTest.narrow("hi") {
    Some(s) => s == "hi"
    None => false
})

let boxTest = match DYNAMIC_BOX_OPT {
    Some(t) => t
    None => throw Error("const DYNAMIC_BOX_OPT must admit")
}
print(Box(1) is boxTest)
print(42 is boxTest)

let directTest = match DIRECT_BOX_OPT {
    Some(t) => t
    None => throw Error("const DIRECT_BOX_OPT must admit")
}
print(directTest.admits(Box(1)))
print(directTest.admits(42))
let directSub: SubtypeOf<Box<Dynamic>> = Box<Dynamic>
let liveTest = match directSub.asTest {
    Some(t) => t
    None => throw Error("direct applied bound must admit")
}
print(Box("text") is liveTest)
print(42 is liveTest)
print(match liveTest.narrow(Box(2)) {
    Some(_) => true
    None => false
})
print(match liveTest.narrow(42) {
    Some(_) => true
    None => false
})
let concrete: SubtypeOf<Box<Int>> = Box<Int>
let mixed: SubtypeOf<Pair<Int, Dynamic>> = Pair<Int, Dynamic>
let otherConcrete: SubtypeOf<Box<String>> = Box<String>
let fromTemplate = ConsumerProbe.reify<Int>()
let inferred = Box<Int>
let plain: Type = Box<String>
print(match inferred.asTest {
    Some(_) => false
    None => true
})
print(match plain.asTest {
    Some(_) => false
    None => true
})
print(match concrete.asTest {
    Some(_) => false
    None => true
})
print(match mixed.asTest {
    Some(_) => false
    None => true
})
print(ConsumerProbe.accept<Box<Int>>(Box<Int>(23)))
print(ConsumerProbe.accept<Box<Int>>(Box<String>("other")))
print(ConsumerProbe.accept<Box<Int>>(42))
print(ConsumerProbe.accept<List<Int>>(List<Int>()))
print(ConsumerProbe.accept<List<Int>>(List<String>()))
print(Box<Int>(23).value)
print(Box<Int>.marker)
print(INT_TYPE.admits(5))
print(INT_TYPE.admits("no"))
"#,
            ),
        ],
    );

    // Applied type values are not implicitly testable, and their precise
    // generic argument identity must participate in binding validation.
    let rejected = package(
        &root,
        "appliedcarrierrejected",
        &["patterncarrierprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from patterncarrierprovider.main import Box
from universe.type import SubtypeOf, TestOf
let incompatible: SubtypeOf<Box<Int>> = Box<String>
let uncertified: TestOf<Box<Int>> = Box<Int>
"#,
            ),
        ],
    );
    let error = build_full_package_telosc(&rejected, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect_err("wrong applied bound and implicit TestOf conversion must be rejected");
    let diagnostics = build_diagnostics(error);
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == DiagnosticCode::BindingInitializerMismatch)
            .count(),
        2,
        "expected both binding rejections: {diagnostics:#?}"
    );

    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile consumer against source-denied provider");
    let container = TeloscContainerView::parse(&consumer_artifact.bytes, &limits).unwrap();
    let mut budget = telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024);
    let image = telos_compiler_artifact::executable::image::ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .unwrap();
    assert_console_image(&image);
    assert!(image.requires_executable_schema_v23());
    assert!(image.prototypes.iter().flat_map(|proto| &proto.code).any(|op| matches!(
        op,
        telos_compiler_artifact::executable::instruction::PortableInstructionV1::ReifyTypeForm { .. }
    )));
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");

    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied consumer");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute patterns and const carriers");
    let expected = concat!(
        "2\n0\n0\n",
        "2\n0\n",
        "2\n0\n",
        "4\n2\n",
        "true\ntrue\nfalse\ntrue\n0\ntrue\n",
        "true\nfalse\n",
        "true\nfalse\ntrue\nfalse\ntrue\nfalse\n",
        "true\ntrue\ntrue\ntrue\ntrue\nfalse\nfalse\ntrue\nfalse\n23\n99\n",
        "true\nfalse\n",
    );
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), expected);

    // None alone would also be produced by an erased generic class object.
    // Inspect the actual source-denied global descriptors and their canonical
    // arguments to establish that ordinary value lowering preserved identity.
    use telos_core::heap::TypingPayload;
    use telos_core::typing::{RuntimeSemanticHandle, RuntimeStaticArgument, inspect};
    let concrete_name = vm.interner.find("concrete").unwrap();
    let module = vm
        .module_registry
        .iter()
        .find_map(|(_, record)| vm.heap.module(record.object).get(concrete_name).map(|_| record.object))
        .expect("consumer module");
    let descriptor = |name: &str| {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let object = vm.heap.as_typing_object(value.as_obj().unwrap()).expect("applied value is not a class");
        let TypingPayload::RuntimeDescriptor {
            handle: RuntimeSemanticHandle::Type(ty),
        } = object.payload
        else {
            panic!("expected VM-owned runtime type descriptor");
        };
        ty
    };
    let nominal_name = |ty| {
        let class = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, ty).unwrap();
        vm.typing_registry.declaration_for_nominal(class).unwrap().path.last().unwrap().as_ref()
    };
    for (name, origin, argument, dynamic_tail) in [
        ("concrete", "Box", "Int", false),
        ("otherConcrete", "Box", "String", false),
        ("mixed", "Pair", "Int", true),
        ("fromTemplate", "Box", "Int", false),
        ("inferred", "Box", "Int", false),
        ("plain", "Box", "String", false),
    ] {
        let ty = descriptor(name);
        assert_eq!(nominal_name(ty), origin);
        let args = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, ty).unwrap();
        let RuntimeStaticArgument::Term(first) = args[0] else {
            panic!("expected type argument");
        };
        assert_eq!(nominal_name(first), argument);
        assert_eq!(args.len(), if dynamic_tail { 2 } else { 1 });
        if dynamic_tail {
            assert_eq!(args[1], RuntimeStaticArgument::DynamicType);
        }
    }
}

#[test]
fn portable_static_type_values_execute_from_source_denied_provider() {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1 as Op;
    fn contains_type_value(op: &Op) -> bool {
        match op {
            Op::TypeValue { .. } => true,
            Op::Block { statements, result, .. } => statements.iter().any(contains_type_value) || result.as_deref().is_some_and(contains_type_value),
            Op::Return { value } => value.as_deref().is_some_and(contains_type_value),
            Op::Call { receiver, arguments, .. } => receiver.as_deref().is_some_and(contains_type_value) || arguments.iter().any(contains_type_value),
            Op::WriteLocal { value, .. } => contains_type_value(value),
            _ => false,
        }
    }
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "typevalueprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type, SubtypeOf, TestOf
from universe.type.boundary import Dynamic

class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}

class Kernel {
    const Self.scalar(_ value: Any) -> Bool { Int.admits(value) }
    const Self.choice() -> Type { Int | String }
    Self.ordinary(_ left: Int, _ right: Int) -> Int { left | right }
    Self.join(_ left: SubtypeOf<Any>, _ right: SubtypeOf<Any>) -> SubtypeOf<Any> { left | right }
    Self.check(_ target: SubtypeOf<Any>, _ value: Any) -> Bool {
        match target.asTest {
            Some(test) => test.admits(value)
            None => false
        }
    }
    const Self.wildcard() -> Option<TestOf<Any>> {
        let target: SubtypeOf<Any> = Box<Dynamic>
        target.asTest
    }
    const Self.precise() -> Option<TestOf<Any>> {
        let target: SubtypeOf<Any> = Box<Int>
        target.asTest
    }
}
export Kernel
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish checked type-value operations");
    let container = TeloscContainerView::parse(&provider_artifact.bytes, &limits).unwrap();
    let image = telos_compiler_artifact::executable::image::ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default(),
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, 24);
    assert_eq!(image.compatibility.portable_bytecode_abi, 14);
    assert!(image.requires_executable_schema_v24());
    let provider_world = semantic_world(&provider_artifact.bytes, &limits);
    assert!(provider_world.static_callable_bodies.iter().any(|body| contains_type_value(&body.program.root)));
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");
    let consumer = package(
        &root,
        "typevalueconsumer",
        &["typevalueprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from typevalueprovider.main import Kernel
from universe.type import Type, SubtypeOf
const hit = Kernel.scalar(7)
const miss = Kernel.scalar("wrong")
const choice = Kernel.choice()
const wildcard = match Kernel.wildcard() {
    Some(_) => true
    None => false
}
const precise = match Kernel.precise() {
    Some(_) => true
    None => false
}
print(hit)
print(miss)
print(wildcard)
print(precise)
let runtimeTarget = Kernel.join(Int, String)
print(Kernel.check(runtimeTarget, 41))
print(Kernel.check(runtimeTarget, "text"))
print(Kernel.check(runtimeTarget, false))
let nestedTarget = Kernel.join(runtimeTarget, Int)
print(Kernel.check(nestedTarget, "text"))
print(Kernel.check(nestedTarget, false))
print(Kernel.ordinary(3, 4))
"#,
            ),
        ],
    );
    let consumer_artifact =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits).expect("compile portable type-value consumer");
    let world = semantic_world(&consumer_artifact.bytes, &limits);
    assert_static_constants_reduced(&world, &["hit", "miss", "choice", "wildcard", "precise"]);
    let choice = world
        .static_constants
        .iter()
        .find(|constant| constant.symbol.name.as_ref() == "choice")
        .unwrap();
    let StaticConstantOutcomeV1::Reduced { value } = choice.outcome;
    let StaticValueV1::Type { ty } = world.static_values.values[value.0 as usize] else {
        panic!("expected plain type value");
    };
    let TypeV1::Union { ref members } = world.type_graph.types[ty.0 as usize].form else {
        panic!("expected normalized union");
    };
    let names = members
        .iter()
        .map(|member| nominal_name(&world, *member))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names, std::collections::BTreeSet::from(["Int", "String"]));
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied type-value chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute portable type-value constants");
    assert_eq!(captured.bytes(), b"true\nfalse\ntrue\nfalse\ntrue\ntrue\nfalse\ntrue\nfalse\n7\n");
}

#[test]
fn portable_static_definition_descriptor_values_execute_without_source() {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1 as Op;
    fn contains_value(op: &Op) -> bool {
        match op {
            Op::TypeValue { .. } | Op::ReifyKindedResult { .. } => true,
            Op::Block { statements, result, .. } => statements.iter().any(contains_value) || result.as_deref().is_some_and(contains_value),
            Op::WriteLocal { value, .. } | Op::Membership { subject: value, .. } => contains_value(value),
            Op::StaticApplication { arguments, .. } => arguments.iter().any(contains_value),
            Op::Binary { left, right, .. } => contains_value(left) || contains_value(right),
            Op::If {
                condition,
                then_branch,
                else_branch,
            } => contains_value(condition) || contains_value(then_branch) || else_branch.as_deref().is_some_and(contains_value),
            Op::Return { value } => value.as_deref().is_some_and(contains_value),
            _ => false,
        }
    }
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "definitionvalues",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import SubtypeOf
type Choose<B: Bool>: SubtypeOf<Any> {
    if B { Int } else { String }
}
type Local<N: Int>: SubtypeOf<Any> {
    let target: SubtypeOf<Any> = Int
    target
}
type AsKind<T: Type>: Type { T }
type Echo<V: SubtypeOf<Any>>: SubtypeOf<Any> = V
type Forward<N: Int>: SubtypeOf<Any> = Echo<Int>
type Generic<T: Type>: SubtypeOf<Any> { T }
type KindViaLocal<T: Type>: Type {
    let mut target: SubtypeOf<Any> = String
    target = Int
    if Equivalent<T, Bool> and target is SubtypeOf<Int> { return T }
    String
}
type KindViaDirect<T: Type>: Type {
    if Equivalent<T, Bool> {
        if Int is SubtypeOf<Int> { return T }
    }
    String
}
type KindViaEarlyReturn<T: Type>: Type {
    let mut target: SubtypeOf<Any> = String
    target = Int
    if target is SubtypeOf<Int> { return T }
    String
}
type KindViaJoin<T: Type>: Type {
    if Equivalent<T, Bool> { T } else { String }
}
type KindViaNestedJoin<T: Type>: Type {
    return if Equivalent<T, Bool> {
        if Int is SubtypeOf<Int> { T } else { Int }
    } else { String }
}
export Choose, Local, AsKind, Echo, Forward, Generic, KindViaLocal, KindViaDirect, KindViaEarlyReturn, KindViaJoin, KindViaNestedJoin
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish portable static definition descriptors");
    let world = semantic_world(&artifact.bytes, &limits);
    for name in [
        "Choose",
        "Local",
        "AsKind",
        "Echo",
        "Forward",
        "Generic",
        "KindViaLocal",
        "KindViaDirect",
        "KindViaEarlyReturn",
        "KindViaJoin",
        "KindViaNestedJoin",
    ] {
        let definition = world
            .static_definitions
            .iter()
            .find(|d| d.id.path.last().is_some_and(|part| part.as_ref() == name))
            .unwrap_or_else(|| panic!("missing portable definition {name}"));
        assert_eq!(
            contains_value(&definition.canonical_program.root),
            !matches!(name, "AsKind" | "Echo" | "KindViaJoin"),
            "{name}"
        );
    }
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let consumer = package(
        &root,
        "definitionconsumer",
        &["definitionvalues"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from definitionvalues.main import Choose, Local, AsKind, Echo, Forward, Generic, KindViaLocal, KindViaDirect, KindViaEarlyReturn, KindViaJoin, KindViaNestedJoin
const first = Choose<true>
const second = Choose<false>
const local = Local<0>
const echoed = Echo<String>
const forwarded = Forward<0>
const generic = Generic<String>
const answer: AsKind<Int> = 9
const mixed: KindViaLocal<Bool> = true
const direct: KindViaDirect<Bool> = true
const mixedElse: KindViaLocal<Int> = "fallback"
const early: KindViaEarlyReturn<Bool> = true
const joined: KindViaJoin<Bool> = true
const joinedElse: KindViaJoin<Int> = "other"
const nested: KindViaNestedJoin<Bool> = true
const firstTest = match first.asTest {
    Some(test) => test.admits(7)
    None => false
}
const secondTest = match second.asTest {
    Some(test) => test.admits("text")
    None => false
}
const localTest = match local.asTest {
    Some(test) => test.admits(false)
    None => true
}
print(firstTest)
print(secondTest)
print(localTest)
print(answer)
print(mixed)
print(direct)
print(mixedElse)
print(early)
print(joined)
print(joinedElse)
print(nested)
"#,
            ),
        ],
    );
    let consumed = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("evaluate imported static definition descriptors");
    let world = semantic_world(&consumed.bytes, &limits);
    assert_static_constants_reduced(
        &world,
        &[
            "first",
            "second",
            "local",
            "echoed",
            "forwarded",
            "generic",
            "answer",
            "mixed",
            "direct",
            "mixedElse",
            "early",
            "joined",
            "joinedElse",
            "nested",
            "firstTest",
            "secondTest",
            "localTest",
        ],
    );
    for (name, target) in [
        ("first", "Int"),
        ("second", "String"),
        ("local", "Int"),
        ("echoed", "String"),
        ("forwarded", "Int"),
        ("generic", "String"),
    ] {
        let constant = world.static_constants.iter().find(|c| c.symbol.name.as_ref() == name).unwrap();
        let StaticConstantOutcomeV1::Reduced { value } = constant.outcome;
        let StaticValueV1::Type { ty } = world.static_values.values[value.0 as usize] else {
            panic!("{name}: expected type descriptor");
        };
        assert_eq!(nominal_name(&world, ty), target);
    }
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&consumed.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"true\ntrue\nfalse\n9\ntrue\ntrue\nfallback\ntrue\ntrue\nother\ntrue\n");
}

#[test]
fn portable_static_definition_matching_executes_without_source() {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1 as Op;
    fn contains_match(op: &Op) -> bool {
        match op {
            Op::Match { .. } => true,
            Op::Block { statements, result, .. } => statements.iter().any(contains_match) || result.as_deref().is_some_and(contains_match),
            Op::If {
                condition,
                then_branch,
                else_branch,
            } => contains_match(condition) || contains_match(then_branch) || else_branch.as_deref().is_some_and(contains_match),
            Op::Return { value } => value.as_deref().is_some_and(contains_match),
            _ => false,
        }
    }
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "matchdefs",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import SubtypeOf

const data Flag {
    On
    Off
}

const data Choice {
    Number(_ value: Int)
    Missing
}

const data Pair {
    left: Int,
    right: Char
}

type SelectNumber<F: Flag>: Int {
    match F {
        Flag::On => 10
        Flag::Off => 20
    }
}

type SelectType<T: Type>: Type {
    let flag: Flag = if Equivalent<T, Int> { Flag::On } else { Flag::Off }
    match flag {
        Flag::On => T
        Flag::Off => String
    }
}

type SelectDescriptor<F: Flag>: SubtypeOf<Any> {
    match F {
        Flag::On => Int
        Flag::Off => String
    }
}

type Extract<V: Choice>: Int {
    match V {
        Choice::Number(value) => value
        Choice::Missing => 0
    }
}

type PairPick<P: Pair>: Int {
    match P {
        {left, right: 'x'} => left
        {left: _, right: _} => 0
    }
}

type ClassifyChar<C: Char>: Int {
    match C {
        'a' | 'b' => 1
        _ => 2
    }
}

type TypePat<V: Int | String>: Int {
    match V {
        n is Int => n
        _ => 99
    }
}

type NestedAndEarly<A: Flag, B: Flag>: Int {
    match A {
        Flag::On => {
            match B {
                Flag::On => { return 77 }
                Flag::Off => 33
            }
        }
        Flag::Off => 11
    }
}

const FLAG_ON = Flag::On
const FLAG_OFF = Flag::Off

type MatchCaller<F: Flag>: Int {
    match F {
        Flag::On => SelectNumber<FLAG_OFF>
        Flag::Off => SelectNumber<FLAG_ON>
    }
}

export Flag, Choice, Pair, SelectNumber, SelectType, SelectDescriptor, Extract, PairPick, ClassifyChar, TypePat, NestedAndEarly, MatchCaller
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish portable static definitions with match");
    let world = semantic_world(&artifact.bytes, &limits);
    for name in [
        "SelectNumber",
        "SelectType",
        "SelectDescriptor",
        "Extract",
        "PairPick",
        "ClassifyChar",
        "TypePat",
        "NestedAndEarly",
        "MatchCaller",
    ] {
        let definition = world
            .static_definitions
            .iter()
            .find(|d| d.id.path.last().is_some_and(|part| part.as_ref() == name))
            .unwrap_or_else(|| panic!("missing portable match definition {name}"));
        assert!(contains_match(&definition.canonical_program.root), "{name} should lower OperationalOpV1::Match");
        assert!(
            !definition.canonical_program.pattern_table.patterns.is_empty(),
            "{name} must publish owned pattern rows"
        );
    }

    std::fs::remove_dir_all(provider.join("src")).unwrap();

    let consumer = package(
        &root,
        "matchconsumer",
        &["matchdefs"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from matchdefs.main import Flag, Choice, Pair, SelectNumber, SelectType, SelectDescriptor, Extract, PairPick, ClassifyChar, TypePat, NestedAndEarly, MatchCaller

const fOn = Flag::On
const fOff = Flag::Off
const cNum = Choice::Number(42)
const cMiss = Choice::Missing
const pHit = Pair(left: 55, right: 'x')
const pMiss = Pair(left: 55, right: 'y')
const vInt: Int | String = 88
const vStr: Int | String = "hi"

const nTrue = SelectNumber<fOn>
const nFalse = SelectNumber<fOff>
const dTrue = SelectDescriptor<fOn>
const dFalse = SelectDescriptor<fOff>
const tTrue: SelectType<Int> = 123
const tFalse: SelectType<Bool> = "ok"
const exHit = Extract<cNum>
const exMiss = Extract<cMiss>
const pkHit = PairPick<pHit>
const pkMiss = PairPick<pMiss>
const chHit = ClassifyChar<'b'>
const chMiss = ClassifyChar<'z'>
const tpInt = TypePat<vInt>
const tpStr = TypePat<vStr>
const neEarly = NestedAndEarly<fOn, fOn>
const neInner = NestedAndEarly<fOn, fOff>
const neOuter = NestedAndEarly<fOff, fOn>
const bridged = MatchCaller<fOn>

const dTrueOk = match dTrue.asTest {
    Some(test) => test.admits(1)
    None => false
}
const dFalseOk = match dFalse.asTest {
    Some(test) => test.admits("s")
    None => false
}

print(nTrue)
print(nFalse)
print(dTrueOk)
print(dFalseOk)
print(tTrue)
print(tFalse)
print(exHit)
print(exMiss)
print(pkHit)
print(pkMiss)
print(chHit)
print(chMiss)
print(tpInt)
print(tpStr)
print(neEarly)
print(neInner)
print(neOuter)
print(bridged)
"#,
            ),
        ],
    );
    let consumed = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("evaluate imported static definition matches without provider source");
    let world = semantic_world(&consumed.bytes, &limits);
    assert_static_constants_reduced(
        &world,
        &[
            "nTrue", "nFalse", "dTrue", "dFalse", "tTrue", "tFalse", "exHit", "exMiss", "pkHit", "pkMiss", "chHit", "chMiss", "tpInt", "tpStr", "neEarly",
            "neInner", "neOuter", "bridged", "dTrueOk", "dFalseOk",
        ],
    );

    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&consumed.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load source-denied match package chain");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"10\n20\ntrue\ntrue\n123\nok\n42\n0\n55\n0\n1\n2\n88\n99\n77\n33\n11\n20\n");
}

fn contains_reify_kinded_result(op: &telos_compiler_artifact::semantic::operational::OperationalOpV1) -> bool {
    use telos_compiler_artifact::semantic::operational::OperationalOpV1 as Op;
    match op {
        Op::ReifyKindedResult { .. } => true,
        Op::WriteLocal { value, .. }
        | Op::Unary { operand: value, .. }
        | Op::Membership { subject: value, .. }
        | Op::MemberProjection { target: value, .. }
        | Op::BoundFamily { receiver: value, .. }
        | Op::DenoteTypeValue { inner: value, .. }
        | Op::ComponentProjection { target: value, .. } => contains_reify_kinded_result(value),
        Op::Binary { left, right, .. } => contains_reify_kinded_result(left) || contains_reify_kinded_result(right),
        Op::StaticApplication { arguments, .. }
        | Op::StaticConstruction { arguments, .. }
        | Op::Sequence { elements: arguments, .. }
        | Op::Tuple { elements: arguments } => arguments.iter().any(contains_reify_kinded_result),
        Op::If {
            condition,
            then_branch,
            else_branch,
        } => {
            contains_reify_kinded_result(condition)
                || contains_reify_kinded_result(then_branch)
                || else_branch.as_deref().is_some_and(contains_reify_kinded_result)
        }
        Op::Block { statements, result, .. } => {
            statements.iter().any(contains_reify_kinded_result) || result.as_deref().is_some_and(contains_reify_kinded_result)
        }
        Op::Return { value } => value.as_deref().is_some_and(contains_reify_kinded_result),
        Op::Call { receiver, arguments, .. } => {
            receiver.as_deref().is_some_and(contains_reify_kinded_result) || arguments.iter().any(contains_reify_kinded_result)
        }
        Op::FamilyCall { family, arguments, .. } => contains_reify_kinded_result(family) || arguments.iter().any(contains_reify_kinded_result),
        Op::TypeMemberProjection { subject, arguments, .. } => contains_reify_kinded_result(subject) || arguments.iter().any(contains_reify_kinded_result),
        Op::While { condition, body } => contains_reify_kinded_result(condition) || contains_reify_kinded_result(body),
        Op::Match { scrutinee, arms } => contains_reify_kinded_result(scrutinee) || arms.iter().any(|arm| contains_reify_kinded_result(&arm.body)),
        Op::Constant { .. }
        | Op::ReadParameter { .. }
        | Op::ReadLocal { .. }
        | Op::TypeForm { .. }
        | Op::TypeValue { .. }
        | Op::ReadStaticConstant { .. }
        | Op::ReadReceiver
        | Op::Break
        | Op::Continue
        | Op::Raise
        | Op::ProofPredicate { .. }
        | Op::VariantSlotRead { .. } => false,
    }
}

#[test]
fn portable_static_general_applications_and_value_annotations_execute_without_source() {
    let limits = telos_compiler_artifact::ValidationLimits::default();
    let dir = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, dir.path());
    let root = dir.path().join("packages");

    let provider = package(
        &root,
        "appdefs",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import SubtypeOf

type Twice<N: Int>: Int { N + N }
type Forward<N: Int>: Int { Twice<N + 1> }

type Select<B: Bool>: Type {
    if B { Int } else { String }
}

type Descriptor<B: Bool>: SubtypeOf<Any> {
    Select<B>
}

type SelectByMembership<V: Int | String>: Type {
    if V is Int { Int } else { String }
}

const FLAG: Bool = true

export Twice
export Forward
export Select
export Descriptor
export SelectByMembership
export FLAG
"#,
            ),
        ],
    );

    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build provider package with general static applications");
    let world = semantic_world(&artifact.bytes, &limits);
    let descriptor_def = world
        .static_definitions
        .iter()
        .find(|d| d.id.path.last().is_some_and(|part| part.as_ref() == "Descriptor"))
        .expect("missing Descriptor static definition");
    assert!(
        contains_reify_kinded_result(&descriptor_def.canonical_program.root),
        "Descriptor must lower OperationalOpV1::ReifyKindedResult"
    );

    std::fs::remove_dir_all(provider.join("src")).unwrap();

    let consumer = package(
        &root,
        "appconsumer",
        &["appdefs"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from appdefs.main import Forward, Select, Descriptor, SelectByMembership, FLAG

const fwd = Forward<5>
const dTrue = Descriptor<true>
const dFalse = Descriptor<false>
const number: Select<true> = 42
const text: Select<false> = "hello"
const fromConst: Select<FLAG> = 99
const memInt: SelectByMembership<7> = 11
const memStr: SelectByMembership<"a"> = "ok"

const dTrueInt = match dTrue.asTest {
    Some(test) => test.admits(1)
    None => false
}
const dTrueStr = match dTrue.asTest {
    Some(test) => test.admits("s")
    None => false
}
const dFalseStr = match dFalse.asTest {
    Some(test) => test.admits("s")
    None => false
}
const dFalseInt = match dFalse.asTest {
    Some(test) => test.admits(1)
    None => false
}

print(fwd)
print(dTrueInt)
print(dTrueStr)
print(dFalseStr)
print(dFalseInt)
print(number)
print(text)
print(fromConst)
print(memInt)
print(memStr)
"#,
            ),
        ],
    );

    let consumed = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("evaluate imported general static applications and value annotations without provider source");
    let world = semantic_world(&consumed.bytes, &limits);
    assert_static_constants_reduced(
        &world,
        &[
            "fwd",
            "dTrue",
            "dFalse",
            "number",
            "text",
            "fromConst",
            "memInt",
            "memStr",
            "dTrueInt",
            "dTrueStr",
            "dFalseStr",
            "dFalseInt",
        ],
    );

    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&consumed.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load source-denied general application package chain");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"12\ntrue\nfalse\ntrue\nfalse\n42\nhello\n99\n11\nok\n");
}

#[test]
fn portable_static_generic_callable_descriptor_specialization_without_source() {
    use telos_compiler_artifact::semantic::static_value::StaticValueV1;
    use telos_compiler_artifact::semantic::type_store::{StaticArgumentV1, TypeV1};

    let limits = telos_compiler_artifact::ValidationLimits::default();
    let dir = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, dir.path());
    let root = dir.path().join("packages");

    let provider = package(
        &root,
        "genprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import SubtypeOf

class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}

class Kernel {
    const Self.describe<T>() -> SubtypeOf<Any> {
        Box<T>
    }
}

class Inner {
    const Self.describe<U>() -> SubtypeOf<Any> {
        Box<U>
    }
}

class Outer {
    const Self.run<T>() -> SubtypeOf<Any> {
        Inner.describe<List<T>>()
    }

    const Self.isolated<T>() -> SubtypeOf<Any> {
        let ignored = Inner.describe<String>()
        Box<T>
    }
}

export Box
export Kernel
export Inner
export Outer
"#,
            ),
        ],
    );

    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build generic callable provider package");
    std::fs::remove_dir_all(provider.join("src")).unwrap();

    let consumer = package(
        &root,
        "genconsumer",
        &["genprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from genprovider.main import Box, Kernel, Outer
from universe.type import SubtypeOf

const boxInt: SubtypeOf<Any> = Kernel.describe<Int>()
const boxStr: SubtypeOf<Any> = Kernel.describe<String>()
const nestedListInt: SubtypeOf<Any> = Outer.run<Int>()
const isolatedInt: SubtypeOf<Any> = Outer.isolated<Int>()
const expectedBoxInt: SubtypeOf<Any> = Box<Int>
const expectedNested: SubtypeOf<Any> = Box<List<Int>>
const expectedBoxStr: SubtypeOf<Any> = Box<String>
"#,
            ),
        ],
    );

    let consumed = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("evaluate imported generic callable descriptors without provider source");
    let world = semantic_world(&consumed.bytes, &limits);
    assert_static_constants_reduced(
        &world,
        &[
            "boxInt",
            "boxStr",
            "nestedListInt",
            "isolatedInt",
            "expectedBoxInt",
            "expectedNested",
            "expectedBoxStr",
        ],
    );

    let const_type = |name: &str| -> u32 {
        let entry = world
            .static_constants
            .iter()
            .find(|c| c.symbol.name.as_ref() == name)
            .unwrap_or_else(|| panic!("missing static constant {name}"));
        let StaticConstantOutcomeV1::Reduced { value, .. } = &entry.outcome;
        match &world.static_values.values[value.0 as usize] {
            StaticValueV1::Type { ty } => ty.0,
            other => panic!("expected Type value for {name}, got {other:?}"),
        }
    };

    let box_int_ty = const_type("boxInt");
    let box_str_ty = const_type("boxStr");
    let nested_ty = const_type("nestedListInt");
    let isolated_ty = const_type("isolatedInt");
    let expected_box_int_ty = const_type("expectedBoxInt");
    let expected_nested_ty = const_type("expectedNested");
    let expected_box_str_ty = const_type("expectedBoxStr");

    assert_eq!(box_int_ty, expected_box_int_ty, "Kernel.describe<Int>() must retain exact Box<Int>");
    assert_eq!(box_str_ty, expected_box_str_ty, "Kernel.describe<String>() must retain exact Box<String>");
    assert_ne!(box_int_ty, box_str_ty, "Box<Int> and Box<String> must be distinct");
    assert_eq!(
        nested_ty, expected_nested_ty,
        "Outer.run<Int>() forwarding to Inner.describe<List<T>>() must retain exact Box<List<Int>>"
    );
    assert_eq!(
        isolated_ty, expected_box_int_ty,
        "Outer.isolated<Int>() must not leak Inner.describe<String>() into Box<T>"
    );

    // Also prove the underlying TypeV1 is genuinely Applied (not bare Nominal Box or open Parameter).
    match &world.type_graph.types[box_int_ty as usize].form {
        TypeV1::Applied { arguments, .. } => {
            assert_eq!(arguments.len(), 1);
            assert!(
                matches!(arguments[0], StaticArgumentV1::Term { term } if !matches!(world.type_graph.types[term.0 as usize].form, TypeV1::Parameter { .. })),
                "Box<Int> type argument must be concrete, not an unspecialized parameter"
            );
        }
        other => panic!("expected Applied type for Box<Int>, got {other:?}"),
    }
}

#[test]
fn portable_static_type_relations_execute_without_source() {
    let limits = ValidationLimits::default();
    let dir = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, dir.path());
    let root = dir.path().join("packages");

    let provider = package(
        &root,
        "relationprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type

base class Animal {}
class Dog is Animal {}
class Cat is Animal {}

type IsSub<A: Type, B: Type>: Bool { A.isSubtype(of: B) }
type IsEq<A: Type, B: Type>: Bool { A.isEquivalent(to: B) }
type FormEqual<A: Type, B: Type>: Bool { A == B }
type FormHash<A: Type>: Int { A.hash }
type Join<A: Type, B: Type>: Type { A | B }
type Meet<A: Type, B: Type>: Type { A & B }
type Select<A: Type, B: Type>: Type {
    let mut selected = A
    selected = B
    selected
}

export Animal
export Dog
export Cat
export IsSub
export IsEq
export FormEqual
export FormHash
export Join
export Meet
export Select
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build portable type-relation definitions");
    let provider_world = semantic_world(&artifact.bytes, &limits);
    for name in ["IsSub", "IsEq", "FormEqual", "FormHash", "Join", "Meet", "Select"] {
        assert!(
            provider_world
                .static_definitions
                .iter()
                .any(|definition| definition.id.path.last().is_some_and(|part| part.as_ref() == name)),
            "provider must publish the checked definition {name}",
        );
    }
    std::fs::remove_dir_all(provider.join("src")).unwrap();

    let consumer = package(
        &root,
        "relationconsumer",
        &["relationprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from relationprovider.main import Animal, Dog, Cat, IsSub, IsEq, FormEqual, FormHash, Join, Meet, Select
from universe.type import Any, Never

const child: Bool = IsSub<Dog, Animal>
const parent: Bool = IsSub<Animal, Dog>
const unrelated: Bool = IsSub<Dog, Cat>
const bottom: Bool = IsSub<Never, Dog>
const top: Bool = IsSub<Dog, Any>
const same: Bool = IsEq<List<Int>, List<Int>>
const different: Bool = IsEq<List<Int>, List<String>>
const unionOrder: Bool = IsEq<Dog | Cat, Cat | Dog>
const absorbed: Bool = IsEq<Dog | Animal, Animal>
const distinct: Bool = IsEq<Dog | Cat, Dog>
const formSame: Bool = FormEqual<Dog, Dog>
const formDifferent: Bool = FormEqual<Dog, Animal>
const formAbsorbed: Bool = FormEqual<Dog | Animal, Animal>
const dogHash: Int = FormHash<Dog>
const dogHashAgain: Int = FormHash<Dog>
const animalHash: Int = FormHash<Animal>
const absorbedHash: Int = FormHash<Dog | Animal>
const joined: Bool = IsEq<Join<Dog, Animal>, Animal>
const met: Bool = IsEq<Meet<Dog, Animal>, Dog>
const selected: Bool = IsEq<Select<Dog, Animal>, Animal>
const meetCommutative: Bool = FormEqual<Meet<Dog, Cat>, Meet<Cat, Dog>>

print(child)
print(parent)
print(unrelated)
print(bottom)
print(top)
print(same)
print(different)
print(unionOrder)
print(absorbed)
print(distinct)
print(formSame)
print(formDifferent)
print(formAbsorbed)
print(joined)
print(met)
print(selected)
print(meetCommutative)
print(dogHash == dogHashAgain)
print(animalHash == absorbedHash)
"#,
            ),
        ],
    );
    let consumed = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("evaluate type relations from source-denied provider");
    let world = semantic_world(&consumed.bytes, &limits);
    for (name, expected) in [
        ("child", true),
        ("parent", false),
        ("unrelated", false),
        ("bottom", true),
        ("top", true),
        ("same", true),
        ("different", false),
        ("unionOrder", true),
        ("absorbed", true),
        ("distinct", false),
        ("formSame", true),
        ("formDifferent", false),
        ("formAbsorbed", true),
        ("joined", true),
        ("met", true),
        ("selected", true),
        ("meetCommutative", true),
    ] {
        let constant = world
            .static_constants
            .iter()
            .find(|constant| constant.symbol.name.as_ref() == name)
            .unwrap_or_else(|| panic!("missing static relation result {name}"));
        let StaticConstantOutcomeV1::Reduced { value } = &constant.outcome;
        assert!(
            matches!(world.static_values.values.get(value.0 as usize),
                Some(StaticValueV1::Bool { value }) if *value == expected),
            "{name} must reduce to {expected}",
        );
    }

    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&consumed.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load source-denied type-relation package chain");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(
        captured.bytes(),
        b"true\nfalse\nfalse\ntrue\ntrue\ntrue\nfalse\ntrue\ntrue\nfalse\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n"
    );
}

#[test]
fn portable_runtime_type_relations_execute_without_source() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::{PortableInstructionV1, PortableRuntimeTypeOperationV1};
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V26, PORTABLE_BYTECODE_ABI_V16};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "runtimerelationprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type
base class Animal {}
class Dog is Animal {}
class Cat is Animal {}
class Kernel {
    Self.sub(_ left: Type, _ right: Type) -> Bool { left.isSubtype(of: right) }
    Self.eq(_ left: Type, _ right: Type) -> Bool { left.isEquivalent(to: right) }
    Self.formEq(_ left: Type, _ right: Type) -> Bool { left == right }
    Self.formHash(_ value: Type) -> Int { value.hash }
}
class Ordinary() {
    isSubtype(of other: Int) -> Bool { other == 7 }
}
export Animal
export Dog
export Cat
export Kernel
export Ordinary
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish runtime relation operations");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V26);
    assert_eq!(image.compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V16);
    for operation in [
        PortableRuntimeTypeOperationV1::Subtype,
        PortableRuntimeTypeOperationV1::Equivalent,
        PortableRuntimeTypeOperationV1::Equal,
        PortableRuntimeTypeOperationV1::Hash,
    ] {
        assert!(
            image
                .prototypes
                .iter()
                .flat_map(|p| &p.code)
                .any(|op| matches!(op, PortableInstructionV1::RuntimeTypeOp { operation: actual } if *actual == operation))
        );
    }
    std::fs::remove_dir_all(provider.join("src")).unwrap();

    let consumer = package(
        &root,
        "runtimerelationconsumer",
        &["runtimerelationprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from runtimerelationprovider.main import Animal, Dog, Cat, Kernel, Ordinary
from universe.type import Type, Any, Never
let dog: Type = Dog
let cat: Type = Cat
let animal: Type = Animal
let ints: Type = List<Int>
let strings: Type = List<String>
print(Kernel.sub(dog, animal))
print(Kernel.sub(animal, dog))
print(Kernel.sub(dog, cat))
print(Kernel.eq(dog, dog))
print(Kernel.eq(dog, animal))
print(Kernel.eq(ints, List<Int>))
print(Kernel.eq(ints, strings))
print(Kernel.eq(dog | cat, cat | dog))
print(Kernel.eq(dog | animal, animal))
print(Kernel.formEq(dog, dog))
print(Kernel.formEq(dog, animal))
print(Kernel.formEq(dog | animal, animal))
print(Kernel.formHash(dog) == Kernel.formHash(dog))
print(Kernel.formHash(dog | animal) == Kernel.formHash(animal))
let top: Type = Any
let bottom: Type = Never
print(Kernel.sub(bottom, dog))
print(Kernel.sub(dog, top))
print(Kernel.sub(top, dog))
print(Ordinary().isSubtype(of: 7))
print(Ordinary().isSubtype(of: 8))
"#,
            ),
        ],
    );
    let consumed = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("compile consumer with source-denied runtime relation provider");
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&consumed.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load source-denied V26 package chain");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(
        captured.bytes(),
        b"true\nfalse\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\ntrue\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\nfalse\ntrue\nfalse\n"
    );
}

#[test]
fn portable_runtime_type_form_identity_executes_without_source() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::{PortableInstructionV1, PortableRuntimeTypeOperationV1};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let package_dir = package(
        &root,
        "runtimeidentity",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import AnyForm, Type

let list: AnyForm = List
let option: AnyForm = Option
let listAgain: AnyForm = List
print(list == listAgain)
print(list == option)
print(list.hash == listAgain.hash)

base class Animal {}
class Dog is Animal {}
let dog: Type = Dog
let animal: Type = Animal
let absorbed: Type = dog | animal
print(absorbed == animal)
print(absorbed.hash == animal.hash)
"#,
            ),
        ],
    );

    let artifact = build_full_package_telosc(&package_dir, &universe, &[], &limits).expect("publish runtime TypeForm identity operations");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    assert_console_image(&image);
    assert!(image.requires_executable_schema_v26());
    for operation in [PortableRuntimeTypeOperationV1::Equal, PortableRuntimeTypeOperationV1::Hash] {
        assert!(
            image.prototypes.iter().flat_map(|prototype| &prototype.code).any(|instruction| matches!(
                instruction,
                PortableInstructionV1::RuntimeTypeOp { operation: actual } if *actual == operation
            )),
            "missing portable runtime TypeForm operation {operation:?}"
        );
    }

    std::fs::remove_dir_all(package_dir.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load source-denied TypeForm identity package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"true\nfalse\ntrue\ntrue\ntrue\n");
}

#[test]
fn portable_runtime_type_intersection_executes_without_source() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let package_dir = package(
        &root,
        "runtimeintersection",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.type import Type

base class Animal {}
class Dog is Animal {}
base class Left {}
base class Right {}

let dog: Type = Dog
let animal: Type = Animal
let absorbed: Type = dog & animal
print(absorbed == dog)
print(absorbed.hash == dog.hash)

let left: Type = Left
let right: Type = Right
let both: Type = left & right
let reverse: Type = right & left
print(both == reverse)
print(both.hash == reverse.hash)

// Neither union absorbs the other; this preserves a genuine intersection.
let intType: Type = Int
let stringType: Type = String
let boolType: Type = Bool
let first: Type = intType | stringType
let second: Type = intType | boolType
let target: Type = first & second
let witness = match target.asTest {
    Some(test) => test
    None => throw Error("closed intersection must be testable")
}
let hit: Any = 42
let miss: Any = "text"
print(hit is witness)
print(miss is witness)
print(hit is not witness)
print(miss is not witness)
print(witness.admits(hit))
print(witness.admits(miss))
"#,
            ),
        ],
    );

    let artifact = build_full_package_telosc(&package_dir, &universe, &[], &limits).expect("publish runtime TypeForm intersection");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    assert_console_image(&image);
    assert!(image.requires_executable_schema_v27());
    assert!(
        image
            .prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeIntersection {})),
        "missing portable RuntimeTypeIntersection instruction"
    );

    std::fs::remove_dir_all(package_dir.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load source-denied V27 TypeForm intersection package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"true\ntrue\ntrue\ntrue\ntrue\nfalse\nfalse\ntrue\ntrue\nfalse\n");
}

#[test]
fn variant_features_reject_legacy_schemas_without_console_intrinsics() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V27, EXECUTABLE_SCHEMA_V28, PORTABLE_BYTECODE_ABI_V17};

    let limits = ValidationLimits::default();
    let caps = ExecutableImageLimitsV1::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    // Console instructions require V49, which would reject both images before
    // the validator reached the feature-specific compatibility checks.
    for (name, source, legacy, expected) in [
        (
            "familygate",
            r#"
data Choice<T> {
    Some(_ value: T)
    None
}
let none = &Choice<Int>::None
"#,
            EXECUTABLE_SCHEMA_V27,
            "specialized associated family targets require executable schema 28",
        ),
        (
            "evidencegate",
            r#"
trait Marker { marked -> Int }
data Marked(_ value: Int)
impl Marker for Marked { marked -> Int = self.value }
data Packed {
    Pack<X>(_ value: X) -> Packed where X |= Marker
}
fn exact() -> Packed { Packed::Pack(Marked(6)) }
let first = exact()
"#,
            EXECUTABLE_SCHEMA_V28,
            "variant constructor evidence requires executable schema 29",
        ),
    ] {
        let root = package(scratch.path(), name, &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
        let artifact = build_full_package_telosc(&root, &universe, &[], &limits).unwrap();
        let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
        let mut image = ExecutableImageV1::decode(
            container.require_section(SectionKind::Executable).unwrap(),
            &limits,
            &caps,
            &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
        )
        .unwrap();
        image.compatibility.executable_schema = legacy;
        image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V17;
        let error = image.validate_structure(&caps).unwrap_err();
        assert!(error.to_string().contains(expected), "{name}: {error}");
    }
}

#[test]
fn associated_variant_family_executes_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "choices",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
data Choice<T> {
  Some(_ value: T)
  None
}
export Choice
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish exact variant constructor authority");
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider sources");
    let consumer = package(
        &root,
        "consumer",
        &["choices"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from choices.main import Choice
fn run() -> Int {
  let some = &Choice<Int>::Some(_)
  let none = &Choice<Int>::None
  let result: Choice<Int> = some(42)
  print(none.value === Choice<Int>::None)
  print(Choice<Int>::None === Choice<Int>::None)
  match result {
    Choice::Some(value) => value
    Choice::None => 0
  }
}
print(run())
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("publish imported variant family capture without provider source");
    // References cannot be redirected to another variant construction.
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::semantic::PortableFamilyTargetV1;
    let caps = ExecutableImageLimitsV1::default();
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &caps,
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    assert_console_image(&image);
    assert!(image.requires_executable_schema_v28());
    let mut broken = image.clone();
    let entry = broken
        .semantic_pools
        .iter_mut()
        .flat_map(|pool| &mut pool.family_descriptors)
        .flat_map(|desc| &mut desc.entries)
        .find(|entry| matches!(&entry.target, PortableFamilyTargetV1::SpecializedSingleton { .. }))
        .expect("specialized singleton target");
    let PortableFamilyTargetV1::SpecializedSingleton { construction, .. } = &mut entry.target else {
        unreachable!()
    };
    *construction = u32::MAX;
    assert!(
        broken
            .validate_structure(&caps)
            .unwrap_err()
            .to_string()
            .contains("family variant construction reference")
    );
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer sources");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("authenticate source-denied variant constructor authority");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied associated family");
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), "true\ntrue\n42\n");
}

#[test]
fn specialized_static_data_getters_execute_from_source_denied_artifact() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "indexedgetter",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const data Currency { USD EUR }
const data Amount<C: Currency>(_ minorUnits: Int)
const data Quote<C: Currency>(_ net: Amount<C>, _ tax: Amount<C>)
const quote = Quote<Currency::USD>(Amount<Currency::USD>(100), Amount<Currency::USD>(20))
const getter = &quote.tax
const alias = getter
print(getter.value.minorUnits)
print(alias.get().minorUnits)
print(alias === getter)
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&provider, &universe, &[], &limits).expect("certify specialized getter artifact");
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("load specialized getter without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("materialize specialized getter without source");
    assert_eq!(captured.bytes(), b"20\n20\ntrue\n");
}

#[test]
fn variant_constructor_evidence_survives_source_denied_load() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;

    let limits = ValidationLimits::default();
    let caps = ExecutableImageLimitsV1::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let provider = package(
        scratch.path(),
        "casewitness",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Marker { marked -> Int }
data Marked(_ value: Int)
impl Marker for Marked { marked -> Int = self.value }
data Packed {
    Pack<X>(_ value: X) -> Packed where X |= Marker
}
fn exact() -> Packed { Packed::Pack(Marked(6)) }
class Build {
    Self.forwarded<X>(_ value: X) -> Packed where X |= Marker { Packed::Pack(value) }
}
fn immediateMatch() -> Int {
    let local = Packed::Pack(Marked(8))
    match local { Packed::Pack(_) => 42 }
}
let first = exact()
let second = Build.forwarded(Marked(7))
print(immediateMatch())
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish constrained construction");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &caps,
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    assert_console_image(&image);
    assert!(image.requires_executable_schema_v29());
    let constructor_sites = image
        .prototypes
        .iter()
        .flat_map(|prototype| {
            prototype.resolved_call_environments.iter().filter(|site| {
                matches!(
                    prototype.code.get(site.instruction as usize),
                    Some(PortableInstructionV1::ConstructVariant { .. })
                )
            })
        })
        .count();
    assert_eq!(
        constructor_sites, 3,
        "the construction immediately consumed by a match must retain its evidence"
    );
    let mut wrong_owner = image.clone();
    let (pool, recipe) = wrong_owner
        .prototypes
        .iter()
        .find_map(|prototype| {
            prototype.resolved_call_environments.iter().find_map(|site| {
                matches!(
                    prototype.code.get(site.instruction as usize),
                    Some(PortableInstructionV1::ConstructVariant { .. })
                )
                .then_some((prototype.semantics.0 as usize, site.environment as usize))
            })
        })
        .expect("case-construction recipe");
    wrong_owner.semantic_pools[pool].call_environments[recipe].callable.side = telos_type_meta::identity::StableDispatchSide::Instance;
    assert!(wrong_owner.validate_structure(&caps).unwrap_err().to_string().contains("wrong owner"));

    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("load constrained construction without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute authenticated construction");
    assert_eq!(captured.bytes(), b"42\n");
}

#[test]
fn source_case_ordering_cannot_be_exported_as_caller_slot_dispatch() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let provider = package(
        scratch.path(),
        "caseorder",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Price(_ amount: Int)
impl OrdLike for Price { >(_ other: Price) -> Bool = self.amount > other.amount }
data Comparison {
    Greater<X>(_ left: X, _ right: X) -> Comparison where X |= OrdLike
}
fn greater(_ comparison: Comparison) -> Bool {
    match comparison {
        Comparison::Greater(left, right) => left > right
    }
}
print(greater(Comparison::Greater(Price(3), Price(1))))
"#,
            ),
        ],
    );
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("export authenticated case ordering");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let caps = ExecutableImageLimitsV1::default();
    let mut image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &caps,
        &mut telos_type_meta::allocation::AllocationBudget::new(64 * 1024 * 1024),
    )
    .unwrap();
    let prototype = image
        .prototypes
        .iter_mut()
        .find(|p| p.code.iter().any(|op| matches!(op, PortableInstructionV1::InvokeCaseTraitRequirement { .. })))
        .expect("ordering must use case evidence instead of a caller slot");
    assert_eq!(prototype.case_trait_sites.len(), 1);
    prototype.case_trait_sites.clear();
    let error = image.validate_structure(&caps).expect_err("unauthenticated case witness read must be rejected");
    assert!(error.to_string().contains("case-trait site rows must exactly cover"), "{error}");

    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load authenticated ordering");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied case ordering");
    assert_eq!(captured.bytes(), b"true\n");
}

#[test]
fn tuple_ordered_membership_executes_from_source_denied_package_chain() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "stabletupleprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
export type Row = (Int, *: String, name: Symbol, **: Bool)
class Kernel {
    Self.admit(_ value: Any) -> Bool { value is Row }
    Self.keep(_ value: Row) -> Row { value }
    Self.empty(_ value: (*: Never, **: Never)) -> () { value }
}
export Kernel
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish ordered open Tuple contract");
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let consumer = package(
        &root,
        "stabletupleconsumer",
        &["stabletupleprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from stabletupleprovider.main import Row, Kernel
print(Kernel.admit((1, name: #n)))
print(Kernel.admit((1, "ok", name: #n, ready: true)))
print(Kernel.admit((1, ready: true, name: #n)))
print(Kernel.admit((1, 2, name: #n)))
print(Kernel.admit((1,)))
print(Kernel.admit(Kernel.keep((7, "base", name: #key))))
print(Kernel.empty(()) is ())
"#,
            ),
        ],
    );
    let built =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits).expect("compile consumer over source-denied provider");
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    assert!(!provider.join("src").exists() && !consumer.join("src").exists());
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load source-denied ordered Tuple package chain");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied Tuple contract");
    assert_eq!(captured.bytes(), b"true\ntrue\nfalse\nfalse\nfalse\ntrue\ntrue\n");
}

#[test]
fn tuple_static_key_demand_reuses_source_denied_constant_owner() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "tuplekeyprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const Key: Symbol = #token
export Key
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish static Symbol key");
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let consumer = package(
        &root,
        "tuplekeyconsumer",
        &["tuplekeyprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from tuplekeyprovider.main import Key
class Kernel {
    Self.read(_ row: { [Key]: Int }) -> Int { row.token }
}
print(Kernel.read({token: 7}))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("project exact imported key while forming callable signature");
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    assert!(!provider.join("src").exists() && !consumer.join("src").exists());
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load authenticated key-dependent signature");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied key-dependent signature");
    assert_eq!(captured.bytes(), b"7\n");
}

#[test]
fn tuple_static_key_demand_executes_source_denied_definition_chain() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "tupledefprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const Base: Symbol = #token
type Inner: Symbol = Base
type Outer: Symbol = Inner<>
export Base
export Inner
export Outer
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish canonical nested static definitions");
    let world = semantic_world(&artifact.bytes, &limits);
    assert!(
        world.static_definitions.iter().any(|definition| {
            definition.id.path.last().is_some_and(|name| name.as_ref() == "Outer") && !definition.canonical_program.applications.is_empty()
        }),
        "provider must carry executable nested application authority"
    );
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let consumer = package(
        &root,
        "tupledefconsumer",
        &["tupledefprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from tupledefprovider.main import Outer
const Key: Symbol = Outer<>
class Kernel {
    Self.read(_ row: { [Key]: Int }) -> Int { row.token }
}
print(Kernel.read({token: 7}))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("acquire imported definition chain during early static-key demand");
    assert_static_constants_reduced(&semantic_world(&built.bytes, &limits), &["Key"]);
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    assert!(!provider.join("src").exists() && !consumer.join("src").exists());
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, std::slice::from_ref(&artifact.bytes), &limits)
        .expect("load key-dependent signature from independent package artifacts");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied consumer");
    assert_eq!(captured.bytes(), b"7\n");
}

#[test]
fn mc_art_01_full_pattern_matrix_executes_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "matchprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
data Point(_ x: Int, _ y: Int, _ _secret: Int)
data Choice {
    Left(_ value: Int)
    Right(_ value: Int)
}
protocol HasX { x -> Int }
type PickAll<T: Type>: Type = T::Surface::Pick<#...>::Open

class Matcher {}
impl Matcher {
    Self.classifyRange(_ n: Int) -> String {
        match n {
            0..10 => "small"
            10..=20 => "mid"
            _ => "big"
        }
    }

    Self.classifyChar(_ c: Char) -> String {
        match c {
            'a'..='z' => "lower"
            '0'..='9' => "digit"
            _ => "other"
        }
    }

    Self.sumChoice(_ c: Choice) -> Int {
        match c {
            Choice::Left(x) | Choice::Right(x) => x
        }
    }

    Self.readPointX(_ p: Point) -> Int {
        match p {
            Point(x, ...) => x
        }
    }

    Self.guardedRecord(_ r: { a: Int, b: Any }) -> String {
        match r {
            { a, b } if a > 0 and b is String => "\(a):\(b)"
            { a, ... } if a == 0 => "zero"
            _ => "other"
        }
    }

    Self.testMatches(_ x: Int) -> Bool {
        (x matches 1..=5) and (x not matches 3)
    }

    Self.sumArray(_ xs: Array<Int>) -> Int {
        match xs {
            [] => 0
            [h, *t] => h + Self.sumArray(t)
        }
    }

    Self.matchMap(_ m: Map<String, Int>) -> Int {
        match m {
            Map {} => 0
            Map { "k": v, ... } => v
            _ => -1
        }
    }

    Self.tupleForSum(_ pair: (Int, a: Int), _ xs: Array<Int>) -> Int {
        let (p, a: q) = pair
        let mut acc = p + q
        for x in xs {
            acc = acc + x
        }
        acc
    }

    Self.readPickedPoint(_ p: PickAll<HasX>) -> Int {
        p.x
    }
}

export Point, Choice, HasX, PickAll, Matcher
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build MC-ART-01 pattern provider");
    let provider_world = semantic_world(&provider_artifact.bytes, &limits);
    assert!(
        provider_world.type_graph.uses_wildcard_selector_patterns(),
        "MC-ART-01 provider must exercise V14 wildcard selector pattern encoding for Pick<#...>"
    );
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");

    let consumer = package(
        &root,
        "matchconsumer",
        &["matchprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from matchprovider.main import Point, Choice, HasX, PickAll, Matcher

let (Choice::Left(v) | Choice::Right(v)) = Choice::Right(9)
let m = Map<String, Int>().setting(42, for: "k")
print(Matcher.classifyRange(5))
print(Matcher.classifyRange(15))
print(Matcher.classifyChar('m'))
print(Matcher.sumChoice(Choice::Left(7)) + v)
print(Matcher.readPointX(Point(11, 22, 99)))
print(Matcher.guardedRecord({ a: 3, b: "ok" }))
print(Matcher.testMatches(2))
print(Matcher.testMatches(3))
print(Matcher.sumArray([1, 2, 3, 4]))
print(Matcher.matchMap(m))
print(Matcher.tupleForSum((1, a: 2), [3, 4]))
print(Matcher.readPickedPoint(Point(77, 1, 2)))
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile MC-ART-01 consumer over source-denied provider");
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");
    assert!(!provider.join("src").exists() && !consumer.join("src").exists());

    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied MC-ART-01 package chain");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied MC-ART-01 consumer");
    assert_eq!(
        String::from_utf8_lossy(&captured.bytes()),
        "small\nmid\nlower\n16\n11\n3:ok\ntrue\nfalse\n10\n42\n10\n77\n"
    );
}

#[test]
fn wildcard_pick_executes_from_source_denied_provider() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "pickprovider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
protocol HasX { x -> Int }
type PickAll<T: Type>: Type = T::Surface::Pick<#...>::Open
export HasX, PickAll
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish wildcard projection");
    assert!(semantic_world(&artifact.bytes, &limits).type_graph.uses_wildcard_selector_patterns());
    std::fs::remove_dir_all(provider.join("src")).expect("deny provider source");
    let consumer = package(
        &root,
        "pickconsumer",
        &["pickprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from pickprovider.main import HasX, PickAll
data Point(_ x: Int)
fn read(_ point: PickAll<HasX>) -> Int { point.x }
print(read(Point(77)))
"#,
            ),
        ],
    );
    let dependencies = std::slice::from_ref(&artifact.bytes);
    let compiled = build_full_package_telosc(&consumer, &universe, dependencies, &limits).expect("instantiate imported wildcard projection");
    std::fs::remove_dir_all(consumer.join("src")).expect("deny consumer source");
    let loaded = load_package_telosc_from_bytes(&compiled.bytes, &universe, dependencies, &limits).expect("load source-denied projection");
    let mut vm = universe.new_vm().expect("canonical Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute imported projection");
    assert_eq!(captured.bytes(), b"77\n");
}
