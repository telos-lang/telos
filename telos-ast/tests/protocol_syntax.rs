use telos_ast::ast::{ProtocolMemberKind, Statement, TypeAnnotationExpr};
use telos_ast::parse_source;

#[test]
fn protocol_declaration_and_exact_modifier_parse() {
    let source = r#"protocol Ledger {
  optional balance -> Int
  debit(_ amount: Int) -> Bool
  label: String
}

exact protocol Closed {
  [_ index: Int] -> Int
  mut value: String
}

export protocol Exported<T> is Ledger where T <: Object {
  get(_ key: T) -> Int
}

export exact protocol ExportedExact {
  ping -> Unit
}
"#;
    let program = parse_source(source, 0).expect("protocol declarations parse");
    assert_eq!(program.statements.len(), 4);

    let Statement::Protocol(ledger) = &program.statements[0] else {
        panic!("expected protocol declaration");
    };
    assert_eq!(ledger.name, "Ledger");
    assert!(!ledger.is_exact);
    assert!(ledger.export_range.is_none());
    assert_eq!(ledger.members.len(), 3);
    assert!(ledger.members[0].optional);
    assert!(matches!(&ledger.members[0].kind, ProtocolMemberKind::Getter { name, .. } if name == "balance"));
    assert!(!ledger.members[1].optional);
    assert!(matches!(&ledger.members[1].kind, ProtocolMemberKind::Method { name, .. } if name == "debit"));
    assert!(matches!(&ledger.members[2].kind, ProtocolMemberKind::Property { name, mutable: false, .. } if name == "label"));

    let Statement::Protocol(closed) = &program.statements[1] else {
        panic!("expected exact protocol declaration");
    };
    assert!(closed.is_exact);
    assert!(matches!(&closed.members[0].kind, ProtocolMemberKind::IndexGet { .. }));
    assert!(matches!(&closed.members[1].kind, ProtocolMemberKind::Property { name, mutable: true, .. } if name == "value"));

    let Statement::Protocol(exported) = &program.statements[2] else {
        panic!("expected exported protocol");
    };
    assert!(exported.export_range.is_some());
    assert!(!exported.is_exact);
    assert_eq!(exported.generic_parameters.len(), 1);
    assert_eq!(exported.super_protocols.len(), 1);
    assert!(exported.where_clause.is_some());

    let Statement::Protocol(exported_exact) = &program.statements[3] else {
        panic!("expected exported exact protocol");
    };
    assert!(exported_exact.export_range.is_some());
    assert!(exported_exact.is_exact);
}

#[test]
fn protocol_and_exact_protocol_type_annotations_parse_with_tails_and_contextual_words() {
    let source = r#"let open: protocol { area -> Int; optional tag: String; **Rest } = value
let closed: exact protocol { next -> Node } = node
class Methods {
  exact -> Int { 1 }
  protocol -> Int { 2 }
}
let exact = Self.exact
let protocol = Self.protocol
"#;
    let program = parse_source(source, 0).expect("protocol type expressions and contextual words parse");
    assert_eq!(program.statements.len(), 5);

    let Statement::Let(open_let) = &program.statements[0] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { is_exact, members, tail, .. } = &open_let.annotation.as_ref().unwrap().expr else {
        panic!("expected protocol type annotation");
    };
    assert!(!*is_exact);
    assert_eq!(members.len(), 2);
    assert!(tail.is_some());

    let Statement::Let(closed_let) = &program.statements[1] else {
        panic!("expected let");
    };
    let TypeAnnotationExpr::Protocol { is_exact, members, tail, .. } = &closed_let.annotation.as_ref().unwrap().expr else {
        panic!("expected exact protocol type annotation");
    };
    assert!(*is_exact);
    assert_eq!(members.len(), 1);
    assert!(tail.is_none());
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
