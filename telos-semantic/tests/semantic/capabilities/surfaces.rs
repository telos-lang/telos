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
fn protocol_coverage_projections_preserve_required_contracts() {
    let f = fixture(
        r#"
protocol Requested {
    balance -> Int
    optional flush() -> Unit
}
class Probe {
    Self.open(_ x: Account) -> OnlyBalance::Open { x }
    Self.cover(_ x: Account) -> Requested::Requirements::Open { x }
    Self.required(_ x: OnlyBalance) -> Requested::Requirements { x }
    Self.noPromotion(_ x: Requested::Requirements) -> OnlyBalance { x }
    Self.closed(_ x: Account) -> Requested::Requirements::Closed { x }
    Self.optional(_ x: HasBalance) -> Requested::Open { x }
    Self.missing(_ x: protocol {}) -> Requested::Requirements::Open { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 3);
}

#[test]
fn protocol_coverage_projection_normalization_laws() {
    let f = fixture(
        r#"
class Probe {
    Self.a(_ x: MaybeFlush::Open::Open) -> MaybeFlush::Open { x }
    Self.b(_ x: MaybeFlush::Closed::Closed) -> MaybeFlush::Closed { x }
    Self.c(_ x: MaybeFlush::Open::Closed) -> MaybeFlush::Closed { x }
    Self.d(_ x: MaybeFlush::Closed::Open) -> MaybeFlush::Open { x }
    Self.e(_ x: MaybeFlush::Requirements::Requirements) -> MaybeFlush::Requirements { x }
    Self.f(_ x: MaybeFlush::Requirements::Open) -> MaybeFlush::Open::Requirements { x }
    Self.g(_ x: MaybeFlush::Requirements::Closed) -> MaybeFlush::Closed::Requirements { x }
}
"#,
    );
    f.assert_no_error_diagnostics();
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
    assert!(
        publication
            .snapshot
            .trait_surfaces
            .iter_local()
            .all(|(declaration, _)| !declaration.module.project.is_universe())
    );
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

#[test]
fn nominal_bound_family_contract_survives_parameter_boundary() {
    let (analysis, module) = analyze_universe_client(
        r#"
from universe.callable.family import Family
protocol Read {
    read(_ value: Int) -> Int
}
protocol Balance {
    balance -> Int
}
class Meter {
    init Self() {}
    read(_ value: Int) -> Int { value }
    balance -> Int { 42 }
}
class Probe {
    Self.invoke(_ family: Family<Read>) -> Int { family(7) }
    Self.get(_ family: Family<Balance>) -> Int { family.get() }
    Self.run() -> Int {
        let meter = Meter()
        let read: Family<Read> = &meter.read(_)
        let balance: Family<Balance> = &meter.balance
        Probe.invoke(read) + Probe.get(balance)
    }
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
    let store = &analysis.snapshot.store;
    let references = analysis
        .snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.owner.module() == &module)
        .flat_map(|(_, body)| body.callable_reference_resolutions.values())
        .collect::<Vec<_>>();
    assert_eq!(references.len(), 2);
    for reference in references {
        let telos_semantic::checker::CallableReferenceResolutionKind::BoundFamily { family_type, .. } = &reference.kind else {
            panic!("expected bound Family");
        };
        assert!(
            telos_semantic::types::family::bound_family_fragment(store, *family_type).is_some(),
            "bound acquisition must retain selector-keyed nominal type"
        );
    }
}

#[test]
fn exact_rest_backed_acquisition_publishes_exact_nominal_family_fragment() {
    let (analysis, module) = analyze_universe_client(
        r#"
class Counter {
    init Self() {}
    count(*items: Int) -> Int { items.size }
}
let counter = Counter()
let family = &counter.count(_, _)
let result: Int = family(1, 2)
"#,
    );
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != telos_semantic::diagnostic::DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );

    let store = &analysis.snapshot.store;
    let references = analysis
        .snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.owner.module() == &module)
        .flat_map(|(_, body)| body.callable_reference_resolutions.values())
        .collect::<Vec<_>>();
    let reference = references.last().expect("exact rest-backed Family reference must resolve");
    let telos_semantic::checker::CallableReferenceResolutionKind::BoundFamily { family_type, .. } = &reference.kind else {
        panic!("expected bound Family");
    };
    assert!(
        telos_semantic::types::family::bound_family_fragment(store, *family_type).is_some(),
        "exact rest-backed acquisition must publish nominal Family<P>"
    );
}

#[test]
fn exact_whole_lane_family_acquisition_preserves_pointwise_signature() {
    let (analysis, module) = analyze_universe_client(
        r#"
class Target {
    init Self() {}
    accept(*args: *(Int, String)) -> Unit {}
}
let target = Target()
let family = &target.accept(_, _)
family(1, "name")
"#,
    );
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    assert!(
        diagnostics.iter().all(|d| d.severity != telos_semantic::diagnostic::DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
    let store = &analysis.snapshot.store;
    let reference = analysis
        .snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.owner.module() == &module)
        .flat_map(|(_, body)| body.callable_reference_resolutions.values())
        .find_map(|reference| match &reference.kind {
            telos_semantic::checker::CallableReferenceResolutionKind::BoundFamily { family_type, .. } => Some(*family_type),
            _ => None,
        })
        .expect("exact lane acquisition must resolve");
    let fragment = telos_semantic::types::family::bound_family_fragment(store, reference).expect("Family fragment");
    let telos_semantic::types::TypeData::Surface(row) = store.get(fragment) else {
        panic!("expected structural surface");
    };
    let row = store.surface_row(*row);
    assert!(row.rest_entries.is_empty());
    assert_eq!(row.entries.len(), 1);
    assert_eq!(row.entries[0].selector.encode(), "accept(_,_)");
    let telos_semantic::types::TypeData::Callable(call) = store.get(row.entries[0].arms[0].signature) else {
        panic!("expected exact callable");
    };
    assert_eq!(call.parameters.len(), 2);
    assert!(call.parameters.iter().all(|p| !p.is_rest()));
    assert_ne!(call.parameters[0].ty, call.parameters[1].ty, "lane elements must remain distinct");
}

#[test]
fn exact_whole_lane_family_acquisition_rejects_wrong_capture_shape() {
    let (analysis, module) = analyze_universe_client(
        r#"
class Target {
    init Self() {}
    accept(*args: *(Int, String)) -> Unit {}
}
let target = Target()
let family = &target.accept(_)
"#,
    );
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    assert!(
        diagnostics.iter().any(|d| d.code == DiagnosticCode::AssociatedFamilyTypeInvalid),
        "{diagnostics:#?}"
    );
    assert!(
        !analysis
            .snapshot
            .callable_analyses
            .iter()
            .filter(|(callable, _)| callable.owner.module() == &module)
            .flat_map(|(_, body)| body.callable_reference_resolutions.values())
            .any(|reference| matches!(&reference.kind, telos_semantic::checker::CallableReferenceResolutionKind::BoundFamily { .. }))
    );
}

#[test]
fn nominal_family_exact_activation_ignores_unrelated_symbolic_rest_entries() {
    let (analysis, module) = analyze_universe_client(
        r#"
from universe.callable.family import Family
protocol Mixed {
    read(_ value: Int) -> Int
    audit(*rest: Any) -> Any
}
class Probe {
    Self.invoke(_ family: Family<Mixed>) -> Int { family(7) }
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
fn nominal_bound_family_rejects_wrong_selector_and_unproven_activation() {
    let (analysis, module) = analyze_universe_client(
        r#"
from universe.callable.family import Family
protocol Read { read(_ value: Int) -> Int }
protocol Delete { delete(_ value: Int) -> Int }
protocol Maybe { optional read(_ value: Int) -> Int }
class Meter {
    init Self() {}
    read(_ value: Int) -> Int { value }
}
class Probe {
    Self.wrongBase(_ meter: Meter) -> Family<Delete> { &meter.read(_) }
    Self.missing(_ family: Family<Read>) -> Dynamic { family.get() }
    Self.optionalCall(_ family: Family<Maybe>) -> Dynamic { family(1) }
    Self.badArgument(_ family: Family<Read>) -> Dynamic { family("bad") }
}
"#,
    );
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    for (code, minimum) in [
        (DiagnosticCode::ReturnMismatch, 1),
        (DiagnosticCode::CallShapeMismatch, 2),
        (DiagnosticCode::ArgumentMismatch, 1),
    ] {
        assert!(
            diagnostics.iter().filter(|diagnostic| diagnostic.code == code).count() >= minimum,
            "missing {code:?}: {diagnostics:#?}"
        );
    }
}

#[test]
fn nominal_bound_family_does_not_flatten_multi_arm_routes() {
    let (analysis, module) = analyze_universe_client(
        r#"
base class Input {
    init Self() {}
}
class Narrow is Input {
    init Self() { super() }
}
class Router {
    init Self() {}
    route(_ value: Input) -> Int = 1
    route(_ value: Narrow) -> Int = 2
}
let router = Router()
let family = &router.route(_)
let general: Int = family(Input())
let narrow: Int = family(Narrow())
"#,
    );
    let diagnostics = analysis.snapshot.diagnostics_for(&module).unwrap_or(&[]);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != telos_semantic::diagnostic::DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
    let store = &analysis.snapshot.store;
    let references = analysis
        .snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.owner.module() == &module)
        .flat_map(|(_, body)| body.callable_reference_resolutions.values())
        .collect::<Vec<_>>();
    assert_eq!(references.len(), 1);
    let telos_semantic::checker::CallableReferenceResolutionKind::BoundFamily { family_type, .. } = &references[0].kind else {
        panic!("expected bound Family");
    };
    let fragment = telos_semantic::types::family::bound_family_fragment(store, *family_type).expect("multi-arm acquisition must publish nominal Family<P>");
    let telos_semantic::types::store::TypeData::Surface(row_id) = store.get(fragment) else {
        panic!("Family<P> fragment must be a surface");
    };
    let row = store.surface_row(*row_id);
    assert_eq!(row.entries.len(), 1);
    assert_eq!(
        row.entries[0].arms.len(),
        2,
        "multi-arm route must preserve correlated arms instead of flattening them"
    );
}

#[test]
fn authored_protocol_rest_sends_use_declared_capture_contracts() {
    let f = fixture(
        r#"
protocol RestRoutes {
    pos(*items: Int) -> Int
    lab(**items: Int) -> Int
    split(_ first: Int, *items: Int, mode m: Int, **options: Int) -> Int
    complete(***items: Int) -> Int
    ...
}
class RestTarget {
    init Self() {}
    pos(*items: Int) -> Int { 1 }
    lab(**items: Int) -> Int { 2 }
    split(_ first: Int, *items: Int, mode m: Int, **options: Int) -> Int { 3 }
    complete(***items: Int) -> Int { 4 }
}
class RestProbe {
    Self.cast(_ x: RestTarget) -> RestRoutes { x }
    Self.run(_ x: RestRoutes) -> Int {
        x.pos() + x.pos(1, 2) + x.lab(option: 1) + x.split(1, 2, mode: 3, other: 4) + x.complete(1, option: 2)
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn declared_protocol_rest_preserves_open_pack_value_contracts() {
    let f = fixture(
        r#"
protocol PackRoutes {
    pos(*items: Int) -> Int
    lab(**items: Int) -> Int
    complete(***items: Int) -> Int
    finite(***items: ***(Int, String)) -> Int
    ...
}
class PackTarget {
    pos(*items: Int) -> Int { 1 }
    lab(**items: Int) -> Int { 2 }
    complete(***items: Int) -> Int { 3 }
    finite(***items: ***(Int, String)) -> Int { 4 }
}
class PackProbe {
    Self.cast(_ x: PackTarget) -> PackRoutes { x }
    Self.run(_ x: PackRoutes) -> Int {
        x.pos(1, 2) + x.lab(option: 1) + x.complete(1, option: 2) + x.finite(1, "ok")
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn declared_protocol_rest_rejects_incompatible_pack_products() {
    let f = fixture(
        r#"
protocol PackRoutes {
    complete(***items: Int) -> Int
    finite(***items: ***(Int, String)) -> Int
    ...
}
class PackProbe {
    Self.badElement(_ x: PackRoutes) -> Int { x.complete("bad") }
    Self.badArity(_ x: PackRoutes) -> Int { x.finite(1) }
}
"#,
    );
    assert!(f.analysis.snapshot.has_errors());
}

#[test]
fn declared_protocol_rest_covers_cross_layout_and_finite_exact_implementations() {
    let f = fixture(
        r#"
protocol Complete {
    collect(***items: Int) -> Int
    ...
}
protocol Split {
    collect(*items: Int, **options: Int) -> Int
    ...
}
protocol Finite {
    finite(***items: ***(Int, String)) -> Int
    ...
}
class SplitTarget {
    collect(*items: Int, **options: Int) -> Int { 1 }
}
class CompleteTarget {
    collect(***items: Int) -> Int { 2 }
}
class ExactTarget {
    finite(_ first: Int, _ second: String) -> Int { 3 }
}
class Probe {
    Self.asComplete(_ x: SplitTarget) -> Complete { x }
    Self.asSplit(_ x: CompleteTarget) -> Split { x }
    Self.asFinite(_ x: ExactTarget) -> Finite { x }
    Self.run(_ x: Finite) -> Int { x.finite(1, "ok") }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn nominal_behavioral_projection_specializes_inherited_rest_and_self() {
    let f = fixture(
        r#"
base class RestParent<T> {
    collect(_ first: T, *items: T) -> T { first }
    identity() -> Self { self }
}
base class RestMiddle<T> is RestParent<Opt<T>> {}
class RestLeaf<T> is RestMiddle<T> {}
protocol Expected {
    collect(_ first: Opt<Int>, *items: Opt<Int>) -> Opt<Int>
    identity() -> RestLeaf<Int>
    ...
}
class Probe {
    Self.cast(_ x: RestLeaf<Int>) -> Expected { x }
    Self.run(_ x: Expected, _ item: Opt<Int>) -> Opt<Int> { x.collect(item, item) }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn nominal_behavioral_projection_does_not_treat_unavailable_public_routes_as_absent() {
    let f = fixture(
        r#"
class GenericTarget {
    probe<T>(_ value: T) -> Int { 1 }
    collect<T>(*items: T) -> Int { 2 }
    known() -> Int { 3 }
}
protocol MaybeProbe { optional probe(_ value: Int) -> String; ... }
protocol MaybeCollect { optional collect(*items: Int) -> String; ... }
protocol Known { known() -> Int; ... }
class Probe {
    Self.badExact(_ x: GenericTarget) -> MaybeProbe { x }
    Self.badRest(_ x: GenericTarget) -> MaybeCollect { x }
    Self.badClosed(_ x: GenericTarget) -> protocol { known() -> Int } { x }
    Self.good(_ x: GenericTarget) -> Known { x }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::ReturnMismatch, 3);
}

#[test]
fn nominal_behavioral_projection_preserves_certified_exact_arm_correlation() {
    let f = fixture(
        r#"
base class RouteInput {}
class RouteNarrow is RouteInput {}
class RouteTarget {
    route(_ value: RouteInput) -> Any { 1 }
    route(_ value: RouteNarrow) -> Int { 2 }
}
protocol NarrowRoute { route(_ value: RouteNarrow) -> Int; ... }
class Probe {
    Self.cast(_ x: RouteTarget) -> NarrowRoute { x }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn inherited_typed_rest_contribution_preserves_parent_contracts() {
    let f = fixture(
        r#"
base class Input {}
base class Narrow is Input {}
class Narrowest is Narrow {}
base class Parent {
    route(_ x: Input, *items: Int) -> Any { 1 }
    route(_ x: Narrow, *items: Int) -> Int { 2 }
}
class Child is Parent {
    route(_ x: Narrowest, *items: Int) -> Int { 3 }
}
protocol Broad {
    route(_ x: Input, *items: Int) -> Any
    ...
}
protocol Specific {
    route(_ x: Narrow, *items: Int) -> Int
    ...
}
class Probe {
    Self.broad(_ x: Child) -> Broad { x }
    Self.specific(_ x: Child) -> Specific { x }
    Self.run(_ x: Child) -> Int { x.route(Narrowest(), 1, 2) }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn inherited_typed_rest_contribution_does_not_bypass_route_or_ordinary_override_checks() {
    let ordinary = fixture(
        r#"
base class Input {}
class Narrow is Input {}
base class Parent {
    route(_ x: Input, *items: Int) -> Int { 1 }
}
class Child is Parent {
    route(_ x: Narrow, *items: Int) -> Int { 2 }
}
"#,
    );
    ordinary.assert_diagnostic(DiagnosticCode::IncompatibleOverride, 1);
    let route = fixture(
        r#"
base class Input {}
base class Narrow is Input {}
class Narrowest is Narrow {}
base class Parent {
    route(_ x: Input, *items: Int) -> Int { 1 }
    route(_ x: Narrow, *items: Int) -> Int { 2 }
}
class Child is Parent {
    route(_ x: Narrowest, *items: Int) -> String { "bad" }
}
"#,
    );
    // The new arm violates the result contract of both inherited arms.
    route.assert_diagnostic(DiagnosticCode::RouteNonMonotoneResult, 2);
}

/// PROT-NOT-CONFORMANCE, PROXY-NOT-TARGET-NOMINAL: a surface promises
/// selectors. The conformances of the type it came from stay behind.
#[test]
fn a_surface_neither_packs_nor_dispatches_its_subjects_conformance() {
    use telos_semantic::identity::DispatchSide;
    let source = |parameter: &str| {
        format!(
            r#"
trait Shown {{ shown() -> String }}
class Label {{ init Self() {{}} own -> String {{ "own" }} }}
impl Shown for Label {{ shown() -> String {{ "shown" }} }}
class Probe {{
    Self.packed(_ value: {parameter}) -> any Shown {{ value }}
    Self.sent(_ value: {parameter}) -> String {{ value.shown() }}
    Self.own(_ value: {parameter}) -> String {{ value.own }}
}}
"#
        )
    };
    let nominal = Fixture::new(&source("Label"));
    nominal.assert_no_error_diagnostics();
    assert!(nominal.callable("Probe", "sent", DispatchSide::Class).expressions.values().any(|site| site.trait_dispatch.is_some()));

    let surface = Fixture::new(&source("Label::Surface"));
    assert_eq!(surface.diagnostics(DiagnosticCode::ReturnMismatch).len(), 1);
    assert!(surface.callable("Probe", "sent", DispatchSide::Class).expressions.values().all(|site| site.trait_dispatch.is_none()));
    let own = surface.callable("Probe", "own", DispatchSide::Class);
    assert!(own.expressions.values().any(|site| site.callable.is_some()));
}
