//! Shared semantic Tuple observation calculus. Coordinates are lane-relative;
//! resolved shape facts alone do not authorize executable projection.
use super::id::TypeId;
use super::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
use super::projection::ProjectionNormalizationResult as Terminal;
use super::store::{AnonymousTupleRemainder as Tail, TupleLane, TupleShapeRef, TypeData, TypeStore};
use num_bigint::{BigInt, Sign};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Presence {
    Guaranteed,
    Conditional,
    Impossible,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slot {
    pub lane: TupleLane,
    pub index: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LookupAuthority {
    Complete,
    Structural,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LookupFacts {
    pub payload: TypeId,
    pub presence: Presence,
    pub slot: Option<Slot>,
    pub authority: LookupAuthority,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Observation<T> {
    Resolved(T),
    Uninhabited,
    Symbolic,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Inhabitance {
    Inhabited,
    Empty,
    Unresolved,
}

/// Immutable semantic authority for declaration-backed inhabitance.
pub struct InhabitanceAuthority<'a> {
    pub declarations: &'a crate::declarations::DeclarationTypeTable,
    pub hierarchy: &'a dyn super::relation::TypeHierarchy,
    pub enums: Option<&'a crate::enum_semantics::EnumSemanticTable>,
    pub data: Option<&'a crate::data_semantics::DataSemanticTable>,
    pub observe: &'a dyn Fn(&crate::identity::DeclarationId, bool),
    pub observe_missing: Option<&'a dyn Fn(&crate::identity::DeclarationId)>,
}

pub struct CalculusControl<'a> {
    pub budget: &'a mut QueryBudget,
    pub cancel: &'a CancellationToken,
    pub authority: Option<InhabitanceAuthority<'a>>,
}
impl CalculusControl<'_> {
    pub fn step(&mut self) -> Result<(), Terminal> {
        if self.cancel.is_cancelled() {
            return Err(Terminal::Cancelled);
        }
        self.budget.charge_step().map_err(Terminal::BudgetExceeded)
    }
    fn key(&mut self, key: &BigInt) -> Result<(), Terminal> {
        for _ in 0..(key.bits().div_ceil(64)).max(1) {
            self.step()?;
        }
        Ok(())
    }
}

/// Representation-exact witnesses independent of mutable declaration products.
pub(crate) fn intrinsic_inhabitance(store: &TypeStore, ty: TypeId) -> Inhabitance {
    match store.get(ty) {
        TypeData::Never => Inhabitance::Empty,
        TypeData::Unit | TypeData::Any | TypeData::Exact(_) => Inhabitance::Inhabited,
        TypeData::Nominal { declaration }
            if [
                telos_native_meta::UniverseKey::Int,
                telos_native_meta::UniverseKey::Float,
                telos_native_meta::UniverseKey::Bool,
                telos_native_meta::UniverseKey::String,
                telos_native_meta::UniverseKey::Symbol,
                telos_native_meta::UniverseKey::Char,
                telos_native_meta::UniverseKey::Number,
            ]
            .iter()
            .any(|key| *declaration == crate::core_surface::universe_declaration(*key)) =>
        {
            Inhabitance::Inhabited
        }
        // Canonical Option and List have payload-independent empty cases.
        TypeData::Applied { origin, .. }
            if matches!(store.get(*origin), TypeData::Nominal { declaration }
            if [telos_native_meta::UniverseKey::Option, telos_native_meta::UniverseKey::List].iter().any(|key|
                *declaration == crate::core_surface::universe_declaration(*key))) =>
        {
            Inhabitance::Inhabited
        }
        _ => Inhabitance::Unresolved,
    }
}

fn inhabitance(store: &mut TypeStore, ty: TypeId, control: &mut CalculusControl<'_>, depth: u16) -> Result<Inhabitance, Terminal> {
    control.step()?;
    if depth >= control.budget.max_type_depth {
        return Err(Terminal::BudgetExceeded(BudgetReport::new(
            BudgetKind::TypeDepth,
            u64::from(control.budget.max_type_depth),
            u64::from(depth) + 1,
        )));
    }
    let intrinsic = intrinsic_inhabitance(store, ty);
    if intrinsic != Inhabitance::Unresolved {
        return Ok(intrinsic);
    }
    Ok(match store.get(ty).clone() {
        TypeData::Tuple(t) => {
            let mut result = Inhabitance::Inhabited;
            for e in t.elements.iter() {
                match inhabitance(store, e.ty, control, depth + 1)? {
                    Inhabitance::Empty => return Ok(Inhabitance::Empty),
                    Inhabitance::Unresolved => result = Inhabitance::Unresolved,
                    Inhabitance::Inhabited => {}
                }
            }
            result
        }
        TypeData::Union(members) => {
            let mut result = Inhabitance::Empty;
            for &member in members.iter() {
                match inhabitance(store, member, control, depth + 1)? {
                    Inhabitance::Inhabited => return Ok(Inhabitance::Inhabited),
                    Inhabitance::Unresolved => result = Inhabitance::Unresolved,
                    Inhabitance::Empty => {}
                }
            }
            result
        }
        _ => {
            let Some(authority) = &control.authority else {
                return Ok(Inhabitance::Unresolved);
            };
            // Transfer the existing budget into the coverage worklist and
            // return its full accounting, rather than grant a fresh budget.
            let checker = crate::checker::context::CheckerControl::new(*control.budget, control.cancel);
            use crate::checker::coverage::inhabitation::{Inhabitation, check_exact_inhabitation};
            let result = check_exact_inhabitation(
                authority.declarations,
                store,
                authority.hierarchy,
                authority.enums,
                authority.data,
                ty,
                &checker,
                authority.observe,
                authority.observe_missing,
            );
            *control.budget = *checker.budget.borrow();
            match result {
                Inhabitation::Inhabited => Inhabitance::Inhabited,
                Inhabitation::Uninhabited => Inhabitance::Empty,
                Inhabitation::Unknown => Inhabitance::Unresolved,
                Inhabitation::Blocked(super::outcome::BlockReason::BudgetExceeded(report)) => return Err(Terminal::BudgetExceeded(report)),
                Inhabitation::Blocked(_) if control.cancel.is_cancelled() => return Err(Terminal::Cancelled),
                Inhabitation::Blocked(reason) => return Err(Terminal::Blocked(reason)),
            }
        }
    })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TailState {
    Closed,
    Inhabited(TypeId),
    MaybeEmpty(TypeId),
}
impl TailState {
    fn is_closed(self) -> bool {
        matches!(self, Self::Closed)
    }
    fn is_maybe_empty(self) -> bool {
        matches!(self, Self::MaybeEmpty(_))
    }
    fn payload(self) -> Option<TypeId> {
        match self {
            Self::Closed => None,
            Self::Inhabited(ty) | Self::MaybeEmpty(ty) => Some(ty),
        }
    }
}
fn tail_state(store: &mut TypeStore, tail: Tail, control: &mut CalculusControl<'_>) -> Result<TailState, Terminal> {
    Ok(match tail {
        Tail::None => TailState::Closed,
        Tail::Unconstrained => TailState::Inhabited(store.any()),
        Tail::Typed(ty) => match inhabitance(store, ty, control, 0)? {
            Inhabitance::Empty => TailState::Closed,
            Inhabitance::Inhabited => TailState::Inhabited(ty),
            Inhabitance::Unresolved => TailState::MaybeEmpty(ty),
        },
    })
}
struct Domain<'a> {
    shape: TupleShapeRef<'a>,
    p: TailState,
    l: TailState,
    inhabitance: Inhabitance,
}
fn domain<'a>(store: &'a mut TypeStore, ty: TypeId, control: &mut CalculusControl<'_>) -> Result<Observation<Domain<'a>>, Terminal> {
    let Some(shape) = store.tuple_shape(ty) else {
        return Ok(Observation::Symbolic);
    };
    let (positional_tail, labeled_tail) = (shape.positional_tail, shape.labeled_tail);
    let inhabitance = match inhabitance(store, ty, control, 0)? {
        Inhabitance::Empty => return Ok(Observation::Uninhabited),
        other => other,
    };
    let p = tail_state(store, positional_tail, control)?;
    let l = tail_state(store, labeled_tail, control)?;
    let shape = store.tuple_shape(ty).expect("canonical immutable shape");
    Ok(Observation::Resolved(Domain { shape, p, l, inhabitance }))
}
#[derive(Clone, Copy)]
pub enum LookupKey<'a> {
    Integer(&'a BigInt),
    Symbol(&'a str),
}

#[derive(Default)]
struct Candidates {
    payloads: Vec<TypeId>,
    slot: Option<Slot>,
    variable: bool,
}
impl Candidates {
    fn add(&mut self, ty: TypeId, slot: Option<Slot>) {
        if !self.payloads.is_empty() && self.slot != slot || slot.is_none() {
            self.variable = true;
        }
        if self.payloads.is_empty() {
            self.slot = slot;
        }
        self.payloads.push(ty);
    }
    fn coordinate(&self) -> Option<Slot> {
        if self.variable { None } else { self.slot }
    }
}
fn single_lookup(domain: Domain<'_>, key: LookupKey<'_>, control: &mut CalculusControl<'_>) -> Result<Observation<(Candidates, Presence)>, Terminal> {
    let Domain { shape, p, l, .. } = domain;
    let mut c = Candidates::default();
    match key {
        LookupKey::Symbol(key) => {
            for (i, elem) in shape.labeled_fixed.iter().enumerate() {
                control.step()?;
                if elem.label.as_deref() == Some(key) {
                    c.add(
                        elem.ty,
                        Some(Slot {
                            lane: TupleLane::Labeled,
                            index: u32::try_from(i).expect("canonical coordinate"),
                        }),
                    );
                    return Ok(Observation::Resolved((c, Presence::Guaranteed)));
                }
            }
            match l {
                TailState::Inhabited(ty) => {
                    c.add(ty, None);
                    Ok(Observation::Resolved((c, Presence::Conditional)))
                }
                TailState::Closed => Ok(Observation::Resolved((c, Presence::Impossible))),
                TailState::MaybeEmpty(_) => Ok(Observation::Symbolic),
            }
        }
        LookupKey::Integer(key) => {
            let reverse = key.sign() == Sign::Minus;
            let distance = if reverse { -key - 1u8 } else { key.clone() };
            let d = u64::try_from(&distance).ok();
            let total = (shape.positional_fixed.len() + shape.labeled_fixed.len()) as u64;
            let fixed_reach = if reverse {
                if !l.is_closed() {
                    0
                } else if !p.is_closed() {
                    shape.labeled_fixed.len() as u64
                } else {
                    total
                }
            } else if !p.is_closed() {
                shape.positional_fixed.len() as u64
            } else {
                total
            };
            if d.is_some_and(|d| d < fixed_reach) {
                let offset = d.expect("guaranteed fixed reach") as usize;
                let i = if reverse { total as usize - 1 - offset } else { offset };
                let (lane, index, entry) = if i < shape.positional_fixed.len() {
                    (TupleLane::Positional, i, &shape.positional_fixed[i])
                } else {
                    let i = i - shape.positional_fixed.len();
                    (TupleLane::Labeled, i, &shape.labeled_fixed[i])
                };
                c.add(
                    entry.ty,
                    Some(Slot {
                        lane,
                        index: u32::try_from(index).expect("canonical coordinate"),
                    }),
                );
                return Ok(Observation::Resolved((c, Presence::Guaranteed)));
            }
            if p.is_maybe_empty() || l.is_maybe_empty() {
                return Ok(Observation::Symbolic);
            }
            let p = p.payload();
            let l = l.payload();
            let presence = if d.is_some_and(|d| d < total) {
                Presence::Guaranteed
            } else if p.is_some() || l.is_some() {
                Presence::Conditional
            } else {
                Presence::Impossible
            };
            if presence == Presence::Impossible {
                return Ok(Observation::Resolved((c, presence)));
            }
            if p.is_none() && l.is_none() {
                let offset = d.expect("guaranteed closed distance") as usize;
                let i = if reverse { total as usize - 1 - offset } else { offset };
                let (lane, index, entry) = if i < shape.positional_fixed.len() {
                    (TupleLane::Positional, i, &shape.positional_fixed[i])
                } else {
                    let i = i - shape.positional_fixed.len();
                    (TupleLane::Labeled, i, &shape.labeled_fixed[i])
                };
                c.add(
                    entry.ty,
                    Some(Slot {
                        lane,
                        index: u32::try_from(index).expect("canonical coordinate"),
                    }),
                );
                return Ok(Observation::Resolved((c, presence)));
            }
            let mut min = 0u64;
            let mut open = false;
            for (lane, fixed, tail) in if reverse {
                [(TupleLane::Labeled, shape.labeled_fixed, l), (TupleLane::Positional, shape.positional_fixed, p)]
            } else {
                [(TupleLane::Positional, shape.positional_fixed, p), (TupleLane::Labeled, shape.labeled_fixed, l)]
            } {
                if reverse {
                    if let Some(ty) = tail {
                        if d.is_none_or(|d| d >= min) {
                            c.add(ty, None);
                        }
                        open = true;
                    }
                }
                for j in 0..fixed.len() {
                    control.step()?;
                    let i = if reverse { fixed.len() - j - 1 } else { j };
                    if d.is_none_or(|d| d >= min) && (open || d == Some(min)) {
                        c.add(
                            fixed[i].ty,
                            Some(Slot {
                                lane,
                                index: u32::try_from(i).expect("canonical coordinate"),
                            }),
                        );
                    }
                    min += 1;
                }
                if !reverse {
                    if let Some(ty) = tail {
                        if d.is_none_or(|d| d >= min) {
                            c.add(ty, None);
                        }
                        open = true;
                    }
                }
            }
            Ok(Observation::Resolved((c, presence)))
        }
    }
}
fn alternatives(store: &TypeStore, ty: TypeId) -> Vec<TypeId> {
    match store.get(ty) {
        TypeData::Union(members) => members.to_vec(),
        _ => vec![ty],
    }
}
pub fn lookup(store: &mut TypeStore, receiver: TypeId, key: LookupKey<'_>, control: &mut CalculusControl<'_>) -> Result<Observation<LookupFacts>, Terminal> {
    match key {
        LookupKey::Integer(i) => control.key(i)?,
        LookupKey::Symbol(s) => {
            for _ in 0..s.len().div_ceil(64).max(1) {
                control.step()?;
            }
        }
    }
    let mut payloads = Vec::new();
    let mut success = false;
    let mut failure = false;
    let mut common: Option<Option<Slot>> = None;
    let mut complete = true;
    for ty in alternatives(store, receiver) {
        control.step()?;
        // A non-Tuple alternative cannot be silently removed.
        if ty == store.never() {
            continue;
        }
        match domain(store, ty, control)? {
            Observation::Uninhabited => continue,
            Observation::Symbolic => return Ok(Observation::Symbolic),
            Observation::Resolved(d) => {
                complete &= d.inhabitance == Inhabitance::Inhabited;
                let (c, presence) = match single_lookup(d, key, control)? {
                    Observation::Resolved(result) => result,
                    Observation::Symbolic => return Ok(Observation::Symbolic),
                    Observation::Uninhabited => continue,
                };
                success |= presence != Presence::Impossible;
                failure |= presence != Presence::Guaranteed;
                let slot = if presence == Presence::Guaranteed { c.coordinate() } else { None };
                common = Some(match common {
                    None => slot,
                    Some(old) if old == slot => old,
                    _ => None,
                });
                payloads.extend(c.payloads);
            }
        }
    }
    let presence = match (success, failure) {
        (false, false) => return Ok(Observation::Uninhabited),
        (true, false) => Presence::Guaranteed,
        (true, true) => Presence::Conditional,
        (false, true) => Presence::Impossible,
    };
    for _ in &payloads {
        control.step()?;
    }
    let payload = store.union(&payloads);
    Ok(Observation::Resolved(LookupFacts {
        payload,
        presence,
        slot: if presence == Presence::Guaranteed { common.flatten() } else { None },
        authority: if complete { LookupAuthority::Complete } else { LookupAuthority::Structural },
    }))
}

pub fn element(store: &mut TypeStore, receiver: TypeId, control: &mut CalculusControl<'_>) -> Result<Observation<TypeId>, Terminal> {
    let mut payloads = Vec::new();
    let mut inhabited = false;
    for ty in alternatives(store, receiver) {
        if ty == store.never() {
            continue;
        }
        match domain(store, ty, control)? {
            Observation::Uninhabited => {}
            Observation::Symbolic => return Ok(Observation::Symbolic),
            Observation::Resolved(d) => {
                inhabited = true;
                for e in d.shape.positional_fixed.iter().chain(d.shape.labeled_fixed) {
                    control.step()?;
                    payloads.push(e.ty);
                }
                payloads.extend(d.p.payload());
                payloads.extend(d.l.payload());
            }
        }
    }
    Ok(if inhabited {
        Observation::Resolved(store.union(&payloads))
    } else {
        Observation::Uninhabited
    })
}

/// An already validated integral Range; source/static-value adapters must
/// reject invalid coordinates before constructing this semantic input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntegralRange {
    pub lower: Option<BigInt>,
    pub upper: Option<BigInt>,
    pub inclusive: bool,
}

impl IntegralRange {
    /// Constructs a validated integral Range, rejecting an inclusive flag
    /// without an upper bound.
    pub fn try_new(lower: Option<BigInt>, upper: Option<BigInt>, inclusive: bool) -> Option<Self> {
        if inclusive && upper.is_none() {
            return None;
        }
        Some(Self { lower, upper, inclusive })
    }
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

// Each predicate is an affine combination of RAW bounds and cardinality.
// Testing both sides of the endpoint breakpoints and the final slope
// proves it over the entire unbounded integer cardinality domain.
struct ProofDomain {
    samples: Vec<BigInt>,
}
impl ProofDomain {
    fn new(r: &IntegralRange, min: usize) -> Self {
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
        Self { samples }
    }
    fn holds(&self, f: impl Fn(&BigInt) -> BigInt, equal: bool, control: &mut CalculusControl<'_>) -> Result<bool, Terminal> {
        for n in &self.samples {
            control.step()?;
            let sign = f(n).sign();
            if sign == Sign::Minus || (equal && sign != Sign::NoSign) {
                return Ok(false);
            }
        }
        control.step()?;
        let last = self.samples.last().expect("minimum sample");
        let slope = f(&(last + 1u8)) - f(last);
        Ok(if equal { slope.sign() == Sign::NoSign } else { slope.sign() != Sign::Minus })
    }
}

enum SlicePlan {
    Whole,
    Fixed { start: usize, end: usize },
    RemovePrefix(usize),
    Envelope,
}
fn plan_slice(d: &Domain<'_>, r: &IntegralRange, control: &mut CalculusControl<'_>) -> Result<SlicePlan, Terminal> {
    let p = d.shape.positional_fixed.len();
    let l = d.shape.labeled_fixed.len();
    let total = p + l;
    let n = BigInt::from(total);
    let (a0, b0) = raw_bounds(r, &n);
    let coordinate = |n: &BigInt| usize::try_from(n).expect("bounded fixed coordinate");
    if d.p.is_closed() && d.l.is_closed() {
        return Ok(SlicePlan::Fixed {
            start: coordinate(&a0),
            end: coordinate(&b0.max(a0.clone())),
        });
    }
    let prefix = BigInt::from(if !d.p.is_closed() { p } else { total });
    let suffix = BigInt::from(if !d.l.is_closed() {
        0
    } else if !d.p.is_closed() {
        l
    } else {
        total
    });
    let proof = ProofDomain::new(r, total);
    let a = |n: &BigInt| raw_bounds(r, n).0;
    let b = |n: &BigInt| raw_bounds(r, n).1;
    if proof.holds(a, true, control)? && proof.holds(|n| b(n) - n, true, control)? {
        return Ok(SlicePlan::Whole);
    }
    if proof.holds(|n| a(n) - b(n), false, control)? {
        return Ok(SlicePlan::Fixed { start: 0, end: 0 });
    }
    if a0 < b0 && b0 <= prefix && proof.holds(|n| a(n) - &a0, true, control)? && proof.holds(|n| b(n) - &b0, true, control)? {
        return Ok(SlicePlan::Fixed {
            start: coordinate(&a0),
            end: coordinate(&b0),
        });
    }
    let (da, db) = (&n - &a0, &n - &b0);
    if da > db && da <= suffix && proof.holds(|n| n - a(n) - &da, true, control)? && proof.holds(|n| n - b(n) - &db, true, control)? {
        return Ok(SlicePlan::Fixed {
            start: total - coordinate(&da),
            end: total - coordinate(&db),
        });
    }
    if a0 <= prefix && proof.holds(|n| a(n) - &a0, true, control)? && proof.holds(|n| b(n) - n, true, control)? {
        return Ok(SlicePlan::RemovePrefix(coordinate(&a0)));
    }
    Ok(SlicePlan::Envelope)
}

use super::store::TupleTypeElement;
fn lane_payloads(fixed: &[TupleTypeElement], tail: Option<TypeId>, control: &mut CalculusControl<'_>) -> Result<Vec<TypeId>, Terminal> {
    let mut out = Vec::with_capacity(fixed.len() + usize::from(tail.is_some()));
    for e in fixed {
        control.step()?;
        out.push(e.ty);
    }
    out.extend(tail);
    Ok(out)
}

/// Dynamic keys observe only the labeled lane. The whole receiver's
/// inhabitance is checked before publishing observation facts.
pub fn labeled_element(store: &mut TypeStore, receiver: TypeId, control: &mut CalculusControl<'_>) -> Result<Observation<TypeId>, Terminal> {
    let mut payloads = Vec::new();
    let mut inhabited = false;
    for ty in alternatives(store, receiver) {
        if ty == store.never() {
            continue;
        }
        match domain(store, ty, control)? {
            Observation::Uninhabited => {}
            Observation::Symbolic => return Ok(Observation::Symbolic),
            Observation::Resolved(d) => {
                inhabited = true;
                payloads.extend(lane_payloads(d.shape.labeled_fixed, d.l.payload(), control)?);
            }
        }
    }
    Ok(if inhabited {
        Observation::Resolved(store.union(&payloads))
    } else {
        Observation::Uninhabited
    })
}

/// Slice the abstract shape, not a runtime value. None is a genuine runtime
/// Range key (the envelope), not a failed static Range acquisition.
pub fn slice(
    store: &mut TypeStore,
    receiver: TypeId,
    range: Option<&IntegralRange>,
    control: &mut CalculusControl<'_>,
) -> Result<Observation<TypeId>, Terminal> {
    if let Some(r) = range {
        for key in [r.lower.as_ref(), r.upper.as_ref()].into_iter().flatten() {
            control.key(key)?;
        }
    }
    let mut outputs = Vec::new();
    for ty in alternatives(store, receiver) {
        control.step()?;
        if ty == store.never() {
            continue;
        }
        let d = match domain(store, ty, control)? {
            Observation::Uninhabited => continue,
            Observation::Symbolic => return Ok(Observation::Symbolic),
            Observation::Resolved(d) => d,
        };
        let plan = match range {
            Some(r) => plan_slice(&d, r, control)?,
            None => SlicePlan::Envelope,
        };
        let shape = d.shape;
        let fixed = || shape.positional_fixed.iter().chain(shape.labeled_fixed);
        let out = match plan {
            SlicePlan::Whole => {
                let p_closed_changed = d.p.is_closed() && !matches!(shape.positional_tail, Tail::None);
                let l_closed_changed = d.l.is_closed() && !matches!(shape.labeled_tail, Tail::None);
                if p_closed_changed || l_closed_changed {
                    let mut entries = Vec::with_capacity(shape.positional_fixed.len() + shape.labeled_fixed.len());
                    for e in fixed() {
                        control.step()?;
                        entries.push(e.clone());
                    }
                    let (p, l) = (
                        if d.p.is_closed() { Tail::None } else { shape.positional_tail },
                        if d.l.is_closed() { Tail::None } else { shape.labeled_tail },
                    );
                    store.open_tuple(entries.into_boxed_slice(), p, l)
                } else {
                    ty
                }
            }
            SlicePlan::Fixed { start, end } => {
                let mut entries = Vec::with_capacity(end - start);
                for e in fixed().skip(start).take(end - start) {
                    control.step()?;
                    entries.push(e.clone());
                }
                store.tuple(entries.into_boxed_slice())
            }
            SlicePlan::RemovePrefix(count) => {
                let mut entries = Vec::new();
                for e in fixed().skip(count) {
                    control.step()?;
                    entries.push(e.clone());
                }
                let (p, l) = (
                    if d.p.is_closed() { Tail::None } else { shape.positional_tail },
                    if d.l.is_closed() { Tail::None } else { shape.labeled_tail },
                );
                store.open_tuple(entries.into_boxed_slice(), p, l)
            }
            SlicePlan::Envelope => {
                let p = lane_payloads(shape.positional_fixed, d.p.payload(), control)?;
                let l = lane_payloads(shape.labeled_fixed, d.l.payload(), control)?;
                let pt = Tail::Typed(store.union(&p));
                let lt = Tail::Typed(store.union(&l));
                store.open_tuple(Box::new([]), pt, lt)
            }
        };
        outputs.push(out);
    }
    if outputs.is_empty() {
        return Ok(Observation::Uninhabited);
    }
    for _ in &outputs {
        control.step()?;
    }
    Ok(Observation::Resolved(store.union(&outputs)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use telos_native_meta::UniverseKey;

    // Oracle integers are raw decimal JSON numbers, including values beyond
    // u64. Quote numeric tokens outside strings before serde's Value parsing
    // so neither binary floating point nor a machine integer narrows them.
    fn cases(input: &str) -> Vec<Value> {
        let bytes = input.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        let mut string = false;
        while i < bytes.len() {
            let b = bytes[i];
            if string && b == b'\\' {
                out.extend_from_slice(&bytes[i..i + 2]);
                i += 2;
                continue;
            }
            if b == b'"' {
                string = !string;
            }
            if !string && (b.is_ascii_digit() || b == b'-') {
                let start = i;
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                out.push(b'"');
                out.extend_from_slice(&bytes[start..i]);
                out.push(b'"');
            } else {
                out.push(b);
                i += 1;
            }
        }
        serde_json::from_slice(&out).expect("oracle JSON")
    }
    fn decimal(v: &Value) -> BigInt {
        v.as_str().expect("decimal").parse().expect("exact BigInt")
    }
    fn payload(store: &mut TypeStore, name: &str) -> TypeId {
        if name.contains('|') {
            let types = name.split('|').map(|x| payload(store, x)).collect::<Vec<_>>();
            return store.union(&types);
        }
        let key = match name {
            "Never" => return store.never(),
            "Any" => return store.any(),
            "Int" => UniverseKey::Int,
            "String" => UniverseKey::String,
            "Bool" => UniverseKey::Bool,
            "Symbol" => UniverseKey::Symbol,
            "Float" => UniverseKey::Float,
            other => panic!("unknown oracle atom {other}"),
        };
        store.nominal(crate::core_surface::universe_declaration(key))
    }
    fn label(s: &str) -> String {
        use telos_ast::ast::SymbolLiteralKind as S;
        let s = s.strip_prefix('#').expect("oracle Symbol");
        let slots = |s: &str| s.split(',').map(|s| if s == "_" { None } else { Some(s.to_owned()) }).collect();
        let kind = if let Some(s) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            S::Subscript {
                labels: slots(s),
                setter: false,
            }
        } else if let Some((name, args)) = s.split_once('(') {
            S::Selector {
                name: name.to_owned(),
                labels: slots(args.strip_suffix(')').unwrap()),
            }
        } else {
            S::Name(s.to_owned())
        };
        telos_ast::selector::exact_symbol_spelling(&kind).unwrap()
    }
    fn shape(store: &mut TypeStore, s: &Value) -> TypeId {
        let mut entries = Vec::new();
        if let Some(p) = s["p"].as_array() {
            for t in p {
                entries.push(TupleTypeElement::unlabeled(payload(store, t.as_str().unwrap())));
            }
        }
        if let Some(l) = s["l"].as_array() {
            for e in l {
                entries.push(TupleTypeElement::labeled(
                    label(e[0].as_str().unwrap()).into(),
                    payload(store, e[1].as_str().unwrap()),
                ));
            }
        }
        let p = s["pt"].as_str().map_or(Tail::None, |t| Tail::Typed(payload(store, t)));
        let l = s["lt"].as_str().map_or(Tail::None, |t| Tail::Typed(payload(store, t)));
        store.open_tuple(entries.into_boxed_slice(), p, l)
    }
    fn expected_lookup(store: &mut TypeStore, c: &Value) -> Observation<LookupFacts> {
        let e = &c["expected"];
        let presence = match e["presence"].as_str().unwrap() {
            "Guaranteed" => Presence::Guaranteed,
            "Conditional" => Presence::Conditional,
            "Impossible" => Presence::Impossible,
            "Uninhabited" => return Observation::Uninhabited,
            x => panic!("{x}"),
        };
        let slot = e["slot"].as_array().map(|a| Slot {
            lane: if a[0] == "P" { TupleLane::Positional } else { TupleLane::Labeled },
            index: a[1].as_str().unwrap().parse().unwrap(),
        });
        Observation::Resolved(LookupFacts {
            payload: payload(store, e["payload"].as_str().unwrap()),
            presence,
            slot,
            authority: LookupAuthority::Complete,
        })
    }
    #[test]
    fn stable_tuple_calculus_oracle_lookup_and_union() {
        let mut store = TypeStore::new();
        let mut count = 0;
        for (source, symbol) in [
            (include_str!("../../tests/fixtures/stable_tuple_g3/integer-lookup.json"), false),
            (include_str!("../../tests/fixtures/stable_tuple_g3/symbol-lookup.json"), true),
            (include_str!("../../tests/fixtures/stable_tuple_g3/generic-substitution.json"), false),
        ] {
            for c in cases(source) {
                let receiver = if let Some(a) = c["alternatives"].as_array() {
                    let types = a.iter().map(|s| shape(&mut store, s)).collect::<Vec<_>>();
                    store.union(&types)
                } else {
                    shape(&mut store, &c["shape"])
                };
                let mut budget = QueryBudget::default();
                let cancel = CancellationToken::new();
                let mut control = CalculusControl {
                    budget: &mut budget,
                    cancel: &cancel,
                    authority: None,
                };
                if c["dynamic"] == true {
                    let expected = payload(&mut store, c["expected_payload"].as_str().unwrap());
                    assert_eq!(
                        labeled_element(&mut store, receiver, &mut control).unwrap(),
                        Observation::Resolved(expected),
                        "{}",
                        c["id"]
                    );
                } else {
                    let expected = expected_lookup(&mut store, &c);
                    let actual = if symbol {
                        lookup(&mut store, receiver, LookupKey::Symbol(&label(c["key"].as_str().unwrap())), &mut control)
                    } else {
                        lookup(&mut store, receiver, LookupKey::Integer(&decimal(&c["key"])), &mut control)
                    };
                    assert_eq!(actual.unwrap(), expected, "{}", c["id"]);
                }
                count += 1;
            }
        }
        assert_eq!(count, 47);
    }
    #[test]
    fn stable_tuple_calculus_oracle_slice() {
        let mut store = TypeStore::new();
        let mut count = 0;
        for c in cases(include_str!("../../tests/fixtures/stable_tuple_g3/slicing.json")) {
            let receiver = shape(&mut store, &c["shape"]);
            let expected = shape(&mut store, &c["expected"]);
            let range = c["range"].as_array().map(|r| IntegralRange {
                lower: (!r[0].is_null()).then(|| decimal(&r[0])),
                upper: (!r[1].is_null()).then(|| decimal(&r[1])),
                inclusive: r[2].as_bool().unwrap(),
            });
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut control = CalculusControl {
                budget: &mut budget,
                cancel: &cancel,
                authority: None,
            };
            assert_eq!(
                slice(&mut store, receiver, range.as_ref(), &mut control).unwrap(),
                Observation::Resolved(expected),
                "{}",
                c["id"]
            );
            count += 1;
        }
        assert_eq!(count, 29);
    }
    #[test]
    fn stable_tuple_calculus_generated_symbol_and_range_corpus() {
        let mut store = TypeStore::new();
        let mut count = 0;
        for c in cases(include_str!("../../tests/fixtures/stable_tuple_g3/generated-symbols.json")) {
            let receiver = shape(&mut store, &c["shape"]);
            let expected = expected_lookup(&mut store, &c);
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut control = CalculusControl {
                budget: &mut budget,
                cancel: &cancel,
                authority: None,
            };
            assert_eq!(
                lookup(&mut store, receiver, LookupKey::Symbol(&label(c["key"].as_str().unwrap())), &mut control).unwrap(),
                expected,
                "{}",
                c["id"]
            );
            count += 1;
        }
        assert_eq!(count, 180);
        count = 0;
        for c in cases(include_str!("../../tests/fixtures/stable_tuple_g3/generated-slices.json")) {
            let receiver = shape(&mut store, &c["shape"]);
            let expected = shape(&mut store, &c["expected"]);
            let r = c["range"].as_array().unwrap();
            let range = IntegralRange {
                lower: (!r[0].is_null()).then(|| decimal(&r[0])),
                upper: (!r[1].is_null()).then(|| decimal(&r[1])),
                inclusive: r[2].as_bool().unwrap(),
            };
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut control = CalculusControl {
                budget: &mut budget,
                cancel: &cancel,
                authority: None,
            };
            assert_eq!(
                slice(&mut store, receiver, Some(&range), &mut control).unwrap(),
                Observation::Resolved(expected),
                "{}",
                c["id"]
            );
            count += 1;
        }
        assert_eq!(count, 12056);
    }

    #[test]
    fn stable_tuple_calculus_exhaustive_small_integer_shapes() {
        // Independent concrete sequence enumeration; repeated lengths above
        // the queried distance cannot introduce a new origin.
        let mut store = TypeStore::new();
        let int = payload(&mut store, "Int");
        let string = payload(&mut store, "String");
        let boolean = payload(&mut store, "Bool");
        let symbol = payload(&mut store, "Symbol");
        let mut count = 0;
        for p in 0..=3 {
            for l in 0..=3 {
                for po in [false, true] {
                    for lo in [false, true] {
                        let fixed = (0..p)
                            .map(|_| TupleTypeElement::unlabeled(int))
                            .chain((0..l).map(|i| TupleTypeElement::labeled(format!("l{i}").into(), string)))
                            .collect::<Vec<_>>();
                        let receiver = store.open_tuple(
                            fixed.into_boxed_slice(),
                            if po { Tail::Typed(boolean) } else { Tail::None },
                            if lo { Tail::Typed(symbol) } else { Tail::None },
                        );
                        for key in -9i32..=8 {
                            let extent = if key < 0 { -key } else { key + 1 } as usize;
                            let mut origins = Vec::new();
                            let mut absent = false;
                            for pr in 0..=if po { extent } else { 0 } {
                                for lr in 0..=if lo { extent } else { 0 } {
                                    let entries = (0..p)
                                        .map(|i| {
                                            (
                                                int,
                                                Some(Slot {
                                                    lane: TupleLane::Positional,
                                                    index: i,
                                                }),
                                            )
                                        })
                                        .chain((0..pr).map(|_| (boolean, None)))
                                        .chain((0..l).map(|i| {
                                            (
                                                string,
                                                Some(Slot {
                                                    lane: TupleLane::Labeled,
                                                    index: i,
                                                }),
                                            )
                                        }))
                                        .chain((0..lr).map(|_| (symbol, None)))
                                        .collect::<Vec<_>>();
                                    let index = if key < 0 { entries.len() as i32 + key } else { key };
                                    if let Some(entry) = usize::try_from(index).ok().and_then(|i| entries.get(i)) {
                                        origins.push(*entry);
                                    } else {
                                        absent = true;
                                    }
                                }
                            }
                            let presence = if origins.is_empty() {
                                Presence::Impossible
                            } else if absent {
                                Presence::Conditional
                            } else {
                                Presence::Guaranteed
                            };
                            let slot = if presence == Presence::Guaranteed && origins.iter().all(|e| e.1 == origins[0].1) {
                                origins[0].1
                            } else {
                                None
                            };
                            let payload = store.union(&origins.iter().map(|e| e.0).collect::<Vec<_>>());
                            let mut budget = QueryBudget::default();
                            let cancel = CancellationToken::new();
                            let mut control = CalculusControl {
                                budget: &mut budget,
                                cancel: &cancel,
                                authority: None,
                            };
                            assert_eq!(
                                lookup(&mut store, receiver, LookupKey::Integer(&BigInt::from(key)), &mut control).unwrap(),
                                Observation::Resolved(LookupFacts {
                                    payload,
                                    presence,
                                    slot,
                                    authority: LookupAuthority::Complete
                                }),
                                "p={p}, l={l}, po={po}, lo={lo}, key={key}"
                            );
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(count, 1152);
    }
    #[test]
    fn stable_tuple_calculus_terminal_outcomes() {
        let mut store = TypeStore::new();
        let any = store.any();
        let receiver = store.open_tuple(Box::new([]), Tail::Unconstrained, Tail::Typed(any));
        let mut budget = QueryBudget::new(0);
        let cancel = CancellationToken::new();
        let mut control = CalculusControl {
            budget: &mut budget,
            cancel: &cancel,
            authority: None,
        };
        assert!(matches!(
            lookup(&mut store, receiver, LookupKey::Integer(&BigInt::from(0)), &mut control),
            Err(Terminal::BudgetExceeded(_))
        ));
        cancel.cancel();
        assert!(matches!(
            lookup(&mut store, receiver, LookupKey::Integer(&BigInt::from(0)), &mut control),
            Err(Terminal::Cancelled)
        ));
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let mut control = CalculusControl {
            budget: &mut budget,
            cancel: &cancel,
            authority: None,
        };
        let non_tuple = store.union(&[receiver, any]);
        assert_eq!(
            lookup(&mut store, non_tuple, LookupKey::Symbol("x"), &mut control).unwrap(),
            Observation::Symbolic
        );
        let bottom = store.never();
        let receiver = store.tuple(Box::new([TupleTypeElement::unlabeled(bottom)]));
        assert_eq!(slice(&mut store, receiver, None, &mut control).unwrap(), Observation::Uninhabited);
    }
}
