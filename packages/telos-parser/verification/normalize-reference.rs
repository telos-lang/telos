//! Independent Rust oracle for the shared, source-level expression subset.
//! Unsupported or already-lowered forms are rejected, never silently erased.

use telos_ast::ast::{BinaryOp, Expr, PackItem, PackLabel, RelationOp, Statement, UnaryOp};

fn node(kind: &str, children: Vec<String>) -> String {
    format!("({kind}{})", children.into_iter().map(|s| format!(" {s}")).collect::<String>())
}

fn atom(kind: &str, text: &str) -> String {
    node(kind, vec![format!("{}:{text}", text.len())])
}

fn binary(op: &BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::IntegerDivide => "~/",
        BinaryOp::Power => "**",
        BinaryOp::Modulo => "%",
        BinaryOp::ShiftLeft => "<<",
        BinaryOp::ShiftRight => ">>",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitXor => "^",
        BinaryOp::BitOr => "|",
        BinaryOp::Equal => "==",
        BinaryOp::Same => "===",
        BinaryOp::NotEqual => "!=",
        BinaryOp::LessThan => "<",
        BinaryOp::LessThanOrEqual => "<=",
        BinaryOp::GreaterThan => ">",
        BinaryOp::GreaterThanOrEqual => ">=",
        BinaryOp::Compare => "<=>",
        BinaryOp::And => "and",
        BinaryOp::Or => "or",
    }
}

fn relation(op: &RelationOp) -> &'static str {
    match op {
        RelationOp::Binary(op) => binary(op),
        RelationOp::Understands => "understands",
    }
}

fn arguments(args: &[PackItem], source: &str) -> Result<String, String> {
    let mut children = Vec::new();
    for arg in args {
        children.push(match arg {
            PackItem::Positional { expr, .. } => node("pos", vec![normalize(expr, source)?]),
            PackItem::Labeled { label: PackLabel::Static { text, .. }, value, .. } => {
                node("label", vec![atom("name", text), normalize(value, source)?])
            }
            other => return Err(format!("unsupported pack item: {other:?}")),
        });
    }
    Ok(node("args", children))
}

fn optional(value: Option<&Expr>, source: &str) -> Result<String, String> {
    match value {
        Some(value) => normalize(value, source),
        None => Ok("(absent)".to_owned()),
    }
}

fn normalize(expr: &Expr, source: &str) -> Result<String, String> {
    let normalized = match expr {
        Expr::Var { value, .. } | Expr::Field { value, .. } => atom("name", value),
        Expr::Int { range, .. } | Expr::Float { range, .. } |
        Expr::Char { range, .. } | Expr::String { range, .. } |
        Expr::Boolean { range, .. } => atom("literal", &source[range.start..range.end]),
        Expr::Unary(value) => {
            let op = match value.op {
                UnaryOp::Plus => "+",
                UnaryOp::Minus => "-",
                UnaryOp::Not => "not",
                UnaryOp::BitNot => "~",
            };
            node("unary", vec![atom("op", op), normalize(&value.expr, source)?])
        }
        Expr::Binary(value) => node("binary", vec![
            atom("op", binary(&value.op)),
            normalize(&value.left, source)?,
            normalize(&value.right, source)?,
        ]),
        Expr::MatchTest(value) if !value.negated => {
            let telos_ast::ast::Pattern::Name { name, .. } = &value.pattern else {
                return Err(format!("unsupported match pattern: {:?}", value.pattern));
            };
            node("matches", vec![normalize(&value.subject, source)?, atom("pattern-name", name)])
        }
        Expr::ComparisonChain(value) => {
            let operators = node("ops", value.operators.iter().map(|op| atom("op", relation(op))).collect());
            let operands = node("operands", value.operands.iter().map(|e| normalize(e, source)).collect::<Result<_, _>>()?);
            node("chain", vec![operators, operands])
        }
        Expr::Range(value) => node("range", vec![
            atom("op", if value.upper_inclusive { "..=" } else { ".." }),
            optional(value.lower.as_ref(), source)?,
            optional(value.upper.as_ref(), source)?,
        ]),
        Expr::Membership(value) => node("membership", vec![
            atom("op", if value.negated { "not in" } else { "in" }),
            normalize(&value.left, source)?,
            normalize(&value.right, source)?,
        ]),
        Expr::IsMembership(value) => node("candidate", vec![
            atom("op", match (value.strict, value.negated) {
                (false, false) => "is in",
                (false, true) => "is not in",
                (true, false) => "is! in",
                (true, true) => "is! not in",
            }),
            normalize(&value.left, source)?,
            normalize(&value.candidates, source)?,
        ]),
        Expr::GetProperty(value) if value.property_range.is_some() => node("member", vec![
            normalize(&value.object, source)?, match &value.property { telos_ast::ast::PropertyKey::Named(name) => atom("name", name), telos_ast::ast::PropertyKey::Ordinal(digits) => atom("ordinal", digits) },
        ]),
        Expr::MethodCall(value) if value.method_range.is_some() && value.type_arguments.is_none() => {
            let callee = node("member", vec![normalize(&value.object, source)?, atom("name", &value.method)]);
            node("call", vec![callee, arguments(&value.args, source)?])
        }
        Expr::UnqualifiedCall(value) if value.type_arguments.is_none() => node("call", vec![
            atom("name", &value.name), arguments(&value.args, source)?,
        ]),
        Expr::Index(value) => node("subscript", vec![
            normalize(&value.object, source)?, arguments(&value.args, source)?,
        ]),
        other => return Err(format!("unsupported normalized expression: {other:?}")),
    };
    Ok(normalized)
}

fn main() {
    // Each line is a distinct expression fixture. Reject blank/non-expression
    // programs, parser failures, and unsupported shapes.
    let path = std::env::args().nth(1).expect("expression fixture path");
    let input = std::fs::read_to_string(path).expect("expression fixtures");
    for (index, source) in input.lines().enumerate() {
        if source.is_empty() || source.starts_with("//") {
            continue;
        }
        let program = telos_ast::parse_source(source, 0)
            .unwrap_or_else(|error| panic!("fixture {}: {source}: {error:?}", index + 1));
        let [Statement::Expr { expr, .. }] = program.statements.as_slice() else {
            panic!("fixture {} must contain one expression: {source}", index + 1);
        };
        println!("{}\t{}", index + 1, normalize(expr, source)
            .unwrap_or_else(|error| panic!("fixture {}: {source}: {error}", index + 1)));
    }
}
