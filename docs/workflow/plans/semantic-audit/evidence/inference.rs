// Permutations of two bounds and an equality. Inputs use proper closed types.
use telos_semantic::checker::inference::{
    ConstraintOrigin, InferenceOutcome, InferenceRelation::{Equivalent, Subtype},
    InferenceSession, InferenceTerm::{Canonical, Var},
};
use telos_semantic::types::*;

fn main() {
    let mut s = TypeStore::new();
    let h = MapTypeHierarchy::new();
    let top = s.any();
    let bottom = s.never();
    let unit = s.unit();
    let atom = s.exact_int(1);
    let orders = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    for (label, lower, upper) in [("impossible", top, bottom), ("forced", unit, unit)] {
        for order in orders {
            let mut session = InferenceSession::new();
            let x = session.fresh_variable(KindId::TYPE);
            let y = session.fresh_variable(KindId::TYPE);
            let relations = [
                Subtype(Canonical(lower), Var(x)),
                Subtype(Var(y), Canonical(upper)),
                Equivalent(Var(x), Var(y)),
            ];
            for index in order {
                session.add_constraint(relations[index].clone(), ConstraintOrigin::Explicit, None);
            }
            let result = session.solve(&mut s, &h);
            print!("{label} {order:?} ");
            match result {
                InferenceOutcome::Solved(answer) => {
                    let a = answer.substitutions[&x];
                    let z = answer.substitutions[&y];
                    println!("solved equal={} both_unit={}", a == z, a == unit && z == unit);
                }
                InferenceOutcome::Conflicting(_) => println!("conflicting"),
                other => println!("{other:?}"),
            }
        }
    }
    for bounds in [[unit, top], [top, unit], [atom, unit], [unit, atom]] {
        let mut session = InferenceSession::new();
        let x = session.fresh_variable(KindId::TYPE);
        for bound in bounds {
            session.add_constraint(Subtype(Canonical(bound), Var(x)), ConstraintOrigin::Explicit, None);
        }
        let result = session.solve(&mut s, &h);
        print!("lowers {bounds:?} ");
        match result {
            InferenceOutcome::Solved(answer) => {
                let chosen = answer.substitutions[&x];
                let valid = bounds.iter().all(|a| {
                    check_subtype_bounded(
                        &mut s, &h, *a, chosen, &mut QueryBudget::default(), &CancellationToken::new(),
                    ).is_proven()
                });
                println!("solved {chosen:?} all_fit={valid} is_top={}", chosen == top);
            }
            other => println!("{other:?}"),
        }
    }
}
