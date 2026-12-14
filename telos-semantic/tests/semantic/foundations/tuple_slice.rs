use crate::semantic::incremental::support::single_module_input;
use crate::semantic::support::Fixture;
use telos_modules::{ModuleComponent, ModuleId, ModulePath};
use telos_semantic::SemanticWorkspaceSession;
use telos_semantic::core_surface::tuple_calls::{CanonicalTupleCallOperation, TupleAtKeyOrigin, TupleAtSourceKey, TupleObservedResult};
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::TypeId;
use telos_semantic::types::store::{AnonymousTupleRemainder, TypeData, TypeStore};
use telos_semantic::types::tuple_calculus::Observation;

fn remainder_has_projection(store: &TypeStore, rem: AnonymousTupleRemainder) -> bool {
    match rem {
        AnonymousTupleRemainder::None | AnonymousTupleRemainder::Unconstrained => false,
        AnonymousTupleRemainder::Typed(t) => contains_type_member_projection(store, t),
    }
}

fn contains_type_member_projection(store: &TypeStore, ty: TypeId) -> bool {
    match store.get(ty) {
        TypeData::TypeMemberProjection { .. } => true,
        TypeData::Tuple(tuple) => {
            tuple.elements.iter().any(|e| contains_type_member_projection(store, e.ty))
                || remainder_has_projection(store, tuple.positional_remainder)
                || remainder_has_projection(store, tuple.labeled_remainder)
        }
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|m| contains_type_member_projection(store, *m)),
        TypeData::Applied { origin, arguments } => {
            contains_type_member_projection(store, *origin)
                || arguments.iter().any(|arg| match arg {
                    telos_semantic::types::store::StaticArgument::Term(t) => contains_type_member_projection(store, *t),
                    _ => false,
                })
        }
        TypeData::OpenTypePack { fixed, remainder } => {
            fixed.iter().any(|t| contains_type_member_projection(store, *t)) || remainder_has_projection(store, *remainder)
        }
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            fixed.iter().any(|e| contains_type_member_projection(store, e.element)) || remainder_has_projection(store, *remainder)
        }
        TypeData::TupleFromPacks { positionals, labeled } => {
            contains_type_member_projection(store, *positionals) || contains_type_member_projection(store, *labeled)
        }
        _ => false,
    }
}

#[test]
fn stable_tuple_g4c_slice_narrowing_and_observations() {
    let fixture = Fixture::new(
        r#"
const End: Int = 2

data Dead(_ impossible: Never)

class Probe {
  Self.whole(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[..] }
  Self.wholeExplicit(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[0..3] }
  Self.wholeNeg(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[..=-1] }
  Self.emptyDesc(_ t: (Int, ready: Bool, name: String)) -> Unit { t[2..1] }
  Self.emptyOob(_ t: (Int, ready: Bool, name: String)) -> Unit { t[5..10] }
  Self.prefix(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..2] }
  Self.prefixSigned(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[+0..+2] }
  Self.suffixInc(_ t: (Int, ready: Bool, name: String)) -> (ready: Bool, name: String) { t[1..=2] }
  Self.negMid(_ t: (Int, ready: Bool, name: String)) -> (ready: Bool,) { t[-2..-1] }
  Self.negTail(_ t: (Int, ready: Bool, name: String)) -> (name: String,) { t[-1..] }
  Self.negParen(_ t: (Int, ready: Bool, name: String)) -> (name: String,) { t[-(1)..] }
  Self.bigWhole(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool, name: String) { t[0..999999999999999999999999999999] }
  Self.bigEmpty(_ t: (Int, ready: Bool, name: String)) -> Unit { t[-999999999999999999999999999999..0] }
  Self.constEnd(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..End] }
  Self.staticParamEnd<N: Int>(_ t: (Int, ready: Bool, name: String)) -> (*: Int | Bool | String, **: Bool | String) { t[0..N] }
  Self.floatExact(_ t: (Int, ready: Bool, name: String)) -> (*: Int | Bool | String, **: Bool | String) { t[0..2.0] }
  Self.floatFrac(_ t: (Int, ready: Bool, name: String)) -> (*: Int | Bool | String, **: Bool | String) { t[0.5..1.5] }
  Self.runtimeRange(_ t: (Int, ready: Bool, name: String), _ r: Range) -> (*: Int | Bool | String, **: Bool | String) { t[r] }
  Self.openPrefix(_ t: (Int, *: String, ready: Bool)) -> (Int,) { t[0..1] }
  Self.openEmpty(_ t: (Int, *: String, ready: Bool)) -> Unit { t[0..0] }
  Self.openWhole(_ t: (Int, *: String, ready: Bool)) -> (Int, *: String, ready: Bool) { t[..] }
  Self.closedEmptyTail(_ t: (Int, *: Dead)) -> (Int,) { t[..] }
  Self.unionSlice(_ t: (Int, Bool) | (String, Float)) -> (*: Int | Bool) | (*: String | Float) { t[0..1] }
  Self.genericHead<T, U>(_ t: (T, U)) -> (T,) { t[0..1] }
  Self.uninhabitedEmpty(_ t: (Never,)) -> Never { t[0..0] }
  Self.uninhabitedWhole(_ t: (Never,)) -> Never { t[..] }
  Self.uninhabitedRuntime(_ t: (Never,), _ r: Range) -> Never { t[r] }
  Self.mutableLocal() -> (Int, ready: Bool) {
    let mut t = (7, ready: true, name: "telos")
    t[0..2]
  }
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "unexpected semantic diagnostics: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );
    let store = &fixture.analysis.snapshot.store;

    // Verify exact RangeSlice observations and mandatory executable requirement on narrowed sites.
    for (method, syntax) in [
        ("prefix", "t[0..2]"),
        ("prefixSigned", "t[+0..+2]"),
        ("suffixInc", "t[1..=2]"),
        ("negMid", "t[-2..-1]"),
        ("negTail", "t[-1..]"),
        ("negParen", "t[-(1)..]"),
        ("bigWhole", "t[0..999999999999999999999999999999]"),
        ("constEnd", "t[0..End]"),
        ("openPrefix", "t[0..1]"),
        ("closedEmptyTail", "t[..]"),
        ("genericHead", "t[0..1]"),
    ] {
        let body = fixture.callable("Probe", method, DispatchSide::Class);
        let expr = fixture.expression(body, syntax);
        let obs = expr
            .tuple_at_source_observation
            .as_ref()
            .unwrap_or_else(|| panic!("missing TupleAtSourceObservation for {method} ({syntax})"));
        assert_eq!(obs.contract().operation(), CanonicalTupleCallOperation::RangeSlice, "{method}");
        assert!(matches!(obs.key(), TupleAtSourceKey::ExactRange { .. }), "{method}: {:?}", obs.key());
        assert!(
            matches!(obs.observed_result(), Some(Observation::Resolved(TupleObservedResult::Slice(_)))),
            "{method}: {:?}",
            obs.observed_result()
        );
        assert!(obs.requires_executable_result(), "{method} must require executable RangeSlice site");
        let published = expr.knowledge.ty().expect("published type");
        assert!(!contains_type_member_projection(store, published), "{method} leaked TypeMemberProjection");
    }

    // Verify ModuleConstant origin on `constEnd`.
    {
        let body = fixture.callable("Probe", "constEnd", DispatchSide::Class);
        let obs = fixture.expression(body, "t[0..End]").tuple_at_source_observation.as_ref().unwrap();
        let TupleAtSourceKey::ExactRange { lower, upper, inclusive } = obs.key() else {
            panic!("expected ExactRange");
        };
        assert!(!inclusive);
        assert!(matches!(lower.as_ref().map(|e| &e.origin), Some(TupleAtKeyOrigin::Literal)));
        assert!(matches!(upper.as_ref().map(|e| &e.origin), Some(TupleAtKeyOrigin::ModuleConstant(_))));
    }

    // Verify union receiver narrows via memberwise distribution to `(Int,) | (String,)` without leaked projection.
    {
        let body = fixture.callable("Probe", "unionSlice", DispatchSide::Class);
        let expr = fixture.expression(body, "t[0..1]");
        let published = expr.knowledge.ty().expect("unionSlice published type");
        assert!(
            matches!(store.get(published), TypeData::Union(_)),
            "expected union slice result, got {:?}",
            store.get(published)
        );
        assert!(!contains_type_member_projection(store, published));
    }

    // Verify `staticParamEnd` -> UnavailableStatic (not narrowed, normalized envelope).
    {
        let body = fixture.callable("Probe", "staticParamEnd", DispatchSide::Class);
        let expr = fixture.expression(body, "t[0..N]");
        let obs = expr.tuple_at_source_observation.as_ref().unwrap();
        assert_eq!(obs.key(), &TupleAtSourceKey::UnavailableStatic);
        assert!(!obs.requires_executable_result());
        assert!(!contains_type_member_projection(store, expr.knowledge.ty().unwrap()));
    }

    // Verify floats & runtime Range -> Runtime (not narrowed, normalized envelope).
    for (method, syntax) in [("floatExact", "t[0..2.0]"), ("floatFrac", "t[0.5..1.5]"), ("runtimeRange", "t[r]")] {
        let body = fixture.callable("Probe", method, DispatchSide::Class);
        let expr = fixture.expression(body, syntax);
        let obs = expr.tuple_at_source_observation.as_ref().unwrap();
        assert_eq!(obs.key(), &TupleAtSourceKey::Runtime, "{method}");
        assert!(!obs.requires_executable_result(), "{method}");
        assert!(
            !contains_type_member_projection(store, expr.knowledge.ty().unwrap()),
            "{method} leaked projection"
        );
    }

    // Verify uninhabited receivers narrow to Never across exact AND runtime ranges.
    for (method, syntax) in [("uninhabitedEmpty", "t[0..0]"), ("uninhabitedWhole", "t[..]"), ("uninhabitedRuntime", "t[r]")] {
        let body = fixture.callable("Probe", method, DispatchSide::Class);
        let expr = fixture.expression(body, syntax);
        assert_eq!(expr.knowledge.ty(), Some(store.never()), "{method} must narrow to Never");
    }

    // Verify mutable receiver retains narrowing.
    {
        let body = fixture.callable("Probe", "mutableLocal", DispatchSide::Class);
        let expr = fixture.expression(body, "t[0..2]");
        let obs = expr.tuple_at_source_observation.as_ref().unwrap();
        assert!(obs.slice_result().is_some());
        assert_eq!(
            expr.knowledge.ty(),
            obs.slice_result().and_then(|r| match r {
                Observation::Resolved(s) => Some(s.result()),
                _ => None,
            })
        );
    }
}

#[test]
fn stable_tuple_g4c_const_endpoint_incremental_invalidation() {
    let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("slice_const_inc").unwrap()]));
    let rev1 = r#"
const End: Int = 2
class Probe {
  Self.prefix(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..End] }
}
"#;
    let rev2 = r#"
const End: Int = 1
class Probe {
  Self.prefix(_ t: (Int, ready: Bool, name: String)) -> (Int, ready: Bool) { t[0..End] }
}
"#;
    let rev3 = r#"
const End: Int = 1
class Probe {
  Self.prefix(_ t: (Int, ready: Bool, name: String)) -> (Int,) { t[0..End] }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    for (idx, (src, expect_errors)) in [(rev1, false), (rev2, true), (rev3, false), (rev1, false)].into_iter().enumerate() {
        let make = || single_module_input(module.clone(), src, idx as u64 + 1);
        let warm = session.update(make()).expect("warm update");
        let cold = SemanticWorkspaceSession::new().update(make()).expect("cold update");
        assert_eq!(warm.snapshot.has_errors(), expect_errors, "warm rev {idx}: {:?}", warm.snapshot.diagnostics);
        assert_eq!(cold.snapshot.has_errors(), expect_errors, "cold rev {idx}: {:?}", cold.snapshot.diagnostics);
    }
}

#[test]
fn stable_tuple_g4c_open_tail_generic_calculus_and_projection() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.elem<K>(_ x: (*: K)::Element) -> K { x }
  Self.openId<K>(_ t: (*: (*: K)::Element)) -> (*: K) { t }
  Self.first<K>(_ t: (Int, *: K)) -> Option<Int> { t.at(0) }
  Self.head<K>(_ t: (Int, *: K)) -> (Int,) { t[0..1] }
  Self.tail<K>(_ t: (Int, *: K)) -> (*: K) { t[1..] }
  Self.genericAt<T>(_ t: (T, Int)) -> Option<T> { t.at(0) }
  Self.neverAt(_ t: (Never, Int)) -> Option<Never> { t.at(0) }
  Self.symbolicAt1<K>(_ t: (Int, *: K)) -> Option<(Int, *: K)::At<1>> { t.at(1) }
}
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "unexpected semantic diagnostics for open-tail calculus: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );

    // `(Int, *: K).at(1)` must remain symbolic (not falsely narrowed to `Option<K>`),
    // because `*: K` may be empty!
    let sym_body = fixture.callable("Probe", "symbolicAt1", DispatchSide::Class);
    let sym_expr = fixture.expression(sym_body, "t.at(1)");
    let obs = sym_expr
        .tuple_at_source_observation
        .as_ref()
        .unwrap_or_else(|| panic!("missing observation for t.at(1): {sym_expr:#?}"));
    assert!(
        matches!(obs.observed_result(), Some(Observation::Symbolic)),
        "expected (Int, *: K).at(1) to remain Symbolic, got {:?}",
        obs.observed_result()
    );
}

#[test]
fn stable_tuple_g6_static_tuple_slicing_and_indexing() {
    let fixture = Fixture::new(
        r#"
const BASE: (Int, Int, ready: Bool, name: String) = (10, 20, ready: true, name: "telos")
const SLICE: (Int, ready: Bool) = BASE[1..3]
const WHOLE: (Int, Int, ready: Bool, name: String) = BASE[0..]
const EMPTY: Unit = BASE[2..1]
const POS0: Int = BASE[0]
const NEG1: String = BASE[-1]
const READY: Bool = BASE[#ready]
const AT1: Option<Int> = BASE.at(1)
const AT_MISS: Option<Never> = BASE.at(99)
const GET_READY: Option<Bool> = BASE.get(#ready)
const GET_MISS: Option<Never> = BASE.get(#missing)
"#,
    );
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "unexpected diagnostics for static Tuple slicing and indexing: {:#?}",
        fixture.analysis.snapshot.diagnostics
    );
}
