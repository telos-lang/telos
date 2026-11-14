use telos_ast::ast::{ProtocolMemberKind, ProtocolTail, Statement, TypeAnnotationExpr};
use telos_ast::parse_source;

#[test]
fn protocol_declaration_and_tail_forms_parse() {
    let source = r#"protocol Closed {
  optional balance -> Int
  debit(_ amount: Int) -> Bool
  label: String
}

protocol Open {
  [_ index: Int] -> Int
  mut value: String
  ...
}

export protocol Exported<T> is Closed where T <: Object {
  get(_ key: T) -> Int
}

export protocol ExportedOpen {
  ping -> Unit
  ...
}
"#;
    let program = parse_source(source, 0).expect("protocol declarations parse");
    assert_eq!(program.statements.len(), 4);

    let Statement::Protocol(closed) = &program.statements[0] else {
        panic!("expected closed protocol declaration");
    };
    assert_eq!(closed.name, "Closed");
    assert!(matches!(closed.tail, ProtocolTail::Closed));
    assert!(closed.export_range.is_none());
    assert_eq!(closed.members.len(), 3);
    assert!(closed.members[0].optional);
    assert!(matches!(&closed.members[0].kind, ProtocolMemberKind::Getter { name, .. } if name == "balance"));
    assert!(!closed.members[1].optional);
    assert!(matches!(&closed.members[1].kind, ProtocolMemberKind::Method { name, .. } if name == "debit"));
    assert!(matches!(&closed.members[2].kind, ProtocolMemberKind::Property { name, mutable: false, .. } if name == "label"));

    let Statement::Protocol(open) = &program.statements[1] else {
        panic!("expected open protocol declaration");
    };
    assert!(matches!(open.tail, ProtocolTail::Open(_)));
    assert!(matches!(&open.members[0].kind, ProtocolMemberKind::IndexGet { .. }));
    assert!(matches!(&open.members[1].kind, ProtocolMemberKind::Property { name, mutable: true, .. } if name == "value"));

    let Statement::Protocol(exported) = &program.statements[2] else {
        panic!("expected exported protocol");
    };
    assert!(exported.export_range.is_some());
    assert!(matches!(exported.tail, ProtocolTail::Closed));
    assert_eq!(exported.generic_parameters.len(), 1);
    assert_eq!(exported.super_protocols.len(), 1);
    assert!(exported.where_clause.is_some());

    let Statement::Protocol(exported_open) = &program.statements[3] else {
        panic!("expected exported open protocol");
    };
    assert!(exported_open.export_range.is_some());
    assert!(matches!(exported_open.tail, ProtocolTail::Open(_)));
}

#[test]
fn protocol_type_annotations_parse_with_tails_and_contextual_words() {
    let source = r#"let captured: protocol { area -> Int; optional tag: String; **Rest } = value
let closed: protocol { next -> Node } = node
let open: protocol { next -> Node; ... } = node
let empty_closed: protocol {} = nothing
let empty_open: protocol { ... } = anything
class Methods {
  exact -> Int { 1 }
  protocol -> Int { 2 }
}
let exact = Self.exact
let protocol = Self.protocol
"#;
    let program = parse_source(source, 0).expect("protocol type expressions and contextual words parse");
    assert_eq!(program.statements.len(), 8);

    let Statement::Let(captured_let) = &program.statements[0] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { members, tail, .. } = &captured_let.annotation.as_ref().unwrap().expr else {
        panic!("expected protocol type annotation");
    };
    assert_eq!(members.len(), 2);
    assert!(matches!(tail, ProtocolTail::Variable { .. }));

    let Statement::Let(closed_let) = &program.statements[1] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { members, tail, .. } = &closed_let.annotation.as_ref().unwrap().expr else {
        panic!("expected closed protocol type annotation");
    };
    assert_eq!(members.len(), 1);
    assert!(matches!(tail, ProtocolTail::Closed));

    let Statement::Let(open_let) = &program.statements[2] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { members, tail, .. } = &open_let.annotation.as_ref().unwrap().expr else {
        panic!("expected open protocol type annotation");
    };
    assert_eq!(members.len(), 1);
    assert!(matches!(tail, ProtocolTail::Open(_)));

    let Statement::Let(empty_closed_let) = &program.statements[3] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { members, tail, .. } = &empty_closed_let.annotation.as_ref().unwrap().expr else {
        panic!("expected empty closed protocol type annotation");
    };
    assert!(members.is_empty());
    assert!(matches!(tail, ProtocolTail::Closed));

    let Statement::Let(empty_open_let) = &program.statements[4] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { members, tail, .. } = &empty_open_let.annotation.as_ref().unwrap().expr else {
        panic!("expected empty open protocol type annotation");
    };
    assert!(members.is_empty());
    assert!(matches!(tail, ProtocolTail::Open(_)));
}

#[test]
fn protocol_rejects_exact_modifier_and_non_terminal_tails() {
    let cases = [
        "exact protocol P { ping -> Unit }\n",
        "let x: exact protocol { ping -> Unit } = value\n",
        "protocol Bad {\n  ...\n  ping -> Unit\n}\n",
        "protocol Bad {\n  ping -> Unit\n  ...\n  **R\n}\n",
        "protocol Bad {\n  ping -> Unit\n  **R\n  ...\n}\n",
        "protocol Bad {\n  **R\n  ping -> Unit\n}\n",
        "protocol Bad {\n  ping -> Unit\n  ...\n  ...\n}\n",
    ];
    for bad in cases {
        assert!(parse_source(bad, 0).is_err(), "expected syntax error for:\n{bad}");
    }
}

#[test]
fn protocol_rejects_executable_member_bodies() {
    let bad = "protocol Bad {\n  area -> Int { 1 }\n}\n";
    let err = parse_source(bad, 0).expect_err("protocol member with body should fail");
    assert!(
        format!("{:?}", err.kind).contains("executable bodies"),
        "unexpected error: {err:?}"
    );
}
