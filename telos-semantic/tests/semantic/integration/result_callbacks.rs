use std::sync::Arc;
use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
use telos_semantic::{DiagnosticCode, SemanticWorkspaceSession};

fn analyze(source: &str) -> Arc<telos_semantic::SemanticSnapshot> {
    let location = SourceLocation {
        source_id: SourceId("/tmp/telos-result-callbacks.telos".into()),
        display_path: "/tmp/telos-result-callbacks.telos".into(),
    };
    let mut session = SemanticWorkspaceSession::new();
    session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: location,
            text: Arc::from(source),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("Result callback workspace publication")
        .snapshot
}

#[test]
fn result_callback_apis_accept_positional_closures() {
    let snapshot = analyze(
        r#"
class Probe {
  Self.run() -> Unit {
    let ok: Result<Int, String> = Result<Int, String>::Ok(5)
    let error: Result<Int, String> = Result<Int, String>::Error("bad")

    let matched: String = ok.match(
      ok: |value| { value.toString },
      err: |message| { message }
    )
    let mapped: Result<String, String> = ok.map(|value| { value.toString })
    let mappedError: Result<Int, String> = error.mapErr(|message| { message + "!" })
    let mappedBoth: Result<String, Int> = error.mapBoth(
      ok: |value| { value.toString },
      err: |message| { message.size }
    )
    let chained: Result<String, String> = ok.andThen(|value| { Result<String, String>::Ok(value.toString) })
    let recovered: Result<Int, Int> = error.orElse(|message| { Result<Int, Int>::Ok(message.size) })
    let isOk: Bool = ok.isOkAnd(|value| { value > 0 })
    let isError: Bool = error.isErrAnd(|message| { message == "bad" })
    ok.inspect(|value| { let ignored = value })
    error.inspectErr(|message| { let ignored = message })
    let unwrapped: Int = error.unwrapOrElse(|message| { message.size })
  }
}
"#,
    );

    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}

#[test]
fn callable_shape_validation_still_rejects_label_and_arity_mismatches() {
    let snapshot = analyze(
        r#"
class Probe {
  labeled(_ callback: (Int) -> String) -> String { callback.call(value: 1) }
  missing(_ callback: (Int) -> String) -> String { callback.call() }
  extra(_ callback: () -> String) -> String { callback.call(1) }
}
"#,
    );

    assert!(
        snapshot
            .all_diagnostics()
            .any(|diagnostic| matches!(diagnostic.code, DiagnosticCode::CallShapeMismatch)),
        "callable labels and arity must remain exact; diagnostics: {:#?}",
        snapshot.diagnostics
    );
}

#[test]
fn discarded_results_warn_at_the_ignored_value_only() {
    let source = r#"
type Fallible<T> = Result<T, String>
fn fail() -> Fallible<Int> { Result::Error("returned") }
fn forward() -> Fallible<Int> { fail() }
fn useResult(_ value: Fallible<Int>) -> Bool { value.isOk }
fn pass<T>(_ value: T) -> Unit { value; () }
fn unknown(_ value: Dynamic) -> Unit { value; () }
fn check() -> Unit {
  fail()
  let _ = fail()
  let saved = fail()
  useResult(saved)
  match fail() {
    Result::Ok(_) => ()
    Result::Error(_) => ()
  }
  let nested = || { saved; () }
  Result<Int, String>::Error("explicit")
  try { () } ensure { forward() }
  try { () } ensure { let _ = fail() }
  ()
}
"#;
    let snapshot = analyze(source);
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    let mut warnings = snapshot
        .all_diagnostics()
        .filter(|d| d.code == DiagnosticCode::DiscardedResult)
        .collect::<Vec<_>>();
    warnings.sort_by_key(|d| d.primary_range.start);
    let locations = warnings
        .iter()
        .map(|d| {
            assert!(d.root_cause.is_none() && d.fixes.is_empty());
            assert!(d.helps.iter().any(|help| help.contains("let _ =")));
            d.primary_range.start..d.primary_range.end
        })
        .collect::<Vec<_>>();
    let expected = [
        ("  fail()\n", "fail()"),
        ("{ saved;", "saved"),
        (r#"  Result<Int, String>::Error("explicit")"#, r#"Result<Int, String>::Error("explicit")"#),
        ("ensure { forward() }", "forward()"),
    ]
    .map(|(line, value)| {
        let start = source.find(line).unwrap() + line.find(value).unwrap();
        start..start + value.len()
    });
    assert_eq!(locations, expected, "{warnings:#?}");
    assert!(warnings.last().unwrap().notes.iter().any(|note| note.contains("pending outcome")));
}

#[test]
fn same_named_local_result_has_no_discard_warning() {
    let snapshot = analyze("class Result() {}\nfn client() -> Unit { Result(); () }\n");
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    assert!(!snapshot.all_diagnostics().any(|d| d.code == DiagnosticCode::DiscardedResult));
}
