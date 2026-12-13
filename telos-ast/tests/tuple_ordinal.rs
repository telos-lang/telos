use telos_ast::{
    ast::{Expr, PropertyKey, Statement},
    parse_source,
};

#[test]
fn ordinal_chains_preserve_decimal_magnitudes_and_ranges() {
    let parsed = parse_source("t.0.18446744073709551616", 0).unwrap();
    let Statement::Expr {
        expr: Expr::GetProperty(outer),
        ..
    } = &parsed.statements[0]
    else {
        panic!()
    };
    assert_eq!(outer.property, PropertyKey::Ordinal("18446744073709551616".into()));
    let span = outer.property_range.unwrap();
    assert_eq!((span.start, span.end), (4, 24));
    let Expr::GetProperty(inner) = &outer.object else { panic!() };
    assert_eq!(inner.property, PropertyKey::Ordinal("0".into()));
}

#[test]
fn ordinal_boundaries() {
    for source in ["t.00", "t.1_0", "t.2i", "t.0x10", "t.3e2", "t.0()", "t.0<Int>()", "t.0 = 1", "t.1 += 2", "t?.0"] {
        assert!(parse_source(source, 0).is_err(), "{source}");
    }
    for source in ["t.0..3", "t.0 + .5", "(.5, .25).0"] {
        parse_source(source, 0).unwrap_or_else(|err| panic!("{source} {err:?}"));
    }
    let parsed = parse_source("t\n.5", 0).unwrap();
    assert_eq!(parsed.statements.len(), 2);
}
