# M2 — source map, initial live audit

2026-12-08, feat/const-data, HEAD 89fa9338f45d5be29527602568db8453853e3abb, dirty checkout. Line anchors refer to live files; no claim that all files equal HEAD. SOURCE-CONFIRMED for inspected definitions and excerpts, navigation targets otherwise.

| Responsibility | Live anchor | Status |
|---|---|---|
| Normative product semantics | docs/spec/lang/product/README.md, model.md, initialization.md, components.md | inspected relevant sections |
| Historical representation ruling | docs/decisions/accepted/0080-data-is-a-nominal-transparent-immutable-value-product.md | inspected; newer product spec governs |
| Canonical lowering recipes | telos-core/src/modules/semantic_lowering.rs:403 DataConstructionLoweringSpec; :517 AnonymousProductConstructionLoweringSpec | definitions inspected; producer call graph pending |
| Shape and use planning | telos-core/src/compiler/lib/product_opt.rs:287 build_virtual_shape; :541 plan_program; :549 plan_statements; :701 visit_expression; :1001 decide_product_optimization | shape excerpt and decision inspected; full traversal pending |
| Planner consumers | telos-core/src/compiler/lib/mod.rs:601,784,1146 | call-site anchors located |
| Virtual lowering | product_opt.rs:1094 reserve_virtual_binding_slots; :1120 reserve_ephemeral_virtual_slots; :1132 compile_virtual_constructor_into_slots; :1396 emit_virtual_projection; :1420 emit_virtual_materialization | representative bodies inspected |
| Expression consumers | telos-core/src/compiler/lib/expr.rs:1645 ephemeral; :2580 whole value | anchors located |
| Canonical constructor emission | expr.rs:1027,1308,3127; associated.rs:570 | anchors located |
| Runtime construction | telos-core/src/vm/dispatch.rs:5389 LoadDataSingleton; :5410 ConstructData | inspected |
| Descriptor and construction | telos-core/src/vm/data.rs:280 get_or_bind_data_descriptor; :454 construct_data_value_with_mapping_slice; construct_data_value_from_slice | mapping/storage inspected; descriptor internals pending |
| Projection | vm/dispatch.rs GetDataComponent; vm/data.rs:548 read_data_component_or_represented | dispatch inspected; read internals pending |
| Object storage | telos-core/src/heap/data.rs DataObject; telos-core/src/product/storage.rs ProductStorage; registry.rs ProductLayoutRegistry | DataObject inspected; physical storage audit pending |
| Tracing | telos-core/src/heap/trace.rs:631 Data/AdtCase branch | inspected; root enumeration pending |
| Artifact instructions and verification | telos-core/src/artifact/instruction.rs:276,514; validate.rs:4502 | anchors located, not full validation audit |

Next source traversal: resolve semantic producer of each construction recipe and represented slot proof; follow frame/GC roots and allocation safepoints; audit tuple/record and exact variant routes independently. Do not treat this source map as proof of those paths.

## Additional M2 anchors

- telos-core/src/vm/attribute.rs: compose_represented_data_layout, start_represented_data_build, start_represented_data_slot_read — runtime physical representation and adapter activation.
- telos-core/src/vm/control.rs: ControlPhase::RepresentedDataBuild — sequential represented initialization, physical type validation and unwind propagation.
- telos-core/src/compiler/lib/expr.rs: resolved_invocation_spec / emit_resolved_invocation — exact selected call authority lowered to InvokeResolvedAssociated.
- telos-core/src/vm/dispatch.rs: TryInvokeExact and InvokeResolvedAssociated — selected runtime call paths; both remain Value-stack based.
- telos-core/tests/core/compiler/product_optimization.rs — current LANG005 integration coverage; nested direct-constructor offset case absent.
- telos-core/tests/core/modules/attribute_representation.rs — represented Data construction/projection/equality/GC coverage.

## Constructor/default and ABI/effect anchors

- telos-ast/src/ast.rs: DataComponentSyntax — live component syntax carries names, type, spans and attributes, but no initializer/default expression.
- telos-ast/src/parser.rs: tuple/record Data component parsing — consumes the type annotation and immediately records DataComponentSyntax; no component-default grammar is lowered here.
- telos-semantic/src/checker/algebraic_declaration.rs — forms DataComponentSemantic/DataConstructorParameter without defaultability/initializer state.
- docs/spec/lang/product/construction.md + initialization.md — authoritative NEXT default/body-initializer/evaluation/publication semantics that exceed the current executable Data syntax model.
- packages/universe/src/attribute.telos: StorageRepresentation<T> — ordinary initialize/read/write callable surface.
- telos-core/tests/core/modules/attribute_representation.rs — observable side-effect counters and throw/unwind behavior in StorageRepresentation implementations; represented Data layout/equality/GC coverage.
- telos-core/src/vm/attribute.rs + control.rs — represented Data Initialize/Read activation and control-transfer/type-check sequencing.
- telos-core/src/vm/send.rs + dispatch.rs + frame.rs — receiver/argument Value stack ABI and single-Value Return path.
