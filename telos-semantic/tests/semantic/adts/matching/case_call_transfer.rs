//! Native checked-call transfer evidence for case-local trait authority.

use super::super::support::{AdtCase, analyze_adt};
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::checker::analysis::{CallableAnalysis, CaseTraitOperator, ExpressionAnalysis};
use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};

const SOURCE: &str = r#"
trait OrderLike { >(_ other: Self) -> Bool }

data Carrier<T> {
    Value(_ value: T) -> Carrier<T>
}

data CarrierContext {
    Current
}

data Pair {
    Paired<T>(
        _ left: Carrier<T>,
        _ right: Carrier<T>,
    ) -> Pair
        where T |= OrderLike
}

fn project<T>(_ carrier: Carrier<T>, on context: CarrierContext) -> T {
    match carrier {
        Carrier::Value(value) => value
    }
}

class Compare {
    greater(_ pair: Pair) -> Bool {
        let context = CarrierContext::Current
        match pair {
            Pair::Paired(left, right) => project(left, on: context) > project(right, on: context)
        }
    }
}
"#;

const REST_SOURCE: &str = r#"
trait OrderLike { >(_ other: Self) -> Bool }

data Carrier<T> {
    Value(_ value: T) -> Carrier<T>
}

data Pair {
    Paired<T>(
        _ left: Carrier<T>,
        _ right: Carrier<T>,
    ) -> Pair
        where T |= OrderLike
}

fn projectRest<T>(_ carrier: Carrier<T>, *others: Carrier<T>) -> T {
    match carrier {
        Carrier::Value(value) => value
    }
}

class Compare {
    greaterWithRest(_ pair: Pair) -> Bool {
        match pair {
            Pair::Paired(left, right) => projectRest(left, right) > projectRest(left, right)
        }
    }
}
"#;

fn source_text<'a>(case: &'a AdtCase, expression: &ExpressionAnalysis) -> Option<&'a str> {
    case.source.get(expression.range.start..expression.range.end)
}

fn unique_expression<'a>(case: &'a AdtCase, analysis: &'a CallableAnalysis, text: &str) -> &'a ExpressionAnalysis {
    let mut matches = analysis.expressions.values().filter(|expression| source_text(case, expression) == Some(text));
    let expression = matches.next().unwrap_or_else(|| panic!("missing expression {text:?}"));
    assert!(matches.next().is_none(), "expression {text:?} must be unique");
    expression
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

fn project_target(case: &AdtCase) -> CallableId {
    CallableId::new(
        module_behavior_declaration(case.module.clone()),
        Selector::method("project", [SelectorSlot::Positional, SelectorSlot::Label("on".into())]).expect("project selector"),
        DispatchSide::Instance,
    )
}

#[test]
fn native_checked_call_transfer_preserves_case_ordering_through_exact_generic_carrier() {
    let case = analyze_adt(SOURCE);
    case.assert_no_diagnostics();

    let operation_text = "project(left, on: context) > project(right, on: context)";
    let compare = comparison_analysis(&case, operation_text);
    let operation = unique_expression(&case, compare, operation_text);
    let case_trait = operation.case_trait_dispatch.as_ref().expect("case-local `>` authority");
    assert_eq!(case_trait.operator, CaseTraitOperator::GreaterThan);
    assert_eq!(case_trait.variant, case.variant_id("Pair", Selector::decode("Paired(_,_)")));
    assert_eq!(case_trait.arm_index, 0);

    let target = project_target(&case);
    let signature = case.analysis.snapshot.callable_signatures.get(&target).expect("canonical project signature");
    let [project_binder] = signature.generics.as_ref().expect("project generic signature").parameters.as_ref() else {
        panic!("project has one generic type binder");
    };

    let expected_case_subject = (
        case_trait.match_expression,
        case_trait.arm_index,
        case_trait.variant.clone(),
        case_trait.constructor_parameter,
    );
    let mut transferred = compare
        .expressions
        .values()
        .filter(|expression| {
            matches!(
                source_text(&case, expression),
                Some("project(left, on: context)" | "project(right, on: context)")
            )
        })
        .collect::<Vec<_>>();
    transferred.sort_by_key(|expression| expression.range.start);
    assert_eq!(transferred.len(), 2, "both checked calls carry case-local transfer evidence");

    let mut context_bindings = Vec::new();
    for (call, actual_name) in transferred.into_iter().zip(["left", "right"]) {
        let transfer = call
            .checked_case_call_transfer
            .as_ref()
            .expect("supported fixed checked call carries case-local transfer evidence");
        assert_eq!(transfer.target, target, "the transfer names the exact project callable");
        assert_eq!(call.callable.as_ref(), Some(&target), "same-expression callable corroborates the target");
        let specialization = call.call_specialization.as_ref().expect("checked generic call specialization");
        assert_eq!(specialization.callable, target, "same-expression specialization corroborates the target");
        assert!(
            specialization.bindings.iter().any(|(binder, _)| *binder == transfer.binder),
            "the transfer binder is one of the call's specialized generic parameters"
        );
        assert_eq!(transfer.binder, *project_binder, "the transfer names project<T>'s exact binder");

        assert_eq!(
            (
                transfer.match_expression,
                transfer.arm_index,
                transfer.variant.clone(),
                transfer.constructor_parameter,
            ),
            expected_case_subject,
            "the transfer remains attached to the exact opened constructor subject"
        );
        assert_eq!(transfer.argument_bindings.len(), 2, "project has two fixed actuals and formals");
        let carrier_row = &transfer.argument_bindings[0];
        assert_eq!(transfer.carrier, *carrier_row, "only the carrier actual is selected");
        assert_eq!(carrier_row.argument_expression, transfer.carrier.argument_expression);
        assert_eq!(carrier_row.argument_index, 0);
        assert_eq!(carrier_row.formal_index, 0);
        assert_eq!(transfer.carrier.argument_index, 0, "the selected carrier is the fixed actual");
        assert_eq!(transfer.carrier.formal_index, 0, "the selected carrier maps to project's carrier formal");
        let context_row = &transfer.argument_bindings[1];
        assert_ne!(transfer.carrier, *context_row, "the labeled context is not the carrier");
        assert_eq!(context_row.argument_index, 1, "the labeled actual remains second in source order");
        assert_eq!(context_row.formal_index, 1, "the label maps to project formal 1");

        let actual = compare
            .expressions
            .get(&transfer.carrier.argument_expression)
            .expect("selected carrier actual expression");
        assert_eq!(source_text(&case, actual), Some(actual_name));
        let match_resolution = compare
            .match_resolutions
            .get(&transfer.match_expression)
            .expect("the transfer's enclosing match product");
        let arm = match_resolution
            .arms
            .get(transfer.arm_index as usize)
            .expect("the transfer's enclosing match arm");
        let pattern_binding = arm
            .bindings
            .iter()
            .find(|binding| binding.name.as_ref() == actual_name)
            .expect("selected carrier is the exact pattern binding");
        assert_eq!(actual.binding_read, Some(pattern_binding.binding));

        let context_actual = compare
            .expressions
            .get(&context_row.argument_expression)
            .expect("labeled context actual expression");
        assert_eq!(source_text(&case, context_actual), Some("context"));
        context_bindings.push(context_actual.binding_read.expect("context actual reads the local context binding"));
    }
    assert_eq!(context_bindings[0], context_bindings[1], "both calls pass the same local context binding");
}

fn assert_immutable_case_call_results(body: &str, operation_text: &str) {
    let source = SOURCE.replace(
        "Pair::Paired(left, right) => project(left, on: context) > project(right, on: context)",
        &format!("Pair::Paired(left, right) => {{\n                {body}\n            }}"),
    );
    let case = analyze_adt(&source);
    case.assert_no_diagnostics();
    let compare = comparison_analysis(&case, operation_text);
    let dispatch = unique_expression(&case, compare, operation_text)
        .case_trait_dispatch
        .as_ref()
        .expect("case-local ordering authority");
    for text in ["project(left, on: context)", "project(right, on: context)"] {
        let call = unique_expression(&case, compare, text);
        let transfer = call.checked_case_call_transfer.as_ref().expect("exact producer transfer");
        assert_eq!(transfer.target, project_target(&case));
        assert_eq!(transfer.match_expression, dispatch.match_expression);
        assert_eq!(transfer.arm_index, dispatch.arm_index);
        assert_eq!(transfer.variant, dispatch.variant);
        assert_eq!(transfer.constructor_parameter, dispatch.constructor_parameter);
    }
}

#[test]
fn one_immutable_case_call_result_retains_its_exact_producer_and_case_subject() {
    assert_immutable_case_call_results(
        "let first = project(left, on: context)\n                first > project(right, on: context)",
        "first > project(right, on: context)",
    );
}

#[test]
fn two_immutable_case_call_results_retain_their_exact_producers_and_case_subject() {
    assert_immutable_case_call_results(
        "let first = project(left, on: context)\n                let second = project(right, on: context)\n                first > second",
        "first > second",
    );
}

#[test]
fn overwritten_mutable_case_call_result_has_no_case_trait_authority() {
    let source = SOURCE.replace(
        "Pair::Paired(left, right) => project(left, on: context) > project(right, on: context)",
        "Pair::Paired(left, right) => {\n                let mut first = project(left, on: context)\n                first = project(right, on: context)\n                first > project(right, on: context)\n            }",
    );
    let case = analyze_adt(&source);
    let operation_text = "first > project(right, on: context)";
    let compare = comparison_analysis(&case, operation_text);
    assert!(
        unique_expression(&case, compare, operation_text).case_trait_dispatch.is_none(),
        "an overwritten mutable result must not acquire case-trait authority"
    );
}

#[test]
fn native_checked_call_transfer_fails_closed_for_rest_formal() {
    let case = analyze_adt(REST_SOURCE);

    let operation_text = "projectRest(left, right) > projectRest(left, right)";
    let compare = comparison_analysis(&case, operation_text);
    let operation = unique_expression(&case, compare, operation_text);
    assert!(
        operation.case_trait_dispatch.is_none(),
        "rest-shaped calls do not carry case-local ordering authority"
    );

    let mut calls = compare
        .expressions
        .values()
        .filter(|expression| matches!(source_text(&case, expression), Some("projectRest(left, right)")))
        .collect::<Vec<_>>();
    calls.sort_by_key(|expression| expression.range.start);
    assert_eq!(calls.len(), 2, "both rest-shaped calls are analyzed");
    assert!(
        calls.iter().all(|call| call.checked_case_call_transfer.is_none()),
        "a rest formal is outside the native fixed-argument transfer contract"
    );
}
