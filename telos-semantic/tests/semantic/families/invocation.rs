use std::sync::Arc;

use crate::semantic::support::WorkspaceFixture;
use std::collections::BTreeMap;
use telos_common::selector::{SelectorKind, SelectorSlot};
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::InterfaceBuilder;
use telos_modules::linker::ModuleLinker;
use telos_modules::source::ModuleKind;
use telos_semantic::analyze_single_module;
use telos_semantic::checker::{AssociatedResolutionKind, CallableReferenceResolutionKind, FamilyApplicationResolution, FamilyApplicationSelection};
use telos_semantic::db::QueryKey;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, InvocationTargetId};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::types::denotation::SemanticDenotation;
use telos_semantic::types::store::TypeData;
use telos_semantic::workspace::SemanticWorkspaceInput;

#[test]
fn restricted_family_closed_projection_remains_activatable() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
from universe.callable.family import Family
protocol IntegerTransfer {
  transfer(_ value: Int) -> Int
}
class Channel {
  init Self() {}
  transfer(_ value: Int) -> Int { value + 1 }
  transfer(_ value: String, limit: Int) -> String { value }
}
let channel = Channel()
let broad = &channel.transfer(...)
let restricted = broad.restrict<IntegerTransfer>()
let result: Int = restricted(42)
"#,
        )
        .entry("main")
        .analyze();
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn associated_equality_generic_family_routes_forward_caller_evidence() {
    let client_source = r#"
from .facade import snapshot
from .helpers import Iterate
from .helpers import Floats, Helpers
import .helpers as helpers
class Client {
  Self.run<I>(_ input: I) -> Float where I |= Iterate<Item = Float> {
    let local = snapshot
    let a = local(input)
    let b = (helpers.snapshot)(input)
    let c = snapshot(input)
    c
  }
}
let concrete = Floats()
let direct = Helpers.snapshot(concrete)
let localFamily = &Helpers.snapshot(_)
let localResult = localFamily(concrete)
let importedResult = snapshot(concrete)
"#;
    let fixture = WorkspaceFixture::new()
        .module(
            "helpers",
            r#"
trait Iterate { type Item }
class Helpers {
  Self.snapshot<J>(_ value: J) -> Float where J |= Iterate<Item = Float> { 0.0 }
  Self.local<I>(_ input: I) -> Float where I |= Iterate<Item = Float> {
    let family = &Helpers.snapshot(_)
    let values = family(input)
    values
  }
}
let snapshot = &Helpers.snapshot(_)
class Floats { init Self() {} }
impl Iterate for Floats { type Item = Float }
export snapshot, Iterate, Floats, Helpers
"#,
        )
        .module("facade", "from .helpers import snapshot\nexport snapshot\n")
        .module("client", client_source)
        .entry("client")
        .analyze();
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let client_calls = fixture
        .analysis
        .snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.owner.module() == fixture.module("client"));
    let mut checked = 0;
    for (_, analysis) in client_calls {
        for expression in analysis.expressions.values() {
            let text = &client_source[expression.range.start..expression.range.end];
            if ["local(input)", "(helpers.snapshot)(input)", "snapshot(input)"].contains(&text) {
                let specialization = expression
                    .call_specialization
                    .as_ref()
                    .unwrap_or_else(|| panic!("missing specialization on {text}"));
                assert_eq!(specialization.bindings.len(), 1);
                assert!(matches!(
                    specialization.conformances[0].source,
                    telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { .. }
                ));
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 3);
}

#[test]
fn exported_generic_identity_family_keeps_its_binder() {
    let fixture = WorkspaceFixture::new()
        .module(
            "helpers",
            r#"
class Helpers { Self.identity<T>(_ value: T) -> T { value } }
let identity = &Helpers.identity(_)
export identity
"#,
        )
        .module("facade", "from .helpers import identity\nexport identity\n")
        .module(
            "client",
            r#"
from .facade import identity
import .helpers as helpers
class Client {
  Self.run<U>(_ input: U) -> U {
    let local = identity
    let a = local(input)
    let b = (helpers.identity)(input)
    a
  }
}
let concrete = identity(1)
"#,
        )
        .entry("client")
        .analyze();
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn enum_singleton_resolution_survives_package_root_reexport() {
    let source = "from .package import UUIDVersion\nlet wrapped: Option<UUIDVersion> = Some(UUIDVersion::Random)\nif not (wrapped === Some(UUIDVersion::Random)) { throw Error(\"singleton mismatch\") }\n";
    let fixture = WorkspaceFixture::new()
        .module("metadata", "data UUIDVersion { TimeBased Random }\nexport UUIDVersion\n")
        .module("package", "from .metadata import UUIDVersion\nexport UUIDVersion\n")
        .module("client", source)
        .entry("client")
        .analyze();

    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");

    let client_main = CallableId::new(
        DeclarationId::new(fixture.module("client").clone(), "<main>".into()),
        telos_common::selector::Selector::getter("<main>").expect("main selector"),
        DispatchSide::Instance,
    );
    let client = fixture.analysis.snapshot.callable_analyses.get(&client_main).expect("client analysis");
    let expressions = client
        .expressions
        .values()
        .filter(|expression| source.get(expression.range.start..expression.range.end) == Some("UUIDVersion::Random"))
        .collect::<Vec<_>>();
    assert_eq!(
        expressions.len(),
        2,
        "all singleton lookup expressions must be analyzed; all expressions={:?}; associated={:?}",
        client
            .expressions
            .values()
            .map(|expression| (expression.id, expression.range, source.get(expression.range.start..expression.range.end)))
            .collect::<Vec<_>>(),
        client.associated_resolutions.iter().collect::<Vec<_>>()
    );
    for expression in expressions {
        let resolution = client.associated_resolutions.get(&expression.id).expect("associated singleton resolution");
        let AssociatedResolutionKind::ExactValue {
            member: telos_semantic::AssociatedMemberId::Variant(variant),
            ..
        } = &resolution.kind
        else {
            panic!("expected exact enum singleton resolution, got {:?}", resolution.kind);
        };
        assert_eq!(variant.owner, fixture.decl("metadata", "UUIDVersion"));
        assert_eq!(variant.selector, telos_common::selector::Selector::getter("Random").expect("variant selector"));
    }
}

#[test]
fn module_value_exports_preserve_family_type_for_selective_and_qualified_calls() {
    let fixture = WorkspaceFixture::new()
        .module(
            "math",
            r#"
class Kernel {
  Self.sqrt(_ value: Int) -> Int { value }
}
let sqrt = &Kernel.sqrt(_)
export sqrt
"#,
        )
        .module(
            "facade",
            r#"
from .math import sqrt as square_root
export square_root
"#,
        )
        .module(
            "client",
            r#"
from .facade import square_root as root
import .facade as math
let selective_ok = root(1)
let qualified_ok = (math.square_root)(1)
let selective_wrong = root("wrong")
let qualified_wrong = (math.square_root)("wrong")

class Nested {
  Self.selective_wrong() -> Dynamic { root("wrong") }
  Self.qualified_wrong() -> Dynamic { (math.square_root)("wrong") }
}
"#,
        )
        .entry("client")
        .analyze();

    let math_symbol = telos_modules::linker::SymbolId {
        module: fixture.module("math").clone(),
        name: "sqrt".into(),
    };
    let math_fact = fixture
        .analysis
        .snapshot
        .module_static_binding(&math_symbol)
        .expect("canonical exported math binding");
    let math_type = math_fact.state.current.ty().expect("exported Family type");
    let store = &fixture.analysis.snapshot.store;
    let fragment = telos_semantic::types::family::bound_family_fragment(store, math_type).expect("exported canonical Family<P>");
    let TypeData::Surface(row_id) = store.get(fragment) else {
        panic!("expected selector-keyed protocol fragment");
    };
    let row = store.surface_row(*row_id);
    assert_eq!(row.entries.len(), 1);
    assert_eq!(row.entries[0].selector.encode(), "sqrt(_)");

    let client_main = CallableId::new(
        DeclarationId::new(fixture.module("client").clone(), "<main>".into()),
        telos_common::selector::Selector::getter("<main>").expect("main selector"),
        DispatchSide::Instance,
    );
    let client = fixture.analysis.snapshot.callable_analyses.get(&client_main).expect("client analysis");
    let imported = client
        .bindings
        .values()
        .find(|binding| binding.name == "root")
        .expect("selective import binding");
    let imported_type = imported.current.ty().expect("imported Family type");
    assert_eq!(
        telos_semantic::types::family::bound_family_fragment(store, imported_type),
        Some(fragment),
        "reexports must preserve the canonical selector-keyed fragment"
    );

    let argument_mismatches = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::ArgumentMismatch)
        .count();
    assert_eq!(
        argument_mismatches, 4,
        "selective and qualified calls in top-level and member bodies must use the Family callable contract"
    );
}

#[test]
fn qualified_module_value_dependencies_follow_reads_not_import_seeding_or_shadowed_names() {
    let math = incremental_module_id("math");
    let client = incremental_module_id("client");
    let client_source = r#"
import .math as math
from .math import value as imported_value
class Client {
  Self.used() -> Int { math.value }
  Self.unused() -> Int { 1 }
  Self.shadowed() -> Unit { let math = 2; math }
  Self.selective() -> Int { imported_value }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let publication = session
        .update(module_value_input(&math, "let value = 1\nexport value\n", &client, client_source, 1))
        .expect("semantic test update should succeed");

    let has_dependency = |owner: &str, dependency: QueryKey| {
        let callable = CallableId::new(
            DeclarationId::new(client.clone(), "Client".into()),
            telos_common::selector::Selector::method(owner, []).expect("method selector"),
            DispatchSide::Class,
        );
        session
            .db()
            .index()
            .dependencies_of(&QueryKey::CallableBody(callable))
            .is_some_and(|dependencies| dependencies.iter().any(|edge| edge.dependency == dependency))
    };

    assert!(has_dependency("used", QueryKey::ModuleStaticBindings(math.clone())));
    assert!(
        !has_dependency("used", QueryKey::ModuleStaticBindingCatalog(math.clone())),
        "exact qualified routes must not depend on unrelated catalog entries"
    );
    assert!(has_dependency("used", QueryKey::PublicExport(math.clone(), "value".into())));
    for owner in ["unused", "shadowed"] {
        assert!(
            !has_dependency(owner, QueryKey::ModuleStaticBindings(math.clone())),
            "{owner} must not depend on the imported module value index"
        );
        assert!(
            !has_dependency(owner, QueryKey::ModuleStaticBindingCatalog(math.clone())),
            "{owner} must not depend on module exports when the import is unused or shadowed"
        );
    }

    let selective = CallableId::new(
        DeclarationId::new(client.clone(), "Client".into()),
        telos_common::selector::Selector::method("selective", []).expect("method selector"),
        DispatchSide::Class,
    );
    let analysis = publication.snapshot.callable_analyses.get(&selective).expect("selective import body analysis");
    let imported_symbol = telos_modules::linker::SymbolId {
        module: math,
        name: "value".into(),
    };
    let imported_binding = analysis
        .binding_origins
        .iter()
        .find_map(|(binding, origin)| match origin {
            telos_semantic::checker::analysis::CallableBindingOrigin::ModuleValue { symbol, import: Some(_) } if symbol == &imported_symbol => Some(*binding),
            _ => None,
        })
        .expect("selective alias retains its canonical remote symbol and import slot");
    assert!(
        publication
            .snapshot
            .source_index
            .source_site_for_binding(&selective, imported_binding)
            .is_none()
    );
    let read = analysis
        .expressions
        .values()
        .find(|expression| expression.binding_read == Some(imported_binding))
        .expect("read retains the imported body's binding handle");
    assert_eq!(client_source.get(read.range.start..read.range.end), Some("imported_value"));
}

#[test]
fn missing_qualified_module_value_export_invalidates_when_export_is_added() {
    let math = incremental_module_id("math");
    let client = incremental_module_id("client");
    let client_source = "import .math as math\nclass Client { Self.read() -> Int { math.value } }\n";
    let read = CallableId::new(
        DeclarationId::new(client.clone(), "Client".into()),
        telos_common::selector::Selector::method("read", []).expect("read selector"),
        DispatchSide::Class,
    );
    let body_key = QueryKey::CallableBody(read.clone());
    let mut session = SemanticWorkspaceSession::new();
    let missing = session
        .update(module_value_input(&math, "let other = 1\nexport other\n", &client, client_source, 1))
        .expect("initial semantic update should succeed");
    let missing_body = missing.snapshot.callable_analyses.get(&read).expect("read body with missing export");
    let missing_value = missing_body
        .expressions
        .values()
        .find(|expression| client_source.get(expression.range.start..expression.range.end) == Some("math.value"))
        .expect("qualified missing export expression");
    assert!(missing_value.knowledge.is_unknown());
    assert!(session.db().index().dependencies_of(&body_key).is_some_and(|dependencies| {
        dependencies
            .iter()
            .any(|edge| edge.dependency == QueryKey::PublicExport(math.clone(), "value".into()))
    }));

    let added = session
        .update(module_value_input(&math, "let value = 1\nexport value\n", &client, client_source, 2))
        .expect("export addition update should succeed");
    assert!(
        added.stats.callable_bodies_recomputed > 0,
        "adding the previously missing export must refresh its reader"
    );
    assert_eq!(
        session.db().query_state(&body_key).and_then(|state| state.revision()),
        Some(added.snapshot.id.revision()),
        "the negative export dependency must revalidate the original reader",
    );
}

#[test]
fn module_callable_value_imports_and_qualified_methods_remain_distinct() {
    let client_source = r#"
import .provider as api
from .provider import transform, value
let unresolved = transform(1)
let invalid = value(1)
let implicit_closure = api.transform(1)
let implicit_integer = api.value(1)
"#;
    let fixture = WorkspaceFixture::new()
        .module(
            "provider",
            r#"
let mut transform = |x| { x * 2 }
let value = 1
export transform, value
"#,
        )
        .module("client", client_source)
        .entry("client")
        .analyze();

    let transform_symbol = telos_modules::linker::SymbolId {
        module: fixture.module("provider").clone(),
        name: "transform".into(),
    };
    let transform_fact = fixture
        .analysis
        .snapshot
        .module_static_binding(&transform_symbol)
        .expect("canonical exported closure binding");
    assert_eq!(transform_fact.symbol, transform_symbol);
    assert_eq!(transform_fact.phase, telos_semantic::module_bindings::ModuleBindingPhase::Runtime);
    assert!(
        transform_fact.state.current.is_unknown(),
        "an unannotated exported closure has no complete canonical callable type: {:?}",
        transform_fact.state.current
    );
    assert!(transform_fact.state.current.ty().is_none());

    let value_symbol = telos_modules::linker::SymbolId {
        module: fixture.module("provider").clone(),
        name: "value".into(),
    };
    let value_fact = fixture
        .analysis
        .snapshot
        .module_static_binding(&value_symbol)
        .expect("canonical exported integer binding");
    assert!(
        value_fact.state.current.is_known(),
        "integer export should have a canonical type: {value_fact:#?}"
    );
    let value_type = value_fact.state.current.ty().expect("known integer type");
    assert!(
        !matches!(fixture.analysis.snapshot.store.get(value_type), TypeData::Callable(_) | TypeData::Family(_)),
        "integer export must be known and non-callable"
    );

    let client_main = CallableId::new(
        DeclarationId::new(fixture.module("client").clone(), "<main>".into()),
        telos_common::selector::Selector::getter("<main>").expect("main selector"),
        DispatchSide::Instance,
    );
    let client = fixture.analysis.snapshot.callable_analyses.get(&client_main).expect("client analysis");
    let expression_for = |source_text: &str| {
        client
            .expressions
            .values()
            .find(|expression| client_source.get(expression.range.start..expression.range.end) == Some(source_text))
            .unwrap_or_else(|| panic!("missing expression {source_text}"))
    };
    let unresolved_call = expression_for("transform(1)");
    assert!(
        unresolved_call.knowledge.is_unknown(),
        "unknown exported call must remain unresolved: {unresolved_call:#?}"
    );
    assert!(matches!(unresolved_call.status, telos_semantic::checker::analysis::AnalysisStatus::Ready));

    let known_noncallable_call = expression_for("value(1)");
    assert!(
        known_noncallable_call.status.is_invalid(),
        "known non-callable export must remain an error: {known_noncallable_call:#?}"
    );

    let not_callable = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::NotCallable)
        .collect::<Vec<_>>();
    assert_eq!(not_callable.len(), 1, "only the known integer export should be rejected: {not_callable:#?}");
    assert_eq!(
        client_source.get(not_callable[0].primary_range.start..not_callable[0].primary_range.end),
        Some("value(1)")
    );

    let implicit_getter_calls = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::CallShapeMismatch)
        .filter_map(|diagnostic| client_source.get(diagnostic.primary_range.start..diagnostic.primary_range.end))
        .collect::<Vec<_>>();
    assert!(implicit_getter_calls.contains(&"api.transform(1)"), "{implicit_getter_calls:?}");
    assert!(implicit_getter_calls.contains(&"api.value(1)"), "{implicit_getter_calls:?}");
}

#[test]
fn imported_family_member_body_revalidates_when_exported_contract_changes() {
    let math_source_v1 = r#"
class Kernel {
  Self.sqrt(_ value: Int) -> Int { value }
}
let sqrt = &Kernel.sqrt(_)
export sqrt
"#;
    let math_source_v2 = r#"
class Kernel {
  Self.sqrt(_ value: String) -> String { value }
}
let sqrt = &Kernel.sqrt(_)
export sqrt
"#;
    let client_source = r#"
from .math import sqrt as root
class Client {
  Self.run() -> Dynamic { root("wrong") }
}
"#;
    let math = incremental_module_id("math");
    let client = incremental_module_id("client");
    let mut session = SemanticWorkspaceSession::new();

    let first = session
        .update(module_value_input(&math, math_source_v1, &client, client_source, 1))
        .expect("semantic test update should succeed");
    let body = CallableId::new(
        DeclarationId::new(client.clone(), "Client".into()),
        telos_common::selector::Selector::method("run", []).expect("run selector"),
        DispatchSide::Class,
    );
    let body_key = QueryKey::CallableBody(body);
    assert_eq!(
        first
            .snapshot
            .all_diagnostics()
            .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::ArgumentMismatch)
            .count(),
        1,
        "Int Family contract rejects the string argument in the member body"
    );
    assert!(
        session
            .db()
            .index()
            .dependencies_of(&body_key)
            .is_some_and(|dependencies| { dependencies.iter().any(|edge| edge.dependency == QueryKey::ModuleStaticBindings(math.clone())) })
    );
    let first_revision = first.snapshot.id.revision();

    let second = session
        .update(module_value_input(&math, math_source_v2, &client, client_source, 2))
        .expect("semantic test update should succeed");
    let second_revision = second.snapshot.id.revision();
    assert_ne!(first_revision, second_revision);
    assert_eq!(
        second
            .snapshot
            .all_diagnostics()
            .filter(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::ArgumentMismatch)
            .count(),
        0,
        "the changed String Family contract accepts the same member-body call"
    );
    assert_eq!(session.db().query_state(&body_key).and_then(|state| state.revision()), Some(second_revision));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_result = cold
        .update(module_value_input(&math, math_source_v2, &client, client_source, 2))
        .expect("semantic test update should succeed");
    assert_eq!(
        second.snapshot.diagnostics, cold_result.snapshot.diagnostics,
        "incremental and cold diagnostics agree"
    );
}

fn incremental_module_id(name: &str) -> ModuleId {
    let project = ResolvedProjectId::from_raw(93);
    let path = ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("module name")]);
    ModuleId::resolved(project, path)
}

fn module_value_input(math: &ModuleId, math_source: &str, client: &ModuleId, client_source: &str, generation: u64) -> SemanticWorkspaceInput {
    let sources = [(math.clone(), math_source), (client.clone(), client_source)]
        .into_iter()
        .map(|(module, source)| {
            let parsed = telos_ast::parse(source, 0);
            assert!(parsed.errors.is_empty(), "fixture parse errors: {:#?}", parsed.errors);
            let program = Arc::new(parsed.program);
            let interface = InterfaceBuilder::build(module.clone(), ModuleKind::Module, &program).expect("module interface");
            (
                module.clone(),
                Arc::new(ParsedModuleUnit::new(module, ModuleKind::Module, None, Arc::from(source), program)),
                interface,
            )
        })
        .collect::<Vec<_>>();
    let interfaces = sources.iter().map(|(module, _, interface)| (module.clone(), interface.clone())).collect();
    let source_units = sources.into_iter().map(|(module, unit, _)| (module, unit)).collect();
    let resolved = BTreeMap::from([
        ((client.clone(), ".math".to_owned()), math.clone()),
        ((client.clone(), "math".to_owned()), math.clone()),
    ]);
    let linked = Arc::new(
        ModuleLinker::new(Arc::new(telos_modules::project::ProjectUniverse::new()), interfaces)
            .link_component_interfaces_tolerant(client.clone(), &resolved)
            .program,
    );
    SemanticWorkspaceInput::new(linked, source_units, generation)
}
#[test]
fn immediate_family_call_publishes_static_application_resolution() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}

class Probe {
  Self.run() -> Weird { (&Weird::Marker...)(1) }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    let probe = DeclarationId::new(module, "Probe".into());
    let resolution = find_application(&analysis, &source, &probe, "run", "(&Weird::Marker...)(1)");

    let FamilyApplicationSelection::Static { operation, target, .. } = &resolution.selection else {
        panic!("expected static family application, got {:?}", resolution.selection);
    };
    assert_eq!(operation.kind, SelectorKind::Method);
    assert_eq!(operation.slots.as_ref(), [SelectorSlot::Positional]);
    assert!(matches!(target, Some(InvocationTargetId::VariantConstructor(_))));
}

#[test]
fn stored_family_call_publishes_static_application_resolution() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}

class Probe {
  Self.run() -> Weird {
    let make = &Weird::Marker...;
    make(1)
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    let probe = DeclarationId::new(module, "Probe".into());
    let resolution = find_application(&analysis, &source, &probe, "run", "make(1)");

    let FamilyApplicationSelection::Static { operation, target, .. } = &resolution.selection else {
        panic!("expected static family application, got {:?}", resolution.selection);
    };
    assert_eq!(operation.kind, SelectorKind::Method);
    assert_eq!(operation.slots.as_ref(), [SelectorSlot::Positional]);
    assert!(matches!(target, Some(InvocationTargetId::VariantConstructor(_))));
}

#[test]
fn stored_family_dynamic_pack_publishes_frozen_candidates() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}

class Probe {
  Self.run() -> Weird {
    let make = &Weird::Marker...;
    let args = [1];
    make(*args)
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    let probe = DeclarationId::new(module, "Probe".into());
    let resolution = find_application(&analysis, &source, &probe, "run", "make(*args)");

    let FamilyApplicationSelection::Dynamic { candidates, .. } = &resolution.selection else {
        panic!("expected dynamic family application, got {:?}", resolution.selection);
    };
    assert_eq!(candidates.len(), 2);
    assert!(candidates.iter().all(|candidate| candidate.operation.kind == SelectorKind::Method));
    assert!(candidates.iter().all(|candidate| candidate.target.is_some()));
    assert!(candidates[0].operation.slots.is_empty());
    assert_eq!(candidates[1].operation.slots.as_ref(), [SelectorSlot::Positional]);
    assert!(matches!(
        &candidates[0].target,
        Some(InvocationTargetId::VariantConstructor(constructor)) if constructor.variant.selector.slots.is_empty()
    ));
    assert!(matches!(
        &candidates[1].target,
        Some(InvocationTargetId::VariantConstructor(constructor))
            if constructor.variant.selector.slots.as_ref() == [SelectorSlot::Positional]
    ));
}

#[test]
fn generic_family_failure_does_not_publish_fallback_result() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Box<T> {
  convert<U>() -> U { 42 }
}

class Probe {
  Self.run(_ box: Box<Int>) -> Unit {
    let family = &box.convert...;
    let value = family()
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    let probe = DeclarationId::new(module, "Probe".into());
    let callable_id = CallableId::new(
        probe,
        telos_common::selector::Selector::method("run", [SelectorSlot::Positional]).expect("callable selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&callable_id).expect("callable analysis");
    let family_capture = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("&box.convert..."))
        .expect("generic family capture expression");
    assert!(
        family_capture.knowledge.is_known(),
        "generic family capture must retain a callable family, got {:?}",
        family_capture.knowledge
    );

    let expression = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("family()"))
        .expect("family application expression");

    assert!(
        expression.knowledge.ty().is_none(),
        "expected failed generic application, got {:?}",
        expression.knowledge
    );
    assert!(
        !callable.family_applications.contains_key(&expression.id),
        "failed generic application must not publish fallback family result: {:?}",
        callable.family_applications.get(&expression.id)
    );
}

#[test]
fn generic_behavioral_family_recovers_canonical_signature_for_expected_result() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Box<T> {
  convert<U>() -> U { 42 }
}

class Probe {
  Self.run(_ box: Box<Int>) -> Unit {
    let family = &box.convert...;
    let value: Int = family();
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    let probe = DeclarationId::new(module, "Probe".into());
    let callable_id = CallableId::new(
        probe,
        telos_common::selector::Selector::method("run", [SelectorSlot::Positional]).expect("callable selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&callable_id).expect("callable analysis");
    let expression = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("family()"))
        .expect("family application expression");
    let result_type = expression.knowledge.ty().expect("expected generic family result");
    assert_eq!(analysis.snapshot.store.format_type(result_type), "Int");
}

#[test]
fn generic_associated_variant_family_recovers_constructor_signature() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Option<T> {
  Some(_ value: T) -> Option<T>
}

class Probe {
  Self.run() -> Unit {
    let family = &Option<Int>::Some...;
    let value = family(1);
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    let probe = DeclarationId::new(module, "Probe".into());
    let callable_id = CallableId::new(
        probe,
        telos_common::selector::Selector::method("run", []).expect("callable selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&callable_id).expect("callable analysis");
    let expression = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("family(1)"))
        .expect("family application expression");
    let result_type = expression.knowledge.ty().expect("associated family result");
    assert!(matches!(
        analysis.snapshot.store.get(result_type),
        telos_semantic::types::store::TypeData::ExactCase { .. }
    ));

    let resolution = callable.family_applications.get(&expression.id).expect("family application resolution");
    let FamilyApplicationSelection::Static { target, .. } = &resolution.selection else {
        panic!("expected static family application, got {:?}", resolution.selection);
    };
    assert!(matches!(target, Some(InvocationTargetId::VariantConstructor(_))));
}

#[test]
fn family_wrong_shape_reports_associated_call_shape() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Weird {
  Marker(_ value: Int)
}

class Probe {
  Self.run() -> Dynamic { Weird::Marker(1, 2) }
}
"#,
    );
    let analysis = analyze_source(module, source);
    assert!(
        analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::AssociatedCallShapeMissing)
    );
}

#[test]
fn behavioral_family_acquisition_rejects_missing_and_inaccessible_exact_operations() {
    for (reference, diagnostic) in [
        ("&service.secret", telos_semantic::diagnostic::DiagnosticCode::MemberInaccessible),
        ("&service.absent", telos_semantic::diagnostic::DiagnosticCode::AssociatedMemberMissing),
    ] {
        let source = format!(
            r#"
class Service {{
  private secret -> Int = 42
}}
class Probe {{
  Self.run(_ service: Service) -> Unit {{
    let captured = {reference}
  }}
}}
"#
        );
        let analysis = analyze_source(ModuleId::universe_root(), Arc::from(source));
        assert!(
            analysis
                .snapshot
                .diagnostics
                .values()
                .flat_map(|entries| entries.iter())
                .any(|entry| entry.code == diagnostic),
            "{reference}: {:?}",
            analysis.snapshot.diagnostics
        );
    }
}

#[test]
fn behavioral_pattern_family_inventory_excludes_inaccessible_members() {
    let source: Arc<str> = Arc::from(
        r#"
class Service {
  private select -> Int = 42
  select(_ value: Int) -> Int = value
}
class Probe {
  Self.run(_ service: Service) -> Unit {
    let captured = &service.select...
  }
}
"#,
    );
    let module = ModuleId::universe_root();
    let analysis = analyze_source(module.clone(), source.clone());
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);
    let run = CallableId::new(
        DeclarationId::new(module, "Probe".into()),
        telos_common::selector::Selector::method("run", [SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&run).unwrap();
    let capture = callable
        .expressions
        .values()
        .find(|expr| source.get(expr.range.start..expr.range.end) == Some("&service.select..."))
        .unwrap();
    let resolution = callable.callable_reference_resolutions.get(&capture.id).unwrap();
    let CallableReferenceResolutionKind::BoundFamily { members, .. } = &resolution.kind else {
        panic!("expected behavioral Family acquisition");
    };
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].operation.kind, SelectorKind::Method);
}

#[test]
fn behavioral_pattern_family_inventory_matches_kind_and_slots() {
    let source: Arc<str> = Arc::from(
        r#"
class Service {
  select -> Int = 0
  select() -> Int = 1
  select(_ value: Int) -> Int = value
  select(label value: Int) -> Int = value
}
class Probe {
  Self.run(_ service: Service) -> Unit {
    let captured = &service.select(_, ...)
  }
}
"#,
    );
    let module = ModuleId::universe_root();
    let analysis = analyze_source(module.clone(), source.clone());
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);
    let run = CallableId::new(
        DeclarationId::new(module, "Probe".into()),
        telos_common::selector::Selector::method("run", [SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&run).unwrap();
    let capture = callable
        .expressions
        .values()
        .find(|expr| source.get(expr.range.start..expr.range.end) == Some("&service.select(_, ...)"))
        .unwrap();
    let resolution = callable.callable_reference_resolutions.get(&capture.id).unwrap();
    let CallableReferenceResolutionKind::BoundFamily { members, .. } = &resolution.kind else {
        panic!("expected behavioral Family acquisition");
    };
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].operation.kind, SelectorKind::Method);
    assert_eq!(members[0].operation.slots.as_ref(), &[SelectorSlot::Positional]);
}

#[test]
fn behavioral_family_source_preserves_pattern_storage_and_dispatch_side() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Service {
  Self.make(_ value: Int) -> Int { value }

  take(_ value: Int) -> Int { value }
}

class Probe {
  Self.run(_ service: Service) -> Unit {
    let instance = &service.take...;
    let class_side = &Service.make...;
    let instance_result = instance(1)
    let class_result = class_side(1)
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);
    let probe = DeclarationId::new(module, "Probe".into());
    let run_id = CallableId::new(
        probe,
        telos_common::selector::Selector::method("run", [SelectorSlot::Positional]).expect("run selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&run_id).expect("run analysis");

    let capture_for = |text: &str| {
        callable
            .expressions
            .values()
            .find(|expression| source.get(expression.range.start..expression.range.end) == Some(text))
            .unwrap_or_else(|| panic!("missing family capture {text}"))
    };
    for (text, expected_side) in [("&service.take...", DispatchSide::Instance), ("&Service.make...", DispatchSide::Class)] {
        let capture = capture_for(text);
        let resolution = callable.callable_reference_resolutions.get(&capture.id).expect("family resolution");
        let CallableReferenceResolutionKind::BoundFamily { members, .. } = &resolution.kind else {
            panic!("expected behavioral family resolution for {text}, got {:?}", resolution.kind);
        };
        assert_eq!(members.len(), 1, "one exact source method should populate one family member");
        assert!(matches!(&members[0].target, InvocationTargetId::Behavioral(callable) if callable.side == expected_side));
    }

    for (text, expected_side) in [("instance(1)", DispatchSide::Instance), ("class_side(1)", DispatchSide::Class)] {
        let application = callable
            .expressions
            .values()
            .find(|expression| source.get(expression.range.start..expression.range.end) == Some(text))
            .expect("family application expression");
        let resolution = callable.family_applications.get(&application.id).expect("family application resolution");
        let FamilyApplicationSelection::Static { target, .. } = &resolution.selection else {
            panic!("expected static family invocation for {text}, got {:?}", resolution.selection);
        };
        assert!(matches!(target, Some(InvocationTargetId::Behavioral(callable)) if callable.side == expected_side));
    }
}

#[test]
fn structurally_equal_behavioral_families_retain_distinct_denotations_and_targets() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Left {
  Self.make(_ value: Int) -> Int { value }
}
class Right {
  Self.make(_ value: Int) -> Int { value }
}
class Probe {
  Self.run() -> Unit {
    let left = &Left.make...;
    let right = &Right.make...;
  }
}
"#,
    );
    let analysis = analyze_source(module.clone(), source.clone());
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);
    let probe = DeclarationId::new(module, "Probe".into());
    let run_id = CallableId::new(
        probe,
        telos_common::selector::Selector::method("run", []).expect("run selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&run_id).expect("run analysis");
    let capture = |text: &str| {
        callable
            .expressions
            .values()
            .find(|expression| source.get(expression.range.start..expression.range.end) == Some(text))
            .unwrap_or_else(|| panic!("missing family capture {text}"))
    };
    let left = capture("&Left.make...");
    let right = capture("&Right.make...");
    assert_eq!(
        left.knowledge.ty(),
        right.knowledge.ty(),
        "same callable shape should intern one structural family type"
    );
    assert_ne!(left.denotation, right.denotation, "receiver declaration remains family provenance");

    let target = |expression: &telos_semantic::checker::analysis::ExpressionAnalysis| {
        let SemanticDenotation::BehavioralFamily(denotation) = expression.denotation.as_ref().expect("family denotation") else {
            panic!("expected associated family denotation");
        };
        denotation.members[0].target.clone()
    };
    let left_target = target(left);
    let right_target = target(right);
    assert_ne!(left_target, right_target, "same family shape must retain distinct callable targets");
    assert!(matches!(left_target, InvocationTargetId::Behavioral(ref callable) if callable.owner.declaration().name.as_ref() == "Left"));
    assert!(matches!(right_target, InvocationTargetId::Behavioral(ref callable) if callable.owner.declaration().name.as_ref() == "Right"));
}

fn analyze_source(module: ModuleId, source: Arc<str>) -> telos_semantic::workspace::SemanticAnalysis {
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic test analysis should succeed")
}

fn find_application<'a>(
    analysis: &'a telos_semantic::workspace::SemanticAnalysis,
    source: &str,
    owner: &DeclarationId,
    callable: &str,
    expression: &str,
) -> &'a FamilyApplicationResolution {
    let callable_id = CallableId::new(
        owner.clone(),
        telos_common::selector::Selector::method(callable, []).expect("callable selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&callable_id).expect("callable analysis");
    let expression = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some(expression))
        .expect("family application expression");
    callable.family_applications.get(&expression.id).expect("family application resolution")
}

#[test]
fn module_value_staging_executes_nonreaders_once_and_revalidates_only_readers() {
    let math = incremental_module_id("math");
    let client = incremental_module_id("client");
    let nonreader_source = r#"
import .math as math
from .math import value as imported_value
class Client {
  Self.unused() -> Int { 1 }
  Self.shadowed() -> Int { let math = 2; math }
}
"#;
    let mut nonreader_session = SemanticWorkspaceSession::new();
    nonreader_session
        .update(module_value_input(&math, "let value = 1\nexport value\n", &client, nonreader_source, 1))
        .expect("cold nonreader update");
    assert_eq!(
        nonreader_session
            .db()
            .metrics()
            .provider_invocations()
            .get(&telos_semantic::db::QueryKind::CallableBody)
            .copied()
            .unwrap_or(0),
        2,
        "cold update must execute each nonreader body exactly once (no blanket late second pass)"
    );

    nonreader_session
        .update(module_value_input(&math, "let value = \"hello\"\nexport value\n", &client, nonreader_source, 2))
        .expect("warm nonreader update after module value type change");
    assert_eq!(
        nonreader_session
            .db()
            .metrics()
            .provider_invocations()
            .get(&telos_semantic::db::QueryKind::CallableBody)
            .copied()
            .unwrap_or(0),
        2,
        "changing an unused module value must not re-execute nonreader bodies"
    );

    let mixed_source = r#"
import .math as math
from .math import value as imported_value
class Client {
  Self.used() -> Int { math.value }
  Self.selective() -> Int { imported_value }
  Self.unused() -> Int { 1 }
  Self.shadowed() -> Int { let math = 2; math }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let v1 = session
        .update(module_value_input(&math, "let value = 1\nexport value\n", &client, mixed_source, 1))
        .expect("cold mixed update");
    assert!(
        v1.snapshot.diagnostics.get(&client).is_none_or(|diags| diags.is_empty()),
        "valid Int binding must produce no client diagnostics: {:?}",
        v1.snapshot.diagnostics.get(&client)
    );

    let v2 = session
        .update(module_value_input(&math, "let value = \"hello\"\nexport value\n", &client, mixed_source, 2))
        .expect("warm mixed update with String binding");
    assert!(
        !v2.snapshot.diagnostics.get(&client).is_none_or(|diags| diags.is_empty()),
        "changing math.value to String must produce client diagnostics for readers"
    );
    let callable = |name: &str| {
        QueryKey::CallableBody(CallableId::new(
            DeclarationId::new(client.clone(), "Client".into()),
            telos_common::selector::Selector::method(name, []).expect("method selector"),
            DispatchSide::Class,
        ))
    };
    let recomputed: std::collections::BTreeSet<_> = session.db().revision_recomputed_keys().cloned().collect();
    assert!(recomputed.contains(&callable("used")));
    assert!(recomputed.contains(&callable("selective")));
    assert!(!recomputed.contains(&callable("unused")));
    assert!(!recomputed.contains(&callable("shadowed")));

    let v3 = session
        .update(module_value_input(&math, "let value = 1\nexport value\n", &client, mixed_source, 3))
        .expect("revert mixed update back to Int");
    assert!(
        v3.snapshot.diagnostics.get(&client).is_none_or(|diags| diags.is_empty()),
        "reverting math.value to Int must clear client diagnostics"
    );
    let recomputed_revert: std::collections::BTreeSet<_> = session.db().revision_recomputed_keys().cloned().collect();
    assert!(!recomputed_revert.contains(&callable("unused")));
    assert!(!recomputed_revert.contains(&callable("shadowed")));
}
