use super::{
    ProjectionError, anonymous_product_type_roots, attribute_data_construction_type_roots, attribute_storage_physical_type, data_construction_type_roots,
    project_module_lowering_with_source, route_expected_type_roots, runtime_type_recipe_for, static_data_construction_type_roots,
};
use crate::typing::{MetadataPoolId, RuntimeTypeRecipe, RuntimeTypeRef};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_modules::ModuleId;
use telos_semantic::attribute_analysis::{AttributeOwnerId, AttributeStorageId};
use telos_semantic::attribute_context::{HookOutcome, StagedHookEffect};
use telos_semantic::attribute_staging::PrivilegedProtocol;
use telos_semantic::snapshot::SemanticSnapshot;
use telos_semantic::types::id::TypeId;
use telos_type_meta::type_node::TypeNodeId;

const REPRESENTATION_SOURCE: &str = r#"
from universe.attribute import Attribute, DataComponentTarget, LayoutDerive, LayoutContext, StorageRepresentation, StorageCell

const data Packed()
impl Attribute for Packed {}

impl StorageRepresentation<Int> for Packed {
  type Physical = String
  initialize(_ logical: Int) -> String = "packed"
  read(_ cell: StorageCell<String>) -> Int = 0
  write(_ cell: StorageCell<String>, _ value: Int) -> Unit {}
}

impl<D> LayoutDerive<D, DataComponentTarget<D, Int>> for Packed {
  deriveLayout(
    _ target: DataComponentTarget<D, Int>,
    _ context: LayoutContext<D, DataComponentTarget<D, Int>>
  ) -> Unit {
    let representation = context.representComponent(target, using: Packed())
  }
}

data Packet(
  @Packed
  count: Int,
)
"#;

const INSTANCE_FIELD_REPRESENTATION_SOURCE: &str = r#"
from universe.attribute import Attribute, LayoutDerive, LayoutContext, StorageTarget, StorageRepresentation, StorageCell

const data Packed()
impl Attribute for Packed {}

impl StorageRepresentation<Int> for Packed {
  type Physical = String
  initialize(_ logical: Int) -> String = "packed"
  read(_ cell: StorageCell<String>) -> Int = 0
  write(_ cell: StorageCell<String>, _ value: Int) -> Unit {}
}

impl LayoutDerive<Vault, StorageTarget<Vault, Int>> for Packed {
  deriveLayout(
    _ target: StorageTarget<Vault, Int>,
    _ context: LayoutContext<Vault, StorageTarget<Vault, Int>>
  ) -> Unit {
    let representation = context.represent(target, using: Packed())
  }
}

class Vault {
  @Packed
  _count: Int

  init Self() { _count = 0 }
}
"#;

const GENERIC_INSTANCE_FIELD_REPRESENTATION_SOURCE: &str = r#"
from universe.attribute import Attribute, LayoutDerive, LayoutContext, StorageTarget, StorageRepresentation, StorageCell

const data Packed()
impl Attribute for Packed {}

impl StorageRepresentation<Int> for Packed {
  type Physical = String
  initialize(_ logical: Int) -> String = "packed"
  read(_ cell: StorageCell<String>) -> Int = 0
  write(_ cell: StorageCell<String>, _ value: Int) -> Unit {}
}

impl<T> LayoutDerive<Vault<T>, StorageTarget<Vault<T>, Int>> for Packed {
  deriveLayout(
    _ target: StorageTarget<Vault<T>, Int>,
    _ context: LayoutContext<Vault<T>, StorageTarget<Vault<T>, Int>>
  ) -> Unit {
    let representation = context.represent(target, using: Packed())
  }
}

class Vault<T> {
  @Packed
  _count: Int

  init Self() { _count = 0 }
}

let concrete: Vault<Int> = Vault<Int>()
"#;

const GENERIC_PHYSICAL_INSTANCE_FIELD_REPRESENTATION_SOURCE: &str = r#"
from universe.attribute import Attribute, LayoutDerive, LayoutContext, StorageTarget, StorageRepresentation, StorageCell

const data Packed()
impl Attribute for Packed {}

impl<T> StorageRepresentation<T> for Packed {
  type Physical = List<T>
  initialize(_ logical: T) -> List<T> = [logical]
  read(_ cell: StorageCell<List<T>>) -> T { throw Error("read not exercised") }
  write(_ cell: StorageCell<List<T>>, _ value: T) -> Unit {}
}

impl<T> LayoutDerive<Vault<T>, StorageTarget<Vault<T>, T>> for Packed {
  deriveLayout(
    _ target: StorageTarget<Vault<T>, T>,
    _ context: LayoutContext<Vault<T>, StorageTarget<Vault<T>, T>>
  ) -> Unit {
    let representation = context.represent(target, using: Packed())
  }
}

class Vault<T> {
  @Packed
  _value: T

  init Self(_ value: T) { _value = value }
}

let concrete: Vault<Int> = Vault<Int>(7)
"#;

fn analyze_representation_source(source: &str) -> (tempfile::TempDir, crate::modules::compile::AnalyzedProgram) {
    use crate::modules::compile::{EntrySelection, ProgramAnalyzer};

    let project_dir = tempfile::TempDir::new().expect("temporary test project");
    let source_dir = project_dir.path().join("src");
    std::fs::create_dir_all(&source_dir).expect("create source directory");
    std::fs::write(
        project_dir.path().join("Archon.toml"),
        "[package]\nname = \"physical_root_fixture\"\nnamespace = \"physical_root_fixture\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"physical_root_fixture\"\nentry = \"physical_root_fixture.main\"\n",
    )
    .expect("write project manifest");
    std::fs::write(source_dir.join(".telos"), "expose .main\n").expect("write package source index");
    std::fs::write(source_dir.join("main.telos"), source).expect("write source fixture");

    let mut analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(project_dir.path().to_path_buf())).expect("source fixture analyzes");
    if let Some(main) = analyzed.sources.keys().find(|module| module.path.to_string() == "main").cloned() {
        analyzed.entry = main;
    }
    (project_dir, analyzed)
}

fn runtime_root(ordinal: usize) -> RuntimeTypeRef {
    RuntimeTypeRef::Base {
        pool: MetadataPoolId(0),
        node: TypeNodeId(u32::try_from(ordinal).expect("small test root census")),
    }
}

/// Give each census type a deterministic test handle. Projection only stores
/// these handles in its recipes; metadata export owns their production values.
fn fixture_runtime_data_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Result<BTreeMap<TypeId, RuntimeTypeRef>, ProjectionError> {
    let mut types = BTreeSet::new();
    types.extend(data_construction_type_roots(module, snapshot)?);
    types.extend(static_data_construction_type_roots(module, snapshot)?);
    types.extend(attribute_data_construction_type_roots(module, snapshot)?);
    types.extend(route_expected_type_roots(module, snapshot));
    Ok(types.into_iter().enumerate().map(|(ordinal, ty)| (ty, runtime_root(ordinal))).collect())
}

fn fixture_runtime_source_roots(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    program: &telos_ast::ast::Program,
) -> BTreeMap<telos_common::range::SourceRange, RuntimeTypeRef> {
    anonymous_product_type_roots(module, snapshot, program)
        .into_iter()
        .enumerate()
        .map(|(ordinal, (range, _))| (range, runtime_root(ordinal)))
        .collect()
}

fn project_checked_physical_type_recipe(
    analyzed: &crate::modules::compile::AnalyzedProgram,
    module: &ModuleId,
    storage: &AttributeStorageId,
    physical_type: TypeId,
) -> RuntimeTypeRecipe {
    let snapshot = analyzed.semantic.as_ref();
    let runtime_data_roots = fixture_runtime_data_roots(module, snapshot).expect("test runtime Data roots");
    let runtime_source_roots = fixture_runtime_source_roots(
        module,
        snapshot,
        analyzed.sources.get(module).expect("entry source is retained").program.as_ref(),
    );
    let call_environments = BTreeMap::<super::CallEnvironmentSite, Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let conditional_call_environments =
        BTreeMap::<(super::CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let lowering = project_module_lowering_with_source(
        module,
        snapshot,
        &analyzed.project_universe,
        &runtime_source_roots,
        &runtime_data_roots,
        &call_environments,
        &conditional_call_environments,
        analyzed.sources.get(module).map(|source| source.program.as_ref()),
    )
    .expect("semantic lowering projection");

    let projected = lowering
        .attribute_representations
        .get(storage)
        .expect("lowering retains the represented field storage identity");
    assert_eq!(&projected.storage, storage);
    let physical_runtime_root = runtime_data_roots
        .get(&physical_type)
        .copied()
        .expect("checked Physical type has the runtime root supplied to projection");
    let expected = runtime_type_recipe_for(snapshot.store(), physical_type, physical_runtime_root);
    assert_eq!(projected.physical_type, expected, "projected recipe must use the checked Physical type's root");
    expected
}

#[test]
fn represented_data_component_projects_its_checked_physical_type_root() {
    let (_project_dir, analyzed) = analyze_representation_source(REPRESENTATION_SOURCE);
    let module = analyzed.entry.clone();
    let snapshot = analyzed.semantic.as_ref();
    let entry_errors = snapshot
        .diagnostics
        .get(&module)
        .map(|diagnostics| {
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(entry_errors.is_empty(), "fixture source errors: {entry_errors:#?}");

    let applications = snapshot
        .privileged_attributes
        .values()
        .filter(|application| application.id.module() == &module)
        .collect::<Vec<_>>();
    let [application] = applications.as_slice() else {
        panic!("fixture should produce one privileged component application");
    };
    assert!(application.is_admitted(), "component application was not admitted: {application:#?}");

    let storage = application.storage.clone().expect("component application has canonical storage identity");
    let AttributeStorageId::DataComponent(component) = &storage else {
        panic!("representation fixture must identify a DataComponentId, got {storage:?}");
    };
    assert!(matches!(
        &application.id.owner,
        AttributeOwnerId::DataComponent(owner) if owner == component
    ));
    let data = snapshot
        .data_semantics
        .get(&component.owner)
        .expect("canonical DataInfo for the represented component");
    let component_info = data
        .components
        .get(component.index as usize)
        .filter(|component_info| &component_info.id == component)
        .expect("DataInfo contains the represented DataComponentId");
    let logical_type = component_info.declared_type.canonical_type().expect("checked logical component type");

    let layout = application
        .protocols
        .iter()
        .find(|protocol| protocol.protocol == PrivilegedProtocol::Layout)
        .expect("admitted layout protocol");
    assert_eq!(layout.view.kind, telos_semantic::attribute_staging::TargetViewKind::DataComponent);
    let hook = application
        .hooks
        .iter()
        .find(|hook| hook.protocol == PrivilegedProtocol::Layout)
        .expect("executed layout hook");
    let HookOutcome::Completed(effects) = &hook.outcome else {
        panic!("layout hook did not complete: {hook:#?}");
    };
    let [StagedHookEffect::Represent { evidence, .. }] = effects.as_ref() else {
        panic!("layout hook did not stage exactly one representation effect: {effects:#?}");
    };

    let physical_type = attribute_storage_physical_type(evidence, snapshot).expect("checked Physical binding and initialize result agree");
    assert_ne!(physical_type, logical_type, "fixture must distinguish logical T from physical P");

    let attribute_roots = attribute_data_construction_type_roots(&module, snapshot).expect("attribute runtime-root census");
    assert!(
        attribute_roots.contains(&physical_type),
        "checked Physical type {} must be rooted for this module; roots: {attribute_roots:?}",
        snapshot.store().format_type(physical_type),
    );

    let runtime_data_roots = fixture_runtime_data_roots(&module, snapshot).expect("test runtime Data roots");
    let runtime_source_roots = fixture_runtime_source_roots(
        &module,
        snapshot,
        analyzed.sources.get(&module).expect("entry source is retained").program.as_ref(),
    );
    let call_environments = BTreeMap::<super::CallEnvironmentSite, Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let conditional_call_environments =
        BTreeMap::<(super::CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let lowering = project_module_lowering_with_source(
        &module,
        snapshot,
        &analyzed.project_universe,
        &runtime_source_roots,
        &runtime_data_roots,
        &call_environments,
        &conditional_call_environments,
        analyzed.sources.get(&module).map(|source| source.program.as_ref()),
    )
    .expect("semantic lowering projection");

    let projected = lowering
        .attribute_representations
        .get(&storage)
        .expect("lowering retains the represented DataComponentId");
    assert_eq!(projected.storage, storage);
    let physical_runtime_root = runtime_data_roots
        .get(&physical_type)
        .copied()
        .expect("physical type has the runtime root supplied to projection");
    assert_eq!(
        projected.physical_type,
        runtime_type_recipe_for(snapshot.store(), physical_type, physical_runtime_root),
        "projected Physical recipe must use the checked Physical type's root",
    );
}

#[test]
fn represented_instance_field_projects_its_checked_physical_type_root() {
    let (_project_dir, analyzed) = analyze_representation_source(INSTANCE_FIELD_REPRESENTATION_SOURCE);
    let module = analyzed.entry.clone();
    let snapshot = analyzed.semantic.as_ref();
    let entry_errors = snapshot
        .diagnostics
        .get(&module)
        .map(|diagnostics| {
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(entry_errors.is_empty(), "fixture source errors: {entry_errors:#?}");

    let applications = snapshot
        .privileged_attributes
        .values()
        .filter(|application| application.id.module() == &module)
        .collect::<Vec<_>>();
    let [application] = applications.as_slice() else {
        panic!("fixture should produce one privileged instance-field application");
    };
    assert!(application.is_admitted(), "instance-field application was not admitted: {application:#?}");

    let storage = application.storage.clone().expect("instance-field application has canonical storage identity");
    let AttributeStorageId::Field(field) = &storage else {
        panic!("representation fixture must identify a FieldId, got {storage:?}");
    };
    assert_eq!(field.name.as_ref(), "_count");
    assert_eq!(field.side, telos_semantic::identity::DispatchSide::Instance);
    assert!(matches!(
        &application.id.owner,
        AttributeOwnerId::Field(owner) if owner == field
    ));
    let field_info = snapshot
        .field_signatures
        .get(field)
        .expect("canonical signature for represented instance field");
    let logical_type = field_info.declared_type.canonical_type().expect("checked logical field type");

    let layout = application
        .protocols
        .iter()
        .find(|protocol| protocol.protocol == PrivilegedProtocol::Layout)
        .expect("admitted layout protocol");
    assert_eq!(layout.view.kind, telos_semantic::attribute_staging::TargetViewKind::Storage);
    let hook = application
        .hooks
        .iter()
        .find(|hook| hook.protocol == PrivilegedProtocol::Layout)
        .expect("executed layout hook");
    let HookOutcome::Completed(effects) = &hook.outcome else {
        panic!("layout hook did not complete: {hook:#?}");
    };
    let [StagedHookEffect::Represent { evidence, .. }] = effects.as_ref() else {
        panic!("layout hook did not stage exactly one representation effect: {effects:#?}");
    };

    let physical_type = attribute_storage_physical_type(evidence, snapshot).expect("checked Physical binding and initialize result agree");
    assert_ne!(physical_type, logical_type, "fixture must distinguish logical T from physical P");

    let attribute_roots = attribute_data_construction_type_roots(&module, snapshot).expect("attribute runtime-root census");
    assert!(
        attribute_roots.contains(&physical_type),
        "checked Physical type {} must be rooted for this module; roots: {attribute_roots:?}",
        snapshot.store().format_type(physical_type),
    );

    let runtime_data_roots = fixture_runtime_data_roots(&module, snapshot).expect("test runtime Data roots");
    let runtime_source_roots = fixture_runtime_source_roots(
        &module,
        snapshot,
        analyzed.sources.get(&module).expect("entry source is retained").program.as_ref(),
    );
    let call_environments = BTreeMap::<super::CallEnvironmentSite, Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let conditional_call_environments =
        BTreeMap::<(super::CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let lowering = project_module_lowering_with_source(
        &module,
        snapshot,
        &analyzed.project_universe,
        &runtime_source_roots,
        &runtime_data_roots,
        &call_environments,
        &conditional_call_environments,
        analyzed.sources.get(&module).map(|source| source.program.as_ref()),
    )
    .expect("semantic lowering projection");

    let projected = lowering
        .attribute_representations
        .get(&storage)
        .expect("lowering retains the represented instance FieldId");
    assert_eq!(projected.storage, storage);
    let physical_runtime_root = runtime_data_roots
        .get(&physical_type)
        .copied()
        .expect("physical type has the runtime root supplied to projection");
    assert_eq!(
        projected.physical_type,
        runtime_type_recipe_for(snapshot.store(), physical_type, physical_runtime_root),
        "projected Physical recipe must use the checked Physical type's root",
    );
}

#[test]
fn represented_generic_instance_field_projects_physical_root_for_concrete_owner_specialization() {
    let (_project_dir, analyzed) = analyze_representation_source(GENERIC_INSTANCE_FIELD_REPRESENTATION_SOURCE);
    let module = analyzed.entry.clone();
    let snapshot = analyzed.semantic.as_ref();
    let entry_errors = snapshot
        .diagnostics
        .get(&module)
        .map(|diagnostics| {
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(entry_errors.is_empty(), "generic concrete-owner fixture source errors: {entry_errors:#?}");

    let applications = snapshot
        .privileged_attributes
        .values()
        .filter(|application| application.id.module() == &module)
        .collect::<Vec<_>>();
    let [application] = applications.as_slice() else {
        panic!("generic concrete-owner fixture should produce one privileged instance-field application");
    };
    assert!(
        application.is_admitted(),
        "generic instance-field application was not admitted: {application:#?}"
    );

    let storage = application
        .storage
        .clone()
        .expect("generic instance-field application has canonical storage identity");
    let AttributeStorageId::Field(field) = &storage else {
        panic!("generic representation fixture must identify a FieldId, got {storage:?}");
    };
    assert_eq!(field.owner.name.as_ref(), "Vault");
    assert_eq!(field.name.as_ref(), "_count");
    assert_eq!(field.side, telos_semantic::identity::DispatchSide::Instance);
    assert!(matches!(
        &application.id.owner,
        AttributeOwnerId::Field(owner) if owner == field
    ));
    let field_info = snapshot
        .field_signatures
        .get(field)
        .expect("canonical signature for generic represented instance field");
    let logical_type = field_info.declared_type.canonical_type().expect("checked logical field type");

    let layout = application
        .protocols
        .iter()
        .find(|protocol| protocol.protocol == PrivilegedProtocol::Layout)
        .expect("admitted generic layout protocol");
    assert_eq!(layout.view.kind, telos_semantic::attribute_staging::TargetViewKind::Storage);
    let hook = application
        .hooks
        .iter()
        .find(|hook| hook.protocol == PrivilegedProtocol::Layout)
        .expect("executed generic layout hook");
    let HookOutcome::Completed(effects) = &hook.outcome else {
        panic!("generic layout hook did not complete: {hook:#?}");
    };
    let [StagedHookEffect::Represent { evidence, .. }] = effects.as_ref() else {
        panic!("generic layout hook did not stage exactly one representation effect: {effects:#?}");
    };

    let physical_type = attribute_storage_physical_type(evidence, snapshot).expect("checked Physical binding and initialize result agree");
    assert_eq!(
        snapshot.store().format_type(physical_type),
        "String",
        "checked Physical binding specializes to String"
    );
    assert_ne!(physical_type, logical_type, "fixture must distinguish logical Int from physical String");

    let attribute_roots = attribute_data_construction_type_roots(&module, snapshot).expect("attribute runtime-root census");
    assert!(
        attribute_roots.contains(&physical_type),
        "checked Physical type {} must be rooted for this module; roots: {attribute_roots:?}",
        snapshot.store().format_type(physical_type),
    );

    let runtime_data_roots = fixture_runtime_data_roots(&module, snapshot).expect("test runtime Data roots");
    let runtime_source_roots = fixture_runtime_source_roots(
        &module,
        snapshot,
        analyzed.sources.get(&module).expect("entry source is retained").program.as_ref(),
    );
    let call_environments = BTreeMap::<super::CallEnvironmentSite, Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let conditional_call_environments =
        BTreeMap::<(super::CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<crate::typing::RuntimeCallEnvironmentRecipe>>::new();
    let lowering = project_module_lowering_with_source(
        &module,
        snapshot,
        &analyzed.project_universe,
        &runtime_source_roots,
        &runtime_data_roots,
        &call_environments,
        &conditional_call_environments,
        analyzed.sources.get(&module).map(|source| source.program.as_ref()),
    )
    .expect("semantic lowering projection for generic concrete owner");

    let projected = lowering
        .attribute_representations
        .get(&storage)
        .expect("lowering retains the represented generic instance FieldId");
    assert_eq!(projected.storage, storage);
    let physical_runtime_root = runtime_data_roots
        .get(&physical_type)
        .copied()
        .expect("checked String Physical type has the runtime root supplied to projection");
    assert_eq!(
        projected.physical_type,
        runtime_type_recipe_for(snapshot.store(), physical_type, physical_runtime_root),
        "projected Physical recipe must retain the checked String type and its root for the concrete owner specialization",
    );
}

#[test]
fn represented_generic_physical_type_template_root_survives_projection() {
    let (_project_dir, analyzed) = analyze_representation_source(GENERIC_PHYSICAL_INSTANCE_FIELD_REPRESENTATION_SOURCE);
    let module = analyzed.entry.clone();
    let snapshot = analyzed.semantic.as_ref();
    let entry_errors = snapshot
        .diagnostics
        .get(&module)
        .map(|diagnostics| {
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(entry_errors.is_empty(), "generic Physical fixture source errors: {entry_errors:#?}");

    let applications = snapshot
        .privileged_attributes
        .values()
        .filter(|application| application.id.module() == &module)
        .collect::<Vec<_>>();
    let [application] = applications.as_slice() else {
        panic!("generic Physical fixture should produce one privileged instance-field application");
    };
    assert!(application.is_admitted(), "generic Physical application was not admitted: {application:#?}");

    let storage = application
        .storage
        .clone()
        .expect("generic Physical application has canonical storage identity");
    let AttributeStorageId::Field(field) = &storage else {
        panic!("generic Physical fixture must identify a FieldId, got {storage:?}");
    };
    assert_eq!(field.owner.name.as_ref(), "Vault");
    assert_eq!(field.name.as_ref(), "_value");
    assert_eq!(field.side, telos_semantic::identity::DispatchSide::Instance);
    assert!(matches!(
        &application.id.owner,
        AttributeOwnerId::Field(owner) if owner == field
    ));
    let field_info = snapshot.field_signatures.get(field).expect("canonical signature for generic represented field");
    let logical_type = field_info.declared_type.canonical_type().expect("checked generic logical field type");

    let layout = application
        .protocols
        .iter()
        .find(|protocol| protocol.protocol == PrivilegedProtocol::Layout)
        .expect("admitted generic layout protocol");
    assert_eq!(layout.view.kind, telos_semantic::attribute_staging::TargetViewKind::Storage);
    let hook = application
        .hooks
        .iter()
        .find(|hook| hook.protocol == PrivilegedProtocol::Layout)
        .expect("executed generic layout hook");
    let HookOutcome::Completed(effects) = &hook.outcome else {
        panic!("generic layout hook did not complete: {hook:#?}");
    };
    let [StagedHookEffect::Represent { evidence, .. }] = effects.as_ref() else {
        panic!("generic layout hook did not stage exactly one representation effect: {effects:#?}");
    };

    let physical_type = attribute_storage_physical_type(evidence, snapshot).expect("checked generic Physical and initialize result agree");
    let (physical_declaration, physical_arguments) = snapshot
        .store()
        .applied_nominal_parts(physical_type)
        .expect("generic Physical is an applied nominal List type");
    assert_eq!(physical_declaration.name.as_ref(), "List");
    let parameter = |ty| match snapshot.store().get(ty) {
        telos_semantic::types::store::TypeData::Parameter(id) => Some(snapshot.store().type_parameter(*id)),
        _ => None,
    };
    assert_eq!(
        physical_arguments.as_slice(),
        &[logical_type],
        "checked List<T> Physical retains the field's generic T; physical parameter: {:?}; logical parameter: {:?}; evidence: {evidence:#?}",
        physical_arguments.first().and_then(|ty| parameter(*ty)),
        parameter(logical_type),
    );
    assert_ne!(physical_type, logical_type, "fixture must distinguish logical T from physical List<T>");

    let attribute_roots = attribute_data_construction_type_roots(&module, snapshot).expect("attribute runtime-root census");
    assert!(
        attribute_roots.contains(&physical_type),
        "checked generic Physical type {} must be rooted for this module; roots: {attribute_roots:?}",
        snapshot.store().format_type(physical_type),
    );

    // Projection preserves the generic root template; per-Vault<Int> substitution belongs to a later runtime specialization gate.
    let projected_recipe = project_checked_physical_type_recipe(&analyzed, &module, &storage, physical_type);
    assert!(
        matches!(projected_recipe, RuntimeTypeRecipe::Template(_)),
        "generic Physical recipe should retain a template root until specialization mapping is available: {projected_recipe:?}",
    );
}
