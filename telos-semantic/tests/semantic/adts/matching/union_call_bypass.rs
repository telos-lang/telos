//! A union receiver cannot transport case-local trait authority through per-arm calls.

use super::super::support::analyze_adt;
use telos_semantic::checker::analysis::{CallableAnalysis, ExpressionAnalysis};
use telos_semantic::diagnostic::DiagnosticCode;

const SOURCE: &str = r#"
trait OrderLike { >(_ other: Self) -> Bool }

class Left {
    select<T>(_ value: T) -> T { value }
}

class Right {
    select<T>(_ value: T) -> T { value }
}

data Comparison {
    Greater<X>(
        _ receiver: Left | Right,
        _ left: X,
        _ right: X,
    ) -> Comparison
        where X |= OrderLike
}

class Compare {
    greater(_ comparison: Comparison) -> Bool {
        match comparison {
            Comparison::Greater(receiver, left, right) => receiver.select(left) > receiver.select(right)
        }
    }
}
"#;

fn source_text<'a>(source: &'a str, expression: &ExpressionAnalysis) -> Option<&'a str> {
    source.get(expression.range.start..expression.range.end)
}

fn callable_with_expression<'a>(case: &'a super::super::support::AdtCase, expression_text: &str) -> &'a CallableAnalysis {
    case.analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|analysis| {
            analysis
                .expressions
                .values()
                .any(|expression| source_text(case.source.as_ref(), expression) == Some(expression_text))
        })
        .unwrap_or_else(|| panic!("missing callable analysis containing {expression_text:?}"))
}

#[test]
fn union_receiver_generic_calls_do_not_publish_case_local_trait_authority() {
    let case = analyze_adt(SOURCE);
    let diagnostics = case.diagnostics().collect::<Vec<_>>();
    assert_eq!(
        diagnostics.len(),
        2,
        "only the two known existential argument escapes are reported: {diagnostics:#?}"
    );
    assert!(diagnostics.iter().all(|diagnostic| diagnostic.code == DiagnosticCode::ExistentialEscape));
    let mut escaped_actuals = diagnostics
        .iter()
        .map(|diagnostic| {
            case.source
                .get(diagnostic.primary_range.start..diagnostic.primary_range.end)
                .expect("existential escape diagnostic range")
        })
        .collect::<Vec<_>>();
    escaped_actuals.sort_unstable();
    assert_eq!(escaped_actuals, ["left", "right"]);

    let operation_text = "receiver.select(left) > receiver.select(right)";
    let compare = callable_with_expression(&case, operation_text);
    let operation = compare
        .expressions
        .values()
        .find(|expression| source_text(case.source.as_ref(), expression) == Some(operation_text))
        .expect("comparison operation");

    // LocalType is checker-private. This downstream certificate is the public
    // product the old argument-based reconstruction would have enabled.
    assert!(
        operation.case_trait_dispatch.is_none(),
        "per-arm calls through distinct union receiver callables must not publish case-trait dispatch"
    );

    let mut calls = compare
        .expressions
        .values()
        .filter(|expression| {
            matches!(
                source_text(case.source.as_ref(), expression),
                Some("receiver.select(left)" | "receiver.select(right)")
            )
        })
        .collect::<Vec<_>>();
    calls.sort_by_key(|expression| expression.range.start);
    assert_eq!(calls.len(), 2, "both generic union-receiver calls are analyzed");
    assert!(
        calls.iter().all(|call| call.checked_case_call_transfer.is_none()),
        "a union call has no single exact checked-call transfer that can publish the opened case rigid"
    );
}
