//! Source-denied tuple package loading and contract tests.
//!
//! Covers:
//! - Top-level `export fn` and class-side route execution across source-denied `.telosc` boundaries.
//! - The `artifact-roundtrip` provider/consumer fixture pair (cold source parity vs source-denied `.telosc`).
//! - Perturbed declaration and insertion order across tuple contracts (open shapes, `Unit`, `(*: Any)` vs `(*)`,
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
    if let Some(path) = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH").map(PathBuf::from) {
        return load_universe_telosc(&path, limits).expect("load explicit qualification Universe artifact");
    }
    assert!(std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_none(),
        "source-denied qualification requires an explicit Universe artifact");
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
    let snapshot = program.semantic_snapshot.as_ref().expect("cold control semantic snapshot");
    let attached = telos_semantic::expectations::attach_module_expectations(snapshot, &program.entry)
        .expect("attach package consumer expectations");
    let results = telos_semantic::expectations::evaluate_semantic_expectations(snapshot, &attached);
    assert!(results.iter().all(|r| !matches!(r.status,
        telos_semantic::expectations::ExpectationOutcomeStatus::Fail |
        telos_semantic::expectations::ExpectationOutcomeStatus::Blocked)), "{results:#?}");
    let mut vm = VM::new();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    vm.run_compiled(&program).expect("cold source control execute");
    captured.bytes()
}

#[test]
fn tuple_exports_survive_source_denied_package_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let root = scratch.path().join("artifact-roundtrip");

    let fixture_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/modules/tuples");
    copy_directory(&fixture_root.join("provider"), &root.join("provider"));
    copy_directory(&fixture_root.join("consumer"), &root.join("consumer"));
    std::fs::write(
        root.join("provider/src/.telos"),
        "expose .main\nfrom .main import Row, baseRow, row(_), firstOf(_), lastOf(_), nameOf(_), suffix(_)\nexport Row, baseRow, row(_), firstOf(_), lastOf(_), nameOf(_), suffix(_)\n",
    ).expect("write provider root .telos");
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

    assert_eq!(captured.bytes(), b"tuple package verified\n", "source-denied package assertions ran");
    if let Some(expected) = cold_output {
        assert_eq!(captured.bytes(), expected, "source-denied artifact-roundtrip must match cold source control");
    }
    if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_some() {
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }
}

#[test]
fn tuple_contracts_survive_source_denied_package_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = load_qualification_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let provider = package(
        &root,
        "tuple_matrix_provider",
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
        "tuple_matrix_consumer",
        &["tuple_matrix_provider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor
from tuple_matrix_provider.main import (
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

    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build tuple_matrix_provider");
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    assert!(!provider.join("src").exists());

    let consumer_artifact =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits).expect("build tuple_matrix_consumer");
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    assert!(!consumer.join("src").exists());

    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied tuple_matrix_consumer");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded
        .install_into(&mut vm)
        .unwrap_or_else(|e| panic!("execute source-denied tuple_matrix_consumer: {e:?}; output=\n{}", String::from_utf8_lossy(&captured.bytes())));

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
