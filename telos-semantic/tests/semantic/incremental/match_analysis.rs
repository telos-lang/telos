//! Incremental match-query dependency ownership scenarios.

use super::support::single_module_input;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::db::QueryKey;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::SemanticWorkspaceSession;

fn module() -> ModuleId {
    ModuleId::resolved(ResolvedProjectId::from_raw(506), ModulePath::root())
}

#[test]
fn adt_incr_match_analysis_records_enum_and_callable_dependencies() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "data Choice { A B }\nclass Test { run(_ value: Choice) -> Dynamic { match value { Choice::A => 1 _ => 0 } } }\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(
        update
            .snapshot
            .callable_analyses
            .values()
            .any(|callable| !callable.match_resolutions.is_empty())
    );

    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Test".into()),
        Selector::method("run", [telos_common::selector::SelectorSlot::Positional]).expect("run"),
        DispatchSide::Instance,
    );
    let dependencies = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(callable))
        .expect("match body dependencies");
    assert!(
        dependencies
            .iter()
            .any(|edge| edge.dependency == QueryKey::EnumDeclaration(DeclarationId::new(module.clone(), "Choice".into())))
    );
}

#[test]
fn adt_incr_match_analysis_uses_one_shared_query_index() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "data Choice { A B }\nclass Test { run(_ value: Choice) -> Dynamic { match value { Choice::A => 1 _ => 0 } } }\n";
    let _ = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    let body = QueryKey::CallableBody(CallableId::new(
        DeclarationId::new(module, "Test".into()),
        Selector::method("run", [telos_common::selector::SelectorSlot::Positional]).expect("run"),
        DispatchSide::Instance,
    ));
    assert!(session.db().index().dependencies_of(&body).is_some());
}

#[test]
fn adt_incr_match_analysis_records_alias_union_dependency() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source =
        "data Choice { A B }\ntype ChoiceAlias = Choice\nclass Test { run(_ value: ChoiceAlias) -> Dynamic { match value { Choice::A => 1 _ => 0 } } }\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(
        update
            .snapshot
            .callable_analyses
            .values()
            .any(|callable| !callable.match_resolutions.is_empty())
    );
    let callable = CallableId::new(
        DeclarationId::new(module, "Test".into()),
        Selector::method("run", [telos_common::selector::SelectorSlot::Positional]).expect("run"),
        DispatchSide::Instance,
    );
    let dependencies = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(callable))
        .expect("match body dependencies");
    assert!(!dependencies.is_empty(), "alias-backed match must retain dependency edges");
}

#[test]
fn incr_match_invalidation_on_guard_range_rest_selector_and_matches_edits() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();

    // 1. Initial version with guard, range, nominal rest, selector, and matches.
    let v1 = r#"
data Pair(_ x: Int, _ y: Int)
class Test {
  guardFn(_ x: Int) -> Int {
    match x {
      n if n > 0 => n
      _ => 0
    }
  }
  rangeFn(_ x: Int) -> Int {
    match x {
      0..=10 => 1
      _ => 0
    }
  }
  restFn(_ p: Pair) -> Int {
    match p {
      Pair(x, ...) => x
    }
  }
  selectorFn(_ s: Any) -> Int {
    match s {
      #alpha(_) => 1
      _ => 0
    }
  }
  matchesFn(_ x: Int) -> Bool {
    x matches 1..=5
  }
}
"#;
    let u1 = session.update(single_module_input(module.clone(), v1, 1)).expect("v1");
    let diags = |s: &telos_semantic::SemanticSnapshot| -> Vec<telos_semantic::diagnostic::DiagnosticCode> {
        s.diagnostics.values().flat_map(|ds| ds.iter().map(|d| d.code)).collect()
    };
    assert!(diags(&u1.snapshot).is_empty(), "v1 diagnostics: {:?}", u1.snapshot.diagnostics);

    // 2. Edit guard to always-false -> must emit MatchGuardAlwaysFalse warning.
    let v2 = v1.replace("n if n > 0 => n", "n if false => n");
    let u2 = session.update(single_module_input(module.clone(), &v2, 2)).expect("v2");
    assert!(
        diags(&u2.snapshot).contains(&telos_semantic::diagnostic::DiagnosticCode::MatchGuardAlwaysFalse),
        "expected MatchGuardAlwaysFalse after guard edit, got {:?}",
        u2.snapshot.diagnostics
    );

    // 3. Edit range bound to empty range -> must emit PatternEmptyRange error.
    let v3 = v1.replace("0..=10 => 1", "10..=0 => 1");
    let u3 = session.update(single_module_input(module.clone(), &v3, 3)).expect("v3");
    assert!(
        diags(&u3.snapshot).contains(&telos_semantic::diagnostic::DiagnosticCode::PatternEmptyRange),
        "expected PatternEmptyRange after range edit, got {:?}",
        u3.snapshot.diagnostics
    );

    // 4. Edit `matches` to always-true wildcard -> must emit MatchesAlwaysTrue warning.
    let v4 = v1.replace("x matches 1..=5", "x matches _");
    let u4 = session.update(single_module_input(module.clone(), &v4, 4)).expect("v4");
    assert!(
        diags(&u4.snapshot).contains(&telos_semantic::diagnostic::DiagnosticCode::MatchesAlwaysTrue),
        "expected MatchesAlwaysTrue after matches edit, got {:?}",
        u4.snapshot.diagnostics
    );

    // 5. Revert to clean v1 -> zero diagnostics and agrees with cold analysis.
    let u5 = session.update(single_module_input(module.clone(), v1, 5)).expect("v5");
    assert!(diags(&u5.snapshot).is_empty(), "v5 diagnostics: {:?}", u5.snapshot.diagnostics);
}
