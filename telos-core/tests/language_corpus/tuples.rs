//! Tuple conformance uses the same authenticated runner as the language corpus.

mod tuple_oracle {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../telos-semantic/tests/support/tuple_oracle.rs"));
}

#[test]
fn tuple_cases_in_both_product_modes() {
    super::support::check_tuple_cases();
}

#[test]
fn mixed_expansion_preserves_checked_source_in_both_modes() {
    super::support::check_tuple_mixed_expansion();
}

#[test]
fn tuple_independent_oracles_are_present() {
    let corpus = tuple_oracle::load();
    assert!(!corpus.shapes.is_empty());
    assert!(!corpus.values.is_empty());
    for shape in &corpus.shapes {
        for (label, _) in &shape.l {
            assert!(!tuple_oracle::label(label).is_empty());
        }
    }
    assert!(!corpus.relations.is_empty());
    assert!(!corpus.memberships.is_empty());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../telos-semantic/tests/fixtures/tuples/operations");
    for name in [
        "integer-lookup.json",
        "symbol-lookup.json",
        "generic-substitution.json",
        "slicing.json",
        "generated-symbols.json",
        "generated-slices.json",
    ] {
        assert!(!std::fs::read(root.join(name)).expect("read tuple oracle").is_empty());
    }
}

#[test]
fn product_mode_controls_tuple_materialization_decision() {
    use telos_common::range::SourceRange;
    use telos_core::bytecode::Bytecode;
    use telos_core::compiler::lib::ProductOptimizationMode;
    use telos_core::compiler::lib::product_opt::{
        CandidateBinding, MaterializationReason, ProductOptimizationDecision, ProductUseSummary, VirtualComponentPlan, VirtualProductKind, VirtualShapePlan,
        decide_product_optimization,
    };
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    use telos_core::value::Value;
    use telos_core::vm::VM;
    use telos_semantic::identity::BindingId;

    let source = "let result = (10, 20)\n";
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into())).expect("compile tuple control");
    let lowering = &program.modules.get(&program.entry).expect("entry module").lowering;
    let spec = lowering.anonymous_products.values().next().expect("checked tuple shape").clone();
    assert!(matches!(
        &spec.kind,
        telos_core::modules::semantic_lowering::AnonymousProductConstructionKind::Tuple { .. }
    ));
    let candidate = CandidateBinding {
        binding: BindingId(1),
        name: "pair".into(),
        range: SourceRange::new(0, 0),
        mutable: false,
        is_global: false,
        shape: Some(VirtualShapePlan {
            kind: VirtualProductKind::Tuple { spec },
            components: Box::new([
                VirtualComponentPlan::Scalar {
                    logical_component: 0,
                    leaf_offset: 0,
                },
                VirtualComponentPlan::Scalar {
                    logical_component: 1,
                    leaf_offset: 1,
                },
            ]),
            leaf_count: 2,
        }),
        rejection_reason: None,
        summary: ProductUseSummary {
            projections: 2,
            ..Default::default()
        },
    };
    for mode in [ProductOptimizationMode::Disabled, ProductOptimizationMode::Enabled] {
        let mut vm = VM::new();
        vm.product_optimization_mode = mode;
        // Exercise the same decision function used by the compiler with the
        // selected VM mode and a checked Tuple shape. Ordinary construction
        // remains materialized in both modes.
        let decision = decide_product_optimization(&candidate, vm.product_optimization_mode);
        match mode {
            ProductOptimizationMode::Disabled => assert_eq!(decision, ProductOptimizationDecision::Materialize(MaterializationReason::OptimizationDisabled)),
            ProductOptimizationMode::Enabled => assert!(matches!(decision, ProductOptimizationDecision::Virtualize(_))),
        }
        vm.materialize_program(&program).expect("materialize tuple control");
        let closure = vm
            .compile_program_module_closure(&program.entry, source, &program)
            .expect("compile tuple control with selected mode");
        assert!(
            vm.heap
                .closure(closure)
                .callable
                .chunk
                .code
                .iter()
                .any(|op| matches!(op, Bytecode::BuildStaticTuple { .. } | Bytecode::BuildTuple { .. }))
        );
        vm.run_compiled(&program).expect("execute tuple control");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let value = vm.heap.module(module).get(vm.interner.find("result").unwrap()).expect("result");
        let tuple = vm.tuple_view(value.as_obj().unwrap()).expect("tuple result");
        assert_eq!(tuple.get(0), Some(Value::int(10)));
        assert_eq!(tuple.get(1), Some(Value::int(20)));
    }
}
