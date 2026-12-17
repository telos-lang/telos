//! Spec 41 hermetic source-denied package-chain qualification matrix for Stable Tuples.
//!
//! Covers:
//! - Top-level `export fn` and class-side route execution across source-denied `.telosc` boundaries.
//! - The `artifact-roundtrip` provider/consumer fixture pair (cold source parity vs source-denied `.telosc`).
//! - Perturbed declaration/insertion order across G1-G7 contracts (open shapes, `Unit`, `(*: Any)` vs `(*)`,
//!   exact selector Symbols, const keys, generic `At`, named projection, static views,
//!   rest capture, `TupleShapeDescriptor` / `TypeDescriptor` reflection, `ATTRIBUTES` V2 pools, and optimized fast paths).

use super::modules_package_chain_support::{full_universe, package};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{LoadedUniverseArtifact, load_universe_telosc};
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};

fn load_qualification_universe(limits: &ValidationLimits, scratch: &Path) -> Arc<LoadedUniverseArtifact> {
    if let Some(path) = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH").map(PathBuf::from)
        && path.is_file()
    {
        return load_universe_telosc(&path, limits).expect("load TELOS_TEST_FULL_TELOSC_PATH Universe artifact");
    }
    let repo_artifact = Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
    if repo_artifact.is_file() {
        return load_universe_telosc(&repo_artifact, limits).expect("load artifacts/universe.telosc");
    }
    full_universe(limits, scratch)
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

fn run_cold_source_control(entry_project: &Path) -> Vec<u8> {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(entry_project.to_path_buf()))
        .expect("cold source control compile");
    let mut vm = VM::new();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    vm.run_compiled(&program).expect("cold source control execute");
    captured.bytes()
}

#[test]
fn stable_tuple_static_range_constants_survive_source_denied_roundtrip() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let project = package(&scratch.path().join("packages"), "rangecstatic", &[], &[
        (".telos", "expose .main\n"),
        ("main.telos", r#"
const bounds = 1..2
const alias = bounds
const fractional = 0.5..=2.5
const big = 184467440737095516160000..=184467440737095516160002
const unbounded = ..2
const upperOpen = 1..
System.print(Range.hasInstance(alias) and alias.first == 1 and alias.last == 1)
System.print(fractional.first == 0.5 and fractional.last == 2.5)
System.print(big.first == 184467440737095516160000 and big.last == 184467440737095516160002)
System.print(unbounded.contains(-100) and not unbounded.contains(2))
System.print(upperOpen.contains(100) and not upperOpen.contains(0))
"#),
    ]);
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish static Range constants");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("source-free static Range admission");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("materialize native Range constants without source");
    assert_eq!(captured.bytes(), b"true\ntrue\ntrue\ntrue\ntrue\n");
}

#[test]
fn stable_tuple_whole_range_constant_source_denied_and_producer_substitution() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        executable::{
            constant::ConstantRecipeV1,
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            instruction::PortableInstructionV1 as Op,
            prototype::{ConstantId, PortableTupleOperationV1},
        },
        section::SectionKind,
        semantic::world::{CallableTupleAtKeyV1, SemanticWorldV4},
    };
    use telos_type_meta::allocation::AllocationBudget;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let project = package(&scratch.path().join("packages"), "rangekey", &[], &[
        (".telos", "expose .main\n"),
        ("main.telos", r#"
const bounds = 1.0..2
const alias = bounds
const other = 1..2
const prefix = ..2
const empty = 2..1
class Probe {
  Self.pick(_ row: (Int, String, Bool)) -> (String,) { row[alias] }
  Self.head(_ row: (Int, String, Bool)) -> (Int, String) { row[prefix] }
  Self.empty(_ row: (Int, String, Bool)) -> Unit { row[empty] }
}
let row = (42, "tail", true)
System.print(Probe.pick(row) == ("tail",))
System.print(Probe.head(row) == (42, "tail"))
System.print(Probe.empty(row) == ())
System.print(other.contains(1))
"#),
    ]);
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish whole constant Range key package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    assert!(world.callable_analyses.iter().flat_map(|analysis| &analysis.tuple_at.0)
        .any(|row| matches!(&row.key, CallableTupleAtKeyV1::RangeModuleConstant { symbol, .. } if symbol.name.as_ref() == "alias")));
    let mut image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(), &limits,
        &ExecutableImageLimitsV1::default(), &mut AllocationBudget::new(128 * 1024 * 1024),
    ).unwrap();
    let (index, ip) = image.prototypes.iter().enumerate().find_map(|(index, prototype)| {
        let site = prototype.send_sites.iter().find(|site| site.tuple_at.as_ref().is_some_and(|at|
            at.operation == PortableTupleOperationV1::RangeSlice))?;
        let ip = site.instruction as usize;
        let Op::LoadStaticConstant { operand0 } = prototype.code.get(ip.checked_sub(1)?)? else { return None; };
        matches!(image.constants.get(prototype.constants.get(*operand0 as usize)?.0 as usize),
            Some(ConstantRecipeV1::Symbol { text }) if text == "alias").then_some((index, ip))
    }).expect("mandatory alias read producer");
    let replacement = image.constants.len() as u32;
    image.constants.push(ConstantRecipeV1::Symbol { text: "other".into() });
    let prototype = &mut image.prototypes[index];
    let operand0 = u16::try_from(prototype.constants.len()).unwrap();
    prototype.constants.push(ConstantId(replacement));
    prototype.code[ip - 1] = Op::LoadStaticConstant { operand0 };
    let mut header = container.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    let bytes = image.encode().unwrap();
    for entry in container.directory() {
        let section = if entry.kind == SectionKind::Executable { bytes.clone() }
            else { container.require_section(entry.kind).unwrap().to_vec() };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    let forged = builder.build().unwrap();
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let error = load_package_telosc_from_bytes(&forged, &universe, &[], &limits).err()
        .expect("same-coordinate but different constant producer must not be admitted");
    assert!(format!("{error:?}").contains("Tuple at native result authority"), "{error:?}");
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("load original source-denied Range key package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"true\ntrue\ntrue\ntrue\n");
}

#[test]
fn stable_tuple_export_fn_source_denied_roundtrip() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let root = scratch.path().join("artifact-roundtrip");

    let fixture_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/workflow/plans/stable-tuples/fixtures/artifact-roundtrip");
    copy_directory(&fixture_root.join("provider"), &root.join("provider"));
    copy_directory(&fixture_root.join("consumer"), &root.join("consumer"));
    std::fs::write(
        root.join("provider/Archon.toml"),
        "[package]\nname = \"stable_tuple_provider\"\nnamespace = \"stable_tuple_provider\"\nversion = \"0.1.0\"\n\n[lib]\n",
    )
    .expect("write provider Archon.toml");
    std::fs::write(
        root.join("consumer/Archon.toml"),
        "[package]\nname = \"stable_tuple_consumer\"\nnamespace = \"stable_tuple_consumer\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"stable_tuple_consumer\"\nentry = \"stable_tuple_consumer.main\"\n\n[dependencies]\nstable_tuple_provider = { path = \"../provider\" }\n",
    )
    .expect("write consumer Archon.toml");
    std::fs::write(
        root.join("provider/src/.telos"),
        "expose .main\nfrom .main import Row, baseRow, row(_), firstOf(_), lastOf(_), nameOf(_), suffix(_)\nexport Row, baseRow, row(_), firstOf(_), lastOf(_), nameOf(_), suffix(_)\n",
    )
    .expect("write provider root .telos");
    std::fs::write(root.join("consumer/src/.telos"), "expose .main\n").expect("write consumer root .telos");

    // 1. Cold source control when source bootstrap is allowed.
    let cold_output = if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_none() {
        Some(run_cold_source_control(&root.join("consumer")))
    } else {
        None
    };

    // 2. Build provider -> .telosc, delete provider/src, compile consumer -> .telosc, delete consumer/src.
    let provider_dir = root.join("provider");
    let consumer_dir = root.join("consumer");
    let provider_artifact = build_full_package_telosc(&provider_dir, &universe, &[], &limits).expect("build artifact-roundtrip provider");
    std::fs::remove_dir_all(provider_dir.join("src")).unwrap();
    assert!(!provider_dir.join("src").exists(), "provider source must be denied");

    let consumer_artifact = build_full_package_telosc(&consumer_dir, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("build artifact-roundtrip consumer over source-denied provider");
    std::fs::remove_dir_all(consumer_dir.join("src")).unwrap();
    assert!(!consumer_dir.join("src").exists(), "consumer source must be denied");

    // 3. Load and execute in a fresh VM without any package source on disk.
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied artifact-roundtrip consumer");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-denied artifact-roundtrip consumer");

    if let Some(expected) = cold_output {
        assert_eq!(captured.bytes(), expected, "source-denied artifact-roundtrip must match cold source control");
    }
    if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_some() {
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }
}

#[test]
fn stable_tuple_spec41_g1_to_g7_source_denied_matrix() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "spec41provider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.attribute import Attribute

data TupleTag(pair: (Int, name: Symbol))
impl Attribute for TupleTag {}

export type Row = (Int, *: String, name: Symbol, **: Bool)
export const Key: Symbol = #token
export const baseRow = (7, "base", name: #key)

export fn row(_ value: Row) -> Row = value
export fn firstOf<***Es>(_ value: Tuple<***Es>) -> Option<Tuple<***Es>::At<0>> = value.at(0)
export fn lastOf<***Es>(_ value: Tuple<***Es>) -> Option<Tuple<***Es>::At<-1>> = value.at(-1)
export fn nameOf(_ value: Row) -> Symbol = value.name
export fn suffix(_ value: Row) -> (*: String, name: Symbol, **: Bool) = value[1..]

@TupleTag(pair: (42, name: #tagged))
export data TaggedRow(value: Row)

class Kernel {
    Self.admit(_ value: Any) -> Bool { value is Row }
    Self.pos(*xs: Int) -> (*: Int) { xs }
    Self.lab(**kw: String) -> (**: String) { kw }
    Self.all(***all: Any) -> (***: Any) { all }
}

export TupleTag
export Kernel
"#,
            ),
        ],
    );

    // Consumer with perturbed declaration order and both top-level `export fn` + class-side routes.
    let consumer = package(
        &root,
        "spec41consumer",
        &["spec41provider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor
from spec41provider.main import (
  Kernel,
  Key,
  Row,
  TaggedRow,
  TupleTag,
  baseRow,
  firstOf(_),
  lastOf(_),
  nameOf(_),
  row(_),
  suffix(_),
)

const LocalKey: Symbol = #ready

fn runSpec41() -> () {
  // Perturbed local declarations before use
  let emptyUnit: () = ()
  let openAny: (*: Any) = (1, "two")

  let widened = row((8, "a", name: #n, ready: true))
  let headVal = widened.0
  let extractedName = widened.name

  System.print(row((7, "base", name: #key)))
  System.print(widened)
  System.print(firstOf(widened))
  System.print(lastOf(widened))
  System.print(nameOf(widened))
  System.print(suffix(widened))
  System.print(firstOf(emptyUnit))
  System.print(headVal)
  System.print(extractedName)
  System.print(Key)
  System.print(widened[LocalKey])
  System.print(match widened.at(99) { None => true; Some(_) => false })
  System.print(Kernel.admit((1, name: #n)))
  System.print(Kernel.admit((1, 2, name: #n)))
  System.print(Kernel.pos(10, 20) == (10, 20))
  System.print(Kernel.lab(a: "x")[#a] == "x")
  System.print(Kernel.all(7, ok: true)[#ok] == true)
  System.print(TypeDescriptor.reflect<Row>() == TypeDescriptor.reflect<Row>())
  System.print(TypeDescriptor.reflect<(Int, String)>() == TypeDescriptor.reflect<(Int, String)>())
  System.print(TypeDescriptor.reflect<Unit>() == TypeDescriptor.reflect<Unit>())
  System.print(TaggedRow(value: row((7, "base", name: #key))).value.name)
}

runSpec41()
"#,
            ),
        ],
    );

    let cold_output = if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_none() {
        Some(run_cold_source_control(&consumer))
    } else {
        None
    };

    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build spec41provider");
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    assert!(!provider.join("src").exists());

    let consumer_artifact =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits).expect("build spec41consumer");
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    assert!(!consumer.join("src").exists());

    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied spec41consumer");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded
        .install_into(&mut vm)
        .unwrap_or_else(|e| panic!("execute source-denied spec41consumer: {e:?}; output=\n{}", String::from_utf8_lossy(&captured.bytes())));

    let text = String::from_utf8(captured.bytes()).expect("utf8 output");
    let expected_lines = concat!(
        "(7, base, #key)\n",
        "(8, a, #n, true)\n",
        "Some(8)\n",
        "Some(true)\n",
        "#n\n",
        "(a, #n, true)\n",
        "None\n",
        "8\n",
        "#n\n",
        "#token\n",
        "true\n",
        "true\n",
        "true\n",
        "false\n",
        "true\n",
        "true\n",
        "true\n",
        "true\n",
        "true\n",
        "true\n",
        "#key\n",
    );
    assert_eq!(text, expected_lines);
    if let Some(cold) = cold_output {
        assert_eq!(captured.bytes(), cold, "source-denied matrix must match cold source control");
    }
    if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_some() {
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }
}
