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

const REST_ROUTE_SOURCE: &str = r#"
base class A {}
base class A1 is A {}
class A2 is A1 {}
class Other {}
base class Parent {
    pick(_ value: A, *items: Int) -> Int { 1 }
    pick(_ value: A1, *items: Int) -> Int { 2 }
}
class Child is Parent {
    pick(_ value: A2, *items: Int) -> Int { 3 }
}
class Layouts {
    labeled(mode value: A, **items: Int) -> Int { 10 }
    labeled(mode value: A1, **items: Int) -> Int { 20 }
    split(_ first: A, *items: Int, mode value: A, **options: Int) -> Int { 30 }
    split(_ first: A, *items: Int, mode value: A1, **options: Int) -> Int { 40 }
    complete(_ value: A, ***items: Int) -> Int { 50 }
    complete(_ value: A1, ***items: Int) -> Int { 60 }
}
protocol Narrow {
    pick(_ value: A1, *items: Int) -> Int
    ...
}
class Probe {
    Self.check(_ value: Any) -> Int {
        if value is Narrow { value.pick(A1(), 7) } else { -1 }
    }
}
let parent = Parent()
let child = Child()
let layouts = Layouts()
let a = A()
let a1 = A1()
let a2 = A2()
let other = Other()
let structural = Probe.check(child)
"#;

#[test]
fn source_free_typed_rest_routes_preserve_inherited_arms_and_layouts() {
    use telos_core::value::Value;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("temporary project");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "typedrestroutes",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", REST_ROUTE_SOURCE)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build typed-rest package");
    crate::modules_package_chain_support::remove_package_source(&project);
    // Keep the fixed selector, arity and rest-marker spelling intact while
    // changing the capture coordinate of one certified split arm. A wire-
    // valid declaration shape is not sufficient executable route authority.
    let corrupted = crate::modules_package_chain_support::with_edited_executable(&artifact.bytes, &limits, |image| {
        use telos_compiler_artifact::executable::constant::{ConstantRecipeV1, RestModeV1};
        let recipe = image
            .constants
            .iter_mut()
            .find_map(|constant| match constant {
                ConstantRecipeV1::Method { recipe } if recipe.signature.selector == "split(_,*,mode,**)" => Some(recipe),
                _ => None,
            })
            .expect("certified split method recipe");
        let rest = recipe.signature.rest.as_mut().expect("split layout");
        let RestModeV1::Split { positional_param_index, .. } = &mut rest.mode else {
            panic!("split capture mode")
        };
        assert_eq!(*positional_param_index, 1);
        *positional_param_index = 0;
    });
    let rejection = load_package_telosc_from_bytes(&corrupted, &universe, &[], &limits)
        .err()
        .expect("hostile capture coordinates must be rejected before installation");
    assert!(format!("{rejection:?}").contains("typed route arm capture coordinates"), "{rejection:?}");
    let corrupted_alias = crate::modules_package_chain_support::with_edited_executable(&artifact.bytes, &limits, |image| {
        use telos_compiler_artifact::executable::constant::{ConstantRecipeV1, InheritedAliasTargetV1, MethodBodyV1};
        let parent_rank = image
            .constants
            .iter_mut()
            .find_map(|constant| match constant {
                ConstantRecipeV1::Method { recipe } if recipe.signature.selector == "pick(_,*)" => match &mut recipe.body {
                    MethodBodyV1::InheritedAlias {
                        target: InheritedAliasTargetV1::RouteArm { parent_rank },
                    } => Some(parent_rank),
                    _ => None,
                },
                _ => None,
            })
            .expect("certified inherited rest alias");
        assert!(*parent_rank < 2);
        *parent_rank = 1 - *parent_rank;
    });
    let rejection = load_package_telosc_from_bytes(&corrupted_alias, &universe, &[], &limits)
        .err()
        .expect("wrong but existing parent rank must be rejected");
    assert!(format!("{rejection:?}").contains("certified parent rank"), "{rejection:?}");

    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("admit typed-rest package without source");
    let mut vm = universe.new_vm().expect("fresh VM");
    loaded.install_into(&mut vm).expect("install typed-rest routes and aliases");
    let module = vm
        .module_registry
        .iter()
        .find(|(id, _)| id.project == telos_modules::ProjectIdentity::Resolved(loaded.project) && id.path.to_string() == "main")
        .map(|(_, record)| record.object)
        .expect("entry module");
    let binding = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing binding {name}"))
    };
    let [parent, child, layouts, a, a1, a2, other] = ["parent", "child", "layouts", "a", "a1", "a2", "other"].map(|name| binding(&mut vm, name));
    assert_eq!(binding(&mut vm, "structural").as_int(), Some(2));
    let integer = Value::int(7);
    for (receiver, value, expected) in [(parent, a, 1), (parent, a2, 2), (child, a, 1), (child, a1, 2), (child, a2, 3)] {
        for (selector, args) in [("pick(_)", vec![value]), ("pick(_,_,_)", vec![value, integer, integer])] {
            let selector = vm.get_or_intern(selector);
            assert_eq!(vm.send_dynamic(receiver, selector, &args).unwrap().as_int(), Some(expected));
        }
    }
    for (selector, args, expected) in [
        ("labeled(mode)", vec![a], 10),
        ("labeled(mode,extra)", vec![a1, integer], 20),
        ("split(_,mode)", vec![a, a], 30),
        ("split(_,_,_,mode,extra)", vec![a, integer, integer, a1, integer], 40),
        ("complete(_)", vec![a], 50),
        ("complete(_,_,extra)", vec![a1, integer, integer], 60),
    ] {
        let selector = vm.get_or_intern(selector);
        assert_eq!(vm.send_dynamic(layouts, selector, &args).unwrap().as_int(), Some(expected));
    }
    let selector = vm.get_or_intern("split(_,_,mode)");
    let error = vm
        .send_dynamic(layouts, selector, &[a, integer, other])
        .expect_err("fixed label must reject after source-free loading");
    let class = super::runtime::raised_class(&error, &vm).expect("guest route admission error");
    assert_eq!(vm.heap.class(class).name, "TypeError");
}
