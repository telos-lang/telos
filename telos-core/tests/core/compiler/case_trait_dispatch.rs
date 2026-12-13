//! Compiler projection checks for exact case-local comparison certificates.

use telos_common::range::SourceRange;
use telos_core::bytecode::Bytecode;
use telos_core::chunk::{CaseProvenanceAnchorKind, Chunk};
use telos_core::heap::{ClassId, ObjRef, lookup_method_in_hierarchy};
use telos_core::method::{MethodKind, SignatureKind, encode_selector};
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::semantic_lowering::CaseTraitOperandProducer;
use telos_core::vm::{ClassKey, VM};
use telos_semantic::checker::analysis::CaseTraitOperator;

const SOURCE: &str = r#"
from universe.traits import Eq

export fn identity<T: Type>(_ value: T) -> T { value }

data EqualityCase {
  Equal<T: Type>(
    _ left: T,
    _ right: T,
  ) -> EqualityCase
    where T |= Eq
}

data InequalityCase {
  NotEqual<T: Type>(
    _ left: T,
    _ right: T,
  ) -> InequalityCase
}

class CaseOps {
  equal(_ comparison: EqualityCase) -> Bool {
    match comparison {
      EqualityCase::Equal(left, right) => left == right
    }
  }

  equalThroughCalls(_ comparison: EqualityCase) -> Bool {
    match comparison {
      EqualityCase::Equal(left, right) => identity(left) == identity(right)
    }
  }

  equalThroughBindings(_ comparison: EqualityCase) -> Bool {
    match comparison {
      EqualityCase::Equal(left, right) => {
        let leftValue = identity(left)
        let rightValue = identity(right)
        if leftValue == rightValue {
          leftValue == leftValue
        } else {
          rightValue == rightValue
        }
      }
    }
  }

  notEqual(_ comparison: InequalityCase) -> Bool {
    match comparison {
      InequalityCase::NotEqual(left, right) => left != right
    }
  }

  plainIdentity(_ value: Int) -> Int {
    identity(value)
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
fn equal_case_certificate_uses_case_invoke_while_not_equal_stays_an_any_send() {
    let scratch = tempfile::tempdir().expect("temporary package");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "case_trait_dispatch_probe",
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
    assert_eq!(module.lowering.case_trait_invocations.len(), 5);
    assert!(
        !module.lowering.case_trait_invocations.contains_key(&not_equal_range),
        "`!=` must not receive a case-trait certificate"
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
        "`!=` must remain the ordinary Any.!= selector send"
    );
}

#[test]
fn case_checked_call_operands_anchor_their_exact_resolved_invocations() {
    let scratch = tempfile::tempdir().expect("temporary package");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "case_trait_call_anchor_probe",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", SOURCE)],
    );
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("case comparison with checked call operands analyzes and projects");
    let module = program.modules.get(&program.entry).expect("compiled entry module");
    let operation_range = source_range(SOURCE, "identity(left) == identity(right)");
    let case_spec = module
        .lowering
        .case_trait_invocations
        .get(&operation_range)
        .expect("the exact comparison expression has case-trait authority");

    let left_producer = match &case_spec.left.producer {
        CaseTraitOperandProducer::CheckedCall { producer } => *producer,
        producer => panic!("expected checked-call provenance for the left operand, got {producer:?}"),
    };
    let right_producer = match &case_spec.right.producer {
        CaseTraitOperandProducer::CheckedCall { producer } => *producer,
        producer => panic!("expected checked-call provenance for the right operand, got {producer:?}"),
    };
    let left_call = module
        .lowering
        .checked_case_call_sites
        .get(&(case_spec.callable.clone(), left_producer))
        .expect("left producer has an independent producer-site row");
    let right_call = module
        .lowering
        .checked_case_call_sites
        .get(&(case_spec.callable.clone(), right_producer))
        .expect("right producer has an independent producer-site row");
    assert_ne!(
        case_spec.left.expression, case_spec.right.expression,
        "the two call operands retain distinct expression identities"
    );
    assert_ne!(
        left_call.expression, right_call.expression,
        "the producer sites have distinct expression identities"
    );
    assert_eq!(
        module.lowering.checked_case_call_site_ranges.get(&left_call.range),
        Some(&(case_spec.callable.clone(), left_producer)),
        "the source range index resolves the exact left producer"
    );
    assert_eq!(
        module.lowering.checked_case_call_site_ranges.get(&right_call.range),
        Some(&(case_spec.callable.clone(), right_producer)),
        "the source range index resolves the exact right producer"
    );
    let left_transfer = &left_call.transfer;
    let right_transfer = &right_call.transfer;
    assert_eq!(left_transfer.target, right_transfer.target, "both operands call the same exact module function");
    assert_eq!(
        left_transfer.binder, right_transfer.binder,
        "both call transfers retain the same exact generic binder"
    );
    for transfer in [left_transfer, right_transfer] {
        assert_eq!(
            transfer.match_expression, case_spec.match_expression,
            "the producer retains the exact active match"
        );
        assert_eq!(transfer.arm_index, case_spec.arm_index, "the producer retains the exact active arm");
        assert_eq!(transfer.variant, case_spec.variant, "the producer retains the exact active variant");
        assert_eq!(
            transfer.constructor_parameter, case_spec.constructor_parameter,
            "the producer retains the exact case type parameter"
        );
        assert!(
            transfer.argument_bindings.contains(&transfer.carrier),
            "the selected carrier is one of the exact argument-to-formal rows"
        );
        assert_eq!(transfer.carrier.argument_index, 0, "identity's carrier is its exact first actual argument");
        assert_eq!(transfer.carrier.formal_index, 0, "identity's carrier maps to its exact first formal parameter");
    }
    assert_ne!(
        left_transfer.carrier.argument_expression, right_transfer.carrier.argument_expression,
        "the two calls retain distinct exact argument expression identities"
    );
    assert_eq!(case_spec.left.range, source_range(SOURCE, "identity(left)"));
    assert_eq!(case_spec.right.range, source_range(SOURCE, "identity(right)"));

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
    let closure = compiled_method_closure(&vm, class, "equalThroughCalls");
    let chunk = &vm.heap.closure(closure).callable.chunk;

    let checked_call_anchors = chunk
        .case_provenance_anchors
        .iter()
        .filter_map(|(instruction, anchor)| match &anchor.kind {
            CaseProvenanceAnchorKind::CheckedCall { expression, .. } => Some((*instruction, &anchor.callable, *expression)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(checked_call_anchors.len(), 2, "only the two marked call operands receive call anchors");

    for (operand, target) in [(&case_spec.left, &left_transfer.target), (&case_spec.right, &right_transfer.target)] {
        let instruction = checked_call_anchors
            .iter()
            .find_map(|(instruction, callable, expression)| (*expression == operand.expression).then_some((*instruction, *callable, *expression)))
            .expect("each operand expression has its own call anchor");
        assert_eq!(instruction.1, &case_spec.callable, "anchor retains the exact enclosing callable owner");
        assert_eq!(instruction.2, operand.expression, "anchor retains the exact operand expression identity");
        assert_eq!(chunk.span_at(instruction.0), operand.range, "anchor is on the exact call expression span");
        let Some(Bytecode::InvokeResolvedAssociated { target: target_index, .. }) = chunk.code.get(instruction.0) else {
            panic!("the anchor is attached to the resolved associated invocation");
        };
        match chunk.executable_semantics.associated_target(*target_index) {
            telos_core::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. } => {
                assert_eq!(callable, target, "the invocation retains the exact semantic call target");
            }
            other => panic!("expected the exact behavioral call target, got {other:?}"),
        }
        assert!(
            chunk.resolved_call_environment_at(instruction.0).is_some(),
            "the generic call recipe remains attached to the same anchored instruction"
        );
    }

    let ordinary_chunk = &vm.heap.closure(compiled_method_closure(&vm, class, "notEqual")).callable.chunk;
    assert!(
        ordinary_chunk
            .case_provenance_anchors
            .values()
            .all(|anchor| !matches!(&anchor.kind, CaseProvenanceAnchorKind::CheckedCall { .. })),
        "the unmarked ordinary `!=` method gains no checked-call anchors"
    );
    let plain_call_chunk = &vm.heap.closure(compiled_method_closure(&vm, class, "plainIdentity")).callable.chunk;
    assert!(
        plain_call_chunk
            .case_provenance_anchors
            .values()
            .all(|anchor| !matches!(&anchor.kind, CaseProvenanceAnchorKind::CheckedCall { .. })),
        "an ordinary call outside a case-trait operand remains unanchored"
    );
}
