//! Real package execution and runtime known-answer proofs across artifact boundaries.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::{ArtifactDigest, DOMAIN_MODULE_WORLD};
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::module::PortableLinkedReadV1;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world::{SemanticEdgeKindV1, SemanticNodeV1, SpanV1};
use telos_compiler_artifact::module_world_v5::{ExternalModuleIndex, ModuleRefV1, SemanticEdgeV2, SemanticNodeV2, SemanticRowV2};
use telos_compiler_artifact::module_world_v8::ModuleWorldV8;
use telos_compiler_artifact::section::SectionKind;
use telos_core::modules::canonical_artifact::{build_full_universe_telosc, load_universe_telosc, write_full_universe_telosc};
use telos_core::modules::canonical_universe::canonical_universe_program;
use telos_core::modules::compile::{AnalyzedProgram, EntrySelection, ProgramAnalyzer, ProgramCompiler};
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::StableProjectRef;

const RUNNER: &str = "modules_package_acceptance::fresh_process_package_acceptance_runner";
fn sha1_entry(scratch: &Path) -> EntrySelection {
    EntrySelection::Project(scratch.join("sha1-vectors"))
}

fn package_conformance_project(scratch: &Path, package: &str) -> PathBuf {
    let repo_package = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../packages/{package}"));
    let project = scratch.join(format!("{package}-conformance"));
    let dependency = project.join(package);
    copy_source(&repo_package, &dependency);
    copy_source(&repo_package.join("tests/src"), &project.join("src"));

    let namespace = format!("{package}_tests");
    let manifest = format!(
        "[package]\nname = \"{package}-conformance\"\nnamespace = \"{namespace}\"\nversion = \"0.0.0\"\n\n[lib]\n\n[[bin]]\nname = \"{package}-conformance\"\nentry = \"{namespace}.main\"\n\n[dependencies]\n{package} = {{ path = \"{package}\" }}\n"
    );
    std::fs::write(project.join("Archon.toml"), manifest).unwrap();
    project
}

fn measure_source_project(scratch: &Path) -> PathBuf {
    let measure_source = scratch.join("measure");
    let source_package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/measure");
    std::fs::create_dir_all(measure_source.join("src")).expect("create measure source root");
    copy_source(&source_package.join("src"), &measure_source.join("src"));
    std::fs::copy(source_package.join("Archon.toml"), measure_source.join("Archon.toml")).expect("copy measure manifest");
    measure_source
}

fn measure_runtime_project(scratch: &Path, package: &str, namespace: &str) -> PathBuf {
    let runtime = scratch.join(package);
    let source_package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/measure/tests/runtime/src");
    std::fs::create_dir_all(runtime.join("src")).expect("create measure runtime source root");
    copy_source(&source_package, &runtime.join("src"));
    if namespace != "measure_tests" {
        rewrite_telos_namespace(&runtime.join("src"), "measure_tests", namespace);
    }
    std::fs::write(
        runtime.join("Archon.toml"),
        format!(
            "[package]\nname = \"{package}\"\nnamespace = \"{namespace}\"\nversion = \"0.0.0\"\n\n[lib]\n\n[[bin]]\nname = \"{package}\"\nentry = \"{namespace}.main\"\n\n[dependencies]\nmeasure = {{ path = \"../measure\" }}\n"
        ),
    )
    .expect("write measure runtime manifest");
    runtime
}

/// Every runtime case in `packages/measure/tests/runtime`; each must report one `pass` record.
const MEASURE_RUNTIME_CASES: usize = 52;

fn assert_measure_runtime_cases_pass(output: &str, consumer: &str) {
    assert!(!output.contains("##archon-test\tfail\t"), "{consumer} reported a failed measure case: {output}");
    assert_eq!(
        output.matches("##archon-test\tpass\t").count(),
        MEASURE_RUNTIME_CASES,
        "{consumer} must report every measure runtime case as a named pass: {output}"
    );
}

fn rewrite_telos_namespace(root: &Path, from: &str, to: &str) {
    for entry in std::fs::read_dir(root).expect("read package source directory") {
        let path = entry.expect("read source directory entry").path();
        if path.is_dir() {
            rewrite_telos_namespace(&path, from, to);
        } else if path.extension().is_some_and(|extension| extension == "telos") {
            let source = std::fs::read_to_string(&path).expect("read Telos source");
            std::fs::write(&path, source.replace(from, to)).expect("rewrite test namespace");
        }
    }
}

fn universe_path(scratch: &Path) -> PathBuf {
    let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| scratch.join("universe.telosc"));
    if !path.is_file() {
        let program = canonical_universe_program().expect("current canonical Universe program");
        let built = build_full_universe_telosc(program, &ValidationLimits::default()).expect("build current full Universe artifact");
        write_full_universe_telosc(&path, &built).expect("save full Universe artifact for fresh processes");
    }
    let loaded = load_universe_telosc(&path, &ValidationLimits::default()).expect("validate full Universe artifact");
    assert!(loaded.has_portable_executable());
    path
}

fn child(universe: &Path, scratch: &Path, mode: &str) -> Output {
    Command::new(std::env::current_exe().unwrap())
        .args([RUNNER, "--exact", "--nocapture", "--test-threads=1"])
        .env("TELOS_TEST_PACKAGE_ACCEPTANCE_UNIVERSE", universe)
        .env("TELOS_TEST_PACKAGE_ACCEPTANCE_ROOT", scratch)
        .env("TELOS_TEST_PACKAGE_ACCEPTANCE_MODE", mode)
        .env("TELOS_DENY_SOURCE_BOOTSTRAP", "1")
        .output()
        .expect("run isolated artifact acceptance process")
}

fn successful_child(universe: &Path, scratch: &Path, mode: &str) -> Output {
    let output = child(universe, scratch, mode);
    assert!(
        output.status.success(),
        "{mode}: stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn assert_package_conformance_runs_on_source_and_artifact_vms(package: &str) {
    let scratch = tempfile::tempdir().unwrap();
    let project = package_conformance_project(scratch.path(), package);
    let expected = source_output(EntrySelection::Project(project.clone()));
    let universe = universe_path(scratch.path());
    let mode = format!("{package}-conformance");
    let output = successful_child(&universe, scratch.path(), &mode);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let begin = format!("BEGIN_{mode}\n");
    let end = format!("END_{mode}\n");
    let actual = stdout.split_once(&begin).unwrap().1.split_once(&end).unwrap().0;
    assert_eq!(
        actual.as_bytes(),
        expected,
        "{package} conformance output differs between source and artifact Universe VMs"
    );
}

fn copy_source(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let destination = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_source(&entry.path(), &destination);
        } else {
            std::fs::copy(entry.path(), destination).unwrap();
        }
    }
}

fn slotmap_copy(scratch: &Path) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/slotmap");
    let target = scratch.join("slotmap");
    copy_source(&source.join("src"), &target.join("src"));
    std::fs::copy(source.join("Archon.toml"), target.join("Archon.toml")).unwrap();
    target
}

fn source_output(entry: EntrySelection) -> Vec<u8> {
    let analyzed = ProgramAnalyzer::analyze_entry_selection(entry).expect("source-backed analysis");
    analyzed_output(&analyzed)
}

fn analyzed_output(analyzed: &AnalyzedProgram) -> Vec<u8> {
    let compiled = ProgramCompiler::compile_analyzed(analyzed).expect("source-backed compilation");
    let sink = BufferedOutput::new();
    let output = sink.handle();
    VM::new_with_output(Box::new(sink)).run_compiled(&compiled).expect("source-backed execution");
    output.bytes()
}

fn assert_data_root_order_is_insertion_independent(analyzed: &AnalyzedProgram) {
    use std::sync::Arc;
    use telos_core::modules::semantic_lowering::data_construction_type_roots;
    use telos_semantic::checker::CallableAnalysisTable;
    let mut rows = analyzed.semantic.callable_analyses.iter().collect::<Vec<_>>();
    rows.sort_by_key(|(callable, _)| *callable);
    let snapshot = |reversed| {
        let mut table = CallableAnalysisTable::new();
        let mut ordered = rows.clone();
        if reversed {
            ordered.reverse();
        }
        for (callable, analysis) in ordered {
            table.insert_source(callable.clone(), analysis.clone()).unwrap();
        }
        analyzed.semantic.as_ref().clone().with_callable_analyses(Arc::new(table))
    };
    let forward = snapshot(false);
    let reverse = snapshot(true);
    let mut multiple_roots = false;
    for module in analyzed.linked.modules.keys() {
        let roots = data_construction_type_roots(module, &forward).unwrap();
        multiple_roots |= roots.len() > 1;
        assert_eq!(
            roots,
            data_construction_type_roots(module, &reverse).unwrap(),
            "data root ordinal order in {module}"
        );
    }
    assert!(multiple_roots, "fixture must discriminate data-construction ordinal swaps");
}

#[test]
fn slotmap_full_package_executes_after_source_removal_and_rejects_hostile_dependencies() {
    let scratch = tempfile::tempdir().unwrap();
    let universe = universe_path(scratch.path());
    let package = slotmap_copy(scratch.path());
    let analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(package.clone())).unwrap();
    assert_data_root_order_is_insertion_independent(&analyzed);
    let expected = analyzed_output(&analyzed);
    assert!(String::from_utf8_lossy(&expected).contains("Socrates key is stale"));
    successful_child(&universe, scratch.path(), "build");
    std::fs::remove_dir_all(package.join("src")).unwrap();
    assert_eq!(std::fs::read(package.join("src/main.telos")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    successful_child(&universe, scratch.path(), "source-unavailable");
    let output = successful_child(&universe, scratch.path(), "run");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let actual = stdout
        .split_once("BEGIN_SLOTMAP_ARTIFACT\n")
        .unwrap()
        .1
        .split_once("END_SLOTMAP_ARTIFACT\n")
        .unwrap()
        .0;
    assert_eq!(actual.as_bytes(), expected);
}

#[test]
fn slotmap_full_package_bytes_are_stable_across_processes_and_checkout_paths() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let universe = universe_path(first.path());
    slotmap_copy(first.path());
    slotmap_copy(second.path());
    successful_child(&universe, first.path(), "build");
    successful_child(&universe, second.path(), "build");
    let first_bytes = std::fs::read(first.path().join("slotmap.telosc")).unwrap();
    let second_bytes = std::fs::read(second.path().join("slotmap.telosc")).unwrap();
    if first_bytes != second_bytes {
        let limits = ValidationLimits::default();
        let a = TeloscContainerView::parse(&first_bytes, &limits).unwrap();
        let b = TeloscContainerView::parse(&second_bytes, &limits).unwrap();
        eprintln!("first header: {:?}\nsecond header: {:?}", a.header(), b.header());
        panic!(
            "fresh-process package artifact bytes differ ({} vs {}); retained {} and {}",
            first_bytes.len(),
            second_bytes.len(),
            first.keep().display(),
            second.keep().display()
        );
    }
}

#[test]
fn sha1_known_answer_vectors_execute_on_source_and_artifact_vms() {
    let scratch = tempfile::tempdir().unwrap();
    let project = scratch.path().join("sha1-vectors");
    std::fs::create_dir_all(project.join("src")).unwrap();
    std::fs::write(
        project.join("Archon.toml"),
        "[package]\nname = \"sha1_vectors\"\nnamespace = \"sha1_vectors\"\nversion = \"0.0.0\"\n[lib]\n[[bin]]\nname = \"sha1_vectors\"\nentry = \"sha1_vectors.main\"\n",
    )
    .unwrap();
    std::fs::write(project.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(project.join("src/main.telos"), include_str!("../../../../packages/uuid/tests/sha1.telos")).unwrap();
    assert_eq!(source_output(sha1_entry(scratch.path())), b"PASS uuid-sha1\n");
    let universe = universe_path(scratch.path());
    let output = successful_child(&universe, scratch.path(), "sha1");
    assert!(String::from_utf8_lossy(&output.stdout).contains("PASS uuid-sha1\n"));
}

#[test]
fn uuid_package_conformance_runs_on_source_and_artifact_vms() {
    assert_package_conformance_runs_on_source_and_artifact_vms("uuid");
}

#[test]
fn snowflake_package_conformance_runs_on_source_and_artifact_vms() {
    assert_package_conformance_runs_on_source_and_artifact_vms("snowflake");
}

#[test]
fn nanoid_package_conformance_runs_on_source_and_artifact_vms() {
    assert_package_conformance_runs_on_source_and_artifact_vms("nanoid");
}

fn replace_section(bytes: &[u8], kind: SectionKind, payload: Vec<u8>) -> Vec<u8> {
    let view = TeloscContainerView::parse(bytes, &ValidationLimits::default()).unwrap();
    let mut header = view.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    if kind == SectionKind::ModuleWorld {
        header.interface_digest = ArtifactDigest::digest_domain(DOMAIN_MODULE_WORLD, &payload);
    }
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        let section = if entry.kind == kind {
            payload.clone()
        } else {
            view.require_section(entry.kind).unwrap().to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    builder.build().unwrap()
}

#[test]
fn fresh_process_package_acceptance_runner() {
    let Some(universe) = std::env::var_os("TELOS_TEST_PACKAGE_ACCEPTANCE_UNIVERSE") else {
        return;
    };
    assert_eq!(std::env::var("TELOS_DENY_SOURCE_BOOTSTRAP").as_deref(), Ok("1"));
    let count = telos_semantic::canonical_image::canonical_universe_formal_image_build_count;
    assert_eq!(count(), 0);
    let limits = ValidationLimits::default();
    let universe = load_universe_telosc(Path::new(&universe), &limits).expect("load artifact Universe");
    let scratch = PathBuf::from(std::env::var_os("TELOS_TEST_PACKAGE_ACCEPTANCE_ROOT").unwrap());
    let artifact = scratch.join("slotmap.telosc");
    let mode = std::env::var("TELOS_TEST_PACKAGE_ACCEPTANCE_MODE").unwrap();
    match mode.as_str() {
        "build" => {
            let built = build_full_package_telosc(scratch.join("slotmap"), &universe, &[], &limits).expect("build real SlotMap full package artifact");
            let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("validate built package artifact");
            assert!(loaded.is_executable());
            assert_eq!(loaded.modules().len(), 4);
            std::fs::write(artifact, built.bytes).unwrap();
        }
        "source-unavailable" => {
            assert!(!scratch.join("slotmap/src").exists());
            assert!(
                build_full_package_telosc(scratch.join("slotmap"), &universe, &[], &limits).is_err(),
                "source-backed package build must fail after source removal"
            );
        }
        "run" => {
            assert!(!scratch.join("slotmap/src").exists());
            let bytes = std::fs::read(artifact).unwrap();
            let reject = |candidate: &[u8], dependencies: &[Vec<u8>], reason: &str| {
                let error = load_package_telosc_from_bytes(candidate, &universe, dependencies, &limits)
                    .err()
                    .expect("hostile package must be rejected");
                assert!(error.to_string().contains(reason), "expected {reason}: {error}");
                assert!(
                    load_package_telosc_from_bytes(&bytes, &universe, &[], &limits).is_ok(),
                    "valid retry after rejection"
                );
            };
            reject(&bytes, std::slice::from_ref(&bytes), "one artifact twice");
            let mut corrupted = bytes.clone();
            *corrupted.last_mut().unwrap() ^= 1;
            reject(&corrupted, &[], "digest");
            let view = TeloscContainerView::parse(&bytes, &limits).unwrap();
            let mut module_world = ModuleWorldV8::decode(view.require_section(SectionKind::ModuleWorld).unwrap(), &limits).unwrap();
            let world = &mut module_world.module_world.module_world;
            // Add a referenced unknown upstream module without invalidating
            // existing semantic runtime-requirement dependencies.
            let mut external = world.external_modules.last().expect("SlotMap uses Universe modules").clone();
            let mut path = external.path.to_vec();
            path.push("missing_for_artifact_test".into());
            external.path = path.into_boxed_slice();
            let index = ExternalModuleIndex(u32::try_from(world.external_modules.len()).unwrap());
            world.external_modules.push(external);
            let edge = SemanticEdgeV2 {
                target: SemanticNodeV2::Module {
                    module: ModuleRefV1::External { module: index },
                },
                kind: SemanticEdgeKindV1::TypeReference,
                span: SpanV1 { start: 0, end: 0 },
            };
            if let Some(row) = world.semantic_rows.first_mut() {
                row.edges.push(edge);
            } else {
                world.semantic_rows.push(SemanticRowV2 {
                    node: SemanticNodeV1::Module { module: world.entry },
                    edges: vec![edge],
                });
            }
            world.refresh_portable_topology_fingerprint().unwrap();
            reject(
                &replace_section(&bytes, SectionKind::ModuleWorld, module_world.encode().unwrap()),
                &[],
                "absent from admitted prefix",
            );
            let mut budget = AllocationBudget::new(128 * 1024 * 1024);
            let mut executable = ExecutableImageV1::decode(
                view.require_section(SectionKind::Executable).unwrap(),
                &limits,
                &ExecutableImageLimitsV1::default(),
                &mut budget,
            )
            .unwrap();
            let read = executable
                .modules
                .iter_mut()
                .flat_map(|module| module.linked_reads.iter_mut())
                .find(|read| match read {
                    PortableLinkedReadV1::Module { module }
                    | PortableLinkedReadV1::Binding { module, .. }
                    | PortableLinkedReadV1::StaticConstant { module, .. } => {
                        matches!(&module.project, StableProjectRef::Builtin { .. })
                    }
                })
                .expect("SlotMap executable has upstream Universe linked reads");
            let (PortableLinkedReadV1::Module { module } | PortableLinkedReadV1::Binding { module, .. } | PortableLinkedReadV1::StaticConstant { module, .. }) =
                read;
            module.path = vec!["missing_for_artifact_test".into()].into_boxed_slice();
            reject(
                &replace_section(&bytes, SectionKind::Executable, executable.encode().unwrap()),
                &[],
                "absent from the prefix image",
            );
            let loaded = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits).unwrap();
            let mut vm = universe.new_vm().expect("source-free Universe VM");
            println!("BEGIN_SLOTMAP_ARTIFACT");
            loaded.install_into(&mut vm).expect("initialize SlotMap from package bytecode");
            println!("END_SLOTMAP_ARTIFACT");
        }
        "sha1" => {
            let compiled = universe
                .compile_user_entry(sha1_entry(&scratch))
                .expect("compile SHA-1 known answers over artifact authority");
            universe
                .new_vm()
                .expect("artifact Universe VM")
                .run_compiled(&compiled)
                .expect("artifact-backed SHA-1 known answers");
        }
        "uuid-conformance" | "snowflake-conformance" | "nanoid-conformance" => {
            let project = scratch.join(&mode);
            let entry = EntrySelection::Project(project);
            let compiled = universe
                .compile_user_entry(entry)
                .expect("compile package conformance against artifact Universe");
            println!("BEGIN_{mode}");
            universe
                .new_vm()
                .expect("artifact Universe VM")
                .run_compiled(&compiled)
                .expect("execute package conformance against artifact Universe");
            println!("END_{mode}");
        }
        "error-recipes" => {
            for project in ["provider", "consumer"] {
                assert!(!scratch.join(project).join("src").exists());
            }
            let dependencies = [std::fs::read(scratch.join("provider.telosc")).unwrap()];
            let bytes = std::fs::read(scratch.join("consumer.telosc")).unwrap();
            let loaded = load_package_telosc_from_bytes(&bytes, &universe, &dependencies, &limits).expect("load recipe consumer");
            let mut vm = universe.new_vm().expect("artifact Universe VM");
            let output = BufferedOutput::new();
            let handle = output.handle();
            vm.set_output(Box::new(output));
            if let Err(error) = loaded.install_into(&mut vm) {
                panic!(
                    "source-denied recipe consumer failed after {:?} at {:?}: {error:?}",
                    String::from_utf8_lossy(&handle.bytes()),
                    vm.capture_frames(0)
                );
            }
            assert_eq!(handle.bytes(), RECIPE_OUTPUT);
            use telos_semantic::error_recipe::{DescriptionPart, HostPart};
            let (snapshot, owner, recipe) = vm
                .typing_registry
                .semantic_snapshots()
                .find_map(|snapshot| {
                    snapshot
                        .error_recipes
                        .iter()
                        .find(|(owner, _)| owner.name.as_ref() == "WireError")
                        .map(|(id, r)| (snapshot, id, r))
                })
                .expect("decoded error metadata");
            assert_eq!(recipe.sites.len(), 2);
            assert_ne!(recipe.sites[0].variant, recipe.sites[1].variant);
            let case = recipe.sites[0].variant.as_ref();
            let docs = snapshot.public_error_description(owner, case).expect("exported case");
            assert_eq!(docs.code, Some("E_WIRE"));
            assert_eq!(docs.message, [DescriptionPart::Literal("invalid byte "), DescriptionPart::Placeholder]);
            assert_eq!(docs.help, [DescriptionPart::Literal("check byte "), DescriptionPart::Placeholder]);
            let host = snapshot.host_error_description(owner, case).unwrap();
            assert!(matches!(
                host.message.as_deref(),
                Some([HostPart::Literal("invalid byte "), HostPart::Int { index: 0, .. }])
            ));
            assert!(matches!(
                host.help.as_deref(),
                Some([HostPart::Literal("check byte "), HostPart::Int { index: 1, .. }])
            ));
            for snapshot in vm.typing_registry.semantic_snapshots() {
                for local in snapshot.error_recipes.keys().filter(|owner| owner.name.as_ref() == "LocalFailure") {
                    assert!(snapshot.public_error_description(local, None).is_none());
                    assert!(snapshot.host_error_description(local, None).is_none());
                }
            }
            println!("END_RECIPES");
        }
        "guest-errors" => {
            for project in ["provider", "consumer"] {
                assert!(!scratch.join(project).join("src").exists());
            }
            let dependencies = [std::fs::read(scratch.join("provider.telosc")).unwrap()];
            let bytes = std::fs::read(scratch.join("consumer.telosc")).unwrap();
            let loaded = load_package_telosc_from_bytes(&bytes, &universe, &dependencies, &limits).expect("load error consumer");
            let mut vm = universe.new_vm().expect("artifact Universe VM");
            assert_guest_error_output(&mut vm, |vm| {
                loaded.install_into(vm).expect("execute error consumer");
            });
            let actual = vm
                .typing_registry
                .semantic_snapshots()
                .find_map(|snapshot| guest_error_facts(snapshot))
                .expect("decoded guest operations");
            assert_eq!(actual, std::fs::read_to_string(scratch.join("expected-operations.txt")).unwrap());
            println!("END_GUEST_ERRORS");
        }
        "measure-run" => {
            let measure_source = scratch.join("measure/src");
            let runtime_source = scratch.join("measure_runtime/src");
            let runtime_b_source = scratch.join("measure_runtime_b/src");
            assert!(!measure_source.exists(), "measure dependency source must be absent during artifact loading");
            assert!(!runtime_source.exists(), "measure runtime source must be absent during artifact loading");
            assert!(
                !runtime_b_source.exists(),
                "second measure runtime source must be absent during artifact loading"
            );

            let measure_bytes = std::fs::read(scratch.join("measure.telosc")).expect("read measure dependency artifact");
            let runtime_bytes = std::fs::read(scratch.join("measure_runtime.telosc")).expect("read measure runtime artifact");
            let runtime_b_bytes = std::fs::read(scratch.join("measure_runtime_b.telosc")).expect("read second measure runtime artifact");
            let dependencies = [measure_bytes];
            let runtime =
                load_package_telosc_from_bytes(&runtime_bytes, &universe, &dependencies, &limits).expect("load measure runtime artifact over its dependencies");
            let runtime_b = load_package_telosc_from_bytes(&runtime_b_bytes, &universe, &dependencies, &limits)
                .expect("load second measure runtime artifact over its dependencies");

            println!("BEGIN_MEASURE_ARTIFACT_A");
            let mut vm_a = universe.new_vm().expect("source-free Universe VM for consumer A");
            let output_a = BufferedOutput::new();
            let captured_a = output_a.handle();
            vm_a.set_output(Box::new(output_a));
            runtime
                .install_into(&mut vm_a)
                .expect("install measure dependency and execute consumer A from artifacts");
            let output_a = String::from_utf8(captured_a.bytes()).expect("consumer A runtime output is UTF-8");
            assert_measure_runtime_cases_pass(&output_a, "consumer A");
            println!("END_MEASURE_ARTIFACT_A");

            println!("BEGIN_MEASURE_ARTIFACT_B");
            let mut vm_b = universe.new_vm().expect("source-free Universe VM for consumer B");
            let output_b = BufferedOutput::new();
            let captured_b = output_b.handle();
            vm_b.set_output(Box::new(output_b));
            runtime_b
                .install_into(&mut vm_b)
                .expect("install measure dependency and execute consumer B from artifacts");
            let output_b = String::from_utf8(captured_b.bytes()).expect("consumer B runtime output is UTF-8");
            assert_measure_runtime_cases_pass(&output_b, "consumer B");
            println!("END_MEASURE_ARTIFACT_B");
        }
        "parse-build" => {
            let built = build_full_package_telosc(scratch.join("parse"), &universe, &[], &limits).expect("build real Parse full package artifact");
            let loaded = load_package_telosc_from_bytes(&built.bytes, &universe, &[], &limits).expect("validate built Parse package artifact");
            assert!(loaded.is_executable());
            std::fs::write(scratch.join("parse.telosc"), built.bytes).unwrap();
        }
        "parse-source-unavailable" => {
            assert!(!scratch.join("parse/src").exists());
            assert!(
                build_full_package_telosc(scratch.join("parse"), &universe, &[], &limits).is_err(),
                "source-backed Parse package build must fail after source removal"
            );
        }
        "parse-run" => {
            assert!(!scratch.join("parse/src").exists());
            let bytes = std::fs::read(scratch.join("parse.telosc")).unwrap();
            let loaded = load_package_telosc_from_bytes(&bytes, &universe, &[], &limits).expect("admit Parse package artifact");
            let mut vm = universe.new_vm().expect("source-free Universe VM");
            println!("BEGIN_PARSE_ARTIFACT");
            loaded.install_into(&mut vm).expect("initialize Parse from package bytecode");
            println!("END_PARSE_ARTIFACT");
        }
        mode => panic!("unknown package acceptance mode {mode}"),
    }
    assert_eq!(count(), 0, "artifact child must never build canonical source authority");
}

/// Only stable identities and source coordinates cross the process boundary.
/// The child obtains the actual products from the decoded package alone.
fn guest_error_facts(snapshot: &telos_semantic::SemanticSnapshot) -> Option<String> {
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    use telos_semantic::types::store::TypeData;

    let (owner, handler) = snapshot.callable_analyses.iter().find(|(id, _)| id.selector.encode() == "recoverDomain(_)")?;
    let registered = telos_semantic::core_surface::trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).unwrap();
    let mut facts = Vec::new();
    let mut selected = None;
    for selector in ["sendDomain(_)", "throwDomain(_)"] {
        let (_, body) = snapshot
            .callable_analyses
            .iter()
            .find(|(id, _)| id.owner == owner.owner && id.selector.encode() == selector)
            .unwrap_or_else(|| panic!("missing {selector}"));
        assert!(body.exits.normal_returns.is_empty(), "fallthrough from {selector}");
        let mut sites = body.expressions.values().filter_map(|expr| match &expr.trait_dispatch {
            Some(TraitDispatchSite::Evidenced(proof)) if proof.requirement.source_callable() == registered => Some((expr, proof)),
            _ => None,
        });
        let (expr, proof) = sites.next().unwrap_or_else(|| panic!("missing checked {selector}"));
        assert!(sites.next().is_none());
        assert_eq!(expr.knowledge.ty(), Some(snapshot.store.never()));
        assert_eq!(
            snapshot.store.nominal_origin_declaration(proof.exact_target).unwrap().name.as_ref(),
            "MessageError"
        );
        if let Some((other, range)) = selected {
            assert_eq!(proof, other);
            assert_ne!(expr.range, range);
        }
        selected = Some((proof, expr.range));
        facts.push(format!(
            "{selector} {:?} {:?} {} {}",
            expr.range,
            proof.requirement,
            body.exits.throws.len(),
            body.exits.unreachable
        ));
    }
    let binding = |name: &str| {
        handler
            .bindings
            .values()
            .find(|binding| binding.name == name)
            .unwrap_or_else(|| panic!("missing {name}"))
    };
    let payload = binding("exact");
    let event = binding("event");
    assert_ne!(payload.binding, event.binding);
    let TypeData::ExactCase { variant, .. } = snapshot.store.get(payload.current.ty().unwrap()) else {
        panic!("lost exact payload type");
    };
    let case = snapshot.store.variant_identity(*variant);
    assert_eq!(case.owner.name.as_ref(), "UnwrapError");
    assert_eq!(case.selector.encode(), "ErrResult(error,note)");
    assert_eq!(
        snapshot.store.nominal_origin_declaration(event.current.ty().unwrap()),
        Some(&telos_semantic::core_surface::raised_declaration())
    );
    assert_eq!(handler.exits.normal_returns.len(), 1);
    use telos_semantic::checker::type_test::{TypeTestClassification, TypeTestRuntimeEvidence};
    let mut tests = handler.type_tests.values();
    let test = tests.next().expect("checked handler membership");
    assert!(tests.next().is_none());
    assert!(!test.negated && test.subject_type.is_none());
    assert_eq!(test.static_target_type(), payload.current.ty());
    assert_eq!(test.source_range, handler.expressions.get(&test.expression).unwrap().range);
    let TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Reified { target, viewer }) = &test.classification else {
        panic!("expected an exact case membership check");
    };
    assert_eq!(Some(*target), payload.current.ty());
    assert_eq!(viewer, owner.owner.module());
    facts.push(format!("{case:?} {:?} {:?} {:?}", test.source_range, payload.range, event.range));
    Some(facts.join("\n"))
}

fn assert_guest_error_output(vm: &mut VM, execute: impl FnOnce(&mut VM)) {
    let stdout = BufferedOutput::new();
    let stderr = BufferedOutput::new();
    let (out, err) = (stdout.handle(), stderr.handle());
    vm.set_output(Box::new(stdout));
    vm.set_stderr(Box::new(stderr));
    execute(vm);
    assert_eq!(String::from_utf8(err.bytes()).unwrap(), "");
    let expected = concat!(
        "42\noriginal\nreturned\nread(_) slot 0\ncleanup\n",
        "concrete\nerased\ngeneric\nread(_) slot 0\nthrow\n",
        "2\n1\ntrue\né�\n2\ntrue\né!\né!\n",
        "true\ntrue\ntrue\nf(_)\n",
        "plugin\nplugin\ntrue\ntrue\ntrue\n71\nplugin\n",
        "reading: expected success, found a failure\ntrue\nreading\ntrue\ntrue\n",
        "looking: expected a value, found None\ndomain\nexpected success, found a failure\n",
        "5\n6\nboundary\nboundary\ncause plugin\n",
    );
    assert_eq!(String::from_utf8(out.bytes()).unwrap(), expected);
}

#[test]
fn guest_errors_mixed_client_on_cold_universe() {
    let scratch = tempfile::tempdir().unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/modules/guest_errors");
    copy_source(&fixtures, scratch.path());
    let image = telos_semantic::canonical_image::canonical_universe_formal_image().expect("cold Universe semantics");
    let entry = EntrySelection::Project(scratch.path().join("consumer"));
    let program = ProgramCompiler::compile_entry_selection_with_image(entry, image.clone()).expect("compile cold guest error fixtures");
    assert_guest_error_output(&mut VM::new_from_source(), |vm| {
        vm.run_compiled(&program).expect("execute cold mixed consumer");
    });
}

#[test]
fn guest_errors_survive_provider_source_removal() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/modules/guest_errors");
    copy_source(&fixtures, root);
    let consumer = root.join("consumer");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(consumer.clone())).expect("compile guest error fixtures");
    let facts = guest_error_facts(program.semantic_snapshot.as_ref().unwrap()).expect("checked guest operations");
    std::fs::write(root.join("expected-operations.txt"), facts).unwrap();
    assert_guest_error_output(&mut VM::new(), |vm| {
        vm.run_compiled(&program).expect("execute source consumer");
    });

    let path = universe_path(root);
    let limits = ValidationLimits::default();
    let universe = load_universe_telosc(&path, &limits).unwrap();
    let provider = root.join("provider");
    let library = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build error provider");
    std::fs::write(root.join("provider.telosc"), &library.bytes).unwrap();
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let executable =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&library.bytes), &limits).expect("compile consumer without provider source");
    let view = TeloscContainerView::parse(&executable.bytes, &limits).unwrap();
    let caps = ExecutableImageLimitsV1::default();
    let mut image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &caps,
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .unwrap();
    assert!(image.requires_executable_schema_v52());
    assert_eq!(image.compatibility.executable_schema, 52);
    use telos_compiler_artifact::executable::semantic::{PortableConformanceSlotV1, PortableProxyDeliveryV1};
    let reject = |image: &ExecutableImageV1, reason: &str| {
        let bytes = replace_section(&executable.bytes, SectionKind::Executable, image.encode().unwrap());
        let error = load_package_telosc_from_bytes(&bytes, &universe, std::slice::from_ref(&library.bytes), &limits)
            .err()
            .expect("unverified capability admitted");
        assert!(error.to_string().contains(reason), "{error}");
    };
    let mut wrong_slot = image.clone();
    let packed = wrong_slot
        .semantic_pools
        .iter_mut()
        .flat_map(|pool| &mut pool.call_environments)
        .flat_map(|environment| &mut environment.conformance_slots)
        .find_map(|recipe| match recipe {
            PortableConformanceSlotV1::Packed { invocation } => Some(invocation),
            _ => None,
        })
        .expect("packed receiver slot");
    packed.slot = u16::MAX;
    reject(&wrong_slot, "packed requirement disagrees");
    drop(wrong_slot);

    let mut lost_route = image.clone();
    let proxy = lost_route
        .semantic_pools
        .iter_mut()
        .flat_map(|pool| &mut pool.proxy_creation_specs)
        .find(|spec| matches!(spec.delivery, PortableProxyDeliveryV1::FinalRoute { .. }))
        .expect("checked proxy delivery");
    proxy.delivery = PortableProxyDeliveryV1::Ordinary;
    reject(&lost_route, "proxy final route disagrees");
    drop(lost_route);
    image.compatibility.executable_schema = 51;
    let error = image
        .validate_structure(&caps)
        .expect_err("a packed recipe cannot be advertised to a schema 51 reader");
    assert!(error.to_string().contains("packed conformance slots"), "{error}");
    std::fs::write(root.join("consumer.telosc"), executable.bytes).unwrap();
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let child = successful_child(&path, root, "guest-errors");
    assert!(String::from_utf8(child.stdout).unwrap().contains("END_GUEST_ERRORS"));
    assert!(
        child.stderr.is_empty(),
        "handled errors reached host stderr: {}",
        String::from_utf8_lossy(&child.stderr)
    );
}

fn parse_copy(scratch: &Path) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/parse");
    let target = scratch.join("parse");
    copy_source(&source.join("src"), &target.join("src"));
    std::fs::copy(source.join("Archon.toml"), target.join("Archon.toml")).unwrap();
    target
}

#[test]
fn parse_full_package_executes_after_source_removal() {
    let scratch = tempfile::tempdir().unwrap();
    let universe = universe_path(scratch.path());
    let package = parse_copy(scratch.path());
    let analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(package.clone())).expect("source-backed Parse analysis");
    let expected = analyzed_output(&analyzed);
    successful_child(&universe, scratch.path(), "parse-build");
    std::fs::remove_dir_all(package.join("src")).unwrap();
    assert_eq!(std::fs::read(package.join("src/main.telos")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    successful_child(&universe, scratch.path(), "parse-source-unavailable");
    let output = successful_child(&universe, scratch.path(), "parse-run");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let actual = stdout
        .split_once("BEGIN_PARSE_ARTIFACT\n")
        .unwrap()
        .1
        .split_once("END_PARSE_ARTIFACT\n")
        .unwrap()
        .0;
    assert_eq!(actual.as_bytes(), expected);
}

#[test]
fn measure_runtime_package_artifacts_execute_after_dependency_source_removal() {
    use telos_compiler_artifact::executable::constant::ConstantRecipeV1;

    fn detached_method_references(bytes: &[u8], limits: &ValidationLimits) -> Vec<telos_type_meta::identity::StableCallableRef> {
        let view = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
        let mut budget = AllocationBudget::new(128 * 1024 * 1024);
        let executable = ExecutableImageV1::decode(
            view.require_section(SectionKind::Executable).expect("package executable section"),
            limits,
            &ExecutableImageLimitsV1::default(),
            &mut budget,
        )
        .expect("decode package executable image");
        executable
            .constants
            .iter()
            .filter_map(|constant| match constant {
                ConstantRecipeV1::DetachedMethodRef { callable } => Some(callable.clone()),
                _ => None,
            })
            .collect()
    }

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("create scratch directory");
    let universe_path = universe_path(scratch.path());
    let universe = load_universe_telosc(&universe_path, &limits).expect("load full Universe artifact");
    let measure_source = measure_source_project(scratch.path());
    let runtime_source = measure_runtime_project(scratch.path(), "measure_runtime", "measure_tests");
    let runtime_b_source = measure_runtime_project(scratch.path(), "measure_runtime_b", "measure_tests_b");

    let measure = build_full_package_telosc(&measure_source, &universe, &[], &limits).expect("build measure package artifact");
    let measure_references = detached_method_references(&measure.bytes, &limits);
    std::fs::write(scratch.path().join("measure.telosc"), &measure.bytes).expect("save measure artifact for fresh child");
    std::fs::remove_dir_all(measure_source.join("src")).expect("remove measure dependency source");

    let dependencies = [measure.bytes.clone()];

    let runtime = build_full_package_telosc(&runtime_source, &universe, &dependencies, &limits)
        .expect("capture measure runtime tests against the loaded measure artifact");
    let runtime_references = detached_method_references(&runtime.bytes, &limits);
    assert!(
        !runtime_references.is_empty(),
        "first measure test consumer captures a foreign canonical detached method by stable reference (measure references={})",
        measure_references.len()
    );
    std::fs::write(scratch.path().join("measure_runtime.telosc"), runtime.bytes).expect("save measure runtime artifact for fresh child");
    std::fs::remove_dir_all(runtime_source.join("src")).expect("remove measure runtime source");

    let runtime_b = build_full_package_telosc(&runtime_b_source, &universe, &dependencies, &limits)
        .expect("capture second measure runtime consumer against the loaded measure artifact");
    let runtime_b_references = detached_method_references(&runtime_b.bytes, &limits);
    assert!(
        !runtime_b_references.is_empty(),
        "second measure test consumer captures the same foreign canonical detached method by stable reference"
    );
    std::fs::write(scratch.path().join("measure_runtime_b.telosc"), runtime_b.bytes).expect("save second measure runtime artifact for fresh child");
    std::fs::remove_dir_all(runtime_b_source.join("src")).expect("remove second measure runtime source");

    let output = successful_child(&universe_path, scratch.path(), "measure-run");
    let stdout = String::from_utf8(output.stdout).expect("child output is UTF-8");
    assert!(
        stdout.contains("BEGIN_MEASURE_ARTIFACT_A\n") && stdout.contains("BEGIN_MEASURE_ARTIFACT_B\n"),
        "fresh child entered measure artifact execution: {stdout}"
    );
    assert!(
        stdout.contains("END_MEASURE_ARTIFACT_A\n") && stdout.contains("END_MEASURE_ARTIFACT_B\n"),
        "fresh child completed measure artifact execution: {stdout}"
    );
    assert!(
        !stdout.contains("MissingInitializer"),
        "foreign method materialization did not request a missing source initializer: {stdout}"
    );
}

/// Loaded Universe authority exposes an exact open-world conformance dependency
/// without publishing it as a reusable query root.
#[test]
fn loaded_universe_artifact_reconstructs_conformance_dispatch_dependency_without_root() {
    use telos_semantic::canonical_image::canonical_universe_formal_image;
    use telos_semantic::db::{QueryKey, SemanticDb};
    use telos_semantic::identity::WorkspaceId;
    let scratch = tempfile::tempdir().unwrap();
    let universe = universe_path(scratch.path());
    let loaded = load_universe_telosc(&universe, &ValidationLimits::default()).expect("load Universe artifact");
    let image = &loaded.formal_image;
    let source = canonical_universe_formal_image().expect("source Universe authority");
    let impl_ids: Vec<_> = source.snapshot().conformance_witness_plans.iter().map(|(impl_id, _)| impl_id.clone()).collect();
    assert!(!impl_ids.is_empty(), "Universe carries source conformance witnesses");
    let db = SemanticDb::with_canonical_image(WorkspaceId::from_raw(7), std::sync::Arc::clone(image));
    for impl_id in impl_ids {
        let key = QueryKey::ConformanceDispatch(impl_id);
        let fingerprint = image.dependency_fingerprint(&key).expect("loaded conformance dependency fingerprint");
        assert_eq!(
            source.dependency_fingerprint(&key),
            Some(fingerprint),
            "reconstructed dependency must equal source authority"
        );
        assert!(
            !image.query_image().entries().any(|(candidate, _)| candidate == &key),
            "open-world conformance dispatch must not be published as a reusable root"
        );
        assert_eq!(db.dependency_fingerprint(&key), Some(fingerprint));
    }
}

const RECIPE_OUTPUT: &[u8] = b"invalid byte 0x2a\ninvalid byte 0x2a\ninvalid byte 0x2a\ntrue\nE_WIRE\ncheck byte 7\nNone\ninvalid byte 0x2a\nclient\nat 7\nat 7\nat 7\ntrue\ninvalid byte 0x2a\n";

#[test]
fn error_recipes_survive_provider_removal_and_reject_corrupt_evidence() {
    use telos_compiler_artifact::attribute::{
        ATTRIBUTE_SECTION_SCHEMA_V3, AttributeArtifactSectionV1, AttributeSectionLimitsV1, MAX_ERROR_TEMPLATE_SEGMENTS, PortableErrorSegmentV1,
    };
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/modules/error_recipes");
    copy_source(&fixtures, root);
    let consumer = root.join("consumer");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(consumer.clone())).expect("compile recipe fixtures");
    let sink = BufferedOutput::new();
    let output = sink.handle();
    VM::new_with_output(Box::new(sink)).run_compiled(&program).expect("execute recipe fixtures");
    assert_eq!(output.bytes(), RECIPE_OUTPUT);
    let path = universe_path(root);
    let limits = ValidationLimits::default();
    let universe = load_universe_telosc(&path, &limits).unwrap();
    let provider = root.join("provider");
    let library = build_full_package_telosc(&provider, &universe, &[], &limits).expect("build recipe provider");
    let view = TeloscContainerView::parse(&library.bytes, &limits).unwrap();
    let bytes = view.require_section(SectionKind::Attributes).unwrap();
    let section = AttributeArtifactSectionV1::decode(bytes, &limits, &AttributeSectionLimitsV1::default()).unwrap();
    assert_eq!(section.schema_version(), ATTRIBUTE_SECTION_SCHEMA_V3);
    assert_eq!(section.error_recipes.len(), 4);
    let wire = section.error_recipes.iter().position(|r| r.owner.path[0].as_ref() == "WireError").unwrap();
    let reject = |damaged: AttributeArtifactSectionV1, reason: &str| {
        let damaged = replace_section(&library.bytes, SectionKind::Attributes, damaged.encode().unwrap());
        let error = load_package_telosc_from_bytes(&damaged, &universe, &[], &limits)
            .err()
            .expect("corrupted recipe admitted");
        assert!(error.to_string().contains(reason), "{error}");
    };
    let mut broken = section.clone();
    let PortableErrorSegmentV1::Field { component, .. } = &mut broken.error_recipes[wire].sites[0].message[1] else {
        panic!("missing checked component")
    };
    *component = u32::MAX;
    reject(broken, "recipe component");
    let mut broken = section.clone();
    broken.error_recipes[wire].sites[1].variant = section.error_recipes[wire].sites[0].variant.clone();
    reject(broken, "recipe case");
    let mut broken = section.clone();
    broken.error_recipes[wire].error = section.error_recipes[wire].display.clone();
    reject(broken, "recipe witness");
    let mut broken = section.clone();
    broken.error_recipes[wire].sites[0].message = vec![PortableErrorSegmentV1::Literal { text: "x".into() }; MAX_ERROR_TEMPLATE_SEGMENTS + 1];
    reject(broken, "segment limit");
    std::fs::write(root.join("provider.telosc"), &library.bytes).unwrap();
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let executable =
        build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&library.bytes), &limits).expect("compile consumer without provider source");
    std::fs::write(root.join("consumer.telosc"), executable.bytes).unwrap();
    std::fs::remove_dir_all(consumer.join("src")).unwrap();
    let child = successful_child(&path, root, "error-recipes");
    assert!(String::from_utf8(child.stdout).unwrap().contains("END_RECIPES"));
    assert!(child.stderr.is_empty(), "{:?}", child.stderr);
}
