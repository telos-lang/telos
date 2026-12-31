// Standalone audit witness. Build against a named telos_semantic rlib.
use telos_semantic::static_value::StaticValueStore;
use telos_semantic::types::relation::{
    RelationAuthorityKey, ScopedRelationCache, check_subtype_bounded_with_cache,
};
use telos_semantic::types::type_form_identity::{equal_bounded, hash_bounded};
use telos_semantic::types::*;

fn main() {
    let mut s = TypeStore::new();
    let h = MapTypeHierarchy::new();
    let token = CancellationToken::new();
    let mut values = StaticValueStore::new();
    let yes = values.intern_bool(true);
    let no = values.intern_bool(false);
    let u = values.intern_unit();
    let t = s.exact(&values, yes).unwrap();
    let f = s.exact(&values, no).unwrap();
    let one = s.exact(&values, u).unwrap();
    let TypeData::Exact(v) = *s.get(t) else { unreachable!() };
    let b = s.value_classifier(v).unwrap();
    let n = s.never();
    let unit = s.unit();
    let either = s.union(&[t, f]);
    let both = s.intersection(&[t, f]);
    let left = s.union(&[t, unit]);
    let right = s.union(&[f, unit]);
    let meet = s.intersection(&[left, right]);
    let empty = s.tuple(Box::new([
        TupleTypeElement::unlabeled(b), TupleTypeElement::unlabeled(n),
    ]));
    let check = |s: &mut TypeStore, a, z| {
        check_subtype_bounded(s, &h, a, z, &mut QueryBudget::default(), &token)
    };
    for (name, a, z) in [
        ("true <: Bool", t, b),
        ("false <: Bool", f, b),
        ("true <: false", t, f),
        ("true | false <: Bool", either, b),
        ("Bool <: true | false", b, either),
        ("true & false <: Never", both, n),
        ("Unit <: exact(())", unit, one),
        ("exact(()) <: Unit", one, unit),
        ("Unit <: L & R", unit, meet),
        ("L & R <: L", meet, left),
        ("L & R <: R", meet, right),
        ("L & R <: Unit", meet, unit),
        ("(Bool, Never) <: Never", empty, n),
    ] {
        let result = check(&mut s, a, z);
        println!("{name}: {result:?} definitive_negative={}", result.is_definitively_refuted());
    }
    for (name, a, z) in [
        ("Bool == true | false", b, either),
        ("Never == true & false", n, both),
        ("Unit == exact(())", unit, one),
        ("Never == (Bool, Never)", n, empty),
        ("true | false == false | true", either, s.union(&[f, t])),
    ] {
        let eq = equal_bounded(&mut s, &h, a, z, &mut QueryBudget::default(), &token);
        let ha = hash_bounded(&mut s, &h, a, &mut QueryBudget::default(), &token);
        let hz = hash_bounded(&mut s, &h, z, &mut QueryBudget::default(), &token);
        println!("{name}: {eq:?} hashes=({ha:?}, {hz:?})");
    }
    let authority = RelationAuthorityKey {
        store_id: s.id(), variance_epoch: s.variance_epoch(),
        hierarchy_token: 1, assumptions_token: 0,
    };
    let mut cache = ScopedRelationCache::default();
    for round in 1..=2 {
        let result = check_subtype_bounded_with_cache(
            &mut s, &h, both, n, &mut QueryBudget::default(), &token,
            &mut cache, authority, || (), |_| {},
        );
        println!("meet vs bottom round {round}: {result:?} entries={} hits={}", cache.len(), cache.hits);
    }
    let exhausted = check_subtype_bounded(
        &mut s, &h, both, n, &mut QueryBudget::new(0), &token,
    );
    println!("zero steps: {exhausted:?}");

    // Exact denotations in the closed universe {true, false, ()}.
    // Each bit records one distinct value. No top or open type is in this table.
    let cases = [
        ("T", t, 1u8), ("F", f, 2), ("B", b, 3), ("U", unit, 4),
        ("E", one, 4), ("N", n, 0), ("TF", either, 3), ("I", both, 0),
        ("L", left, 5), ("R", right, 6), ("M", meet, 4), ("P", empty, 0),
    ];
    let (mut correct, mut false_yes, mut false_no, mut unresolved) = (0, 0, 0, 0);
    for (label, a, mask) in cases {
        let mut errors = vec![];
        for (target, z, allowed) in cases {
            let expect = mask & !allowed == 0;
            let result = check(&mut s, a, z);
            if result.is_proven() {
                if expect { correct += 1 } else { false_yes += 1; errors.push(("+", target)) }
            } else if result.is_definitively_refuted() {
                if expect { false_no += 1; errors.push(("-", target)) } else { correct += 1 }
            } else {
                unresolved += 1;
            }
        }
        if !errors.is_empty() { println!("disagreements from {label}: {errors:?}"); }
    }
    println!("correct={correct} false_proof={false_yes} false_refutation={false_no} other={unresolved}");
}
