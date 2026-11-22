//! Formal semantic snapshot to backend lowering projection tests (Part 4).

use std::sync::Arc;
use telos_common::selector::{SelectorKind, SelectorSlot};
use telos_core::bytecode::Bytecode;
use telos_core::error::PhError;
use telos_core::heap::{InstanceObject, Object};
use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::modules::semantic_lowering::{
    AssociatedLoweringSpec, CallEnvironmentSite, FamilyApplicationLoweringSpec, LoweringSiteKind, RuntimeTypeFormValueSpec,
};
use telos_core::typing::RuntimeTypeRecipe;
use telos_core::typing::handle::{MetadataPoolId, RuntimeTypeRef};
use telos_core::vm::VM;
use telos_semantic::enum_semantics::VariantShape;

fn compile_inline(source: &str) -> Result<(VM, CompiledProgram, telos_core::heap::ObjRef), PhError> {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).map_err(PhError::from)?;
    let mut vm = VM::new();
    vm.materialize_program(&program)?;
    let closure = vm.compile_program_module_closure(&program.entry, source, &program)?;
    Ok((vm, program, closure))
}

#[test]
fn enum_lowering_projects_shapes_and_payload_slots_from_formal_semantics() {
    let source = r#"
data Weird {
  Marker
  Marker()
  Marker(_ left: Int, _ right: Int)
}

let singleton = Weird::Marker
let nullary = Weird::Marker()
let payload = Weird::Marker(1, 2)
"#;
    let (vm, program, closure) = compile_inline(source).expect("source should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert_eq!(lowering.enums.len(), 1);
    let variants = &lowering.enums[0].variants;
    assert_eq!(variants.len(), 3);
    assert_eq!(variants[0].shape, VariantShape::Singleton);
    assert_eq!(variants[1].shape, VariantShape::Constructor);
    assert_eq!(variants[2].shape, VariantShape::Constructor);
    assert!(variants[0].payload_fields.is_empty());
    assert!(variants[1].payload_fields.is_empty());
    assert_eq!(variants[2].payload_fields.len(), 2);
    assert_eq!(variants[2].payload_fields[0].slot, 0);
    assert_eq!(variants[2].payload_fields[1].slot, 1);
    assert_eq!(variants[2].payload_fields[0].local_name.as_ref(), "left");
    assert_eq!(variants[2].payload_fields[1].local_name.as_ref(), "right");

    let specs: Vec<_> = lowering.associated.values().collect();
    assert_eq!(specs.len(), 3);
    assert!(specs.iter().any(|spec| matches!(spec, AssociatedLoweringSpec::SingletonLoad { .. })));
    assert!(
        specs
            .iter()
            .any(|spec| matches!(spec, AssociatedLoweringSpec::ConstructVariant { arity: 0, .. }))
    );
    assert!(
        specs
            .iter()
            .any(|spec| matches!(spec, AssociatedLoweringSpec::ConstructVariant { arity: 2, .. }))
    );

    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::LoadVariantSingleton(_))));
    assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::ConstructVariant { arity: 0, .. })));
    assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::ConstructVariant { arity: 2, .. })));
}

#[test]
fn class_side_call_uses_ordinary_dispatch_without_associated_lowering() {
    let source = r#"
class Factory {
  Self.make(value: Int) -> Int {
    value
  }
}

let result = Factory.make(value: 1)
"#;
    let (vm, program, closure) = compile_inline(source).expect("source should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert!(lowering.associated.is_empty(), "ordinary class-side calls must not use associated lowering");
    assert!(
        lowering.callable_references.is_empty(),
        "ordinary class-side calls must not use reference lowering"
    );

    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::Invoke(1, _))));
    assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::InvokeResolvedAssociated { .. })));
    assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::MakeFamily { .. })));
}

#[test]
fn applied_type_form_lowers_to_ordinary_class_object_reference() {
    let source = "let values = Set<Int>()";
    let (vm, program, closure) = compile_inline(source).expect("applied class-side construction should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert!(
        lowering
            .type_form_values
            .values()
            .any(|spec| { matches!(spec, RuntimeTypeFormValueSpec::ClassObject { declaration } if declaration.name.as_ref() == "Set") })
    );

    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(matches!(chunk.code.first(), Some(Bytecode::GetLinked(_))));
    assert!(matches!(chunk.code.get(1), Some(Bytecode::InvokeSpecialized(_, _, _))));
}

#[test]
fn concrete_generic_getter_preserves_closed_call_environment() {
    let source = r#"
let value: Option<Int> = Option<Int>::Some(1)
let result = value.isSome
"#;
    let (_vm, program, closure) = compile_inline(source).expect("generic getter should compile");
    let lowering = &program.modules[&program.entry].lowering;
    let recipe = lowering
        .call_environment_recipes
        .values()
        .find(|recipe| recipe.callable.selector.as_ref() == "isSome")
        .expect("Option.isSome must retain its call-entry recipe");
    assert!(
        !recipe.bindings.is_empty() && recipe.bindings.iter().all(|(_, binding)| matches!(binding, RuntimeTypeRecipe::Closed(_))),
        "concrete Option<Int>.isSome must lower Option.T as Closed(Int), got {recipe:?}"
    );

    let runtime_chunk = &_vm.heap.closure(closure).callable.chunk;
    let recipe_index = runtime_chunk
        .code
        .iter()
        .find_map(|op| match op {
            Bytecode::InvokeSpecialized(0, _, recipe) => Some(*recipe),
            _ => None,
        })
        .expect("concrete generic getter must emit InvokeSpecialized");
    let runtime_recipe = runtime_chunk.executable_semantics.call_environment_recipe(recipe_index);
    assert!(
        !runtime_recipe.bindings.is_empty()
            && runtime_recipe
                .bindings
                .iter()
                .all(|(_, binding)| { matches!(binding, RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool, .. }) if *pool != MetadataPoolId(0)) })
    );
    assert!(
        _vm.typing_registry.pool_count() > 1,
        "full Universe VM must keep canonical and user metadata pools distinct"
    );
}

#[test]
fn generic_getter_forwards_owner_parameter_as_template() {
    let source = r#"
class Probe<T> {
  check(_ value: Option<T>) -> Bool { value.isSome }
}
"#;
    let (_vm, program, _closure) = compile_inline(source).expect("generic getter body should compile");
    let recipes: Vec<_> = program.modules[&program.entry]
        .lowering
        .call_environment_recipes
        .values()
        .filter(|recipe| recipe.callable.selector.as_ref() == "isSome")
        .collect();
    assert_eq!(recipes.len(), 1, "generic Probe should have one Option.isSome recipe");
    assert!(
        !recipes[0].bindings.is_empty() && recipes[0].bindings.iter().all(|(_, binding)| matches!(binding, RuntimeTypeRecipe::Template(_))),
        "generic Probe<T>.check must forward Probe.T as a template, got {:?}",
        recipes[0]
    );
}

#[test]
fn interpolated_generic_getters_keep_distinct_recipes_at_the_shared_outer_range() {
    let source = r#"
class Box<T> {
  _value: T

  init Self(_ value: T) { _value = value }
  toString -> String = "box"
}

let integer = Box<Int>(1)
let string = Box<String>("value")
let rendered = "\(integer) \(string)"
"#;
    let (vm, program, closure) = compile_inline(source).expect("interpolation source should compile");
    let recipes: Vec<_> = program.modules[&program.entry]
        .lowering
        .call_environment_recipes
        .iter()
        .filter(|(_, recipe)| recipe.callable.selector.as_ref() == "toString")
        .collect();

    assert_eq!(recipes.len(), 2, "both interpolation holes need a toString recipe");
    let [first, second] = recipes.as_slice() else {
        unreachable!();
    };
    let (first_site, first_recipe) = first;
    let (second_site, second_recipe) = second;
    assert!(matches!(first_site, CallEnvironmentSite::Interpolation(_)));
    assert!(matches!(second_site, CallEnvironmentSite::Interpolation(_)));
    assert_ne!(first_site, second_site, "sibling getters share a range but keep distinct syntax sites");
    assert_ne!(first_recipe.bindings.as_ref(), second_recipe.bindings.as_ref());
    assert!(first_recipe.bindings.iter().all(|(_, binding)| matches!(binding, RuntimeTypeRecipe::Closed(_))));
    assert!(
        second_recipe
            .bindings
            .iter()
            .all(|(_, binding)| matches!(binding, RuntimeTypeRecipe::Closed(_)))
    );

    let chunk = &vm.heap.closure(closure).callable.chunk;
    let emitted_recipes: Vec<_> = chunk
        .code
        .iter()
        .filter_map(|op| match op {
            Bytecode::InvokeSpecialized(0, _, recipe) => Some(chunk.executable_semantics.call_environment_recipe(*recipe)),
            _ => None,
        })
        .filter(|recipe| recipe.callable.selector.as_ref() == "toString")
        .collect();
    assert_eq!(emitted_recipes.len(), 2, "each interpolation getter must use its own emitted recipe");
    assert_ne!(emitted_recipes[0].bindings.as_ref(), emitted_recipes[1].bindings.as_ref());
}

#[test]
fn family_application_lowering_projects_static_and_dynamic_records() {
    let source = r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}

let make = &Weird::Marker...;
let static_value = make(1)
let args = [1];
let dynamic_value = make(*args)
"#;
    let (_vm, program, _closure) = compile_inline(source).expect("source should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert_eq!(lowering.family_applications.len(), 2);
    assert!(
        lowering
            .family_applications
            .keys()
            .all(|site| { site.kind == LoweringSiteKind::FamilyApplication && site.range != telos_common::range::SourceRange::default() })
    );

    let static_spec = lowering
        .family_applications
        .values()
        .find(|spec| matches!(spec, FamilyApplicationLoweringSpec::Static { .. }))
        .expect("static family application lowering");
    let FamilyApplicationLoweringSpec::Static { operation, target, arity, .. } = static_spec else {
        unreachable!();
    };
    assert_eq!(operation.kind, SelectorKind::Method);
    assert_eq!(operation.slots.as_ref(), [SelectorSlot::Positional]);
    assert!(target.is_some());
    assert_eq!(*arity, 1);

    let dynamic_spec = lowering
        .family_applications
        .values()
        .find(|spec| matches!(spec, FamilyApplicationLoweringSpec::DynamicPack { .. }))
        .expect("dynamic family application lowering");
    let FamilyApplicationLoweringSpec::DynamicPack { candidates, .. } = dynamic_spec else {
        unreachable!();
    };
    assert_eq!(candidates.len(), 2);
    assert!(candidates.iter().all(|candidate| candidate.operation.kind == SelectorKind::Method));
    assert!(candidates.iter().all(|candidate| candidate.target.is_some()));
    assert!(candidates[0].operation.slots.is_empty());
    assert_eq!(candidates[1].operation.slots.as_ref(), [SelectorSlot::Positional]);
}

#[test]
fn static_only_projection_type_form_has_no_runtime_value() {
    let source = r#"
trait ProductKind<Rhs> {
  type Output
}
class Box<K, R> where K |= ProductKind<R> {
  run() {
    let _ = (<K as ProductKind<R>>::Output)
  }
}
"#;
    let err = match compile_inline(source) {
        Err(err) => err,
        Ok(_) => panic!("abstract projection in value position must fail compilation"),
    };
    assert!(
        matches!(
            err,
            PhError::Compile(telos_core::compiler::lib::CompilerError::StaticTypeFormHasNoRuntimeValue { .. })
        ),
        "expected StaticTypeFormHasNoRuntimeValue, got {err:?}"
    );
}

#[test]
fn class_side_invocation_on_associated_projection_compiles() {
    let source = r#"
trait ProductKind<Rhs> {
  type Output
}
trait CanonicalKind {
  Self.canonical -> Self
}
class Box<K, R>
  where
    K |= ProductKind<R>,
    <K as ProductKind<R>>::Output |= CanonicalKind
{
  run() {
    let _ = (<K as ProductKind<R>>::Output).canonical
  }
}
"#;
    if let Err(err) = compile_inline(source) {
        panic!("class-side invocation on associated projection must compile: {err:?}");
    }
}

#[test]
fn module_function_lowers_and_compiles_to_detached_method() {
    let source = r#"
fn add(_ a: Int, _ b: Int) -> Int {
  a + b
}

let x = 1
"#;
    let (vm, program, _closure) = compile_inline(source).expect("module function should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert_eq!(lowering.detached_methods.len(), 1);
    let detached_spec = lowering.detached_methods.values().next().unwrap();
    assert!(matches!(
        detached_spec.source,
        telos_core::modules::semantic_lowering::DetachedMethodSource::ModuleFunction { .. }
    ));
    assert!(vm.detached_method(&detached_spec.callable).is_some());
}

#[test]
fn direct_callable_invocation_runs_a_module_function_without_module_redispatch() {
    let source = r#"
fn add(_ a: Int, _ b: Int) -> Int {
  a + b
}

let x = 1
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("module function should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("module initialization should run");
    let lowering = &program.modules[&program.entry].lowering;
    let callable = lowering.detached_methods.values().next().expect("detached module function").callable.clone();
    let value = vm
        .invoke_callable(&callable, None, &[telos_core::value::Value::int(20), telos_core::value::Value::int(22)])
        .expect("direct module-function invocation should run");
    assert_eq!(value, telos_core::value::Value::int(42));
}

#[test]
fn direct_callable_invocation_preserves_guest_failure() {
    let source = r#"
fn fail() -> Unit {
  throw Error("direct entry failure")
}

let x = 1
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("failing module function should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("module initialization should run");
    let lowering = &program.modules[&program.entry].lowering;
    let callable = lowering
        .detached_methods
        .values()
        .find(|spec| spec.callable.selector.encode() == "fail()")
        .expect("failing module function");
    let error = vm
        .invoke_callable(&callable.callable, None, &[])
        .expect_err("direct entry must propagate the guest failure");
    assert!(format!("{error:?}").contains("direct entry failure"));
}

#[test]
fn direct_callable_invocation_requires_a_receiver_for_declaration_methods() {
    let source = r#"
class Counter {
  add(_ amount: Int) -> Int { amount + 1 }
}

let x = 1
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("declaration method should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("module initialization should run");
    let callable = telos_semantic::identity::CallableId::method(
        telos_semantic::identity::DeclarationId::new(program.entry.clone(), "Counter".into()),
        telos_common::selector::Selector::method("add", [telos_common::selector::SelectorSlot::Positional]).expect("selector"),
        telos_semantic::identity::DispatchSide::Instance,
    );
    let error = vm
        .invoke_callable(&callable, None, &[telos_core::value::Value::int(41)])
        .expect_err("declaration methods need a receiver");
    assert!(format!("{error:?}").contains("requires a receiver"));
}

#[test]
fn direct_callable_invocation_runs_a_declaration_method_with_explicit_receiver() {
    let source = r#"
class Counter {
  add(_ amount: Int) -> Int { amount + 1 }
}

let x = 1
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("declaration method should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("module initialization should run");
    let declaration = telos_semantic::identity::DeclarationId::new(program.entry.clone(), "Counter".into());
    let class = vm.resolve_declaration_class(&declaration).expect("Counter runtime class");
    let receiver = telos_core::value::Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(class, vm.heap.class(class).field_count))));
    let callable = telos_semantic::identity::CallableId::method(
        declaration,
        telos_common::selector::Selector::method("add", [telos_common::selector::SelectorSlot::Positional]).expect("selector"),
        telos_semantic::identity::DispatchSide::Instance,
    );
    let value = vm
        .invoke_callable(&callable, Some(receiver), &[telos_core::value::Value::int(41)])
        .expect("direct declaration invocation should run");
    assert_eq!(value, telos_core::value::Value::int(42));
}

#[test]
fn module_function_call_inside_closure_resolves_and_runs() {
    let source = r#"
fn twice(_ a: Int) -> Int {
  a + a
}

class Runner {
  init Self() {}
  run(_ body: () -> Int) -> Int { body() }
}

let result = Runner().run { twice(21) }
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("module fn call from closure should compile");
    let _ = &program;
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure)
        .expect("module fn call from closure must run, not 'undefined variable'");
    let result = vm.get_or_intern("result");
    let module_object = vm.heap.module(module);
    let slot = module_object.slot_of(result).expect("result binding must exist");
    assert_eq!(module_object.globals[slot], telos_core::value::Value::int(42));
}

#[test]
fn module_function_call_in_match_arm_inside_closure_resolves_and_runs() {
    let source = r#"
fn require(_ cond: Bool, _ msg: String) -> Unit {
  if not cond { throw Error(msg) }
}

class Runner {
  init Self() {}
  run(_ body: () -> Unit) -> Unit { body() }
}

let r = Runner().run {
  let v = Option::Some(1)
  match v {
    Option::Some(p) => require(p == 1, "ok")
    Option::None => require(false, "bad")
  }
}
"#;
    let (mut vm, _program, closure) = compile_inline(source).expect("should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("module fn call in match arm in closure must run");
}

#[test]
fn module_function_call_with_unknown_argument_type_is_statically_lowered() {
    let source = r#"
fn isInt(_ v: Dynamic) -> Bool {
  true
}

class Runner {
  init Self() {}
  run(_ body: () -> Bool) -> Bool { body() }
}

let result = Runner().run {
  let mystery = Runner().missing(1)
  isInt(mystery)
}
"#;
    let (_vm, program, _closure) = compile_inline(source).expect("should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert!(
        lowering
            .resolved_invocations
            .keys()
            .any(|site| matches!(site.kind, LoweringSiteKind::ResolvedInvoke)),
        "module fn call with an unknown-typed argument must keep its ResolvedInvoke site"
    );
}

#[test]
fn generic_data_conditional_impl_dispatches_generic_trait_method() {
    let source = r#"
trait Source {
  next() -> Int
}
trait Strategy<T> {
  draw<P>(src: P) -> T where P |= Source
}
class Counter {
  init Self() {}
}
impl Source for Counter {
  next() -> Int { 20 }
}
data Leaf()
impl Strategy<Int> for Leaf {
  draw<P>(src: P) -> Int where P |= Source { src.next() }
}
data Mapped<A, B, S>(inner: S, transform: (A) -> B)
impl<A, B, S> Strategy<B> for Mapped<A, B, S> where S |= Strategy<A> {
  draw<P>(src: P) -> B where P |= Source {
    let value = inner.draw(src: src)
    transform.call(value)
  }
}
let strat = Mapped<Int, Int, Leaf>(inner: Leaf(), transform: |x: Int| { x + 1 })
let result = strat.draw(src: Counter())
"#;
    let (mut vm, _program, closure) = compile_inline(source).expect("should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("conditional generic impl draw must dispatch");
    let result = vm.get_or_intern("result");
    let module_object = vm.heap.module(module);
    let slot = module_object.slot_of(result).expect("result binding must exist");
    assert_eq!(module_object.globals[slot], telos_core::value::Value::int(21));
}

#[test]
fn trait_impl_with_impl_generic_trait_argument_dispatches_on_concrete_receiver() {
    let source = r#"
trait Tr<T> { go() -> T }
data D<A>(x: A)
impl<A> Tr<A> for D<A> { go() -> A { x } }
let result = D<Int>(x: 7).go()
"#;
    let (mut vm, _program, closure) = compile_inline(source).expect("should compile");
    let module = vm.entry_module().expect("entry module materialized");
    vm.run_in_module(module, closure).expect("impl<A> Tr<A> for D<A> must dispatch on D<Int>");
    let result = vm.get_or_intern("result");
    let module_object = vm.heap.module(module);
    let slot = module_object.slot_of(result).expect("result binding must exist");
    assert_eq!(module_object.globals[slot], telos_core::value::Value::int(7));
}
