//! Privileged attribute staging: ATTR-STATIC-CONFIG, ATTR-TYPED-VALUE,
//! ATTR-API-ATTRIBUTE-ORTHOGONAL, ATTR-TARGET-MOST-SPECIFIC (verification.md §8, §17.1).

use std::sync::Arc;
use telos_core::modules::compile::{AnalyzedProgram, EntrySelection, ProgramAnalyzer};
use telos_semantic::DiagnosticCode;
use telos_semantic::attribute_staging::{PrivilegedAttributeApplication, PrivilegedProtocol, TargetViewKind};
use telos_semantic::static_value::StaticValueData;

const PRELUDE: &str = "from universe.attribute import Attribute, LayoutDerive, ImplementationDerive, DynamicBehavior, DynamicClassBehavior, RegistrationDerive, ClassTarget, CallableTarget, GetterTarget, NullaryMethodTarget, UnaryMethodTarget, StorageTarget, LayoutContext, ImplementationContext, DynamicContext, DynamicClassContext, RegistrationContext\n";

fn analyze_source(source: &str) -> AnalyzedProgram {
    let temp = tempfile::TempDir::new().expect("temporary project");
    let src = temp.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        temp.path().join("Archon.toml"),
        "[package]\nname = \"staging\"\nnamespace = \"staging\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"staging\"\nentry = \"staging.main\"\n",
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
    analyzed.semantic.diagnostics.get(&analyzed.entry).map(|d| d.iter().map(|d| d.code).collect()).unwrap_or_default()
}

/// Universe on this branch carries unrelated baseline diagnostics; staging
/// tests assert only on the entry module.
fn assert_entry_clean(analyzed: &AnalyzedProgram) {
    let errors = analyzed
        .semantic
        .diagnostics
        .get(&analyzed.entry)
        .map(|d| d.iter().filter(|d| d.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error).cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    assert!(errors.is_empty(), "{errors:#?}");
}

fn applications(analyzed: &AnalyzedProgram) -> Vec<Arc<PrivilegedAttributeApplication>> {
    analyzed.semantic.privileged_attributes.values().cloned().collect()
}

fn only(analyzed: &AnalyzedProgram) -> Arc<PrivilegedAttributeApplication> {
    let applications = applications(analyzed);
    assert_eq!(applications.len(), 1, "exactly one privileged application; diagnostics: {:#?}", analyzed.semantic.diagnostics.get(&analyzed.entry));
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
fn specialized_view_is_most_specific_over_general_view() {
    let analyzed = analyze(
        "data Tick()\nimpl Attribute for Tick {}\nimpl RegistrationDerive<NullaryMethodTarget<Clock, Unit>> for Tick {\n  register(_ target: NullaryMethodTarget<Clock, Unit>, _ context: RegistrationContext<NullaryMethodTarget<Clock, Unit>>) -> Unit { }\n}\nclass Clock {\n  @Tick\n  fire() -> Unit {}\n}\n",
    );
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert_eq!(application.protocol(PrivilegedProtocol::Registration).unwrap().view.kind, TargetViewKind::NullaryMethod);
}

#[test]
fn class_wide_dynamic_behavior_targets_the_class() {
    let analyzed = analyze("data Audit()\nimpl Attribute for Audit {}\nimpl DynamicClassBehavior<Ledger> for Audit {\n  bindClass(_ target: ClassTarget<Ledger>, _ context: DynamicClassContext<Ledger>) -> Unit { }\n}\n@Audit\nclass Ledger {}\n");
    assert_entry_clean(&analyzed);
    let application = only(&analyzed);
    assert_eq!(application.protocol(PrivilegedProtocol::DynamicClass).unwrap().view.kind, TargetViewKind::Class);
}

#[test]
fn inapplicable_target_is_rejected() {
    let analyzed = analyze(
        "data Memo()\nimpl Attribute for Memo {}\nimpl LayoutDerive<Counter, GetterTarget<Counter, Int>> for Memo {\n  deriveLayout(_ target: GetterTarget<Counter, Int>, _ context: LayoutContext<Counter, GetterTarget<Counter, Int>>) -> Unit { }\n}\n@Memo\nclass Counter {\n  run() -> Int = 1\n}\n",
    );
    assert!(codes(&analyzed).contains(&DiagnosticCode::AttributeIllegalTarget), "{:#?}", analyzed.semantic.diagnostics);
    assert!(!only(&analyzed).is_admitted());
}

#[test]
fn wrong_result_type_is_inapplicable() {
    let analyzed = analyze(
        "data Memo()\nimpl Attribute for Memo {}\nimpl LayoutDerive<Counter, GetterTarget<Counter, Int>> for Memo {\n  deriveLayout(_ target: GetterTarget<Counter, Int>, _ context: LayoutContext<Counter, GetterTarget<Counter, Int>>) -> Unit { }\n}\nclass Counter {\n  @Memo\n  name -> String = \"x\"\n}\n",
    );
    assert!(codes(&analyzed).contains(&DiagnosticCode::AttributeIllegalTarget), "{:#?}", analyzed.semantic.diagnostics);
}

#[test]
fn runtime_dependent_configuration_is_non_static_without_fallback() {
    let analyzed = analyze(
        "data Retry(_ maximum: Int)\nimpl Attribute for Retry {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Retry {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nlet mut limit = 3\nclass Client {\n  @Retry(limit)\n  fetch() -> Int = 1\n}\n",
    );
    assert!(codes(&analyzed).contains(&DiagnosticCode::AttributeNonStaticConfiguration), "{:#?}", analyzed.semantic.diagnostics);
    let application = only(&analyzed);
    assert!(application.configuration.is_none(), "no passive fallback value");
    assert!(!application.is_admitted());
}

#[test]
fn class_instance_configuration_is_non_static() {
    let analyzed = analyze(
        "class Policy {\n  init Self() {}\n}\nimpl Attribute for Policy {}\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Policy {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nclass Client {\n  @Policy\n  fetch() -> Int = 1\n}\n",
    );
    assert!(codes(&analyzed).contains(&DiagnosticCode::AttributeNonStaticConfiguration), "{:#?}", analyzed.semantic.diagnostics);
}

#[test]
fn privileged_protocol_does_not_imply_attribute_attachment() {
    let analyzed = analyze(
        "data Bare()\nimpl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for Bare {\n  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit { }\n}\nclass Client {\n  @Bare\n  fetch() -> Int = 1\n}\n",
    );
    assert!(codes(&analyzed).contains(&DiagnosticCode::AttributeConformanceRequired), "{:#?}", analyzed.semantic.diagnostics);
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
                return Err(HookRejection { application: reference.clone(), message: "no".into() });
            }
            let AttributeOwnerId::Callable(callable) = &application.id.owner else { return Ok(()) };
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
                }),
                PrivilegedProtocol::Dynamic => effects.push(AttributeEffect::Intercept {
                    application: reference.clone(),
                    target: InterceptTarget::Callable(callable.clone()),
                    interceptor: value,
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
        (Arc::new(DeclaredSurface::from_snapshot(&analyzed.semantic, &owner, BTreeSet::new())), applications)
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
        assert_eq!(tiers, vec![MediationTier::Dynamic, MediationTier::Implementation], "dynamic outer even though @Memo is written first");
    }

    #[test]
    fn hook_rejection_publishes_nothing() {
        let analyzed = analyze(SOURCE);
        let (surface, applications) = host(&analyzed);
        let mut executor = Scripted { log: Vec::new(), reject: Some("Trace") };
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
        assert_eq!(elaborate_declaration(surface, &applications, &mut executor).unwrap_err(), ElaborationFailure::Staging(1));
        assert!(executor.log.is_empty(), "ATTR-STATIC-BEFORE-HOOK");
    }
}
