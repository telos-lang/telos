//! Exact BigInt coordinate and integral range-policy reference.
//! Does not validate Telos Number/Float conversion, type inhabitance,
//! generic substitutions, or runtime layout. The caller provides a
//! normalized inhabited shape and an already validated integral key.
use crate::shape_kernels::{Distance, Invalid, Shape, SlicePolicy, checked_counts};
use num_bigint::{BigInt, Sign};

pub fn classify_key(key: &BigInt) -> (bool, Distance) {
    let reverse = key.sign() == Sign::Minus;
    let distance = if reverse { -key - 1u8 } else { key.clone() };
    let classified = match u64::try_from(&distance) {
        Ok(d) => Distance::Encoded(d),
        Err(_) => Distance::BeyondU64,
    };
    (reverse, classified)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegralRange {
    pub lower: Option<BigInt>,
    pub upper: Option<BigInt>,
    pub inclusive: bool,
}

fn boundary(k: &BigInt, n: &BigInt, inclusive: bool) -> BigInt {
    let extra = u8::from(inclusive);
    if k.sign() == Sign::Minus {
        if k < &(-n) { BigInt::from(0u8) } else { n + k + extra }
    } else {
        (k + extra).min(n.clone())
    }
}

fn raw_bounds(r: &IntegralRange, n: &BigInt) -> (BigInt, BigInt) {
    (
        r.lower.as_ref().map_or_else(|| BigInt::from(0u8), |k| boundary(k, n, false)),
        r.upper.as_ref().map_or_else(|| n.clone(), |k| boundary(k, n, r.inclusive)),
    )
}

/// The returned coordinates have been clamped before narrowing.
/// Descending intervals become empty, not reversed.
pub fn normalized_bounds(r: &IntegralRange, n: u32) -> Result<(u32, u32), Invalid> {
    let (a, b) = raw_bounds(r, &BigInt::from(n));
    let b = b.max(a.clone());
    Ok((
        u32::try_from(&a).map_err(|_| Invalid::Coordinate)?,
        u32::try_from(&b).map_err(|_| Invalid::Coordinate)?,
    ))
}

/// The proof domain contains only breakpoint sides and the minimum.
/// Its predicates must be affine combinations of raw bounds and N.
struct ProofDomain {
    samples: Vec<BigInt>,
    last: BigInt,
}
impl ProofDomain {
    fn new(r: &IntegralRange, min: u32) -> Self {
        let min = BigInt::from(min);
        let mut samples = vec![min.clone()];
        for (key, inclusive) in [(r.lower.as_ref(), false), (r.upper.as_ref(), r.inclusive)] {
            if let Some(k) = key {
                let b = if k.sign() == Sign::Minus { -k } else { k + u8::from(inclusive) };
                if b > min {
                    samples.push(&b - 1u8);
                    samples.push(b);
                }
            }
        }
        samples.sort_unstable();
        samples.dedup();
        let last = samples.last().expect("minimum always present").clone();
        Self { samples, last }
    }
    fn nonnegative(&self, f: impl Fn(&BigInt) -> BigInt) -> bool {
        self.samples.iter().all(|n| f(n).sign() != Sign::Minus) && f(&(&self.last + 1u8)) >= f(&self.last)
    }
    fn zero(&self, f: impl Fn(&BigInt) -> BigInt) -> bool {
        self.samples.iter().all(|n| f(n).sign() == Sign::NoSign) && f(&(&self.last + 1u8)).sign() == Sign::NoSign
    }
}
fn coordinate(n: &BigInt) -> Result<u32, Invalid> {
    u32::try_from(n).map_err(|_| Invalid::Coordinate)
}

pub fn slice_policy<T, L>(s: &Shape<T, L>, r: &IntegralRange) -> Result<SlicePolicy, Invalid> {
    let (p, l) = checked_counts(s.p.len(), s.l.len())?;
    let total = p.checked_add(l).ok_or(Invalid::Capacity)?;
    if s.pt.is_none() && s.lt.is_none() {
        let (start, end) = normalized_bounds(r, total)?;
        return Ok(SlicePolicy::Closed { start, end });
    }
    let prefix = BigInt::from(if s.pt.is_some() { p } else { total });
    let suffix = BigInt::from(if s.lt.is_some() {
        0
    } else if s.pt.is_some() {
        l
    } else {
        total
    });
    let n = BigInt::from(total);
    let domain = ProofDomain::new(r, total);
    let a = |n: &BigInt| raw_bounds(r, n).0;
    let b = |n: &BigInt| raw_bounds(r, n).1;
    if domain.zero(a) && domain.zero(|n| b(n) - n) {
        return Ok(SlicePolicy::Whole);
    }
    if domain.nonnegative(|n| a(n) - b(n)) {
        return Ok(SlicePolicy::Empty);
    }
    let (a0, b0) = raw_bounds(r, &n);
    if a0 < b0 && b0 <= prefix && domain.zero(|n| a(n) - &a0) && domain.zero(|n| b(n) - &b0) {
        return Ok(SlicePolicy::Prefix {
            start: coordinate(&a0)?,
            end: coordinate(&b0)?,
        });
    }
    let (da, db) = (&n - &a0, &n - &b0);
    if da > db && da <= suffix && domain.zero(|n| n - a(n) - &da) && domain.zero(|n| n - b(n) - &db) {
        return Ok(SlicePolicy::Suffix {
            start_from_end: coordinate(&da)?,
            end_from_end: coordinate(&db)?,
        });
    }
    if a0 <= prefix && domain.zero(|n| a(n) - &a0) && domain.zero(|n| b(n) - n) {
        return Ok(SlicePolicy::RemovePrefix(coordinate(&a0)?));
    }
    Ok(SlicePolicy::Envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape_kernels::{self as bounded, Presence};
    fn shape(p: usize, l: usize, pt: bool, lt: bool) -> Shape<u8, usize> {
        Shape {
            p: vec![1; p],
            l: (0..l).map(|i| (i, 2)).collect(),
            pt: pt.then_some(3),
            lt: lt.then_some(4),
        }
    }
    fn range(a: Option<BigInt>, b: Option<BigInt>, inclusive: bool) -> IntegralRange {
        IntegralRange { lower: a, upper: b, inclusive }
    }
    #[test]
    fn arbitrary_precision_key_and_range() {
        let huge = BigInt::from(10u8).pow(100);
        assert_eq!(classify_key(&huge), (false, Distance::BeyondU64));
        assert_eq!(classify_key(&(-&huge)), (true, Distance::BeyondU64));
        assert_eq!(classify_key(&BigInt::from(i64::MIN)), (true, Distance::Encoded(i64::MAX as u64)));
        let closed = shape(1, 1, false, false);
        let open = shape(1, 1, true, false);
        let (rev, d) = classify_key(&huge);
        assert_eq!(closed.integer(rev, d).unwrap().presence, Presence::Impossible);
        assert_eq!(open.integer(rev, d).unwrap().presence, Presence::Conditional);
        assert_eq!(normalized_bounds(&range(Some(-&huge), Some(huge.clone()), false), 2).unwrap(), (0, 2));
        assert_eq!(normalized_bounds(&range(None, Some(-&huge), true), 2).unwrap(), (0, 0));
        assert_eq!(normalized_bounds(&range(Some(huge.clone()), None, false), 2).unwrap(), (2, 2));
        // Abstract open shapes can exceed any finite key. The last interval
        // slope proof must not accidentally choose a fixed/whole/empty type.
        assert_eq!(
            slice_policy(&open, &range(Some(BigInt::from(0)), Some(huge.clone()), false)).unwrap(),
            SlicePolicy::Envelope
        );
        assert_eq!(
            slice_policy(&open, &range(Some(huge.clone()), Some(-&huge), false)).unwrap(),
            SlicePolicy::Envelope
        );
        assert_eq!(
            slice_policy(&open, &range(Some(huge.clone()), Some(huge - 1u8), false)).unwrap(),
            SlicePolicy::Empty
        );
    }
    #[test]
    fn bigint_matches_small_grid() {
        let keys = [None, Some(-10), Some(-5), Some(-2), Some(-1), Some(0), Some(1), Some(2), Some(5), Some(10)];
        let mut cases = 0;
        for p in 0..3 {
            for l in 0..3 {
                for pt in [false, true] {
                    for lt in [false, true] {
                        let s = shape(p, l, pt, lt);
                        for lower in keys {
                            for upper in keys {
                                for inclusive in [false, true] {
                                    let r = range(lower.map(BigInt::from), upper.map(BigInt::from), inclusive);
                                    let b = bounded::Range { lower, upper, inclusive };
                                    assert_eq!(slice_policy(&s, &r), bounded::slice_policy(&s, b));
                                    for n in 0..=20 {
                                        assert_eq!(normalized_bounds(&r, n).unwrap(), bounded::normalized_bounds(b, n));
                                    }
                                    cases += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 7200);
    }
}
