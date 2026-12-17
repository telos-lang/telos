//! Spec 41 10-case incremental edit/reuse/invalidation matrix and Control D
//! canonical static-tuple slice & fan-in parity tests.

use super::support;
use std::sync::Arc;
use telos_common::selector::SelectorBase;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::db::fingerprint::static_constant_product_fingerprint;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::{SemanticWorkspaceSession, SemanticWorkspaceUpdate};
use telos_semantic::snapshot::SemanticSnapshot;
use telos_semantic::static_constant::StaticConstantId;
use telos_semantic::static_value::{StaticInt, StaticValueData, StaticValueRef, StaticValueStore};
use telos_semantic::types::relation::{MapTypeHierarchy, is_subtype};
use telos_semantic::types::store::TypeStore;
use telos_semantic::types::store::artifact::TypeExportContext;

fn test_module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    )
}

fn registered_query_projects() -> (tempfile::TempDir, telos_modules::ProjectUniverse) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("main.telos"), "const A: Int = 1\n").unwrap();
    let mut projects = telos_modules::ProjectUniverse::new();
    let id = projects.load_synthetic_root("test", root.path(), "main").unwrap();
    assert_eq!(id, ResolvedProjectId::from_raw(1));
    (root, projects)
}

thread_local! {
    static TUPLE_FIXTURE_PROJECT: (tempfile::TempDir, telos_modules::ProjectUniverse) = registered_query_projects();
}

fn single_input(module: ModuleId, source: &str, generation: u64) -> telos_semantic::workspace::SemanticWorkspaceInput {
    let input = support::single_module_input(module, source, generation);
    let mut linked = (*input.linked).clone();
    TUPLE_FIXTURE_PROJECT.with(|(_, projects)| {
        linked.universe = Arc::new(projects.clone());
    });
    telos_semantic::workspace::SemanticWorkspaceInput::new(Arc::new(linked), input.sources, generation)
}

fn callable_id(snapshot: &SemanticSnapshot, module: &ModuleId, owner: &str, name: &str, side: DispatchSide) -> CallableId {
    let owner = DeclarationId::new(module.clone(), owner.into());
    snapshot
        .callable_signatures
        .iter()
        .map(|(callable, _)| callable)
        .find(|callable| {
            callable.owner == owner
                && callable.side == side
                && matches!(&callable.selector.base, SelectorBase::Named(base) if base == name)
        })
        .cloned()
        .unwrap_or_else(|| panic!("missing callable {owner:?}.{name} on {side:?}"))
}

fn assert_cold_parity(module: &ModuleId, source_after: &str, warm: &SemanticWorkspaceUpdate) {
    let mut cold = SemanticWorkspaceSession::new();
    let rebuilt = cold
        .update(single_input(module.clone(), source_after, 1))
        .expect("cold analysis must succeed");
    assert_eq!(
        warm.snapshot.diagnostics, rebuilt.snapshot.diagnostics,
        "warm incremental diagnostics must match cold analysis"
    );
    assert_eq!(
        warm.snapshot.callable_analyses.len(),
        rebuilt.snapshot.callable_analyses.len(),
        "warm and cold callable analysis counts must agree"
    );
    for (id, warm_analysis) in warm.snapshot.callable_analyses.iter() {
        let cold_analysis = rebuilt
            .snapshot
            .callable_analyses
            .get(id)
            .unwrap_or_else(|| panic!("cold snapshot missing callable {id:?}"));
        assert_eq!(
            warm_analysis.dependency_fingerprint, cold_analysis.dependency_fingerprint,
            "warm and cold dependency_fingerprint must agree for {id:?}"
        );
        assert_eq!(
            warm_analysis.status, cold_analysis.status,
            "warm and cold status must agree for {id:?}"
        );
    }
}

#[test]
fn case_01_to_04_positive_reuse_matrix_on_tuple_programs() {
    let module = test_module();
    let base_source = r#"
class TupleUser {
  Self.pair() -> (Int, String) { (1, "ok") }
  Self.consume(_ p: (Int, String)) -> Int { p[0] }
  Self.sibling(_ x: Int) -> Int { x + 1 }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), base_source, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "initial errors: {:?}", u1.snapshot.diagnostics);
    let consume_id = callable_id(&u1.snapshot, &module, "TupleUser", "consume", DispatchSide::Class);
    let sibling_id = callable_id(&u1.snapshot, &module, "TupleUser", "sibling", DispatchSide::Class);
    let consume_1 = u1.snapshot.callable_analyses.get(&consume_id).expect("consume 1").clone();

    // Case 1: No-change edit -> direct reuse of all callables
    let u2 = session.update(single_input(module.clone(), base_source, 2)).expect("no-change");
    assert!(!u2.snapshot.has_errors());
    assert!(u2.stats.callable_bodies_reused > 0, "no-change must reuse callable bodies");
    assert_eq!(u2.stats.callable_bodies_recomputed, 0, "no-change must not recompute bodies");
    let consume_2 = u2.snapshot.callable_analyses.get(&consume_id).expect("consume 2").clone();
    assert!(Arc::ptr_eq(&consume_1, &consume_2), "no-change must preserve Arc identity");
    assert_cold_parity(&module, base_source, &u2);

    // Case 2: Body-only edit on sibling -> TupleUser.consume is reused
    let body_only_source = r#"
class TupleUser {
  Self.pair() -> (Int, String) { (1, "ok") }
  Self.consume(_ p: (Int, String)) -> Int { p[0] }
  Self.sibling(_ x: Int) -> Int { x + 2 }
}
"#;
    let u3 = session
        .update(single_input(module.clone(), body_only_source, 3))
        .expect("body-only");
    assert!(!u3.snapshot.has_errors());
    assert!(u3.stats.callable_bodies_reused > 0, "body-only edit must reuse unaffected callables");
    assert!(u3.stats.callable_bodies_recomputed > 0, "body-only edit must recompute edited sibling");
    let consume_3 = u3.snapshot.callable_analyses.get(&consume_id).expect("consume 3").clone();
    assert!(Arc::ptr_eq(&consume_2, &consume_3), "unaffected tuple consumer must be directly reused");
    let sibling_2 = u2.snapshot.callable_analyses.get(&sibling_id).expect("sibling 2");
    let sibling_3 = u3.snapshot.callable_analyses.get(&sibling_id).expect("sibling 3");
    assert!(!Arc::ptr_eq(sibling_2, sibling_3), "edited sibling must recompute");
    assert_cold_parity(&module, body_only_source, &u3);

    // Case 3: Unrelated declaration/tuple edit -> TupleUser.consume is reused
    let unrelated_source = r#"
class Extra {
  Self.extra() -> (Bool, Int) { (true, 9) }
}

class TupleUser {
  Self.pair() -> (Int, String) { (1, "ok") }
  Self.consume(_ p: (Int, String)) -> Int { p[0] }
  Self.sibling(_ x: Int) -> Int { x + 2 }
}
"#;
    let u4 = session
        .update(single_input(module.clone(), unrelated_source, 4))
        .expect("unrelated");
    assert!(!u4.snapshot.has_errors());
    assert!(u4.stats.callable_bodies_reused > 0, "unrelated edit must reuse existing callables");
    let consume_4 = u4.snapshot.callable_analyses.get(&consume_id).expect("consume 4").clone();
    assert_eq!(
        consume_3.dependency_fingerprint, consume_4.dependency_fingerprint,
        "unrelated edit must preserve tuple consumer dependency fingerprint"
    );
    assert_cold_parity(&module, unrelated_source, &u4);

    // Case 4: Layout-only / whitespace relocation edit -> semantic authority preserved
    let relocated_source = r#"
class Extra {
  Self.extra() -> (Bool, Int) { (true, 9) }
}


class TupleUser {
  Self.pair() -> (Int, String) { (1, "ok") }

  Self.consume(_ p: (Int, String)) -> Int { p[0] }
  Self.sibling(_ x: Int) -> Int { x + 2 }
}
"#;
    let u5 = session
        .update(single_input(module.clone(), relocated_source, 5))
        .expect("layout-only");
    assert!(!u5.snapshot.has_errors());
    assert!(u5.stats.callable_bodies_reused > 0, "layout-only edit must reuse callables");
    let consume_5 = u5.snapshot.callable_analyses.get(&consume_id).expect("consume 5").clone();
    support::assert_relocated_body(&consume_4, &consume_5, &u4.snapshot, &u5.snapshot);
    assert_cold_parity(&module, relocated_source, &u5);
}

#[test]
fn case_05_tuple_label_and_order_change_invalidates_dependent_and_reuses_unrelated() {
    let module = test_module();
    let before = r#"
type Pair = (a: Int, b: String)

class Consumer {
  Self.read(_ p: Pair) -> Int { p.a }
  Self.unrelated() -> Int { 7 }
}
"#;
    let after = r#"
type Pair = (b: String, a: Int)

class Consumer {
  Self.read(_ p: Pair) -> Int { p.a }
  Self.unrelated() -> Int { 7 }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), before, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "initial errors: {:?}", u1.snapshot.diagnostics);
    let read_id = callable_id(&u1.snapshot, &module, "Consumer", "read", DispatchSide::Class);
    let unrelated_id = callable_id(&u1.snapshot, &module, "Consumer", "unrelated", DispatchSide::Class);
    let read_1 = u1.snapshot.callable_analyses.get(&read_id).unwrap().clone();
    let unrelated_1 = u1.snapshot.callable_analyses.get(&unrelated_id).unwrap().clone();

    let u2 = session.update(single_input(module.clone(), after, 2)).expect("after");
    assert!(!u2.snapshot.has_errors(), "after errors: {:?}", u2.snapshot.diagnostics);
    assert!(u2.stats.callable_bodies_recomputed > 0);
    assert!(u2.stats.callable_bodies_reused > 0);
    let read_2 = u2.snapshot.callable_analyses.get(&read_id).unwrap();
    let unrelated_2 = u2.snapshot.callable_analyses.get(&unrelated_id).unwrap();
    assert!(!Arc::ptr_eq(&read_1, read_2), "reordered labeled tuple must recompute dependent reader");
    assert!(Arc::ptr_eq(&unrelated_1, unrelated_2), "unrelated callable must be reused");
    assert_cold_parity(&module, after, &u2);
}

#[test]
fn case_06_tuple_tail_change_invalidates_dependent_and_reuses_unrelated() {
    let module = test_module();
    let before = r#"
class Unrelated {
  Self.value() -> Int { 11 }
}

class Consumer {
  Self.accept(_ p: (*: Int, a: Int)) -> Int { p.a }
}
"#;
    let after = r#"
class Unrelated {
  Self.value() -> Int { 11 }
}

class Consumer {
  Self.accept(_ p: (a: Int, **: String)) -> Int { p.a }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), before, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "initial errors: {:?}", u1.snapshot.diagnostics);
    let accept_id = callable_id(&u1.snapshot, &module, "Consumer", "accept", DispatchSide::Class);
    let unrelated_id = callable_id(&u1.snapshot, &module, "Unrelated", "value", DispatchSide::Class);
    let accept_1 = u1.snapshot.callable_analyses.get(&accept_id).unwrap().clone();
    let unrelated_1 = u1.snapshot.callable_analyses.get(&unrelated_id).unwrap().clone();

    let u2 = session.update(single_input(module.clone(), after, 2)).expect("after");
    assert!(!u2.snapshot.has_errors(), "after errors: {:?}", u2.snapshot.diagnostics);
    assert!(u2.stats.callable_bodies_recomputed > 0);
    assert!(u2.stats.callable_bodies_reused > 0);
    let accept_2 = u2.snapshot.callable_analyses.get(&accept_id).unwrap();
    let unrelated_2 = u2.snapshot.callable_analyses.get(&unrelated_id).unwrap();
    assert!(!Arc::ptr_eq(&accept_1, accept_2), "tuple tail change must invalidate dependent callable");
    assert!(Arc::ptr_eq(&unrelated_1, unrelated_2), "unrelated callable must be reused");
    assert_cold_parity(&module, after, &u2);
}

#[test]
fn case_07_const_key_value_change_with_identical_type_invalidates_tuple_at() {
    let module = test_module();
    let before = r#"
const Key: Int = 0

class Consumer {
  Self.pick(_ p: (Int, String)) -> Int { p[Key] }
  Self.unrelated() -> Int { 5 }
}
"#;
    let after = r#"
const Key: Int = 1

class Consumer {
  Self.pick(_ p: (Int, String)) -> Int { p[Key] }
  Self.unrelated() -> Int { 5 }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), before, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "Key=0 must check cleanly: {:?}", u1.snapshot.diagnostics);
    let pick_id = callable_id(&u1.snapshot, &module, "Consumer", "pick", DispatchSide::Class);
    let unrelated_id = callable_id(&u1.snapshot, &module, "Consumer", "unrelated", DispatchSide::Class);
    let pick_1 = u1.snapshot.callable_analyses.get(&pick_id).unwrap().clone();
    let unrelated_1 = u1.snapshot.callable_analyses.get(&unrelated_id).unwrap().clone();

    // Key=1 has identical type `Int` but selects slot 1 (`String`), so `pick` must recompute and fail return check!
    let u2 = session.update(single_input(module.clone(), after, 2)).expect("after");
    assert!(u2.snapshot.has_errors(), "Key=1 selects String for -> Int and must produce diagnostic");
    assert!(u2.stats.callable_bodies_recomputed > 0);
    let pick_2 = u2.snapshot.callable_analyses.get(&pick_id).unwrap();
    let unrelated_2 = u2.snapshot.callable_analyses.get(&unrelated_id).unwrap();
    assert!(!Arc::ptr_eq(&pick_1, pick_2), "const key value change must invalidate Tuple.at consumer");
    assert!(Arc::ptr_eq(&unrelated_1, unrelated_2), "unrelated callable must be reused");
    assert_cold_parity(&module, after, &u2);
}

#[test]
fn case_08_adding_behavioral_getter_invalidates_dispatch_while_preserving_ordinal_facts() {
    let module = test_module();
    let before = r#"
class Consumer {
  Self.useBox(_ b: Box) -> Int { b.tag() }
  Self.ordinalTuple(_ t: (Int, String)) -> Int { t[0] }
}

class Box {
  tag() -> Int { 1 }
}
"#;
    let after = r#"
class Consumer {
  Self.useBox(_ b: Box) -> Int { b.tag() }
  Self.ordinalTuple(_ t: (Int, String)) -> Int { t[0] }
}

class Box {
  tag() -> Int { 1 }
  extra() -> Int { 2 }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), before, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "initial errors: {:?}", u1.snapshot.diagnostics);
    let ordinal_id = callable_id(&u1.snapshot, &module, "Consumer", "ordinalTuple", DispatchSide::Class);
    let ordinal_1 = u1.snapshot.callable_analyses.get(&ordinal_id).unwrap().clone();

    let u2 = session.update(single_input(module.clone(), after, 2)).expect("after");
    assert!(!u2.snapshot.has_errors(), "after errors: {:?}", u2.snapshot.diagnostics);
    assert!(u2.stats.callable_bodies_recomputed > 0);
    assert!(u2.stats.callable_bodies_reused > 0);
    let ordinal_2 = u2.snapshot.callable_analyses.get(&ordinal_id).unwrap();
    assert!(
        Arc::ptr_eq(&ordinal_1, ordinal_2),
        "independent ordinal tuple consumer must be preserved when behavioral getter is added elsewhere"
    );
    assert_cold_parity(&module, after, &u2);
}

#[test]
fn case_09_binder_route_change_invalidates_caller_and_reuses_unrelated() {
    let module = test_module();
    let before = r#"
class Caller {
  Self.call() -> (Int, String) { Helper.make(1, second: "x") }
  Self.unrelated() -> Int { 3 }
}

class Helper {
  Self.make(_ a: Int, second b: String) -> (Int, String) { (a, b) }
}
"#;
    let after = r#"
class Caller {
  Self.call() -> (Int, String) { Helper.make(1, second: "x") }
  Self.unrelated() -> Int { 3 }
}

class Helper {
  Self.make(_ a: Int, second b: Int) -> (Int, Int) { (a, b) }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), before, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "initial errors: {:?}", u1.snapshot.diagnostics);
    let call_id = callable_id(&u1.snapshot, &module, "Caller", "call", DispatchSide::Class);
    let unrelated_id = callable_id(&u1.snapshot, &module, "Caller", "unrelated", DispatchSide::Class);
    let call_1 = u1.snapshot.callable_analyses.get(&call_id).unwrap().clone();
    let unrelated_1 = u1.snapshot.callable_analyses.get(&unrelated_id).unwrap().clone();

    let u2 = session.update(single_input(module.clone(), after, 2)).expect("after");
    assert!(u2.snapshot.has_errors(), "route rename must invalidate stale selector call");
    assert!(u2.stats.callable_bodies_recomputed > 0);
    let call_2 = u2.snapshot.callable_analyses.get(&call_id).unwrap();
    let unrelated_2 = u2.snapshot.callable_analyses.get(&unrelated_id).unwrap();
    assert!(!Arc::ptr_eq(&call_1, call_2), "caller must recompute after route/binder change");
    assert!(Arc::ptr_eq(&unrelated_1, unrelated_2), "unrelated callable must be reused");
    assert_cold_parity(&module, after, &u2);
}

#[test]
fn case_10_static_tuple_slice_fan_in_invalidation_and_unobserved_prefix_parity() {
    let module = test_module();
    let before = r#"
const Base: (Int, Int, Int) = (10, 20, 30)
const Slice: (Int, Int) = Base[1..3]
const Derived: Int = Slice[0]

class Consumer {
  Self.read() -> Int { Derived }
  Self.unrelated() -> Int { 99 }
}
"#;
    // Unobserved prefix edit: 10 -> 99 (outside 1..3 slice)
    let unobserved_edit = r#"
const Base: (Int, Int, Int) = (99, 20, 30)
const Slice: (Int, Int) = Base[1..3]
const Derived: Int = Slice[0]

class Consumer {
  Self.read() -> Int { Derived }
  Self.unrelated() -> Int { 99 }
}
"#;
    // Observed slice edit: 20 -> 42 (inside 1..3 slice)
    let observed_edit = r#"
const Base: (Int, Int, Int) = (99, 42, 30)
const Slice: (Int, Int) = Base[1..3]
const Derived: Int = Slice[0]

class Consumer {
  Self.read() -> Int { Derived }
  Self.unrelated() -> Int { 99 }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let u1 = session.update(single_input(module.clone(), before, 1)).expect("initial");
    assert!(!u1.snapshot.has_errors(), "initial errors: {:?}", u1.snapshot.diagnostics);

    let slice_id = StaticConstantId::new(module.clone(), "Slice");
    let derived_id = StaticConstantId::new(module.clone(), "Derived");
    let slice_1 = u1.snapshot.static_constant(&slice_id).expect("Slice 1").clone();
    let derived_1 = u1.snapshot.static_constant(&derived_id).expect("Derived 1").clone();
    assert_eq!(
        u1.snapshot.static_values().get(derived_1.value().unwrap()).unwrap(),
        &StaticValueData::Int(StaticInt::Small(20))
    );

    // Unobserved prefix edit: Slice value remains (20, 30) and matches cold analysis
    let u2 = session
        .update(single_input(module.clone(), unobserved_edit, 2))
        .expect("unobserved edit");
    assert!(!u2.snapshot.has_errors());
    let slice_2 = u2.snapshot.static_constant(&slice_id).expect("Slice 2").clone();
    assert_eq!(
        u2.snapshot.static_values().get(slice_2.value().unwrap()).unwrap(),
        u1.snapshot.static_values().get(slice_1.value().unwrap()).unwrap(),
        "unobserved prefix edit must preserve canonical Slice static value"
    );
    let fp1 = static_constant_product_fingerprint(&slice_1, u1.snapshot.static_values(), &u1.snapshot.store, &u1.snapshot.module_products.universe);
    let fp2 = static_constant_product_fingerprint(&slice_2, u2.snapshot.static_values(), &u2.snapshot.store, &u2.snapshot.module_products.universe);
    assert_eq!(
        fp1, fp2,
        "unobserved prefix edit must preserve identical StaticConstant product fingerprint"
    );
    assert_cold_parity(&module, unobserved_edit, &u2);

    // Observed slice element edit: 20 -> 42 invalidates reverse-journal dependents Slice & Derived
    let u3 = session
        .update(single_input(module.clone(), observed_edit, 3))
        .expect("observed edit");
    assert!(!u3.snapshot.has_errors());
    let derived_3 = u3.snapshot.static_constant(&derived_id).expect("Derived 3").clone();
    assert_eq!(
        u3.snapshot.static_values().get(derived_3.value().unwrap()).unwrap(),
        &StaticValueData::Int(StaticInt::Small(42)),
        "observed slice element edit must invalidate reverse-journal dependent Derived"
    );
    assert_cold_parity(&module, observed_edit, &u3);
}

#[test]
fn control_d_canonical_static_tuple_slice_subtyping_and_v5_roundtrip_parity() {
    // 1. Canonical StaticValueStore slice == direct tuple literal
    let mut values = StaticValueStore::new();
    let v10 = values.intern_int(10);
    let v20 = values.intern_int(20);
    let v30 = values.intern_int(30);
    let root = values.intern_tuple_lanes(vec![v10, v20, v30], vec![]).unwrap();
    let sliced = values.intern_tuple_slice(root, 1, 2, 0, 0).unwrap();
    let direct = values.intern_tuple_lanes(vec![v20, v30], vec![]).unwrap();
    assert_eq!(sliced, direct, "Control D: (10, 20, 30)[1..3] must share StaticValueRef with (20, 30)");
    assert_eq!(
        values.content_fingerprint(sliced).unwrap(),
        values.content_fingerprint(direct).unwrap(),
        "Control D: content_fingerprint must be identical"
    );

    // 2. exact((10, 20, 30)[1..3]) <: exact((20, 30)) proves subtype relation
    let mut types = TypeStore::new();
    let exact_sliced = types.exact(&values, sliced).expect("exact(sliced)");
    let exact_direct = types.exact(&values, direct).expect("exact(direct)");
    assert_eq!(exact_sliced, exact_direct, "Control D: TypeId must be identical");
    let hierarchy = MapTypeHierarchy::new();
    assert!(
        is_subtype(&mut types, &hierarchy, exact_sliced, exact_direct),
        "Control D: exact((10, 20, 30)[1..3]) <: exact((20, 30)) must prove subtype relation"
    );

    // 3. Content fingerprint parity across cold vs V5 .telosc export/import
    let cold_fp = values.content_fingerprint(sliced).expect("cold content fingerprint");
    let direct_fp = values.content_fingerprint(direct).expect("direct content fingerprint");
    assert_eq!(cold_fp, direct_fp, "Control D: content_fingerprint must agree");

    // 4. V5 StaticValueGraphV1 encode -> decode -> import roundtrip parity
    let projects = telos_modules::project::ProjectUniverse::new();
    let limits = telos_compiler_artifact::limits::ValidationLimits::default();
    let mut type_export = TypeExportContext::new(&types, telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects));
    let mut export_ctx = telos_semantic::static_value::StaticExportContext::new(&values);
    let root_key = telos_compiler_artifact::semantic::type_store::CanonicalTypeRootKey {
        family_tag: telos_compiler_artifact::semantic::type_store::CanonicalRootFamilyTag::StaticValue,
        owner: telos_compiler_artifact::semantic::type_store::StableOwnerRef::Declaration(telos_type_meta::identity::StableDeclarationRef {
            module: telos_type_meta::identity::StableModuleRef {
                project: telos_type_meta::identity::StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: Box::new([]),
            },
            path: Box::new(["ControlD".into()]),
        }),
        product_subkey: 0,
    };
    export_ctx.register_root(root_key, sliced).expect("register sliced root");
    export_ctx.register_type_roots(&values, &mut type_export, &limits).expect("register type roots");
    type_export.close_graph(&types, &limits).expect("close type graph");
    export_ctx.close_graph(&values, &type_export, &limits).expect("close static graph");
    let type_graph = type_export.project_graph(&types, &limits).expect("project type graph");
    let graph = export_ctx.project_graph(&values, &type_export, &limits).expect("project V5 graph");
    let bytes = graph.encode().expect("encode V5");
    let decoded = telos_compiler_artifact::semantic::static_value::StaticValueGraphV1::decode(&bytes, &limits).expect("decode V5");
    let (imported_types, type_relocation) = TypeStore::import_type_graph(&type_graph, &limits).expect("import type graph");
    let (imported_store, relocation) = telos_semantic::static_value::import_static_value_graph(
        &decoded,
        &imported_types,
        &type_relocation,
        &telos_semantic::data_semantics::DataSemanticTable::new(),
        &telos_semantic::enum_semantics::EnumSemanticTable::new(),
        &|_| unreachable!("no declaration expected"),
        &|_| unreachable!("no variant expected"),
        &limits,
    )
    .expect("import V5");
    let exported_idx = decoded
        .values
        .iter()
        .position(|v| matches!(v, telos_compiler_artifact::semantic::static_value::StaticValueV1::Tuple { .. }))
        .expect("exported Tuple in decoded V5 graph");
    let imported_sliced: StaticValueRef = relocation
        .value(telos_compiler_artifact::semantic::static_value::ArtifactStaticValueId(exported_idx as u32))
        .expect("relocated sliced tuple");
    let mut check_types = TypeStore::new();
    let imported_exact = check_types.exact(&imported_store, imported_sliced).expect("imported exact");
    let imported_fp = imported_store
        .content_fingerprint(imported_sliced)
        .expect("imported content fingerprint");
    assert_eq!(imported_fp, cold_fp, "Control D: V5 .telosc reload must preserve content_fingerprint");
    assert_eq!(
        check_types.format_type(imported_exact),
        types.format_type(exact_sliced),
        "Control D: V5 .telosc reload must preserve exact Tuple type"
    );
}
