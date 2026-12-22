use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

/// Reflection tests require a real project: inline compilation does not resolve
/// the Universe's non-prelude imports.
fn compile_project(src: &str) -> Result<(tempfile::TempDir, CompiledProgram), String> {
    let scratch = tempfile::tempdir().map_err(|error| error.to_string())?;
    let root = scratch.path();
    std::fs::write(root.join("Archon.toml"), "[package]\nname = \"reflection_probe\"\nnamespace = \"reflection_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"reflection_probe\"\nentry = \"reflection_probe.main\"\n").map_err(|error| error.to_string())?;
    let source_root = root.join("src");
    std::fs::create_dir_all(&source_root).map_err(|error| error.to_string())?;
    std::fs::write(source_root.join(".telos"), "expose .main\n").map_err(|error| error.to_string())?;
    std::fs::write(
        source_root.join("main.telos"),
        format!("from universe.selector import Selector\nfrom universe.reflect.routes import MethodDescriptor\n{src}"),
    )
    .map_err(|error| error.to_string())?;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).map_err(|error| error.to_string())?;
    Ok((scratch, program))
}

fn eval_source(src: &str, var_name: &str) -> Result<(Value, VM), String> {
    let (_scratch, program) = compile_project(src)?;
    let mut vm = crate::vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).map_err(|error| error.to_string())?;
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let symbol = vm.interner.intern(var_name);
    let val = vm.heap.module(module).get(symbol).ok_or_else(|| format!("variable `{var_name}` not found"))?;
    Ok((val, vm))
}

fn assert_variant_name(vm: &VM, value: Value, name: &str) {
    let variant = vm.runtime_variant_of(value).expect("reflection kind is a data variant");
    let descriptor = vm.adt_registry.variant_descriptor(variant).expect("registered variant");
    assert_eq!(descriptor.semantic_id.selector.name(), Some(name));
}

#[test]
fn bound_family_runtime_type_retains_nominal_protocol_argument_for_reflection() {
    let (result, _) = eval_source(
        r#"
from universe.reflect.type_descriptor import TypeDescriptor
from universe.callable.family import Family

let printFamily: Family<_> = &print
let descriptor = TypeDescriptor(of: printFamily)
let protocol = descriptor.arguments[0]
let res = protocol == protocol
"#,
        "res",
    )
    .expect("bound Family reflection retains its nominal Family<P> argument");
    assert_eq!(result, Value::bool(true));
}

#[test]
fn exact_variant_descriptor_is_distinct_from_its_sum() {
    let (result, _) = eval_source(
        r#"
from universe.reflect.type_descriptor import TypeDescriptor
from universe.reflect.structural import StructuralObservation

data Offering {
  Physical(_ value: Int)
  Digital
}
let root = TypeDescriptor.reflect<Offering>()
let exact = TypeDescriptor(of: Offering::Physical(7))
let different = exact != root
let is_variant = match exact {
  TypeDescriptor::Variant(_, _) => true
  _ => false
}
let exact_is_variant = match exact {
  TypeDescriptor::Variant(sum, _) => sum == root
  _ => false
}
let root_is_sum = match root.structural(viewedFrom: __module__) {
  StructuralObservation::Sum(_, _) => true
  _ => false
}
let exact_is_product = match exact.structural(viewedFrom: __module__) {
  StructuralObservation::Product(_, _) => true
  _ => false
}
let mut res = 0
if different { res = res + 1 }
if exact_is_variant { res = res + 2 }
if root_is_sum { res = res + 4 }
if exact_is_product { res = res + 8 }
if is_variant { res = res + 16 }
"#,
        "res",
    )
    .expect("exact-case reflection succeeds");
    assert_eq!(result, Value::int(31), "descriptor distinction, variant sum, root sum, product, variant");
}

#[test]
fn static_value_type_arguments_reflect_as_distinct_singletons() {
    let (result, _) = eval_source(
        r#"
from universe.reflect.type_descriptor import TypeDescriptor

const data Currency { USD EUR }
const data FiscalAmount<C: Currency>(_ minor: Int)
const data Jurisdiction { Domestic Export }
const data FiscalPolicy<J: Jurisdiction>()
const data PermissionKind { ApprovePurchase IssueRefund }
const data Permission<P: PermissionKind>()

let usd = TypeDescriptor.reflect<FiscalAmount<Currency::USD>>()
let eur = TypeDescriptor.reflect<FiscalAmount<Currency::EUR>>()
let observed = TypeDescriptor(of: FiscalAmount<Currency::USD>(1200))
let singleton = match usd {
  TypeDescriptor::Applied(_, args) => match args[0] {
    TypeDescriptor::Singleton(value) => value == Currency::USD
    _ => false
  }
  _ => false
}
let policy_distinct = TypeDescriptor.reflect<FiscalPolicy<Jurisdiction::Domestic>>() != TypeDescriptor.reflect<FiscalPolicy<Jurisdiction::Export>>()
let permission_distinct = TypeDescriptor.reflect<Permission<PermissionKind::ApprovePurchase>>() != TypeDescriptor.reflect<Permission<PermissionKind::IssueRefund>>()
let res = usd != eur and usd == observed and singleton and policy_distinct and permission_distinct
"#,
        "res",
    )
    .expect("static-value reflection succeeds");
    assert_eq!(result, Value::bool(true));
}

#[test]
fn native_method_reflection_reports_native_metadata() {
    let (result, vm) = eval_source(
        r#"
        let m = 42.methodFor(Selector.parse("bitCount").unwrap).unwrap
        let res = m.kind
        "#,
        "res",
    )
    .expect("eval succeeds");

    assert_variant_name(&vm, result, "Native");
}

#[test]
fn source_method_reflection_reports_source_metadata() {
    let (result, vm) = eval_source(
        r#"
        class Greeter {
            sayHello() -> String = "hello"
        }
        let g = Greeter()
        let m = g.methodFor(Selector.parse("sayHello()").unwrap).unwrap
        let res = m.kind
        "#,
        "res",
    )
    .expect("eval succeeds");

    assert_variant_name(&vm, result, "Source");
}

#[test]
fn foreign_declaration_fails_at_explicit_binding_boundary() {
    let mut vm = VM::new();
    let main = vm.create_module("main", "<foreign test>");
    let error = vm
        .interpret_source(main, "class ForeignBox { foreign external() -> Int }\n")
        .expect_err("foreign declaration must not silently become a missing body");

    assert!(error.to_string().contains("foreign.binding_unimplemented"), "unexpected error: {error}");
}

#[test]
fn method_for_returns_only_unique_observational_descriptors() {
    let (result, vm) = eval_source(
        r#"
        base class A {}
        class B is A {}
        class Router {
            one(_ x: Int) -> Int = x
            route(_ x: A) -> Int = 1
            route(_ x: B) -> Int = 2
            collect(*xs: Int) -> Int = 0
        }
        let router = Router()
        let sel = Selector.parse("one(_)").unwrap
        let one = router.methodFor(sel)
        let rest = router.methodFor(Selector.parse("collect(_,_)").unwrap)
        let res = one.isSome and one.unwrap.selector.unwrap == sel and router.methodFor(Selector.parse("route(_)").unwrap).isNone and router.methodFor(Selector.parse("missing()").unwrap).isNone and rest.isSome and rest.unwrap.selector.isNone
        "#,
        "res",
    )
    .expect("methodFor should observe descriptors, not executable methods");
    assert_eq!(result.to_string(&vm), "true");
}

#[test]
fn method_for_does_not_publish_executable_method() {
    let result = compile_project(
        r#"
        class Greeter { greet(_ value: Int) -> Int = value }
        let g = Greeter()
        let descriptor: MethodDescriptor = g.methodFor(Selector.parse("greet(_)").unwrap).unwrap
        descriptor.bind(g)
        "#,
    );
    let error = match result {
        Err(error) => error.to_string(),
        Ok((_scratch, program)) => {
            let mut vm = crate::vm_support::universe_vm();
            vm.trace_format_json = true;
            vm.run_compiled(&program)
                .expect_err("an observational descriptor cannot bind a receiver")
                .to_string()
        }
    };
    let text = error.to_string();
    assert!(text.contains("bind"), "unexpected diagnostic: {text}");
}

#[test]
fn method_table_selects_instantiated_descriptors_and_checks_single_arm() {
    let (result, vm) = eval_source(
        r#"
        from universe.reflect.type_descriptor import TypeDescriptor
        from universe.reflect.dynamic_route import MethodSelectionDescriptor
        from universe.pack import Pack
        class Router {
            echo<T>(_ value: T) -> T = value
            onlyInt(_ value: Int) -> Int = value
            collect(*values: Int) -> Int = 0
        }
        let intType = TypeDescriptor.reflect<Int>()
        let stringType = TypeDescriptor.reflect<String>()
        let ints = Pack(intType)
        let strings = Pack(stringType)
        let table = Router.methods
        let echo = Selector.parse("echo(_)").unwrap
        let fixed: MethodSelectionDescriptor = table.resolve(echo, typeArguments: ints, for: ints).unwrap
        let inferred = table.resolveDynamic(echo, for: ints).unwrap
        let wrong = table.resolve(echo, typeArguments: ints, for: strings)
        let monoWrong = table.resolveDynamic(Selector.parse("onlyInt(_)").unwrap, for: strings)
        let rest = Selector.parse("collect(_,_)").unwrap
        let restHit = table.resolveDynamic(rest, for: Pack(intType, intType))
        let restMiss = table.resolveDynamic(rest, for: Pack(intType, stringType))
        let res = fixed.method.selector.unwrap == echo and fixed.signature.result == intType and fixed.signature.generics.size == 0 and inferred.selection.signature.result == intType and inferred.inferredTypeArguments.size == 1 and wrong.isNone and monoWrong.isNone and restHit.isSome and restHit.unwrap.selection.selector == rest and restHit.unwrap.selection.method.selector.isNone and restMiss.isNone
        "#,
        "res",
    )
    .expect("descriptive resolution must instantiate and admit arguments before selection");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}

#[test]
fn method_table_infers_fixed_label_and_admits_exact_rest_lane() {
    let (result, vm) = eval_source(
        r#"
        from universe.reflect.type_descriptor import TypeDescriptor
        from universe.pack import Pack
        class Router {
            pick<T>(*rest: Any, value: T) -> T = value
            lane(*rest: *(Int, Bool)) -> Int = rest.size
            genericLane<T>(*rest: *(T, Bool), value: T) -> T = value
        }
        let i = TypeDescriptor.reflect<Int>()
        let b = TypeDescriptor.reflect<Bool>()
        let table = Router.methods
        let pick = Selector.parse("pick(_,value)").unwrap
        let lane = Selector.parse("lane(_,_)").unwrap
        let genericLane = Selector.parse("genericLane(_,_,value)").unwrap
        let inferred = table.resolveDynamic(pick, for: Pack(b, i)).unwrap
        let hit = table.resolveDynamic(lane, for: Pack(i, b))
        let miss = table.resolveDynamic(lane, for: Pack(b, b))
        let genericHit = table.resolveDynamic(genericLane, for: Pack(i, b, i)).unwrap
        let genericMiss = table.resolveDynamic(genericLane, for: Pack(b, b, i))
        let res = inferred.selection.signature.result == i and hit.isSome and miss.isNone and genericHit.selection.signature.result == i and genericMiss.isNone
        "#,
        "res",
    )
    .expect("fixed-label inference and whole-lane descriptor admission");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}

#[test]
fn method_table_acquisition_checks_current_behavior_and_exact_scope() {
    let (result, vm) = eval_source(
        r#"
        from universe.message import Message
        from universe.pack import Pack
        from universe.reflect.type_descriptor import TypeDescriptor
        from universe.diagnostic.method_acquisition_error import MethodAcquisitionError
        class Router {
            only(_ value: Int) -> Int = value + 1
            collect(*values: Int) -> Int = 19
        }
        class Other {}
        let router = Router()
        let one = Selector.parse("only(_)").unwrap
        let descriptor: MethodDescriptor = router.methodFor(one).unwrap
        let acquired = Router.acquire(descriptor).unwrap
        let message = Message<Selector, Pack<Int>, Int>(for: one, with: Pack(4)).unwrap
        let rest = Selector.parse("collect(_,_)").unwrap
        let intType = TypeDescriptor.reflect<Int>()
        let restDescriptor = Router.methods.resolveDynamic(rest, for: Pack(intType, intType)).unwrap.selection.method
        let withoutScope = Router.acquire(restDescriptor)
        let withScope = Router.acquire(restDescriptor, for: rest).unwrap
        let restMessage = Message<Selector, Pack<Int, Int>, Int>(for: rest, with: Pack(1, 2)).unwrap
        let res = acquired.invoke(message, on: router) == 5 and Other.acquire(descriptor).unwrapErr == MethodAcquisitionError::Unavailable and withoutScope.unwrapErr == MethodAcquisitionError::ExactSelectorRequired and withScope.invoke(restMessage, on: router) == 19
        "#,
        "res",
    )
    .expect("explicit acquisition must validate behavior and require exact rest scope");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}

#[test]
fn acquired_rest_method_rejects_other_accepted_selector() {
    let error = match eval_source(
        r#"
        from universe.message import Message
        from universe.pack import Pack
        from universe.reflect.type_descriptor import TypeDescriptor
        class Router {
            collect(*values: Int) -> Int = 19
        }
        let router = Router()
        let first = Selector.parse("collect(_)").unwrap
        let other = Selector.parse("collect(_,_)").unwrap
        let intType = TypeDescriptor.reflect<Int>()
        let descriptor = Router.methods.resolveDynamic(first, for: Pack(intType)).unwrap.selection.method
        let acquired = Router.acquire(descriptor, for: first).unwrap
        let message = Message<Selector, Pack<Int, Int>, Int>(for: other, with: Pack(1, 2)).unwrap
        let res = acquired.invoke(message, on: router)
        "#,
        "res",
    ) {
        Ok(_) => panic!("rest capability must not authorize another exact selector"),
        Err(error) => error,
    };
    assert!(error.contains("outside the acquired exact Method scope"), "{error}");
}

#[test]
fn effective_method_table_resolves_inherited_multi_arm_routes() {
    let (result, vm) = eval_source(
        r#"
        from universe.reflect.type_descriptor import TypeDescriptor
        from universe.pack import Pack
        base class A {}
        class B is A {}
        base class Parent {
            route(_ x: A) -> Int = 1
            route(_ x: B) -> Int = 2
        }
        class Child is Parent {}
        let table = Child.effectiveMethods
        let selector = Selector.parse("route(_)").unwrap
        let selection = table.resolveDynamic(selector, for: Pack(TypeDescriptor.reflect<B>())).unwrap.selection
        let acquired = Child.acquire(selection.method).unwrap
        let res = selection.selector == selector and table.lookup(selector).size == 2 and selection.signature.result == TypeDescriptor.reflect<Int>() and acquired.descriptor == selection.method
        "#,
        "res",
    )
    .expect("effective observation must preserve inherited arm identity and least-arm selection");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}

pub(super) const DECLARED_REST_REFLECTION_SOURCE: &str = r#"
from universe.reflect.type_descriptor import TypeDescriptor, ParameterDescriptor
protocol Complete {
    collect(***items: Int) -> Int
    ...
}
protocol Split {
    collect(*items: Int, **options: Int) -> Int
    ...
}
protocol Finite {
    finite(***items: ***Pack<Int, String>) -> Int
}
base class Input {}
class Narrow is Input {}
class Router {
    pick(_ value: Input, *items: Int) -> Int { 1 }
    pick(_ value: Narrow, *items: Int) -> Int { 2 }
}
let complete = TypeDescriptor.reflect<Complete>()
let split = TypeDescriptor.reflect<Split>()
let finite = TypeDescriptor.reflect<Finite>().surface(viewedFrom: __module__)
let reflected = TypeDescriptor.reflect<Router>().surface(viewedFrom: __module__)
let exact = Selector.parse("pick(_,_,_)").unwrap
let resolved = reflected.resolve(exact).unwrap.entry
let wrong = finite.resolve(Selector.parse("finite(_)").unwrap)
let right = finite.resolve(Selector.parse("finite(_,_)").unwrap).unwrap.entry
let finiteParams = right.routes[0].signature.parameters
let correctFirst = match finiteParams[0] {
    ParameterDescriptor::Positional(t) => t == TypeDescriptor.reflect<Int>()
    _ => false
}
let correctSecond = match finiteParams[1] {
    ParameterDescriptor::Positional(t) => t == TypeDescriptor.reflect<String>()
    _ => false
}
let res = complete.isSubtype(of: split, viewedFrom: __module__) and split.isSubtype(of: complete, viewedFrom: __module__) and resolved.routes.size == 2 and resolved.routes[0].signature.parameters.size == 3 and resolved.routes[1].signature.parameters.size == 3 and wrong.isNone and correctFirst and correctSecond
"#;

#[test]
fn declared_rest_surface_reflection_preserves_layout_and_specializes_all_arms() {
    let (result, vm) = eval_source(DECLARED_REST_REFLECTION_SOURCE, "res").expect("declared rest surface reflection");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}
