//! Integration tests for `any Tr` runtime representation, lowering, execution,
//! upcasts, transparency, GC, and artifact validation (LANG011.C1.P1 Step 6).

use super::vm_support;
use std::path::{Path, PathBuf};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::semantic::{
    PortableConformanceSlotEntryV1, PortableConformanceSlotV1, PortableRuntimeTypeRecipeV1,
    PortableTypeBindingV1, PortableTypeParameterOwnerV1, PortableTypeParameterRefV1,
    PortableTypeRecipeId,
};
use telos_type_meta::identity::{StableCallableOwnerRef, StableImplRef};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;
use telos_core::heap::Object;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::value::Value;
use telos_core::vm::{BufferedOutput, VM};
use telos_type_meta::allocation::AllocationBudget;

fn named(vm: &VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

/// 1. Concrete `T -> any Tr` pack and requirement invocation.
#[test]
fn test_01_concrete_pack_and_requirement_invocation() {
    let source = r#"
trait Greeter { greet -> Int }
class Person { greet -> Int { 42 } }
impl Greeter for Person {}
class Probe {
  Self.run(_ g: any Greeter) -> Int { g.greet }
}
let p = Person()
let g: any Greeter = p
let result = Probe.run(g)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("concrete pack and invoke executes");
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "42");
}

/// 2. Generic `T where T |= Tr -> any Tr` pack and invocation.
#[test]
fn test_02_generic_forwarded_evidence_pack_and_invocation() {
    let source = r#"
trait Greeter { greet -> Int }
class Person { greet -> Int { 99 } }
impl Greeter for Person {}
class Probe {
  Self.boxAndGreet<T>(_ x: T) -> Int where T |= Greeter {
    let g: any Greeter = x
    g.greet
  }
}
let result = Probe.boxAndGreet(Person())
"#;
    let (vm, module) = vm_support::run_inline(source).expect("generic pack and invoke executes");
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "99");
}

/// 3. Derived / conditional conformance pack.
#[test]
fn test_03_derived_conditional_conformance_pack() {
    let source = r#"
trait Printable { print -> String }
class User {}
impl Printable for User { print -> String { "user" } }
class Box<T> {
  _value: T
  init Self(_ v: T) { _value = v }
}
impl<T> Printable for Box<T> where T |= Printable { print -> String { "boxed" } }
let b = Box(User())
let p: any Printable = b
let result = p.print
"#;
    let (vm, module) = vm_support::run_inline(source).expect("derived conformance pack executes");
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "boxed");
}

/// 4. `A | B -> any Tr` union pack with runtime discriminator.
#[test]
fn test_04_union_pack_with_runtime_discriminator() {
    let source = r#"
trait Clean { message -> String }
class Dog {}
class Cat {}
impl Clean for Dog { message -> String { "bark" } }
impl Clean for Cat { message -> String { "meow" } }
class Dispatcher {
  Self.cleanMessage(_ animal: Dog | Cat) -> String {
    let c: any Clean = animal
    c.message
  }
}
let res1 = Dispatcher.cleanMessage(Dog())
let res2 = Dispatcher.cleanMessage(Cat())
"#;
    let (vm, module) = vm_support::run_inline(source).expect("union pack executes");
    assert_eq!(named(&vm, module, "res1").unwrap().to_string(&vm), "bark");
    assert_eq!(named(&vm, module, "res2").unwrap().to_string(&vm), "meow");
}

/// 5 & 6. `any Child -> any Parent` upcast (representation no-op) and inherited requirement invoke.
#[test]
fn test_05_and_06_upcast_and_inherited_requirement_invocation() {
    let source = r#"
trait Parent { ping -> Int }
trait Child |= Parent { pong -> Int }
class Impl {
  ping -> Int { 10 }
  pong -> Int { 20 }
}
impl Child for Impl {}
class Upcaster {
  Self.up(_ c: any Child) -> any Parent { c }
}
let c: any Child = Impl()
let resPong = c.pong
let resPingDirect = c.ping
let p: any Parent = Upcaster.up(c)
let resPingUpcast = p.ping
"#;
    let (vm, module) = vm_support::run_inline(source).expect("upcast and inherited requirement execute");
    assert_eq!(named(&vm, module, "resPong").unwrap().to_string(&vm), "20");
    assert_eq!(named(&vm, module, "resPingDirect").unwrap().to_string(&vm), "10");
    assert_eq!(named(&vm, module, "resPingUpcast").unwrap().to_string(&vm), "10");
}

/// 7. Exact generic supertrait application.
#[test]
fn test_07_exact_generic_supertrait_application() {
    let source = r#"
trait Parent<T: Type> { echo(_ value: T) -> T }
trait Child<T: Type> |= Parent<T> {}
class Carrier {}
impl Child<Int> for Carrier { echo(_ value: Int) -> Int { value + 1 } }
let c: any Child<Int> = Carrier()
let result = c.echo(41)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("generic supertrait application executes");
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "42");
}

/// 8. Ordinary `.class` through existential equals underlying class.
#[test]
fn test_08_class_through_existential_equals_underlying_class() {
    let source = r#"
trait Greeter { greet -> Int }
class Person { greet -> Int { 42 } }
impl Greeter for Person {}
let p = Person()
let g: any Greeter = p
let isSameClass = (p.class === g.class)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("class through existential executes");
    assert_eq!(named(&vm, module, "isSameClass").unwrap(), Value::bool(true));
}

/// 9 & 10. `===` ignores carrier allocation & two independently packed views preserve sameness.
#[test]
fn test_09_and_10_sameness_ignores_carrier_allocation() {
    let source = r#"
trait Greeter { greet -> Int }
class Person { greet -> Int { 42 } }
impl Greeter for Person {}
let p = Person()
let g1: any Greeter = p
let g2: any Greeter = p
let eqUnderlying = (g1 === p)
let eqCarriers = (g1 === g2)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("sameness comparisons execute");
    assert_eq!(named(&vm, module, "eqUnderlying").unwrap(), Value::bool(true));
    assert_eq!(named(&vm, module, "eqCarriers").unwrap(), Value::bool(true));
}

/// 11. Ordinary universal/inherent send through existential delegates to underlying value.
#[test]
fn test_11_ordinary_send_through_existential_delegates_to_underlying_value() {
    let source = r#"
trait Greeter { greet -> Int }
class Person {
  greet -> Int { 42 }
  customMethod -> Int { 100 }
}
impl Greeter for Person {}
let p = Person()
let g: any Greeter = p
let result = g.customMethod
"#;
    let (vm, module) = vm_support::run_inline(source).expect("inherent method send executes");
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "100");
}

/// 12. Carrier survives GC (traces underlying value).
#[test]
fn test_12_carrier_survives_gc_and_traces_underlying_value() {
    let mut vm = VM::new();
    vm.force_gc();
    let before = vm.heap.live_count();

    // Allocate target instance
    let class = vm.universe.classes.object_class;
    let target = vm.heap.alloc(Object::Instance(telos_core::heap::InstanceObject {
        class,
        slots: Box::new([]),
    }));
    assert_eq!(vm.heap.live_count(), before + 1);

    // Allocate existential carrier wrapping target
    let carrier_obj = vm.heap.alloc(Object::Existential(Box::new(
        telos_core::heap::ExistentialCarrierObject {
            underlying: Value::obj(target),
            evidence: telos_core::typing::conformance_environment::RuntimeExistentialEvidenceId::EMPTY,
        },
    )));
    assert_eq!(vm.heap.live_count(), before + 2);
    let existential_val = Value::existential(carrier_obj);

    // Push carrier onto vm stack to root it
    vm.push_root_for_test(existential_val);

    // Force GC: both carrier and target must survive
    vm.force_gc();
    assert!(vm.heap.try_get(carrier_obj).is_some(), "carrier must survive GC while rooted on stack");
    assert!(vm.heap.try_get(target).is_some(), "underlying target must survive GC via carrier trace");
    assert_eq!(vm.heap.live_count(), before + 2);

    // Pop carrier from vm stack
    let popped = vm.pop_root_for_test();
    assert_eq!(popped, Some(existential_val));

    // Force GC: both carrier and target must be swept
    vm.force_gc();
    assert!(vm.heap.try_get(carrier_obj).is_none(), "unrooted carrier must be swept");
    assert!(vm.heap.try_get(target).is_none(), "unrooted target must be swept");
    assert_eq!(vm.heap.live_count(), before, "heap live count must return to baseline");
}

/// 13. Witness / default method needing nested conformance env.
#[test]
fn test_13_default_method_calling_requirement_through_existential() {
    let source = r#"
trait Tagged {
  tag -> String
  display -> String { self.tag }
}
class Item {
  tag -> String { "item-1" }
}
impl Tagged for Item {}
let it: any Tagged = Item()
let result = it.display
"#;
    let (vm, module) = vm_support::run_inline(source).expect("default method on existential executes");
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "item-1");
}

fn create_temp_package(root: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let pkg = root.join(name);
    let src = pkg.join("src");
    std::fs::create_dir_all(&src).expect("create source dir");
    let manifest = format!(
        "[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n"
    );
    std::fs::write(pkg.join("Archon.toml"), manifest).expect("write manifest");
    for (rel, content) in files {
        std::fs::write(src.join(rel), content).expect("write file");
    }
    pkg
}

fn with_edited_executable(bytes: &[u8], limits: &ValidationLimits, edit: impl FnOnce(&mut ExecutableImageV1)) -> Vec<u8> {
    let view = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let mut image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).expect("package executable section"),
        limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode package executable image");
    edit(&mut image);
    let payload = image.encode_unchecked().expect("re-encode package executable image");
    let mut header = view.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        let section = if entry.kind == SectionKind::Executable {
            payload.clone()
        } else {
            view.require_section(entry.kind).expect("package section").to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    builder.build().expect("rebuild package artifact")
}

/// 14. Source-built vs artifact-loaded executable behavior (round-trip through portable artifact).
#[test]
fn test_14_source_built_vs_artifact_loaded_round_trip() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());

    let pkg_dir = create_temp_package(
        scratch.path(),
        "existential_pkg",
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Greeter { greet -> String }
class Worker { greet -> String { "hello from existential" } }
impl Greeter for Worker {}
let w: any Greeter = Worker()
System.print(w.greet)
"#,
            ),
        ],
    );

    // Build package artifact
    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build package artifact")
        .bytes;

    // Decode executable section from container
    let container = TeloscContainerView::parse(&built, &limits).expect("parse package artifact container");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let decoded_image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("package executable section"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode package executable image");

    // Verify semantic pools contain existential packs and invocations
    let has_existential_pack = decoded_image
        .semantic_pools
        .iter()
        .any(|p| !p.existential_packs.is_empty());
    let has_existential_invoke = decoded_image
        .semantic_pools
        .iter()
        .any(|p| !p.existential_requirement_invocations.is_empty());
    assert!(has_existential_pack, "decoded executable image must contain existential packs");
    assert!(has_existential_invoke, "decoded executable image must contain existential requirement invocations");

    // Remove source and load artifact into VM
    std::fs::remove_dir_all(pkg_dir.join("src")).expect("remove source");
    let loaded = load_package_telosc_from_bytes(&built, &universe, &[], &limits).expect("load package from bytes");
    let mut vm = universe.new_vm().expect("universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("install loaded package into VM");
    assert_eq!(captured.bytes(), b"hello from existential\n");
}

/// 15. Malformed artifact existential executable metadata fails closed.
#[test]
fn test_15_malformed_artifact_existential_metadata_fails_closed() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());

    let pkg_dir = create_temp_package(
        scratch.path(),
        "malformed_pkg",
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Greeter { greet -> String }
class Worker {}
impl Greeter for Worker {
  greet -> String { "hello" }
}
let w: any Greeter = Worker()
System.print(w.greet)
"#,
            ),
        ],
    );

    let built = build_full_package_telosc(&pkg_dir, &universe, &[], &limits)
        .expect("build package artifact")
        .bytes;
    std::fs::remove_dir_all(pkg_dir.join("src")).expect("remove source");

    // 15a: Unadmitted conformance owner in existential pack fails validation closed
    let mut modified_count = 0;
    let corrupted_owner = with_edited_executable(&built, &limits, |image| {
        let dummy_module = image.modules[0].identity.clone();
        for pool in &mut image.semantic_pools {
            for pack in &mut pool.existential_packs {
                for alt in &mut pack.alternatives {
                    for view in &mut alt.evidence.views {
                        for slot in &mut view.slots {
                            if let PortableConformanceSlotV1::Selection { callable, .. } = &mut slot.recipe {
                                callable.owner = StableCallableOwnerRef::Conformance(StableImplRef {
                                    module: dummy_module.clone(),
                                    local_id: 9999,
                                });
                                modified_count += 1;
                            }
                        }
                    }
                }
            }
        }
    });
    assert!(modified_count > 0, "at least one conformance witness slot must have been modified");
    let err = match load_package_telosc_from_bytes(&corrupted_owner, &universe, &[], &limits) {
        Ok(_) => panic!("unadmitted conformance owner must fail validation"),
        Err(err) => err,
    };
    assert!(
        err.to_string().contains("is not a conformance of the admitted world"),
        "expected unadmitted conformance error, got: {err}"
    );

    // 15b: Out-of-bounds type recipe reference in existential pack fails validation closed
    let corrupted_type = with_edited_executable(&built, &limits, |image| {
        let dummy_module = image.modules[0].identity.clone();
        for pool in &mut image.semantic_pools {
            for pack in &mut pool.existential_packs {
                for alt in &mut pack.alternatives {
                    for view in &mut alt.evidence.views {
                        for slot in &mut view.slots {
                            if let PortableConformanceSlotV1::Selection { callable, selector, .. } = &slot.recipe {
                                let impl_owner = StableImplRef {
                                    module: dummy_module.clone(),
                                    local_id: 0,
                                };
                                slot.recipe = PortableConformanceSlotV1::Selection {
                                    callable: callable.clone(),
                                    selector: selector.clone(),
                                    nested: vec![PortableConformanceSlotEntryV1 {
                                        slot: 0,
                                        recipe: PortableConformanceSlotV1::DerivedConditional {
                                            callable: callable.clone(),
                                            selector: selector.clone(),
                                            bindings: vec![PortableTypeBindingV1 {
                                                parameter: PortableTypeParameterRefV1 {
                                                    owner: PortableTypeParameterOwnerV1::Implementation {
                                                        owner: impl_owner,
                                                    },
                                                    index: 0,
                                                },
                                                recipe: PortableRuntimeTypeRecipeV1::Closed {
                                                    ty: PortableTypeRecipeId(9999),
                                                },
                                            }],
                                            nested: vec![],
                                        },
                                    }],
                                };
                            }
                        }
                    }
                }
            }
        }
    });
    let err = match load_package_telosc_from_bytes(&corrupted_type, &universe, &[], &limits) {
        Ok(_) => panic!("out-of-bounds type recipe reference must fail validation"),
        Err(err) => err,
    };
    assert!(
        err.to_string().contains("out of bounds"),
        "expected out of bounds type reference error, got: {err}"
    );
}
