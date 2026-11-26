//! Structural surfaces and protocols (`docs/buildwork/ratified/surfaces.md`):
//! `T::Surface`, protocol row operators, width subtyping, sends on protocol
//! receivers, and compiler-derived `Behavioral` / `Protocol` evidence.

use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;

const ACCOUNT: &str = r#"
class Account {
    _n: Int
    init Self(_ n: Int) { _n = n }
    balance -> Int { _n }
    deposit(_ amount: Int) -> Int { _n + amount }
}
class Opt<T> {
    init Self() {}
}
protocol HasBalance { balance -> Int; ... }
protocol HasName { name -> String; ... }
protocol Both is HasBalance { name -> String; ... }
protocol OnlyBalance { balance -> Int }
protocol MaybeFlush { optional flush() -> Unit; ... }
"#;

fn fixture(body: &str) -> Fixture {
    fixture_with_preamble("", body)
}

fn fixture_with_preamble(preamble: &str, body: &str) -> Fixture {
    Fixture::new(&format!("{preamble}\n{ACCOUNT}\n{body}"))
}

#[test]
fn interceptor_conformance_satisfies_proxy_surface_bound() {
    let (analysis, module) = analyze_universe_client(
        r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercepted, Intercept, Invocation

class Target {
    init Self() {}
    value -> Int { 1 }
}
data Gate()
impl<S> Intercept<S> for Gate {
    intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
        where Site |= CallSite<S>, Arm |= Intercepted<S>
    { inv.proceed() }
}
class Probe {
    Self.accept<I>(_ handler: I) -> Bool where I |= Intercept<Target::Surface> { true }
    Self.make(_ target: Target) -> Target::Surface { Proxy(of: target, via: Gate()) }
    Self.run -> Bool { Probe.accept(Gate()) }
}
"#,
    );
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != telos_semantic::diagnostic::DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn nominal_value_is_subtype_of_its_surface_and_satisfied_protocols() {
    let f = fixture(
        r#"
class Probe {
    Self.show(_ x: HasBalance) -> Int { x.balance }
    Self.run -> Int {
        let a = Account(3)
        let s: Account::Surface = a
        let h: HasBalance = a
        let viaSurface: HasBalance = s
        let twice: Account::Surface::Surface = s
        Probe.show(a) + h.balance + s.balance + s.deposit(1) + twice.balance + viaSurface.balance
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn width_subtyping_rejects_missing_required_entries() {
    let f = fixture(
        r#"
class Probe {
    Self.name(_ x: HasBalance) -> HasName { x }
    Self.both(_ x: Account) -> Both { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 2);
}

#[test]
fn super_protocol_entries_are_inherited() {
    let f = fixture(
        r#"
class Named {
    init Self() {}
    balance -> Int { 1 }
    name -> String { "n" }
}
class Probe {
    Self.run(_ x: Named) -> HasBalance {
        let both: Both = x
        both
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn closed_protocols_close_the_tail() {
    let f = fixture(
        r#"
class Probe {
    Self.open(_ x: HasBalance) -> OnlyBalance { x }
    Self.wide(_ x: Account) -> OnlyBalance { x }
    Self.narrow(_ x: OnlyBalance) -> HasBalance { x }
    Self.closed(_ x: OnlyBalance) -> HasBalance::Closed { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 2);
}

#[test]
fn optional_entries_need_an_entry_or_a_closed_subtype() {
    let f = fixture(
        r#"
class Probe {
    Self.open(_ x: HasBalance) -> MaybeFlush { x }
    Self.closed(_ x: OnlyBalance) -> MaybeFlush { x }
    Self.emptyOpen(_ x: protocol { ... }) -> MaybeFlush { x }
    Self.emptyClosed(_ x: protocol {}) -> MaybeFlush { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 2);
}

#[test]
fn empty_closed_and_open_protocol_rows_and_captured_tails() {
    let f = fixture(
        r#"
class Probe {
    Self.capture<**R>(_ x: protocol { ping -> Unit; **R }) -> protocol { ping -> Unit; **R } where R: RecordFields { x }
    Self.emptyToOpen(_ x: protocol {}) -> protocol { ... } { x }
    Self.openToClosed(_ x: protocol { ... }) -> protocol {} { x }
    Self.closedToOpen(_ x: protocol { ping -> Unit }) -> protocol { ping -> Unit; ... } { x }
    Self.openToClosedNonEmpty(_ x: protocol { ping -> Unit; ... }) -> protocol { ping -> Unit } { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 2);
}

#[test]
fn map_results_rebuilds_routes_through_generic_aliases() {
    let f = fixture(
        r#"
type MapResults<S, F: Type -> Type> = S::Surface::MapResults<F>
type Wrapped = HasBalance::MapResults<Opt>
class Probe {
    Self.same(_ x: MapResults<HasBalance, Opt>) -> Wrapped { x }
    Self.read(_ x: Wrapped) -> Opt<Int> { x.balance }
    Self.unwrapped(_ x: Account) -> Wrapped { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 1);
}

#[test]
fn never_has_no_behavioral_surface() {
    let f = fixture(
        r#"
class Probe {
    Self.run(_ x: Never::Surface) -> Unit {}
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::AssociatedTypeUnknown, 1);
}

/// Analyzes `source` as a workspace client of the canonical Universe, so
/// `universe.callable.dispatch` imports resolve.
fn analyze_universe_client(source: &str) -> (telos_semantic::SemanticAnalysis, telos_modules::ModuleId) {
    let image_started = std::time::Instant::now();
    let image = telos_semantic::canonical_image::canonical_universe_formal_image().expect("canonical Universe image");
    let image_elapsed = image_started.elapsed();
    let root = tempfile::tempdir().expect("workspace tempdir");
    std::fs::write(root.path().join(".telos"), "").expect("workspace package marker");
    let path = root.path().join("main.telos");
    let location = telos_modules::SourceLocation {
        source_id: telos_modules::SourceId(path.to_string_lossy().into_owned().into()),
        display_path: path,
    };
    let source: std::sync::Arc<str> = std::sync::Arc::from(source);
    let session_started = std::time::Instant::now();
    let mut session = telos_semantic::session::SemanticWorkspaceSession::from_image(telos_semantic::identity::WorkspaceId::from_raw(1), image.clone());
    let session_elapsed = session_started.elapsed();
    let update_started = std::time::Instant::now();
    let result = session.apply_module_mutations([telos_modules::WorkspaceSourceBatchMutation::SetOverlay {
        source: location.clone(),
        text: std::sync::Arc::clone(&source),
        revision: telos_modules::SourceRevision(1),
        recovered_program: None,
    }]);
    eprintln!(
        "canonical client {:?}: image acquisition (including bootstrap/wait) {:?}; session construction {:?}; local update {:?}",
        std::thread::current().name(),
        image_elapsed,
        session_elapsed,
        update_started.elapsed(),
    );
    let publication = result.expect("canonical Universe workspace analysis");
    assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 1);
    assert_eq!(telos_semantic::canonical_image::canonical_universe_complete_update_count(), 1);
    let signatures = &publication.snapshot.callable_signatures;
    assert!(std::sync::Arc::ptr_eq(
        signatures.parent().expect("immutable parent signature table"),
        &image.snapshot().callable_signatures,
    ));
    assert!(signatures.iter_local().all(|(callable, _)| !callable.module().project.is_universe()));
    assert!(publication.snapshot.trait_surfaces.iter_local().all(|(declaration, _)| !declaration.module.project.is_universe()));
    let reader = image.reader().expect("validated canonical query reader");
    assert!(
        session.db().query_keys().all(|key| reader.product(key).is_none()),
        "canonical query roots must not be republished in local state"
    );
    let module = publication
        .snapshot
        .module_for_source(&location.source_id)
        .expect("user module identity")
        .clone();
    (
        telos_semantic::SemanticAnalysis {
            snapshot: publication.snapshot,
        },
        module,
    )
}

#[test]
fn protocol_evidence_is_compiler_derived_for_protocol_forms_only() {
    let (analysis, module) = analyze_universe_client(&format!(
        "from universe.callable.dispatch import Protocol\n{ACCOUNT}\n{}",
        r#"
class Weaver<P> {
    _value: P
    init Self(_ value: P) { _value = value }
    wrap -> Weaver<P::Surface> { Weaver<P::Surface>(_value) }
    retype<U>(_ u: U) -> Weaver<U> where U |= Protocol { Weaver<U>(u) }
    build -> P { _value }
}
class Weave {
    Self.of<T>(_ target: T) -> Weaver<T::Surface> { Weaver<T::Surface>(target) }
    Self.stack<T>(_ target: T) -> T::Surface {
        let mut weaver = Weave.of(target)
        weaver = weaver.wrap
        weaver.build
    }
    Self.run(_ h: HasBalance, _ a: Account) -> Int {
        let s: Account::Surface = Weave.stack(a)
        let ok = Weave.of(a).retype<HasBalance>(h)
        let ok2 = Weave.of(a).retype<Account::Surface>(s)
        s.balance
    }
    Self.bad(_ a: Account) -> Unit {
        let bad = Weave.of(a).retype<Account>(a)
    }
}
"#
    ));
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    assert_eq!(
        diagnostics.iter().map(|diagnostic| diagnostic.code).collect::<Vec<_>>(),
        vec![DiagnosticCode::GenericConstraintUnsatisfied],
        "{diagnostics:#?}"
    );
}

#[test]
fn type_tests_over_protocols_prove_subtype_narrow_flow_and_require_ground_targets() {
    let f = fixture(
        r#"
class Probe {
    Self.dynamicCheck(_ x: Dynamic) -> Int {
        if x is HasBalance {
            x.balance
        } else {
            0
        }
    }
    Self.unionCheck(_ x: Dynamic) -> Bool {
        x is (Int | HasBalance)
    }
    Self.negatedCheck(_ x: Dynamic) -> Bool {
        x is not HasBalance
    }
    Self.alwaysTrue(_ a: Account) -> Bool {
        a is HasBalance
    }
    Self.symbolicTarget<T>(_ x: Dynamic) -> Bool {
        x is protocol { get -> T }
    }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::TypeTestAlwaysTrue, 1);
    f.assert_diagnostic(DiagnosticCode::TypeTestMissingTypeWitness, 1);
}
