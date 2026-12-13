//! Privileged attribute staging: ATTR-STATIC-CONFIG, ATTR-TYPED-VALUE,
//! ATTR-API-ATTRIBUTE-ORTHOGONAL, ATTR-TARGET-MOST-SPECIFIC (verification.md §8, §17.1).

use std::sync::Arc;
use telos_core::modules::compile::{AnalyzedProgram, EntrySelection, ProgramAnalyzer};
use telos_semantic::DiagnosticCode;
use telos_semantic::attribute_staging::{PrivilegedAttributeApplication, PrivilegedProtocol, TargetViewKind};
use telos_semantic::static_value::StaticValueData;

const PRELUDE: &str = "from universe.attribute import Attribute, LayoutDerive, ImplementationDerive, DynamicBehavior, DynamicClassBehavior, RegistrationDerive, ClassTarget, CallableTarget, GetterTarget, NullaryMethodTarget, UnaryMethodTarget, StorageTarget, LayoutContext, ImplementationContext, DynamicContext, DynamicClassContext, RegistrationContext\n";

fn analyze_source(source: &str) -> AnalyzedProgram {
    analyze_source_with_dependencies(source, "")
}

fn analyze_source_with_dependencies(source: &str, dependencies: &str) -> AnalyzedProgram {
    let temp = tempfile::TempDir::new().expect("temporary project");
    let src = temp.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        temp.path().join("Archon.toml"),
        format!("[package]\nname = \"staging\"\nnamespace = \"staging\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"staging\"\nentry = \"staging.main\"\n{dependencies}"),
    )
    .unwrap();
    std::fs::write(src.join(".telos"), "expose .main\n").unwrap();
    std::fs::write(src.join("main.telos"), source).unwrap();
    let mut analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(temp.path().to_path_buf())).expect("program analyzes");
    if let Some(main) = analyzed.sources.keys().find(|module| module.path.to_string() == "main").cloned() {
        analyzed.entry = main;
    }
    analyzed
}

fn analyze(body: &str) -> AnalyzedProgram {
    analyze_source(&format!("{PRELUDE}{body}"))
}

fn codes(analyzed: &AnalyzedProgram) -> Vec<DiagnosticCode> {
    analyzed
        .semantic
        .diagnostics
        .get(&analyzed.entry)
        .map(|d| d.iter().map(|d| d.code).collect())
        .unwrap_or_default()
}

/// Universe on this branch carries unrelated baseline diagnostics; staging
/// tests assert only on the entry module.
fn assert_entry_clean(analyzed: &AnalyzedProgram) {
    let errors = analyzed
        .semantic
        .diagnostics
        .get(&analyzed.entry)
        .map(|d| {
            d.iter()
                .filter(|d| d.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(errors.is_empty(), "{errors:#?}");
}

fn applications(analyzed: &AnalyzedProgram) -> Vec<Arc<PrivilegedAttributeApplication>> {
    analyzed.semantic.privileged_attributes.values().cloned().collect()
}

fn only(analyzed: &AnalyzedProgram) -> Arc<PrivilegedAttributeApplication> {
    let applications = applications(analyzed);
    assert_eq!(
        applications.len(),
        1,
        "exactly one privileged application; diagnostics: {:#?}",
        analyzed.semantic.diagnostics.get(&analyzed.entry)
    );
    applications[0].clone()
}

#[test]
fn passive_attribute_has_no_privileged_product() {
    let analyzed = analyze("data Note(_ text: String)\nimpl Attribute for Note {}\nclass Box {\n  @Note(\"hi\")\n  run() -> Int = 1\n}\n");
    assert_entry_clean(&analyzed);
    assert!(applications(&analyzed).is_empty(), "passive metadata stays on the runtime lane");
}

#[test]
fn privileged_getter_layout_reduces_static_configuration_and_selects_getter_view() {
    let analyzed = analyze(
        "data Memo(_ size: Int)\nimpl Attribute for Memo {}\nimpl LayoutDerive<Counter, GetterTarget<Counter, Int>> for Memo {\n  deriveLayout(_ target: GetterTarget<Counter, Int>, _ context: LayoutContext<Counter, GetterTarget<Counter, Int>>) -> Unit { }\n}\nconst size: Int = 8\nclass Counter {\n  @Memo(size)\n  count -> Int = 42\n}\n",
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert!(application.is_admitted());
    assert_eq!(&*application.protocol_heads, &[PrivilegedProtocol::Layout]);
    let layout = application.protocol(PrivilegedProtocol::Layout).expect("layout phase selected");
    assert_eq!(layout.view.kind, TargetViewKind::Getter);
    let values = analyzed.semantic.static_values();
    let StaticValueData::Data(data) = values.get(application.configuration.expect("closed static value")).expect("value") else {
        panic!("configuration must be a canonical Data value");
    };
    let data = values.get_data(*data).expect("data");
    let components = data.components.iter().map(|(_, value)| values.get(*value).unwrap().clone()).collect::<Vec<_>>();
    assert_eq!(components, vec![StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(8))]);
}

#[test]
fn privileged_attribute_reduces_literal_labeled_configuration() {
    use telos_semantic::static_value::StaticInt;

    let analyzed = analyze(
        r#"
data Increment(by: Int)
impl Attribute for Increment {}
impl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Increment {
  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit {}
}
class Counter {
  @Increment(by: 1)
  step() -> Int = 0
}
"#,
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert!(application.is_admitted());
    let values = analyzed.semantic.static_values();
    let configuration = application.configuration.expect("closed static value");
    let StaticValueData::Data(data) = values.get(configuration).expect("configuration value") else {
        panic!("configuration must be a canonical Data value");
    };
    let data = values.get_data(*data).expect("data payload");
    assert_eq!(data.result_type, application.attribute_type);
    assert_eq!(data.constructor.owner, application.application_id.declaration);
    let [(_, amount)] = data.components.as_ref() else {
        panic!("configuration must carry one component");
    };
    assert_eq!(values.get(*amount).expect("component value"), &StaticValueData::Int(StaticInt::Small(1)));
}

#[test]
fn privileged_attribute_reduces_labeled_configuration() {
    use telos_semantic::static_value::StaticInt;

    let analyzed = analyze(
        r#"
data Retry(every: Int, maximum: Int)
impl Attribute for Retry {}
impl RegistrationDerive<NullaryMethodTarget<Client, Unit>> for Retry {
  register(_ target: NullaryMethodTarget<Client, Unit>, _ context: RegistrationContext<NullaryMethodTarget<Client, Unit>>) -> Unit {}
}
const fn s(_ seconds: Int) -> Int { seconds }
class Client {
  @Retry(every: 13s, maximum: 5)
  fetch() -> Unit {}
}
"#,
    );

    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert!(application.is_admitted());
    let values = analyzed.semantic.static_values();
    let configuration = application.configuration.expect("closed static value");
    let StaticValueData::Data(data) = values.get(configuration).expect("configuration value") else {
        panic!("configuration must be a canonical Data value");
    };
    let data = values.get_data(*data).expect("data payload");
    let components = data
        .components
        .iter()
        .map(|(_, value)| values.get(*value).expect("component value"))
        .collect::<Vec<_>>();
    assert_eq!(
        components,
        [&StaticValueData::Int(StaticInt::Small(13)), &StaticValueData::Int(StaticInt::Small(5))]
    );
}

#[test]
fn generic_callable_view_applies_to_every_callable_shape() {
    let analyzed = analyze(
        "data Trace()\nimpl Attribute for Trace {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Trace {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nclass Box {\n  @Trace\n  run() -> Int = 1\n  @Trace\n  step(_ by: Int) -> Int = by\n  @Trace\n  size -> Int = 2\n}\n",
    );
    assert_entry_clean(&analyzed);
    let applications = applications(&analyzed);
    assert_eq!(applications.len(), 3);
    for application in applications {
        let phase = application.protocol(PrivilegedProtocol::Implementation).expect("implementation phase");
        assert_eq!(phase.view.kind, TargetViewKind::Callable, "only the general view is implemented");
    }
}

#[test]
fn rest_callable_view_preserves_fixed_and_open_pack_lanes() {
    use telos_semantic::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData};

    let analyzed = analyze(
        r#"
data Trace()
impl Attribute for Trace {}
impl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Trace {
  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit {}
}
class Counter {
  @Trace
  count(_ first: Int, *tail: Int, limit: Int, **extras: String) -> Int = first
}
"#,
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert!(application.is_admitted());
    let view = application
        .protocol(PrivilegedProtocol::Implementation)
        .expect("callable implementation view")
        .view;
    assert_eq!(view.kind, TargetViewKind::Callable);
    let store = analyzed.semantic.store();
    let TypeData::Applied { arguments, .. } = store.get(view.ty) else {
        panic!("CallableTarget must carry its arguments");
    };
    let [_, StaticArgument::Term(pack), _] = arguments.as_ref() else {
        panic!("CallableTarget must carry its complete argument Pack type");
    };
    let TypeData::Pack(pack) = store.get(*pack) else {
        panic!("expected an open Pack");
    };
    let fixed = pack.elements.iter().map(|element| element.label.as_deref()).collect::<Vec<_>>();
    assert_eq!(fixed, [None, Some("limit")]);
    let AnonymousTupleRemainder::Typed(positional) = pack.positional_remainder else {
        panic!("expected a typed positional remainder");
    };
    let AnonymousTupleRemainder::Typed(labeled) = pack.labeled_remainder else {
        panic!("expected a typed labeled remainder");
    };
    assert_eq!(store.nominal_origin_declaration(positional).unwrap().name.as_ref(), "Int");
    assert_eq!(store.nominal_origin_declaration(labeled).unwrap().name.as_ref(), "String");
}

#[test]
fn data_declaration_and_components_receive_canonical_layout_views() {
    use telos_semantic::attribute_analysis::AttributeOwnerId;

    let analyzed = analyze(
        r#"
from universe.attribute import DataComponentTarget, DataTarget
data Schema()
impl Attribute for Schema {}
impl<D> LayoutDerive<D, DataTarget<D>> for Schema {
  deriveLayout(_ target: DataTarget<D>, _ context: LayoutContext<D, DataTarget<D>>) -> Unit {}
}
data Column()
impl Attribute for Column {}
impl<D, T> LayoutDerive<D, DataComponentTarget<D, T>> for Column {
  deriveLayout(_ target: DataComponentTarget<D, T>, _ context: LayoutContext<D, DataComponentTarget<D, T>>) -> Unit {}
}
@Schema
data Packet(
  @Column
  count: Int,
  @Column
  name: String,
)
"#,
    );
    assert_entry_clean(&analyzed);
    let applications = applications(&analyzed);
    assert_eq!(applications.len(), 3);
    let mut component_indices = Vec::new();
    for application in applications {
        assert!(application.is_admitted());
        let view = application.protocol(PrivilegedProtocol::Layout).expect("layout view").view;
        match &application.id.owner {
            AttributeOwnerId::Declaration(owner) => {
                assert_eq!(owner.name.as_ref(), "Packet");
                assert_eq!(view.kind, TargetViewKind::Data);
            }
            AttributeOwnerId::DataComponent(component) => {
                assert_eq!(component.owner.name.as_ref(), "Packet");
                assert_eq!(view.kind, TargetViewKind::DataComponent);
                component_indices.push(component.index);
            }
            other => panic!("unexpected data attribute owner: {other:?}"),
        }
    }
    component_indices.sort_unstable();
    assert_eq!(component_indices, [0, 1]);
}

#[test]
fn stored_property_attribute_targets_the_canonical_property() {
    use telos_semantic::attribute_analysis::AttributeOwnerId;

    let analyzed = analyze(
        r#"
from universe.attribute import MutablePropertyTarget
data Track()
impl Attribute for Track {}
impl LayoutDerive<Counter, StorageTarget<Counter, Int>> for Track {
  deriveLayout(_ target: StorageTarget<Counter, Int>, _ context: LayoutContext<Counter, StorageTarget<Counter, Int>>) -> Unit {}
}
impl LayoutDerive<Counter, MutablePropertyTarget<Counter, Int>> for Track {
  deriveLayout(_ target: MutablePropertyTarget<Counter, Int>, _ context: LayoutContext<Counter, MutablePropertyTarget<Counter, Int>>) -> Unit {}
}
class Counter {
  @Track
  mut count: Int = 0
}
"#,
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert!(application.is_admitted());
    let view = application.protocol(PrivilegedProtocol::Layout).expect("property layout view").view;
    assert_eq!(view.kind, TargetViewKind::MutableProperty);
    let AttributeOwnerId::StoredProperty(getter) = &application.id.owner else {
        panic!("stored property attribute must retain its source property identity");
    };
    assert_eq!(getter.declaration_owner().name.as_ref(), "Counter");
    assert_eq!(getter.selector.encode(), "count");
}

#[test]
fn pending_provider_defers_concrete_getters_and_preserves_abstract_requirements() {
    use telos_core::compiler::attribute_elaboration::{ElaborationFailure, elaborate_module};
    use telos_semantic::identity::DeclarationId;

    let analyzed = analyze(
        r#"
from universe.attribute import PendingCallableTarget, PendingGetterTarget
data Config()
impl Attribute for Config {}
impl<R, A, Out> ImplementationDerive<R, PendingCallableTarget<R, A, Out>> for Config {
  deriveImplementation(_ target: PendingCallableTarget<R, A, Out>, _ context: ImplementationContext<R, PendingCallableTarget<R, A, Out>>) -> Unit {}
}
impl<R> ImplementationDerive<R, PendingGetterTarget<R, Int>> for Config {
  deriveImplementation(_ target: PendingGetterTarget<R, Int>, _ context: ImplementationContext<R, PendingGetterTarget<R, Int>>) -> Unit {}
}
class Settings {
  @Config
  port -> Int
}
abstract base class AbstractSettings {
  port -> Int
}
class DerivedSettings is AbstractSettings {}
"#,
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert_eq!(
        application.protocol(PrivilegedProtocol::Implementation).unwrap().view.kind,
        TargetViewKind::PendingGetter
    );
    let snapshot = &analyzed.semantic;
    let settings = DeclarationId::new(analyzed.entry.clone(), "Settings".into());
    let abstract_settings = DeclarationId::new(analyzed.entry.clone(), "AbstractSettings".into());
    let derived_settings = DeclarationId::new(analyzed.entry.clone(), "DerivedSettings".into());
    let instantiation = &snapshot.class_instantiation;
    assert!(!instantiation.get(&settings).unwrap().is_effectively_abstract());
    let base = instantiation.get(&abstract_settings).unwrap();
    assert!(base.declared_abstract);
    let derived = instantiation.get(&derived_settings).unwrap();
    assert!(!derived.declared_abstract);
    assert!(derived.is_effectively_abstract());
    assert_eq!(derived.unresolved, base.unresolved);
    assert_eq!(derived.unresolved.len(), 1);

    let pending = &snapshot.pending_attribute_providers;
    assert_eq!(pending.len(), 1);
    let (getter, providers) = pending.first_key_value().expect("one pending getter");
    assert_eq!(getter.declaration_owner(), &settings);
    assert_eq!(getter.selector.encode(), "port");
    assert_eq!(providers.len(), 1);
    assert_eq!(providers[0].attribute_name.as_ref(), "Config");

    let elaborated = elaborate_module(snapshot, &analyzed.entry);
    let Some(ElaborationFailure::Conflicts(conflicts)) = elaborated.failures.get(&settings) else {
        panic!("a pending getter must get a provider during elaboration");
    };
    let codes = conflicts.iter().map(|conflict| conflict.code()).collect::<Vec<_>>();
    assert_eq!(codes, ["attribute.pending-provider-unsatisfied"]);
    assert!(
        conflicts[0].range().is_some(),
        "PendingProviderUnsatisfied must retain the pending callable declaration span"
    );
}

#[test]
fn specialized_view_is_most_specific_over_general_view() {
    let analyzed = analyze(
        "data Tick()\nimpl Attribute for Tick {}\nimpl RegistrationDerive<NullaryMethodTarget<Clock, Unit>> for Tick {\n  register(_ target: NullaryMethodTarget<Clock, Unit>, _ context: RegistrationContext<NullaryMethodTarget<Clock, Unit>>) -> Unit { }\n}\nclass Clock {\n  @Tick\n  fire() -> Unit {}\n}\n",
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert_eq!(
        application.protocol(PrivilegedProtocol::Registration).unwrap().view.kind,
        TargetViewKind::NullaryMethod
    );
}

#[test]
fn class_wide_dynamic_behavior_targets_the_class() {
    let analyzed = analyze(
        "data Audit()\nimpl Attribute for Audit {}\nimpl DynamicClassBehavior<Ledger> for Audit {\n  bindClass(_ target: ClassTarget<Ledger>, _ context: DynamicClassContext<Ledger>) -> Unit { }\n}\n@Audit\nclass Ledger {}\n",
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert_eq!(application.protocol(PrivilegedProtocol::DynamicClass).unwrap().view.kind, TargetViewKind::Class);
}

#[test]
fn inapplicable_target_is_rejected() {
    let analyzed = analyze(
        "data Memo()\nimpl Attribute for Memo {}\nimpl LayoutDerive<Counter, GetterTarget<Counter, Int>> for Memo {\n  deriveLayout(_ target: GetterTarget<Counter, Int>, _ context: LayoutContext<Counter, GetterTarget<Counter, Int>>) -> Unit { }\n}\n@Memo\nclass Counter {\n  run() -> Int = 1\n}\n",
    );
    assert!(
        codes(&analyzed).contains(&DiagnosticCode::AttributeIllegalTarget),
        "{:#?}",
        analyzed.semantic.diagnostics
    );
    assert!(!only(&analyzed).is_admitted());
}

#[test]
fn wrong_result_type_is_inapplicable() {
    let analyzed = analyze(
        "data Memo()\nimpl Attribute for Memo {}\nimpl LayoutDerive<Counter, GetterTarget<Counter, Int>> for Memo {\n  deriveLayout(_ target: GetterTarget<Counter, Int>, _ context: LayoutContext<Counter, GetterTarget<Counter, Int>>) -> Unit { }\n}\nclass Counter {\n  @Memo\n  name -> String = \"x\"\n}\n",
    );
    assert!(
        codes(&analyzed).contains(&DiagnosticCode::AttributeIllegalTarget),
        "{:#?}",
        analyzed.semantic.diagnostics
    );
}

#[test]
fn runtime_dependent_configuration_is_non_static_without_fallback() {
    let analyzed = analyze(
        "data Retry(_ maximum: Int)\nimpl Attribute for Retry {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Retry {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nlet mut limit = 3\nclass Client {\n  @Retry(limit)\n  fetch() -> Int = 1\n}\n",
    );
    assert!(
        codes(&analyzed).contains(&DiagnosticCode::AttributeNonStaticConfiguration),
        "{:#?}",
        analyzed.semantic.diagnostics
    );
    let application = only(&analyzed);
    assert!(application.configuration.is_none(), "no passive fallback value");
    assert!(!application.is_admitted());
}

#[test]
fn class_instance_configuration_is_non_static() {
    let analyzed = analyze(
        "class Policy {\n  init Self() {}\n}\nimpl Attribute for Policy {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Policy {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nclass Client {\n  @Policy\n  fetch() -> Int = 1\n}\n",
    );
    assert!(
        codes(&analyzed).contains(&DiagnosticCode::AttributeNonStaticConfiguration),
        "{:#?}",
        analyzed.semantic.diagnostics
    );
}

#[test]
fn privileged_protocol_does_not_imply_attribute_attachment() {
    let analyzed = analyze(
        "data Bare()\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Bare {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nclass Client {\n  @Bare\n  fetch() -> Int = 1\n}\n",
    );
    assert!(
        codes(&analyzed).contains(&DiagnosticCode::AttributeConformanceRequired),
        "{:#?}",
        analyzed.semantic.diagnostics
    );
    assert!(applications(&analyzed).is_empty(), "no privilege without Attribute evidence");
}

#[test]
fn same_named_user_protocol_is_not_privileged() {
    let analyzed = analyze_source(
        "from universe.attribute import Attribute\ntrait LayoutDerive<R, T> {}\ndata Memo()\nimpl Attribute for Memo {}\nimpl LayoutDerive<Int, Int> for Memo {}\nclass Counter {\n  @Memo\n  count -> Int = 1\n}\n",
    );
    assert_entry_clean(&analyzed);
    assert!(applications(&analyzed).is_empty());
}

mod elaboration {
    use super::*;
    use std::collections::BTreeSet;
    use telos_core::compiler::attribute_elaboration::{ElaborationFailure, HookExecutor, HookRejection, applications_by_host, elaborate_declaration};
    use telos_core::compiler::attribute_plan::{ApplicationRef, AttributeEffect, DeclaredSurface, InterceptTarget, MediationTier};
    use telos_semantic::attribute_analysis::AttributeOwnerId;

    /// Test executor: each phase issues one effect derived from the application.
    struct Scripted {
        log: Vec<(String, PrivilegedProtocol)>,
        reject: Option<&'static str>,
    }

    impl HookExecutor for Scripted {
        fn execute(
            &mut self,
            application: &PrivilegedAttributeApplication,
            reference: &ApplicationRef,
            protocol: PrivilegedProtocol,
            effects: &mut Vec<AttributeEffect>,
        ) -> Result<(), HookRejection> {
            self.log.push((application.id.attribute_name.to_string(), protocol));
            if self.reject == Some(&*application.id.attribute_name) {
                return Err(HookRejection {
                    application: reference.clone(),
                    message: "no".into(),
                });
            }
            let AttributeOwnerId::Callable(callable) = &application.id.owner else {
                return Ok(());
            };
            let value = application.configuration.unwrap();
            match protocol {
                PrivilegedProtocol::Layout => effects.push(AttributeEffect::Reserve {
                    application: reference.clone(),
                    key: "state".into(),
                    logical: application.attribute_type,
                }),
                PrivilegedProtocol::Implementation => effects.push(AttributeEffect::Transform {
                    application: reference.clone(),
                    target: callable.clone(),
                    frame: telos_core::compiler::attribute_plan::WrapperFrame::Callable,
                    transformer: value,
                    evidence: telos_semantic::attribute_context::StagedCallEvidence::default(),
                }),
                PrivilegedProtocol::Dynamic => effects.push(AttributeEffect::Intercept {
                    application: reference.clone(),
                    target: InterceptTarget::Callable(callable.clone()),
                    interceptor: value,
                    evidence: telos_semantic::attribute_context::StagedCallEvidence::default(),
                }),
                _ => {}
            }
            Ok(())
        }
    }

    const SOURCE: &str = "data Memo()\nimpl Attribute for Memo {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Memo {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nimpl<R, A, Out> LayoutDerive<R, CallableTarget<R, A, Out>> for Memo {\n  deriveLayout(_ target: CallableTarget<R, A, Out>, _ context: LayoutContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\ndata Trace()\nimpl Attribute for Trace {}\nimpl<R, A, Out> DynamicBehavior<R, CallableTarget<R, A, Out>> for Trace {\n  bind(_ target: CallableTarget<R, A, Out>, _ context: DynamicContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nclass Box {\n  @Memo\n  @Trace\n  run() -> Int = 1\n}\n";

    fn host(analyzed: &AnalyzedProgram) -> (Arc<DeclaredSurface>, Vec<Arc<PrivilegedAttributeApplication>>) {
        let mut grouped = applications_by_host(&analyzed.semantic.privileged_attributes);
        assert_eq!(grouped.len(), 1);
        let (owner, applications) = grouped.pop_first().unwrap();
        (
            Arc::new(DeclaredSurface::from_snapshot(&analyzed.semantic, &owner, BTreeSet::new())),
            applications,
        )
    }

    #[test]
    fn phases_run_in_canonical_order_and_freeze_tiered_chain() {
        let analyzed = analyze(SOURCE);
        assert_entry_clean(&analyzed);
        let (surface, applications) = host(&analyzed);
        let mut executor = Scripted { log: Vec::new(), reject: None };
        let plan = elaborate_declaration(surface, &applications, &mut executor).expect("plan commits");
        assert_eq!(
            executor.log,
            vec![
                ("Memo".to_string(), PrivilegedProtocol::Layout),
                ("Memo".to_string(), PrivilegedProtocol::Implementation),
                ("Trace".to_string(), PrivilegedProtocol::Dynamic),
            ]
        );
        assert_eq!(plan.hidden_slots().len(), 1);
        let (_, chain) = plan.chains().next().expect("run() has a chain");
        let tiers = chain.mediators.iter().map(|m| m.tier).collect::<Vec<_>>();
        assert_eq!(
            tiers,
            vec![MediationTier::Dynamic, MediationTier::Implementation],
            "dynamic outer even though @Memo is written first"
        );
    }

    #[test]
    fn hook_rejection_publishes_nothing() {
        let analyzed = analyze(SOURCE);
        let (surface, applications) = host(&analyzed);
        let mut executor = Scripted {
            log: Vec::new(),
            reject: Some("Trace"),
        };
        let failure = elaborate_declaration(surface, &applications, &mut executor).unwrap_err();
        assert!(matches!(failure, ElaborationFailure::Rejected(_)), "{failure:?}");
    }

    #[test]
    fn staging_failure_runs_no_hook() {
        let analyzed = analyze(
            "data Retry(_ maximum: Int)\nimpl Attribute for Retry {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Retry {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nlet mut limit = 3\nclass Client {\n  @Retry(limit)\n  fetch() -> Int = 1\n}\n",
        );
        let (surface, applications) = host(&analyzed);
        let mut executor = Scripted { log: Vec::new(), reject: None };
        assert_eq!(
            elaborate_declaration(surface, &applications, &mut executor).unwrap_err(),
            ElaborationFailure::Staging(1)
        );
        assert!(executor.log.is_empty(), "ATTR-STATIC-BEFORE-HOOK");
    }

    #[test]
    fn semantic_hook_execution_runs_registration_before_failing_dynamic_phase() {
        let analyzed = analyze(
            r#"
data MultiPhase()
impl Attribute for MultiPhase {}
impl<R, A, Out> RegistrationDerive<CallableTarget<R, A, Out>> for MultiPhase {
  register(_ target: CallableTarget<R, A, Out>, _ context: RegistrationContext<CallableTarget<R, A, Out>>) -> Unit {
    context.publish("route", target, metadata: 1)
  }
}
impl<R, A, Out> DynamicBehavior<R, CallableTarget<R, A, Out>> for MultiPhase {
  bind(_ target: CallableTarget<R, A, Out>, _ context: DynamicContext<R, CallableTarget<R, A, Out>>) -> Unit {
    context.reject("stop in dynamic")
  }
}
class Service {
  @MultiPhase
  handle() -> Int = 1
}
"#,
        );
        let application = only(&analyzed);
        assert_eq!(
            application.protocol_heads.as_ref(),
            &[PrivilegedProtocol::Registration, PrivilegedProtocol::Dynamic],
            "discovered protocol heads must follow canonical PHASE_ORDER",
        );
        let hook_protocols = application.hooks.iter().map(|hook| hook.protocol).collect::<Vec<_>>();
        assert_eq!(
            hook_protocols,
            vec![PrivilegedProtocol::Registration, PrivilegedProtocol::Dynamic],
            "Registration must execute before Dynamic even when Dynamic rejects",
        );
        assert!(
            matches!(application.hooks[0].outcome, telos_semantic::attribute_context::HookOutcome::Completed(_)),
            "Registration hook must complete before Dynamic rejection: {:#?}",
            application.hooks[0],
        );
        assert!(
            matches!(application.hooks[1].outcome, telos_semantic::attribute_context::HookOutcome::Rejected(_)),
            "Dynamic hook must record rejection after Registration: {:#?}",
            application.hooks[1],
        );
    }
}

#[test]
fn qualified_attribute_static_getter_publishes_typed_configuration() {
    let analyzed = analyze(
        r#"
const data Marker(_ amount: Int)
impl Attribute for Marker {}
impl Marker {
  const Self.release -> Marker = Marker(42)
}
impl RegistrationDerive<NullaryMethodTarget<Client, Unit>> for Marker {
  register(_ target: NullaryMethodTarget<Client, Unit>, _ context: RegistrationContext<NullaryMethodTarget<Client, Unit>>) -> Unit {}
}
class Client {
  @Marker.release
  run() -> Unit {}
}
"#,
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert!(application.is_admitted(), "{:#?}", application.diagnostics);
    assert_eq!(application.application_id.declaration.name.as_ref(), "Marker");
    let values = analyzed.semantic.static_values();
    let StaticValueData::Data(id) = values.get(application.configuration.expect("static getter value")).unwrap() else {
        panic!("expected typed policy");
    };
    let data = values.get_data(*id).unwrap();
    let [(_, amount)] = data.components.as_ref() else {
        panic!("expected one component")
    };
    assert_eq!(
        values.get(*amount).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(42))
    );
}

#[test]
fn qualified_attribute_canonical_testkit_getter_and_duration_suffix_match_constructors() {
    use telos_semantic::testing_attribute::TestIsolation;

    let testkit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../packages/testkit")
        .canonicalize()
        .unwrap();
    let dependencies = format!(
        "
[dependencies]
testkit = {{ path = {:?} }}
",
        testkit
    );
    let analyzed = analyze_source_with_dependencies(
        r#"
from testkit import test, isolate, timeout, TestIsolation
from universe.time import Duration, s(_), ms(_)

@test
@isolate.subprocess
@timeout(900s)
fn getterCase() -> Unit {}

@test
@isolate(TestIsolation::Subprocess)
@timeout(Duration.seconds(900))
fn directCase() -> Unit {}

@test
@isolate.virtualMachine
@timeout(500ms)
fn millisecondsCase() -> Unit {}
"#,
        &dependencies,
    );

    assert_entry_clean(&analyzed);
    let entries: Vec<_> = analyzed
        .semantic
        .testing_registrations
        .entries
        .iter()
        .filter(|entry| entry.module == analyzed.entry)
        .collect();
    assert_eq!(entries.len(), 3, "{:#?}", analyzed.semantic.testing_registrations.issues);
    assert!(
        analyzed
            .semantic
            .testing_registrations
            .issues
            .iter()
            .all(|issue| issue.module != analyzed.entry)
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.policy.timeout_nanoseconds == Some(900_000_000_000) && entry.policy.isolation == Some(TestIsolation::Subprocess))
            .count(),
        2
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.policy.timeout_nanoseconds == Some(500_000_000) && entry.policy.isolation == Some(TestIsolation::VirtualMachine))
            .count(),
        1
    );
}
