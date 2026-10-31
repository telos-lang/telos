//! Package artifacts compiled over other package artifacts.
//!
//! A diamond (`top` over `left` and `right`, both over `keys`) covers a
//! prefix chain beyond Universe and a dependency set in which a package
//! is admitted next to a sibling it was not built with. Every package is
//! compiled once to `.telosc`; `top` then loads and runs from artifacts
//! alone, whatever order its dependencies are given in.

use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{
    LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, load_universe_telosc_from_bytes, write_full_universe_telosc,
};
use telos_core::modules::canonical_universe::canonical_universe_program;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::semantic_lowering::LoweringSiteKind;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};
use std::path::Path;
use std::sync::Arc;

fn full_universe(limits: &ValidationLimits, scratch: &Path) -> Arc<LoadedUniverseArtifact> {
    let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| scratch.join("universe.telosc"));
    if path.is_file() {
        return load_universe_telosc(&path, limits).expect("load reusable full Universe artifact");
    }
    let program = canonical_universe_program().expect("canonical universe program");
    let built = build_full_universe_telosc(program, limits).expect("build full Universe artifact");
    write_full_universe_telosc(&path, &built).expect("write reusable full Universe artifact");
    load_universe_telosc_from_bytes(&built.bytes, limits).expect("load full Universe artifact")
}

/// Writes package `name` with `files` under `src/` and path dependencies on
/// the sibling packages `dependencies`.
fn package(root: &Path, name: &str, dependencies: &[&str], files: &[(&str, &str)]) -> std::path::PathBuf {
    let directory = root.join(name);
    std::fs::create_dir_all(directory.join("src")).expect("create package source root");
    let mut manifest = format!(
        "[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n\n[dependencies]\n"
    );
    for dependency in dependencies {
        manifest.push_str(&format!("{dependency} = {{ path = \"{}\" }}\n", root.join(dependency).display()));
    }
    std::fs::write(directory.join("Archon.toml"), manifest).expect("write package manifest");
    for (file, text) in files {
        std::fs::write(directory.join("src").join(file), text).expect("write package source");
    }
    directory
}

#[test]
fn nested_static_data_survives_source_free_package_loading() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let package = package(
        &root,
        "staticdata",
        &[],
        &[
            (".telos", "expose .main\n"),
            ("main.telos", include_str!("../../fixtures/language/static-data/static_data_product_nested.telos")),
        ],
    );
    let artifact = build_full_package_telosc(&package, &universe, &[], &limits)
        .expect("build package with static Data products");
    std::fs::remove_dir_all(package.join("src")).expect("remove source before loading");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits)
        .expect("load package without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package without source");
    assert_eq!(
        captured.bytes(),
        include_bytes!("../../fixtures/language/static-data/static_data_product_nested.expected"),
    );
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
            ("main.telos", "const corner: Vector<Int, 3> = [3, 5, 7]\nSystem.print(corner)\n"),
        ],
    );
    let artifact = build_full_package_telosc(&package, &universe, &[], &limits)
        .expect("build package with a value type argument");
    std::fs::remove_dir_all(package.join("src")).expect("remove source before loading");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits)
        .expect("load package without source");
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
                "data Point(_ x: Int, _ y: Int)\ndata Pair(_ first: Point, _ second: Point)\nconst bounds = Pair(Point(3, 5), Point(7, 11))\nexport bounds\n",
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
                "from dataprovider.data import bounds\nSystem.print(bounds.first.x)\nSystem.print(bounds.second.y)\nSystem.print(bounds === bounds)\n",
            ),
        ],
    );
    let provider = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact").bytes;
    let consumer = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider), &limits)
        .expect("build consumer against provider artifact").bytes;
    std::fs::remove_dir_all(&root).expect("remove both packages before loading");
    let loaded = load_package_telosc_from_bytes(&consumer, &universe, &[provider], &limits)
        .expect("load package chain without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package chain without source");
    assert_eq!(captured.bytes(), b"3\n11\ntrue\n");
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
                "from extentprovider.shapes import corner\nlet copy: Vector<Int, 3> = corner\nSystem.print(copy)\n",
            ),
        ],
    );
    let provider = build_full_package_telosc(&provider, &universe, &[], &limits)
        .expect("build provider artifact").bytes;
    let consumer = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider), &limits)
        .expect("build consumer against provider artifact").bytes;
    std::fs::remove_dir_all(&root).expect("remove both packages before loading");
    let loaded = load_package_telosc_from_bytes(&consumer, &universe, &[provider], &limits)
        .expect("load package chain without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package chain without source");
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), "Vector([3, 5, 7])\n");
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
                "from enumdep import UUIDVersion\nlet wrapped: Option<UUIDVersion> = Some(UUIDVersion::Random)\nif not (wrapped === Some(UUIDVersion::Random)) { throw Error.new(\"singleton mismatch\") }\n",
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
                "class Key {\n  mut _n: Int\n\n  @constructor\n  call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n",
            ),
            ("main.telos", "System.print(\"keys loaded\")\n"),
        ],
    );
    // Inside a method a bare `Key(..)` is a send to `self`, so the side
    // packages construct through `Key.call`.
    let side = |name: &str, class: &str, value: u32| {
        let source = format!("from keys.key import Key\n\nclass {class} {{\n  @class\n  make -> Key {{ Key.call({value}) }}\n}}\n\nexport {class}\n");
        package(
            &root,
            name,
            &["keys"],
            &[
                (".telos", &format!("expose .{name}\nexpose .main\n")),
                (&format!("{name}.telos"), &source),
                ("main.telos", "System.print(\"side loaded\")\n"),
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
                "from left.left import Left\nfrom right.right import Right\n\nlet total = Left.make.value + Right.make.value\nif total != 7 {\n  throw Error.new(\"diamond total \\(total)\")\n}\nSystem.print(\"diamond total \\(total)\")\n",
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
    let right = build(&right, &[&keys]);
    // `left` and `right` were each built beside `keys` alone; `top` admits
    // them together, in an order unrelated to how either was built.
    let top = build(&top, &[&right, &keys, &left]);

    // Loading has no package sources available, including transitive ones.
    std::fs::remove_dir_all(&root).expect("remove every package source before admission");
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

    for dependencies in [vec![&keys, &left, &right], vec![&right, &left, &keys]] {
        let dependencies = dependencies.into_iter().cloned().collect::<Vec<_>>();
        let loaded = load_package_telosc_from_bytes(&top, &universe, &dependencies, &limits).expect("load top over its dependency artifacts");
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
