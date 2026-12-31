// Exercise the production semantic-world importer separately from standalone relocation.
use std::{env, fs, path::Path, sync::Arc};
use telos_compiler_artifact::semantic::{
    aggregates::{AlgebraicStaticCapabilityRowsV1, StructuralPrimaryContractsV2},
    static_value::{StaticValueGraphV1, StaticValueV1},
    type_store::{ArtifactTypeId, TypeGraphV1},
    world::{ClassInstantiationRowsV1, ModuleExecutionAuthorityV1, SemanticWorldV4},
};
use telos_semantic::artifact::import::validate_and_import_semantic_world;

#[allow(dead_code)]
mod matrix {
    include!("record_graph.rs");

    pub fn replay(store: &mut TypeStore, roots: &[TypeId]) {
        check(store, roots);
    }
}

// As in artifact/import.rs::empty_semantic_world_for_module_world, with no module owners.
fn fixture(type_graph: TypeGraphV1) -> SemanticWorldV4 {
    SemanticWorldV4 {
        type_graph,
        structural_contracts: StructuralPrimaryContractsV2 {
            declaration_shells: vec![],
            intrinsic_static_domains: vec![],
            intrinsic_type_owners: vec![],
            algebraic_static_capabilities: AlgebraicStaticCapabilityRowsV1::Available(vec![]),
            hierarchy_edges: vec![],
            type_aliases: vec![],
            generic_signatures: vec![],
            data_contracts: vec![],
            enum_contracts: vec![],
            variant_contracts: vec![],
        },
        static_values: StaticValueGraphV1 {
            values: vec![StaticValueV1::Unit],
            ..Default::default()
        },
        module_execution_authority: ModuleExecutionAuthorityV1 {
            import_phase_products: vec![],
            runtime_requirements: vec![],
        },
        class_instantiations: ClassInstantiationRowsV1::Available(vec![]),
        deprecations: Default::default(),
        enum_requirements: vec![],
        static_definitions: vec![],
        static_constants: vec![],
        module_static_bindings: vec![],
        witness_plans: vec![],
        derived_conformance_rules: vec![],
        callable_signatures: vec![],
        callable_definitions: vec![],
        callable_analyses: vec![],
        trait_surfaces: vec![],
        dispatch_surfaces: vec![],
        conditional_inherent_sets: vec![],
        conformance_heads: vec![],
        constructor_initializations: vec![],
        type_member_declarations: vec![],
        associated_static_domains: vec![],
        static_case_catalogs: vec![],
        static_case_signatures: vec![],
        associated_surfaces: vec![],
        static_callable_bodies: vec![],
    }
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    let dir = Path::new(&args[2]);
    let path = dir.join("records.world");
    let limits = Default::default();
    match args[1].to_str().unwrap() {
        "export" => {
            let bytes = fs::read(dir.join("records.bin")).unwrap();
            let world = fixture(TypeGraphV1::decode(&bytes, &limits).unwrap());
            world.validate(&limits).unwrap();
            fs::write(path, world.encode().unwrap()).unwrap();
        }
        "import" => {
            let world = SemanticWorldV4::decode(&fs::read(path).unwrap(), &limits).unwrap();
            let parts = validate_and_import_semantic_world(world, &limits).unwrap();
            assert!(Arc::ptr_eq(&parts.snapshot.store, &parts.type_store));
            parts.type_relocation.verify_store(&parts.snapshot.store).unwrap();
            let roots: Vec<_> = fs::read_to_string(dir.join("records.ids"))
                .unwrap()
                .lines()
                .map(|line| parts.type_relocation.ty(ArtifactTypeId(line.parse().unwrap())).unwrap())
                .collect();
            matrix::replay(&mut parts.snapshot.store.fork_from_baseline(), &roots);
        }
        _ => panic!("expected export or import"),
    }
}
