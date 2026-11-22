//! Class-instantiation products agree between cold and incremental analysis,
//! and a dropped module leaves no stale rows.

use std::collections::BTreeMap;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::class_instantiation::ClassInstantiationProduct;
use telos_semantic::identity::DeclarationId;
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::snapshot::SemanticSnapshot;

use super::support::multi_module_input;

fn module_id(name: &str) -> ModuleId {
    let project = ResolvedProjectId::from_raw(915);
    ModuleId::resolved(
        project,
        ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("valid module component")]),
    )
}

fn products(snapshot: &SemanticSnapshot) -> BTreeMap<DeclarationId, ClassInstantiationProduct> {
    snapshot
        .class_instantiation
        .iter()
        .map(|(declaration, product)| (declaration.clone(), product.clone()))
        .collect()
}

fn input(modules: &[(&ModuleId, &str)], generation: u64) -> telos_semantic::workspace::SemanticWorkspaceInput {
    multi_module_input(
        modules.iter().map(|(module, source)| ((*module).clone(), (*source).to_owned())).collect(),
        generation,
    )
}

fn cold(modules: &[(&ModuleId, &str)]) -> BTreeMap<DeclarationId, ClassInstantiationProduct> {
    let mut session = SemanticWorkspaceSession::new();
    products(&session.update(input(modules, 1)).expect("cold update").snapshot)
}

#[test]
fn incremental_products_agree_with_cold_after_modifier_and_implementation_edits() {
    let module = module_id("shapes");
    let revisions = [
        "base class Shape {\n  area -> Int\n}\nclass Circle is Shape {\n  area -> Int { 1 }\n}\n",
        "base class Shape {\n  area -> Int\n}\nclass Circle is Shape {}\n",
        "abstract base class Shape {\n  area -> Int\n}\nclass Circle is Shape {\n  area -> Int { 1 }\n}\n",
        "base class Shape {}\nclass Circle is Shape {}\n",
    ];
    let mut session = SemanticWorkspaceSession::new();
    for (index, source) in revisions.iter().enumerate() {
        let update = session.update(input(&[(&module, source)], index as u64 + 1)).expect("incremental update");
        assert_eq!(
            products(&update.snapshot),
            cold(&[(&module, source)]),
            "revision {} agrees with a cold build",
            index + 1
        );
    }
    let last = products(&session.update(input(&[(&module, revisions[1])], 5)).expect("revert").snapshot);
    let circle = DeclarationId::new(module.clone(), "Circle".into());
    assert!(
        last.get(&circle).expect("Circle row").is_effectively_abstract(),
        "removing the implementation makes Circle abstract again"
    );
}

#[test]
fn rewritten_module_leaves_no_stale_class_rows() {
    let kept = module_id("kept");
    let edited = module_id("edited");
    let kept_source = "class Keep {}\n";
    let before = "abstract base class Gone {}\n";
    let after = "fn id(_ value: Int) -> Int { value }\n";
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(input(&[(&kept, kept_source), (&edited, before)], 1)).expect("first update");
    let gone = DeclarationId::new(edited.clone(), "Gone".into());
    assert!(products(&first.snapshot).contains_key(&gone));

    let second = session
        .update(input(&[(&kept, kept_source), (&edited, after)], 2))
        .expect("class removed from module");
    let rows = products(&second.snapshot);
    assert!(!rows.contains_key(&gone), "a class deleted from source must not keep its row");
    assert_eq!(rows, cold(&[(&kept, kept_source), (&edited, after)]));
}
