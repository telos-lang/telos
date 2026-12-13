//! Phase 9: Four-path equivalence (A = B = C = D), hostile artifact matrix,
//! deterministic rebuilds, and undecorated fast-path checks for attributes.

use std::path::Path;
use std::sync::Arc;

use telos_compiler_artifact::attribute::{ATTRIBUTE_SECTION_SCHEMA_V1, AttributeArtifactSectionV1, AttributeSectionLimitsV1};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::header::TeloscCapabilities;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::{SectionFlags, SectionKind};
use telos_core::modules::canonical_artifact::LoadedUniverseArtifact;
use telos_core::modules::compile::{EntrySelection, ProgramAnalyzer, ProgramCompiler};
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};

use super::modules_package_chain_support::{full_universe, package, remove_package_source};

fn shared_universe(limits: &ValidationLimits) -> Arc<LoadedUniverseArtifact> {
    static UNIVERSE: std::sync::OnceLock<Arc<LoadedUniverseArtifact>> = std::sync::OnceLock::new();
    Arc::clone(UNIVERSE.get_or_init(|| {
        let scratch = tempfile::tempdir().expect("universe scratch directory");
        let universe = full_universe(limits, scratch.path());
        drop(scratch);
        universe
    }))
}

fn run_source_path(pkg_dir: &Path) -> Vec<u8> {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(pkg_dir.to_path_buf())).expect("Path A clean source compile");
    let mut vm = VM::new();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    vm.run_compiled(&program).expect("Path A clean source execute");
    captured.bytes()
}

fn run_incremental_path(universe: &LoadedUniverseArtifact, pkg_dir: &Path, edited_file: &Path, updated_source: &str) -> Vec<u8> {
    let original = std::fs::read_to_string(edited_file).expect("read original file");
    std::fs::write(edited_file, updated_source).expect("write incremental edit");
    let analyzed = ProgramAnalyzer::analyze_entry_selection_with_image(EntrySelection::Project(pkg_dir.to_path_buf()), Arc::clone(&universe.formal_image))
        .expect("Path B incremental analysis after edit");
    std::fs::write(edited_file, original).expect("restore original file");
    let program = ProgramCompiler::compile_analyzed(&analyzed).expect("Path B incremental compile");
    let mut vm = VM::new();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    vm.run_compiled(&program).expect("Path B incremental execute");
    captured.bytes()
}

fn assert_semantic_attribute_publication_present(artifact_bytes: &[u8], limits: &ValidationLimits, expected_decl_name: &str) {
    let container = TeloscContainerView::parse(artifact_bytes, limits).expect("parse package container");
    assert!(
        container.header().capabilities.contains(TeloscCapabilities::ATTRIBUTE_PUBLICATION),
        "attributed package must advertise ATTRIBUTE_PUBLICATION"
    );
    let attrs_section = container
        .require_section(SectionKind::Attributes)
        .expect("attributed package must carry ATTRIBUTES section");
    let decoded = AttributeArtifactSectionV1::decode(attrs_section, limits, &AttributeSectionLimitsV1::default()).expect("decode AttributeArtifactSectionV1");
    assert!(
        decoded
            .semantic_modules
            .iter()
            .flat_map(|module| module.publications.iter())
            .any(|pub_decl| pub_decl.owner.path.last().is_some_and(|name| name.as_ref() == expected_decl_name)),
        "expected `{expected_decl_name}` in decoded AttributeArtifactSectionV1 publications"
    );
}

fn assert_four_path_equivalence(provider_files: &[(&str, &str)], consumer_main: &str, expected_decl_name: &str, expected_stdout: &[u8]) {
    let limits = ValidationLimits::default();
    let universe = shared_universe(&limits);
    let scratch = tempfile::tempdir().expect("scratch directory");
    let pkg_root = scratch.path().join("packages");

    let provider_dir = package(&pkg_root, "attrprov", &[], provider_files);
    let consumer_dir = package(
        &pkg_root,
        "attrcons",
        &["attrprov"],
        &[(".telos", "expose .main\n"), ("main.telos", consumer_main)],
    );

    // Path A: clean source
    let stdout_a = run_source_path(&consumer_dir);
    assert_eq!(stdout_a, expected_stdout, "Path A stdout mismatch");

    // Path B: incremental source (unrelated comment edit on consumer main)
    let edited_main = format!("// incremental edit\n{consumer_main}");
    let stdout_b = run_incremental_path(&universe, &consumer_dir, &consumer_dir.join("src/main.telos"), &edited_main);
    assert_eq!(stdout_b, expected_stdout, "Path B stdout mismatch");

    // Build provider & consumer artifacts
    let provider_artifact = build_full_package_telosc(&provider_dir, &universe, &[], &limits).expect("build provider artifact");
    assert_semantic_attribute_publication_present(&provider_artifact.bytes, &limits, expected_decl_name);

    let consumer_artifact =
        build_full_package_telosc(&consumer_dir, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits).expect("build consumer artifact");

    // Path C: source-free semantic artifact (delete provider source, load consumer over source-free provider)
    remove_package_source(&provider_dir);
    let _loaded_provider =
        load_package_telosc_from_bytes(&provider_artifact.bytes, &universe, &[], &limits).expect("Path C load provider artifact source-free");
    let loaded_consumer_with_provider =
        load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
            .expect("Path C load consumer over source-free provider");
    let mut vm_c = universe.new_vm().expect("Path C VM");
    let out_c = BufferedOutput::new();
    let cap_c = out_c.handle();
    vm_c.set_output(Box::new(out_c));
    loaded_consumer_with_provider.install_into(&mut vm_c).expect("Path C execute");
    assert_eq!(cap_c.bytes(), expected_stdout, "Path C stdout mismatch");

    // Path D: source-free executable artifact (delete consumer source too)
    remove_package_source(&consumer_dir);
    let loaded_d = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("Path D load consumer & provider source-free");
    let mut vm_d = universe.new_vm().expect("Path D VM");
    let out_d = BufferedOutput::new();
    let cap_d = out_d.handle();
    vm_d.set_output(Box::new(out_d));
    loaded_d.install_into(&mut vm_d).expect("Path D execute");
    assert_eq!(cap_d.bytes(), expected_stdout, "Path D stdout mismatch");
}

#[test]
fn four_path_equivalence_implementation_dynamic_and_hidden_slots() {
    let provider_lib = r#"
from universe.attribute import Attribute, CallableTarget, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext, GetterImplementationInvocation, GetterImplementationTransform, GetterTarget, ImplementationContext, ImplementationDerive, ImplementationInvocation, ImplementationTransform, LayoutContext, LayoutDerive, LayoutSlot
from universe.callable.dispatch import CallSite, Intercepted
from universe.pack import Pack, PositionalPackView

data Passive(_ tag: String)
impl Attribute for Passive {}

data AddOffset(_ n: Int)
impl Attribute for AddOffset {}

impl GetterImplementationTransform<Widget, Int> for AddOffset {
  invoke(_ invocation: GetterImplementationInvocation<Widget, Int>) -> Int {
    invocation.proceed() + n
  }
}

impl ImplementationDerive<Widget, GetterTarget<Widget, Int>> for AddOffset {
  deriveImplementation(_ target: GetterTarget<Widget, Int>, _ context: ImplementationContext<Widget, GetterTarget<Widget, Int>>) -> Unit {
    context.transformGetter(target, using: self)
  }
}

data ScaleArg(_ factor: Int)
impl Attribute for ScaleArg {}

impl ImplementationTransform<Widget, Pack<Int>, Int> for ScaleArg {
  invoke(_ invocation: ImplementationInvocation<Widget, Pack<Int>, Int>) -> Int {
    let x = match invocation.arguments.positionalView {
      PositionalPackView::Entry(head, _) => if head is Int { head } else { 0 }
      PositionalPackView::Empty => 0
    }
    let replacement: Pack<Int> = Pack(x * factor)
    invocation.proceed(with: replacement)
  }
}

impl ImplementationDerive<Widget, CallableTarget<Widget, Pack<Int>, Int>> for ScaleArg {
  deriveImplementation(_ target: CallableTarget<Widget, Pack<Int>, Int>, _ context: ImplementationContext<Widget, CallableTarget<Widget, Pack<Int>, Int>>) -> Unit {
    context.transform(target, using: self)
  }
}

data DynamicBump(_ delta: Int)
impl Attribute for DynamicBump {}

impl DeclarationIntercept<Widget> for DynamicBump {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Widget, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let res = invocation.proceed()
    if res is Int { res + delta } else { res }
  }
}

impl<Target> DynamicBehavior<Widget, Target> for DynamicBump {
  bind(_ target: Target, _ context: DynamicContext<Widget, Target>) -> Unit {
    context.intercept(self)
  }
}

data MemoCount()
impl Attribute for MemoCount {}

data MemoWrapper(_ slot: LayoutSlot<Widget, Int>)

impl LayoutDerive<Widget, GetterTarget<Widget, Int>> for MemoCount {
  deriveLayout(_ target: GetterTarget<Widget, Int>, _ context: LayoutContext<Widget, GetterTarget<Widget, Int>>) -> Unit {
    let slot: LayoutSlot<Widget, Int> = context.reserve(#memo)
  }
}

impl GetterImplementationTransform<Widget, Int> for MemoWrapper {
  invoke(_ invocation: GetterImplementationInvocation<Widget, Int>) -> Int {
    slot.getOrInit(invocation.receiver, || { invocation.proceed() + 100 })
  }
}

impl ImplementationDerive<Widget, GetterTarget<Widget, Int>> for MemoCount {
  deriveImplementation(_ target: GetterTarget<Widget, Int>, _ context: ImplementationContext<Widget, GetterTarget<Widget, Int>>) -> Unit {
    let slot: LayoutSlot<Widget, Int> = context.layout(#memo)
    context.transformGetter(target, using: MemoWrapper(slot))
  }
}

class Widget {
  mut _base: Int
  mut _calls: Int

  init Self(_ base: Int) {
    _base = base
    _calls = 0
  }

  @Passive("w")
  @AddOffset(5)
  @MemoCount()
  value -> Int {
    _calls = _calls + 1
    _base
  }

  @ScaleArg(3)
  @DynamicBump(7)
  compute(_ x: Int) -> Int = _base + x

  calls -> Int = _calls
}

export Widget, Passive
"#;

    let consumer_main = r#"
from attrprov.lib import Widget

let w = Widget(10)
let v1 = w.value
let v2 = w.value
let c = w.compute(4)
System.print("\(v1),\(v2),\(w.calls),\(c)")
"#;

    // value: MemoCount(AddOffset(5)(10)) = 10 + 5 + 100 = 115; called once so calls == 1
    // compute(4): ScaleArg(3) => 4*3=12 -> 10+12=22 -> DynamicBump(7) => 29
    assert_four_path_equivalence(
        &[(".telos", "expose .lib\nexpose .main\n"), ("lib.telos", provider_lib), ("main.telos", "")],
        consumer_main,
        "Widget",
        b"115,115,1,29\n",
    );
}

#[test]
fn four_path_equivalence_storage_representation_and_reflection_provenance() {
    let provider_lib = r#"
from universe.attribute import Attribute, LayoutContext, LayoutDerive, StorageCell, StorageRepresentation, StorageTarget

data Tag(_ label: String)
impl Attribute for Tag {}

data Boxed(_ bias: Int)
impl Attribute for Boxed {}

impl StorageRepresentation<Int> for Boxed {
  type Physical = Int
  initialize(_ logical: Int) -> Int {
    logical + bias
  }
  read(_ cell: StorageCell<Int>) -> Int {
    cell.load - bias
  }
  write(_ cell: StorageCell<Int>, _ value: Int) -> Unit {
    cell.store(value + bias)
  }
}

impl<R> LayoutDerive<R, StorageTarget<R, Int>> for Boxed {
  deriveLayout(_ target: StorageTarget<R, Int>, _ context: LayoutContext<R, StorageTarget<R, Int>>) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

class Account {
  @Boxed(2)
  mut _balance: Int

  init Self(_ initial: Int) {
    _balance = initial
  }

  @Tag("bal")
  balance -> Int = _balance
  deposit(_ amount: Int) -> Unit {
    _balance = _balance + amount
  }
}

export Account
"#;

    let consumer_main = r#"
from attrprov.lib import Account
from universe.pack import Pack, PositionalPackView
from universe.selector import Selector

let a = Account(10)
a.deposit(5)
let result = match Account.methods.resolve(Selector.parse("balance").unwrap, typeArguments: Pack(), for: Pack()) {
  Option::Some(m) => {
    let apps = m.method.attributeApplications
    let ord = match apps.positionalView {
      PositionalPackView::Entry(first, _) => first.sourceOrdinal
      PositionalPackView::Empty => -1
      _ => -1
    }
    "\(a.balance),\(apps.positionalSize),\(ord)"
  }
  Option::None => "missing"
  _ => "missing"
}
System.print(result)
"#;

    assert_four_path_equivalence(
        &[(".telos", "expose .lib\nexpose .main\n"), ("lib.telos", provider_lib), ("main.telos", "")],
        consumer_main,
        "Account",
        b"15,1,1\n",
    );
}

#[test]
fn hostile_attribute_artifact_matrix_rejects_before_vm_mutation() {
    let limits = ValidationLimits::default();
    let universe = shared_universe(&limits);
    let scratch = tempfile::tempdir().expect("scratch directory");
    let pkg_dir = package(
        &scratch.path().join("packages"),
        "hostile_attr",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from universe.attribute import Attribute\ndata Tag()\nimpl Attribute for Tag {}\nclass Item { @Tag() id -> Int = 1 }\nSystem.print(Item().id)\n",
            ),
        ],
    );
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits).expect("build package");
    let view = TeloscContainerView::parse(&built.bytes, &limits).expect("parse built container");
    let attrs_bytes = view.require_section(SectionKind::Attributes).expect("ATTRIBUTES section").to_vec();

    let rebuild_without_attrs = |cap_attrs: bool, include_section: bool, schema: u32, section_bytes: Vec<u8>| {
        let mut header = view.header().clone();
        if cap_attrs {
            header.capabilities |= TeloscCapabilities::ATTRIBUTE_PUBLICATION;
        } else {
            header.capabilities.remove(TeloscCapabilities::ATTRIBUTE_PUBLICATION);
        }
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in view.directory() {
            if entry.kind == SectionKind::Attributes {
                continue;
            }
            let data = view.require_section(entry.kind).expect("section").to_vec();
            builder.add_section(entry.kind, entry.schema_version, entry.flags, data);
        }
        if include_section {
            builder.add_section(SectionKind::Attributes, schema, SectionFlags::REQUIRED, section_bytes);
        }
        builder.build().expect("build hostile container")
    };

    // 1. ATTRIBUTE_PUBLICATION capability set, ATTRIBUTES section absent
    let missing_section = rebuild_without_attrs(true, false, ATTRIBUTE_SECTION_SCHEMA_V1, Vec::new());
    assert!(
        load_package_telosc_from_bytes(&missing_section, &universe, &[], &limits).is_err(),
        "must reject ATTRIBUTE_PUBLICATION without ATTRIBUTES section"
    );

    // 2. ATTRIBUTES section present, ATTRIBUTE_PUBLICATION capability absent
    let missing_cap = rebuild_without_attrs(false, true, ATTRIBUTE_SECTION_SCHEMA_V1, attrs_bytes.clone());
    assert!(
        load_package_telosc_from_bytes(&missing_cap, &universe, &[], &limits).is_err(),
        "must reject ATTRIBUTES section without ATTRIBUTE_PUBLICATION capability"
    );

    // 3. Wrong ATTRIBUTES schema version
    let wrong_schema = rebuild_without_attrs(true, true, ATTRIBUTE_SECTION_SCHEMA_V1 + 2, attrs_bytes.clone());
    assert!(
        load_package_telosc_from_bytes(&wrong_schema, &universe, &[], &limits).is_err(),
        "must reject unsupported ATTRIBUTES schema version"
    );

    // 4. Truncated / corrupt ATTRIBUTES payload
    let truncated = rebuild_without_attrs(true, true, ATTRIBUTE_SECTION_SCHEMA_V1, attrs_bytes[..attrs_bytes.len().min(8)].to_vec());
    assert!(
        load_package_telosc_from_bytes(&truncated, &universe, &[], &limits).is_err(),
        "must reject truncated ATTRIBUTES section"
    );

    // 5. Corrupt AttributeArtifactSectionV1 (duplicate module publication)
    let mut section =
        AttributeArtifactSectionV1::decode(&attrs_bytes, &limits, &AttributeSectionLimitsV1::default()).expect("decode valid AttributeArtifactSectionV1");
    if let Some(first) = section.semantic_modules.first().cloned() {
        section.semantic_modules.push(first);
    }
    let dup_bytes = section.encode().expect("encode duplicate module section");
    let dup_pkg = rebuild_without_attrs(true, true, ATTRIBUTE_SECTION_SCHEMA_V1, dup_bytes);
    assert!(
        load_package_telosc_from_bytes(&dup_pkg, &universe, &[], &limits).is_err(),
        "must reject duplicate module publication in ATTRIBUTES section"
    );
}

#[test]
fn attribute_artifact_build_is_deterministic_and_preserves_undecorated_fast_path() {
    let limits = ValidationLimits::default();
    let universe = shared_universe(&limits);
    let source = r#"
from universe.attribute import Attribute
data Marker(_ n: Int)
impl Attribute for Marker {}
class Tagged {
  @Marker(9)
  read() -> Int = 9
}
System.print(Tagged().read())
"#;

    let build_once = |scratch: &Path| {
        let pkg = package(scratch, "det_attr", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
        build_full_package_telosc(&pkg, &universe, &[], &limits).expect("deterministic build")
    };

    let scratch_a = tempfile::tempdir().expect("scratch A");
    let scratch_b = tempfile::tempdir().expect("scratch B");
    let built_a = build_once(scratch_a.path());
    let built_b = build_once(scratch_b.path());

    let view_a = TeloscContainerView::parse(&built_a.bytes, &limits).expect("view A");
    let view_b = TeloscContainerView::parse(&built_b.bytes, &limits).expect("view B");
    assert_eq!(
        view_a.require_section(SectionKind::Attributes).expect("attrs A"),
        view_b.require_section(SectionKind::Attributes).expect("attrs B"),
        "ATTRIBUTES section bytes must be deterministic"
    );
    assert_eq!(
        view_a.header().artifact_digest,
        view_b.header().artifact_digest,
        "ArtifactDigest must be deterministic"
    );
    assert_eq!(built_a.bytes, built_b.bytes, "full .telosc bytes must be deterministic");

    // Undecorated fast-path: no attributed declarations in AttributeSectionV1
    let plain_scratch = tempfile::tempdir().expect("plain scratch");
    let plain_pkg = package(
        plain_scratch.path(),
        "plain_fast",
        &[],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "class Plain { add(_ x: Int) -> Int = x + 1 }\nSystem.print(Plain().add(4))\n"),
        ],
    );
    let plain_built = build_full_package_telosc(&plain_pkg, &universe, &[], &limits).expect("build plain");
    let plain_view = TeloscContainerView::parse(&plain_built.bytes, &limits).expect("plain view");
    let plain_attrs = AttributeArtifactSectionV1::decode(
        plain_view.require_section(SectionKind::Attributes).expect("plain attrs"),
        &limits,
        &AttributeSectionLimitsV1::default(),
    )
    .expect("decode plain attrs");
    assert!(
        plain_attrs.semantic_modules.iter().all(|module| module.publications.is_empty()),
        "undecorated package must emit zero attributed declarations"
    );
}

#[test]
fn inherent_data_method_attribute_transform_survives_source_denied_artifact() {
    let limits = ValidationLimits::default();
    let universe = shared_universe(&limits);
    let scratch = tempfile::tempdir().unwrap();
    let provider = package(
        scratch.path(),
        "dataattr",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.attribute import Attribute, CallableTarget, ImplementationContext, ImplementationDerive, ImplementationInvocation, ImplementationTransform
const data audited(_ delta: Int)
impl Attribute for audited {}
const data Add(_ delta: Int)
impl ImplementationTransform<Subject, Pack<Int>, Int> for Add {
  invoke(_ invocation: ImplementationInvocation<Subject, Pack<Int>, Int>) -> Int { invocation.proceed() + delta }
}
impl ImplementationDerive<Subject, CallableTarget<Subject, Pack<Int>, Int>> for audited {
  deriveImplementation(_ target: CallableTarget<Subject, Pack<Int>, Int>, _ context: ImplementationContext<Subject, CallableTarget<Subject, Pack<Int>, Int>>) -> Unit {
    context.transform(target, using: Add(delta))
  }
}
data Subject()
impl Subject {
  @audited(7)
  calculate(_ value: Int) -> Int = value
}
let subject = Subject()
System.print(subject.calculate(5))
let captured = &subject.calculate(_)
System.print(captured(5))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("publish attributed data method");
    assert_semantic_attribute_publication_present(&artifact.bytes, &limits, "Subject");
    remove_package_source(&provider);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load attributed data method without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute attributed data method without source");
    assert_eq!(captured.bytes(), b"12\n12\n");
}
