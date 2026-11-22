//! Independent finite nominal-route reference model.
//!
//! This module is deliberately detached from `telos_semantic::routes` and
//! `telos_semantic::route_kernel`. It uses integer type identities and a tiny
//! single-inheritance relation so differential tests do not certify the
//! production implementation with its own helpers.

#[derive(Clone, Debug)]
pub(crate) struct Model {
    parents: Vec<Option<usize>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Arm {
    pub(crate) parameters: Vec<usize>,
    pub(crate) result: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FormationFailure {
    Duplicate,
    MissingMeet,
    NonMonotoneResult,
}

impl Model {
    pub(crate) fn new(parents: Vec<Option<usize>>) -> Self {
        Self { parents }
    }

    pub(crate) fn is_subtype(&self, mut sub: usize, sup: usize) -> bool {
        if sub == sup {
            return true;
        }
        let mut remaining = self.parents.len();
        while remaining > 0 {
            let Some(parent) = self.parents.get(sub).copied().flatten() else {
                return false;
            };
            if parent == sup {
                return true;
            }
            sub = parent;
            remaining -= 1;
        }
        false
    }

    fn domain_subtype(&self, left: &Arm, right: &Arm) -> bool {
        left.parameters
            .iter()
            .zip(&right.parameters)
            .all(|(left, right)| self.is_subtype(*left, *right))
    }

    fn strictly_more_specific(&self, left: &Arm, right: &Arm) -> bool {
        self.domain_subtype(left, right) && left.parameters != right.parameters
    }

    fn slot_overlap(&self, left: usize, right: usize) -> bool {
        self.is_subtype(left, right) || self.is_subtype(right, left)
    }

    fn overlap(&self, left: &Arm, right: &Arm) -> bool {
        left.parameters
            .iter()
            .zip(&right.parameters)
            .all(|(left, right)| self.slot_overlap(*left, *right))
    }

    fn meet_domain(&self, left: &Arm, right: &Arm) -> Option<Vec<usize>> {
        left.parameters
            .iter()
            .zip(&right.parameters)
            .map(|(left, right)| {
                if self.is_subtype(*left, *right) {
                    Some(*left)
                } else if self.is_subtype(*right, *left) {
                    Some(*right)
                } else {
                    None
                }
            })
            .collect()
    }

    pub(crate) fn validate(&self, arms: &[Arm]) -> Result<(), FormationFailure> {
        for left in 0..arms.len() {
            for right in (left + 1)..arms.len() {
                if arms[left].parameters == arms[right].parameters {
                    return Err(FormationFailure::Duplicate);
                }

                let left_more = self.strictly_more_specific(&arms[left], &arms[right]);
                let right_more = self.strictly_more_specific(&arms[right], &arms[left]);

                if left_more && !self.is_subtype(arms[left].result, arms[right].result) {
                    return Err(FormationFailure::NonMonotoneResult);
                }
                if right_more && !self.is_subtype(arms[right].result, arms[left].result) {
                    return Err(FormationFailure::NonMonotoneResult);
                }

                if self.overlap(&arms[left], &arms[right]) && !left_more && !right_more {
                    let meet = self.meet_domain(&arms[left], &arms[right]).expect("overlap has a nominal meet");
                    if !arms.iter().any(|candidate| candidate.parameters == meet) {
                        return Err(FormationFailure::MissingMeet);
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) fn select(&self, arms: &[Arm], arguments: &[usize]) -> Option<usize> {
        let applicable = arms
            .iter()
            .enumerate()
            .filter(|(_, arm)| {
                arguments.len() == arm.parameters.len()
                    && arguments
                        .iter()
                        .zip(&arm.parameters)
                        .all(|(argument, parameter)| self.is_subtype(*argument, *parameter))
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();

        let minima = applicable
            .iter()
            .copied()
            .filter(|candidate| {
                !applicable
                    .iter()
                    .copied()
                    .any(|other| other != *candidate && self.strictly_more_specific(&arms[other], &arms[*candidate]))
            })
            .collect::<Vec<_>>();

        if minima.len() == 1 { Some(minima[0]) } else { None }
    }

    pub(crate) fn covering_arms(&self, arms: &[Arm], slot_atoms: &[Vec<usize>]) -> Option<Vec<usize>> {
        fn visit(model: &Model, arms: &[Arm], slot_atoms: &[Vec<usize>], slot: usize, current: &mut Vec<usize>, selected: &mut Vec<usize>) -> bool {
            if slot == slot_atoms.len() {
                let Some(arm) = model.select(arms, current) else {
                    return false;
                };
                if !selected.contains(&arm) {
                    selected.push(arm);
                }
                return true;
            }
            for atom in &slot_atoms[slot] {
                current.push(*atom);
                if !visit(model, arms, slot_atoms, slot + 1, current, selected) {
                    return false;
                }
                current.pop();
            }
            true
        }

        let mut selected = Vec::new();
        if !visit(self, arms, slot_atoms, 0, &mut Vec::new(), &mut selected) {
            return None;
        }
        selected.sort_unstable();
        Some(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oracle_requires_the_diagonal_meet() {
        // 0 Any, 1 A, 2 A1, 3 B, 4 B1, 5 R.
        let model = Model::new(vec![None, Some(0), Some(1), Some(0), Some(3), Some(0)]);
        let arms = vec![
            Arm {
                parameters: vec![2, 3],
                result: 5,
            },
            Arm {
                parameters: vec![1, 4],
                result: 5,
            },
        ];
        assert_eq!(model.validate(&arms), Err(FormationFailure::MissingMeet));

        let mut repaired = arms;
        repaired.push(Arm {
            parameters: vec![2, 4],
            result: 5,
        });
        assert_eq!(model.validate(&repaired), Ok(()));
    }

    #[test]
    fn oracle_returns_none_for_miss_and_wrong_arity() {
        let model = Model::new(vec![None, Some(0), Some(0)]);
        let arms = vec![Arm {
            parameters: vec![1],
            result: 0,
        }];
        assert_eq!(model.select(&arms, &[2]), None, "a genuine route miss is not an oracle panic");
        assert_eq!(model.select(&arms, &[]), None, "too few arguments cannot be admitted by zip truncation");
        assert_eq!(model.select(&arms, &[1, 1]), None, "too many arguments cannot be admitted by zip truncation");
    }

    #[test]
    fn oracle_selects_the_unique_most_specific_arm() {
        let model = Model::new(vec![None, Some(0), Some(1), Some(0), Some(3), Some(0)]);
        let arms = vec![
            Arm {
                parameters: vec![1, 3],
                result: 5,
            },
            Arm {
                parameters: vec![2, 3],
                result: 5,
            },
            Arm {
                parameters: vec![1, 4],
                result: 5,
            },
            Arm {
                parameters: vec![2, 4],
                result: 5,
            },
        ];
        assert_eq!(model.select(&arms, &[2, 4]), Some(3));
        assert_eq!(model.select(&arms, &[2, 3]), Some(1));
        assert_eq!(model.select(&arms, &[1, 4]), Some(2));
        assert_eq!(model.select(&arms, &[1, 3]), Some(0));
    }
}
