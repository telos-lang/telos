//! Discrete interval partitions for pattern coverage.
//!
//! Each partition covers the entire domain. Every input interval either
//! contains or is disjoint from each partition element.

use num_bigint::BigInt;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum IntLower {
    NegInf,
    Included(BigInt),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum IntUpper {
    Included(BigInt),
    PosInf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct IntInterval {
    pub lo: IntLower,
    pub hi: IntUpper,
}

impl IntInterval {
    /// Normalize a possibly unbounded range into a nonempty closed interval.
    pub(crate) fn from_bounds(lo: Option<BigInt>, hi: Option<BigInt>, inclusive_upper: bool) -> Option<Self> {
        let hi = hi.map(|value| if inclusive_upper { value } else { value - 1 });
        if let (Some(lo), Some(hi)) = (&lo, &hi) {
            if lo > hi {
                return None;
            }
        }
        Some(Self {
            lo: lo.map_or(IntLower::NegInf, IntLower::Included),
            hi: hi.map_or(IntUpper::PosInf, IntUpper::Included),
        })
    }

    pub(crate) fn contains(&self, other: &Self) -> bool {
        self.lo <= other.lo && self.hi >= other.hi
    }
}

/// Split at each finite lower bound and immediately after each finite upper
/// bound. Charge the caller's query budget while visiting inputs and outputs.
pub(crate) fn int_partition<'a, E>(
    intervals: impl IntoIterator<Item = &'a IntInterval>,
    mut charge: impl FnMut() -> Result<(), E>,
) -> Result<Vec<IntInterval>, E> {
    let mut cuts = BTreeSet::new();
    for interval in intervals {
        charge()?;
        if let IntLower::Included(lo) = &interval.lo {
            cuts.insert(lo.clone());
        }
        if let IntUpper::Included(hi) = &interval.hi {
            cuts.insert(hi + 1);
        }
    }
    let mut result = Vec::with_capacity(cuts.len() + 1);
    let mut lo = IntLower::NegInf;
    for cut in cuts {
        charge()?;
        result.push(IntInterval {
            lo,
            hi: IntUpper::Included(&cut - 1),
        });
        lo = IntLower::Included(cut);
    }
    charge()?;
    result.push(IntInterval { lo, hi: IntUpper::PosInf });
    Ok(result)
}

// Dense ordinals omit the surrogate range U+D800..=U+DFFF.
pub(crate) const CHAR_ORD_MAX: u32 = 0x10F7FF;

pub(crate) fn scalar_to_ord(ch: char) -> u32 {
    let scalar = ch as u32;
    if scalar <= 0xD7FF { scalar } else { scalar - 0x800 }
}

pub(crate) fn ord_to_scalar(ord: u32) -> Option<char> {
    if ord > CHAR_ORD_MAX {
        return None;
    }
    char::from_u32(if ord <= 0xD7FF { ord } else { ord + 0x800 })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CharInterval {
    pub lo_ord: u32,
    pub hi_ord: u32,
}

impl CharInterval {
    pub(crate) fn from_bounds(lo: Option<char>, hi: Option<char>, inclusive_upper: bool) -> Option<Self> {
        let lo_ord = lo.map_or(0, scalar_to_ord);
        let hi_ord = match hi {
            Some(hi) if !inclusive_upper => scalar_to_ord(hi).checked_sub(1)?,
            Some(hi) => scalar_to_ord(hi),
            None => CHAR_ORD_MAX,
        };
        (lo_ord <= hi_ord).then_some(Self { lo_ord, hi_ord })
    }

    pub(crate) fn contains(&self, other: &Self) -> bool {
        self.lo_ord <= other.lo_ord && self.hi_ord >= other.hi_ord
    }
}

pub(crate) fn char_partition<'a, E>(
    intervals: impl IntoIterator<Item = &'a CharInterval>,
    mut charge: impl FnMut() -> Result<(), E>,
) -> Result<Vec<CharInterval>, E> {
    let mut cuts = BTreeSet::new();
    for interval in intervals {
        charge()?;
        if interval.lo_ord > 0 {
            cuts.insert(interval.lo_ord);
        }
        if interval.hi_ord < CHAR_ORD_MAX {
            cuts.insert(interval.hi_ord + 1);
        }
    }
    let mut result = Vec::with_capacity(cuts.len() + 1);
    let mut lo_ord = 0;
    for cut in cuts {
        charge()?;
        result.push(CharInterval { lo_ord, hi_ord: cut - 1 });
        lo_ord = cut;
    }
    charge()?;
    result.push(CharInterval { lo_ord, hi_ord: CHAR_ORD_MAX });
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free() -> Result<(), ()> {
        Ok(())
    }

    #[test]
    fn integer_partition_handles_unbounded_and_large_values() {
        let large = BigInt::parse_bytes(b"999999999999999999999999999999999999999", 10).unwrap();
        let left = IntInterval::from_bounds(None, Some(0.into()), false).unwrap();
        let zero = IntInterval::from_bounds(Some(0.into()), Some(0.into()), true).unwrap();
        let right = IntInterval::from_bounds(Some(1.into()), Some(large.clone()), true).unwrap();
        let tail = IntInterval::from_bounds(Some(&large + 1), None, true).unwrap();
        let inputs = [&left, &zero, &right, &tail];
        let parts = int_partition(inputs, free).unwrap();
        assert!(parts.iter().eq(inputs));
        for part in &parts {
            assert_eq!(inputs.iter().filter(|interval| interval.contains(part)).count(), 1);
        }
        assert!(IntInterval::from_bounds(Some(1.into()), Some(1.into()), false).is_none());
    }

    #[test]
    fn char_partition_crosses_surrogate_gap_without_a_hole() {
        assert_eq!(scalar_to_ord('\u{d7ff}'), 0xd7ff);
        assert_eq!(scalar_to_ord('\u{e000}'), 0xd800);
        assert_eq!(ord_to_scalar(CHAR_ORD_MAX), Some('\u{10ffff}'));
        assert_eq!(ord_to_scalar(CHAR_ORD_MAX + 1), None);
        let left = CharInterval::from_bounds(None, Some('\u{e000}'), false).unwrap();
        let right = CharInterval::from_bounds(Some('\u{e000}'), None, true).unwrap();
        let parts = char_partition([&left, &right], free).unwrap();
        assert_eq!(parts, vec![left, right]);
        assert!(left.contains(&CharInterval::from_bounds(Some('\u{d7ff}'), Some('\u{d7ff}'), true).unwrap()));
        assert!(CharInterval::from_bounds(None, Some('\0'), false).is_none());
    }

    #[test]
    fn partitions_propagate_budget_failure() {
        let interval = IntInterval::from_bounds(Some(0.into()), Some(1.into()), true).unwrap();
        let mut remaining = 1;
        let result = int_partition([&interval], || {
            if remaining == 0 {
                Err("budget")
            } else {
                remaining -= 1;
                Ok(())
            }
        });
        assert_eq!(result, Err("budget"));
    }
}
