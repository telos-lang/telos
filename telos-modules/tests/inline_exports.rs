use telos_ast::parse;
use telos_common::selector::{Selector, SelectorSlot};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_modules::{
    CanonicalExternalModuleWorld, InterfaceBuilder, InterfaceError, ModuleId, ModuleKind, ModuleLinker, ModulePath, ModuleTopology, ProjectUniverse,
    ResolverGeneration,
};
use std::collections::BTreeMap;
use std::sync::Arc;

fn parse_program(source: &str) -> telos_ast::ast::Program {
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    parsed.program
}

fn build(source: &str) -> Result<telos_modules::UnlinkedModuleInterface, InterfaceError> {
    InterfaceBuilder::build(ModuleId::universe(ModulePath::root()), ModuleKind::Module, &parse_program(source))
}

#[test]
fn inline_binding_exports_include_each_destructured_name() {
    let interface = build(
        "export let (left, right) = (1, 2)\nexport const answer = 42\nexport class Widget {}\nexport data Signal()\nexport trait Printable {}\nexport type UserId = Int\n",
    )
    .expect("inline declaration exports build");

    for name in ["left", "right", "answer", "Widget", "Signal", "Printable", "UserId"] {
        assert!(interface.exports.contains_key(name), "missing inline export {name}");
    }
    assert!(interface.function_exports.is_empty());
}

#[test]
fn inline_function_export_retains_only_its_exact_selector() {
    let interface = build(
        "export fn lookup(_ value: Int) -> Int { value }\nfn lookup(mode: Int) -> Int { mode }\n",
    )
    .expect("function exports are captured without linking");

    let export = interface.function_exports.get("lookup").expect("lookup function export");
    assert_eq!(
        export.selector,
        Selector::method("lookup", [SelectorSlot::Positional]).expect("selector"),
    );
    assert!(interface.exports.is_empty(), "function routes stay separate from binding exports");
}

#[test]
fn inline_and_explicit_exports_share_duplicate_validation() {
    for source in [
        "export const answer = 42\nexport answer\n",
        "export fn parse -> Int { 1 }\nexport parse\n",
        "export fn parse -> Int { 1 }\nexport fn parse() -> Int { 1 }\n",
    ] {
        assert!(
            matches!(build(source), Err(InterfaceError::DuplicateExport { name, .. }) if name == "answer" || name == "parse"),
            "expected duplicate export for {source:?}"
        );
    }
}

#[test]
fn module_world_artifact_round_trip_preserves_inline_function_exports() {
    let module = ModuleId::universe_root();
    let parsed = parse("export fn parse(_ text: String) -> String { text }\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    let interface = InterfaceBuilder::build(module.clone(), ModuleKind::Package, &parsed.program).expect("interface builds");
    let interfaces = BTreeMap::from([(module.clone(), interface.clone())]);
    let projects = Arc::new(ProjectUniverse::new());
    let linked = Arc::new(
        ModuleLinker::new(Arc::clone(&projects), interfaces.clone())
            .link(module.clone(), &BTreeMap::new())
            .expect("module links"),
    );
    let topology = Arc::new(ModuleTopology::from_parts(
        ResolverGeneration(0),
        &projects,
        &interfaces,
        &BTreeMap::new(),
    ));
    let world = CanonicalExternalModuleWorld::from_parts(
        linked,
        interfaces
            .into_iter()
            .map(|(id, interface)| (id, Arc::new(interface)))
            .collect::<BTreeMap<_, _>>(),
        topology,
    )
    .expect("canonical world builds");

    let bytes = world.encode_artifact(&ValidationLimits::default()).expect("schema 6 artifact encodes");
    let restored = CanonicalExternalModuleWorld::decode_artifact(&bytes, &ValidationLimits::default()).expect("schema 6 artifact decodes");
    assert_eq!(
        restored.interfaces().get(&module).unwrap().function_exports,
        interface.function_exports,
    );
}
