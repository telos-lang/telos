//! Compiler lowering conformance for associated ADT expressions (Part 4).

use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_common::selector::SelectorKind;
use telos_core::bytecode::Bytecode;
use telos_core::compiler::lib::CompilerError;
use telos_core::error::PhError;
use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn compile_inline(source: &str) -> Result<(VM, CompiledProgram, telos_core::heap::ObjRef), PhError> {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).map_err(PhError::from)?;
    let mut vm = VM::new();
    vm.materialize_program(&program)?;
    let closure = vm.compile_program_module_closure(&program.entry, source, &program)?;
    Ok((vm, program, closure))
}

#[test]
fn three_variant_forms_use_distinct_lowering_paths() {
    let source = r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}

let singleton = Weird::Marker
let nullary = Weird::Marker()
let payload = Weird::Marker(1)
"#;
    let (vm, program, closure) = compile_inline(source).expect("source should compile");
    let chunk = &vm.heap.closure(closure).callable.chunk;

    let singleton_loads = chunk.code.iter().filter(|op| matches!(op, Bytecode::LoadVariantSingleton(_))).count();
    let nullary_constructs = chunk.code.iter().filter(|op| matches!(op, Bytecode::ConstructVariant { arity: 0, .. })).count();
    let payload_constructs = chunk.code.iter().filter(|op| matches!(op, Bytecode::ConstructVariant { arity: 1, .. })).count();

    assert_eq!(singleton_loads, 1, "bare singleton must load canonical value");
    assert_eq!(nullary_constructs, 1, "zero-arg constructor must allocate case");
    assert_eq!(payload_constructs, 1, "payload constructor must allocate case");
    assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::MakeFamily { .. })));

    let lowering = &program.modules[&program.entry].lowering;
    let associated_kinds: Vec<_> = lowering.associated.keys().map(|site| site.kind).collect();
    assert_eq!(associated_kinds.len(), 3);
    assert!(associated_kinds.iter().all(|kind| {
        matches!(
            kind,
            telos_core::modules::semantic_lowering::LoweringSiteKind::AssociatedLookup
                | telos_core::modules::semantic_lowering::LoweringSiteKind::AssociatedInvoke
        )
    }));
    assert!(lowering.associated.keys().all(|site| site.range != SourceRange::default()));
}

#[test]
fn family_application_calls_emit_associated_family_bytecodes() {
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
    let (vm, _program, closure) = compile_inline(source).expect("source should compile");
    let chunk = &vm.heap.closure(closure).callable.chunk;

    let static_invocations: Vec<_> = chunk
        .code
        .iter()
        .filter_map(|op| match op {
            Bytecode::InvokeAssociatedFamilyStatic { operation, arity } => Some((*operation, *arity)),
            _ => None,
        })
        .collect();
    assert_eq!(static_invocations.len(), 1);
    let (operation_index, arity) = static_invocations[0];
    assert_eq!(arity, 1);
    let operation = chunk.executable_semantics.family_operation(operation_index);
    assert_eq!(operation.kind, SelectorKind::Method);

    let dynamic_invocations: Vec<_> = chunk
        .code
        .iter()
        .filter_map(|op| match op {
            Bytecode::InvokeAssociatedFamilyPack { candidates } => Some(*candidates),
            _ => None,
        })
        .collect();
    assert_eq!(dynamic_invocations.len(), 1);
    let candidates = chunk.executable_semantics.family_candidate_set(dynamic_invocations[0]);
    assert_eq!(candidates.candidates.len(), 2);
    assert!(candidates.candidates.iter().all(|candidate| candidate.operation.kind == SelectorKind::Method));
    assert!(candidates.candidates[0].operation.slots.is_empty());
    assert_eq!(
        candidates.candidates[1].operation.slots.as_ref(),
        [telos_common::selector::SelectorSlot::Positional]
    );
    assert!(candidates.candidates.iter().all(|candidate| candidate.target.is_some()));
}

#[test]
fn family_application_without_formal_record_errors_before_ordinary_call_lowering() {
    let source = r#"
data Weird {
  Marker
  Marker(_ value: Int)
}

let value = (&Weird::Marker...)(1)
"#;
    let mut program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("program should analyze");
    let entry = program.entry.clone();
    let lowering = Arc::make_mut(&mut program.modules.get_mut(&entry).expect("entry module").lowering);
    assert_eq!(lowering.family_applications.len(), 1);
    assert_eq!(lowering.family_application_sites.len(), 1);
    lowering.family_applications.clear();

    let mut vm = VM::new();
    vm.materialize_program(&program).expect("program should materialize");
    let err = vm
        .compile_program_module_closure(&entry, source, &program)
        .expect_err("missing family application lowering must be a compiler error");
    assert!(matches!(err, PhError::Compile(CompilerError::MissingFamilyApplicationResolution(_))));
}

#[test]
fn missing_associated_lowering_fails_closed_without_guessing_owner_by_name() {
    for (source, expects_lookup) in [("let value = Option<Int>::None\n", true), ("let value = Option<Int>::Some(1)\n", false)] {
        let mut program =
            ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("source should produce canonical associated lowering");
        let entry = program.entry.clone();
        let lowering = Arc::make_mut(&mut program.modules.get_mut(&entry).expect("entry module").lowering);
        assert_eq!(lowering.associated.len(), 1, "fixture must exercise one associated operation");
        lowering.associated.clear();

        let mut vm = VM::new();
        vm.materialize_program(&program).expect("program should materialize");
        let error = vm
            .compile_program_module_closure(&entry, source, &program)
            .expect_err("missing semantic identity must not be reconstructed from source spelling");
        match (expects_lookup, error) {
            (true, PhError::Compile(CompilerError::AssociatedLookupNotLoweredYet(_))) => {}
            (false, PhError::Compile(CompilerError::AssociatedInvokeNotLoweredYet(_))) => {}
            (expected_lookup, other) => panic!("unexpected missing-associated-lowering result ({expected_lookup}): {other:?}"),
        }
    }
}

#[test]
fn bound_callable_reference_uses_family_lowering_and_evaluates_receiver_once() {
    let source = r#"
class Router {
  route(_ value: Int) -> Int { value }
}

let family = &Router().route(_)
let result = family(7)
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("bound callable reference should compile");
    let lowering = &program.modules[&program.entry].lowering;
    assert!(lowering.associated.is_empty(), "bound references must not use associated lowering");
    let reference = lowering.callable_references.values().next().expect("bound callable reference lowering");
    assert!(matches!(
        reference,
        telos_core::modules::semantic_lowering::CallableReferenceLoweringSpec::MakeBoundFamily { .. }
    ));

    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert_eq!(chunk.code.iter().filter(|op| matches!(op, Bytecode::MakeFamily { .. })).count(), 1);
    assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::InvokeResolvedAssociated { .. })));

    vm.run_compiled(&program)
        .expect("bound family should execute through the canonical compiler path");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    let result = vm
        .heap
        .module(module)
        .get(vm.interner.find("result").expect("result symbol"))
        .expect("result binding");
    assert_eq!(result, Value::int(7));
}

#[test]
fn bound_family_lowering_retains_admitted_declarations_and_symbolic_rest() {
    use telos_common::selector::Selector;
    use telos_core::modules::semantic_lowering::CallableReferenceLoweringSpec;
    let source = r#"
class Router {
  route -> Int = 0
  route(*items: Int) -> Int { items.size }
}
let router = Router()
let broad = &router.route...
let exact = &router.route(_, _)
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("source should analyze");
    let lowering = &program.modules[&program.entry].lowering;
    let selector = |text| Selector::try_decode_exact(text).unwrap();
    let broad = lowering
        .callable_references
        .iter()
        .find(|(site, _)| &source[site.range.start..site.range.end] == "&router.route...")
        .unwrap()
        .1;
    let exact = lowering
        .callable_references
        .iter()
        .find(|(site, _)| &source[site.range.start..site.range.end] == "&router.route(_, _)")
        .unwrap()
        .1;
    let CallableReferenceLoweringSpec::MakeBoundFamily { admitted_members, .. } = broad else {
        panic!("broad acquisition must lower to Family");
    };
    assert_eq!(admitted_members.len(), 2);
    let getter = admitted_members.iter().find(|m| m.domain.fixed().kind == SelectorKind::Getter).unwrap();
    assert!(getter.domain.contains(&selector("route")));
    let method = admitted_members.iter().find(|m| m.domain.fixed().kind == SelectorKind::Method).unwrap();
    assert!(method.domain.positional_rest());
    assert!(!method.domain.labeled_rest());
    assert!(method.domain.contains(&selector("route(_,_,_)")));
    assert!(!method.domain.contains(&selector("route(label)")));
    let CallableReferenceLoweringSpec::MakeBoundFamily { admitted_members, .. } = exact else {
        panic!("exact acquisition must lower to Family");
    };
    assert_eq!(admitted_members.len(), 1);
    assert!(!admitted_members[0].domain.positional_rest());
    assert!(admitted_members[0].domain.contains(&selector("route(_,_)")));
    assert!(!admitted_members[0].domain.contains(&selector("route(_)")));
    assert_eq!(admitted_members[0].callable, method.callable);
}

#[test]
fn trait_derived_exact_bound_reference_lowers_to_bound_family_with_trait_evidence() {
    use telos_core::bytecode::Bytecode;
    use telos_core::modules::semantic_lowering::CallableReferenceLoweringSpec;
    use telos_semantic::checker::associated::BehavioralFamilySpec;

    let source = r#"
trait Tagged {
  tag(_ value: Int) -> Int
}
trait Printable {
  print -> String
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag(_ value: Int) -> Int { value + 1 }
}
impl Printable for User {
  print -> String { "user" }
}
let user = User()
let methodRef = &user.tag(_)
let getterRef = &user.print
"#;
    let (vm, program, closure) = compile_inline(source).expect("trait-derived bound references should compile");
    let lowering = &program.modules[&program.entry].lowering;

    for (snippet, expected_selector) in [("&user.tag(_)", "tag(_)"), ("&user.print", "print")] {
        let spec = lowering
            .callable_references
            .iter()
            .find(|(site, _)| &source[site.range.start..site.range.end] == snippet)
            .unwrap_or_else(|| panic!("missing lowering spec for `{snippet}`"))
            .1;
        let CallableReferenceLoweringSpec::MakeBoundFamily {
            spec,
            admitted_members,
            conditional_members,
            trait_invocation,
            pattern_trait_invocations,
            pattern_assumed_invocations,
            pattern_existential_invocations,
            ..
        } = spec
        else {
            panic!("trait-derived reference `{snippet}` must lower to MakeBoundFamily, got {spec:?}");
        };
        let BehavioralFamilySpec::Exact(selector) = spec else {
            panic!("expected Exact family spec for `{snippet}`, got {spec:?}");
        };
        assert_eq!(selector.encode(), expected_selector);
        assert_eq!(admitted_members.len(), 1);
        assert!(conditional_members.is_empty());
        assert!(pattern_trait_invocations.is_empty());
        assert!(pattern_assumed_invocations.is_empty());
        assert!(pattern_existential_invocations.is_empty());
        let invocation = trait_invocation.as_deref().expect("trait-derived Family must retain TraitInvocationSpec");
        assert_eq!(invocation.selection.requirement.selector.encode(), expected_selector);
    }

    let chunk = &vm.heap.closure(closure).callable.chunk;
    let trait_family_ops = chunk.code.iter().filter(|opcode| matches!(opcode, Bytecode::MakeTraitBoundMethod(_))).count();
    assert_eq!(trait_family_ops, 2, "expected ABI-compatible MakeTraitBoundMethod opcodes for both references");
    assert_eq!(chunk.executable_semantics.runtime_trait_invocations.len(), 2);
}
