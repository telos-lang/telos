//! Compiler regression for `!=` when an Eq witness is available.

use telos_common::range::SourceRange;
use telos_core::bytecode::Bytecode;
use telos_core::chunk::Chunk;
use telos_core::heap::{ClassId, ObjRef, lookup_method_in_hierarchy};
use telos_core::method::{MethodKind, SignatureKind, encode_selector};
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::vm::{ClassKey, VM};
use telos_semantic::checker::analysis::CaseTraitOperator;

const SOURCE: &str = r#"
from universe.traits import Eq

data EqualityCase {
  Equal<T: Type>(
    _ left: T,
    _ right: T,
  ) -> EqualityCase
    where T |= Eq
}

class CaseOps {
  equal(_ comparison: EqualityCase) -> Bool {
    match comparison {
      EqualityCase::Equal(left, right) => left == right
    }
  }

  notEqual(_ comparison: EqualityCase) -> Bool {
    match comparison {
      EqualityCase::Equal(left, right) => left != right
    }
  }
}
"#;

fn source_range(source: &str, expression: &str) -> SourceRange {
    let start = source.find(expression).expect("expression occurs in fixture");
    SourceRange::new(start, start + expression.len())
}

fn compiled_method_closure(vm: &VM, class: ClassId, name: &str) -> ObjRef {
    let selector = encode_selector(name, &[None], SignatureKind::Method(1));
    let selector_sym = vm.interner.find(&selector).expect("method selector is interned");
    let method = lookup_method_in_hierarchy(&vm.heap, class, selector_sym).expect("compiled class method exists");
    match vm.heap.method(method).kind {
        MethodKind::Closure(closure) => closure,
        other => panic!("expected bytecode closure for {selector}, got {other:?}"),
    }
}

fn has_ordinary_send(vm: &VM, chunk: &Chunk, selector: &str) -> bool {
    chunk.code.iter().any(|instruction| {
        let selector_index = match instruction {
            Bytecode::Invoke(_, selector) | Bytecode::InvokeSpecialized(_, selector, _) => *selector,
            _ => return false,
        };
        chunk.constants[selector_index as usize]
            .as_symbol()
            .ok()
            .is_some_and(|symbol| vm.resolve_symbol(symbol) == selector)
    })
}

#[test]
fn equal_uses_case_trait_while_not_equal_remains_any_send_with_same_witness() {
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "case_trait_not_equal_probe",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", SOURCE)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("case comparison fixture analyzes and projects");
    let module = program.modules.get(&program.entry).expect("compiled entry module");
    let equal_range = source_range(SOURCE, "left == right");
    let not_equal_range = source_range(SOURCE, "left != right");

    let equal_spec = module
        .lowering
        .case_trait_invocations
        .get(&equal_range)
        .expect("the exact `==` expression has case-trait authority");
    assert_eq!(equal_spec.operator, CaseTraitOperator::Equal);
    assert_eq!(module.lowering.case_trait_invocations.len(), 1);
    assert!(
        !module.lowering.case_trait_invocations.contains_key(&not_equal_range),
        "`!=` must not receive case-trait authority even with the Eq witness in scope"
    );

    let mut vm = VM::new();
    vm.run_compiled(&program).expect("declaration-only fixture runs");
    let module_object = vm.module_registry.get(&program.entry).expect("entry module materialized").object;
    let class_name = vm.interner.find("CaseOps").expect("class name interned");
    let class = *vm
        .classes
        .get(&ClassKey {
            module: module_object,
            name: class_name,
        })
        .expect("CaseOps is installed");

    let equal_closure = compiled_method_closure(&vm, class, "equal");
    let equal_chunk = &vm.heap.closure(equal_closure).callable.chunk;
    assert_eq!(
        equal_chunk
            .code
            .iter()
            .filter(|instruction| matches!(instruction, Bytecode::InvokeCaseTraitRequirement { .. }))
            .count(),
        1,
        "the certified `==` compiles through InvokeCaseTraitRequirement"
    );
    assert_eq!(equal_chunk.case_trait_sites.len(), 1);

    let not_equal_closure = compiled_method_closure(&vm, class, "notEqual");
    let not_equal_chunk = &vm.heap.closure(not_equal_closure).callable.chunk;
    assert!(
        not_equal_chunk
            .code
            .iter()
            .all(|instruction| !matches!(instruction, Bytecode::InvokeCaseTraitRequirement { .. })),
        "`!=` must not compile through a case-trait route"
    );
    assert!(not_equal_chunk.case_trait_sites.is_empty());
    assert!(
        has_ordinary_send(&vm, not_equal_chunk, "!=(_)"),
        "`!=` must remain the ordinary Any.!= selector send despite the Eq witness"
    );
}
