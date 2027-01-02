//! Semantic tests for dispatchable existential trait types (`any Tr`, B0.4).

use crate::semantic::support::Fixture;
use telos_semantic::traits::{ExistentialRejection, existential_dispatchability};
use telos_semantic::types::store::TypeData;

#[test]
fn any_trait_alias_forms_an_existential_type() {
    let fixture = Fixture::new(
        r#"
trait Error {
    message -> String
}

type AnyError = any Error;

class Probe {
    Self.pass(_ value: AnyError) -> AnyError { value }
}
"#,
    );

    let all: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(all.is_empty(), "any Error must form without diagnostics: {all:#?}");

    let alias = fixture.analysis.snapshot.type_aliases.get(&fixture.decl("AnyError")).expect("AnyError alias");
    let store = &fixture.analysis.snapshot.store;
    let TypeData::Existential { trait_ref, associated } = store.get(alias.form) else {
        panic!("AnyError must be an existential, got {}", store.format_type(alias.form));
    };
    assert_eq!(trait_ref.declaration, fixture.decl("Error"));
    assert!(associated.is_empty());
    assert_eq!(store.format_type(alias.form), "any Error");
}

#[test]
fn existential_identity_is_exact_trait_reference() {
    let fixture = Fixture::new(
        r#"
trait Parent {
    ping() -> Int
}
trait Child |= Parent {
    pong() -> Int
}
type AnyParent = any Parent;
type AnyChild = any Child;
type AnyParentAgain = any Parent;
"#,
    );
    let aliases = &fixture.analysis.snapshot.type_aliases;
    let parent = aliases.get(&fixture.decl("AnyParent")).expect("AnyParent").form;
    let again = aliases.get(&fixture.decl("AnyParentAgain")).expect("AnyParentAgain").form;
    let child = aliases.get(&fixture.decl("AnyChild")).expect("AnyChild").form;
    assert_eq!(parent, again, "same trait reference must hash-cons to one existential");
    assert_ne!(parent, child, "any Child and any Parent are distinct types");
}

#[test]
fn dispatchability_accepts_instance_only_traits_and_names_each_rejection() {
    let fixture = Fixture::new(
        r#"
trait Clean {
    message -> String
    describe(_ depth: Int) -> String
}
trait SelfInput {
    same(_ other: Self) -> Bool
}
trait ClassSide {
    Self.zero -> Self
}
trait WithAssociated {
    type Item
    next -> Int
}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let store = &snapshot.store;
    let surface = |name: &str| snapshot.trait_surfaces.get(&fixture.decl(name)).expect("trait surface");

    assert!(existential_dispatchability(surface("Clean"), store, &[]).is_empty());

    let rejections = existential_dispatchability(surface("SelfInput"), store, &[]);
    assert!(
        matches!(rejections.as_slice(), [ExistentialRejection::SelfInInput { requirement }] if format!("{:?}", requirement.selector).contains("same")),
        "{rejections:?}"
    );

    let rejections = existential_dispatchability(surface("ClassSide"), store, &[]);
    assert!(
        matches!(rejections.as_slice(), [ExistentialRejection::ClassSideRequirement { .. }]),
        "{rejections:?}"
    );

    let rejections = existential_dispatchability(surface("WithAssociated"), store, &[]);
    assert!(
        matches!(rejections.as_slice(), [ExistentialRejection::UnboundAssociatedType { .. }]),
        "{rejections:?}"
    );
}

const HIERARCHY: &str = r#"
trait Parent {
    ping() -> Int
}
trait Child |= Parent {
    pong() -> Int
}
class Impl {}
impl Child for Impl {
    ping() -> Int { 1 }
    pong() -> Int { 2 }
}
class Bare {}
"#;

fn diagnostics(extra: &str) -> Vec<String> {
    let fixture = Fixture::new(&format!("{HIERARCHY}\n{extra}"));
    fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .map(|diagnostic| format!("{diagnostic:?}"))
        .collect()
}

#[test]
fn child_existential_widens_to_parent_existential() {
    let all = diagnostics(
        r#"
class Probe {
    Self.up(_ value: any Child) -> any Parent { value }
}
"#,
    );
    assert!(all.is_empty(), "any Child <: any Parent must hold: {all:#?}");
}

#[test]
fn parent_existential_does_not_narrow_to_child_existential() {
    let all = diagnostics(
        r#"
class Probe {
    Self.down(_ value: any Parent) -> any Child { value }
}
"#,
    );
    assert!(!all.is_empty(), "any Parent <: any Child must be refuted");
}

#[test]
fn conforming_class_packs_into_existential_of_its_trait_and_supertrait() {
    let all = diagnostics(
        r#"
class Probe {
    Self.child(_ value: Impl) -> any Child { value }
    Self.parent(_ value: Impl) -> any Parent { value }
}
"#,
    );
    assert!(all.is_empty(), "Impl |= Child must pack into any Child and any Parent: {all:#?}");
}

#[test]
fn non_conforming_class_does_not_pack() {
    let all = diagnostics(
        r#"
class Probe {
    Self.pack(_ value: Bare) -> any Child { value }
}
"#,
    );
    assert!(!all.is_empty(), "Bare has no Child evidence and must not pack");
}

#[test]
fn generic_parameter_bounded_by_trait_packs_in_every_assignability_position() {
    use telos_semantic::checker::existential_coercion::ExistentialCoercionKind::Pack;
    let kinds = coercion_kinds(
        r#"
class Probe {
    Self.pack<T>(_ value: T) -> any Parent where T |= Parent {
        value
    }
    Self.up<T>(_ value: T) -> any Parent where T |= Child {
        value
    }
    Self.take(_ value: any Parent) -> Int { value.ping }
    Self.call<T>(_ value: T) -> Int where T |= Parent {
        Self.take(value)
    }
    Self.bound<T>(_ value: T) -> Int where T |= Parent {
        let held: any Parent = value
        held.ping
    }
    Self.reassign<T>(_ value: T, _ other: any Parent) -> Int where T |= Parent {
        let mut slot: any Parent = other
        slot = value
        slot.ping
    }
}
"#,
    );
    assert_eq!(kinds, [Pack, Pack, Pack, Pack, Pack], "one Pack record per generic converted value: {kinds:#?}");
}

#[test]
fn unconstrained_generic_parameter_records_no_pack_coercion() {
    let fixture = Fixture::new(&format!(
        "{HIERARCHY}\n{}",
        r#"
class Probe {
    Self.pack<T>(_ value: T) -> any Parent {
        value
    }
}
"#
    ));
    let coercions: Vec<_> = fixture
        .analysis
        .snapshot
        .callable_analyses
        .iter()
        .flat_map(|(_, analysis)| analysis.existential_coercions.values())
        .collect();
    assert!(coercions.is_empty(), "unconstrained T must not record an existential coercion: {coercions:#?}");
}

fn existential_sites(fixture: &Fixture, owner: &str, name: &str) -> Vec<telos_semantic::trait_dispatch::ExistentialDispatchSelection> {
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    let callable = fixture.callable(owner, name, DispatchSide::Class);
    callable
        .expressions
        .values()
        .filter_map(|expression| match &expression.trait_dispatch {
            Some(TraitDispatchSite::Existential(selection)) => Some(selection.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn send_through_existential_selects_own_and_inherited_requirements() {
    let fixture = Fixture::new(&format!(
        "{HIERARCHY}\n{}",
        r#"
class Probe {
    Self.own(_ value: any Child) -> Int { value.pong() }
    Self.inherited(_ value: any Child) -> Int { value.ping() }
    Self.parent(_ value: any Parent) -> Int { value.ping() }
}
"#
    ));
    let all: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(all.is_empty(), "sends through any Child / any Parent must resolve: {all:#?}");

    let child = fixture.decl("Child");
    let parent = fixture.decl("Parent");
    let own = existential_sites(&fixture, "Probe", "own");
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].trait_ref.declaration, child);
    assert_eq!(own[0].requirement.owner, child);

    let inherited = existential_sites(&fixture, "Probe", "inherited");
    assert_eq!(inherited.len(), 1);
    assert_eq!(inherited[0].trait_ref.declaration, child, "the site names the receiver's trait");
    assert_eq!(inherited[0].requirement.owner, parent, "the requirement keeps its declaring trait");

    let direct = existential_sites(&fixture, "Probe", "parent");
    assert_eq!(direct.len(), 1);
    assert_eq!(direct[0].trait_ref.declaration, parent);
}

#[test]
fn existential_does_not_expose_members_of_unrelated_traits() {
    // Unknown sends stay ordinary dynamic sends (as on any class receiver);
    // the point is that no trait requirement outside `Parent` is selected.
    let fixture = Fixture::new(&format!(
        "{HIERARCHY}\n{}",
        r#"
trait Other {
    other() -> Int
}
class OtherImpl {}
impl Other for OtherImpl {
    other() -> Int { 3 }
}
class Probe {
    Self.wrong(_ value: any Parent) -> Int { value.other() }
    Self.narrow(_ value: any Parent) -> Int { value.pong() }
    Self.known(_ value: any Parent) -> Int { value.ping() }
}
"#
    ));
    assert!(
        existential_sites(&fixture, "Probe", "wrong").is_empty(),
        "any Parent must not select Other.other"
    );
    assert!(
        existential_sites(&fixture, "Probe", "narrow").is_empty(),
        "any Parent must not select Child.pong"
    );
    assert_eq!(existential_sites(&fixture, "Probe", "known").len(), 1);
}

#[test]
fn self_in_result_position_erases_to_the_existential() {
    let all = diagnostics(
        r#"
trait Cloneable {
    copy() -> Self
    tag() -> Int
}
class Probe {
    Self.dup(_ value: any Cloneable) -> any Cloneable { value.copy() }
    Self.tag(_ value: any Cloneable) -> Int { value.copy().tag() }
}
"#,
    );
    assert!(all.is_empty(), "Self in result position must erase to any Cloneable: {all:#?}");
}

#[test]
fn multi_application_parent_is_ambiguous_through_an_existential() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> { accept(_ value: T) -> Int }
trait Child |= Parent<Int> + Parent<String> {}
class Caller {
  Self.send(_ value: any Child) -> Int { value.accept(1) }
}
"#,
    );
    assert!(
        !fixture
            .diagnostics(telos_semantic::diagnostic::DiagnosticCode::TraitDispatchAmbiguous)
            .is_empty(),
        "an existential must report the same ambiguity as exact and bounded receivers: {:#?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise() {
    use telos_semantic::diagnostic::DiagnosticCode;
    let fixture = Fixture::new(&format!(
        "{HIERARCHY}\n{}",
        r#"
class Probe {
    Self.known(_ value: Impl) -> Bool { value is any Child }
    Self.parent(_ value: Impl) -> Bool { value is any Parent }
    Self.unknown(_ value: Object) -> Bool { value is any Child }
}
"#
    ));
    let unavailable = fixture.diagnostics(DiagnosticCode::TypeTestRuntimeTestUnavailable);
    assert_eq!(
        unavailable.len(),
        1,
        "only the undecided test lacks a sound runtime plan: {:#?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
    assert!(
        fixture.diagnostics(DiagnosticCode::TypeTestInvalidTargetKind).is_empty() && fixture.diagnostics(DiagnosticCode::TypeTestDynamicTarget).is_empty(),
        "any Tr is a proper Type target"
    );
}

fn not_dispatchable(source: &str) -> usize {
    let fixture = Fixture::new(source);
    fixture
        .diagnostics(telos_semantic::diagnostic::DiagnosticCode::ExistentialNotDispatchable)
        .len()
}

const UNDISPATCHABLE: &str = r#"
trait SelfInput {
    same(_ other: Self) -> Bool
}
trait ClassSide {
    Self.zero -> Self
}
trait Clean {
    message -> String
}
"#;

#[test]
fn formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible() {
    // Alias and body annotations form with the trait surfaces on the site.
    let cases = [
        ("alias", "type A = any SelfInput\n"),
        ("local", "class P {\n  Self.f(_ v: Int) -> Int {\n    let x: any ClassSide = v\n    1\n  }\n}\n"),
    ];
    for (position, extra) in cases {
        let count = not_dispatchable(&format!("{UNDISPATCHABLE}\n{extra}"));
        assert!(count >= 1, "{position}: an undispatchable `any` annotation must be diagnosed");
    }
    assert_eq!(
        not_dispatchable(&format!(
            "{UNDISPATCHABLE}\nclass P {{\n  Self.f(_ v: Int) -> Int {{\n    let x: any Clean = v\n    1\n  }}\n}}\n"
        )),
        0,
        "dispatchable stays clean"
    );
}

#[test]
fn formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures() {
    let cases = [
        ("parameter", "class P {\n  Self.f(_ v: any ClassSide) -> Int { 1 }\n}\n"),
        ("return", "class P {\n  Self.g() -> any ClassSide { 1 }\n}\n"),
        ("field", "class P {\n  value: any SelfInput\n}\n"),
        ("rest_element", "class P {\n  Self.h(*v: any ClassSide) -> Int { 1 }\n}\n"),
        ("rest_lane", "class P {\n  Self.k(*v: *any ClassSide) -> Int { 1 }\n}\n"),
    ];
    for (position, extra) in cases {
        assert!(not_dispatchable(&format!("{UNDISPATCHABLE}\n{extra}")) >= 1, "{position}");
    }
}

#[test]
fn formation_of_undispatchable_existential_is_diagnosed_in_trait_members() {
    let extra = "trait User {\n  take(_ v: any SelfInput) -> Int\n}\n";
    assert!(not_dispatchable(&format!("{UNDISPATCHABLE}\n{extra}")) >= 1, "trait member");
}

fn incremental_not_dispatchable(snapshot: &telos_semantic::snapshot::SemanticSnapshot) -> usize {
    snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::ExistentialNotDispatchable)
        .count()
}

#[test]
fn signature_formation_diagnostic_follows_edits_to_the_named_trait() {
    use crate::semantic::incremental::support::single_module_input;
    use telos_modules::identity::{ModulePath, ResolvedProjectId};
    use telos_semantic::session::SemanticWorkspaceSession;

    let module = telos_modules::identity::ModuleId::resolved(ResolvedProjectId::from_raw(611), ModulePath::root());
    let user = "class P {\n  Self.f(_ v: any T) -> Int { 1 }\n  value: any T\n}\n";
    let undispatchable = format!("trait T {{\n  same(_ other: Self) -> Bool\n}}\n{user}");
    let dispatchable = format!("trait T {{\n  message -> String\n}}\n{user}");
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), &undispatchable, 1)).expect("first update");
    assert_eq!(incremental_not_dispatchable(&first.snapshot), 2, "parameter and field are both diagnosed");
    let second = session.update(single_module_input(module.clone(), &dispatchable, 2)).expect("second update");
    assert_eq!(
        incremental_not_dispatchable(&second.snapshot),
        0,
        "making the trait dispatchable clears the signature diagnostics"
    );
    let third = session.update(single_module_input(module, &undispatchable, 3)).expect("third update");
    assert_eq!(
        incremental_not_dispatchable(&third.snapshot),
        2,
        "and breaking it again restores them without duplicates"
    );
}

fn coercion_kinds(extra: &str) -> Vec<telos_semantic::checker::existential_coercion::ExistentialCoercionKind> {
    let fixture = Fixture::new(&format!("{HIERARCHY}\n{extra}"));
    let all: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(all.is_empty(), "fixture must be diagnostic-free: {all:#?}");
    let mut kinds: Vec<_> = fixture
        .analysis
        .snapshot
        .callable_analyses
        .iter()
        .flat_map(|(_, analysis)| {
            analysis
                .existential_coercions
                .values()
                .map(|coercion| (coercion.source_range, coercion.kind))
                .collect::<Vec<_>>()
        })
        .collect();
    kinds.sort_by_key(|(range, _)| (range.start, range.end));
    kinds.into_iter().map(|(_, kind)| kind).collect()
}

#[test]
fn pack_and_upcast_sites_are_recorded_in_every_assignability_position() {
    use telos_semantic::checker::existential_coercion::ExistentialCoercionKind::{Pack, Upcast};
    // Return, argument, let initializer, and reassignment positions.
    let kinds = coercion_kinds(
        r#"
class Probe {
    Self.packed(_ value: Impl) -> any Child { value }
    Self.up(_ value: any Child) -> any Parent { value }
    Self.take(_ value: any Parent) -> Int { value.ping }
    Self.call(_ value: Impl) -> Int { Self.take(value) }
    Self.bound(_ value: Impl) -> Int {
        let held: any Parent = value
        held.ping
    }
    Self.reassign(_ value: Impl, _ other: any Parent) -> Int {
        let mut slot: any Parent = other
        slot = value
        slot.ping
    }
}
"#,
    );
    assert_eq!(kinds, [Pack, Upcast, Pack, Pack, Pack], "one record per converted value");
}

#[test]
fn generic_arguments_pack_and_upcast_at_the_solved_formal() {
    use telos_semantic::checker::existential_coercion::ExistentialCoercionKind::{Pack, Upcast};
    let kinds = coercion_kinds(
        r#"
class Probe {
    Self.keep<T>(_ value: T) -> T { value }
    Self.pack(_ value: Impl) -> any Parent { Self.keep<any Parent>(value) }
    Self.upcast(_ value: any Child) -> any Parent { Self.keep<any Parent>(value) }
    Self.same(_ value: any Parent) -> any Parent { Self.keep<any Parent>(value) }
}
"#,
    );
    assert_eq!(kinds, [Pack, Upcast]);
}

#[test]
fn identical_existential_flow_records_no_coercion() {
    let kinds = coercion_kinds(
        r#"
class Probe {
    Self.same(_ value: any Child) -> any Child { value }
}
"#,
    );
    assert!(kinds.is_empty(), "{kinds:?}");
}

#[test]
fn pack_dependency_refreshes_when_the_conformance_changes() {
    use crate::semantic::incremental::support::single_module_input;
    use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
    use telos_semantic::session::SemanticWorkspaceSession;

    let module = ModuleId::resolved(ResolvedProjectId::from_raw(612), ModulePath::root());
    let source = |conforms: bool| {
        let impl_block = if conforms {
            "impl Clean for Boom {\n  message -> String { \"x\" }\n}\n"
        } else {
            ""
        };
        format!("trait Clean {{\n  message -> String\n}}\nclass Boom {{}}\n{impl_block}class Probe {{\n  Self.pack(_ boom: Boom) -> any Clean {{ boom }}\n}}\n")
    };
    let coercions = |snapshot: &telos_semantic::snapshot::SemanticSnapshot| -> usize {
        snapshot
            .callable_analyses
            .iter()
            .map(|(_, analysis)| analysis.existential_coercions.len())
            .sum()
    };
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(single_module_input(module.clone(), &source(true), 1))
        .expect("conforming update");
    assert_eq!(coercions(&first.snapshot), 1);
    let second = session
        .update(single_module_input(module.clone(), &source(false), 2))
        .expect("non-conforming update");
    assert_eq!(coercions(&second.snapshot), 0, "removing the conformance removes the pack record");
    assert!(second.snapshot.all_diagnostics().next().is_some(), "and the pack is refused");
    let third = session.update(single_module_input(module, &source(true), 3)).expect("conforming again");
    assert_eq!(coercions(&third.snapshot), 1, "restoring it restores the record");
}

#[test]
fn union_pack_records_one_coercion_and_follows_each_member_conformance() {
    use crate::semantic::incremental::support::single_module_input;
    use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
    use telos_semantic::session::SemanticWorkspaceSession;

    let module = ModuleId::resolved(ResolvedProjectId::from_raw(613), ModulePath::root());
    let source = |other_conforms: bool| {
        let other = if other_conforms {
            "impl Clean for Other {\n  message -> String { \"o\" }\n}\n"
        } else {
            ""
        };
        format!(
            "trait Clean {{\n  message -> String\n}}\nclass Boom {{}}\nclass Other {{}}\nimpl Clean for Boom {{\n  message -> String {{ \"b\" }}\n}}\n{other}class Probe {{\n  Self.u(_ value: Boom | Other) -> any Clean {{ value }}\n}}\n"
        )
    };
    let coercions = |snapshot: &telos_semantic::snapshot::SemanticSnapshot| -> usize {
        snapshot
            .callable_analyses
            .iter()
            .map(|(_, analysis)| analysis.existential_coercions.len())
            .sum()
    };
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), &source(true), 1)).expect("both conform");
    assert!(
        first.snapshot.all_diagnostics().next().is_none(),
        "{:#?}",
        first.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
    assert_eq!(coercions(&first.snapshot), 1);
    let second = session
        .update(single_module_input(module, &source(false), 2))
        .expect("one member stops conforming");
    assert!(
        second.snapshot.all_diagnostics().next().is_some(),
        "a union with a non-conforming member does not pack"
    );
    assert_eq!(coercions(&second.snapshot), 0);
}

#[test]
fn generic_pack_refreshes_when_generic_bound_changes() {
    use crate::semantic::incremental::support::single_module_input;
    use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
    use telos_semantic::session::SemanticWorkspaceSession;

    let module = ModuleId::resolved(ResolvedProjectId::from_raw(614), ModulePath::root());
    let source = |bounded: bool| {
        let where_clause = if bounded { "where T |= Clean" } else { "" };
        format!("trait Clean {{\n  message -> String\n}}\nclass Probe {{\n  Self.pack<T>(_ value: T) -> any Clean {where_clause} {{\n    value\n  }}\n}}\n")
    };
    let coercions = |snapshot: &telos_semantic::snapshot::SemanticSnapshot| -> usize {
        snapshot
            .callable_analyses
            .iter()
            .map(|(_, analysis)| analysis.existential_coercions.len())
            .sum()
    };
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), &source(true), 1)).expect("bounded update");
    assert_eq!(coercions(&first.snapshot), 1);
    let second = session
        .update(single_module_input(module.clone(), &source(false), 2))
        .expect("unbounded update");
    assert_eq!(coercions(&second.snapshot), 0, "removing the bound removes the pack record");
    let third = session.update(single_module_input(module, &source(true), 3)).expect("bounded again");
    assert_eq!(coercions(&third.snapshot), 1, "restoring it restores the pack record");
}

#[test]
fn associated_type_binding_in_existential_is_diagnosed() {
    let fixture = Fixture::new(
        r#"
trait Iter {
    type Item
    next() -> Item
}
type AnyIter = any Iter<Item = Int>;
"#,
    );
    let diags: Vec<_> = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|d| d.code == telos_semantic::DiagnosticCode::ExistentialNotDispatchable)
        .collect();
    assert!(!diags.is_empty(), "associated-type bindings in `any` types must be diagnosed");
    assert!(
        diags
            .iter()
            .all(|d| d.message.contains("associated-type bindings in `any` types are not supported yet"))
    );
}

#[test]
fn undecided_type_test_opens_each_narrowed_read_of_an_opaque_value() {
    use telos_semantic::checker::existential_coercion::ExistentialCoercionKind::Checked;
    // Widening an argument happens at the read itself. It must not replace the
    // opening there, because the stored value is still unpacked.
    for body in [
        "Self.child(_ value: Any) -> any Child { if value is any Child { return value }\n Self.child(value) }",
        "Self.child(_ value: Dynamic) -> any Child { if value is any Child { return value }\n Self.child(value) }",
        "Self.take(_ value: any Parent) -> Unit {}\n Self.widen(_ value: Any) -> Unit { if value is any Child { Self.take(value) } }",
    ] {
        assert_eq!(coercion_kinds(&format!("class Probe {{\n {body}\n}}\n")), [Checked], "{body}");
    }
}

#[test]
fn a_type_test_alone_opens_nothing() {
    assert!(coercion_kinds("class Probe {\n Self.known(_ value: Any) -> Bool { value is any Child }\n}\n").is_empty());
}

#[test]
fn applied_existential_type_tests_stay_unavailable() {
    use telos_semantic::diagnostic::DiagnosticCode;
    let fixture = Fixture::new(
        r#"
trait Holder<T> {
    held -> T
}
class Probe {
    Self.unknown(_ value: Any) -> Bool { value is any Holder<Int> }
}
"#,
    );
    assert_eq!(fixture.diagnostics(DiagnosticCode::TypeTestRuntimeTestUnavailable).len(), 1);
}
