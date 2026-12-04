//! Closure values must not inherit case-local trait authority from their returns.

use super::super::support::{AdtCase, analyze_adt};
use telos_semantic::checker::analysis::{CallableAnalysis, ExpressionAnalysis};
use telos_semantic::types::store::TypeData;

const SOURCE: &str = r#"
trait OrderLike { >(_ other: Self) -> Bool }

data Carrier<T> {
    Value(_ value: T) -> Carrier<T>
}

data Pair {
    Paired<T>(
        _ left: T,
        _ right: T,
        _ context: Carrier<Int>,
    ) -> Pair
        where T |= OrderLike
}

class Compare {
    greater(_ pair: Pair) -> Bool {
        match pair {
            Pair::Paired(left, right, context) => (|| { context; left }) > (|| { context; right })
        }
    }
}
"#;

fn source_text<'a>(case: &'a AdtCase, expression: &ExpressionAnalysis) -> Option<&'a str> {
    case.source.get(expression.range.start..expression.range.end)
}

fn comparison_analysis<'a>(case: &'a AdtCase, operation_text: &str) -> &'a CallableAnalysis {
    case.analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|analysis| {
            analysis
                .expressions
                .values()
                .any(|expression| source_text(case, expression) == Some(operation_text))
        })
        .unwrap_or_else(|| panic!("missing callable analysis containing {operation_text:?}"))
}

#[test]
fn closure_values_do_not_receive_case_local_ordering_authority() {
    let case = analyze_adt(SOURCE);
    let operation_text = "(|| { context; left }) > (|| { context; right })";
    let comparison = comparison_analysis(&case, operation_text);
    let mut operations = comparison
        .expressions
        .values()
        .filter(|expression| source_text(&case, expression) == Some(operation_text));
    let operation = operations.next().expect("case-local ordering operation");
    assert!(operations.next().is_none(), "the comparison expression is unique");
    assert!(
        operation.case_trait_dispatch.is_none(),
        "callable-typed closure values must not acquire the case arm's `OrderLike` authority"
    );

    for closure_text in ["|| { context; left }", "|| { context; right }"] {
        let mut closures = comparison
            .expressions
            .values()
            .filter(|expression| source_text(&case, expression) == Some(closure_text));
        let closure = closures.next().unwrap_or_else(|| panic!("missing closure {closure_text:?}"));
        assert!(closures.next().is_none(), "closure {closure_text:?} is unique");
        let closure_type = closure.knowledge.ty().expect("closure expression has canonical type knowledge");
        assert!(
            matches!(case.analysis.snapshot.store.get(closure_type), TypeData::Callable(_)),
            "closure expression knowledge must remain callable, not become the returned case value"
        );
    }
}
