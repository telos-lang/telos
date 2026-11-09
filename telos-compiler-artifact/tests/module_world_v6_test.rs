use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world::ArtifactModuleId;
use telos_compiler_artifact::module_world_v5::{MODULE_WORLD_SCHEMA_V5, ModuleV3, ModuleWorldV5};
use telos_compiler_artifact::module_world_v6::{FunctionExportV1, MODULE_WORLD_SCHEMA_V6, ModuleWorldV6};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

fn package_world() -> ModuleWorldV5 {
    let project = StableProjectRef::Package {
        package: "example".into(),
        version: "1.0.0".into(),
        artifact_fingerprint: Fingerprint128([3; 16]),
    };
    let identity = StableModuleRef {
        project,
        path: Box::new([]),
    };
    let module = ModuleV3 {
        identity,
        path: vec![],
        kind: telos_compiler_artifact::module_world::ModuleKindV1::Package,
        declarations: vec![],
        exports: vec![],
        imports: vec![],
        exposed_children: vec![],
        metadata: vec![],
        linked_exports: vec![],
        globals: vec![],
        import_bindings: vec![],
        linked_reads: vec![],
        runtime_dependencies: vec![],
        references: vec![],
        runtime_edges: vec![],
        topology_parent: None,
        topology_children: vec![],
        interface_fingerprint: 0,
        linked_interface_fingerprint: 0,
        dependency_fingerprint: 0,
    };
    let mut world = ModuleWorldV5 {
        entry: ArtifactModuleId(0),
        initialization_order: vec![ArtifactModuleId(0)],
        modules: vec![module],
        semantic_rows: vec![],
        external_projects: vec![],
        external_modules: vec![],
        topology_fingerprint: 0,
        availability_witnesses: vec![],
        bootstrap_modules: vec![],
        bootstrap_availability: vec![],
    };
    world.refresh_portable_topology_fingerprint().unwrap();
    world
}

#[test]
fn module_world_v6_round_trips_exact_function_export_metadata() {
    let world = ModuleWorldV6 {
        module_world: package_world(),
        function_exports: vec![FunctionExportV1 {
            module: ArtifactModuleId(0),
            name: "parse".into(),
            selector: "parse(_)".into(),
            span: telos_compiler_artifact::module_world::SpanV1 { start: 1, end: 7 },
        }],
    };
    let limits = ValidationLimits::default();
    let bytes = world.encode().expect("schema 6 encodes");
    assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()), MODULE_WORLD_SCHEMA_V6);
    let restored = ModuleWorldV6::decode(&bytes, &limits).expect("schema 6 decodes");
    assert_eq!(restored, world);
}

#[test]
fn module_world_v6_rejects_non_exact_function_export_routes() {
    let world = ModuleWorldV6 {
        module_world: package_world(),
        function_exports: vec![FunctionExportV1 {
            module: ArtifactModuleId(0),
            name: "parse".into(),
            selector: "parse(...)".into(),
            span: telos_compiler_artifact::module_world::SpanV1 { start: 1, end: 7 },
        }],
    };
    assert!(world.validate(&ValidationLimits::default()).is_err());
    assert_eq!(MODULE_WORLD_SCHEMA_V5, 5);
}

#[test]
fn module_world_v6_rejects_setter_and_subscript_function_exports() {
    for selector in ["parse=(_)".to_owned(), "[_]".to_owned()] {
        let world = ModuleWorldV6 {
            module_world: package_world(),
            function_exports: vec![FunctionExportV1 {
                module: ArtifactModuleId(0),
                name: "parse".into(),
                selector,
                span: telos_compiler_artifact::module_world::SpanV1 { start: 1, end: 7 },
            }],
        };
        assert!(world.validate(&ValidationLimits::default()).is_err());
    }
}

#[test]
fn module_world_v6_lifts_schema_five_with_no_function_exports() {
    let previous = package_world();
    let bytes = previous.encode().expect("schema 5 encodes");
    let limits = ValidationLimits::default();
    let mut allocations = AllocationBudget::new(limits.max_decoded_section_bytes as usize);
    let restored = ModuleWorldV6::decode_any_with_allocation_budget(&bytes, &limits, &mut allocations).expect("schema 5 lifts");
    assert_eq!(restored.module_world, previous);
    assert!(restored.function_exports.is_empty());
}
