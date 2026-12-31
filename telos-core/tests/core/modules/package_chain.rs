//! Package artifacts compiled over other package artifacts.
//!
//! A diamond (`top` over `left` and `right`, both over `keys`) covers a
//! prefix chain beyond Universe and a dependency set in which a package
//! is admitted next to a sibling it was not built with. Every package is
//! compiled once to `.telosc`; `top` then loads and runs from artifacts
//! alone, whatever order its dependencies are given in.

use super::modules_package_chain_support::{ImportTarget, authority_of, full_universe, module_named, package, remove_package_source};
use std::path::Path;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::semantic_lowering::LoweringSiteKind;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};

#[test]
fn generic_reified_type_tests_survive_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V15, PORTABLE_BYTECODE_ABI_V7};
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "reifiedmembership",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "class Probe {\n  Self.accept<T>(_ value: Any) -> Bool { value is T }\n}\nprint(Probe.accept<Int>(1))\nprint(Probe.accept<Int>(\"miss\"))\n",
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build generic reified membership package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("package container");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("package executable section"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode reified membership executable");
    // Proven send-site contracts select schema 15, which keeps bytecode ABI 7.
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V15);
    assert_eq!(image.compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V7);
    assert!(
        image
            .prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::TypeTestReified { .. }))
    );
    assert!(image.semantic_pools.iter().any(|pool| !pool.type_tests.is_empty()));
    image.encode().expect("re-encode reified membership executable");

    std::fs::remove_dir_all(project.join("src")).expect("remove source before loading");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load generic reified membership without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute generic reified membership without source");
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), "true\nfalse\n");
}

#[test]
fn literal_reified_type_tests_match_source_after_package_loading_without_source() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V15, PORTABLE_BYTECODE_ABI_V7};
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
class Probe {
  Self.accept<T>(_ value: Any) -> Bool { value is T }
  Self.acceptNone(_ value: Any) -> Bool { value is None }
  Self.acceptNoneOrInt(_ value: Any) -> Bool { value is (None | Int) }
}
let ints: List<Int> = [1, 2]
let predicate = |x: Int| { x > 0 }
print(Probe.accept<List<Int>>(ints))
print(Probe.accept<List<String>>(ints))
print(Probe.accept<(Int, String)>((1, "ok")))
print(Probe.accept<(Int, String)>((1, 2)))
print(Probe.accept<{ x: Int }>({ x: 1 }))
print(Probe.accept<{ x: Int }>({ x: "no" }))
print(Probe.accept<((Int) -> Bool)>(predicate))
print(Probe.accept<((String) -> Bool)>(predicate))
let absent: Option<Int> = None
print(Probe.acceptNone(absent))
print(Probe.acceptNone(1))
print(Probe.acceptNoneOrInt(absent))
print(Probe.acceptNoneOrInt(1))
print(Probe.acceptNoneOrInt("miss"))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "literaltypes",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );

    let source_program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.clone())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let source_output = BufferedOutput::new();
    let source_captured = source_output.handle();
    source_vm.set_output(Box::new(source_output));
    source_vm.run_compiled(&source_program).expect("execute source");
    assert_eq!(
        source_captured.bytes(),
        b"true\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\ntrue\nfalse\n"
    );

    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("package container");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable section"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode executable");
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V15);
    assert_eq!(image.compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V7);
    assert!(
        image
            .prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::RetainRuntimeType { .. }))
    );
    assert!(image.semantic_pools.iter().any(|pool| !pool.exact_value_types.is_empty()));

    std::fs::remove_dir_all(project.join("src")).expect("remove package source");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load package without source");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package without source");
    assert_eq!(captured.bytes(), source_captured.bytes());
}

#[test]
fn selected_default_and_family_observe_subclass_override_without_source() {
    let source = r#"
trait Printable {
  raw -> String
  formatted() -> String { "[" + self.raw + "]" }
}
base class Base {
  init Self() {}
  raw -> String = "base"
}
impl Printable for Base {}
class Sub is Base {
  init Self() { super() }
  raw -> String = "sub"
}
class Capture {
  Self.make(_ value: Base) -> Dynamic { &value.formatted() }
  Self.direct(_ value: Base) -> String { value.formatted() }
}
let family = Capture.make(Sub())
print(family())
print(Capture.direct(Sub()))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "selecteddefault",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build selected trait default package");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load selected trait default without source");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute selected trait default without source");
    assert_eq!(captured.bytes(), b"[sub]\n[sub]\n");
}

#[test]
fn nested_static_data_survives_source_free_package_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let main_src = include_str!("../../fixtures/language/data/static_data/static_data_product_nested.telos")
        .lines()
        .filter(|line| !line.trim_start().starts_with("@!"))
        .collect::<Vec<_>>()
        .join("\n");
    let package = package(&root, "staticdata", &[], &[(".telos", "expose .main\n"), ("main.telos", &main_src)]);
    let artifact = build_full_package_telosc(&package, &universe, &[], &limits).expect("build package with static Data products");
    std::fs::remove_dir_all(package.join("src")).expect("remove source before loading");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load package without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package without source");
    assert_eq!(captured.bytes(), b"3\n5\norigin\n7\n11\n13\n17\ntrue\n",);
}

/// `Vector<Int, 3>` carries the value argument `3` through a single package's
/// own type graph and paired value graph, without traversing imported
/// module-static bindings (P2 §5.1 codec proof independent of Item B).
#[test]
fn value_type_argument_survives_source_free_package_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let package = package(
        &root,
        "extent",
        &[],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "const corner: Vector<Int, 3> = [3, 5, 7]\nprint(corner)\n"),
        ],
    );
    let artifact = build_full_package_telosc(&package, &universe, &[], &limits).expect("build package with a value type argument");
    std::fs::remove_dir_all(package.join("src")).expect("remove source before loading");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load package without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package without source");
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), "Vector([3, 5, 7])\n");
}

#[test]
fn imported_static_data_survives_source_free_package_chain() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "dataprovider",
        &[],
        &[
            (".telos", "expose .data\nexpose .main\n"),
            (
                "data.telos",
                "const data Point(_ x: Int, _ y: Int)\nconst data Pair(_ first: Point, _ second: Point)\nconst bounds = Pair(Point(3, 5), Point(7, 11))\nexport bounds\n",
            ),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "dataconsumer",
        &["dataprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from dataprovider.data import bounds\nprint(bounds.first.x)\nprint(bounds.second.y)\nprint(bounds === bounds)\n",
            ),
        ],
    );
    let provider = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let consumer = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider), &limits)
        .expect("build consumer against provider artifact")
        .bytes;
    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer, &universe, std::slice::from_ref(&provider), &limits).expect("load package chain without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package chain without source");
    assert_eq!(captured.bytes(), b"3\n11\ntrue\n");
    // Canonical authority, not only output: the consumer's `bounds` is the provider's own
    // `bounds` in the provider's `data` module, and the consumer owns no provider module.
    let provider_authority = authority_of(&provider, &limits);
    let consumer_authority = authority_of(&consumer, &limits);
    let data = module_named(&provider_authority, "data");
    let bounds: Vec<_> = consumer_authority
        .imports
        .iter()
        .filter(|import| import.local_name.as_ref() == "bounds")
        .collect();
    assert_eq!(bounds.len(), 1, "one lexical `bounds` binding: {:?}", consumer_authority.imports);
    assert_eq!(
        bounds[0].target,
        ImportTarget::Binding {
            module: data.clone(),
            name: "bounds".into(),
        },
        "the import keeps the provider's canonical binding",
    );
    assert!(
        consumer_authority.external_modules.contains(&data),
        "consumer references the provider data module"
    );
    assert!(!consumer_authority.modules.contains(&data), "consumer never owns the provider data module");
}

/// A module alias over an artifact-only module reads that module's exported value.
/// The alias receiver is a namespace: it never reaches the lexical value lookup, so
/// the consumer builds without a `name.unresolved` miss for the alias.
#[test]
fn module_alias_over_artifact_module_reads_exported_value() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "aliasprovider",
        &[],
        &[
            (".telos", "expose .consts\nexpose .main\n"),
            ("consts.telos", "let base = 41\nexport base\n"),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "aliasconsumer",
        &["aliasprovider"],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "import aliasprovider.consts as C\n\nlet answer = C.base + 1\nprint(answer)\n"),
        ],
    );
    let provider = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let consumer = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider), &limits)
        .expect("module alias receiver over an artifact module is not a lexical value miss")
        .bytes;
    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer, &universe, std::slice::from_ref(&provider), &limits).expect("load package chain without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package chain without source");
    assert_eq!(captured.bytes(), b"42\n");
}

/// `Vector<Int, 3>` carries the value argument `3`; it reaches the consumer through
/// the provider's type graph and its paired value graph (P2 §5.1).
#[test]
fn value_type_argument_survives_source_free_package_chain() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "extentprovider",
        &[],
        &[
            (".telos", "expose .shapes\nexpose .main\n"),
            ("shapes.telos", "const corner: Vector<Int, 3> = [3, 5, 7]\nexport corner\n"),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "extentconsumer",
        &["extentprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from extentprovider.shapes import corner\nlet copy: Vector<Int, 3> = corner\nprint(copy)\n",
            ),
        ],
    );
    let provider = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact")
        .bytes;
    let consumer = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider), &limits)
        .expect("build consumer against provider artifact")
        .bytes;
    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer, &universe, std::slice::from_ref(&provider), &limits).expect("load package chain without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package chain without source");
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), "Vector([3, 5, 7])\n");
    let provider_authority = authority_of(&provider, &limits);
    let consumer_authority = authority_of(&consumer, &limits);
    let shapes = module_named(&provider_authority, "shapes");
    let corner: Vec<_> = consumer_authority
        .imports
        .iter()
        .filter(|import| import.local_name.as_ref() == "corner")
        .collect();
    assert_eq!(corner.len(), 1, "one lexical `corner` binding: {:?}", consumer_authority.imports);
    assert_eq!(
        corner[0].target,
        ImportTarget::Binding {
            module: shapes.clone(),
            name: "corner".into(),
        },
        "the value argument's binding resolves to the provider's `corner`",
    );
    assert!(!consumer_authority.modules.contains(&shapes), "consumer never owns the provider shapes module");
}

#[test]
fn cross_project_uuid_version_singleton_reexport_has_consumer_lowering() {
    let scratch = tempfile::tempdir().expect("scratch directory");
    let root = scratch.path().join("packages");
    let _enumdep = package(
        &root,
        "enumdep",
        &[],
        &[
            (".telos", "expose .metadata\nfrom .metadata import UUIDVersion\nexport UUIDVersion\n"),
            ("metadata.telos", include_str!("../../../../packages/uuid/src/metadata.telos")),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "consumer",
        &["enumdep"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from enumdep import UUIDVersion\nlet wrapped: Option<UUIDVersion> = Some(UUIDVersion::Random)\nif not (wrapped === Some(UUIDVersion::Random)) { throw Error(\"singleton mismatch\") }\n",
            ),
        ],
    );

    let compiled = ProgramCompiler::compile_entry_selection(EntrySelection::Project(consumer)).expect("compile cross-project enum singleton lookup");
    let consumer_module = compiled.modules.get(&compiled.entry).expect("compiled consumer entry");
    let source = consumer_module.source_text.as_deref().expect("consumer source retained for compilation");
    let sites = consumer_module
        .lowering
        .associated
        .keys()
        .map(|site| (site.range, site.kind, source.get(site.range.start..site.range.end)))
        .collect::<Vec<_>>();
    let singleton_sites = sites
        .iter()
        .filter(|(range, kind, _)| *kind == LoweringSiteKind::AssociatedLookup && source.get(range.start..range.end) == Some("UUIDVersion::Random"))
        .count();
    assert_eq!(
        singleton_sites, 2,
        "both nested enum singleton lookups need exact lowering: {sites:?}; source={source:?}"
    );
    VM::new_with_output(Box::new(BufferedOutput::new()))
        .run_compiled(&compiled)
        .expect("execute cross-project UUID enum singleton lookup");
}

#[test]
fn diamond_of_package_artifacts_runs_from_artifacts_in_any_dependency_order() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let keys = package(
        &root,
        "keys",
        &[],
        &[
            (".telos", "expose .key\nexpose .main\n"),
            (
                "key.telos",
                "class Key {\n  mut _n: Int\n\n  \n  init Self.call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n",
            ),
            ("main.telos", "print(\"keys loaded\")\n"),
        ],
    );
    // Inside a method a bare `Key(..)` is a send to `self`, so the side
    // packages construct through `Key.call`.
    let side = |name: &str, class: &str, value: u32| {
        let source = format!("from keys.key import Key\n\nclass {class} {{\n  \n  Self.make -> Key {{ Key.call({value}) }}\n}}\n\nexport {class}\n");
        package(
            &root,
            name,
            &["keys"],
            &[
                (".telos", &format!("expose .{name}\nexpose .main\n")),
                (&format!("{name}.telos"), &source),
                ("main.telos", "print(\"side loaded\")\n"),
            ],
        )
    };
    let left = side("left", "Left", 2);
    let right = side("right", "Right", 5);
    let top = package(
        &root,
        "top",
        &["left", "right", "keys"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from left.left import Left\nfrom right.right import Right\n\nlet total = Left.make.value + Right.make.value\nif total != 7 {\n  throw Error(\"diamond total \\(total)\")\n}\nprint(\"diamond total \\(total)\")\n",
            ),
        ],
    );

    let build = |path: &Path, dependencies: &[&Vec<u8>]| {
        let dependencies = dependencies.iter().map(|bytes| (*bytes).clone()).collect::<Vec<_>>();
        build_full_package_telosc(path, &universe, &dependencies, &limits)
            .unwrap_or_else(|error| panic!("build {}: {error}", path.display()))
            .bytes
    };
    let keys = build(&keys, &[]);
    let left = build(&left, &[&keys]);
    let transaction = telos_core::toolchain::ArtifactDecodeTransaction::default();
    let _scope = transaction.enter();
    let right = build(&right, &[&keys]);
    // `left` and `right` were each built beside `keys` alone; `top` admits
    // them together, in an order unrelated to how either was built.
    let top_dir = top.clone();
    let top = build(&top_dir, &[&right, &keys, &left]);
    // F04-E: admission order must not choose canonical authority. A rebuild over the same
    // dependencies in another order observes the same stable authority.
    let top_authority = authority_of(&top, &limits);
    let reordered = build(&top_dir, &[&keys, &left, &right]);
    assert_eq!(
        authority_of(&reordered, &limits),
        top_authority,
        "dependency order must not change canonical authority"
    );
    let unique: std::collections::BTreeSet<_> = top_authority.external_modules.iter().collect();
    assert_eq!(
        unique.len(),
        top_authority.external_modules.len(),
        "each dependency module has one canonical owner"
    );

    // Loading has no package sources available, including transitive ones.
    remove_package_source(&root);
    let missing = load_package_telosc_from_bytes(&top, &universe, &[left.clone(), right.clone()], &limits)
        .err()
        .expect("a missing transitive package must fail admission");
    assert!(
        missing.to_string().contains("package dependency is missing its exact artifact authority"),
        "missing keys dependency: {missing}"
    );
    let duplicate = load_package_telosc_from_bytes(&top, &universe, &[keys.clone(), left.clone(), left.clone(), right.clone()], &limits)
        .err()
        .expect("duplicate package ownership must fail admission");
    assert!(duplicate.to_string().contains("one artifact twice"), "duplicate package admission: {duplicate}");

    // A cached prefix cannot authorize the last, damaged member.
    let mut damaged = right.clone();
    damaged.pop();
    let first_error = |deps: &[Vec<u8>]| {
        load_package_telosc_from_bytes(&top, &universe, deps, &limits)
            .err()
            .expect("invalid prefix must fail admission")
            .to_string()
    };
    let corrupted = [keys.clone(), left.clone(), damaged];
    let error = first_error(&corrupted);
    drop(_scope);
    assert_eq!(error, first_error(&corrupted));
    assert_eq!(missing.to_string(), first_error(&[left.clone(), right.clone()]));
    assert_eq!(duplicate.to_string(), first_error(&[keys.clone(), left.clone(), left.clone(), right.clone()]));
    let _scope = transaction.enter();

    for dependencies in [vec![&keys, &left, &right], vec![&right, &left, &keys]] {
        let dependencies = dependencies.into_iter().cloned().collect::<Vec<_>>();
        let loaded = load_package_telosc_from_bytes(&top, &universe, &dependencies, &limits).expect("load top over its dependency artifacts");
        assert_eq!(loaded.modules(), top_authority.modules, "admitted identity equals build-time authority");
        assert!(loaded.is_executable(), "top artifact carries a portable executable");
        assert_eq!(
            loaded.project,
            telos_modules::package_project_id("top", "0.1.0"),
            "a loaded package is numbered by its package identity"
        );
        let mut vm = universe.new_vm().expect("source-free Universe VM");
        loaded.install_into(&mut vm).expect("dependencies and top initialize from artifacts");
    }
}

/// Authenticated borrowed transport is admission-local, not a receipt for
/// a changed byte slice or a different resource policy.
#[test]
fn borrowed_transport_rejects_mutation_and_stricter_limits() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::section::SectionKind;
    use telos_core::modules::package_executable::load_package_telosc_from_slices;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let project = package(&root, "transportprobe", &[], &[(".telos", "expose .main\n"), ("main.telos", "print(1)\n")]);
    let bytes = build_full_package_telosc(&project, &universe, &[], &limits)
        .expect("build transport probe")
        .bytes;
    remove_package_source(&root);
    let reference = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits).expect("reference admission");
    let mut changed = bytes.clone();
    let container = TeloscContainerView::parse(&bytes, &limits).unwrap();
    let section = container.require_section(SectionKind::Metadata).unwrap();
    let offset = section.as_ptr() as usize - bytes.as_ptr() as usize;
    changed[offset + section.len() - 1] ^= 1;
    assert!(load_package_telosc_from_slices(&changed, &universe, &[], &limits).is_err());
    let strict = ValidationLimits {
        max_artifact_bytes: bytes.len() as u64 - 1,
        ..limits
    };
    assert!(load_package_telosc_from_slices(&bytes, &universe, &[], &strict).is_err());
    let admitted = load_package_telosc_from_slices(&bytes, &universe, &[], &limits).expect("retry exact original transport");
    assert_eq!(admitted.identity, reference.identity);
    assert_eq!(admitted.project, reference.project);
    assert_eq!(admitted.modules(), reference.modules());
    assert_eq!(admitted.is_executable(), reference.is_executable());
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    admitted.install_into(&mut vm).expect("source-free execution after rejected admissions");
}

/// Bilateral operator lowering and source `unsupported()` declines travel as
/// private probe control in schema 4 executables: the reflected orientation
/// answers identically when the package runs from its artifact alone.
#[test]
fn bilateral_decline_and_reflected_orientation_survive_source_free_package_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let source = r#"class Meters {
  mut _amount: Int
  init Self(_ amount: Int) { _amount = amount }
  +(from other: Int) -> Int { return other * 100 + _amount }
}

class Left {
  mut _trace: Int
  init Self() { _trace = 0 }
  mark(_ digit: Int) -> Unit { _trace = _trace * 10 + digit }
  trace -> Int { _trace }
  +(_ other: Right) -> Int {
    let refuse = || { self.mark(1); unsupported() }
    refuse()
    1
  }
}
class Right {
  +(from other: Left) -> Int { other.mark(2); 42 }
}

let left = Left()
let first = 2 + Meters(7)
let second = left + Right()
if first != 207 { unreachable() }
if second != 42 { unreachable() }
if left.trace != 12 { unreachable() }
"#;
    let package = package(&root, "bilateral", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let source_program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile the source program");
    let mut source_vm = universe.new_vm().expect("fresh source VM");
    let source_output = BufferedOutput::new();
    let source_captured = source_output.handle();
    source_vm.set_output(Box::new(source_output));
    source_vm.run_compiled(&source_program).expect("execute source program");
    assert!(source_captured.bytes().is_empty());
    let artifact = build_full_package_telosc(&package, &universe, &[], &limits).expect("build package with bilateral operators");
    std::fs::remove_dir_all(package.join("src")).expect("remove source before loading");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load schema 4 package without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute bilateral package without source");
    assert_eq!(
        captured.bytes(),
        source_captured.bytes(),
        "source and source-free V4 must preserve results and effects"
    );
}

/// opt.artifact.artifact-validation-and-parity: the admitted package really contains the guarded NumberMul site,
/// and its deferred miss survives source removal, not just generic dispatch.
#[test]
fn number_mul_intrinsic_survives_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicOperationV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
fn multiply(_ a: Int, _ b: Int) -> Int { a * b }
print(multiply(7, 9))
print(multiply(4611686018427387904, 4))
print(multiply(100000000000000000000, 3))
print(multiply(3, 100000000000000000000))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rifm6",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let output = BufferedOutput::new();
    let source_captured = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).expect("run source");
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build RIF package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("parse artifact");
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .expect("decode executable");
    let sites = image.semantic_pools.iter().flat_map(|pool| &pool.runtime_intrinsics).collect::<Vec<_>>();
    assert_eq!(sites.len(), 1, "one semantic intrinsic proof");
    assert_eq!(sites[0].operation, PortableRuntimeIntrinsicOperationV1::NumberMul);
    assert_eq!(
        sites[0].coverage,
        telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain
    );
    assert!(
        sites[0].native_anchor.is_none(),
        "package must resolve Universe anchor, not own a native anchor"
    );
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|proto| &proto.code)
            .filter(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 2, .. }))
            .count(),
        1
    );
    std::fs::remove_dir_all(project.join("src")).expect("remove source before admission");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load admitted package");
    let mut vm = universe.new_vm().expect("artifact VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute without source");
    assert_eq!(captured.bytes(), source_captured.bytes());
    assert_eq!(captured.bytes(), b"63\n18446744073709551616\n300000000000000000000\n300000000000000000000\n");
    #[cfg(feature = "runtime-counters")]
    for counters in [&source_vm.runtime_counters.runtime_intrinsic, &vm.runtime_counters.runtime_intrinsic] {
        let mul = counters.operation("NumberMul").expect("observed NumberMul");
        assert_eq!(mul.attempts, 4);
        assert_eq!(mul.fast_hits, 2);
        assert_eq!(mul.slow_lane_hits, 2);
        assert_eq!(mul.representation_misses, 0);
        assert_eq!(mul.generic_fallbacks, 0);
        assert_eq!(mul.allocations, 3);
        assert_eq!(mul.overflow_promotions, 1);
    }
}

/// opt.artifact.artifact-validation-and-parity: both new arithmetic arms survive package serialization and admission.
#[test]
fn m7_add_sub_intrinsics_survive_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicOperationV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
fn add(_ a: Int, _ b: Int) -> Int { a + b }
fn subtract(_ a: Int, _ b: Int) -> Int { a - b }
print(add(7, 9))
print(add(9223372036854775807, 1))
print(add(100000000000000000000, 3))
print(add(3, 100000000000000000000))
print(subtract(7, 9))
print(subtract(-9223372036854775807, 2))
print(subtract(100000000000000000000, 3))
print(subtract(3, 100000000000000000000))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rifm7",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let output = BufferedOutput::new();
    let source_captured = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).expect("run source");
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build RIF package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("parse artifact");
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .expect("decode executable");
    let sites = image.semantic_pools.iter().flat_map(|pool| &pool.runtime_intrinsics).collect::<Vec<_>>();
    assert_eq!(sites.len(), 2, "two semantic intrinsic proofs");
    for operation in [PortableRuntimeIntrinsicOperationV1::NumberAdd, PortableRuntimeIntrinsicOperationV1::NumberSub] {
        let site = sites.iter().find(|site| site.operation == operation).expect("one proof per operation");
        assert!(site.native_anchor.is_none(), "package must resolve Universe anchor, not own a native anchor");
        assert_eq!(
            site.coverage,
            telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain
        );
    }
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|proto| &proto.code)
            .filter(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 2, .. }))
            .count(),
        2
    );
    std::fs::remove_dir_all(project.join("src")).expect("remove source before admission");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load admitted package");
    let mut vm = universe.new_vm().expect("artifact VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute without source");
    assert_eq!(captured.bytes(), source_captured.bytes());
    assert_eq!(
        captured.bytes(),
        b"16\n9223372036854775808\n100000000000000000003\n100000000000000000003\n-2\n-9223372036854775809\n99999999999999999997\n-99999999999999999997\n"
    );
    #[cfg(feature = "runtime-counters")]
    for counters in [&source_vm.runtime_counters.runtime_intrinsic, &vm.runtime_counters.runtime_intrinsic] {
        for operation in ["NumberAdd", "NumberSub"] {
            let counts = counters.operation(operation).expect("observed operation");
            assert_eq!(counts.attempts, 4);
            assert_eq!(counts.fast_hits, 2);
            assert_eq!(counts.slow_lane_hits, 2);
            assert_eq!(counts.representation_misses, 0);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 3);
            assert_eq!(counts.overflow_promotions, 1);
        }
    }
}

/// opt.artifact.artifact-validation-and-parity: selected predicates and Ordering singleton results survive source-free admission.
#[test]
fn m7_predicates_and_ordering_survive_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicOperationV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
fn less(_ a: Int, _ b: Int) -> Bool { a < b }
fn lessEqual(_ a: Int, _ b: Int) -> Bool { a <= b }
fn greater(_ a: Int, _ b: Int) -> Bool { a > b }
fn greaterEqual(_ a: Int, _ b: Int) -> Bool { a >= b }
fn compareInts(_ a: Int, _ b: Int) -> Ordering { a <=> b }
print(less(-2, 7))
print(less(100000000000000000000, 7))
print(lessEqual(2, 2))
print(lessEqual(100000000000000000000, 7))
print(greater(7, -2))
print(greater(7, 100000000000000000000))
print(greaterEqual(2, 2))
print(greaterEqual(7, 100000000000000000000))
print(compareInts(-2, 7))
print(compareInts(7, 7))
print(compareInts(7, -2))
print(compareInts(100000000000000000000, 7))
print(compareInts(7, 100000000000000000000))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rifordering",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let output = BufferedOutput::new();
    let source_captured = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).expect("run source");
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build RIF package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("parse artifact");
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .expect("decode executable");
    let sites = image.semantic_pools.iter().flat_map(|pool| &pool.runtime_intrinsics).collect::<Vec<_>>();
    assert_eq!(sites.len(), 5, "one proof per operation");
    for operation in [
        PortableRuntimeIntrinsicOperationV1::NumberLess,
        PortableRuntimeIntrinsicOperationV1::NumberLessEqual,
        PortableRuntimeIntrinsicOperationV1::NumberGreater,
        PortableRuntimeIntrinsicOperationV1::NumberGreaterEqual,
        PortableRuntimeIntrinsicOperationV1::NumberCompare,
    ] {
        let site = sites.iter().find(|site| site.operation == operation).expect("one proof per operation");
        assert!(site.native_anchor.is_none(), "package must resolve Universe anchor, not own a native anchor");
    }
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|proto| &proto.code)
            .filter(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 2, .. }))
            .count(),
        5
    );
    std::fs::remove_dir_all(project.join("src")).expect("remove source before admission");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load admitted package");
    let mut vm = universe.new_vm().expect("artifact VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute without source");
    assert_eq!(captured.bytes(), source_captured.bytes());
    #[cfg(feature = "runtime-counters")]
    for counters in [&source_vm.runtime_counters.runtime_intrinsic, &vm.runtime_counters.runtime_intrinsic] {
        for operation in ["NumberLess", "NumberLessEqual", "NumberGreater", "NumberGreaterEqual", "NumberCompare"] {
            let counts = counters.operation(operation).expect("observed operation");
            let compare = operation == "NumberCompare";
            assert_eq!(counts.attempts, if compare { 5 } else { 2 });
            assert_eq!(counts.fast_hits, if compare { 3 } else { 1 });
            assert_eq!(counts.slow_lane_hits, if compare { 2 } else { 1 });
            assert_eq!(counts.representation_misses, 0);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 0);
            assert_eq!(
                counts.quickened_sites, counts.attempts,
                "{operation} must reconstruct opt.bytecode.runtime-input-quickening input plans source-free"
            );
        }
    }
}

/// opt.bytecode.predicate-branch-fusion: predicate/branch fusion is reconstructed from admitted logical
/// bytecode rather than serialized as a new portable instruction.
#[test]
fn predicate_branch_fusion_predicate_branch_fusion_survives_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
fn choose(_ a: Int, _ b: Int) -> Int {
  if a < b { return 1 }
  return 0
}
print(choose(2, 3))
print(choose(4, 3))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "riffusedbranch",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );

    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let output = BufferedOutput::new();
    let source_captured = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).expect("run source");

    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build fused-branch package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("parse artifact");
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .expect("decode executable");
    assert!(
        image.prototypes.iter().any(|prototype| {
            prototype.code.windows(2).any(|window| {
                matches!(
                    window,
                    [
                        PortableInstructionV1::TryRuntimeIntrinsic { operands: 2, .. },
                        PortableInstructionV1::JumpIfFalse { operand0: _ }
                    ]
                )
            })
        }),
        "portable artifact must retain logical intrinsic + branch bytecodes"
    );

    std::fs::remove_dir_all(project.join("src")).expect("remove source before admission");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load admitted package");
    let mut vm = universe.new_vm().expect("artifact VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute without source");

    assert_eq!(captured.bytes(), source_captured.bytes());
    assert_eq!(captured.bytes(), b"1\n0\n");
    #[cfg(feature = "runtime-counters")]
    {
        let source_counts = source_vm
            .runtime_counters
            .runtime_intrinsic
            .operation("NumberLess")
            .expect("source NumberLess counters");
        let artifact_counts = vm
            .runtime_counters
            .runtime_intrinsic
            .operation("NumberLess")
            .expect("artifact NumberLess counters");
        for counts in [source_counts, artifact_counts] {
            assert_eq!(counts.attempts, 2);
            assert_eq!(counts.fast_hits, 2);
            assert_eq!(counts.quickened_sites, 2);
            assert_eq!(counts.branch_fusions, 2);
            assert_eq!(counts.representation_misses, 0);
            assert_eq!(counts.generic_fallbacks, 0);
        }
    }
}

/// opt.artifact.artifact-validation-and-parity: guarded Float arithmetic, comparisons and unary getters survive source-free admission.
#[test]
fn m8_float_intrinsics_survive_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicOperationV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
fn add(_ a: Float, _ b: Float) -> Float { a + b }
fn subtract(_ a: Float, _ b: Float) -> Float { a - b }
fn multiply(_ a: Float, _ b: Float) -> Float { a * b }
fn less(_ a: Float, _ b: Float) -> Bool { a < b }
fn lessEqual(_ a: Float, _ b: Float) -> Bool { a <= b }
fn greater(_ a: Float, _ b: Float) -> Bool { a > b }
fn greaterEqual(_ a: Float, _ b: Float) -> Bool { a >= b }
fn compare(_ a: Float, _ b: Float) -> Ordering { a <=> b }
fn finite(_ a: Float) -> Bool { a.isFinite }
fn nan(_ a: Float) -> Bool { a.isNaN }
fn infinite(_ a: Float) -> Bool { a.isInfinite }
fn absolute(_ a: Float) -> Float { a.abs }
print(add(-2.5, 4.0))
print(subtract(-2.5, 4.0))
print(multiply(-2.5, 4.0))
print(less(-2.5, 4.0))
print(lessEqual(-2.5, 4.0))
print(greater(-2.5, 4.0))
print(greaterEqual(-2.5, 4.0))
print(compare(-2.5, 4.0))
print(finite(-2.5))
print(nan(-2.5))
print(infinite(-2.5))
print(absolute(-2.5))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "riffloat",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let output = BufferedOutput::new();
    let source_captured = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).expect("run source");
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build RIF package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("parse artifact");
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .expect("decode executable");
    let sites = image.semantic_pools.iter().flat_map(|pool| &pool.runtime_intrinsics).collect::<Vec<_>>();
    assert_eq!(sites.len(), 12, "one proof per operation");
    for operation in [
        PortableRuntimeIntrinsicOperationV1::NumberAdd,
        PortableRuntimeIntrinsicOperationV1::NumberSub,
        PortableRuntimeIntrinsicOperationV1::NumberMul,
        PortableRuntimeIntrinsicOperationV1::NumberLess,
        PortableRuntimeIntrinsicOperationV1::NumberLessEqual,
        PortableRuntimeIntrinsicOperationV1::NumberGreater,
        PortableRuntimeIntrinsicOperationV1::NumberGreaterEqual,
        PortableRuntimeIntrinsicOperationV1::NumberCompare,
        PortableRuntimeIntrinsicOperationV1::FloatIsFinite,
        PortableRuntimeIntrinsicOperationV1::FloatIsNaN,
        PortableRuntimeIntrinsicOperationV1::FloatIsInfinite,
        PortableRuntimeIntrinsicOperationV1::FloatAbs,
    ] {
        let site = sites.iter().find(|site| site.operation == operation).expect("one proof per operation");
        assert!(site.native_anchor.is_none(), "package must resolve Universe anchor, not own a native anchor");
        use telos_compiler_artifact::executable::semantic::{
            PortableRuntimeIntrinsicFastShapeV1 as Shape, PortableRuntimeRepresentationGuaranteeBasisV1 as Basis, PortableRuntimeRepresentationProofV1 as Proof,
        };
        if matches!(
            operation,
            PortableRuntimeIntrinsicOperationV1::FloatIsFinite
                | PortableRuntimeIntrinsicOperationV1::FloatIsNaN
                | PortableRuntimeIntrinsicOperationV1::FloatIsInfinite
                | PortableRuntimeIntrinsicOperationV1::FloatAbs
        ) {
            assert_eq!(
                site.representation,
                Proof::Guaranteed {
                    shape: Shape::Float,
                    basis: Basis::CanonicalDomain
                }
            );
        } else {
            assert_eq!(site.representation, Proof::Guarded { shape: Shape::FloatFloat });
        }
    }
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|proto| &proto.code)
            .filter(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 2, .. }))
            .count(),
        8
    );
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|proto| &proto.code)
            .filter(|op| matches!(op, PortableInstructionV1::RuntimeIntrinsic { operands: 1, .. }))
            .count(),
        4
    );
    std::fs::remove_dir_all(project.join("src")).expect("remove source before admission");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load admitted package");
    let mut vm = universe.new_vm().expect("artifact VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute without source");
    assert_eq!(captured.bytes(), source_captured.bytes());
    #[cfg(feature = "runtime-counters")]
    for counters in [&source_vm.runtime_counters.runtime_intrinsic, &vm.runtime_counters.runtime_intrinsic] {
        for operation in [
            "NumberAdd",
            "NumberSub",
            "NumberMul",
            "NumberLess",
            "NumberLessEqual",
            "NumberGreater",
            "NumberGreaterEqual",
            "NumberCompare",
            "FloatIsFinite",
            "FloatIsNaN",
            "FloatIsInfinite",
            "FloatAbs",
        ] {
            let counts = counters.operation(operation).expect("observed operation");
            assert_eq!(counts.attempts, 1);
            assert_eq!(counts.fast_hits, 1);
            assert_eq!(counts.representation_misses, 0);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 0);
            assert_eq!(
                counts.quickened_sites, counts.attempts,
                "{operation} must reconstruct opt.bytecode.runtime-input-quickening input plans source-free"
            );
            let expected_guard_elisions = u64::from(matches!(operation, "FloatIsFinite" | "FloatIsNaN" | "FloatIsInfinite" | "FloatAbs"));
            assert_eq!(
                counts.guaranteed_guard_elisions, expected_guard_elisions,
                "{operation} opt.proof.guaranteed-representation-proofs checked-entry guard-elision count"
            );
        }
    }
}

/// opt.proof.guaranteed-representation-proofs: all Bool/Char canonical unary operations preserve the
/// CanonicalDomain basis across package emission and source removal.
#[test]
fn canonical_bool_char_intrinsics_survive_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::{
        PortableRuntimeIntrinsicFastShapeV1 as Shape, PortableRuntimeRepresentationGuaranteeBasisV1 as Basis, PortableRuntimeRepresentationProofV1 as Proof,
    };
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;
    let source = r#"
fn negate(_ a: Bool) -> Bool { not a }
fn point(_ a: Char) -> Int { a.codePoint }
fn width(_ a: Char) -> Int { a.utf8Length }
fn ascii(_ a: Char) -> Bool { a.isAscii }
fn digit(_ a: Char) -> Bool { a.isAsciiDigit }
fn alphabetic(_ a: Char) -> Bool { a.isAsciiAlphabetic }
fn lower(_ a: Char) -> Bool { a.isAsciiLowercase }
fn upper(_ a: Char) -> Bool { a.isAsciiUppercase }
fn alphanumeric(_ a: Char) -> Bool { a.isAsciiAlphanumeric }
fn hexDigit(_ a: Char) -> Bool { a.isAsciiHexDigit }
fn whitespace(_ a: Char) -> Bool { a.isWhitespace }
fn control(_ a: Char) -> Bool { a.isControl }
fn hashChar(_ a: Char) -> Int { a.hash }
print(negate(false))
print(point('é'))
print(width('😀'))
print(ascii('é'))
print(digit('7'))
print(alphabetic('z'))
print(lower('z'))
print(upper('Z'))
print(alphanumeric('7'))
print(hexDigit('F'))
print(whitespace(' '))
print(control('a'))
print(hashChar('é'))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rifcanonicalunary",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).unwrap();
    let mut source_vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let source_capture = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).unwrap();
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).unwrap();
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    let sites: Vec<_> = image.semantic_pools.iter().flat_map(|p| &p.runtime_intrinsics).collect();
    assert_eq!(sites.len(), 13);
    assert!(sites.iter().all(|s| s.native_anchor.is_none()
        && matches!(
            s.representation,
            Proof::Guaranteed {
                shape: Shape::Bool | Shape::Char,
                basis: Basis::CanonicalDomain
            }
        )));
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|p| &p.code)
            .filter(|op| matches!(op, PortableInstructionV1::RuntimeIntrinsic { operands: 1, .. }))
            .count(),
        13
    );
    assert!(
        !image
            .prototypes
            .iter()
            .flat_map(|p| &p.code)
            .any(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { .. }))
    );
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let capture = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(capture.bytes(), source_capture.bytes());
    assert_eq!(capture.bytes(), b"true\n233\n4\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nfalse\n233\n");
    #[cfg(feature = "runtime-counters")]
    for c in [&source_vm.runtime_counters.runtime_intrinsic, &vm.runtime_counters.runtime_intrinsic] {
        assert_eq!(
            (c.attempts, c.fast_hits, c.representation_misses, c.generic_fallbacks, c.allocations),
            (13, 13, 0, 0, 0)
        );
        assert_eq!(
            c.guaranteed_guard_elisions, 13,
            "all Bool/Char CanonicalDomain sites must use checked-entry opt.proof.guaranteed-representation-proofs execution"
        );
    }
}

/// The guarded complete integer domain must be reconstructed from portable
/// proof rows; it is not a runtime observation or a serialized executor.
#[test]
fn complete_int_comparison_survives_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::{
        PortableRuntimeIntrinsicCoverageV1, PortableRuntimeIntrinsicOperationV1, PortableRuntimeRepresentationProofV1,
    };
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;
    let source = r#"
fn lessInt(_ a: Int, _ b: Int) -> Bool { a < b }
fn compareInt(_ a: Int, _ b: Int) -> Ordering { a <=> b }
fn mixed(_ a: Int, _ b: Number) -> Bool { a < b }
print(lessInt(-7,3))
print(lessInt(7,100000000000000000000))
print(lessInt(100000000000000000000,7))
print(lessInt(-100000000000000000000,100000000000000000000))
print(compareInt(100000000000000000000,100000000000000000000))
print(mixed(3,3.5))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "rifintdomain",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).unwrap();
    let mut source_vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let source_capture = output.handle();
    source_vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    source_vm.runtime_counters.reset();
    source_vm.run_compiled(&program).unwrap();
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).unwrap();
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    let sites = image.semantic_pools.iter().flat_map(|p| &p.runtime_intrinsics).collect::<Vec<_>>();
    assert_eq!(sites.len(), 3, "one proof for each selected call");
    for site in sites {
        assert!(matches!(
            site.operation,
            PortableRuntimeIntrinsicOperationV1::NumberLess | PortableRuntimeIntrinsicOperationV1::NumberCompare
        ));
        assert_eq!(site.coverage, PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain);
        assert!(matches!(site.representation, PortableRuntimeRepresentationProofV1::Guarded { .. }));
        assert!(site.native_anchor.is_none());
    }
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|p| &p.code)
            .filter(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 2, .. }))
            .count(),
        3
    );
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), source_capture.bytes());
    #[cfg(feature = "runtime-counters")]
    for counts in [&source_vm.runtime_counters.runtime_intrinsic, &vm.runtime_counters.runtime_intrinsic] {
        let less = counts.operation("NumberLess").unwrap();
        assert_eq!(
            (less.attempts, less.fast_hits, less.slow_lane_hits, less.generic_fallbacks, less.allocations),
            (5, 1, 3, 1, 0)
        );
        let compare = counts.operation("NumberCompare").unwrap();
        assert_eq!(
            (
                compare.attempts,
                compare.fast_hits,
                compare.slow_lane_hits,
                compare.generic_fallbacks,
                compare.allocations
            ),
            (1, 0, 1, 0, 0)
        );
    }
}

/// C9 / schema 10: a package compiled to `.telosc` persists both proven and
/// checked send-site rows, and a source-free load still enforces the checked
/// caller contract of a `Dynamic` send at its result boundary.
#[test]
fn checked_send_site_boundary_survives_source_free_package_loading() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::prototype::PortableSendSiteKindV1;
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V15, PORTABLE_BYTECODE_ABI_V7};
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let source = r#"
class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let leaked = Opaque.pass(Target())
let accepted: Int = leaked.pick(true)
print(accepted)
let rejected: Int = leaked.pick(false)
print(rejected)
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "checkedsites",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );

    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build package");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("package container");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable section"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode executable");
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V15);
    assert_eq!(image.compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V7);
    let sites = image.prototypes.iter().flat_map(|prototype| &prototype.send_sites).collect::<Vec<_>>();
    assert!(sites.iter().any(|site| site.kind == PortableSendSiteKindV1::Proven), "proven rows persist");
    assert!(
        sites.iter().any(|site| matches!(site.kind, PortableSendSiteKindV1::Checked { .. })),
        "checked rows persist"
    );

    std::fs::remove_dir_all(project.join("src")).expect("remove package source");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load package without source");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    let error = loaded.install_into(&mut vm).expect_err("checked site rejects a String result");
    let rendered = format!("{error:?}");
    assert_eq!(captured.bytes(), b"1\n", "the accepted result runs before the rejected one: {rendered}");
    assert!(
        rendered.contains("expected Int, got String as the result of pick(_)"),
        "checked boundary error names the site: {rendered}"
    );
}

/// Matrix case 11: corrupt checked send-site metadata fails closed. The
/// executable codec refuses a contract index outside the prototype's pool
/// and one naming a construction that is not the canonical `Message`.
#[test]
fn corrupt_checked_send_site_contract_fails_artifact_loading_closed() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::prototype::PortableSendSiteKindV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    // The initializer's semantic pool holds two data constructions: the
    // caller `Message` of the checked send and `Point`.
    let source = r#"
data Point(_ x: Int, _ y: Int)
class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let point = Point(1, 2)
let leaked = Opaque.pass(Target())
let accepted: Int = leaked.pick(true)
print(accepted)
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "corruptsites",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build package");
    std::fs::remove_dir_all(project.join("src")).expect("remove package source");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("package container");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("executable section"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode executable");
    let corrupt = |rewrite: &dyn Fn(u32) -> u32| {
        let mut image = image.clone();
        let mut corrupted = 0;
        for site in image.prototypes.iter_mut().flat_map(|prototype| prototype.send_sites.iter_mut()) {
            if let PortableSendSiteKindV1::Checked { construction } = &mut site.kind {
                *construction = rewrite(*construction);
                corrupted += 1;
            }
        }
        assert_eq!(corrupted, 1, "the Dynamic send persisted one checked row");
        image
    };

    let out_of_range = corrupt(&|_| u32::MAX);
    let error = out_of_range.encode().expect_err("the codec refuses an absent contract construction");
    assert!(format!("{error:?}").contains("absent data construction"), "{error:?}");

    let foreign = corrupt(&|construction| {
        assert!(construction <= 1, "two data constructions in the initializer pool");
        1 - construction
    });
    let error = foreign.encode().expect_err("the codec refuses a non-Message caller contract");
    assert!(format!("{error:?}").contains("must reference canonical universe.message::Message"), "{error:?}");

    // The intact artifact still runs its checked site source-free.
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load intact package");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("intact checked site runs");
    assert_eq!(captured.bytes(), b"1\n");
}

#[test]
fn acquired_family_inventory_survives_source_free_loading_and_rejects_forgery() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "familyinventory",
        &[],
        &[
            (
                ".telos",
                "expose .main
",
            ),
            (
                "main.telos",
                r#"
class Vault {
  private read(_ n: Int) -> Int = n + 40
  acquire() -> Dynamic = &self.read(...)
}
let vault = Vault()
let family: Dynamic = vault.acquire()
print(family(2))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish acquired Family");
    let tampered = with_edited_executable(&artifact.bytes, &limits, |image| {
        assert!(
            image
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.code)
                .any(|op| matches!(op, PortableInstructionV1::MakeAcquiredFamily { .. }))
        );
        let row = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.acquired_families)
            .find(|row| !row.members.is_empty())
            .expect("nonempty inventory");
        row.members.clear();
    });
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load acquired Family without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute escaped Family");
    assert_eq!(
        String::from_utf8_lossy(&captured.bytes()),
        "42
"
    );
    let error = load_package_telosc_from_bytes(&tampered, &universe, &[], &limits)
        .err()
        .expect("reject removed acquisition inventory");
    assert!(error.to_string().contains("acquisition inventory disagrees"), "{error}");
}

#[test]
fn conditional_symbolic_rest_family_survives_source_free_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "conditionalrestfamily",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Printable {
  print -> String
}

class User {
  init Self() {}
}

impl Printable for User {
  print -> String { "artifact-rest" }
}

data Box<T>(_ value: T)

impl<T> Box<T>
  where T |= Printable
{
  render(_ prefix: String, *suffixes: String) -> String {
    self.value.print
  }
}

let box = Box(User())
let render: Dynamic = &box.render(_, ...)
print(render("?"))
print(render("?", "!", "."))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish conditional symbolic rest Family");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load conditional rest Family without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free conditional rest Family");
    assert_eq!(captured.bytes(), b"artifact-rest\nartifact-rest\n");
}

#[test]
fn static_family_public_getter_survives_source_free_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        scratch.path(),
        "staticgetter",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const data Counter(_ count: Int)
const counter = Counter(42)
const first = &counter.count
const second = &counter.count
const alias = first
let a: Dynamic = first
let b: Dynamic = second
let c: Dynamic = alias
print(c.get())
print(a === c)
print(a === b)
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish static getter Family");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("admit source-free getter");
    let mut vm = universe.new_vm().expect("source-free Universe");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free getter");
    assert_eq!(captured.bytes(), b"42\ntrue\nfalse\n");
}

#[test]
fn trait_derived_exact_family_survives_source_free_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "traitfamilyartifact",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Printable {
  print -> String
  wrapped() -> String { "[" + self.print + "]" }
}
class User {
  init Self() {}
}
impl Printable for User {
  print -> String = "artifact-user"
}
data Box<T>(_ value: T)
impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "box(" + self.value.print + ")" }
}
class Capture {
  Self.make<T>(_ box: Box<T>) -> Dynamic
    where T |= Printable
  {
    &box.print
  }
}
let user = User()
let witness: Dynamic = &user.print
let defaultFamily: Dynamic = &user.wrapped()
let escapedDerived: Dynamic = Capture.make(Box(user))
print(witness.isExact)
print(witness.get())
print(defaultFamily())
print(escapedDerived.get())
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish trait-derived Family package");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load trait-derived Family without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free trait-derived Families");
    assert_eq!(captured.bytes(), b"true\nartifact-user\n[artifact-user]\nbox(artifact-user)\n");
}

#[test]
fn trait_derived_family_artifact_rejects_forged_trait_invocation() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "traitfamilyforgery",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Marked {
  marker -> String
}
class User {
  init Self() {}
}
impl Marked for User {
  marker -> String = "ok"
}
let user = User()
let f: Dynamic = &user.marker
print(f.get())
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish trait-derived Family package");

    let forged_oob = with_edited_executable(&artifact.bytes, &limits, |image| {
        let mut touched = false;
        for prototype in &mut image.prototypes {
            for op in &mut prototype.code {
                if let PortableInstructionV1::MakeTraitBoundMethod { operand0 } = op {
                    *operand0 = u16::MAX;
                    touched = true;
                }
            }
        }
        assert!(touched, "expected MakeTraitBoundMethod instruction in published artifact");
    });

    let forged_default_flag = with_edited_executable(&artifact.bytes, &limits, |image| {
        let row = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.trait_invocations)
            .next()
            .expect("expected trait_invocations row");
        row.selection_is_trait_default = !row.selection_is_trait_default;
    });

    let forged_slot = with_edited_executable(&artifact.bytes, &limits, |image| {
        let row = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.trait_invocations)
            .next()
            .expect("expected trait_invocations row");
        row.requirement_slot = row.requirement_slot.wrapping_add(77);
    });

    let forged_duplicate_slot = with_edited_executable(&artifact.bytes, &limits, |image| {
        let row = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.trait_invocations)
            .next()
            .expect("expected trait_invocations row");
        row.requirement_slots.push(row.requirement_slots[0].clone());
    });

    let forged_source = with_edited_executable(&artifact.bytes, &limits, |image| {
        let row = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.trait_invocations)
            .next()
            .expect("expected trait_invocations row");
        row.source_impl.local_id = u32::MAX;
    });

    remove_package_source(&project);

    let err_oob = load_package_telosc_from_bytes(&forged_oob, &universe, &[], &limits)
        .err()
        .expect("out-of-bounds trait invocation reference must fail closed");
    assert!(err_oob.to_string().contains("trait invocation"), "{err_oob}");

    let err_default = load_package_telosc_from_bytes(&forged_default_flag, &universe, &[], &limits)
        .err()
        .expect("forged trait-default mode must fail closed");
    assert!(err_default.to_string().contains("trait-default"), "{err_default}");

    let err_slot = load_package_telosc_from_bytes(&forged_slot, &universe, &[], &limits)
        .err()
        .expect("mismatched requirement slot must fail closed");
    assert!(err_slot.to_string().contains("requirement slot"), "{err_slot}");

    let err_duplicate = load_package_telosc_from_bytes(&forged_duplicate_slot, &universe, &[], &limits)
        .err()
        .expect("duplicate requirement slot must fail closed");
    assert!(err_duplicate.to_string().contains("duplicated"), "{err_duplicate}");

    let err_source = load_package_telosc_from_bytes(&forged_source, &universe, &[], &limits)
        .err()
        .expect("unknown conformance owner must fail closed");
    assert!(err_source.to_string().contains("not a conformance of the admitted world"), "{err_source}");
}

#[test]
fn cross_module_exported_families_survive_source_free_loading_and_preserve_authority() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "crossmodulefamilies",
        &[],
        &[
            (".telos", "expose .provider\nexpose .main\n"),
            (
                "provider.telos",
                r#"
export trait Labelled {
  label -> String
  framed() -> String { "<" + self.label + ">" }
}

export class SecretHolder {
  init Self() {}
  private secret(_ x: Int) -> Int { x + 100 }
  grantSecret() -> Dynamic { &self.secret(_) }
}

impl Labelled for SecretHolder {
  label -> String = "cross-module"
}

export class Scaler {
  init Self() {}
  scale(_ value: Int) -> Int { value * 2 }
  scale(_ value: Int, factor: Int) -> Int { value * factor }
  capture() -> Dynamic { &self.scale(...) }
}

export fn captureModuleScale() -> Dynamic { Scaler().capture() }
export fn captureTraitDefault(_ holder: SecretHolder) -> Dynamic { &holder.framed() }
"#,
            ),
            (
                "main.telos",
                r#"
from .provider import Labelled, SecretHolder, captureModuleScale(), captureTraitDefault(_)

let holder = SecretHolder()
let privateFamily: Dynamic = holder.grantSecret()
let moduleFamily: Dynamic = captureModuleScale()
let traitFamily: Dynamic = captureTraitDefault(holder)
let directTraitFamily: Dynamic = &holder.label

print(privateFamily(7))
print(moduleFamily(6))
print(moduleFamily(6, factor: 4))
print(traitFamily())
print(directTraitFamily.get())
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish cross-module Family package");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load cross-module Family package source-free");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute cross-module Families source-free");
    assert_eq!(captured.bytes(), b"107\n12\n24\n<cross-module>\ncross-module\n");
}

#[test]
fn trait_pattern_family_roundtrips_and_rejects_missing_evidence() {
    use super::modules_package_chain_support::with_edited_executable;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "traitpatternfamily",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Tagged {
  tag -> Int
  tag(_ value: Int) -> Int { self.tag + value }
}
class User {
  init Self() {}
  tag(_ first: Int, _ second: Int) -> Int { first + second }
}
impl Tagged for User {
  tag -> Int = 10
}
let user = User()
let family: Dynamic = &user.tag...
print(family.get())
print(family(32))
print(family(20, 22))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish pattern trait Family");
    let missing = with_edited_executable(&artifact.bytes, &limits, |image| {
        assert_eq!(image.compatibility.executable_schema, 17);
        let pool = image
            .semantic_pools
            .iter_mut()
            .find(|pool| !pool.trait_family_members.is_empty())
            .expect("trait member evidence");
        assert_eq!(pool.trait_family_members.len(), 2);
        pool.trait_family_members.pop();
    });
    let wrong_layout = with_edited_executable(&artifact.bytes, &limits, |image| {
        let pool = image.semantic_pools.iter_mut().find(|pool| !pool.trait_family_members.is_empty()).unwrap();
        let index = pool.trait_family_members[0].invocation as usize;
        let invocation = &mut pool.trait_invocations[index];
        invocation.requirement_slot += 100;
        for slot in &mut invocation.requirement_slots {
            slot.slot += 100;
        }
    });
    remove_package_source(&project);
    let error = load_package_telosc_from_bytes(&wrong_layout, &universe, &[], &limits)
        .err()
        .expect("forged requirement layout must fail closed");
    assert!(error.to_string().contains("trait Family requirement layout"), "{error}");
    let error = load_package_telosc_from_bytes(&missing, &universe, &[], &limits)
        .err()
        .expect("missing trait member evidence must fail closed");
    assert!(error.to_string().contains("trait Family evidence inventory"), "{error}");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load trait pattern Family source-free");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute pattern trait Family");
    assert_eq!(captured.bytes(), b"10\n42\n42\n");
}

#[test]
fn trait_pattern_family_escaped_generic_and_rest_survive_source_free_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "traitpatternescape",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Formatter {
  format(_ prefix: String, *items: String) -> String
}
class Joiner {
  init Self() {}
}
impl Formatter for Joiner {
  format(_ prefix: String, *items: String) -> String { prefix }
}
trait Printable {
  print -> String
}
class User {
  init Self() {}
}
impl Printable for User {
  print -> String = "ada"
}
data Box<T>(_ value: T)
impl<T> Printable for Box<T> where T |= Printable {
  print -> String { "box(" + self.value.print + ")" }
}
class Capture {
  Self.make<T>(_ box: Box<T>) -> Dynamic where T |= Printable {
    &box.print...
  }
}
let joiner = Joiner()
let restFamily: Dynamic = &joiner.format(...)
let escaped: Dynamic = Capture.make(Box(User()))
print(restFamily("head", "one", "two"))
print(escaped.get())
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish escaped trait pattern Families");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load escaped trait pattern Families");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute escaped trait pattern Families");
    assert_eq!(captured.bytes(), b"head\nbox(ada)\n");
}

#[test]
fn assumed_exact_family_survives_source_free_loading_and_rejects_forged_slot() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "assumedfamily",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Tagged {
  tag -> Int
  add(_ value: Int) -> Int { self.tag + value }
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag -> Int = 10
}
class Capture {
  Self.make<T>(_ value: T) -> Dynamic where T |= Tagged { &value.add(_) }
}
let family: Dynamic = Capture.make(User())
print(family(32))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish assumed Family");
    let forged = with_edited_executable(&artifact.bytes, &limits, |image| {
        assert_eq!(image.compatibility.executable_schema, 18);
        let (pool, row) = image
            .prototypes
            .iter()
            .find_map(|prototype| {
                prototype.code.iter().find_map(|op| match op {
                    PortableInstructionV1::MakeAssumedFamily { operand0 } => Some((prototype.semantics.0 as usize, *operand0 as usize)),
                    _ => None,
                })
            })
            .expect("assumed acquisition opcode");
        image.semantic_pools[pool].trait_requirement_invocations[row].requirement_slot += 100;
    });
    remove_package_source(&project);
    let error = load_package_telosc_from_bytes(&forged, &universe, &[], &limits)
        .err()
        .expect("forged assumed witness slot must fail closed");
    assert!(error.to_string().contains("assumed Family evidence"), "{error}");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load assumed Family without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute assumed Family");
    assert_eq!(captured.bytes(), b"42\n");
}

#[test]
fn generalized_assumed_abstract_class_and_existential_families_survive_source_free_loading() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "genfamilies",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Tagged {
  tag -> Int
  tag(_ delta: Int) -> Int { self.tag + delta }
  selfRef -> Dynamic { &self.tag... }
}
trait Factory {
  Self.make -> Int
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag -> Int = 10
}
impl Factory for User {
  Self.make -> Int = 7
}
class Capture {
  Self.assumedPattern<T>(_ value: T) -> Dynamic where T |= Tagged { &value.tag... }
  Self.classSide<T>() -> Dynamic where T |= Factory { &T.make }
  Self.existentialExact(_ value: any Tagged) -> Dynamic { &value.tag }
  Self.existentialPattern(_ value: any Tagged) -> Dynamic { &value.tag... }
}
let user = User()
let ap: Dynamic = Capture.assumedPattern(user)
let cs: Dynamic = Capture.classSide<User>()
let sr: Dynamic = user.selfRef
let ex: any Tagged = user
let ee: Dynamic = Capture.existentialExact(ex)
let ep: Dynamic = Capture.existentialPattern(ex)
print(ap.get())
print(ap(32))
print(cs.get())
print(sr(5))
print(ee.get())
print(ep(12))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish generalized Families");
    let forged_assumed_pattern = with_edited_executable(&artifact.bytes, &limits, |image| {
        assert_eq!(image.compatibility.executable_schema, 19);
        let pool = image
            .semantic_pools
            .iter_mut()
            .find(|pool| !pool.assumed_family_members.is_empty())
            .expect("assumed pattern member evidence");
        pool.assumed_family_members.pop();
    });
    let forged_existential_exact = with_edited_executable(&artifact.bytes, &limits, |image| {
        let (pool, row) = image
            .prototypes
            .iter()
            .find_map(|prototype| {
                prototype.code.iter().find_map(|op| match op {
                    PortableInstructionV1::MakeExistentialFamily { operand0 } => Some((prototype.semantics.0 as usize, *operand0 as usize)),
                    _ => None,
                })
            })
            .expect("existential acquisition opcode");
        image.semantic_pools[pool].existential_requirement_invocations[row].erases_self_result = true;
    });
    let forged_existential_pattern = with_edited_executable(&artifact.bytes, &limits, |image| {
        let pool = image
            .semantic_pools
            .iter_mut()
            .find(|pool| !pool.existential_family_members.is_empty())
            .expect("existential pattern member evidence");
        pool.existential_family_members.pop();
    });
    remove_package_source(&project);
    let err = load_package_telosc_from_bytes(&forged_assumed_pattern, &universe, &[], &limits)
        .err()
        .expect("missing assumed pattern evidence must fail closed");
    assert!(err.to_string().contains("trait Family evidence inventory"), "{err}");
    let err = load_package_telosc_from_bytes(&forged_existential_exact, &universe, &[], &limits)
        .err()
        .expect("forged existential erases_self_result must fail closed");
    assert!(err.to_string().contains("existential Family evidence"), "{err}");
    let err = load_package_telosc_from_bytes(&forged_existential_pattern, &universe, &[], &limits)
        .err()
        .expect("missing existential pattern evidence must fail closed");
    assert!(err.to_string().contains("trait Family evidence inventory"), "{err}");

    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load generalized Families without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute generalized Families");
    assert_eq!(captured.bytes(), b"10\n42\n7\n15\n10\n22\n");
}

#[test]
fn source_wrapper_bytes_size_certified_wrapper_survives_source_free_package_loading() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicAuthorityV1;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "wrapperbytes",
        &[],
        &[
            (
                ".telos",
                "expose .main
",
            ),
            (
                "main.telos",
                r#"
fn sizeOf(_ bytes: Bytes) -> Int {
  bytes.size
}
let empty = Bytes.fromString("")
let hello = Bytes.fromString("hello")
let mut buf = Bytes.fromString("abcd")
buf.set(0, 65)
print(sizeOf(empty))
print(sizeOf(hello))
print(sizeOf(buf))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish wrapperbytes");

    let tampered_digest = with_edited_executable(&artifact.bytes, &limits, |image| {
        let mut saw_certified_wrapper = false;
        for pool in &mut image.semantic_pools {
            if pool
                .runtime_intrinsics
                .iter()
                .any(|site| matches!(site.authority, PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. }))
            {
                saw_certified_wrapper = true;
            }
            for cert in &mut pool.runtime_intrinsic_wrapper_certificates {
                cert.body_digest[0] ^= 0xff;
            }
        }
        assert!(saw_certified_wrapper, "package must emit CertifiedWrapper site");
        assert!(
            image
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.code)
                .any(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 1, .. })),
            "package must emit TryRuntimeIntrinsic"
        );
    });

    remove_package_source(&project);

    let err = load_package_telosc_from_bytes(&tampered_digest, &universe, &[], &limits)
        .err()
        .expect("tampered wrapper certificate digest must fail source-free admission");
    assert!(err.to_string().contains("wrapper certificate"), "{err}");

    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load wrapperbytes source-free");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute wrapperbytes source-free");
    assert_eq!(captured.bytes(), b"0\n5\n4\n");
    #[cfg(feature = "runtime-counters")]
    {
        let op = vm.runtime_counters.runtime_intrinsic.operation("BytesSize").expect("BytesSize counters");
        assert_eq!(op.attempts, 3);
        assert_eq!(op.fast_hits, 3);
        assert_eq!(op.wrapper_elisions, 3);
        assert_eq!(op.wrapper_policy_denials, 0);
        assert_eq!(op.representation_misses, 0);
        assert_eq!(op.generic_fallbacks, 0);
        assert_eq!(op.allocations, 0);
    }
}

#[test]
fn option_presence_option_presence_survives_source_free_package_loading() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicOperationV1;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "optionpresence",
        &[],
        &[
            (
                ".telos",
                "expose .main
",
            ),
            (
                "main.telos",
                r#"
fn checkSome(_ a: Option<Int>) -> Bool { a.isSome }
fn checkNone(_ a: Option<Int>) -> Bool { a.isNone }
let someVal: Option<Int> = Some(7)
let noneVal: Option<Int> = None
print(checkSome(someVal))
print(checkSome(noneVal))
print(checkNone(someVal))
print(checkNone(noneVal))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish optionpresence");
    let _ = with_edited_executable(&artifact.bytes, &limits, |image| {
        let ops: Vec<_> = image
            .semantic_pools
            .iter()
            .flat_map(|pool| pool.runtime_intrinsics.iter().map(|site| site.operation.clone()))
            .collect();
        assert!(
            ops.contains(&PortableRuntimeIntrinsicOperationV1::OptionIsSome),
            "missing OptionIsSome: {ops:?}"
        );
        assert!(
            ops.contains(&PortableRuntimeIntrinsicOperationV1::OptionIsNone),
            "missing OptionIsNone: {ops:?}"
        );
        assert!(
            image
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.code)
                .any(|op| matches!(op, PortableInstructionV1::TryRuntimeIntrinsic { operands: 1, .. })),
            "package must emit TryRuntimeIntrinsic for Option presence"
        );
    });

    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load optionpresence source-free");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute optionpresence source-free");
    assert_eq!(captured.bytes(), b"true\nfalse\nfalse\ntrue\n");
    #[cfg(feature = "runtime-counters")]
    {
        let some_op = vm.runtime_counters.runtime_intrinsic.operation("OptionIsSome").expect("OptionIsSome");
        let none_op = vm.runtime_counters.runtime_intrinsic.operation("OptionIsNone").expect("OptionIsNone");
        assert_eq!(some_op.attempts, 2);
        assert_eq!(some_op.fast_hits, 2);
        assert_eq!(some_op.generic_fallbacks, 0);
        assert_eq!(some_op.allocations, 0);
        assert_eq!(none_op.attempts, 2);
        assert_eq!(none_op.fast_hits, 2);
        assert_eq!(none_op.generic_fallbacks, 0);
        assert_eq!(none_op.allocations, 0);
    }
}

#[test]
fn structural_collection_generic_collection_size_wrappers_survive_source_free_package_loading() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeIntrinsicAuthorityV1, PortableRuntimeIntrinsicOperationV1};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "genericwrappers",
        &[],
        &[
            (
                ".telos",
                "expose .main
",
            ),
            (
                "main.telos",
                r#"
fn listLen(_ xs: List<Int>) -> Int { xs.size }
fn arrayLen(_ xs: Array<String>) -> Int { xs.size }
fn sliceLen(_ xs: Slice<Int>) -> Int { xs.size }
fn vecLen(_ xs: Vector<Int, 4>) -> Int { xs.size }
let xs: Array<Int> = [10, 20, 30]
let list: List<Int> = [1, 2]
let slice = xs.slice(1..3)
let vec: Vector<Int, 4> = <Int, 4>[1, 2, 3, 4]
print(listLen(list))
print(arrayLen(["a", "b", "c", "d"]))
print(sliceLen(slice))
print(vecLen(vec))
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish genericwrappers");
    let tampered = with_edited_executable(&artifact.bytes, &limits, |image| {
        let ops: Vec<_> = image
            .semantic_pools
            .iter()
            .flat_map(|pool| {
                pool.runtime_intrinsics
                    .iter()
                    .filter(|site| matches!(site.authority, PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. }))
                    .map(|site| site.operation.clone())
            })
            .collect();
        for expected in [
            PortableRuntimeIntrinsicOperationV1::ListLength,
            PortableRuntimeIntrinsicOperationV1::ArrayLength,
            PortableRuntimeIntrinsicOperationV1::SliceLength,
            PortableRuntimeIntrinsicOperationV1::VectorLength,
        ] {
            assert!(ops.contains(&expected), "missing CertifiedWrapper {expected:?}: {ops:?}");
        }
        for pool in &mut image.semantic_pools {
            for cert in &mut pool.runtime_intrinsic_wrapper_certificates {
                cert.body_digest[0] ^= 0xff;
            }
        }
    });

    remove_package_source(&project);
    let err = load_package_telosc_from_bytes(&tampered, &universe, &[], &limits)
        .err()
        .expect("tampered generic wrapper certificate must fail closed");
    assert!(err.to_string().contains("wrapper certificate"), "{err}");

    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load genericwrappers source-free");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    loaded.install_into(&mut vm).expect("execute genericwrappers source-free");
    assert_eq!(captured.bytes(), b"2\n4\n2\n4\n");
    #[cfg(feature = "runtime-counters")]
    {
        for op_name in ["ListLength", "ArrayLength", "SliceLength", "VectorLength"] {
            let op = vm
                .runtime_counters
                .runtime_intrinsic
                .operation(op_name)
                .unwrap_or_else(|| panic!("missing {op_name} counters"));
            assert_eq!(op.attempts, 1, "{op_name}");
            assert_eq!(op.fast_hits, 1, "{op_name}");
            assert_eq!(op.wrapper_elisions, 1, "{op_name}");
            assert_eq!(op.generic_fallbacks, 0, "{op_name}");
            assert_eq!(op.allocations, 0, "{op_name}");
        }
    }
}

#[test]
fn structural_collection_collection_indexing_intrinsics_survive_source_free_execution() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "genericindexers",
        &[],
        &[
            (
                ".telos",
                "expose .main
",
            ),
            (
                "main.telos",
                r#"
let bytes = Bytes.fromString("ABC")
let list: List<Int> = [10, 20, 30]
let array: Array<Int> = [40, 50, 60]
let vec: Vector<Int, 3> = <Int, 3>[70, 80, 90]
let slice = array.slice(1..3)
print(bytes.at(1))
print(list.at(2))
print(array.at(0))
print(vec.at(1))
print(slice.at(1))
print(slice[0])
"#,
            ),
        ],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish genericindexers");
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load genericindexers source-free");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute genericindexers source-free");
    assert_eq!(captured.bytes(), b"66\n30\n40\nSome(80)\n60\n50\n");
}

#[test]
fn tuple_open_receiver_executes_from_portable_package() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleat",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const key: Int = 0
type Both = (Int, *: String, ready: Bool, **: Symbol)
fn firstOf(_ t: Both) -> Option<Int> { t.at(0) }
class Probe {
    readFirst(_ t: Both) -> Option<Int> { t.at(0) }
    Self.read(_ t: Both, _ index: Int) -> Option<Int | String | Bool | Symbol> {
        let literal = t.at(0)
        let signed = t.at(-1)
        let fromConstant = t.at(key)
        t.at(index)
    }
}
let hit = Probe.read((7, "text", ready: true, extra: #tail), -1)
let miss = Probe.read((7, ready: false), 9)
print(hit is Option<Int | String | Bool | Symbol>)
print(miss is Option<Int | String | Bool | Symbol>)
print(hit is Option<Symbol>)
print(miss is Option<Never>)
print(firstOf((7, "text", ready: true, extra: #tail)) is Option<Int>)
print(Probe().readFirst((7, ready: false)) is Option<Int>)
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish open Tuple owner specialization");
    {
        use telos_compiler_artifact::{
            container::TeloscContainerView,
            section::SectionKind,
            semantic::world::{CallableTupleAtKeyV1, SemanticWorldV4},
        };
        let view = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
        let world = SemanticWorldV4::decode(view.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
        let keys: Vec<_> = world.callable_analyses.iter().flat_map(|a| &a.tuple_at.0).map(|row| &row.key).collect();
        assert!(keys.iter().any(|key| matches!(key, CallableTupleAtKeyV1::Literal { .. })));
        assert!(keys.iter().any(|key| matches!(key, CallableTupleAtKeyV1::SignedLiteral { .. })));
        assert!(keys.iter().any(|key| matches!(key, CallableTupleAtKeyV1::ModuleConstant { .. })));
        assert!(keys.iter().any(|key| matches!(key, CallableTupleAtKeyV1::Runtime)));
    }
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit open Tuple owner recipe without package source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute relocated open Tuple owner recipe");
    assert_eq!(captured.bytes(), b"true\ntrue\nfalse\nfalse\ntrue\ntrue\n");
    if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_some() {
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }
}

#[test]
fn tuple_unqualified_static_key_calls_survive_source_free_package() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "statickeycall",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor
type Row = (Int, String, ready: Bool)
fn staticAt<I: Int>(_ value: Row) -> Option<Row::At<I>> {
  return value.at(I)
}
let row = (42, "tail", ready: true)
let first = staticAt<0>(row)
let last = staticAt<-1>(row)
let missing = staticAt<100>(row)
print(first == Some(42) and last == Some(true) and missing == Option<Never>::None)
print(TypeDescriptor(of: first) == TypeDescriptor(of: Option<Int>::Some(0)) and
  TypeDescriptor(of: last) == TypeDescriptor(of: Option<Bool>::Some(false)) and
  TypeDescriptor(of: missing) == TypeDescriptor(of: Option<Never>::None))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish static generic module calls");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("source-free static generic call admission");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute static key calls");
    assert_eq!(captured.bytes(), b"true\ntrue\n");
}

#[test]
fn tuple_v47_checked_pack_forwarding_survives_source_free_package() {
    use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
    use telos_compiler_artifact::digest::ArtifactDigest;
    use telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V47;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "checkedpacksite",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
fn replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> {
    return complete(***value)
}
fn combine(_ p: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, String, name: Symbol, ready: Bool) {
    return complete(*p, **l)
}
let mixed = combine((42, "tail"), (name: #key, ready: true))
let forwarded = replay(mixed)
print(mixed == (42, "tail", name: #key, ready: true) and forwarded == mixed)
print(TypeDescriptor(of: mixed) == TypeDescriptor.reflect<(Int, String, name: Symbol, ready: Bool)>() and
    TypeDescriptor(of: forwarded) == TypeDescriptor.reflect<(Int, String, name: Symbol, ready: Bool)>())
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish checked pack sites");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V47);
    let count = image
        .prototypes
        .iter()
        .map(|prototype| {
            prototype
                .resolved_call_environments
                .iter()
                .filter(|site| matches!(prototype.code.get(site.instruction as usize), Some(I::InvokePack { .. })))
                .count()
        })
        .sum::<usize>();
    assert_eq!(count, 2, "mixed and symbolic pack sites");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let mut stripped = image.clone();
    for prototype in &mut stripped.prototypes {
        prototype
            .resolved_call_environments
            .retain(|site| !matches!(prototype.code.get(site.instruction as usize), Some(I::InvokePack { .. })));
    }
    let payload = stripped.encode().expect("structurally valid image without pack attachments");
    let mut header = container.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in container.directory() {
        let section = if entry.kind == SectionKind::Executable {
            payload.clone()
        } else {
            container.require_section(entry.kind).unwrap().to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    let error = load_package_telosc_from_bytes(&builder.build().unwrap(), &universe, &[], &limits)
        .err()
        .expect("source-free admission must reject stripped checked pack attachments");
    assert!(format!("{error:?}").contains("mandatory checked pack environment"), "{error:?}");
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("source-free checked pack admission");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute checked pack forwarding");
    assert_eq!(captured.bytes(), b"true\ntrue\n");
}

/// V48 must authenticate the actual foreign receiver producer even if an
/// alternative module exposes exactly the same selector and generic contract.
#[test]
fn tuple_v48_foreign_provider_source_denied_and_receiver_substitution() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V48, instruction::PortableInstructionV1 as I, module::PortableLinkedReadV1};
    use telos_type_meta::identity::StableCallableOwnerRef;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = if let Some(path) = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH") {
        telos_core::modules::canonical_artifact::load_universe_telosc(std::path::Path::new(&path), &limits).expect("load explicit qualification Universe")
    } else {
        assert!(
            std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_none(),
            "source-denied qualification requires an explicit Universe artifact"
        );
        full_universe(&limits, scratch.path())
    };
    let provider_source = "export fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }";
    let project = package(
        &scratch.path().join("packages"),
        "foreignpacksite",
        &[],
        &[
            (".telos", "expose .provider\nexpose .alternate\nexpose .main\n"),
            ("provider.telos", provider_source),
            ("alternate.telos", provider_source),
            (
                "main.telos",
                r#"
import .provider as api
import .alternate as alternate
from universe.reflect.type_descriptor import TypeDescriptor

fn replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> {
    return api.complete(***value)
}
fn alternateReplay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> {
    return alternate.complete(***value)
}
let mixed = (42, "tail", name: #key, ready: true)
let forwarded = replay(mixed)
let other = alternateReplay(mixed)
print(forwarded == mixed and other == mixed)
print(TypeDescriptor(of: forwarded) == TypeDescriptor.reflect<(Int, String, name: Symbol, ready: Bool)>())
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish foreign checked pack sites");
    let forged = with_edited_executable(&built.bytes, &limits, |image| {
        assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V48);
        assert!(image.requires_executable_schema_v48());
        let mut sites = Vec::new();
        for (index, prototype) in image.prototypes.iter().enumerate() {
            let pool = &image.semantic_pools[prototype.semantics.0 as usize];
            for site in &prototype.resolved_call_environments {
                if !matches!(prototype.code.get(site.instruction as usize), Some(I::InvokePack { .. })) {
                    continue;
                }
                let environment = &pool.call_environments[site.environment as usize];
                let StableCallableOwnerRef::Declaration(owner) = &environment.callable.owner else {
                    panic!("checked module pack must select a declaration-owned provider");
                };
                sites.push((index, owner.module.clone()));
            }
        }
        assert_eq!(sites.len(), 2, "one forwarded pack call per lexical provider");
        let (index, provider) = sites
            .iter()
            .find(|(_, module)| module.path.last().is_some_and(|name| name.as_ref() == "provider"))
            .expect("checked provider call");
        let (_, alternate) = sites
            .iter()
            .find(|(_, module)| module.path.last().is_some_and(|name| name.as_ref() == "alternate"))
            .expect("checked alternate call");
        assert_ne!(provider, alternate);
        let prototype = &image.prototypes[*index];
        let source = &image.source_maps[prototype.source.0 as usize];
        let module = image.modules.iter().find(|module| module.identity == source.module).expect("lexical module");
        let linked_slot = |target| {
            let index = module
                .linked_reads
                .iter()
                .position(|read| matches!(read, PortableLinkedReadV1::Module { module } if module == target))
                .expect("finalized module read");
            u16::try_from(index).unwrap()
        };
        let provider_read = linked_slot(provider);
        let alternate_read = linked_slot(alternate);
        let prototype = &mut image.prototypes[*index];
        let reads: Vec<_> = prototype
            .code
            .iter_mut()
            .filter(|op| matches!(op, I::GetLinked { operand0 } if *operand0 == provider_read))
            .collect();
        assert_eq!(reads.len(), 1, "one actual provider receiver producer");
        *reads.into_iter().next().unwrap() = I::GetLinked { operand0: alternate_read };
        // Keep the original provider's linked-read row and semantic recipe:
        // wire validation is structurally satisfied; P7 must reject the flow.
    });
    remove_package_source(&project);
    let error = load_package_telosc_from_bytes(&forged, &universe, &[], &limits)
        .err()
        .expect("source-denied admission must reject a substituted provider receiver");
    assert!(
        format!("{error:?}").contains("checked module receiver differs from the canonical callable provider"),
        "{error:?}"
    );
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit original source-free V48 package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute foreign pack forwarding without source");
    assert_eq!(captured.bytes(), b"true\ntrue\n");
}

#[test]
fn tuple_v46_scalar_arguments_survive_source_free_package() {
    use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
    use telos_compiler_artifact::digest::ArtifactDigest;
    use telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V46;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "scalarrestsite",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor

fn positional<*Ts>(*values: *Ts) -> Tuple<*Ts> = values
fn labeled<**Ls>(**values: **Ls) -> Tuple<**Ls> = values
let pos = positional(1, true)
let lab = labeled(name: #n, ready: true)
print(TypeDescriptor(of: pos) == TypeDescriptor.reflect<(Int, Bool)>())
print(TypeDescriptor(of: lab) == TypeDescriptor.reflect<(name: Symbol, ready: Bool)>())
class Capture {
    capture(_ head: Int, ***tail: Any) -> (***: Any) = tail
    probe(_ flag: Bool, _ spare: Bool) -> (***: Any) = self.capture(0, ready: flag, trace: true)
}
let direct = Capture().capture(1, ready: true, trace: false)
let through = Capture().probe(true, false)
let cached = Capture().probe(false, true)
print(TypeDescriptor(of: direct) == TypeDescriptor.reflect<(ready: Bool, trace: Bool)>())
print(TypeDescriptor(of: through) == TypeDescriptor.reflect<(ready: Bool, trace: Bool)>())
print(TypeDescriptor(of: cached) == TypeDescriptor.reflect<(ready: Bool, trace: Bool)>())
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish checked scalar rest sites");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V46);
    let sites = image
        .prototypes
        .iter()
        .flat_map(|prototype| prototype.send_sites.iter())
        .filter_map(|site| site.actual_scalar_arguments.as_ref())
        .collect::<Vec<_>>();
    let (generic, ordinary): (Vec<_>, Vec<_>) = sites.into_iter().partition(|row| row.contributions.len() == 2);
    assert_eq!(generic.len(), 2, "both solved generic lanes require checked operands");
    assert!(generic.iter().all(|row| row.contributions.iter().all(|slot| slot.recipe.is_some())));
    assert_eq!(
        ordinary.len(),
        2,
        "direct literal and immutable parameter rest witnesses: {:?}",
        image
            .prototypes
            .iter()
            .map(|p| (&p.owner, p.send_sites.iter().filter(|s| s.actual_scalar_arguments.is_some()).count()))
            .collect::<Vec<_>>()
    );
    assert!(ordinary.iter().all(|row| row.contributions.len() == 3
        && row.contributions[1].label.as_deref() == Some("ready")
        && row.contributions.iter().all(|slot| slot.recipe.is_some())));
    std::fs::remove_dir_all(project.join("src")).unwrap();

    // Mutations remain structurally valid: rebuild the enclosing container
    // and its digests so rejection exercises the core proof boundary.
    for mutation in 0..4 {
        let mut hostile = image.clone();
        if mutation == 3 {
            let body = hostile
                .prototypes
                .iter_mut()
                .find(|p| {
                    p.send_sites
                        .iter()
                        .any(|s| s.actual_scalar_arguments.as_ref().is_some_and(|row| row.contributions.len() == 2))
                })
                .unwrap();
            let mut ips = body
                .send_sites
                .iter()
                .filter(|s| s.actual_scalar_arguments.as_ref().is_some_and(|row| row.contributions.len() == 2))
                .map(|s| s.instruction as usize);
            let (first, second) = (ips.next().unwrap(), ips.next().unwrap());
            let I::InvokeSpecialized { operand2: foreign, .. } = body.code[second] else {
                panic!("missing labeled specialization")
            };
            let I::InvokeSpecialized { operand2, .. } = &mut body.code[first] else {
                panic!("missing positional specialization")
            };
            assert_ne!(*operand2, foreign);
            *operand2 = foreign;
        } else {
            let body = hostile
                .prototypes
                .iter_mut()
                .find(|p| {
                    matches!(p.owner, telos_compiler_artifact::executable::prototype::PrototypeOwnerV1::Callable { .. })
                        && p.send_sites.iter().any(|s| s.actual_scalar_arguments.is_some())
                        && p.code.iter().any(|op| matches!(op, I::GetLocal { operand0: 1 }))
                })
                .expect("parameter-producing callable");
            let site = body.send_sites.iter_mut().find(|s| s.actual_scalar_arguments.is_some()).unwrap();
            let row = site.actual_scalar_arguments.as_mut().unwrap();
            match mutation {
                0 => row.contributions[1].recipe = row.contributions[0].recipe,
                1 => row.expression = u32::MAX,
                2 => {
                    let op = body.code.iter_mut().find(|op| matches!(op, I::GetLocal { operand0: 1 })).unwrap();
                    *op = I::GetLocal { operand0: 2 };
                }
                _ => unreachable!(),
            }
        }
        let payload = hostile.encode().expect("structurally valid hostile image");
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                payload.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        let bytes = builder.build().unwrap();
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .unwrap_or_else(|| panic!("mutation {mutation} admitted"));
        assert!(
            format!("{error:?}").contains("actual scalar argument authority"),
            "mutation {mutation}: {error:?}"
        );
    }
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit V46 without package source");
    use telos_core::compiler::lib::ProductOptimizationMode;
    for mode in [ProductOptimizationMode::Disabled, ProductOptimizationMode::Enabled] {
        let mut vm = universe.new_vm().unwrap();
        vm.product_optimization_mode = mode;
        let output = BufferedOutput::new();
        let captured = output.handle();
        vm.set_output(Box::new(output));
        loaded.install_into(&mut vm).expect("execute V46 package");
        assert_eq!(captured.bytes(), b"true\ntrue\ntrue\ntrue\ntrue\n", "runtime type identity in {mode:?}");
    }
}

#[test]
fn tuple_literal_parameter_site_survives_portable_package() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V40;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletuplesite",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.read(_ t: (Int, Int)) -> Option<Int> { t.at(0) }
}
print(Probe.read((7, 8)))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish checked Tuple literal parameter site");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    let sites: Vec<_> = image
        .prototypes
        .iter()
        .flat_map(|p| &p.send_sites)
        .filter_map(|site| site.tuple_at.as_ref())
        .collect();
    assert_eq!(sites.len(), 1, "one authenticated literal parameter send");
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V40);
    assert_eq!(sites[0].receiver_slot, 1);
    assert_eq!(sites[0].literal_bits, 0);
    image.encode().expect("round trip V40 site");
    let mut older = image.clone();
    older.compatibility.executable_schema = 39;
    assert!(older.encode().is_err(), "must not downgrade an authenticated site");
    let mut corrupt = image.clone();
    corrupt
        .prototypes
        .iter_mut()
        .flat_map(|p| &mut p.send_sites)
        .find_map(|s| s.tuple_at.as_mut())
        .unwrap()
        .payload = u32::MAX;
    assert!(corrupt.encode().is_err(), "must reject missing recipe");

    std::fs::remove_dir_all(project.join("src")).unwrap();
    // Rebuild complete containers with valid digests; these must be
    // rejected by semantic/executable authority, not just checksum failure.
    use telos_compiler_artifact::container::TeloscContainerBuilder;
    use telos_compiler_artifact::digest::ArtifactDigest;
    use telos_compiler_artifact::executable::constant::ConstantRecipeV1;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    for mutation in 0..7 {
        let mut hostile = image.clone();
        let prototype = hostile
            .prototypes
            .iter_mut()
            .find(|p| p.send_sites.iter().any(|s| s.tuple_at.is_some()))
            .unwrap();
        let site = prototype.send_sites.iter_mut().find(|s| s.tuple_at.is_some()).unwrap();
        let row = site.tuple_at.as_mut().unwrap();
        match mutation {
            0 => row.expression = u32::MAX,
            1 => row.receiver_slot = 2,
            2 => row.literal_bits = 1,
            3 => row.payload = row.receiver,
            4 => row.result = row.payload,
            5 => {
                let PortableInstructionV1::Constant { operand0 } = prototype.code[1] else {
                    panic!("expected literal producer")
                };
                hostile.constants[prototype.constants[usize::from(operand0)].0 as usize] = ConstantRecipeV1::Integer { bits: 1 };
            }
            6 => prototype.spans[1].start = prototype.spans[1].end,
            _ => unreachable!(),
        }
        let payload = hostile.encode().expect("structurally valid hostile executable");
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                payload.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        let bytes = builder.build().unwrap();
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .unwrap_or_else(|| panic!("mutation {mutation} was admitted"));
        assert!(
            format!("{error:?}").contains("Tuple at native result authority"),
            "mutation {mutation}: {error:?}"
        );
    }
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit V40 site without package source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute authenticated Tuple site");
    assert_eq!(captured.bytes(), b"Some(7)\n");
}

#[test]
fn tuple_mandatory_precise_result_survives_portable_package() {
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::semantic::world::{CallableTupleAtResultV1, SemanticWorldV4};
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        section::SectionKind,
    };
    use telos_type_meta::allocation::AllocationBudget;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleprecise",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const key: Int = 1
class Probe {
    Self.read(_ t: (Int, String, Int)) -> Option<Int> {
        let first = t.at(0)
        let second = t.at(key)
        let third = t.at(-1)
        second
        third
        first
    }
    Self.miss(_ t: (Int, String)) -> Option<Never> { t.at(2) }
}
let hit = Probe.read((7, "text", 42))
let miss = Probe.miss((7, "text"))
print(hit)
print(miss)
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("publish mandatory precise Tuple result");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    assert_eq!(
        world
            .callable_analyses
            .iter()
            .flat_map(|a| &a.tuple_at.0)
            .filter(|row| matches!(row.result, CallableTupleAtResultV1::RequiredResolved { .. }))
            .count(),
        4
    );
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.prototypes.iter().flat_map(|p| &p.send_sites).filter(|s| s.tuple_at.is_some()).count(), 4);
    std::fs::remove_dir_all(project.join("src")).unwrap();
    for mutation in 0..3 {
        let mut hostile = image.clone();
        let mut sites = hostile.prototypes.iter_mut().flat_map(|p| &mut p.send_sites).filter(|s| s.tuple_at.is_some());
        sites.next().unwrap().tuple_at = None;
        if mutation != 0 {
            for site in sites {
                site.tuple_at = None;
            }
        }
        if mutation == 2 {
            hostile.compatibility.executable_schema = 39;
        }
        let payload = hostile.encode().expect("structurally valid missing-site image");
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let (version, section) = if entry.kind == SectionKind::Executable {
                (hostile.compatibility.executable_schema, payload.clone())
            } else {
                (entry.schema_version, container.require_section(entry.kind).unwrap().to_vec())
            };
            builder.add_section(entry.kind, version, entry.flags, section);
        }
        let bytes = builder.build().unwrap();
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .unwrap_or_else(|| panic!("missing-site mutation {mutation} admitted"));
        assert!(format!("{error:?}").contains("mandatory Tuple at result"), "mutation {mutation}: {error:?}");
    }
    // Removing the semantic obligation cannot turn a published precise
    // expression into an ordinary broad call. Check this independently of
    // the executable census, including erasure of the entire V62 row.
    let mut old_world_bytes = world.encode().unwrap();
    old_world_bytes[..4].copy_from_slice(&61u32.to_le_bytes());
    assert!(SemanticWorldV4::decode(&old_world_bytes, &limits).is_err());
    let mut no_sites = image.clone();
    for site in no_sites.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
        site.tuple_at = None;
    }
    let no_sites_bytes = no_sites.encode().unwrap();
    let rebuild = |world_bytes: &[u8], executable_bytes: &[u8]| {
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        header.semantic_digest = ArtifactDigest::digest_domain(telos_compiler_artifact::digest::DOMAIN_SEMANTIC_WORLD, world_bytes);
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = match entry.kind {
                SectionKind::SemanticWorld => world_bytes.to_vec(),
                SectionKind::Executable => executable_bytes.to_vec(),
                _ => container.require_section(entry.kind).unwrap().to_vec(),
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        builder.build().unwrap()
    };
    // All mutations preserve the number of obligations and descriptors.
    for mutation in 0..3 {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
        let mut hostile = image.clone();
        let body = hostile
            .prototypes
            .iter_mut()
            .find(|p| p.send_sites.iter().filter(|s| s.tuple_at.is_some()).count() == 3)
            .unwrap();
        if mutation == 2 {
            // Both locals are Option<Int>, but returning the third changes 7 to 42.
            let load = body
                .code
                .iter_mut()
                .rev()
                .find_map(|op| match op {
                    Op::GetLocal { operand0 } => Some(operand0),
                    _ => None,
                })
                .unwrap();
            assert_eq!(*load, 2);
            *load = 4;
        } else if mutation == 0 {
            let slot = body
                .code
                .iter_mut()
                .find_map(|op| match op {
                    Op::SetLocal { operand0 } => Some(operand0),
                    _ => None,
                })
                .unwrap();
            *slot = 1;
        } else {
            let mut sites = body.send_sites.iter_mut().filter_map(|s| s.tuple_at.as_mut());
            std::mem::swap(sites.next().unwrap(), sites.next().unwrap());
        }
        let bytes = rebuild(&world.encode().unwrap(), &hostile.encode().unwrap());
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .expect("invalid lookup sequence admitted");
        assert!(format!("{error:?}").contains("mandatory Tuple at result sequence"), "{error:?}");
    }
    // Keep both instruction count and stack effects. A different getter
    // on the same magnitude must fail before the package can run.
    {
        use telos_compiler_artifact::executable::constant::ConstantRecipeV1;
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
        let mut hostile = image.clone();
        let body = hostile
            .prototypes
            .iter_mut()
            .find(|p| p.send_sites.iter().filter(|s| s.tuple_at.is_some()).count() == 3)
            .unwrap();
        let (getter_ip, _) = body
            .code
            .iter()
            .enumerate()
            .find_map(|(ip, op)| match op {
                Op::Invoke { operand0: 0, operand1 }
                    if matches!(&hostile.constants[body.constants[usize::from(*operand1)].0 as usize],
                        ConstantRecipeV1::Symbol { text } if text == "-") =>
                {
                    Some((ip, *operand1))
                }
                _ => None,
            })
            .expect("unary minus getter");
        let replacement = u32::try_from(hostile.constants.len()).unwrap();
        hostile.constants.push(ConstantRecipeV1::Symbol { text: "+".into() });
        let operand1 = u16::try_from(body.constants.len()).unwrap();
        body.constants.push(telos_compiler_artifact::executable::prototype::ConstantId(replacement));
        body.code[getter_ip] = Op::Invoke { operand0: 0, operand1 };
        let bytes = rebuild(&world.encode().unwrap(), &hostile.encode().unwrap());
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .expect("substituted unary getter admitted");
        // Selector identity is authenticated when mapping the producer to
        // its checked expression, before the signed-key-specific proof runs.
        let detail = format!("{error:?}");
        assert!(
            detail.contains("Tuple at native result authority") && detail.contains("mandatory Tuple at result sequence disagrees with checked producers"),
            "{error:?}"
        );
    }
    for remove_row in [false, true] {
        let mut hostile = world.clone();
        for analysis in &mut hostile.callable_analyses {
            if remove_row {
                analysis
                    .tuple_at
                    .0
                    .retain(|row| !matches!(row.result, CallableTupleAtResultV1::RequiredResolved { .. }));
            } else {
                for row in &mut analysis.tuple_at.0 {
                    if let CallableTupleAtResultV1::RequiredResolved {
                        payload,
                        result,
                        presence,
                        slot,
                    } = row.result.clone()
                    {
                        row.result = CallableTupleAtResultV1::Resolved {
                            payload,
                            result,
                            presence,
                            slot,
                        };
                    }
                }
            }
        }
        let bytes = rebuild(&hostile.encode().expect("structurally valid erased semantic rows"), &no_sites_bytes);
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .unwrap_or_else(|| panic!("semantic obligation erasure (remove_row={remove_row}) admitted"));
        assert!(
            format!("{error:?}").contains("mandatory Tuple at result obligation missing"),
            "remove_row={remove_row}: {error:?}"
        );
    }
    // Swap the two otherwise shape-compatible class method bodies. Their
    // prototype labels/ordinals/recipes are untouched, but their actual
    // installation owners no longer agree with those labels.
    {
        use telos_compiler_artifact::executable::constant::{ConstantRecipeV1, MethodBodyV1};
        let mut hostile = image.clone();
        let method_constants: Vec<_> = hostile
            .constants
            .iter()
            .enumerate()
            .filter_map(|(index, constant)| {
                let ConstantRecipeV1::Method { recipe } = constant else {
                    return None;
                };
                let MethodBodyV1::Closure { template } = recipe.body else {
                    return None;
                };
                let ConstantRecipeV1::ClosureTemplate { prototype, .. } = hostile.constants.get(template.0 as usize)? else {
                    return None;
                };
                hostile
                    .prototypes
                    .get(prototype.0 as usize)?
                    .send_sites
                    .iter()
                    .any(|site| site.tuple_at.is_some())
                    .then_some((index, template))
            })
            .collect();
        assert_eq!(method_constants.len(), 2);
        let [(first, first_template), (second, second_template)] = method_constants.as_slice() else {
            unreachable!()
        };
        if let ConstantRecipeV1::Method { recipe } = &mut hostile.constants[*first] {
            recipe.body = MethodBodyV1::Closure { template: *second_template };
        }
        if let ConstantRecipeV1::Method { recipe } = &mut hostile.constants[*second] {
            recipe.body = MethodBodyV1::Closure { template: *first_template };
        }
        let bytes = rebuild(&world.encode().unwrap(), &hostile.encode().expect("shape-compatible swapped method bodies"));
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .expect("swapped callable installations must reject");
        assert!(
            format!("{error:?}").contains("no exact callable installation"),
            "installation mutation: {error:?}"
        );
    }
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit precise source-free package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute mandatory precise sites");
    assert_eq!(captured.bytes(), b"Some(7)\nNone\n");
    // Inspect actual specialized carriers rather than printed payloads alone.
    let module = vm
        .module_registry
        .iter()
        .find_map(|(_, entry)| {
            let object = vm.heap.module(entry.object);
            object.get(vm.interner.find("hit")?).map(|_| entry.object)
        })
        .expect("package module containing precise result");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    let exact = |name| {
        vm.adt_registry
            .specialization(vm.runtime_sum_specialization_of(read(name)).unwrap())
            .unwrap()
            .exact_type
    };
    for (name, expected) in [("hit", "Int"), ("miss", "Never")] {
        let args = telos_core::typing::inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact(name)).unwrap();
        let [telos_core::typing::RuntimeStaticArgument::Term(payload)] = args.as_slice() else {
            panic!("invalid Option payload {args:?}")
        };
        assert_eq!(
            telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, *payload),
            expected
        );
    }
}

#[test]
fn tuple_package_checks_slot_authority_without_source() {
    use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
    use telos_compiler_artifact::digest::ArtifactDigest;
    use telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V41;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleprojection",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.branch(_ flag: Bool, _ left: ((Int, Int), Bool), _ right: (value: Int,)) -> Int {
        if flag { left.0.1 } else { right.value }
    }
    Self.first(_ t: (Int, ready: Bool)) -> Int { t.0 }
    Self.ready(_ t: (Int, ready: Bool)) -> Bool { t.ready }
    Self.chain(_ t: ((Int, Int), Bool)) -> Int { t.0.1 }
    Self.common(_ t: (Int, Bool) | (String, Bool)) -> Int | String { t.0 }
    Self.alias(_ t: (Int, Bool), _ other: (Int, Bool)) -> Int {
        let unused = other
        let value = t
        value.0
    }
}
print(Probe.branch(true, ((1, 11), true), (value: 22,)))
print(Probe.branch(false, ((1, 11), true), (value: 22,)))
print(Probe.first((7, ready: true)))
print(Probe.ready((7, ready: true)))
print(Probe.chain(((5, 6), true)))
print(Probe.alias((8, true), (99, false)))
print(Probe.common((9, true)))
print(Probe.common(("shared", false)))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).unwrap();
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V41);
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|p| &p.code)
            .filter(|op| matches!(op, Op::GetTupleSlot { .. }))
            .count(),
        9
    );
    std::fs::remove_dir_all(project.join("src")).unwrap();
    for mutation in 0..9 {
        let mut hostile = image.clone();
        let prototype = hostile
            .prototypes
            .iter_mut()
            .find(|p| {
                if mutation < 4 {
                    matches!(p.code.get(1), Some(Op::GetTupleSlot { labeled: true, .. }))
                } else if mutation < 6 {
                    p.code.iter().any(|op| matches!(op, Op::ReserveScratchLocal { operand0: 4 }))
                } else {
                    matches!(p.code.get(1), Some(Op::JumpIfFalse { .. })) && p.code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. }))
                }
            })
            .unwrap();
        match mutation {
            0 => prototype.code[1] = Op::GetTupleSlot { labeled: false, index: 0 },
            1 => {
                prototype.code[1] = Op::GetTupleSlot {
                    labeled: true,
                    index: u32::MAX,
                }
            }
            2 => prototype.code[0] = Op::GetLocal { operand0: 0 },
            3 => prototype.spans[1].start = prototype.spans[1].end,
            4 => {
                let load = prototype.code.iter_mut().find(|op| matches!(op, Op::GetLocal { operand0: 4 })).unwrap();
                *load = Op::GetLocal { operand0: 3 };
            }
            5 => {
                let store = prototype.code.iter_mut().find(|op| matches!(op, Op::SetLocal { operand0: 4 })).unwrap();
                *store = Op::SetLocal { operand0: 3 };
            }
            6 => prototype.code[2] = Op::GetLocal { operand0: 3 },
            // Both paths retain a valid stack height, but the false edge
            // no longer reaches the checked second receiver.
            7 => prototype.code[1] = Op::JumpIfFalse { operand0: 0 },
            8 => prototype.code[0] = Op::GetLocal { operand0: 2 },
            _ => unreachable!(),
        }
        let payload = hostile.encode().unwrap();
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                payload.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        let bytes = builder.build().unwrap();
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .unwrap_or_else(|| panic!("projection mutation {mutation} admitted"));
        assert!(format!("{error:?}").contains("Tuple projection authority"), "{error:?}");
    }
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"11\n22\n7\ntrue\n6\n8\n9\nshared\n");
}

#[test]
fn tuple_reified_and_conditional_package() {
    use telos_compiler_artifact::executable::{
        image::{ExecutableImageLimitsV1, ExecutableImageV1},
        prototype::PrototypeOwnerV1,
        semantic::PortableRuntimeTypeRecipeV1,
    };
    use telos_compiler_artifact::semantic::world::{CallableTupleAtResultV1 as R, SEMANTIC_WORLD_SCHEMA_V63, SemanticWorldV4};
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        section::SectionKind,
    };
    use telos_type_meta::allocation::AllocationBudget;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletuplereified",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.staticAt<I: Int>(_ t: (Int, String, ready: Bool)) -> Option<(Int, String, ready: Bool)::At<I>> {
        let result = t.at(I)
        return result
    }
    Self.pick<T>(_ t: (T, String)) -> Option<(T, String)::At<0>> { t.at(0) }
    Self.miss<T>(_ t: (T, String)) -> Option<(T, String)::At<2>> { t.at(2) }
    Self.last<T>(_ t: (T, String)) -> Option<(T, String)::At<-1>> { t.at(-1) }
    Self.choose(_ flag: Bool, _ t: (Int, String, Int)) -> Option<Int> {
        let first = t.at(0)
        let last = t.at(-1)
        if flag { first } else { last }
    }
}
let staticZero = Probe.staticAt<0>((7, "text", ready: true))
let staticOne = Probe.staticAt<1>((7, "text", ready: true))
let staticLast = Probe.staticAt<-1>((7, "text", ready: true))
let staticMissing = Probe.staticAt<100>((7, "text", ready: true))
print(staticZero)
print(staticOne)
print(staticLast)
print(staticMissing)
let reifiedTupleNumber = Probe.pick<Int>((7, "text"))
let reifiedTupleBoolean = Probe.pick<Bool>((true, "text"))
let reifiedTupleMiss = Probe.miss<Int>((7, "text"))
let reifiedTupleLast = Probe.last<Bool>((true, "text"))
print(reifiedTupleNumber is Option<Int>)
print(reifiedTupleBoolean is Option<Bool>)
print(reifiedTupleMiss)
print(reifiedTupleLast)
print(Probe.choose(true, (7, "text", 42)))
print(Probe.choose(false, (7, "text", 42)))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).unwrap();
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world_bytes = container.require_section(SectionKind::SemanticWorld).unwrap();
    let world = SemanticWorldV4::decode(world_bytes, &limits).unwrap();
    // Fixed-shape generic tuples `(T, String)` resolve structurally; `staticAt<I>` remains `RequiredSymbolic`.
    assert_eq!(
        world
            .callable_analyses
            .iter()
            .flat_map(|a| &a.tuple_at.0)
            .filter(|row| matches!(row.result, R::RequiredSymbolic { .. }))
            .count(),
        1
    );
    let executable_bytes = container.require_section(SectionKind::Executable).unwrap();
    let image = ExecutableImageV1::decode(
        executable_bytes,
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    let pick = image
        .prototypes
        .iter()
        .position(|p| {
            matches!(&p.owner, PrototypeOwnerV1::Callable { callable }
        if callable.selector.as_ref() == "pick(_)")
        })
        .unwrap();
    let mut old = world_bytes.to_vec();
    old[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V63.to_le_bytes());
    assert!(SemanticWorldV4::decode(&old, &limits).is_err(), "V63 must reject mandatory symbolic results");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let rebuild = |world_bytes: &[u8], executable_bytes: &[u8]| {
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        header.semantic_digest = ArtifactDigest::digest_domain(telos_compiler_artifact::digest::DOMAIN_SEMANTIC_WORLD, world_bytes);
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = match entry.kind {
                SectionKind::SemanticWorld => world_bytes.to_vec(),
                SectionKind::Executable => executable_bytes.to_vec(),
                _ => container.require_section(entry.kind).unwrap().to_vec(),
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        builder.build().unwrap()
    };
    let dependent = image
        .prototypes
        .iter()
        .position(|p| {
            matches!(&p.owner, PrototypeOwnerV1::Callable { callable }
        if callable.selector.as_ref() == "staticAt(_)")
        })
        .unwrap();
    for mutation in 0..4 {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
        let mut hostile = image.clone();
        let prototype = &mut hostile.prototypes[dependent];
        let at = prototype.send_sites.iter_mut().find_map(|s| s.tuple_at.as_mut()).unwrap();
        let expected = if mutation == 3 {
            let op = prototype.code.iter_mut().find(|op| matches!(op, Op::LoadTypeParameterClass { .. })).unwrap();
            *op = Op::GetLocal { operand0: 1 };
            "sequence disagrees with checked producers"
        } else if mutation == 2 {
            let pool = &mut hostile.semantic_pools[prototype.semantics.0 as usize];
            let index = prototype
                .code
                .iter()
                .find_map(|op| match op {
                    Op::LoadTypeParameterClass { operand0 } => Some(*operand0 as usize),
                    _ => None,
                })
                .unwrap();
            pool.type_parameter_class_receivers[index].index += 1;
            "actual bytecode receiver, key or selector disagrees"
        } else if mutation == 1 {
            let root = &mut hostile.semantic_pools[prototype.semantics.0 as usize].exact_value_types[at.key as usize];
            let PortableRuntimeTypeRecipeV1::Template { ty } = *root else {
                panic!("expected parameter key template");
            };
            *root = PortableRuntimeTypeRecipeV1::Closed { ty };
            "wrong substitution mode"
        } else {
            at.literal_bits = 1;
            "parameter slot or key disagrees"
        };
        let error = load_package_telosc_from_bytes(&rebuild(world_bytes, &hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("forged static key admitted");
        assert!(format!("{error:?}").contains(expected), "{error:?}");
    }
    let mut missing = image.clone();
    missing.prototypes[pick].send_sites.iter_mut().find(|s| s.tuple_at.is_some()).unwrap().tuple_at = None;
    let missing_bytes = missing.encode().unwrap();
    let error = load_package_telosc_from_bytes(&rebuild(world_bytes, &missing_bytes), &universe, &[], &limits)
        .err()
        .expect("missing symbolic descriptor admitted");
    assert!(format!("{error:?}").contains("mandatory Tuple at result"), "{error:?}");
    for remove_row in [false, true] {
        let mut hostile = world.clone();
        for analysis in &mut hostile.callable_analyses {
            if remove_row {
                analysis.tuple_at.0.retain(|row| !matches!(row.result, R::RequiredSymbolic { .. }));
            } else {
                for row in &mut analysis.tuple_at.0 {
                    if let R::RequiredSymbolic { payload, result } = row.result.clone() {
                        row.result = R::Symbolic { payload, result };
                    }
                }
            }
        }
        let bytes = rebuild(&hostile.encode().unwrap(), &missing_bytes);
        let error = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits)
            .err()
            .expect("symbolic publication obligation erasure admitted");
        assert!(format!("{error:?}").contains("mandatory Tuple at result obligation missing"), "{error:?}");
    }
    // Identical canonical type digest is insufficient if a dependent root
    // is relabeled as Closed rather than Template.
    let mut hostile = image.clone();
    let prototype = &hostile.prototypes[pick];
    let at = prototype.send_sites.iter().find_map(|s| s.tuple_at.clone()).unwrap();
    let root = &mut hostile.semantic_pools[prototype.semantics.0 as usize].exact_value_types[at.payload as usize];
    let PortableRuntimeTypeRecipeV1::Template { ty } = *root else {
        panic!("expected dependent payload recipe");
    };
    *root = PortableRuntimeTypeRecipeV1::Closed { ty };
    let error = load_package_telosc_from_bytes(&rebuild(world_bytes, &hostile.encode().unwrap()), &universe, &[], &limits)
        .err()
        .expect("closed substitution-mode forgery admitted");
    assert!(format!("{error:?}").contains("wrong substitution mode"), "{error:?}");
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(
        captured.bytes(),
        b"Some(7)\nSome(text)\nSome(true)\nNone\ntrue\ntrue\nNone\nSome(text)\nSome(7)\nSome(42)\n"
    );
    // Membership alone does not establish the exact retained Option carrier.
    let module = vm
        .module_registry
        .iter()
        .find_map(|(_, entry)| vm.heap.module(entry.object).get(vm.interner.find("reifiedTupleNumber")?).map(|_| entry.object))
        .expect("package module containing reified results");
    for (name, expected) in [
        ("staticZero", "Int"),
        ("staticOne", "String"),
        ("staticLast", "Bool"),
        ("staticMissing", "Never"),
        ("reifiedTupleNumber", "Int"),
        ("reifiedTupleBoolean", "Bool"),
        ("reifiedTupleMiss", "Never"),
        ("reifiedTupleLast", "String"),
    ] {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let specialization = vm
            .runtime_sum_specialization_of(value)
            .unwrap_or_else(|| panic!("missing specialization for {name}: {value:?}"));
        let exact = vm.adt_registry.specialization(specialization).unwrap().exact_type;
        let args = telos_core::typing::inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact).unwrap();
        let [telos_core::typing::RuntimeStaticArgument::Term(payload)] = args.as_slice() else {
            panic!("invalid Option payload {args:?}");
        };
        assert_eq!(
            telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, *payload),
            expected
        );
    }
}

#[test]
fn tuple_variadic_package() {
    use telos_compiler_artifact::{
        container::TeloscContainerView,
        section::SectionKind,
        semantic::world::{CallableTupleAtResultV1, SemanticWorldV4},
    };
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletuplevariadic",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.prefix<*Ps>(_ t: (Int, *Ps)) -> Option<(Int, *Ps)::At<1>> { t.at(1) }
    Self.suffix<*Ps>(_ t: (*Ps, String)) -> Option<(*Ps, String)::At<-1>> { t.at(-1) }
    Self.mixed<*Ps, **Ls>(_ t: (Int, *Ps, **Ls)) -> Option<(Int, *Ps, **Ls)::At<-1>> { t.at(-1) }
    Self.head<T, *Ps>(_ t: (T, *Ps)) -> Option<(T, *Ps)::At<0>> { t.at(0) }
    Self.firstOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<0>> { t.at(0) }
    Self.lastOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<-1>> { t.at(-1) }
    Self.forward<***Fs>(_ t: Tuple<***Fs>) -> Option<Tuple<***Fs>::At<0>> { Probe.firstOf(t) }
    Self.forwardLast<***Fs>(_ t: Tuple<***Fs>) -> Option<Tuple<***Fs>::At<-1>> { Probe.lastOf<***Fs>(t) }
    Self.secondOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<1>> { t.at(1) }
    Self.openFirst(_ t: (Int, *: String, ready: Bool)) -> Option<Int> { Probe.firstOf(t) }
    Self.openSecond(_ t: (Int, *: String, ready: Bool, **: Symbol)) -> Option<String | Bool> { Probe.secondOf(t) }
    Self.openLastBoth(_ t: (Int, *: String, ready: Bool, **: Symbol)) -> Option<Bool | Symbol> { Probe.lastOf(t) }
    Self.openLast(_ t: (Int, *: String, ready: Bool)) -> Option<Bool> { Probe.lastOf(t) }
}
let variadicEmptyFirst = Probe.firstOf<***()>(())
let variadicEmptyLast = Probe.lastOf<***()>(())
let variadicPositional = Probe.firstOf<***(Int, String)>((7, "text"))
let variadicLabeled = Probe.firstOf<***(tag: Bool,)>((tag: true,))
let variadicMixedFirst = Probe.firstOf<***(Int, tag: Bool)>((7, tag: true))
let variadicMixedLast = Probe.lastOf<***(Int, tag: Bool)>((7, tag: true))
print(variadicEmptyFirst)
print(variadicEmptyLast)
print(variadicPositional)
print(variadicLabeled)
print(variadicMixedFirst)
print(variadicMixedLast)
let inferredEmpty = Probe.firstOf(())
let inferredPositional = Probe.firstOf((7, "text"))
let inferredLabeled = Probe.lastOf((tag: true,))
let inferredMixedFirst = Probe.firstOf((7, tag: true))
let inferredMixedLast = Probe.lastOf((7, tag: true))
print(inferredEmpty)
print(inferredPositional)
print(inferredLabeled)
print(inferredMixedFirst)
print(inferredMixedLast)
let openFirst = Probe.openFirst((7, "text", ready: true))
let openLast = Probe.openLast((7, ready: false))
print(openFirst)
print(openLast)
let variableSecondA = Probe.openSecond((7, "text", ready: true))
let variableSecondB = Probe.openSecond((7, ready: false, extra: #tail))
let variableLastA = Probe.openLastBoth((7, ready: false))
let variableLastB = Probe.openLastBoth((7, "text", ready: true, extra: #tail))
print(variableSecondA)
print(variableSecondB)
print(variableLastA)
print(variableLastB)
let forwardedEmpty = Probe.forward(())
let forwardedMixed = Probe.forward((7, tag: true))
let forwardedLast = Probe.forwardLast((7, tag: true))
print(forwardedEmpty)
print(forwardedMixed)
print(forwardedLast)
let concatEmpty = Probe.prefix<*()>((7,))
let concatPrefix = Probe.prefix<*(String,)>((7, "text"))
let concatSuffix = Probe.suffix<*(Int,)>((7, "text"))
let concatMixed = Probe.mixed<*(String,)>((7, "text", tag: true))
let concatHead = Probe.head<Bool, *(String,)>((false, "text"))
print(concatEmpty)
print(concatPrefix)
print(concatSuffix)
print(concatMixed)
print(concatHead)
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build variadic Tuple result package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    assert_eq!(
        world
            .callable_analyses
            .iter()
            .flat_map(|a| &a.tuple_at.0)
            .filter(|row| matches!(row.result, CallableTupleAtResultV1::RequiredSymbolic { .. }))
            .count(),
        7
    );
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"None\nNone\nSome(7)\nSome(true)\nSome(7)\nSome(true)\nNone\nSome(7)\nSome(true)\nSome(7)\nSome(true)\nSome(7)\nSome(false)\nSome(text)\nSome(false)\nSome(false)\nSome(#tail)\nNone\nSome(7)\nSome(true)\nNone\nSome(text)\nSome(text)\nSome(true)\nSome(false)\n");
    let module = vm
        .module_registry
        .iter()
        .find_map(|(_, entry)| vm.heap.module(entry.object).get(vm.interner.find("variadicEmptyFirst")?).map(|_| entry.object))
        .unwrap();
    for (name, expected) in [
        ("concatEmpty", "Never"),
        ("concatPrefix", "String"),
        ("concatSuffix", "String"),
        ("concatMixed", "Bool"),
        ("concatHead", "Bool"),
        ("variadicEmptyFirst", "Never"),
        ("variadicEmptyLast", "Never"),
        ("variadicPositional", "Int"),
        ("variadicLabeled", "Bool"),
        ("variadicMixedFirst", "Int"),
        ("variadicMixedLast", "Bool"),
        ("inferredEmpty", "Never"),
        ("inferredPositional", "Int"),
        ("inferredLabeled", "Bool"),
        ("inferredMixedFirst", "Int"),
        ("inferredMixedLast", "Bool"),
        ("openFirst", "Int"),
        ("openLast", "Bool"),
        ("variableSecondA", "Bool | String"),
        ("variableSecondB", "Bool | String"),
        ("variableLastA", "Bool | Symbol"),
        ("variableLastB", "Bool | Symbol"),
        ("forwardedEmpty", "Never"),
        ("forwardedMixed", "Int"),
        ("forwardedLast", "Bool"),
    ] {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let specialization = vm.runtime_sum_specialization_of(value).unwrap();
        let exact = vm.adt_registry.specialization(specialization).unwrap().exact_type;
        let args = telos_core::typing::inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact).unwrap();
        let [telos_core::typing::RuntimeStaticArgument::Term(payload)] = args.as_slice() else {
            panic!("invalid Option payload {args:?}");
        };
        let actual = telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, *payload);
        let mut members = actual.split(" | ").collect::<Vec<_>>();
        members.sort_unstable();
        assert_eq!(members.join(" | "), expected, "{name}");
    }
}

#[test]
fn tuple_forwarded_module_package_chain() {
    use telos_compiler_artifact::{
        container::TeloscContainerView,
        section::SectionKind,
        semantic::world::{CallableTupleAtResultV1, SemanticWorldV4},
    };
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "tupleprovider",
        &[],
        &[
            (".telos", "expose .lookup\nexpose .main\n"),
            (
                "lookup.telos",
                r#"
export fn firstOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<0>> = t.at(0)
export fn lastOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<-1>> = t.at(-1)
"#,
            ),
            ("main.telos", ""),
        ],
    );
    let consumer = package(
        &root,
        "tupleconsumer",
        &["tupleprovider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from tupleprovider.lookup import firstOf(_)
import tupleprovider.lookup as lookup
fn forward<***Fs>(_ t: Tuple<***Fs>) -> Option<Tuple<***Fs>::At<0>> = firstOf(t)
fn forwardLast<***Fs>(_ t: Tuple<***Fs>) -> Option<Tuple<***Fs>::At<-1>> = lookup.lastOf<***Fs>(t)
fn openLast(_ t: (Int, *: String, ready: Bool, **: Symbol)) -> Option<Bool | Symbol> = forwardLast(t)
let chainEmpty = forward(())
let chainPositional = forward((7, "text"))
let chainLabeled = forwardLast((tag: true,))
let chainMixed = forwardLast((7, tag: true))
let chainOpenA = openLast((7, ready: false))
let chainOpenB = openLast((7, "text", ready: true, extra: #tail))
print(chainEmpty)
print(chainPositional)
print(chainLabeled)
print(chainMixed)
print(chainOpenA)
print(chainOpenB)
"#,
            ),
        ],
    );
    let provider = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("publish module lookup provider")
        .bytes;
    let view = TeloscContainerView::parse(&provider, &limits).unwrap();
    let world = SemanticWorldV4::decode(view.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    assert_eq!(
        world
            .callable_analyses
            .iter()
            .flat_map(|a| &a.tuple_at.0)
            .filter(|row| matches!(row.result, CallableTupleAtResultV1::RequiredSymbolic { .. }))
            .count(),
        2
    );
    // The consumer must check against the provider artifact rather than its source.
    std::fs::remove_dir_all(root.join("tupleprovider/src")).unwrap();
    let consumer = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider), &limits)
        .expect("build generic forwarding consumer")
        .bytes;
    remove_package_source(&root);
    let loaded = load_package_telosc_from_bytes(&consumer, &universe, std::slice::from_ref(&provider), &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"None\nSome(7)\nSome(true)\nSome(true)\nSome(false)\nSome(#tail)\n");
    let module = vm
        .module_registry
        .iter()
        .find_map(|(_, entry)| vm.heap.module(entry.object).get(vm.interner.find("chainEmpty")?).map(|_| entry.object))
        .unwrap();
    for (name, expected) in [
        ("chainEmpty", "Never"),
        ("chainPositional", "Int"),
        ("chainLabeled", "Bool"),
        ("chainMixed", "Bool"),
        ("chainOpenA", "Bool | Symbol"),
        ("chainOpenB", "Bool | Symbol"),
    ] {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let specialization = vm.runtime_sum_specialization_of(value).unwrap();
        let exact = vm.adt_registry.specialization(specialization).unwrap().exact_type;
        let args = telos_core::typing::inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact).unwrap();
        let [telos_core::typing::RuntimeStaticArgument::Term(payload)] = args.as_slice() else {
            panic!("invalid Option payload {args:?}");
        };
        let actual = telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, *payload);
        let mut members = actual.split(" | ").collect::<Vec<_>>();
        members.sort_unstable();
        assert_eq!(members.join(" | "), expected, "{name}");
    }
}

#[test]
fn tuple_symbol_lookup_survives_portable_package_without_source() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        executable::{
            EXECUTABLE_SCHEMA_V43,
            constant::ConstantRecipeV1,
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            instruction::PortableInstructionV1 as Op,
            prototype::PortableTupleOperationV1,
        },
        section::SectionKind,
        semantic::world::{CallableTupleAtKeyV1, SemanticWorldV4},
    };
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletuplesymbol",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
const ReadyKey: Symbol = #ready

class Probe {
    Self.literal(_ t: (Int, ready: Bool, name: String)) -> Option<Bool> { t.get(#ready) }
    Self.constant(_ t: (Int, ready: Bool, name: String)) -> Option<Bool> { t.get(ReadyKey) }
    Self.name(_ t: (Int, ready: Bool, name: String)) -> Option<String> { t.get(#name) }
    Self.miss(_ t: (Int, ready: Bool, name: String)) -> Option<Never> { t.get(#missing) }
}

let tuple = (7, ready: true, name: "telos")
print(Probe.literal(tuple))
print(Probe.constant(tuple))
print(Probe.name(tuple))
print(Probe.miss(tuple))
"#,
            ),
        ],
    );

    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build portable Tuple Symbol lookup package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    let keys = world
        .callable_analyses
        .iter()
        .flat_map(|analysis| &analysis.tuple_at.0)
        .map(|row| &row.key)
        .collect::<Vec<_>>();
    assert_eq!(keys.iter().filter(|key| matches!(key, CallableTupleAtKeyV1::SymbolLiteral { .. })).count(), 3);
    assert_eq!(
        keys.iter()
            .filter(|key| matches!(key, CallableTupleAtKeyV1::SymbolModuleConstant { .. }))
            .count(),
        1
    );

    let executable_bytes = container.require_section(SectionKind::Executable).unwrap();
    let image = ExecutableImageV1::decode(
        executable_bytes,
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V43);
    let checked_symbol_sites = image
        .prototypes
        .iter()
        .flat_map(|prototype| &prototype.send_sites)
        .filter_map(|site| site.tuple_at.as_ref())
        .filter(|site| site.operation == PortableTupleOperationV1::SafeSymbolLookup)
        .count();
    assert_eq!(checked_symbol_sites, 4);

    let rebuild = |executable: Vec<u8>| {
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                executable.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        builder.build().unwrap()
    };

    std::fs::remove_dir_all(project.join("src")).unwrap();

    // A static Symbol spelling is part of the checked operation authority.
    {
        let mut hostile = image.clone();
        let at = hostile
            .prototypes
            .iter_mut()
            .flat_map(|prototype| &mut prototype.send_sites)
            .find_map(|site| site.tuple_at.as_mut())
            .expect("checked Symbol lookup descriptor");
        assert_eq!(at.operation, PortableTupleOperationV1::SafeSymbolLookup);
        at.key_symbol = Some("name".into());
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("forged Symbol spelling admitted");
        assert!(format!("{error:?}").contains("parameter slot or key disagrees"), "{error:?}");
    }

    // Changing the operation while preserving a structurally valid descriptor
    // must not reinterpret a Symbol lookup as integer lookup.
    {
        let mut hostile = image.clone();
        let at = hostile
            .prototypes
            .iter_mut()
            .flat_map(|prototype| &mut prototype.send_sites)
            .find_map(|site| site.tuple_at.as_mut())
            .expect("checked Symbol lookup descriptor");
        at.operation = PortableTupleOperationV1::SafeIntegerLookup;
        at.key_symbol = None;
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("forged Tuple operation admitted");
        assert!(format!("{error:?}").contains("parameter slot or key disagrees"), "{error:?}");
    }

    // Preserve the operand and descriptor but redirect the actual send.
    {
        let mut hostile = image.clone();
        let (prototype_index, instruction) = hostile
            .prototypes
            .iter()
            .enumerate()
            .find_map(|(index, prototype)| {
                prototype
                    .send_sites
                    .iter()
                    .find(|site| {
                        site.tuple_at
                            .as_ref()
                            .is_some_and(|at| at.operation == PortableTupleOperationV1::SafeSymbolLookup)
                    })
                    .map(|site| (index, site.instruction as usize))
            })
            .expect("checked Symbol lookup send");
        let selector = match hostile.prototypes[prototype_index].code[instruction] {
            Op::Invoke { operand1, .. } | Op::InvokeSpecialized { operand1, .. } => operand1,
            ref other => panic!("unexpected Tuple get opcode: {other:?}"),
        };
        let constant = hostile.prototypes[prototype_index].constants[usize::from(selector)].0 as usize;
        let ConstantRecipeV1::Symbol { text } = &mut hostile.constants[constant] else {
            panic!("Tuple get selector is not a Symbol constant");
        };
        assert_eq!(text, "get(_)");
        *text = "at(_)".into();
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("redirected Tuple Symbol send admitted");
        assert!(format!("{error:?}").contains("Tuple at native result authority"), "{error:?}");
    }

    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit source-free Tuple Symbol lookup package");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free Tuple Symbol lookups");
    assert_eq!(captured.bytes(), b"Some(true)\nSome(true)\nSome(telos)\nNone\n");
}

#[test]
fn tuple_control_flow_and_large_literals_without_source() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleflow",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.pick(_ a: Bool, _ b: Bool, _ row: (Int, String, marker: Int)) -> Option<Int> {
        let value = row
        let first = value.at(0)
        if a {
            if b { return first }
            return value.at(-1)
        }
        let last = value.at(2)
        if b { last } else { first }
    }
    Self.project(_ a: Bool, _ b: Bool, _ row: (Int, marker: Int)) -> Int {
        let value = row
        if a {
            if b { return value.marker }
            return value.0
        }
        if b { value.0 } else { value.marker }
    }
    Self.huge(_ row: (Int, String)) -> Option<Never> { row.at(1000000000000000000000000000000000000) }
    Self.negative(_ row: (Int, String)) -> Option<Never> { row.at(-1000000000000000000000000000000000000) }
}
print(Probe.pick(true, true, (7, "x", marker: 9)))
print(Probe.pick(true, false, (7, "x", marker: 9)))
print(Probe.pick(false, true, (7, "x", marker: 9)))
print(Probe.pick(false, false, (7, "x", marker: 9)))
print(Probe.project(true, true, (11, marker: 19)))
print(Probe.project(true, false, (11, marker: 19)))
print(Probe.project(false, true, (11, marker: 19)))
print(Probe.project(false, false, (11, marker: 19)))
print(Probe.huge((7, "x")))
print(Probe.negative((7, "x")))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).unwrap();
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.prototypes.iter().flat_map(|p| &p.send_sites).filter(|s| s.tuple_at.is_some()).count(), 5);
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|p| &p.code)
            .filter(|op| matches!(op, Op::GetTupleSlot { .. }))
            .count(),
        4
    );
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).unwrap();
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"Some(7)\nSome(9)\nSome(9)\nSome(7)\n19\n11\n11\n19\nNone\nNone\n");
}

#[test]
fn tuple_nested_closure_capture_without_source() {
    use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
    use telos_compiler_artifact::digest::ArtifactDigest;
    use telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V42;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
    use telos_compiler_artifact::executable::prototype::PrototypeOwnerV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleclosure",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.read(_ row: (Int, String), _ other: (Int, String)) -> Option<Int> {
        let outer = || {
            let inner = || { other; row.at(0) }
            inner()
        }
        outer()
    }

    Self.project(_ row: (Int, ready: Bool), _ other: (Int, ready: Bool)) -> Bool {
        let outer = || {
            let inner = || { other; row.ready }
            inner()
        }
        outer()
    }
}
print(Probe.read((7, "x"), (99, "other")))
print(Probe.project((7, ready: true), (8, ready: false)))
"#,
            ),
        ],
    );

    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build nested Tuple closure package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();

    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V42);
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|prototype| &prototype.send_sites)
            .filter(|site| site.tuple_at.is_some())
            .count(),
        1
    );
    assert_eq!(
        image
            .prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .filter(|op| matches!(op, Op::GetTupleSlot { .. }))
            .count(),
        1
    );
    assert!(
        image.prototypes.iter().any(|prototype| {
            matches!(prototype.owner, PrototypeOwnerV1::Nested { .. })
                && (prototype.send_sites.iter().any(|site| site.tuple_at.is_some()) || prototype.code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. })))
        }),
        "Tuple obligations should remain on nested lexical prototypes"
    );

    std::fs::remove_dir_all(project.join("src")).unwrap();

    let rebuild = |hostile: &ExecutableImageV1| {
        let payload = hostile.encode().expect("hostile V42 image remains structurally encodable");
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                payload.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        builder.build().unwrap()
    };

    let tuple_at_prototype = image
        .prototypes
        .iter()
        .position(|prototype| prototype.send_sites.iter().any(|site| site.tuple_at.is_some()))
        .unwrap();
    let projection_prototype = image
        .prototypes
        .iter()
        .position(|prototype| prototype.code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. })))
        .unwrap();
    assert!(image.prototypes[tuple_at_prototype].upvalues.len() >= 2);
    assert!(image.prototypes[projection_prototype].upvalues.len() >= 2);

    // Same-typed sibling captures are not interchangeable authority.
    for (mutation, prototype_index) in [tuple_at_prototype, projection_prototype].into_iter().enumerate() {
        let mut hostile = image.clone();
        let prototype = &mut hostile.prototypes[prototype_index];
        let receiver_ip = if let Some(site) = prototype.send_sites.iter().find(|site| site.tuple_at.is_some()) {
            (site.instruction as usize).checked_sub(2).expect("literal Tuple call receiver")
        } else {
            prototype
                .code
                .iter()
                .position(|op| matches!(op, Op::GetTupleSlot { .. }))
                .and_then(|ip| ip.checked_sub(1))
                .expect("projection receiver")
        };
        let upvalue = match &mut prototype.code[receiver_ip] {
            Op::GetUpvalue { operand0 } | Op::GetUpvalueChecked { operand0, .. } => operand0,
            other => panic!("expected captured Tuple receiver, got {other:?}"),
        };
        *upvalue = if *upvalue == 0 { 1 } else { 0 };
        let error = load_package_telosc_from_bytes(&rebuild(&hostile), &universe, &[], &limits)
            .err()
            .unwrap_or_else(|| panic!("same-typed captured receiver mutation {mutation} admitted"));
        let text = format!("{error:?}");
        assert!(
            text.contains("upvalue does not identify the checked immutable binding")
                || text.contains("Tuple projection authority")
                || text.contains("Tuple at native result authority"),
            "mutation {mutation}: {text}"
        );
    }

    // A nested owner label cannot be detached from the frame that actually
    // creates the closure, even when the target prototype itself still exists.
    {
        use telos_compiler_artifact::executable::prototype::PrototypeId;
        let mut hostile = image.clone();
        let PrototypeOwnerV1::Nested { parent, ordinal } = hostile.prototypes[tuple_at_prototype].owner.clone() else {
            panic!("Tuple at site should be nested");
        };
        let forged = if parent.0 == 0 { PrototypeId(1) } else { PrototypeId(0) };
        hostile.prototypes[tuple_at_prototype].owner = PrototypeOwnerV1::Nested { parent: forged, ordinal };
        let error = load_package_telosc_from_bytes(&rebuild(&hostile), &universe, &[], &limits)
            .err()
            .expect("forged nested parent admitted");
        let text = format!("{error:?}");
        let lower = text.to_ascii_lowercase();
        assert!(lower.contains("closure") || lower.contains("tuple"), "{text}");
    }

    // Redirect the concrete closure template while retaining the original
    // checked child body and descriptor. Activation provenance must reject it.
    {
        use telos_compiler_artifact::executable::constant::ConstantRecipeV1;
        use telos_compiler_artifact::executable::prototype::PrototypeId;
        let mut hostile = image.clone();
        let PrototypeOwnerV1::Nested { parent, .. } = image.prototypes[tuple_at_prototype].owner else {
            panic!("Tuple at site should be nested");
        };
        let parent_index = parent.0 as usize;
        let template_constant = hostile.prototypes[parent_index]
            .code
            .iter()
            .find_map(|op| {
                let Op::Closure { operand0 } = op else {
                    return None;
                };
                let constant = hostile.prototypes[parent_index].constants[usize::from(*operand0)];
                matches!(
                    hostile.constants.get(constant.0 as usize),
                    Some(ConstantRecipeV1::ClosureTemplate { prototype, .. })
                        if prototype.0 as usize == tuple_at_prototype
                )
                .then_some(constant)
            })
            .expect("parent closure template for Tuple child");
        let replacement = hostile
            .prototypes
            .iter()
            .enumerate()
            .find(|(index, prototype)| *index != tuple_at_prototype && matches!(prototype.owner, PrototypeOwnerV1::Nested { .. }))
            .map(|(index, _)| PrototypeId(index as u32))
            .expect("alternate nested prototype");
        let ConstantRecipeV1::ClosureTemplate { prototype, .. } = &mut hostile.constants[template_constant.0 as usize] else {
            unreachable!()
        };
        *prototype = replacement;
        let error = load_package_telosc_from_bytes(&rebuild(&hostile), &universe, &[], &limits)
            .err()
            .expect("redirected closure template admitted");
        let text = format!("{error:?}");
        let lower = text.to_ascii_lowercase();
        assert!(lower.contains("closure") || lower.contains("activation") || lower.contains("tuple"), "{text}");
    }

    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit nested Tuple closure package without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"Some(7)\ntrue\n");
}

#[test]
fn tuple_module_initializer_without_source() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V42;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Op;
    use telos_compiler_artifact::executable::prototype::PrototypeOwnerV1;
    use telos_compiler_artifact::section::SectionKind;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletuplemoduleinit",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
print((7, ready: true).at(0))
print((7, ready: true).ready)
"#,
            ),
        ],
    );

    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build module-initializer Tuple package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();

    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V42);
    let module_initializers: Vec<_> = image
        .prototypes
        .iter()
        .filter(|prototype| {
            matches!(prototype.owner, PrototypeOwnerV1::ModuleInitializer { .. })
                && (prototype.send_sites.iter().any(|site| site.tuple_at.is_some()) || prototype.code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. })))
        })
        .collect();
    assert_eq!(module_initializers.len(), 1);
    assert_eq!(module_initializers[0].send_sites.iter().filter(|site| site.tuple_at.is_some()).count(), 1);
    assert_eq!(module_initializers[0].code.iter().filter(|op| matches!(op, Op::GetTupleSlot { .. })).count(), 1);

    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit module-initializer Tuple package without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(captured.bytes(), b"Some(7)\ntrue\n");
}

#[test]
fn tuple_raising_subscript_survives_portable_package_without_source() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        executable::{
            EXECUTABLE_SCHEMA_V43,
            constant::ConstantRecipeV1,
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            instruction::PortableInstructionV1 as Op,
            prototype::PortableTupleOperationV1,
        },
        section::SectionKind,
        semantic::world::{CallableTupleAtKeyV1, SemanticWorldV4},
    };
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleraising",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.diagnostic.argument import IndexError, KeyError, SliceError

const ReadyKey: Symbol = #ready

class Probe {
    Self.first(_ t: (Int, ready: Bool, name: String)) -> Int { t[0] }
    Self.last(_ t: (Int, ready: Bool, name: String)) -> String { t[-1] }
    Self.ready(_ t: (Int, ready: Bool, name: String)) -> Bool { t[#ready] }
    Self.readyConst(_ t: (Int, ready: Bool, name: String)) -> Bool { t[ReadyKey] }
    Self.runtimeInt(_ t: (Int, ready: Bool, name: String), _ i: Int) -> Int | Bool | String { t[i] }
    Self.runtimeSym(_ t: (Int, ready: Bool, name: String), _ k: Symbol) -> Bool | String { t[k] }
    Self.residualUnion(_ t: (Int, ready: Bool, name: String), _ k: Int | Symbol) -> Int | Bool | String { t[k] }
    Self.residualDynamic(_ t: (Int, ready: Bool, name: String), _ k: Dynamic) -> Dynamic { t[k] }
    Self.slice(_ t: (Int, ready: Bool, name: String), _ r: Range) -> (*: Int | Bool | String, **: Bool | String) { t[r] }
}

let tuple = (7, ready: true, name: "telos")
print(Probe.first(tuple))
print(Probe.last(tuple))
print(Probe.ready(tuple))
print(Probe.readyConst(tuple))
print(Probe.residualUnion(tuple, 0))
print(Probe.residualUnion(tuple, #name))
print(Probe.residualDynamic(tuple, #ready))
print(Probe.slice(tuple, 0..2))

let mut idxErr = false
let mut keyErr = false
let mut sliceErr = false
try { let _ = Probe.runtimeInt(tuple, 99) } catch e { idxErr = IndexError.hasInstance(e) }
try { let _ = Probe.runtimeSym(tuple, #missing) } catch e { keyErr = KeyError.hasInstance(e) }
try { let _ = Probe.slice(tuple, 0.5..1.5) } catch e { sliceErr = SliceError.hasInstance(e) }
print(idxErr)
print(keyErr)
print(sliceErr)
"#,
            ),
        ],
    );

    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build portable Tuple raising subscript package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    let keys = world
        .callable_analyses
        .iter()
        .flat_map(|analysis| &analysis.tuple_at.0)
        .map(|row| &row.key)
        .collect::<Vec<_>>();
    assert!(keys.iter().any(|key| matches!(key, CallableTupleAtKeyV1::SymbolLiteral { .. })));
    assert!(keys.iter().any(|key| matches!(key, CallableTupleAtKeyV1::SymbolModuleConstant { .. })));

    let executable_bytes = container.require_section(SectionKind::Executable).unwrap();
    let image = ExecutableImageV1::decode(
        executable_bytes,
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V43);
    let checked_raising_int = image
        .prototypes
        .iter()
        .flat_map(|prototype| &prototype.send_sites)
        .filter_map(|site| site.tuple_at.as_ref())
        .filter(|site| site.operation == PortableTupleOperationV1::RaisingIntegerLookup)
        .count();
    let checked_raising_sym = image
        .prototypes
        .iter()
        .flat_map(|prototype| &prototype.send_sites)
        .filter_map(|site| site.tuple_at.as_ref())
        .filter(|site| site.operation == PortableTupleOperationV1::RaisingSymbolLookup)
        .count();
    assert_eq!(checked_raising_int, 2);
    assert_eq!(checked_raising_sym, 2);

    let rebuild = |executable: Vec<u8>| {
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                executable.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        builder.build().unwrap()
    };

    std::fs::remove_dir_all(project.join("src")).unwrap();

    // Hostile 1: swap RaisingIntegerLookup -> SafeIntegerLookup.
    {
        let mut hostile = image.clone();
        let at = hostile
            .prototypes
            .iter_mut()
            .flat_map(|prototype| &mut prototype.send_sites)
            .find_map(|site| {
                site.tuple_at
                    .as_mut()
                    .filter(|at| at.operation == PortableTupleOperationV1::RaisingIntegerLookup)
            })
            .expect("checked RaisingIntegerLookup descriptor");
        at.operation = PortableTupleOperationV1::SafeIntegerLookup;
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("safe/raising integer operation swap admitted");
        assert!(format!("{error:?}").contains("parameter slot or key disagrees"), "{error:?}");
    }

    // Hostile 2: swap RaisingSymbolLookup -> RaisingIntegerLookup.
    {
        let mut hostile = image.clone();
        let at = hostile
            .prototypes
            .iter_mut()
            .flat_map(|prototype| &mut prototype.send_sites)
            .find_map(|site| {
                site.tuple_at
                    .as_mut()
                    .filter(|at| at.operation == PortableTupleOperationV1::RaisingSymbolLookup)
            })
            .expect("checked RaisingSymbolLookup descriptor");
        at.operation = PortableTupleOperationV1::RaisingIntegerLookup;
        at.key_symbol = None;
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("symbol/integer operation swap admitted");
        assert!(format!("{error:?}").contains("parameter slot or key disagrees"), "{error:?}");
    }

    // Hostile 3: forge key_symbol on RaisingSymbolLookup.
    {
        let mut hostile = image.clone();
        let at = hostile
            .prototypes
            .iter_mut()
            .flat_map(|prototype| &mut prototype.send_sites)
            .find_map(|site| {
                site.tuple_at
                    .as_mut()
                    .filter(|at| at.operation == PortableTupleOperationV1::RaisingSymbolLookup)
            })
            .expect("checked RaisingSymbolLookup descriptor");
        at.key_symbol = Some("name".into());
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("forged RaisingSymbolLookup key_symbol admitted");
        assert!(format!("{error:?}").contains("parameter slot or key disagrees"), "{error:?}");
    }

    // Hostile 4: redirect selector on RaisingIntegerLookup site to `at(_)`.
    {
        let mut hostile = image.clone();
        let (prototype_index, instruction) = hostile
            .prototypes
            .iter()
            .enumerate()
            .find_map(|(index, prototype)| {
                prototype
                    .send_sites
                    .iter()
                    .find(|site| {
                        site.tuple_at
                            .as_ref()
                            .is_some_and(|at| at.operation == PortableTupleOperationV1::RaisingIntegerLookup)
                    })
                    .map(|site| (index, site.instruction as usize))
            })
            .expect("checked RaisingIntegerLookup send");
        let selector = match hostile.prototypes[prototype_index].code[instruction] {
            Op::Invoke { operand1, .. } | Op::InvokeSpecialized { operand1, .. } => operand1,
            ref other => panic!("unexpected Tuple subscript opcode: {other:?}"),
        };
        let constant = hostile.prototypes[prototype_index].constants[usize::from(selector)].0 as usize;
        let ConstantRecipeV1::Symbol { text } = &mut hostile.constants[constant] else {
            panic!("Tuple subscript selector is not a Symbol constant");
        };
        assert_eq!(text, "[_]");
        *text = "at(_)".into();
        let error = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("redirected RaisingIntegerLookup selector admitted");
        assert!(format!("{error:?}").contains("Tuple at native result authority"), "{error:?}");
    }

    // Source-free execution.
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit raising subscript package without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&captured.bytes()),
        "7\ntelos\ntrue\ntrue\n7\ntelos\ntrue\n(7, true)\ntrue\ntrue\ntrue\n"
    );
}

#[test]
fn tuple_range_slice_survives_portable_package_without_source() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        executable::{
            EXECUTABLE_SCHEMA_V43, EXECUTABLE_SCHEMA_V45,
            constant::ConstantRecipeV1,
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            instruction::PortableInstructionV1 as Op,
            prototype::PortableTupleOperationV1,
        },
        section::SectionKind,
        semantic::{
            static_value::StaticValueV1,
            type_store::TypeV1,
            world::{
                CallableTupleAtKeyV1, CallableTupleAtResultV1, CallableTupleOperationV1, CallableTupleRangeEndpointV1, SEMANTIC_WORLD_SCHEMA_CURRENT,
                SEMANTIC_WORLD_SCHEMA_V67, SemanticWorldV4,
            },
        },
    };
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleslice",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.diagnostic.argument import SliceError

const End: Int = 2
const OtherEnd: Int = 1
const NegEnd: Int = -1

class Probe {
    Self.whole(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[..] }
    Self.empty(_ t: (Int, ready: Bool, name: String)) -> Unit { t[2..1] }
    Self.prefix(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..2] }
    Self.suffixInc(_ t: (Int, ready: Bool, name: String)) -> (ready: Bool, name: String) { t[1..=2] }
    Self.openTail(_ t: (Int, ready: Bool, name: String)) -> (ready: Bool, name: String) { t[1..] }
    Self.negTail(_ t: (Int, ready: Bool, name: String)) -> (name: String,) { t[-1..] }
    Self.negWhole(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[..=-1] }
    Self.negMid(_ t: (Int, ready: Bool, name: String)) -> (ready: Bool,) { t[-2..-1] }
    Self.negParen(_ t: (Int, ready: Bool, name: String)) -> (name: String,) { t[-(1)..] }
    Self.bigWhole(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[0..999999999999999999999999999999] }
    Self.constEnd(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..End] }
    Self.constNeg(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..NegEnd] }
    Self.genericHead<T, U>(_ t: (T, U)) -> (T,) { t[0..1] }
    Self.runtimeSlice(_ t: (Int, ready: Bool, name: String), _ r: Range) -> (*: Int | Bool | String, **: Bool | String) { t[r] }
    Self.staticParamEnd<N: Int>(_ t: (Int, ready: Bool, name: String)) -> (*: Int | Bool | String, **: Bool | String) { t[0..N] }
    Self.floatExact(_ t: (Int, ready: Bool, name: String)) -> (*: Int | Bool | String, **: Bool | String) { t[0..2.0] }
    Self.floatBad(_ t: (Int, ready: Bool, name: String)) -> (*: Int | Bool | String, **: Bool | String) { t[0.5..1.5] }
    Self.emptyBad(_ t: Unit) -> (*: Never, **: Never) { t[0..0.5] }
    Self.run() -> Unit {
        let tuple = (7, ready: true, name: "telos")
        let p = Probe.prefix(tuple)
        print(p.0)
        print(p.ready)
        print(p.positionalSize == 1)
        print(p.labeledSize == 1)
        print(p.labelAt(0) == #ready)
        print(p == (7, ready: true))

        let s = Probe.suffixInc(tuple)
        print(s.ready)
        print(s.name)

        let w = Probe.whole(tuple)
        print(w.0)
        print(w.ready)
        print(w.name)

        let _ = Probe.empty(tuple)
        print(Probe.openTail(tuple).name)
        print(Probe.negTail(tuple).name)
        print(Probe.negWhole(tuple).ready)
        print(Probe.negMid(tuple).ready)
        print(Probe.negParen(tuple).name)
        print(Probe.bigWhole(tuple).name)
        print(Probe.constEnd(tuple).ready)
        print(Probe.constNeg(tuple).ready)
        print(Probe.genericHead((7, "ok")).0)
        print(Probe.runtimeSlice(tuple, 0..2).size)
        print(Probe.staticParamEnd<2>(tuple).size)
        print(Probe.floatExact(tuple).size)
        print(OtherEnd)

        let mut err1 = false
        let mut err2 = false
        try { let _ = Probe.floatBad(tuple) } catch e { err1 = SliceError.hasInstance(e) }
        try { let _ = Probe.emptyBad(()) } catch e { err2 = SliceError.hasInstance(e) }
        print(err1)
        print(err2)
    }
}

Probe.run()
"#,
            ),
        ],
    );

    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build portable Tuple RangeSlice package");
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let world_bytes = container.require_section(SectionKind::SemanticWorld).unwrap();
    assert_eq!(u32::from_le_bytes(world_bytes[0..4].try_into().unwrap()), SEMANTIC_WORLD_SCHEMA_CURRENT);
    let world = SemanticWorldV4::decode(world_bytes, &limits).unwrap();
    let rows = world.callable_analyses.iter().flat_map(|analysis| &analysis.tuple_at.0).collect::<Vec<_>>();
    assert!(rows.iter().any(|row| matches!(row.key, CallableTupleAtKeyV1::RangeExact { .. })));
    assert!(rows.iter().any(|row| matches!(row.key, CallableTupleAtKeyV1::RangeRuntime)));
    assert!(rows.iter().any(|row| matches!(row.key, CallableTupleAtKeyV1::RangeUnavailableStatic)));
    assert!(rows.iter().any(|row| matches!(row.result, CallableTupleAtResultV1::RequiredSlice { .. })));

    let executable_bytes = container.require_section(SectionKind::Executable).unwrap();
    let image = ExecutableImageV1::decode(
        executable_bytes,
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V45);
    let checked_slice_count = image
        .prototypes
        .iter()
        .flat_map(|prototype| &prototype.send_sites)
        .filter_map(|site| site.tuple_at.as_ref())
        .filter(|site| site.operation == PortableTupleOperationV1::RangeSlice)
        .count();
    assert!(
        checked_slice_count >= 13,
        "expected at least 13 checked RangeSlice sites, got {checked_slice_count}"
    );

    let rebuild = |executable: Vec<u8>| {
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::Executable {
                executable.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        builder.build().unwrap()
    };

    std::fs::remove_dir_all(project.join("src")).unwrap();

    // Find prototype + send_site for `Probe.prefix` (`t[0..2]`: has_lower=true, has_upper=true, upper_inclusive=false).
    let find_slice_site = |img: &ExecutableImageV1,
                           pred: &dyn Fn(
        &telos_compiler_artifact::executable::prototype::PortablePrototypeV1,
        &telos_compiler_artifact::executable::prototype::PortableTupleAtSiteV1,
        usize,
    ) -> bool| {
        img.prototypes.iter().enumerate().find_map(|(pidx, proto)| {
            proto.send_sites.iter().enumerate().find_map(|(sidx, site)| {
                let at = site.tuple_at.as_ref()?;
                if at.operation == PortableTupleOperationV1::RangeSlice && pred(proto, at, site.instruction as usize) {
                    Some((pidx, sidx, site.instruction as usize))
                } else {
                    None
                }
            })
        })
    };

    // Hostile 1: swap RangeSlice -> RaisingIntegerLookup.
    {
        let mut hostile = image.clone();
        let (pidx, sidx, _) = find_slice_site(&hostile, &|_, _, _| true).unwrap();
        let at = hostile.prototypes[pidx].send_sites[sidx].tuple_at.as_mut().unwrap();
        at.operation = PortableTupleOperationV1::RaisingIntegerLookup;
        at.key_range = None;
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 1 (RangeSlice -> RaisingIntegerLookup) admitted");
        assert!(format!("{err:?}").contains("Tuple") || format!("{err:?}").contains("parameter slot"), "{err:?}");
    }

    // Hostile 2: strip mandatory RangeSlice descriptor (`site.tuple_at = None`).
    {
        let mut hostile = image.clone();
        let (pidx, sidx, _) = find_slice_site(&hostile, &|_, _, _| true).unwrap();
        hostile.prototypes[pidx].send_sites[sidx].tuple_at = None;
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 2 (stripped mandatory RangeSlice descriptor) admitted");
        assert!(format!("{err:?}").contains("missing executable descriptor"), "{err:?}");
    }

    // Hostile 3: flip BuildRange upper_inclusive in bytecode (`0..2` -> `0..=2`).
    {
        let mut hostile = image.clone();
        let (pidx, _, ip) = find_slice_site(&hostile, &|proto, at, ip| {
            at.key_range.is_some_and(|r| r.lower.is_some() && r.upper.is_some() && !r.upper_inclusive)
                && matches!(
                    proto.code[ip - 1],
                    Op::BuildRange {
                        has_lower: true,
                        has_upper: true,
                        upper_inclusive: false
                    }
                )
        })
        .unwrap();
        hostile.prototypes[pidx].code[ip - 1] = Op::BuildRange {
            has_lower: true,
            has_upper: true,
            upper_inclusive: true,
        };
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 3 (flipped BuildRange upper_inclusive) admitted");
        assert!(format!("{err:?}").contains("BuildRange flags disagree"), "{err:?}");
    }

    // Hostile 4: illegal BuildRange { has_upper: false, upper_inclusive: true } (VM panic guard).
    {
        let mut hostile = image.clone();
        let (pidx, _, ip) = find_slice_site(&hostile, &|proto, _, ip| {
            matches!(
                proto.code[ip - 1],
                Op::BuildRange {
                    has_upper: false,
                    upper_inclusive: false,
                    ..
                }
            )
        })
        .unwrap();
        let Op::BuildRange { has_lower, .. } = hostile.prototypes[pidx].code[ip - 1] else {
            unreachable!()
        };
        hostile.prototypes[pidx].code[ip - 1] = Op::BuildRange {
            has_lower,
            has_upper: false,
            upper_inclusive: true,
        };
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 4 (BuildRange upper_inclusive without upper) admitted");
        assert!(format!("{err:?}").contains("upper_inclusive"), "{err:?}");
    }

    // Hostile 5: flip key_range.upper_inclusive in descriptor while bytecode unchanged.
    {
        let mut hostile = image.clone();
        let (pidx, sidx, _) = find_slice_site(&hostile, &|_, at, _| {
            at.key_range.is_some_and(|r| r.lower.is_some() && r.upper.is_some() && !r.upper_inclusive)
        })
        .unwrap();
        hostile.prototypes[pidx].send_sites[sidx]
            .tuple_at
            .as_mut()
            .unwrap()
            .key_range
            .as_mut()
            .unwrap()
            .upper_inclusive = true;
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 5 (flipped descriptor upper_inclusive) admitted");
        assert!(format!("{err:?}").contains("parameter slot or key disagrees"), "{err:?}");
    }

    // Hostile 6: mutate key_range.upper recipe index to key_range.lower (`0` instead of `2`).
    {
        let mut hostile = image.clone();
        let (pidx, sidx, _) = find_slice_site(&hostile, &|_, at, _| {
            at.key_range.is_some_and(|r| r.lower.is_some() && r.upper.is_some() && r.lower != r.upper)
        })
        .unwrap();
        let kr = hostile.prototypes[pidx].send_sites[sidx].tuple_at.as_mut().unwrap().key_range.as_mut().unwrap();
        kr.upper = kr.lower;
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 6 (forged key_range.upper recipe) admitted");
        assert!(format!("{err:?}").contains("result recipe differs"), "{err:?}");
    }

    // Hostile 7: mutate at.result / at.payload / at.key on `Probe.prefix` (2-elem result) to receiver recipe (3-elem tuple).
    {
        let mut hostile = image.clone();
        let (pidx, sidx, _) = find_slice_site(&hostile, &|proto, _, _| {
            matches!(
                &proto.owner,
                telos_compiler_artifact::executable::prototype::PrototypeOwnerV1::Callable { callable }
                    if callable.selector.as_ref() == "prefix(_)"
            )
        })
        .unwrap();
        let at = hostile.prototypes[pidx].send_sites[sidx].tuple_at.as_mut().unwrap();
        at.result = at.receiver;
        at.payload = at.receiver;
        at.key = at.receiver;
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 7 (wrong RangeSlice result recipe) admitted");
        assert!(format!("{err:?}").contains("result recipe differs"), "{err:?}");
    }

    // Hostile 8: downgrade executable_schema from V45 to V43.
    {
        let mut hostile = image.clone();
        hostile.compatibility.executable_schema = EXECUTABLE_SCHEMA_V43;
        hostile.compatibility.portable_bytecode_abi = telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V20;
        let encode_error = hostile.encode().expect_err("V43 RangeSlice must be rejected by the encoder");
        assert!(format!("{encode_error:?}").contains("schema 44"), "{encode_error:?}");
        // The per-prototype encoder independently refuses the illegal schema profile.
        let err = hostile
            .encode_unchecked()
            .expect_err("V43 RangeSlice must be rejected by the prototype encoder");
        assert!(format!("{err:?}").contains("invalid checked Tuple at site profile"), "{err:?}");
    }

    // Hostile 9: replace BuildRange upper Op::Constant (`2`) with a different Int constant (`1`).
    {
        let mut hostile = image.clone();
        let (pidx, _, ip) = find_slice_site(&hostile, &|proto, at, ip| {
            at.key_range.is_some_and(|r| r.lower.is_some() && r.upper.is_some() && !r.upper_inclusive)
                && matches!(
                    proto.code[ip - 1],
                    Op::BuildRange {
                        has_lower: true,
                        has_upper: true,
                        upper_inclusive: false
                    }
                )
                && matches!(
                    proto.code.get(ip.saturating_sub(2)),
                    Some(Op::Constant { operand0 })
                        if matches!(
                            proto.constants.get(usize::from(*operand0)).and_then(|id| hostile.constants.get(id.0 as usize)),
                            Some(ConstantRecipeV1::Integer { bits: 2 })
                        )
                )
        })
        .unwrap();
        // Change only this instruction's pool reference, not a globally shared recipe.
        let replacement = hostile
            .constants
            .iter()
            .position(|recipe| matches!(recipe, ConstantRecipeV1::Integer { bits: 1 }))
            .expect("fixture must contain Int 1");
        let proto = &mut hostile.prototypes[pidx];
        let operand0 = u16::try_from(proto.constants.len()).unwrap();
        proto
            .constants
            .push(telos_compiler_artifact::executable::prototype::ConstantId(u32::try_from(replacement).unwrap()));
        proto.code[ip - 2] = Op::Constant { operand0 };
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 9 (mutated BuildRange constant endpoint) admitted");
        assert!(format!("{err:?}").contains("endpoint bytecode disagrees"), "{err:?}");
    }

    // Hostile 10: substitute the module-constant upper endpoint. Accept
    // either legitimate lowering profile (named load or folded literal), but
    // always exercise this rejection, rather than silently skipping it.
    {
        let mut hostile = image.clone();
        let (pidx, _, ip) = find_slice_site(&hostile, &|proto, _, _| {
            matches!(&proto.owner, telos_compiler_artifact::executable::prototype::PrototypeOwnerV1::Callable { callable } if callable.selector.as_ref() == "constEnd(_)")
        }).expect("constEnd RangeSlice site");
        let proto = &mut hostile.prototypes[pidx];
        let endpoint = proto.code[ip - 2];
        let (old_index, replacement) = match endpoint {
            Op::LoadStaticConstant { operand0 } => {
                assert!(matches!(&hostile.constants[proto.constants[usize::from(operand0)].0 as usize], ConstantRecipeV1::Symbol { text } if text == "End"));
                (operand0, ConstantRecipeV1::Symbol { text: "OtherEnd".into() })
            }
            Op::Constant { operand0 } => {
                assert!(matches!(
                    &hostile.constants[proto.constants[usize::from(operand0)].0 as usize],
                    ConstantRecipeV1::Integer { bits: 2 }
                ));
                (operand0, ConstantRecipeV1::Integer { bits: 1 })
            }
            other => panic!("unexpected module-constant endpoint producer: {other:?}"),
        };
        let replacement_id = u32::try_from(hostile.constants.len()).unwrap();
        hostile.constants.push(replacement);
        let operand0 = u16::try_from(proto.constants.len()).unwrap();
        assert_ne!(old_index, operand0);
        proto.constants.push(telos_compiler_artifact::executable::prototype::ConstantId(replacement_id));
        proto.code[ip - 2] = match endpoint {
            Op::LoadStaticConstant { .. } => Op::LoadStaticConstant { operand0 },
            Op::Constant { .. } => Op::Constant { operand0 },
            _ => unreachable!(),
        };
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 10 (substituted module-constant endpoint) admitted");
        assert!(format!("{err:?}").contains("endpoint bytecode disagrees"), "{err:?}");
    }

    // Hostile 11: replace BuildRange with Op::GetLocal (non-BuildRange producer).
    {
        let mut hostile = image.clone();
        let (pidx, _, ip) = find_slice_site(&hostile, &|proto, _, ip| {
            matches!(
                proto.code[ip - 1],
                Op::BuildRange {
                    has_lower: false,
                    has_upper: false,
                    upper_inclusive: false
                }
            )
        })
        .unwrap();
        hostile.prototypes[pidx].code[ip - 1] = Op::GetLocal { operand0: 1 };
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("hostile 11 (non-BuildRange producer for RangeSlice) admitted");
        assert!(format!("{err:?}").contains("Tuple at native result authority"), "{err:?}");
    }

    // Hostile 12: mutate at.key_symbol = Some("ready") on RangeSlice descriptor.
    {
        let mut hostile = image.clone();
        let (pidx, sidx, _) = find_slice_site(&hostile, &|_, _, _| true).unwrap();
        hostile.prototypes[pidx].send_sites[sidx].tuple_at.as_mut().unwrap().key_symbol = Some("ready".into());
        let encode_error = hostile.encode().expect_err("RangeSlice key_symbol must be rejected by the encoder");
        assert!(
            format!("{encode_error:?}").contains("invalid checked Tuple at site profile"),
            "{encode_error:?}"
        );
        let err = hostile
            .encode_unchecked()
            .expect_err("RangeSlice key_symbol must be rejected by the prototype encoder");
        assert!(format!("{err:?}").contains("invalid checked Tuple at site profile"), "{err:?}");
    }

    // The checked range call must not be redirected to another Tuple selector.
    {
        let mut hostile = image.clone();
        let (pidx, _, ip) = find_slice_site(&hostile, &|proto, _, _| {
            matches!(&proto.owner, telos_compiler_artifact::executable::prototype::PrototypeOwnerV1::Callable { callable } if callable.selector.as_ref() == "prefix(_)")
        }).expect("prefix RangeSlice site");
        let proto = &mut hostile.prototypes[pidx];
        let selector = match &mut proto.code[ip] {
            Op::Invoke { operand1, .. } | Op::InvokeSpecialized { operand1, .. } => operand1,
            other => panic!("unexpected RangeSlice send: {other:?}"),
        };
        assert!(matches!(&hostile.constants[proto.constants[usize::from(*selector)].0 as usize], ConstantRecipeV1::Symbol { text } if text == "[_]"));
        let replacement = u32::try_from(hostile.constants.len()).unwrap();
        hostile.constants.push(ConstantRecipeV1::Symbol { text: "at(_)".into() });
        *selector = u16::try_from(proto.constants.len()).unwrap();
        proto.constants.push(telos_compiler_artifact::executable::prototype::ConstantId(replacement));
        let err = load_package_telosc_from_bytes(&rebuild(hostile.encode().unwrap()), &universe, &[], &limits)
            .err()
            .expect("redirected RangeSlice selector admitted");
        assert!(
            format!("{err:?}").contains("Tuple at native result authority")
                && format!("{err:?}").contains("mandatory Tuple at result sequence disagrees with checked producers"),
            "{err:?}"
        );
    }

    // Semantic-wire regressions from the G4c plan. These are independent of
    // the executable descriptor mutations above.
    let prefix_row = |w: &SemanticWorldV4| {
        w.callable_analyses
            .iter()
            .position(|analysis| analysis.callable.selector.as_ref() == "prefix(_)")
            .expect("prefix callable analysis")
    };
    let prefix_index = prefix_row(&world);
    let prefix_at_index = world.callable_analyses[prefix_index]
        .tuple_at
        .0
        .iter()
        .position(|row| row.operation == CallableTupleOperationV1::RangeSlice)
        .expect("prefix RangeSlice observation");
    let prefix_at = &world.callable_analyses[prefix_index].tuple_at.0[prefix_at_index];
    let CallableTupleAtKeyV1::RangeExact {
        lower: Some(CallableTupleRangeEndpointV1::Literal { term }),
        ..
    } = &prefix_at.key
    else {
        panic!("prefix literal lower endpoint required");
    };
    let lower_term = *term;
    for operation_swap in [false, true] {
        let mut hostile = world.clone();
        let row = &mut hostile.callable_analyses[prefix_index].tuple_at.0[prefix_at_index];
        if operation_swap {
            row.operation = CallableTupleOperationV1::RaisingIntegerLookup;
        } else {
            row.key = CallableTupleAtKeyV1::Literal { term: lower_term };
        }
        let err = hostile.encode().expect_err("semantic RangeSlice key/operation cross-wiring admitted");
        assert!(
            format!("{err:?}").contains("Tuple lookup site, operands, operation, or selected arm disagree"),
            "{err:?}"
        );
    }
    for bad_decimal in ["01", "-0"] {
        let mut hostile = world.clone();
        let TypeV1::Exact { value } = hostile.type_graph.types[lower_term.0 as usize].form else {
            panic!("literal endpoint must be an exact term");
        };
        let StaticValueV1::Int { decimal } = &mut hostile.type_graph.values.values[value.0 as usize] else {
            panic!("literal endpoint must be an exact Int");
        };
        *decimal = bad_decimal.into();
        let err = hostile.encode().expect_err("noncanonical semantic RangeSlice endpoint admitted");
        assert!(format!("{err:?}").contains("noncanonical static integer decimal"), "{err:?}");
    }
    {
        let mut hostile = world.clone();
        let signed = hostile
            .callable_analyses
            .iter_mut()
            .flat_map(|analysis| &mut analysis.tuple_at.0)
            .find_map(|row| {
                let CallableTupleAtKeyV1::RangeExact { lower, upper, .. } = &mut row.key else {
                    return None;
                };
                [lower, upper].into_iter().find_map(|endpoint| match endpoint {
                    Some(CallableTupleRangeEndpointV1::SignedLiteral { callable, .. }) => Some(callable),
                    _ => None,
                })
            })
            .expect("signed RangeSlice endpoint");
        signed.selector = "abs".into();
        let err = hostile.encode().expect_err("noncanonical signed RangeSlice callable admitted");
        assert!(
            format!("{err:?}").contains("Tuple range slice signed endpoint has no canonical unary operation"),
            "{err:?}"
        );
    }
    {
        let downgraded = world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V67).unwrap();
        let err = SemanticWorldV4::decode(&downgraded, &limits).expect_err("V67 world carrying RangeSlice admitted");
        assert!(
            format!("{err:?}").contains("RangeSlice Tuple observations require semantic world schema V68"),
            "{err:?}"
        );
    }
    {
        let mut hostile = world.clone();
        let row = &mut hostile.callable_analyses[prefix_index].tuple_at.0[prefix_at_index];
        // Advisory Slice rows are structurally valid even if the candidate is
        // wrong. Replaying the calculus, not only the wire profile, must reject.
        row.result = CallableTupleAtResultV1::Slice { result: row.receiver };
        let bytes = hostile.encode().expect("structurally valid but false slice candidate");
        let mut header = container.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        header.semantic_digest = ArtifactDigest::digest_domain(telos_compiler_artifact::digest::DOMAIN_SEMANTIC_WORLD, &bytes);
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in container.directory() {
            let section = if entry.kind == SectionKind::SemanticWorld {
                bytes.clone()
            } else {
                container.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        let err = load_package_telosc_from_bytes(&builder.build().unwrap(), &universe, &[], &limits)
            .err()
            .expect("false RangeSlice candidate admitted");
        assert!(
            format!("{err:?}").contains("Tuple RangeSlice candidate contradicts intrinsic slice replay"),
            "{err:?}"
        );
    }

    // Clean source-free execution.
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit RangeSlice package without source");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&captured.bytes()),
        "7\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntelos\n7\ntrue\ntelos\ntelos\ntelos\ntrue\ntrue\ntelos\ntelos\ntrue\ntrue\n7\n2\n2\n2\n1\ntrue\ntrue\n"
    );
}

#[test]
fn tuple_prefix_replay_rejects_shadowing_getter_without_source() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::ArtifactDigest,
        section::SectionKind,
        semantic::{
            type_store::TypeV1,
            world::{CallableAssociatedResolutionKindV1, SemanticWorldV4},
        },
    };

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "stabletupleprojprefix",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
class Probe {
    Self.read(_ t: (Int, ready: Bool)) -> Bool { t.ready }
}
print(Probe.read((7, ready: true)))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build projection prefix test package");
    std::fs::remove_dir_all(project.join("src")).unwrap();

    // Mutate the SemanticWorldV4 so the TupleProjection claims label `"size"`,
    // which is shadowed by the Universe's canonical `Tuple.size` getter!
    let container = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
    let mut world = SemanticWorldV4::decode(container.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    let mut renamed_type = false;
    for entry in &mut world.type_graph.types {
        if let TypeV1::Tuple { tuple } = &mut entry.form {
            for element in &mut tuple.elements {
                if element.label.as_deref() == Some("ready") {
                    element.label = Some("size".into());
                    renamed_type = true;
                }
            }
        }
    }
    assert!(renamed_type, "expected labeled tuple type in SemanticWorldV4");
    let mut renamed_projection = false;
    for analysis in &mut world.callable_analyses {
        for res in &mut analysis.associated_resolutions {
            if let CallableAssociatedResolutionKindV1::TupleProjection { named: true, key, .. } = &mut res.kind
                && key == "ready"
            {
                *key = "size".into();
                renamed_projection = true;
            }
        }
    }
    assert!(renamed_projection, "expected named TupleProjection in SemanticWorldV4");

    let mutated_world = world.encode().unwrap();
    let mut header = container.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    header.semantic_digest = ArtifactDigest::digest_domain(telos_compiler_artifact::digest::DOMAIN_SEMANTIC_WORLD, &mutated_world);
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in container.directory() {
        let section = if entry.kind == SectionKind::SemanticWorld {
            mutated_world.clone()
        } else {
            container.require_section(entry.kind).unwrap().to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    let forged_bytes = builder.build().unwrap();
    let err = load_package_telosc_from_bytes(&forged_bytes, &universe, &[], &limits)
        .err()
        .expect("source-free prefix replay must reject named TupleProjection shadowed by Universe Tuple.size getter");
    assert!(
        format!("{err:?}").contains("Tuple behavior shadows imported projection"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn tuple_rest_capture_materializes_tuple_and_unit() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "g6_rest_capture",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor

class Probe {
  Self.pos(*xs: Int) -> (*: Int) { xs }
  Self.lab(**kw: String) -> (**: String) { kw }
  Self.all(***all: Any) -> (***: Any) { all }
}

let p0 = Probe.pos()
let p2 = Probe.pos(10, 20)
let l0 = Probe.lab()
let l1 = Probe.lab(name: "telos")
let a0 = Probe.all()
let a2 = Probe.all(7, ready: true)

let ok = (
  p0 == () and
  l0 == () and
  a0 == () and
  p2 == (10, 20) and
  p2[0] == 10 and
  p2[1] == 20 and
  l1[#name] == "telos" and
  a2[0] == 7 and
  a2[#ready] == true and
  TypeDescriptor(of: p2) == TypeDescriptor.reflect<(Int, Int)>() and
  TypeDescriptor(of: l1) == TypeDescriptor.reflect<(name: String)>() and
  TypeDescriptor(of: a2) == TypeDescriptor.reflect<(Int, ready: Bool)>() and
  TypeDescriptor(of: p0) == TypeDescriptor.reflect<Unit>()
)

if not ok {
  1 / 0
}
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build G6 rest capture package");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("G6 rest capture source-free execution");
}

#[test]
fn tuple_fusion_lazy_metadata_and_virtual_rest_counters() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());

    // Part A: descriptorCount only -> 0 element reifications (P10) + RestConsumer.count -> virtual rest elision (P08)
    let proj_count = package(
        &scratch.path().join("packages"),
        "g7_fusion_count",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor

fn scalar(_ value: Int, _ text: String) -> Int = (value, text)[0]

fn guaranteed(_ value: (Int, *: String, ready: Bool)) -> String | Bool {
  return value[1]
}

fn nestedSize(_ value: (Int, String, name: Symbol, ready: Bool)) -> Int {
  return value[1..3][1..].size
}

class RestConsumer {
  count(_ fixed: Int, ***tail: Any) -> Int = tail.size
}

fn descriptorCount(_ value: TypeDescriptor) -> Int {
  match value {
    TypeDescriptor::Applied(head, arguments) => arguments.size
    _ => 0
  }
}

let ok = (
  scalar(42, "unused") == 42 and
  guaranteed((1, ready: true)) == true and
  guaranteed((2, "a", ready: false)) == "a" and
  nestedSize((1, "a", name: #n, ready: true)) == 1 and
  RestConsumer().count(1, "a", name: #n) == 2 and
  descriptorCount(TypeDescriptor.reflect<Map<String, Int>>()) == 2
)

if not ok {
  1 / 0
}
"#,
            ),
        ],
    );
    let built_count = build_full_package_telosc(&proj_count, &universe, &[], &limits).expect("build G7 fusion count");
    std::fs::remove_dir_all(proj_count.join("src")).unwrap();
    let loaded_count = load_package_telosc_from_bytes(&built_count.bytes, &universe, &[], &limits).expect("load G7 fusion count");
    let mut vm_count = universe.new_vm().expect("source-free Universe VM");
    loaded_count.install_into(&mut vm_count).expect("run G7 fusion count");
    #[cfg(feature = "runtime-counters")]
    {
        assert_eq!(
            vm_count.runtime_counters.tuple.metadata_element_reifications, 0,
            "P10: descriptorCount must reify zero metadata elements"
        );
        assert!(
            vm_count.runtime_counters.tuple.virtual_rest_elisions >= 1,
            "P08: RestConsumer.count must elide rest tuple materialization"
        );
    }

    // Part B: descriptorLast -> exactly 1 element reification (P11)
    let proj_last = package(
        &scratch.path().join("packages"),
        "g7_fusion_last",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.reflect.type_descriptor import TypeDescriptor

fn descriptorLast(_ value: TypeDescriptor) -> Option<TypeDescriptor> {
  match value {
    TypeDescriptor::Applied(head, arguments) => arguments.at(-1)
    _ => None
  }
}

let last = descriptorLast(TypeDescriptor.reflect<Map<String, Int>>())
let ok = match last {
  Some(value) => value == TypeDescriptor.reflect<Int>()
  None => false
}

if not ok {
  1 / 0
}
"#,
            ),
        ],
    );
    let built_last = build_full_package_telosc(&proj_last, &universe, &[], &limits).expect("build G7 fusion last");
    std::fs::remove_dir_all(proj_last.join("src")).unwrap();
    let loaded_last = load_package_telosc_from_bytes(&built_last.bytes, &universe, &[], &limits).expect("load G7 fusion last");
    let mut vm_last = universe.new_vm().expect("source-free Universe VM");
    loaded_last.install_into(&mut vm_last).expect("run G7 fusion last");
    #[cfg(feature = "runtime-counters")]
    assert_eq!(
        vm_last.runtime_counters.tuple.metadata_element_reifications, 1,
        "P11: descriptorLast must reify only the single selected metadata element"
    );
}

#[test]
fn tuple_spec42_p01_to_p13_physical_ledger() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());

    let run_source = |name: &str, source: &str| -> VM {
        let proj = package(
            &scratch.path().join("packages"),
            name,
            &[],
            &[(".telos", "expose .main\n"), ("main.telos", source)],
        );
        let built = build_full_package_telosc(&proj, &universe, &[], &limits).unwrap_or_else(|e| panic!("build {name} failed: {e:?}"));
        std::fs::remove_dir_all(proj.join("src")).unwrap();
        let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).unwrap_or_else(|e| panic!("load {name} failed: {e:?}"));
        let mut vm = universe.new_vm().expect("source-free Universe VM");
        loaded.install_into(&mut vm).unwrap_or_else(|e| panic!("run {name} failed: {e:?}"));
        vm
    };

    // P01: Unit construction & empty slice allocate zero Tuple carriers, vs escaping positive-arity root.
    let p01_unit_src = |iters: usize| {
        format!(
            r#"
fn makeUnit() -> Unit {{ () }}
fn emptySlice(_ t: (Int, Int, Int)) -> Unit {{ t[0..0] }}
fn run() -> Unit {{
  let root = (1, 2, 3)
  let e = emptySlice(root)
  let mut i = 0
  while i < {iters} {{
    let u = makeUnit()
    i = i + 1
  }}
}}
run()
"#
        )
    };
    let vm_p01_unit_1 = run_source("p01_unit_1", &p01_unit_src(1));
    let vm_p01_unit_101 = run_source("p01_unit_101", &p01_unit_src(101));
    let p01_root_src = |iters: usize| {
        format!(
            r#"
fn makeRoot(_ a: Int, _ b: Int, _ c: Int) -> (Int, Int, Int) {{ (a, b, c) }}
fn run() -> Int {{
  let out = List<(Int, Int, Int)>()
  let mut i = 0
  while i < {iters} {{
    out.append(makeRoot(i, i + 1, i + 2))
    i = i + 1
  }}
  out.size
}}
if run() != {iters} {{ 1 / 0 }}
"#
        )
    };
    let vm_p01_root_1 = run_source("p01_root_1", &p01_root_src(1));
    let vm_p01_root_101 = run_source("p01_root_101", &p01_root_src(101));
    #[cfg(feature = "runtime-counters")]
    {
        let (u1, _) = vm_p01_unit_1.heap.allocation_totals();
        let (u101, _) = vm_p01_unit_101.heap.allocation_totals();
        let (r1, _) = vm_p01_root_1.heap.allocation_totals();
        let (r101, _) = vm_p01_root_101.heap.allocation_totals();
        assert_eq!(u101 - u1, 0, "P01: 100 extra Unit/emptySlice iterations must allocate zero heap objects");
        assert!(
            r101 - r1 >= 100,
            "P01: 100 extra escaping root iterations must allocate >= 100 objects (delta={})",
            r101 - r1
        );
    }

    // P02: Ordinary fixed non-rest send allocates zero Tuple/builder carriers, vs dynamic expansion.
    let p02_src = |iters: usize| {
        format!(
            r#"
fn add3(_ a: Int, _ b: Int, c: Int) -> Int = a + b + c
fn run() -> Int {{
  let mut total = 0
  let mut i = 0
  while i < {iters} {{
    total = total + add3(i, 1, c: 2)
    i = i + 1
  }}
  total
}}
let _ = run()
"#
        )
    };
    let vm_p02_1 = run_source("p02_fixed_1", &p02_src(1));
    let vm_p02_101 = run_source("p02_fixed_101", &p02_src(101));
    #[cfg(feature = "runtime-counters")]
    {
        let (f1, _) = vm_p02_1.heap.allocation_totals();
        let (f101, _) = vm_p02_101.heap.allocation_totals();
        assert_eq!(
            vm_p02_101.runtime_counters.tuple.virtual_rest_materializations, 0,
            "P02: fixed send must not materialize rest tuples"
        );
        assert_eq!(f101 - f1, 0, "P02: 100 extra fixed sends must allocate zero heap objects");
    }

    // P04, P05, P07, P08, P09, P12, P13: mixed intrinsics, dot, slice, forwarding, dynamic assembly.
    let vm_intrinsics = run_source(
        "p04_p05_p07_p08_p09_p12_p13",
        r#"
fn fixedDot(_ t: (Int, label: Int, other: Int)) -> Int = t.0 + t.label
fn guaranteed(_ value: (Int, *: String, ready: Bool)) -> String | Bool = value[1]
fn dynamicAt(_ t: (Int, String, Bool), _ idx: Int) -> Option<Int | String | Bool> = t.at(idx)
fn nestedOps(_ t: (Int, String, a: Bool, b: Symbol)) -> (Int, Int, Int, Symbol) {
  let s = t[1..3][0..1]
  (t.size, t.positionalSize, t.labeledSize, t.labelAt(0))
}
class Forwarder {
  leaf(_ fixed: Int, ***tail: Any) -> Int = tail.size
  fwd(_ fixed: Int, ***tail: Any) -> Int = self.leaf(fixed, ***tail)
}
fn checkAssembled(_ t: (Int, Int, x: Int, y: Int)) -> Bool = t.0 == 1 and t.x == 3
fn run() -> Bool {
  let root = (10, label: 20, other: 30)
  let dotOk = fixedDot(root) == 30
  let mut atOk = true
  let mut opsOk = true
  let mut k = 0
  while k < 4 {
    atOk = atOk and (guaranteed((1, "a", ready: true)) == "a")
    atOk = atOk and match dynamicAt((1, "x", true), 1) {
      Some(v) => v == "x"
      None => false
    }
    let ops = nestedOps((1, "a", a: true, b: #sym))
    opsOk = opsOk and ops.0 == 4 and ops.1 == 2 and ops.2 == 2 and ops.3 == #a
    k = k + 1
  }
  let missOk = match dynamicAt((1, "x", true), 99) {
    Some(_) => false
    None => true
  }
  let bigMissOk = match dynamicAt((1, "x", true), 1000000000000000000000000000000) {
    Some(_) => false
    None => true
  }
  let fwdOk = Forwarder().fwd(1, "a", name: #n) == 2
  let p = (1, 2)
  let l = (x: 3, y: 4)
  let asmOk = checkAssembled((*p, **l))
  dotOk and atOk and missOk and bigMissOk and opsOk and fwdOk and asmOk
}
if not run() {
  1 / 0
}
"#,
    );
    #[cfg(feature = "runtime-counters")]
    {
        let ri = &vm_intrinsics.runtime_counters.runtime_intrinsic;
        assert!(
            ri.operation("TupleSize").is_some_and(|c| c.fast_hits >= 1),
            "P07: TupleSize fast_hits expected; ops={:?}",
            ri.by_operation.keys().collect::<Vec<_>>()
        );
        assert!(
            ri.operation("TuplePositionalSize").is_some_and(|c| c.fast_hits >= 1),
            "P07: TuplePositionalSize fast_hits expected"
        );
        assert!(
            ri.operation("TupleLabeledSize").is_some_and(|c| c.fast_hits >= 1),
            "P07: TupleLabeledSize fast_hits expected"
        );
        assert!(
            ri.operation("TupleLabelAt").is_some_and(|c| c.fast_hits >= 1),
            "P07: TupleLabelAt fast_hits expected"
        );
        assert!(
            vm_intrinsics.runtime_counters.tuple.virtual_rest_elisions >= 1,
            "P08: forwarding/leaf rest elision expected"
        );
    }

    // P06 & Geometric arity scaling: slice [1..3] on 8-tuple vs 32-tuple has O(1) view allocation.
    let vm_geo_8 = run_source(
        "p06_geo_8",
        r#"
fn run() -> Bool {
  let r = (0, 1, 2, 3, 4, 5, 6, 7)
  let s = r[1..3]
  s.size == 2 and s.0 == 1
}
if not run() { 1 / 0 }
"#,
    );
    let vm_geo_32 = run_source(
        "p06_geo_32",
        r#"
fn run() -> Bool {
  let r = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31)
  let s = r[1..3]
  s.size == 2 and s.0 == 1
}
if not run() { 1 / 0 }
"#,
    );
    #[cfg(feature = "runtime-counters")]
    {
        let (a8, _) = vm_geo_8.heap.allocation_totals();
        let (a32, _) = vm_geo_32.heap.allocation_totals();
        assert_eq!(a8, a32, "P06 geometric: O(1) slice view allocation must not scale with root arity (8 vs 32)");
    }
    let _ = (
        vm_p01_unit_1,
        vm_p01_unit_101,
        vm_p01_root_1,
        vm_p01_root_101,
        vm_p02_1,
        vm_p02_101,
        vm_intrinsics,
        vm_geo_8,
        vm_geo_32,
    );
}

#[test]
fn tuple_match_scratch_provenance_rejects_forged_and_unwritten_paths() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "match_scratch_provenance",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
fn pick(_ opt: Option<Int>, _ idx: Int) -> String {
  let pair = match opt {
    Some(_) => (1, "a")
    None => (2, "b")
  }
  let _ = pair.at(idx)
  return pair[1]
}
print(pick(Some(1), 1))
print(pick(None, 1))
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("build match scratch provenance package");
    std::fs::remove_dir_all(project.join("src")).unwrap();

    // Baseline: unmutated artifact must pass validation and execute cleanly.
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit valid match scratch provenance");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute valid match scratch provenance");
    assert_eq!(captured.bytes(), b"a\nb\n");

    // Hostile Mutation A: forge an out-of-match span on a write into the match scratch slot.
    let mut forged_write_mutated = false;
    let forged_bytes = with_edited_executable(&built.bytes, &limits, |image| {
        for proto in &mut image.prototypes {
            let Some(scratch_slot) = proto.code.iter().enumerate().find_map(|(reserve_ip, inst)| match inst {
                I::ReserveScratchLocal { operand0 }
                    if !matches!(proto.code.get(reserve_ip + 1), Some(I::SetLocal { operand0: s }) if s == operand0)
                        && proto
                            .code
                            .iter()
                            .filter(|op| matches!(op, I::SetLocal { operand0: s } if s == operand0))
                            .count()
                            >= 2 =>
                {
                    Some(*operand0)
                }
                _ => None,
            }) else {
                continue;
            };
            if !proto.send_sites.iter().any(|site| site.tuple_at.is_some()) {
                continue;
            }
            for (ip, inst) in proto.code.iter().enumerate() {
                if matches!(inst, I::SetLocal { operand0 } if *operand0 == scratch_slot) {
                    if let Some(span) = proto.spans.get_mut(ip) {
                        span.start = 0;
                        span.end = 1;
                        forged_write_mutated = true;
                        break;
                    }
                }
            }
        }
    });
    assert!(forged_write_mutated, "test must locate and mutate a match scratch SetLocal span");
    let forged_err = load_package_telosc_from_bytes(&forged_bytes, &universe, &[], &limits)
        .err()
        .expect("validator must reject forged out-of-match write into match scratch slot");
    assert!(
        format!("{forged_err:?}").contains("mandatory Tuple at") || format!("{forged_err:?}").contains("disagrees with checked producers"),
        "unexpected forged-write error: {forged_err:?}"
    );

    // Hostile Mutation B: drop all writes to the match scratch slot so GetLocal reads an unwritten path.
    let mut unwritten_mutated = false;
    let unwritten_bytes = with_edited_executable(&built.bytes, &limits, |image| {
        for proto in &mut image.prototypes {
            let Some(scratch_slot) = proto.code.iter().enumerate().find_map(|(reserve_ip, inst)| match inst {
                I::ReserveScratchLocal { operand0 }
                    if !matches!(proto.code.get(reserve_ip + 1), Some(I::SetLocal { operand0: s }) if s == operand0)
                        && proto
                            .code
                            .iter()
                            .filter(|op| matches!(op, I::SetLocal { operand0: s } if s == operand0))
                            .count()
                            >= 2 =>
                {
                    Some(*operand0)
                }
                _ => None,
            }) else {
                continue;
            };
            if !proto.send_sites.iter().any(|site| site.tuple_at.is_some()) {
                continue;
            }
            for inst in &mut proto.code {
                if matches!(inst, I::SetLocal { operand0 } if *operand0 == scratch_slot) {
                    *inst = I::SetLocal { operand0: scratch_slot - 1 };
                    unwritten_mutated = true;
                }
            }
        }
    });
    assert!(unwritten_mutated, "test must locate and drop match scratch SetLocal writes");
    let unwritten_err = load_package_telosc_from_bytes(&unwritten_bytes, &universe, &[], &limits)
        .err()
        .expect("validator must reject unwritten match scratch slot reaching TupleAt");
    assert!(
        format!("{unwritten_err:?}").contains("mandatory Tuple at") || format!("{unwritten_err:?}").contains("disagrees with checked producers"),
        "unexpected unwritten-path error: {unwritten_err:?}"
    );
}

#[test]
fn tuple_loop_binding_survives_backedge_and_rejects_wrong_receiver() {
    use super::modules_package_chain_support::with_edited_executable;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "loop_tuple_binding",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
fn visit(_ rows: List<(value: Int,)>) -> Unit {
  for row in rows {
    let item: Option<Int> = Some(row.value)
    match item {
      Some(value) => { print(value) }
      None => {}
    }
  }
}
visit([(value: 3,), (value: 8,)])
"#,
            ),
        ],
    );
    let built = build_full_package_telosc(&project, &universe, &[], &limits).expect("compile loop projections");
    std::fs::remove_dir_all(project.join("src")).unwrap();
    let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("admit loop projections");
    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute both iterations without source");
    assert_eq!(captured.bytes(), b"3\n8\n");

    let wrong_receiver = with_edited_executable(&built.bytes, &limits, |image| {
        for prototype in &mut image.prototypes {
            if let Some(ip) = prototype
                .code
                .windows(2)
                .position(|pair| matches!(pair, [I::GetLocal { .. }, I::GetTupleSlot { .. }]))
            {
                prototype.code[ip] = I::GetLocal { operand0: 0 };
                return;
            }
        }
        panic!("missing loop variable projection");
    });
    let error = load_package_telosc_from_bytes(&wrong_receiver, &universe, &[], &limits)
        .err()
        .expect("a different receiver must fail validation");
    assert!(format!("{error:?}").contains("Tuple projection authority"), "{error:?}");
}

#[test]
fn primary_header_super_forwarding_preserves_parent_defaults_across_artifact_boundary() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");

    let parent_pkg = package(
        &root,
        "entitybase",
        &[],
        &[
            (".telos", "expose .model\nexpose .main\n"),
            (
                "model.telos",
                r#"
let mut parentCount = 0
fn nextParentTag() -> String {
  parentCount = parentCount + 1
  "p-" + parentCount.toString
}

export base class Entity(
  _ id: Int,
  tag: String = nextParentTag(),
)
"#,
            ),
            ("main.telos", ""),
        ],
    );

    let child_pkg = package(
        &root,
        "entitychild",
        &["entitybase"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from entitybase.model import Entity

class User(
  ***super,
  mut name: String,
) is Entity(***super)

let u1 = User(10, name: "ada")
let u2 = User(20, tag: "explicit", name: "grace")
let u3 = User(30, tag: _, name: "alan")
u1.name = "lovelace"
print(u1.id.toString + ":" + u1.tag + ":" + u1.name)
print(u2.id.toString + ":" + u2.tag + ":" + u2.name)
print(u3.id.toString + ":" + u3.tag + ":" + u3.name)
"#,
            ),
        ],
    );
    let parent_bytes = build_full_package_telosc(&parent_pkg, &universe, &[], &limits)
        .expect("compile entitybase artifact")
        .bytes;
    let child_bytes = build_full_package_telosc(&child_pkg, &universe, std::slice::from_ref(&parent_bytes), &limits)
        .expect("compile entitychild against parent artifact")
        .bytes;
    remove_package_source(&root);
    let child_loaded =
        load_package_telosc_from_bytes(&child_bytes, &universe, std::slice::from_ref(&parent_bytes), &limits).expect("load entitychild artifact");

    let mut vm = universe.new_vm().unwrap();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    child_loaded.install_into(&mut vm).expect("install entitychild");
    assert_eq!(captured.bytes(), b"10:p-1:lovelace\n20:explicit:grace\n30:p-2:alan\n");
}
