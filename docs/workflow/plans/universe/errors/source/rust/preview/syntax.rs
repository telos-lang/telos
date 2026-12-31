//! This file is attached as a test only to the temporary patched parser.
use telos_ast::{
    ast::{Expr, PackItem, Statement},
    parse_source,
};

fn expression(source: &str) -> Expr {
    let mut program = parse_source(source, 0).unwrap();
    assert_eq!(program.statements.len(), 1);
    let Statement::Expr { expr, .. } = program.statements.remove(0) else {
        panic!("expected expression")
    };
    expr
}

#[test]
fn propagation_keeps_operand_and_token_range() {
    let Expr::Propagate { operand, question, .. } = expression("read(1)?") else {
        panic!("missing propagation")
    };
    assert_eq!(question.start..question.end, 7..8);
    assert_eq!(operand.range().start..operand.range().end, 0..7);
    assert!(parse_source("read()\n?", 0).is_err());
    assert!(matches!(expression("(read()?).field"), Expr::GetProperty(_)));
    for source in ["x?.name", "x ?? defaultValue"] {
        assert!(!matches!(expression(source), Expr::Propagate { .. }));
    }
}

#[test]
fn catch_has_hygienic_target_and_two_bindings() {
    let Expr::TryScope { expanded, .. } = expression("try { work() } catch problem, event { event.rethrow() }") else {
        panic!("missing callback boundary")
    };
    let Expr::MethodCall(call) = *expanded else { panic!("missing handler send") };
    assert_eq!(call.method, "on");
    assert!(matches!(
        call.args[0],
        PackItem::Positional {
            expr: Expr::HandlerTarget { ty: None, .. },
            ..
        }
    ));
    let PackItem::Positional {
        expr: Expr::Block(handler), ..
    } = &call.args[1]
    else {
        panic!("missing handler")
    };
    assert_eq!(handler.params.fixed.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["problem", "event"]);
}

#[test]
fn ordered_handlers_wrap_the_previous_send_in_a_new_closure() {
    let Expr::TryScope { expanded, .. } = expression(
        "try { work() } on Frame<Int> e { retry(e) } on IndexingError::Key(key: _) e, r { r.rethrow() } catch last { log(last) } ensure { close() }",
    ) else {
        panic!("missing scope")
    };
    let Expr::MethodCall(outer) = *expanded else { panic!("missing ensure") };
    assert_eq!(outer.method, "ensure");
    let Expr::Block(receiver) = outer.object else {
        panic!("eager result became receiver")
    };
    assert!(receiver.params.fixed.is_empty());
    assert!(matches!(receiver.body[0], Statement::Expr { expr: Expr::MethodCall(_), .. }));
    assert!(parse_source("try { work() } ensure { close() }", 0).is_ok());
}
#[test]
fn rejects_invalid_handler_order_and_arity() {
    for bad in [
        "try { work() }",
        "try { work() } catch a {} catch b {}",
        "try { work() } catch a {} on E b {}",
        "try { work() } catch a,b,c {}",
        "try { work() } ensure {} catch a {}",
        "try { work() } ensure {} ensure {}",
    ] {
        assert!(parse_source(bad, 0).is_err(), "{bad}");
    }
}
#[test]
fn complete_future_surface_parses() {
    parse_source(include_str!("language.telos"), 0).unwrap();
}
