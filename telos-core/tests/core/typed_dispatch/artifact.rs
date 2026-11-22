//! Source-free package artifact route parity.
//!
//! A typed route compiled into a package artifact must reload, with its
//! source removed, as the same canonical arm table: every certified arm
//! materializes with its certified runtime lowering, every rank stays
//! reachable, and shared fixed slots stay part of runtime admission.

use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};

use crate::modules_package_chain_support::{full_universe, package};

const ROUTE_SOURCE: &str = r#"
base class A {}
base class A1 is A {}
class A2 is A1 {}
base class B {}
class B1 is B {}

class Chain {
  pick(_ value: A2) -> Int = 3
  pick(_ value: A) -> Int = 1
  pick(_ value: A1) -> Int = 2
}

class Shared {
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A1, _ y: B1) -> Int = 2
}

let chain = Chain()
let shared = Shared()
let a = A()
let a1 = A1()
let a2 = A2()
let b = B()
let b1 = B1()
"#;

#[test]
fn source_free_package_routes_keep_every_certified_arm() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("temporary project");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "typedroutes",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", ROUTE_SOURCE)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build typed-route package");
    std::fs::remove_dir_all(project.join("src")).expect("remove package source");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("admit typed-route package without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    loaded
        .install_into(&mut vm)
        .expect("every certified package route arm must install with its certified lowering");
    let module = vm
        .module_registry
        .iter()
        .find(|(id, _)| id.project == telos_modules::ProjectIdentity::Resolved(loaded.project) && id.path.to_string() == "main")
        .map(|(_, record)| record.object)
        .expect("loaded entry module");
    let binding = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap
            .module(module)
            .get(symbol)
            .unwrap_or_else(|| panic!("missing source-free binding {name}"))
    };
    let chain = binding(&mut vm, "chain");
    let shared = binding(&mut vm, "shared");
    let [a, a1, a2, b, b1] = ["a", "a1", "a2", "b", "b1"].map(|name| binding(&mut vm, name));

    // Declaration order differs from canonical order; every rank of the
    // three-arm chain must still select the unique least applicable arm.
    let pick = vm.get_or_intern("pick(_)");
    for (argument, expected) in [(a, 1), (a1, 2), (a2, 3)] {
        assert_eq!(
            vm.send_dynamic(chain, pick, &[argument]).expect("source-free chain route send").as_int(),
            Some(expected),
            "source-free chain arm {expected} must survive artifact reload"
        );
    }

    // Shared fixed slot: both arms remain reachable, and the slot every arm
    // shares still gates admission after reload.
    let route = vm.get_or_intern("route(_,_)");
    for (y, expected) in [(b, 1), (b1, 2)] {
        assert_eq!(
            vm.send_dynamic(shared, route, &[a1, y]).expect("source-free shared-slot route send").as_int(),
            Some(expected),
            "source-free shared-slot arm {expected} must survive artifact reload"
        );
    }
    let error = vm
        .send_dynamic(shared, route, &[a, b])
        .expect_err("shared fixed slot mismatch must reject after artifact reload");
    let class = super::runtime::raised_class(&error, &vm).expect("source-free route mismatch must raise a guest error");
    assert_eq!(
        vm.heap.class(class).name,
        "TypeError",
        "a shared fixed route slot remains part of the reloaded entry contract"
    );
}
