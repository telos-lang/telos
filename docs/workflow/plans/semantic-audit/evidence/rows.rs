// Compare membership of the same Boolean as a value and as a Record key.
use telos_semantic::static_value::StaticValueStore;
use telos_semantic::static_value::membership::{StaticMembershipTables, static_value_in_type};
use telos_semantic::types::relation::{check_field_key_domain_membership, lookup_unordered_field};
use telos_semantic::types::row::AnonymousRecordRemainder;
use telos_semantic::types::*;
use telos_semantic::FieldKey;

fn main() {
    let mut s = TypeStore::new();
    let h = MapTypeHierarchy::new();
    let token = CancellationToken::new();
    let mut values = StaticValueStore::new();
    let yes = values.intern_bool(true);
    let no = values.intern_bool(false);
    let t = s.exact(&values, yes).unwrap();
    let f = s.exact(&values, no).unwrap();
    let TypeData::Exact(v) = *s.get(t) else { unreachable!() };
    let b = s.value_classifier(v).unwrap();
    let unit = s.unit();
    let tables = StaticMembershipTables { data: &Default::default(), enums: &Default::default() };
    let key = FieldKey::bool(true);
    let tail = |key_type, value_type| {
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type })
    };
    let target = s.record_row_type_checked(
        vec![RecordRowField::optional(key.clone(), b)], tail(b, s.any()),
    ).unwrap();
    let concrete = s.record_row_type_checked(
        vec![RecordRowField::required(key.clone(), unit)], RecordRowTail::Closed,
    ).unwrap();
    let check = |s: &mut TypeStore, a, z| {
        check_subtype_bounded(s, &h, a, z, &mut QueryBudget::default(), &token)
    };
    println!("Unit <: Bool: {:?}", check(&mut s, unit, b));
    println!("concrete <: target: {:?}", check(&mut s, concrete, target));
    for (name, k) in [("Bool", b), ("exact(true)", t), ("exact(false)", f)] {
        let row = s.record_row_checked(vec![], tail(k, unit)).unwrap();
        let source = s.record_row_type_checked(vec![], tail(k, unit)).unwrap();
        println!("key domain {name}");
        println!("  value true: {:?}", static_value_in_type(&mut values, &mut s, &h, tables, yes, k));
        println!("  key true: {:?}", check_field_key_domain_membership(
            &mut s, &h, &key, k, &mut QueryBudget::default(), &token,
        ));
        println!("  lookup true: {:?}", lookup_unordered_field(
            &mut s, &h, row, &key, &mut QueryBudget::default(), &token,
        ));
        println!("  concrete <: source: {:?}", check(&mut s, concrete, source));
        println!("  source <: target: {:?}", check(&mut s, source, target));
    }
    let empty = s.record_row_type_checked(
        vec![RecordRowField::symbol_required("x", b), RecordRowField::symbol_required("y", s.never())],
        RecordRowTail::Closed,
    ).unwrap();
    let n = s.never();
    println!("required Never field <: Never: {:?}", check(&mut s, empty, n));
}
