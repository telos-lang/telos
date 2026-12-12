//! Standalone reference kernels; not linked into Telos.
//! Normalized inhabited shapes, opaque payload IDs, no semantic solver.
//! Lookup supports lossless large-distance classification. Range proof
//! prototype uses signed i64 endpoints and i128 arithmetic; production
//! must use BigInt and canonical numeric conversion.
use std::{collections::HashSet, hash::Hash};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    P(u32),
    L(u32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    Fixed(Slot),
    PosTail,
    LabTail,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Guaranteed,
    Conditional,
    Impossible,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distance {
    Encoded(u64),
    BeyondU64,
}
impl Distance {
    fn ge(self, x: u64) -> bool {
        match self {
            Self::Encoded(d) => d >= x,
            Self::BeyondU64 => true,
        }
    }
    fn eq(self, x: u64) -> bool {
        self == Self::Encoded(x)
    }
    pub fn from_i64(i: i64) -> (bool, Self) {
        if i < 0 {
            (true, Self::Encoded((-(i + 1)) as u64))
        } else {
            (false, Self::Encoded(i as u64))
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape<T, L> {
    pub p: Vec<T>,
    pub l: Vec<(L, T)>,
    pub pt: Option<T>,
    pub lt: Option<T>, // effective payload bounds
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts<T> {
    pub candidates: Vec<(Origin, T)>,
    pub presence: Presence,
    pub slot: Option<Slot>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    Capacity,
    DuplicateLabel,
    Range,
    Coordinate,
}
pub fn checked_counts(p: usize, l: usize) -> Result<(u32, u32), Invalid> {
    let p = u32::try_from(p).map_err(|_| Invalid::Capacity)?;
    let l = u32::try_from(l).map_err(|_| Invalid::Capacity)?;
    p.checked_add(l).ok_or(Invalid::Capacity)?;
    Ok((p, l))
}
fn finish<T>(candidates: Vec<(Origin, T)>, presence: Presence) -> Facts<T> {
    let slot = match (&candidates[..], presence) {
        ([(Origin::Fixed(s), _)], Presence::Guaranteed) => Some(*s),
        _ => None,
    };
    Facts { candidates, presence, slot }
}
impl<T: Copy, L: Eq + Hash> Shape<T, L> {
    pub fn validate(&self) -> Result<(), Invalid> {
        checked_counts(self.p.len(), self.l.len())?;
        let mut seen = HashSet::new();
        if self.l.iter().any(|(k, _)| !seen.insert(k)) {
            return Err(Invalid::DuplicateLabel);
        }
        Ok(())
    }
    /// Input must be validated and inhabited; bottom tails already closed.
    pub fn integer(&self, reverse: bool, d: Distance) -> Result<Facts<T>, Invalid> {
        let (p, l) = checked_counts(self.p.len(), self.l.len())?;
        let total = u64::from(p) + u64::from(l);
        if self.pt.is_none() && self.lt.is_none() {
            if d.ge(total) {
                return Ok(finish(vec![], Presence::Impossible));
            }
            let Distance::Encoded(d) = d else { unreachable!() };
            let j = if reverse { total - 1 - d } else { d };
            let (slot, t) = if j < u64::from(p) {
                (Slot::P(j as u32), self.p[j as usize])
            } else {
                let i = (j - u64::from(p)) as u32;
                (Slot::L(i), self.l[i as usize].1)
            };
            return Ok(finish(vec![(Origin::Fixed(slot), t)], Presence::Guaranteed));
        }
        let mut candidates = vec![];
        let mut min = 0u64;
        let mut unbounded = false;
        let mut visit = |origin, t, repeat: bool| {
            if d.ge(min) && (repeat || unbounded || d.eq(min)) {
                candidates.push((origin, t));
            }
            if repeat {
                unbounded = true;
            } else {
                min += 1;
            }
        };
        if reverse {
            if let Some(t) = self.lt {
                visit(Origin::LabTail, t, true);
            }
            for (i, (_, t)) in self.l.iter().enumerate().rev() {
                visit(Origin::Fixed(Slot::L(i as u32)), *t, false);
            }
            if let Some(t) = self.pt {
                visit(Origin::PosTail, t, true);
            }
            for (i, t) in self.p.iter().enumerate().rev() {
                visit(Origin::Fixed(Slot::P(i as u32)), *t, false);
            }
        } else {
            for (i, t) in self.p.iter().enumerate() {
                visit(Origin::Fixed(Slot::P(i as u32)), *t, false);
            }
            if let Some(t) = self.pt {
                visit(Origin::PosTail, t, true);
            }
            for (i, (_, t)) in self.l.iter().enumerate() {
                visit(Origin::Fixed(Slot::L(i as u32)), *t, false);
            }
            if let Some(t) = self.lt {
                visit(Origin::LabTail, t, true);
            }
        }
        Ok(finish(candidates, if d.ge(total) { Presence::Conditional } else { Presence::Guaranteed }))
    }
    pub fn symbol(&self, key: &L) -> Result<Facts<T>, Invalid> {
        checked_counts(self.p.len(), self.l.len())?;
        if let Some((i, (_, t))) = self.l.iter().enumerate().find(|(_, (k, _))| k == key) {
            return Ok(finish(vec![(Origin::Fixed(Slot::L(i as u32)), *t)], Presence::Guaranteed));
        }
        Ok(match self.lt {
            Some(t) => finish(vec![(Origin::LabTail, t)], Presence::Conditional),
            None => finish(vec![], Presence::Impossible),
        })
    }
}
/// Combine inhabited alternatives only. None means a proven uninhabited
/// alternative; unresolved/blocked alternatives must never be passed here.
/// Preserve every alternative's candidate origin for inspection; slot is
/// based on a common proven fixed coordinate, not candidate deduplication.
pub fn combine<T>(alternatives: impl IntoIterator<Item = Option<Facts<T>>>) -> Option<Facts<T>> {
    let mut any = false;
    let mut succeeds = false;
    let mut fails = false;
    let mut slot = None;
    let mut candidates = vec![];
    for f in alternatives.into_iter().flatten() {
        if !any {
            slot = f.slot;
        } else if slot != f.slot {
            slot = None;
        }
        any = true;
        succeeds |= f.presence != Presence::Impossible;
        fails |= f.presence != Presence::Guaranteed;
        candidates.extend(f.candidates);
    }
    if !any {
        return None;
    }
    let presence = match (succeeds, fails) {
        (true, false) => Presence::Guaranteed,
        (false, true) => Presence::Impossible,
        (true, true) => Presence::Conditional,
        _ => unreachable!(),
    };
    if presence != Presence::Guaranteed {
        slot = None;
    }
    Some(Facts { candidates, presence, slot })
}
pub fn admits_labels<L: Eq>(actual: &[L], required: &[L], open: bool) -> bool {
    (open || actual.len() == required.len()) && actual.starts_with(required)
}
/// Caller owns label-uniqueness checks, symbolic correlation and evaluation.
pub fn append_lane<T: Copy>(fixed: &mut Vec<T>, tail: &mut Option<T>, contribution: &[T], contribution_tail: Option<T>, mut join: impl FnMut(T, T) -> T) {
    if tail.is_none() {
        fixed.extend_from_slice(contribution);
    } else {
        for &t in contribution {
            *tail = Some(join(tail.expect("open"), t));
        }
    }
    if let Some(t) = contribution_tail {
        *tail = Some(match *tail {
            Some(old) => join(old, t),
            None => t,
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaneRange {
    pub start: u32,
    pub len: u32,
}
impl LaneRange {
    fn valid(self, root_len: u32) -> bool {
        self.start.checked_add(self.len).is_some_and(|e| e <= root_len)
    }
    fn sub(self, relative: Self) -> Result<Self, Invalid> {
        if !relative.valid(self.len) {
            return Err(Invalid::Range);
        }
        Ok(Self {
            start: self.start.checked_add(relative.start).ok_or(Invalid::Capacity)?,
            len: relative.len,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub p: LaneRange,
    pub l: LaneRange,
}
impl View {
    pub fn root(p: u32, l: u32) -> Result<Self, Invalid> {
        p.checked_add(l).ok_or(Invalid::Capacity)?;
        Ok(Self {
            p: LaneRange { start: 0, len: p },
            l: LaneRange { start: 0, len: l },
        })
    }
    pub fn validate(self, rp: u32, rl: u32) -> Result<(), Invalid> {
        rp.checked_add(rl).ok_or(Invalid::Capacity)?;
        if !self.p.valid(rp) || !self.l.valid(rl) {
            return Err(Invalid::Range);
        }
        self.p.len.checked_add(self.l.len).ok_or(Invalid::Capacity)?;
        Ok(())
    }
    /// Canonical successful half-open bounds on the visible value.
    pub fn slice(self, a: u32, b: u32, rp: u32, rl: u32) -> Result<Self, Invalid> {
        self.validate(rp, rl)?;
        let p = self.p.len;
        let n = p.checked_add(self.l.len).ok_or(Invalid::Capacity)?;
        if a > b || b > n {
            return Err(Invalid::Range);
        }
        let (pa, pb) = (a.min(p), b.min(p));
        let (la, lb) = (a.saturating_sub(p), b.saturating_sub(p));
        let out = Self {
            p: self.p.sub(LaneRange { start: pa, len: pb - pa })?,
            l: self.l.sub(LaneRange { start: la, len: lb - la })?,
        };
        out.validate(rp, rl)?;
        Ok(out)
    }
    pub fn root_index(self, slot: Slot, rp: u32, rl: u32) -> Result<u32, Invalid> {
        self.validate(rp, rl)?;
        match slot {
            Slot::P(i) if i < self.p.len => self.p.start.checked_add(i).ok_or(Invalid::Capacity),
            Slot::L(i) if i < self.l.len => rp.checked_add(self.l.start).and_then(|v| v.checked_add(i)).ok_or(Invalid::Capacity),
            _ => Err(Invalid::Coordinate),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub lower: Option<i64>,
    pub upper: Option<i64>,
    pub inclusive: bool,
}
fn boundary(k: i64, n: i128, inc: bool) -> i128 {
    let k = i128::from(k);
    if k < 0 {
        if k < -n { 0 } else { n + k + i128::from(inc) }
    } else {
        (k + i128::from(inc)).min(n)
    }
}
fn raw_bounds(r: Range, n: i128) -> (i128, i128) {
    (r.lower.map_or(0, |k| boundary(k, n, false)), r.upper.map_or(n, |k| boundary(k, n, r.inclusive)))
}
pub fn normalized_bounds(r: Range, n: u32) -> (u32, u32) {
    let (a, b) = raw_bounds(r, i128::from(n));
    (a as u32, b.max(a) as u32)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlicePolicy {
    Closed { start: u32, end: u32 },
    Whole,
    Empty,
    Prefix { start: u32, end: u32 },
    Suffix { start_from_end: u32, end_from_end: u32 },
    RemovePrefix(u32),
    Envelope,
}
/// For affine margins in N and raw bounds, finite interval extrema plus
/// final slope suffice. Inclusive negative endpoint jumps at N=abs(k);
/// both sides of each breakpoint must be evaluated.
struct ProofDomain {
    samples: Vec<i128>,
    last: i128,
}
impl ProofDomain {
    fn new(r: Range, min: u32) -> Self {
        let min = i128::from(min);
        let mut samples = vec![min];
        for (k, inc) in [(r.lower, false), (r.upper, r.inclusive)] {
            if let Some(k) = k {
                let k = i128::from(k);
                let bp = if k < 0 { -k } else { k + i128::from(inc) };
                if bp > min {
                    samples.push(bp - 1);
                    samples.push(bp);
                }
            }
        }
        samples.sort_unstable();
        samples.dedup();
        let last = *samples.last().unwrap();
        Self { samples, last }
    }
    fn nonnegative(&self, f: impl Fn(i128) -> i128) -> bool {
        self.samples.iter().all(|&n| f(n) >= 0) && f(self.last + 1) >= f(self.last)
    }
    fn zero(&self, f: impl Fn(i128) -> i128) -> bool {
        self.samples.iter().all(|&n| f(n) == 0) && f(self.last + 1) == 0
    }
}
pub fn slice_policy<T, L>(s: &Shape<T, L>, r: Range) -> Result<SlicePolicy, Invalid> {
    let (p, l) = checked_counts(s.p.len(), s.l.len())?;
    let total = p.checked_add(l).ok_or(Invalid::Capacity)?;
    if s.pt.is_none() && s.lt.is_none() {
        let (start, end) = normalized_bounds(r, total);
        return Ok(SlicePolicy::Closed { start, end });
    }
    let prefix = if s.pt.is_some() { p } else { total };
    let suffix = if s.lt.is_some() {
        0
    } else if s.pt.is_some() {
        l
    } else {
        total
    };
    let domain = ProofDomain::new(r, total);
    let a = |n| raw_bounds(r, n).0;
    let b = |n| raw_bounds(r, n).1;
    if domain.zero(a) && domain.zero(|n| b(n) - n) {
        return Ok(SlicePolicy::Whole);
    }
    if domain.nonnegative(|n| a(n) - b(n)) {
        return Ok(SlicePolicy::Empty);
    }
    let n = i128::from(total);
    let (a0, b0) = raw_bounds(r, n);
    if a0 < b0 && b0 <= i128::from(prefix) && domain.zero(|n| a(n) - a0) && domain.zero(|n| b(n) - b0) {
        return Ok(SlicePolicy::Prefix {
            start: a0 as u32,
            end: b0 as u32,
        });
    }
    let (da, db) = (n - a0, n - b0);
    if da > db && da <= i128::from(suffix) && domain.zero(|n| n - a(n) - da) && domain.zero(|n| n - b(n) - db) {
        return Ok(SlicePolicy::Suffix {
            start_from_end: da as u32,
            end_from_end: db as u32,
        });
    }
    if a0 <= i128::from(prefix) && domain.zero(|n| a(n) - a0) && domain.zero(|n| b(n) - n) {
        return Ok(SlicePolicy::RemovePrefix(a0 as u32));
    }
    Ok(SlicePolicy::Envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    type S = Shape<u8, u32>;
    fn shape(p: u32, l: u32, pt: bool, lt: bool) -> S {
        Shape {
            p: (0..p).map(|i| i as u8).collect(),
            l: (0..l).map(|i| (i, (i + 10) as u8)).collect(),
            pt: pt.then_some(20),
            lt: lt.then_some(30),
        }
    }
    fn concrete(s: &S, np: usize, nl: usize) -> Vec<(Origin, u8)> {
        let mut v = vec![];
        for (i, &t) in s.p.iter().enumerate() {
            v.push((Origin::Fixed(Slot::P(i as u32)), t));
        }
        if let Some(t) = s.pt {
            v.extend(std::iter::repeat_n((Origin::PosTail, t), np));
        }
        for (i, &(_, t)) in s.l.iter().enumerate() {
            v.push((Origin::Fixed(Slot::L(i as u32)), t));
        }
        if let Some(t) = s.lt {
            v.extend(std::iter::repeat_n((Origin::LabTail, t), nl));
        }
        v
    }
    #[test]
    fn integer_matrix() {
        let mut cases = 0;
        for p in 0..4 {
            for l in 0..4 {
                for pt in [false, true] {
                    for lt in [false, true] {
                        let s = shape(p, l, pt, lt);
                        s.validate().unwrap();
                        for key in -9i64..9 {
                            let (rev, d) = Distance::from_i64(key);
                            let f = s.integer(rev, d).unwrap();
                            let Distance::Encoded(d) = d else { unreachable!() };
                            let bound = d as usize + 1;
                            let mut hits = HashSet::new();
                            let mut miss = false;
                            for np in 0..=if pt { bound } else { 0 } {
                                for nl in 0..=if lt { bound } else { 0 } {
                                    let v = concrete(&s, np, nl);
                                    let found = if rev { v.iter().rev().nth(d as usize) } else { v.get(d as usize) };
                                    if let Some(&x) = found {
                                        hits.insert(x);
                                    } else {
                                        miss = true;
                                    }
                                }
                            }
                            let presence = if hits.is_empty() {
                                Presence::Impossible
                            } else if miss {
                                Presence::Conditional
                            } else {
                                Presence::Guaranteed
                            };
                            let slot = if presence == Presence::Guaranteed && hits.len() == 1 {
                                match hits.iter().next().unwrap().0 {
                                    Origin::Fixed(x) => Some(x),
                                    _ => None,
                                }
                            } else {
                                None
                            };
                            assert_eq!((f.candidates.into_iter().collect::<HashSet<_>>(), f.presence, f.slot), (hits, presence, slot));
                            cases += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 1152);
    }
    #[test]
    fn huge_keys_and_equal_types() {
        let mut s = shape(1, 1, true, false);
        s.pt = Some(10);
        let f = s.integer(false, Distance::Encoded(1)).unwrap();
        assert_eq!(f.presence, Presence::Guaranteed);
        assert_eq!(f.slot, None);
        assert_eq!(f.candidates.len(), 2);
        assert_eq!(s.integer(false, Distance::BeyondU64).unwrap().presence, Presence::Conditional);
        assert_eq!(
            shape(1, 1, false, false).integer(true, Distance::BeyondU64).unwrap().presence,
            Presence::Impossible
        );
        assert_eq!(Distance::from_i64(i64::MIN), (true, Distance::Encoded(i64::MAX as u64)));
        assert_eq!(s.symbol(&0).unwrap().slot, Some(Slot::L(0)));
        assert_eq!(s.symbol(&9).unwrap().presence, Presence::Impossible);
    }
    #[test]
    fn union_facts() {
        let p = shape(1, 0, false, false).integer(false, Distance::Encoded(0)).unwrap();
        let l = shape(0, 1, false, false).integer(false, Distance::Encoded(0)).unwrap();
        let u = shape(0, 0, false, false).integer(false, Distance::Encoded(0)).unwrap();
        let same = combine([Some(p.clone()), None, Some(p.clone())]).unwrap();
        assert_eq!((same.presence, same.slot), (Presence::Guaranteed, Some(Slot::P(0))));
        let different = combine([Some(p.clone()), Some(l)]).unwrap();
        assert_eq!((different.presence, different.slot), (Presence::Guaranteed, None));
        let conditional = combine([Some(p), Some(u.clone())]).unwrap();
        assert_eq!((conditional.presence, conditional.slot), (Presence::Conditional, None));
        assert_eq!(combine([Some(u)]).unwrap().presence, Presence::Impossible);
        assert!(combine::<u8>([None, None]).is_none());
    }
    #[test]
    fn membership_and_construction() {
        assert!(admits_labels(&["name", "ready"], &["name"], true));
        assert!(!admits_labels(&["ready", "name"], &["name"], true));
        assert!(!admits_labels(&["ready", "name"], &["name", "ready"], false));
        let mut f = vec![];
        let mut t = Some(2u8);
        append_lane(&mut f, &mut t, &[1], None, |a, b| a | b);
        assert!(f.is_empty());
        assert_eq!(t, Some(3));
        let mut f = vec![1];
        let mut t = None;
        append_lane(&mut f, &mut t, &[], Some(2u8), |a, b| a | b);
        assert_eq!(f, vec![1]);
        assert_eq!(t, Some(2));
    }
    #[test]
    fn view_matrix() {
        let mut cases = 0;
        for p in 0..5 {
            for l in 0..5 {
                let root = View::root(p, l).unwrap();
                for a in 0..=p + l {
                    for b in a..=p + l {
                        let v = root.slice(a, b, p, l).unwrap();
                        for c in 0..=b - a {
                            for d in c..=b - a {
                                let w = v.slice(c, d, p, l).unwrap();
                                assert_eq!(w.p.len + w.l.len, d - c);
                                let actual = (0..w.p.len)
                                    .map(|i| w.root_index(Slot::P(i), p, l).unwrap())
                                    .chain((0..w.l.len).map(|i| w.root_index(Slot::L(i), p, l).unwrap()))
                                    .collect::<Vec<_>>();
                                assert_eq!(actual, ((a + c)..(a + d)).collect::<Vec<_>>());
                                cases += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(cases > 1000);
        assert!(View::root(u32::MAX, 1).is_err());
        assert!(View::root(1, 1).unwrap().root_index(Slot::P(1), 1, 1).is_err());
        assert!(View::root(1, 1).unwrap().slice(2, 1, 1, 1).is_err());
    }
    #[test]
    fn slice_examples_and_extremes() {
        let s = shape(1, 1, true, false);
        let r = |lower, upper, inclusive| Range { lower, upper, inclusive };
        assert_eq!(slice_policy(&s, r(Some(0), None, false)).unwrap(), SlicePolicy::Whole);
        assert_eq!(slice_policy(&s, r(Some(1), None, false)).unwrap(), SlicePolicy::RemovePrefix(1));
        assert_eq!(
            slice_policy(&s, r(Some(-1), None, false)).unwrap(),
            SlicePolicy::Suffix {
                start_from_end: 1,
                end_from_end: 0
            }
        );
        assert_eq!(slice_policy(&s, r(Some(0), Some(2), false)).unwrap(), SlicePolicy::Envelope);
        assert_eq!(slice_policy(&s, r(Some(3), Some(1), false)).unwrap(), SlicePolicy::Empty);
        assert_eq!(normalized_bounds(r(None, Some(-3), true), 2), (0, 0));
        assert_eq!(normalized_bounds(r(None, Some(-2), true), 2), (0, 1));
        assert_eq!(normalized_bounds(r(Some(i64::MIN), Some(i64::MAX), true), 2), (0, 2));
        assert_eq!(slice_policy(&s, r(Some(0), Some(i64::MAX), false)).unwrap(), SlicePolicy::Envelope);
    }
    /// Independent finite-cardinality precision check for the small
    /// endpoint grid below: enumerate normalized selected index sets
    /// directly through cardinalities beyond all tested breakpoints.
    /// This is not a proof for arbitrary endpoints; the affine proof is.
    fn brute_policy(s: &S, r: Range) -> SlicePolicy {
        let min = s.p.len() + s.l.len();
        let open = s.pt.is_some() || s.lt.is_some();
        let pref = if s.pt.is_some() { s.p.len() } else { min };
        let suff = if s.lt.is_some() {
            0
        } else if s.pt.is_some() {
            s.l.len()
        } else {
            min
        };
        let rows = (min..=if open { min + 24 } else { min })
            .map(|n| {
                let indices = (0..n)
                    .filter(|&i| {
                        let n = n as i128;
                        let i = i as i128;
                        let lo = r.lower.is_none_or(|k| i >= if k < 0 { n + i128::from(k) } else { i128::from(k) });
                        let hi = r.upper.is_none_or(|k| {
                            let x = if k < 0 { n + i128::from(k) } else { i128::from(k) };
                            if r.inclusive { i <= x } else { i < x }
                        });
                        lo && hi
                    })
                    .collect::<Vec<_>>();
                (n, indices)
            })
            .collect::<Vec<_>>();
        if !open {
            // Empty closed result has no visible coordinate; compare by
            // selected shape in caller rather than require same empty offset.
            let a = rows[0].1.first().copied().unwrap_or(0);
            return SlicePolicy::Closed {
                start: a as u32,
                end: (a + rows[0].1.len()) as u32,
            };
        }
        if rows.iter().all(|(n, v)| v.len() == *n) {
            return SlicePolicy::Whole;
        }
        if rows.iter().all(|(_, v)| v.is_empty()) {
            return SlicePolicy::Empty;
        }
        let v = &rows[0].1;
        if let (Some(&a), Some(&b)) = (v.first(), v.last()) {
            if b < pref && rows.iter().all(|(_, x)| x == v) {
                return SlicePolicy::Prefix {
                    start: a as u32,
                    end: (b + 1) as u32,
                };
            }
            let da = min - a;
            let db = min - b - 1;
            if da <= suff && rows.iter().all(|(n, x)| *x == (*n - da..*n - db).collect::<Vec<_>>()) {
                return SlicePolicy::Suffix {
                    start_from_end: da as u32,
                    end_from_end: db as u32,
                };
            }
        }
        for a in 0..=pref {
            if rows.iter().all(|(n, v)| *v == (a..*n).collect::<Vec<_>>()) {
                return SlicePolicy::RemovePrefix(a as u32);
            }
        }
        SlicePolicy::Envelope
    }
    #[test]
    fn slice_policy_witnesses() {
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
                                    let r = Range { lower, upper, inclusive };
                                    let policy = slice_policy(&s, r).unwrap();
                                    let expected = brute_policy(&s, r);
                                    match (policy, expected) {
                                        (SlicePolicy::Closed { start: a, end: b }, SlicePolicy::Closed { start: c, end: d }) if a == b && c == d => {}
                                        _ => assert_eq!(policy, expected, "shape={s:?} range={r:?}"),
                                    }

                                    for np in 0..=if pt { 8 } else { 0 } {
                                        for nl in 0..=if lt { 8 } else { 0 } {
                                            let v = concrete(&s, np, nl);
                                            let n = v.len() as i128;
                                            let selected = v
                                                .iter()
                                                .enumerate()
                                                .filter_map(|(i, e)| {
                                                    let i = i as i128;
                                                    let low = lower.map_or(true, |k| if k < 0 { i >= n + i128::from(k) } else { i >= i128::from(k) });
                                                    let high = upper.map_or(true, |k| {
                                                        let b = if k < 0 { n + i128::from(k) } else { i128::from(k) };
                                                        if inclusive { i <= b } else { i < b }
                                                    });
                                                    (low && high).then_some(*e)
                                                })
                                                .collect::<Vec<_>>();
                                            let (a, b) = normalized_bounds(r, n as u32);
                                            assert_eq!(&v[a as usize..b as usize], selected.as_slice());
                                            match policy {
                                                SlicePolicy::Closed { start, end } | SlicePolicy::Prefix { start, end } => {
                                                    assert_eq!(&v[start as usize..end as usize], selected.as_slice());
                                                    assert!(selected.iter().all(|(o, _)| matches!(o, Origin::Fixed(_))));
                                                }
                                                SlicePolicy::Whole => assert_eq!(v, selected),
                                                SlicePolicy::Empty => assert!(selected.is_empty()),
                                                SlicePolicy::Suffix { start_from_end, end_from_end } => {
                                                    assert_eq!(&v[v.len() - start_from_end as usize..v.len() - end_from_end as usize], selected.as_slice());
                                                    assert!(selected.iter().all(|(o, _)| matches!(o, Origin::Fixed(_))));
                                                }
                                                SlicePolicy::RemovePrefix(i) => assert_eq!(&v[i as usize..], selected.as_slice()),
                                                SlicePolicy::Envelope => {}
                                            }
                                        }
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
