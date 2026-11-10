use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world::{ArtifactModuleId, BindingSemanticsV1, SpanV1};
use telos_compiler_artifact::module_world_v5::{ModuleV3, ModuleWorldV5};
use telos_compiler_artifact::module_world_v6::{FunctionExportV1, ModuleWorldV6};
use telos_compiler_artifact::module_world_v7::{
    BindingAccessV1, MODULE_WORLD_SCHEMA_V7, ModuleRouteV1, ModuleWorldV7, RoutePatternV1, RouteTargetV1,
};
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
fn module_world_v7_round_trips_exact_route_metadata() {
    let world = ModuleWorldV7 {
        module_world: package_world(),
        routes: vec![
            ModuleRouteV1 {
                module: ArtifactModuleId(0),
                public_selector: "bar".into(),
                target: RouteTargetV1::LocalBinding {
                    name: "bar".into(),
                    semantics: BindingSemanticsV1::Declaration,
                    access: BindingAccessV1::Get,
                },
                span: SpanV1 { start: 1, end: 10 },
            },
            ModuleRouteV1 {
                module: ArtifactModuleId(0),
                public_selector: "parse(_)".into(),
                target: RouteTargetV1::LocalFunction {
                    selector: "parse(_)".into(),
                },
                span: SpanV1 { start: 15, end: 30 },
            },
        ],
        route_patterns: vec![RoutePatternV1 {
            module: ArtifactModuleId(0),
            import_path: "dep".into(),
            remote: "value=".into(),
            public_base: None,
            span: SpanV1 { start: 40, end: 50 },
        }],
    };
    let limits = ValidationLimits::default();
    let bytes = world.encode().expect("schema 7 encodes");
    assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()), MODULE_WORLD_SCHEMA_V7);
    let restored = ModuleWorldV7::decode(&bytes, &limits).expect("schema 7 decodes");
    assert_eq!(restored, world);
}

#[test]
fn module_world_v7_lifts_v6_with_function_exports() {
    let v6 = ModuleWorldV6 {
        module_world: package_world(),
        function_exports: vec![FunctionExportV1 {
            module: ArtifactModuleId(0),
            name: "parse".into(),
            selector: "parse(_)".into(),
            span: SpanV1 { start: 1, end: 7 },
        }],
    };
    let limits = ValidationLimits::default();
    let bytes = v6.encode().expect("v6 encodes");
    let mut budget = AllocationBudget::new(1024 * 1024);
    let lifted = ModuleWorldV7::decode_any_with_allocation_budget(&bytes, &limits, &mut budget).expect("lifts to v7");
    assert_eq!(lifted.routes.len(), 1);
    assert_eq!(lifted.routes[0].public_selector, "parse(_)");
    assert_eq!(
        lifted.routes[0].target,
        RouteTargetV1::LocalFunction {
            selector: "parse(_)".into()
        }
    );
}

#[test]
fn module_world_v7_rejects_setter_on_immutable_binding() {
    let world = ModuleWorldV7 {
        module_world: package_world(),
        routes: vec![ModuleRouteV1 {
            module: ArtifactModuleId(0),
            public_selector: "val=(_)".into(),
            target: RouteTargetV1::LocalBinding {
                name: "val".into(),
                semantics: BindingSemanticsV1::Declaration,
                access: BindingAccessV1::Set,
            },
            span: SpanV1 { start: 1, end: 10 },
        }],
        route_patterns: vec![],
    };
    assert!(world.validate(&ValidationLimits::default()).is_err());
}

#[test]
fn module_world_v7_rejects_non_canonical_selector_spelling() {
    let world = ModuleWorldV7 {
        module_world: package_world(),
        routes: vec![ModuleRouteV1 {
            module: ArtifactModuleId(0),
            public_selector: "foo( _ )".into(),
            target: RouteTargetV1::LocalFunction {
                selector: "foo(_)".into(),
            },
            span: SpanV1 { start: 1, end: 10 },
        }],
        route_patterns: vec![],
    };
    assert!(world.validate(&ValidationLimits::default()).is_err());
}

#[test]
fn module_world_v7_rejects_unsorted_routes() {
    let world = ModuleWorldV7 {
        module_world: package_world(),
        routes: vec![
            ModuleRouteV1 {
                module: ArtifactModuleId(0),
                public_selector: "parse(_)".into(),
                target: RouteTargetV1::LocalFunction {
                    selector: "parse(_)".into(),
                },
                span: SpanV1 { start: 1, end: 10 },
            },
            ModuleRouteV1 {
                module: ArtifactModuleId(0),
                public_selector: "bar".into(),
                target: RouteTargetV1::LocalBinding {
                    name: "bar".into(),
                    semantics: BindingSemanticsV1::Declaration,
                    access: BindingAccessV1::Get,
                },
                span: SpanV1 { start: 15, end: 25 },
            },
        ],
        route_patterns: vec![],
    };
    assert!(world.validate(&ValidationLimits::default()).is_err());
}
