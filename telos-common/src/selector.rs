//! Structural selector identity shared by the parser, compiler, VM, and LSP.
//!
//! Runtime dispatch still interns the encoded selector as a compact symbol. The
//! types in this module describe that identity without depending on any VM or
//! AST representation, and selector patterns remain predicates rather than
//! dispatch keys.

use std::fmt;

use thiserror::Error;

/// The closed reserved root selector set (`surfaces.md`, "The implicit routed
/// `Any` base"). Reserved operations act on the proxy itself and never
/// receive a forwarding stub or appear in closed interception coverage.
pub const RESERVED_ROOT_SELECTOR_ENCODINGS: [&str; 8] = [
    "class",
    "toString",
    "==(_)",
    "!=(_)",
    "matches(_)",
    "send(_,with)",
    "doesNotUnderstand(_)",
    "methodFor(_)",
];

/// Whether `selector` is one of the reserved root operations on `Any`.
pub fn is_reserved_any_root_selector(selector: &Selector) -> bool {
    RESERVED_ROOT_SELECTOR_ENCODINGS.contains(&selector.encode().as_str())
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorKind {
    Getter,
    Setter,
    Method,
    SubscriptGet,
    SubscriptSet,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorBase {
    Named(String),
    Subscript,
}

/// Structural base matcher for a [`SelectorPattern`].
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorBasePattern {
    Named(String),
    Subscript,
    Any,
}

impl From<SelectorBase> for SelectorBasePattern {
    fn from(base: SelectorBase) -> Self {
        match base {
            SelectorBase::Named(name) => Self::Named(name),
            SelectorBase::Subscript => Self::Subscript,
        }
    }
}

impl SelectorBasePattern {
    pub fn as_exact(&self) -> Option<SelectorBase> {
        match self {
            Self::Named(name) => Some(SelectorBase::Named(name.clone())),
            Self::Subscript => Some(SelectorBase::Subscript),
            Self::Any => None,
        }
    }

    pub fn as_named(&self) -> Option<&str> {
        match self {
            Self::Named(name) => Some(name.as_str()),
            Self::Subscript | Self::Any => None,
        }
    }

    pub fn is_any(&self) -> bool {
        matches!(self, Self::Any)
    }

    pub fn matches(&self, base: &SelectorBase) -> bool {
        match (self, base) {
            (Self::Any, _) => true,
            (Self::Named(a), SelectorBase::Named(b)) => a == b,
            (Self::Subscript, SelectorBase::Subscript) => true,
            _ => false,
        }
    }

    pub fn is_subset_of(&self, container: &Self) -> bool {
        match (self, container) {
            (_, Self::Any) => true,
            (Self::Named(a), Self::Named(b)) => a == b,
            (Self::Subscript, Self::Subscript) => true,
            _ => false,
        }
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Any, x) | (x, Self::Any) => Some(x.clone()),
            (Self::Named(a), Self::Named(b)) if a == b => Some(Self::Named(a.clone())),
            (Self::Subscript, Self::Subscript) => Some(Self::Subscript),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorSlot {
    Positional,
    Label(String),
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Selector {
    pub base: SelectorBase,
    pub kind: SelectorKind,
    pub slots: Box<[SelectorSlot]>,
}

/// A declared operation domain, independent of an implementation or receiver.
/// The fixed selector describes the minimum shape; rest lanes extend only
/// that lane. An exact acquisition always uses `exact`, even if its selected
/// implementation accepts additional shapes.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SelectorDomain {
    fixed: Selector,
    positional_rest: bool,
    labeled_rest: bool,
}

impl SelectorDomain {
    pub fn exact(selector: Selector) -> Self {
        Self {
            fixed: selector,
            positional_rest: false,
            labeled_rest: false,
        }
    }

    pub fn with_rest(selector: Selector, positional_rest: bool, labeled_rest: bool) -> Self {
        Self::try_with_rest(selector, positional_rest, labeled_rest).expect("invalid declared method selector domain")
    }

    /// Checked constructor for declaration and artifact boundaries. A shape
    /// envelope does not certify the value contracts of its captured lanes.
    pub fn try_with_rest(selector: Selector, positional_rest: bool, labeled_rest: bool) -> Result<Self, SelectorError> {
        if selector.kind != SelectorKind::Method {
            return Err(SelectorError::InvalidSyntax("only methods admit rest lanes".into()));
        }
        let fixed = Selector::new(selector.base, selector.kind, selector.slots)?;
        Ok(Self {
            fixed,
            positional_rest,
            labeled_rest,
        })
    }

    pub fn fixed(&self) -> &Selector {
        &self.fixed
    }
    pub fn positional_rest(&self) -> bool {
        self.positional_rest
    }
    pub fn labeled_rest(&self) -> bool {
        self.labeled_rest
    }

    pub fn contains(&self, selector: &Selector) -> bool {
        if selector.slots.len() > u8::MAX as usize || validate_slots(&selector.slots).is_err() {
            return false;
        }
        if self.fixed == *selector {
            return true;
        }
        if !(self.positional_rest || self.labeled_rest) || self.fixed.base != selector.base || self.fixed.kind != selector.kind {
            return false;
        }
        let fixed_pos = self.fixed.slots.iter().take_while(|s| **s == SelectorSlot::Positional).count();
        let pos = selector.slots.iter().take_while(|s| **s == SelectorSlot::Positional).count();
        let fixed_labels = &self.fixed.slots[fixed_pos..];
        let labels = &selector.slots[pos..];
        (if self.positional_rest { pos >= fixed_pos } else { pos == fixed_pos })
            && (if self.labeled_rest {
                labels.starts_with(fixed_labels)
            } else {
                labels == fixed_labels
            })
    }

    /// Whether this declaration domain contains every shape in `requested`.
    /// Rest lanes are independent: matching the minimum selector alone is
    /// insufficient to prove containment of either variable lane.
    pub fn covers(&self, requested: &Self) -> bool {
        self.contains(requested.fixed())
            && (requested.fixed.slots.len() == u8::MAX as usize
                || ((!requested.positional_rest || self.positional_rest) && (!requested.labeled_rest || self.labeled_rest)))
    }

    /// Exact intersection of two declared shape envelopes. Positional counts
    /// intersect independently of the ordered label prefixes. A closed lane
    /// must equal or extend the other lane's minimum; two open label lanes
    /// intersect only when their fixed prefixes are compatible.
    ///
    /// This is shape algebra, not callable conformance or route precedence.
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        if self.fixed.base != other.fixed.base || self.fixed.kind != other.fixed.kind {
            return None;
        }
        if !self.positional_rest && !self.labeled_rest {
            return other.contains(&self.fixed).then(|| self.clone());
        }
        if !other.positional_rest && !other.labeled_rest {
            return self.contains(&other.fixed).then(|| other.clone());
        }
        let left_pos = self.fixed.slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
        let right_pos = other.fixed.slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
        let pos = left_pos.max(right_pos);
        if (!self.positional_rest && pos != left_pos) || (!other.positional_rest && pos != right_pos) {
            return None;
        }
        let left_labels = &self.fixed.slots[left_pos..];
        let right_labels = &other.fixed.slots[right_pos..];
        let labels = if left_labels.starts_with(right_labels) {
            left_labels
        } else if right_labels.starts_with(left_labels) {
            right_labels
        } else {
            return None;
        };
        if (!self.labeled_rest && labels != left_labels) || (!other.labeled_rest && labels != right_labels) {
            return None;
        }
        if pos + labels.len() > u8::MAX as usize {
            return None;
        }
        let mut slots = vec![SelectorSlot::Positional; pos];
        slots.extend_from_slice(labels);
        let fixed = Selector::new(self.fixed.base.clone(), self.fixed.kind, slots.into_boxed_slice()).ok()?;
        if fixed.slots.len() == u8::MAX as usize {
            return Some(Self::exact(fixed));
        }
        Some(Self::with_rest(
            fixed,
            self.positional_rest && other.positional_rest,
            self.labeled_rest && other.labeled_rest,
        ))
    }

    /// Shape overlap does not establish value-domain overlap or route precedence.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.intersection(other).is_some()
    }

    /// Restrict a shape envelope by a single-gap pattern. Prefix-only
    /// intersections are representable by a larger fixed prefix, possibly
    /// closing the positional lane at the first required label. A suffix
    /// constraint on an open lane need not be a declaration envelope.
    /// The result is shape algebra only; callers must specialize contracts.
    pub fn restrict(&self, pattern: &SelectorPattern) -> SelectorDomainRestriction {
        if pattern.has_gap && self.is_within_pattern(pattern) {
            return SelectorDomainRestriction::Domain(self.clone());
        }
        if !self.intersects(pattern) {
            return SelectorDomainRestriction::Empty;
        }
        if !pattern.has_gap {
            let mut slots = pattern.prefix.to_vec();
            slots.extend_from_slice(&pattern.suffix);
            if let Ok(selector) = Selector::new(self.fixed.base.clone(), self.fixed.kind, slots.into_boxed_slice())
                && self.contains(&selector)
                && pattern.matches(&selector)
            {
                return SelectorDomainRestriction::Domain(Self::exact(selector));
            }
        }
        if pattern.has_gap && pattern.suffix.is_empty() {
            let pos = pattern.prefix.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
            let labels = &pattern.prefix[pos..];
            let pattern_domain = Selector::new(self.fixed.base.clone(), self.fixed.kind, pattern.prefix.clone())
                .ok()
                .and_then(|fixed| Self::try_with_rest(fixed, labels.is_empty(), true).ok());
            if let Some(pattern_domain) = pattern_domain
                && let Some(retained) = self.intersection(&pattern_domain)
                && retained.is_within_pattern(pattern)
                && self.covers(&retained)
                && (!retained.positional_rest() && !retained.labeled_rest() || SurfaceRestDomain::declared(retained.clone()).is_ok())
            {
                return SelectorDomainRestriction::Domain(retained);
            }
        }
        SelectorDomainRestriction::Unrepresentable
    }

    /// Prove that every selector in this declaration domain matches an
    /// acquisition pattern. Fixed prefixes/suffixes are the only slots that
    /// remain stable across all lengths of the opened lanes.
    pub fn is_within_pattern(&self, pattern: &SelectorPattern) -> bool {
        if !pattern.matches(&self.fixed) {
            return false;
        }
        if (!self.positional_rest && !self.labeled_rest) || self.fixed.slots.len() == u8::MAX as usize {
            return true;
        }
        if !pattern.has_gap {
            return false;
        }
        let slots = &self.fixed.slots;
        let positions = slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
        let prefix = if self.positional_rest { &slots[..positions] } else { slots };
        let suffix = if self.labeled_rest { &slots[slots.len()..] } else { &slots[positions..] };
        prefix.starts_with(&pattern.prefix) && suffix.ends_with(&pattern.suffix)
    }

    /// Determine whether any exact selector in this symbolic domain satisfies
    /// the pattern, without enumerating selectors or manufacturing labels.
    pub fn intersects(&self, pattern: &SelectorPattern) -> bool {
        if pattern.matches(&self.fixed) {
            return true;
        }
        if !(self.positional_rest || self.labeled_rest)
            || !pattern.base.matches(&self.fixed.base)
            || !matches!(
                pattern.kind,
                SelectorKindPattern::Any | SelectorKindPattern::AnyNamed | SelectorKindPattern::Exact(SelectorKind::Method)
            )
        {
            return false;
        }
        let fixed_pos = self.fixed.slots.iter().take_while(|s| **s == SelectorSlot::Positional).count();
        let fixed_labels = &self.fixed.slots[fixed_pos..];
        let min_len = pattern.prefix.len() + pattern.suffix.len();
        let first_len = min_len.max(self.fixed.slots.len());
        let last_len = if pattern.has_gap { u8::MAX as usize } else { min_len };
        for len in first_len..=last_len {
            let constraints = pattern
                .prefix
                .iter()
                .enumerate()
                .chain(pattern.suffix.iter().enumerate().map(|(i, slot)| (len - pattern.suffix.len() + i, slot)));
            let (mut min_pos, mut max_pos) = (fixed_pos, len - fixed_labels.len());
            if !self.positional_rest {
                max_pos = max_pos.min(fixed_pos);
            }
            if !self.labeled_rest {
                min_pos = min_pos.max(len - fixed_labels.len());
            }
            for (index, slot) in constraints.clone() {
                match slot {
                    SelectorSlot::Positional => min_pos = min_pos.max(index + 1),
                    SelectorSlot::Label(_) => max_pos = max_pos.min(index),
                }
            }
            for pos in min_pos..=max_pos {
                if constraints.clone().all(|(index, slot)| match slot {
                    SelectorSlot::Positional => true,
                    SelectorSlot::Label(_) => fixed_labels.get(index - pos).is_none_or(|fixed| fixed == slot),
                }) {
                    return true;
                }
            }
        }
        false
    }
}

/// A pattern acquisition is not itself a declaration-owned domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SelectorDomainRestriction {
    Empty,
    Domain(SelectorDomain),
    Unrepresentable,
}

/// Exact physical parameter shape, independent of the value contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestParameterShape {
    Fixed,
    Positional,
    Labeled,
    Complete,
}

impl SelectorDomain {
    /// Checks an arm's complete, ordered formal layout without allocating or
    /// guessing the meaning of unavailable rest metadata. Callers must pass
    /// None for a rest parameter whose value role has not been authenticated.
    pub fn matches_parameter_layout<'a>(&self, parameters: impl IntoIterator<Item = (Option<&'a str>, Option<RestParameterShape>)>) -> bool {
        use RestParameterShape as M;
        let mut fixed = self.fixed.slots.iter();
        let (mut pos, mut lab, mut terminal, mut labeled) = (false, false, false, false);
        for (i, (label, mode)) in parameters.into_iter().enumerate() {
            if terminal || i >= u8::MAX as usize {
                return false;
            }
            match (label, mode) {
                (None, Some(M::Fixed)) if !pos && !labeled => {
                    if fixed.next() != Some(&SelectorSlot::Positional) {
                        return false;
                    }
                }
                (Some(label), Some(M::Fixed)) => {
                    labeled = true;
                    if !matches!(fixed.next(), Some(SelectorSlot::Label(expected)) if expected == label) {
                        return false;
                    }
                }
                (None, Some(M::Positional)) if !pos && !labeled => pos = true,
                (None, Some(M::Labeled)) if !lab => {
                    lab = true;
                    terminal = true;
                }
                (None, Some(M::Complete)) if !pos && !lab => {
                    pos = true;
                    lab = true;
                    terminal = true;
                }
                _ => return false,
            }
        }
        fixed.next().is_none() && pos == self.positional_rest && lab == self.labeled_rest
    }
}

/// The shape portion of a concrete capture contract. Values and their
/// correlations remain the responsibility of the caller's type relation.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RestCaptureShape {
    pub positional_count: usize,
    pub labels: Vec<String>,
    pub positional_open: bool,
    pub labeled_open: bool,
}

impl SelectorDomain {
    /// Reconstruct the effective operation domain from the independently
    /// authenticated capture contracts, rather than opening lanes merely
    /// because the declaration uses rest syntax.
    pub fn effective_capture_domain(&self, captures: impl IntoIterator<Item = (RestParameterShape, RestCaptureShape)>) -> Option<Self> {
        use RestParameterShape as M;
        let mut pos = None;
        let mut lab = None;
        for (mode, shape) in captures {
            match mode {
                M::Positional if pos.is_none() && shape.labels.is_empty() && !shape.labeled_open => {
                    pos = Some((shape.positional_count, shape.positional_open));
                }
                M::Labeled if lab.is_none() && shape.positional_count == 0 && !shape.positional_open => {
                    lab = Some((shape.labels, shape.labeled_open));
                }
                M::Complete if pos.is_none() && lab.is_none() => {
                    pos = Some((shape.positional_count, shape.positional_open));
                    lab = Some((shape.labels, shape.labeled_open));
                }
                _ => return None,
            }
        }
        if pos.is_some() != self.positional_rest || lab.is_some() != self.labeled_rest {
            return None;
        }
        let (extra, positional_open) = pos.unwrap_or_default();
        let (labels, labeled_open) = lab.unwrap_or_default();
        if self.fixed.slots.len().checked_add(extra)?.checked_add(labels.len())? > u8::MAX as usize {
            return None;
        }
        let fixed_pos = self.fixed.slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
        let mut slots = vec![SelectorSlot::Positional; fixed_pos + extra];
        slots.extend_from_slice(&self.fixed.slots[fixed_pos..]);
        for label in labels {
            let slot = SelectorSlot::Label(label);
            if slots.contains(&slot) {
                return None;
            }
            slots.push(slot);
        }
        let fixed = Selector::new(self.fixed.base.clone(), self.fixed.kind, slots.into_boxed_slice()).ok()?;
        let full = fixed.slots.len() == u8::MAX as usize;
        let result = Self::try_with_rest(fixed, positional_open && !full, labeled_open && !full).ok()?;
        self.covers(&result).then_some(result)
    }
}

/// Structural rest authority. A legacy acquisition pattern is not an
/// authored declaration domain and must never be promoted to one by inference.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SurfaceRestDomain {
    LegacyPattern(SelectorPattern),
    Declared(SelectorDomain),
}

impl From<SelectorPattern> for SurfaceRestDomain {
    fn from(pattern: SelectorPattern) -> Self {
        Self::LegacyPattern(pattern)
    }
}

impl SurfaceRestDomain {
    /// A disjoint, version-gated wire namespace, not selector-pattern syntax.
    pub const DECLARED_PREFIX: &'static str = "[rest-domain]:";

    pub fn declared(domain: SelectorDomain) -> Result<Self, SelectorError> {
        if !domain.positional_rest() && !domain.labeled_rest() {
            return Err(SelectorError::InvalidSyntax("structural rest domain requires an open lane".into()));
        }
        if domain.fixed().kind != SelectorKind::Method
            || domain.fixed().slots.len() >= u8::MAX as usize
            || domain
                .fixed()
                .slots
                .iter()
                .enumerate()
                .any(|(i, slot)| matches!(slot, SelectorSlot::Label(_)) && domain.fixed().slots[..i].contains(slot))
        {
            return Err(SelectorError::InvalidSyntax("invalid declared rest domain minimum".into()));
        }
        Ok(Self::Declared(domain))
    }

    pub fn encode(&self) -> String {
        match self {
            Self::LegacyPattern(pattern) => pattern.encode(),
            Self::Declared(domain) => {
                let lanes = match (domain.positional_rest(), domain.labeled_rest()) {
                    (true, false) => "p",
                    (false, true) => "l",
                    (true, true) => "pl",
                    (false, false) => "invalid",
                };
                format!("{}{lanes}:{}", Self::DECLARED_PREFIX, domain.fixed().encode())
            }
        }
    }

    pub fn try_decode(text: &str) -> Result<Self, SelectorError> {
        let Some(encoded) = text.strip_prefix(Self::DECLARED_PREFIX) else {
            return SelectorPattern::try_decode_pattern(text).map(Self::LegacyPattern);
        };
        let (lanes, fixed) = encoded
            .split_once(':')
            .ok_or_else(|| SelectorError::InvalidSyntax("missing rest domain lanes".into()))?;
        let (pos, lab) = match lanes {
            "p" => (true, false),
            "l" => (false, true),
            "pl" => (true, true),
            _ => return Err(SelectorError::InvalidSyntax("invalid rest domain lanes".into())),
        };
        let selector = Selector::try_decode_exact(fixed)?;
        if selector.encode() != fixed {
            return Err(SelectorError::InvalidSyntax("noncanonical rest domain minimum".into()));
        }
        Self::declared(SelectorDomain::try_with_rest(selector, pos, lab)?)
    }

    pub fn legacy_pattern(&self) -> Option<&SelectorPattern> {
        match self {
            Self::LegacyPattern(pattern) => Some(pattern),
            Self::Declared(_) => None,
        }
    }

    pub fn contains(&self, selector: &Selector) -> bool {
        match self {
            Self::LegacyPattern(pattern) => pattern.matches(selector),
            Self::Declared(domain) => domain.contains(selector),
        }
    }

    /// Conservative overlap for confinement. A crossing legacy intersection
    /// that cannot be represented is still a potential overlap.
    pub fn overlaps(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Declared(a), Self::Declared(b)) => a.overlaps(b),
            (Self::Declared(a), Self::LegacyPattern(b)) | (Self::LegacyPattern(b), Self::Declared(a)) => a.intersects(b),
            (Self::LegacyPattern(a), Self::LegacyPattern(b)) => !matches!(a.intersection(b), SelectorPatternIntersection::Empty),
        }
    }
}

/// Closed union of certified selector domains. No open tail or implicit
/// fallback. An empty scope admits no target operation.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SelectorScope {
    domains: Box<[SelectorDomain]>,
}

impl SelectorScope {
    pub fn new(mut domains: Vec<SelectorDomain>) -> Self {
        domains.sort();
        domains.dedup();
        Self {
            domains: domains.into_boxed_slice(),
        }
    }

    pub fn domains(&self) -> &[SelectorDomain] {
        &self.domains
    }

    pub fn contains(&self, selector: &Selector) -> bool {
        self.domains.iter().any(|domain| domain.contains(selector))
    }

    /// A conservative union-containment proof. Each requested domain must
    /// be covered by a single retained domain; no route is inferred from an
    /// unproven combination of overlapping rest declarations.
    pub fn covers(&self, requested: &Self) -> bool {
        requested
            .domains
            .iter()
            .all(|domain| self.domains.iter().any(|retained| retained.covers(domain)))
    }

    pub fn single_exact(&self) -> Option<&Selector> {
        let [domain] = self.domains.as_ref() else { return None };
        (!domain.positional_rest() && !domain.labeled_rest()).then_some(domain.fixed())
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorKindPattern {
    /// Universal `#...` matching all five [`SelectorKind`]s; requires [`SelectorBasePattern::Any`].
    Any,
    /// `#name...` or `#_...` (`Getter | Setter | Method`).
    AnyNamed,
    /// `#name=` or `#_=` (`Getter | Setter`).
    NamedAccessors,
    /// `#[...]=` (`SubscriptGet | SubscriptSet`).
    AnySubscript,
    Exact(SelectorKind),
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SelectorPattern {
    pub base: SelectorBasePattern,
    pub kind: SelectorKindPattern,
    pub prefix: Box<[SelectorSlot]>,
    pub suffix: Box<[SelectorSlot]>,
    pub has_gap: bool,
}

/// Exact structural result of intersecting two selector-pattern domains when
/// the current single-gap representation can express it. Unrepresentable is
/// deliberately distinct from Empty: callers must not treat an unknown partial
/// overlap as absence and thereby drop authority or route contracts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SelectorPatternIntersection {
    Empty,
    Pattern(SelectorPattern),
    Unrepresentable,
}

#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum SelectorError {
    #[error("selector base must not be empty")]
    EmptyBase,
    #[error("selector base contains invalid characters: {0:?}")]
    InvalidBase(String),
    #[error("selector has more than 255 slots")]
    TooManySlots,
    #[error("positional selector slots must precede labeled slots")]
    PositionalAfterLabel,
    #[error("selector kind {kind:?} is incompatible with base {base:?}")]
    IncompatibleKind { base: SelectorBase, kind: SelectorKind },
    #[error("selector pattern kind {kind:?} is incompatible with base {base:?}")]
    IncompatiblePatternKind { base: SelectorBasePattern, kind: SelectorKindPattern },
    #[error("selector pattern must contain exactly one gap")]
    MissingGap,
    #[error("selector pattern has an impossible slot ordering")]
    InvalidPatternSlots,
    #[error("subscript selectors and patterns cannot be aliased")]
    SubscriptAliasUnsupported,
    #[error("wildcard-base selector patterns cannot be aliased")]
    WildcardBaseAliasUnsupported,
    #[error("invalid selector syntax: {0}")]
    InvalidSyntax(String),
}

impl Selector {
    pub fn getter(name: impl Into<String>) -> Result<Self, SelectorError> {
        Self::new(SelectorBase::Named(name.into()), SelectorKind::Getter, Box::new([]))
    }

    pub fn setter(name: impl Into<String>) -> Result<Self, SelectorError> {
        Self::new(SelectorBase::Named(name.into()), SelectorKind::Setter, Box::new([]))
    }

    pub fn method(name: impl Into<String>, slots: impl Into<Box<[SelectorSlot]>>) -> Result<Self, SelectorError> {
        Self::new(SelectorBase::Named(name.into()), SelectorKind::Method, slots.into())
    }

    pub fn subscript_get(slots: impl Into<Box<[SelectorSlot]>>) -> Result<Self, SelectorError> {
        Self::new(SelectorBase::Subscript, SelectorKind::SubscriptGet, slots.into())
    }

    pub fn subscript_set(slots: impl Into<Box<[SelectorSlot]>>) -> Result<Self, SelectorError> {
        Self::new(SelectorBase::Subscript, SelectorKind::SubscriptSet, slots.into())
    }

    pub fn new(base: SelectorBase, kind: SelectorKind, slots: Box<[SelectorSlot]>) -> Result<Self, SelectorError> {
        validate_slots(&slots)?;
        if slots.len() > u8::MAX as usize {
            return Err(SelectorError::TooManySlots);
        }

        match (&base, kind) {
            (SelectorBase::Named(name), SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method) => {
                validate_named_base(name)?;
            }
            (SelectorBase::Named(_), SelectorKind::SubscriptGet | SelectorKind::SubscriptSet)
            | (SelectorBase::Subscript, SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method) => {
                return Err(SelectorError::IncompatibleKind { base, kind });
            }
            (SelectorBase::Subscript, SelectorKind::SubscriptGet | SelectorKind::SubscriptSet) => {}
        }

        if matches!(kind, SelectorKind::Getter | SelectorKind::Setter) && !slots.is_empty() {
            return Err(SelectorError::InvalidSyntax(format!("{kind:?} selector cannot have slots")));
        }

        Ok(Self { base, kind, slots })
    }

    /// Returns the number of parameter slots in this selector.
    pub fn parameter_count(&self) -> usize {
        self.slots.len()
    }

    /// Returns the named base of this selector, if it is a named selector.
    pub fn name(&self) -> Option<&str> {
        match &self.base {
            SelectorBase::Named(name) => Some(name.as_str()),
            SelectorBase::Subscript => None,
        }
    }

    /// Returns canonical comma-form selector text.
    pub fn encode(&self) -> String {
        let slots = encode_slots(&self.slots);
        match (&self.base, self.kind) {
            (SelectorBase::Named(name), SelectorKind::Getter) => name.clone(),
            (SelectorBase::Named(name), SelectorKind::Setter) => format!("{name}=(_)"),
            (SelectorBase::Named(name), SelectorKind::Method) => format!("{name}({slots})"),
            (SelectorBase::Subscript, SelectorKind::SubscriptGet) => format!("[{slots}]"),
            (SelectorBase::Subscript, SelectorKind::SubscriptSet) => format!("[{slots}]=(_)"),
            // Public fields permit a caller to construct an invalid pair. Keep
            // encoding total for reflection and diagnostics rather than panic.
            (SelectorBase::Named(name), SelectorKind::SubscriptGet | SelectorKind::SubscriptSet) => format!("{name}({slots})"),
            (SelectorBase::Subscript, SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method) => format!("[{slots}]"),
        }
    }

    /// Strictly decodes one canonical exact selector.
    pub fn try_decode_exact(text: &str) -> Result<Self, SelectorError> {
        if text.is_empty() {
            return Err(SelectorError::EmptyBase);
        }

        if let Some(rest) = text.strip_prefix('[') {
            if let Some(inner) = rest.strip_suffix("]=(_)") {
                let slots = parse_slots_strict(inner)?;
                return Self::subscript_set(slots.into_boxed_slice());
            }
            if let Some(inner) = rest.strip_suffix(']') {
                let slots = parse_slots_strict(inner)?;
                return Self::subscript_get(slots.into_boxed_slice());
            }
            return Err(SelectorError::InvalidSyntax(text.to_string()));
        }

        let Some(open) = text.find('(') else {
            return Self::getter(text);
        };
        if !text.ends_with(')') || open == 0 {
            return Err(SelectorError::InvalidSyntax(text.to_string()));
        }

        let head = &text[..open];
        let inner = &text[open + 1..text.len() - 1];
        if inner == "_" && head.ends_with('=') && looks_like_named_base(head) {
            let name = head.strip_suffix('=').ok_or_else(|| SelectorError::InvalidSyntax(text.to_string()))?;
            validate_named_base(name)?;
            return Self::setter(name);
        }

        let slots = parse_slots_strict(inner)?;
        Self::method(head, slots.into_boxed_slice())
    }

    /// Total runtime-originated decode. Malformed text is represented as an
    /// opaque getter-shaped selector so reflection and dNU cannot panic.
    pub fn decode(text: &str) -> Self {
        Self::try_decode_exact(text)
            .or_else(|_| decode_runtime_form(text).ok_or_else(|| SelectorError::InvalidSyntax(text.to_string())))
            .unwrap_or_else(|_| Self {
                base: SelectorBase::Named(text.to_string()),
                kind: SelectorKind::Getter,
                slots: Box::new([]),
            })
    }
}

pub fn is_exact_selector_syntax(text: &str) -> bool {
    !is_selector_pattern_syntax(text) && !text.contains("...") && Selector::try_decode_exact(text).is_ok()
}

/// Zero-allocation verification that `text` is an exact canonical selector,
/// equivalent to `Selector::try_decode_exact(text).is_ok_and(|s| s.encode() == text)`.
pub fn is_canonical_exact_selector(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }

    if let Some(rest) = text.strip_prefix('[') {
        if let Some(inner) = rest.strip_suffix("]=(_)") {
            return is_canonical_slots(inner);
        }
        if let Some(inner) = rest.strip_suffix(']') {
            return is_canonical_slots(inner);
        }
        return false;
    }

    let Some(open) = text.find('(') else {
        return validate_named_base(text).is_ok();
    };

    if !text.ends_with(')') || open == 0 {
        return false;
    }

    let head = &text[..open];
    let inner = &text[open + 1..text.len() - 1];

    if inner == "_" && head.ends_with('=') && looks_like_named_base(head) {
        let Some(name) = head.strip_suffix('=') else {
            return false;
        };
        return validate_named_base(name).is_ok();
    }

    if validate_named_base(head).is_err() {
        return false;
    }

    is_canonical_slots(inner)
}

fn is_canonical_slots(inner: &str) -> bool {
    if inner.is_empty() {
        return true;
    }
    let mut saw_label = false;
    let mut count = 0usize;
    for part in inner.split(',') {
        if part.is_empty() {
            return false;
        }
        if part == "_" {
            if saw_label {
                return false;
            }
        } else {
            saw_label = true;
            if !is_canonical_label(part) {
                return false;
            }
        }
        count += 1;
        if count > 255 {
            return false;
        }
    }
    true
}

fn is_canonical_label(part: &str) -> bool {
    let is_safe_label_byte = |byte: u8| {
        byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'_' | b'?' | b'!' | b'+' | b'-' | b'*' | b'/' | b'<' | b'>' | b'=' | b'&' | b'|' | b'^' | b'~' | b'%'
            )
    };

    if let Some(hex) = part.strip_prefix('~') {
        if hex.is_empty() || hex.len() % 2 != 0 {
            return false;
        }
        if !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return false;
        }
        let len = hex.len() / 2;
        let mut buf = [0u8; 512];
        if len > buf.len() {
            return false;
        }
        let hex_bytes = hex.as_bytes();
        for i in 0..len {
            let high = match hex_bytes[i * 2] {
                b'0'..=b'9' => hex_bytes[i * 2] - b'0',
                b'a'..=b'f' => hex_bytes[i * 2] - b'a' + 10,
                _ => return false,
            };
            let low = match hex_bytes[i * 2 + 1] {
                b'0'..=b'9' => hex_bytes[i * 2 + 1] - b'0',
                b'a'..=b'f' => hex_bytes[i * 2 + 1] - b'a' + 10,
                _ => return false,
            };
            buf[i] = high * 16 + low;
        }
        let Ok(decoded_str) = std::str::from_utf8(&buf[..len]) else {
            return false;
        };
        let reserved = matches!(decoded_str, "_" | "*" | "**" | "***");
        let safe = !decoded_str.is_empty() && !decoded_str.starts_with('~') && !reserved && decoded_str.bytes().all(is_safe_label_byte);
        !safe
    } else {
        let reserved = matches!(part, "_" | "*" | "**" | "***");
        !part.is_empty() && !reserved && part.bytes().all(is_safe_label_byte)
    }
}

pub fn is_selector_pattern_syntax(text: &str) -> bool {
    SelectorPattern::try_decode_pattern(text).is_ok()
}

const KIND_GETTER_BIT: u8 = 1;
const KIND_SETTER_BIT: u8 = 2;
const KIND_METHOD_BIT: u8 = 4;
const KIND_SUBSCRIPT_GET_BIT: u8 = 8;
const KIND_SUBSCRIPT_SET_BIT: u8 = 16;

const NAMED_KINDS_MASK: u8 = KIND_GETTER_BIT | KIND_SETTER_BIT | KIND_METHOD_BIT;
const SUBSCRIPT_KINDS_MASK: u8 = KIND_SUBSCRIPT_GET_BIT | KIND_SUBSCRIPT_SET_BIT;
const SLOTTED_KINDS_MASK: u8 = KIND_METHOD_BIT | SUBSCRIPT_KINDS_MASK;

/// Bitmask covering all five [`SelectorKind`]s (`Getter`, `Setter`, `Method`,
/// `SubscriptGet`, `SubscriptSet`).
pub const UNIVERSAL_KIND_MASK: u8 = NAMED_KINDS_MASK | SUBSCRIPT_KINDS_MASK;

fn exact_kind_bit(kind: SelectorKind) -> u8 {
    match kind {
        SelectorKind::Getter => KIND_GETTER_BIT,
        SelectorKind::Setter => KIND_SETTER_BIT,
        SelectorKind::Method => KIND_METHOD_BIT,
        SelectorKind::SubscriptGet => KIND_SUBSCRIPT_GET_BIT,
        SelectorKind::SubscriptSet => KIND_SUBSCRIPT_SET_BIT,
    }
}

fn selector_kind_pattern_mask(kind: &SelectorKindPattern) -> u8 {
    match kind {
        SelectorKindPattern::Any => UNIVERSAL_KIND_MASK,
        SelectorKindPattern::Exact(kind) => exact_kind_bit(*kind),
        SelectorKindPattern::AnyNamed => NAMED_KINDS_MASK,
        SelectorKindPattern::NamedAccessors => KIND_GETTER_BIT | KIND_SETTER_BIT,
        SelectorKindPattern::AnySubscript => SUBSCRIPT_KINDS_MASK,
    }
}

fn selector_kind_pattern_from_mask(mask: u8) -> Option<SelectorKindPattern> {
    match mask {
        UNIVERSAL_KIND_MASK => Some(SelectorKindPattern::Any),
        NAMED_KINDS_MASK => Some(SelectorKindPattern::AnyNamed),
        m if m == (KIND_GETTER_BIT | KIND_SETTER_BIT) => Some(SelectorKindPattern::NamedAccessors),
        SUBSCRIPT_KINDS_MASK => Some(SelectorKindPattern::AnySubscript),
        KIND_GETTER_BIT => Some(SelectorKindPattern::Exact(SelectorKind::Getter)),
        KIND_SETTER_BIT => Some(SelectorKindPattern::Exact(SelectorKind::Setter)),
        KIND_METHOD_BIT => Some(SelectorKindPattern::Exact(SelectorKind::Method)),
        KIND_SUBSCRIPT_GET_BIT => Some(SelectorKindPattern::Exact(SelectorKind::SubscriptGet)),
        KIND_SUBSCRIPT_SET_BIT => Some(SelectorKindPattern::Exact(SelectorKind::SubscriptSet)),
        _ => None,
    }
}

fn combined_slots(pattern: &SelectorPattern) -> Vec<SelectorSlot> {
    let mut slots = Vec::with_capacity(pattern.prefix.len() + pattern.suffix.len());
    slots.extend_from_slice(&pattern.prefix);
    slots.extend_from_slice(&pattern.suffix);
    slots
}

/// Checks whether a crossing overlay of two valid one-gap slot patterns admits
/// any valid selector strictly shorter than `prefix.len() + suffix.len()`.
fn has_shorter_crossing_selector(
    left_prefix: &[SelectorSlot],
    left_suffix: &[SelectorSlot],
    right_prefix: &[SelectorSlot],
    right_suffix: &[SelectorSlot],
) -> bool {
    let longer_prefix = if left_prefix.len() >= right_prefix.len() { left_prefix } else { right_prefix };
    let longer_suffix = if left_suffix.len() >= right_suffix.len() { left_suffix } else { right_suffix };
    let min_len = (left_prefix.len() + left_suffix.len()).max(right_prefix.len() + right_suffix.len());
    let concat_len = longer_prefix.len() + longer_suffix.len();
    let max_exclusive = concat_len.min(u8::MAX as usize + 1);
    for len in min_len..max_exclusive {
        let suffix_start = len - longer_suffix.len();
        let mut compatible = true;
        let mut candidate = Vec::with_capacity(len);
        for index in 0..len {
            let p = longer_prefix.get(index);
            let s = index.checked_sub(suffix_start).and_then(|offset| longer_suffix.get(offset));
            match (p, s) {
                (Some(a), Some(b)) if a != b => {
                    compatible = false;
                    break;
                }
                (Some(a), _) => candidate.push(a.clone()),
                (None, Some(b)) => candidate.push(b.clone()),
                (None, None) => candidate.push(SelectorSlot::Positional),
            }
        }
        if compatible && validate_slots(&candidate).is_ok() {
            return true;
        }
    }
    false
}

/// Returns a canonical wildcard witness pattern for one single-kind bit in
/// [`UNIVERSAL_KIND_MASK`] (`# _`, `#_=(_)`, `#_(...)`, `#[...]`, `#[...]=(_)`).
pub fn witness_for_kind_bit(bit: u8) -> Option<SelectorPattern> {
    match bit {
        KIND_GETTER_BIT => Some(SelectorPattern {
            base: SelectorBasePattern::Any,
            kind: SelectorKindPattern::Exact(SelectorKind::Getter),
            prefix: Box::default(),
            suffix: Box::default(),
            has_gap: false,
        }),
        KIND_SETTER_BIT => Some(SelectorPattern {
            base: SelectorBasePattern::Any,
            kind: SelectorKindPattern::Exact(SelectorKind::Setter),
            prefix: Box::default(),
            suffix: Box::default(),
            has_gap: false,
        }),
        KIND_METHOD_BIT => Some(SelectorPattern {
            base: SelectorBasePattern::Any,
            kind: SelectorKindPattern::Exact(SelectorKind::Method),
            prefix: Box::default(),
            suffix: Box::default(),
            has_gap: true,
        }),
        KIND_SUBSCRIPT_GET_BIT => Some(SelectorPattern {
            base: SelectorBasePattern::Subscript,
            kind: SelectorKindPattern::Exact(SelectorKind::SubscriptGet),
            prefix: Box::default(),
            suffix: Box::default(),
            has_gap: true,
        }),
        KIND_SUBSCRIPT_SET_BIT => Some(SelectorPattern {
            base: SelectorBasePattern::Subscript,
            kind: SelectorKindPattern::Exact(SelectorKind::SubscriptSet),
            prefix: Box::default(),
            suffix: Box::default(),
            has_gap: true,
        }),
        _ => None,
    }
}

/// Whether `patterns` jointly cover the entire open selector universe across
/// all five [`SelectorKind`] buckets.
pub fn covers_all_selectors<'a>(patterns: impl IntoIterator<Item = &'a SelectorPattern>) -> bool {
    let mut covered = 0u8;
    for pattern in patterns {
        covered |= pattern.universal_kind_mask();
        if covered == UNIVERSAL_KIND_MASK {
            return true;
        }
    }
    covered == UNIVERSAL_KIND_MASK
}

impl SelectorPattern {
    /// Universal selector pattern `#...` matching every selector of any kind.
    pub fn everything() -> Self {
        Self {
            base: SelectorBasePattern::Any,
            kind: SelectorKindPattern::Any,
            prefix: Box::default(),
            suffix: Box::default(),
            has_gap: true,
        }
    }

    /// Constructs a wildcard-base named selector pattern (`#_`, `#_=(_)`, `#_=`,
    /// `#_()`, `#_(_)`, `#_(...)`, `#_...`).
    pub fn wildcard_named(
        kind: SelectorKindPattern,
        prefix: impl Into<Box<[SelectorSlot]>>,
        suffix: impl Into<Box<[SelectorSlot]>>,
        has_gap: bool,
    ) -> Result<Self, SelectorError> {
        Self::new(SelectorBasePattern::Any, kind, prefix, suffix, has_gap)
    }

    /// Returns the exact [`Selector`] if this pattern denotes a single concrete
    /// selector (`!has_gap`, `Exact(kind)`, exact base, empty suffix).
    pub fn as_exact_selector(&self) -> Option<Selector> {
        if self.has_gap || !self.suffix.is_empty() {
            return None;
        }
        let SelectorKindPattern::Exact(kind) = self.kind else {
            return None;
        };
        let base = self.base.as_exact()?;
        Selector::new(base, kind, self.prefix.clone()).ok()
    }

    /// Bitmask of the 5 universal [`SelectorKind`] buckets completely covered
    /// by this pattern. Returns `0` for narrower name- or slot-constrained patterns.
    pub fn universal_kind_mask(&self) -> u8 {
        match (&self.base, &self.kind) {
            (SelectorBasePattern::Any, SelectorKindPattern::Any) if self.prefix.is_empty() && self.suffix.is_empty() && self.has_gap => UNIVERSAL_KIND_MASK,
            (SelectorBasePattern::Any, SelectorKindPattern::AnyNamed) if self.prefix.is_empty() && self.suffix.is_empty() && self.has_gap => NAMED_KINDS_MASK,
            (SelectorBasePattern::Any, SelectorKindPattern::NamedAccessors) if self.prefix.is_empty() && self.suffix.is_empty() && !self.has_gap => {
                KIND_GETTER_BIT | KIND_SETTER_BIT
            }
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Getter))
                if self.prefix.is_empty() && self.suffix.is_empty() && !self.has_gap =>
            {
                KIND_GETTER_BIT
            }
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Setter))
                if self.prefix.is_empty() && self.suffix.is_empty() && !self.has_gap =>
            {
                KIND_SETTER_BIT
            }
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Method))
                if self.prefix.is_empty() && self.suffix.is_empty() && self.has_gap =>
            {
                KIND_METHOD_BIT
            }
            (SelectorBasePattern::Subscript, SelectorKindPattern::AnySubscript) if self.prefix.is_empty() && self.suffix.is_empty() && self.has_gap => {
                SUBSCRIPT_KINDS_MASK
            }
            (SelectorBasePattern::Subscript, SelectorKindPattern::Exact(SelectorKind::SubscriptGet))
                if self.prefix.is_empty() && self.suffix.is_empty() && self.has_gap =>
            {
                KIND_SUBSCRIPT_GET_BIT
            }
            (SelectorBasePattern::Subscript, SelectorKindPattern::Exact(SelectorKind::SubscriptSet))
                if self.prefix.is_empty() && self.suffix.is_empty() && self.has_gap =>
            {
                KIND_SUBSCRIPT_SET_BIT
            }
            _ => 0,
        }
    }

    /// Whether every selector matched by `self` is also matched by `container`.
    pub fn is_subset_of(&self, container: &Self) -> bool {
        if !self.base.is_subset_of(&container.base) {
            return false;
        }
        let self_mask = selector_kind_pattern_mask(&self.kind);
        let container_mask = selector_kind_pattern_mask(&container.kind);
        if self_mask & !container_mask != 0 {
            return false;
        }
        if self_mask & SLOTTED_KINDS_MASK == 0 {
            return true;
        }
        if matches!(container.kind, SelectorKindPattern::Any | SelectorKindPattern::AnyNamed) {
            return true;
        }
        match (self.has_gap, container.has_gap) {
            (false, false) => combined_slots(self) == combined_slots(container),
            (false, true) => {
                let slots = combined_slots(self);
                slots.len() >= container.prefix.len() + container.suffix.len() && slots.starts_with(&container.prefix) && slots.ends_with(&container.suffix)
            }
            (true, false) => self.prefix.len() + self.suffix.len() == u8::MAX as usize && combined_slots(self) == combined_slots(container),
            (true, true) => self.prefix.starts_with(&container.prefix) && self.suffix.ends_with(&container.suffix),
        }
    }

    /// Returns canonical source-like selector-pattern text for diagnostics.
    pub fn encode(&self) -> String {
        let slots = encode_pattern_slots(&self.prefix, &self.suffix, self.has_gap);
        match (&self.base, &self.kind) {
            (SelectorBasePattern::Any, SelectorKindPattern::Any) => "...".to_string(),
            (SelectorBasePattern::Any, SelectorKindPattern::AnyNamed) => "_...".to_string(),
            (SelectorBasePattern::Any, SelectorKindPattern::NamedAccessors) => "_=".to_string(),
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Getter)) => "_".to_string(),
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Setter)) => "_=(_)".to_string(),
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Method)) => format!("_({slots})"),
            (SelectorBasePattern::Named(name), SelectorKindPattern::AnyNamed) => format!("{name}..."),
            (SelectorBasePattern::Named(name), SelectorKindPattern::NamedAccessors) => format!("{name}="),
            (SelectorBasePattern::Named(name), SelectorKindPattern::Exact(SelectorKind::Getter)) => name.clone(),
            (SelectorBasePattern::Named(name), SelectorKindPattern::Exact(SelectorKind::Setter)) => format!("{name}=(_)"),
            (SelectorBasePattern::Named(name), SelectorKindPattern::Exact(SelectorKind::Method)) => format!("{name}({slots})"),
            (SelectorBasePattern::Subscript, SelectorKindPattern::AnySubscript) => format!("[{slots}]="),
            (SelectorBasePattern::Subscript, SelectorKindPattern::Exact(SelectorKind::SubscriptGet)) => format!("[{slots}]"),
            (SelectorBasePattern::Subscript, SelectorKindPattern::Exact(SelectorKind::SubscriptSet)) => format!("[{slots}]=(_)"),
            // Defensive total fallback for manually constructed invalid structs.
            (SelectorBasePattern::Named(name), _) => format!("{name}({slots})"),
            (SelectorBasePattern::Subscript, _) => format!("[{slots}]"),
            (SelectorBasePattern::Any, _) => "...".to_string(),
        }
    }

    pub fn new(
        base: SelectorBasePattern,
        kind: SelectorKindPattern,
        prefix: impl Into<Box<[SelectorSlot]>>,
        suffix: impl Into<Box<[SelectorSlot]>>,
        has_gap: bool,
    ) -> Result<Self, SelectorError> {
        let prefix = prefix.into();
        let suffix = suffix.into();
        validate_slots(&prefix)?;
        validate_slots(&suffix)?;
        if prefix.len() + suffix.len() > u8::MAX as usize {
            return Err(SelectorError::TooManySlots);
        }
        if prefix.iter().any(|slot| matches!(slot, SelectorSlot::Label(_))) && suffix.iter().any(|slot| matches!(slot, SelectorSlot::Positional)) {
            return Err(SelectorError::InvalidPatternSlots);
        }

        let valid = match (&base, &kind) {
            (SelectorBasePattern::Named(name), SelectorKindPattern::AnyNamed) => {
                validate_named_base(name)?;
                name != "_" && prefix.is_empty() && suffix.is_empty() && has_gap
            }
            (SelectorBasePattern::Named(name), SelectorKindPattern::NamedAccessors) => {
                validate_named_base(name)?;
                name != "_" && prefix.is_empty() && suffix.is_empty() && !has_gap
            }
            (SelectorBasePattern::Named(name), SelectorKindPattern::Exact(SelectorKind::Method)) => {
                validate_named_base(name)?;
                if !has_gap {
                    return Err(SelectorError::MissingGap);
                }
                name != "_"
            }
            (
                SelectorBasePattern::Subscript,
                SelectorKindPattern::AnySubscript | SelectorKindPattern::Exact(SelectorKind::SubscriptGet | SelectorKind::SubscriptSet),
            ) => {
                if !has_gap {
                    return Err(SelectorError::MissingGap);
                }
                true
            }
            (SelectorBasePattern::Any, SelectorKindPattern::Any | SelectorKindPattern::AnyNamed) => prefix.is_empty() && suffix.is_empty() && has_gap,
            (SelectorBasePattern::Any, SelectorKindPattern::NamedAccessors | SelectorKindPattern::Exact(SelectorKind::Getter | SelectorKind::Setter)) => {
                prefix.is_empty() && suffix.is_empty() && !has_gap
            }
            (SelectorBasePattern::Any, SelectorKindPattern::Exact(SelectorKind::Method)) => has_gap || suffix.is_empty(),
            _ => return Err(SelectorError::IncompatiblePatternKind { base, kind }),
        };

        if !valid {
            return Err(SelectorError::InvalidPatternSlots);
        }

        Ok(Self {
            base,
            kind,
            prefix,
            suffix,
            has_gap,
        })
    }

    /// Builds the gapless pattern that matches exactly `selector` and nothing else.
    ///
    /// Used where an exact selector is coerced into a pattern (`SelectorPattern.from(_)`).
    /// The result bypasses [`SelectorPattern::new`]'s gap requirement on purpose: its
    /// [`SelectorPattern::encode`] text is exact-selector syntax, so it does not round-trip
    /// through [`SelectorPattern::try_decode_pattern`].
    pub fn exact(selector: &Selector) -> Self {
        Self {
            base: SelectorBasePattern::from(selector.base.clone()),
            kind: SelectorKindPattern::Exact(selector.kind),
            prefix: selector.slots.clone(),
            suffix: Box::default(),
            has_gap: false,
        }
    }

    pub fn named(
        name: impl Into<String>,
        kind: SelectorKindPattern,
        prefix: impl Into<Box<[SelectorSlot]>>,
        suffix: impl Into<Box<[SelectorSlot]>>,
        has_gap: bool,
    ) -> Result<Self, SelectorError> {
        Self::new(SelectorBasePattern::Named(name.into()), kind, prefix, suffix, has_gap)
    }

    pub fn named_method(
        name: impl Into<String>,
        prefix: impl Into<Box<[SelectorSlot]>>,
        suffix: impl Into<Box<[SelectorSlot]>>,
        has_gap: bool,
    ) -> Result<Self, SelectorError> {
        Self::named(name, SelectorKindPattern::Exact(SelectorKind::Method), prefix, suffix, has_gap)
    }

    pub fn matches(&self, selector: &Selector) -> bool {
        if !self.base.matches(&selector.base) {
            return false;
        }
        let self_mask = selector_kind_pattern_mask(&self.kind);
        if self_mask & exact_kind_bit(selector.kind) == 0 {
            return false;
        }
        if matches!(
            self.kind,
            SelectorKindPattern::AnyNamed
                | SelectorKindPattern::NamedAccessors
                | SelectorKindPattern::Exact(SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method)
        ) && !matches!(selector.base, SelectorBase::Named(_))
        {
            return false;
        }
        if matches!(selector.kind, SelectorKind::Getter | SelectorKind::Setter) {
            return selector.slots.is_empty();
        }
        if matches!(self.kind, SelectorKindPattern::Any | SelectorKindPattern::AnyNamed) {
            return true;
        }

        let min_len = self.prefix.len() + self.suffix.len();
        if (self.has_gap && selector.slots.len() < min_len) || (!self.has_gap && selector.slots.len() != min_len) {
            return false;
        }
        if !selector.slots.starts_with(&self.prefix) {
            return false;
        }
        selector.slots.ends_with(&self.suffix)
    }

    /// Intersects two selector-pattern domains without widening either input.
    ///
    /// Returns [`SelectorPatternIntersection::Unrepresentable`] whenever a
    /// non-empty overlap cannot be expressed as a single canonical pattern
    /// (for example, crossing prefix/suffix constraints admitting a shorter
    /// overlapping selector).
    pub fn intersection(&self, other: &Self) -> SelectorPatternIntersection {
        let Some(mut base) = self.base.intersect(&other.base) else {
            return SelectorPatternIntersection::Empty;
        };
        let mask = selector_kind_pattern_mask(&self.kind) & selector_kind_pattern_mask(&other.kind);
        if mask == 0 {
            return SelectorPatternIntersection::Empty;
        }
        let Some(kind) = selector_kind_pattern_from_mask(mask) else {
            return SelectorPatternIntersection::Unrepresentable;
        };
        if mask & SUBSCRIPT_KINDS_MASK != 0 && mask & NAMED_KINDS_MASK == 0 {
            base = SelectorBasePattern::Subscript;
        }

        // Zero-slot kinds only (Getter / Setter / NamedAccessors).
        if mask & SLOTTED_KINDS_MASK == 0 {
            return SelectorPatternIntersection::Pattern(Self {
                base,
                kind,
                prefix: Box::default(),
                suffix: Box::default(),
                has_gap: false,
            });
        }

        // Mixed zero-slot + slotted kinds (Any / AnyNamed) always have empty slots and gap.
        if matches!(kind, SelectorKindPattern::Any | SelectorKindPattern::AnyNamed) {
            return SelectorPatternIntersection::Pattern(Self {
                base,
                kind,
                prefix: Box::default(),
                suffix: Box::default(),
                has_gap: true,
            });
        }

        // Pure slotted kinds (Method / SubscriptGet / SubscriptSet / AnySubscript).
        match (self.has_gap, other.has_gap) {
            (false, false) => {
                let left = combined_slots(self);
                if left == combined_slots(other) {
                    SelectorPatternIntersection::Pattern(Self {
                        base,
                        kind,
                        prefix: left.into_boxed_slice(),
                        suffix: Box::default(),
                        has_gap: false,
                    })
                } else {
                    SelectorPatternIntersection::Empty
                }
            }
            (false, true) => {
                let fixed = combined_slots(self);
                let min_len = other.prefix.len() + other.suffix.len();
                if fixed.len() >= min_len && fixed.starts_with(&other.prefix) && fixed.ends_with(&other.suffix) {
                    SelectorPatternIntersection::Pattern(Self {
                        base,
                        kind,
                        prefix: fixed.into_boxed_slice(),
                        suffix: Box::default(),
                        has_gap: false,
                    })
                } else {
                    SelectorPatternIntersection::Empty
                }
            }
            (true, false) => other.intersection(self),
            (true, true) => {
                let prefix_conflicts = self.prefix.iter().zip(other.prefix.iter()).any(|(left, right)| left != right);
                let suffix_conflicts = self.suffix.iter().rev().zip(other.suffix.iter().rev()).any(|(left, right)| left != right);
                if prefix_conflicts || suffix_conflicts {
                    return SelectorPatternIntersection::Empty;
                }

                let longer_prefix = if self.prefix.len() >= other.prefix.len() {
                    &self.prefix
                } else {
                    &other.prefix
                };
                let longer_suffix = if self.suffix.len() >= other.suffix.len() {
                    &self.suffix
                } else {
                    &other.suffix
                };

                if longer_prefix.iter().any(|slot| matches!(slot, SelectorSlot::Label(_)))
                    && longer_suffix.iter().any(|slot| matches!(slot, SelectorSlot::Positional))
                {
                    return SelectorPatternIntersection::Empty;
                }

                if self.prefix.starts_with(&other.prefix) && self.suffix.ends_with(&other.suffix) {
                    return SelectorPatternIntersection::Pattern(Self {
                        base,
                        kind,
                        prefix: self.prefix.clone(),
                        suffix: self.suffix.clone(),
                        has_gap: true,
                    });
                }
                if other.prefix.starts_with(&self.prefix) && other.suffix.ends_with(&self.suffix) {
                    return SelectorPatternIntersection::Pattern(Self {
                        base,
                        kind,
                        prefix: other.prefix.clone(),
                        suffix: other.suffix.clone(),
                        has_gap: true,
                    });
                }

                if has_shorter_crossing_selector(&self.prefix, &self.suffix, &other.prefix, &other.suffix) {
                    return SelectorPatternIntersection::Unrepresentable;
                }

                if longer_prefix.len() + longer_suffix.len() <= u8::MAX as usize {
                    SelectorPatternIntersection::Pattern(Self {
                        base,
                        kind,
                        prefix: longer_prefix.clone(),
                        suffix: longer_suffix.clone(),
                        has_gap: true,
                    })
                } else {
                    SelectorPatternIntersection::Empty
                }
            }
        }
    }

    /// Strictly decodes canonical selector-pattern text.
    pub fn try_decode_pattern(text: &str) -> Result<Self, SelectorError> {
        if text.is_empty() {
            return Err(SelectorError::EmptyBase);
        }

        // Wildcard universal and wildcard-base forms.
        match text {
            "..." => return Ok(Self::everything()),
            "_..." => {
                return Self::wildcard_named(SelectorKindPattern::AnyNamed, Vec::<SelectorSlot>::new(), Vec::<SelectorSlot>::new(), true);
            }
            "_" => {
                return Self::wildcard_named(
                    SelectorKindPattern::Exact(SelectorKind::Getter),
                    Vec::<SelectorSlot>::new(),
                    Vec::<SelectorSlot>::new(),
                    false,
                );
            }
            "_=(_)" => {
                return Self::wildcard_named(
                    SelectorKindPattern::Exact(SelectorKind::Setter),
                    Vec::<SelectorSlot>::new(),
                    Vec::<SelectorSlot>::new(),
                    false,
                );
            }
            "_=" => {
                return Self::wildcard_named(
                    SelectorKindPattern::NamedAccessors,
                    Vec::<SelectorSlot>::new(),
                    Vec::<SelectorSlot>::new(),
                    false,
                );
            }
            _ => {}
        }

        if let Some(rest) = text.strip_prefix("_(") {
            let Some(inner) = rest.strip_suffix(')') else {
                return Err(SelectorError::InvalidSyntax(text.to_string()));
            };
            if inner.contains("...") {
                let (prefix, suffix) = parse_pattern_slots_strict(inner)?;
                return Self::wildcard_named(
                    SelectorKindPattern::Exact(SelectorKind::Method),
                    prefix.into_boxed_slice(),
                    suffix.into_boxed_slice(),
                    true,
                );
            }
            let slots = parse_slots_strict(inner)?;
            return Self::wildcard_named(
                SelectorKindPattern::Exact(SelectorKind::Method),
                slots.into_boxed_slice(),
                Vec::<SelectorSlot>::new(),
                false,
            );
        }

        if let Some(rest) = text.strip_prefix('[') {
            if let Some(inner) = rest.strip_suffix("]=(_)") {
                let (prefix, suffix) = parse_pattern_slots_strict(inner)?;
                return Self::new(
                    SelectorBasePattern::Subscript,
                    SelectorKindPattern::Exact(SelectorKind::SubscriptSet),
                    prefix.into_boxed_slice(),
                    suffix.into_boxed_slice(),
                    true,
                );
            }
            if let Some(inner) = rest.strip_suffix("]=") {
                let (prefix, suffix) = parse_pattern_slots_strict(inner)?;
                return Self::new(
                    SelectorBasePattern::Subscript,
                    SelectorKindPattern::AnySubscript,
                    prefix.into_boxed_slice(),
                    suffix.into_boxed_slice(),
                    true,
                );
            }
            if let Some(inner) = rest.strip_suffix(']') {
                let (prefix, suffix) = parse_pattern_slots_strict(inner)?;
                return Self::new(
                    SelectorBasePattern::Subscript,
                    SelectorKindPattern::Exact(SelectorKind::SubscriptGet),
                    prefix.into_boxed_slice(),
                    suffix.into_boxed_slice(),
                    true,
                );
            }
            return Err(SelectorError::InvalidSyntax(text.to_string()));
        }

        if let Some(base) = text.strip_suffix('=') {
            if looks_like_named_base(base) {
                validate_named_base(base)?;
                return Self::new(
                    SelectorBasePattern::Named(base.to_string()),
                    SelectorKindPattern::NamedAccessors,
                    Vec::<SelectorSlot>::new(),
                    Vec::<SelectorSlot>::new(),
                    false,
                );
            }
            return Err(SelectorError::InvalidSyntax(text.to_string()));
        }

        if let Some(base) = text.strip_suffix("...") {
            if !base.is_empty() && !base.ends_with('=') && !base.contains('(') && !base.contains(')') {
                validate_named_base(base)?;
                return Self::new(
                    SelectorBasePattern::Named(base.to_string()),
                    SelectorKindPattern::AnyNamed,
                    Vec::<SelectorSlot>::new(),
                    Vec::<SelectorSlot>::new(),
                    true,
                );
            }
            return Err(SelectorError::InvalidSyntax(text.to_string()));
        }

        let Some(open) = text.find('(') else {
            return Err(SelectorError::MissingGap);
        };
        if !text.ends_with(')') || open == 0 {
            return Err(SelectorError::InvalidSyntax(text.to_string()));
        }

        let head = &text[..open];
        let inner = &text[open + 1..text.len() - 1];

        validate_named_base(head)?;
        let (prefix, suffix) = parse_pattern_slots_strict(inner)?;
        Self::new(
            SelectorBasePattern::Named(head.to_string()),
            SelectorKindPattern::Exact(SelectorKind::Method),
            prefix.into_boxed_slice(),
            suffix.into_boxed_slice(),
            true,
        )
    }

    /// Total decode for selector-pattern values.
    pub fn decode(text: &str) -> Self {
        Self::try_decode_pattern(text).unwrap_or_else(|_| Self {
            base: SelectorBasePattern::Named(text.to_string()),
            kind: SelectorKindPattern::AnyNamed,
            prefix: Box::new([]),
            suffix: Box::new([]),
            has_gap: true,
        })
    }
}

impl fmt::Display for SelectorPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.encode())
    }
}

/// Rebases an exact selector's named base to `public_base`.
///
/// Aliases are only supported on named selectors (Getter, Setter, Method).
/// Subscript selectors return [`SelectorError::SubscriptAliasUnsupported`].
pub fn rebase_selector(selector: &Selector, public_base: &str) -> Result<Selector, SelectorError> {
    match &selector.base {
        SelectorBase::Named(_) => Selector::new(SelectorBase::Named(public_base.to_string()), selector.kind, selector.slots.clone()),
        SelectorBase::Subscript => Err(SelectorError::SubscriptAliasUnsupported),
    }
}

/// Rebases a selector pattern's named base to `public_base`.
///
/// Aliases are only supported on named patterns.
/// Subscript patterns return [`SelectorError::SubscriptAliasUnsupported`].
pub fn rebase_selector_pattern(pattern: &SelectorPattern, public_base: &str) -> Result<SelectorPattern, SelectorError> {
    match &pattern.base {
        SelectorBasePattern::Named(_) => SelectorPattern::new(
            SelectorBasePattern::Named(public_base.to_string()),
            pattern.kind.clone(),
            pattern.prefix.clone(),
            pattern.suffix.clone(),
            pattern.has_gap,
        ),
        SelectorBasePattern::Subscript => Err(SelectorError::SubscriptAliasUnsupported),
        SelectorBasePattern::Any => Err(SelectorError::WildcardBaseAliasUnsupported),
    }
}

fn encode_pattern_slots(prefix: &[SelectorSlot], suffix: &[SelectorSlot], has_gap: bool) -> String {
    let mut slots = prefix.iter().chain(suffix.iter()).map(encode_slot).collect::<Vec<_>>();
    if has_gap {
        let gap_at = prefix.len();
        slots.insert(gap_at, "...".to_string());
    }
    slots.join(", ")
}

fn encode_slot(slot: &SelectorSlot) -> String {
    match slot {
        SelectorSlot::Positional => "_".to_string(),
        SelectorSlot::Label(label) => encode_label_component(label),
    }
}

fn validate_named_base(name: &str) -> Result<(), SelectorError> {
    if name.is_empty() {
        return Err(SelectorError::EmptyBase);
    }
    if name.contains(['(', ')', '[', ']', ',']) {
        return Err(SelectorError::InvalidBase(name.to_string()));
    }
    Ok(())
}

/// Setter transport ends in `=(_)`, while comparison/operator selectors such
/// as `==(_)`, `<=(_)`, and `<=>(_)` also end in `=`. Only an identifier-like
/// head can be the named base of a setter; punctuation-only heads remain
/// ordinary operator methods.
fn looks_like_named_base(name: &str) -> bool {
    name.chars().any(|character| character.is_alphanumeric() || character == '_')
}

fn validate_slots(slots: &[SelectorSlot]) -> Result<(), SelectorError> {
    let mut saw_label = false;
    for slot in slots {
        match slot {
            SelectorSlot::Positional if saw_label => return Err(SelectorError::PositionalAfterLabel),
            SelectorSlot::Positional => {}
            SelectorSlot::Label(label) => {
                if label.is_empty() {
                    return Err(SelectorError::InvalidSyntax("empty selector label".into()));
                }
                saw_label = true;
            }
        }
    }
    Ok(())
}

fn encode_slots(slots: &[SelectorSlot]) -> String {
    slots
        .iter()
        .map(|slot| match slot {
            SelectorSlot::Positional => "_".to_string(),
            SelectorSlot::Label(label) => encode_label_component(label),
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_slot_strict(part: &str) -> Result<SelectorSlot, SelectorError> {
    let part = part.trim();
    if part.is_empty() {
        return Err(SelectorError::InvalidSyntax("empty selector slot".into()));
    }
    if matches!(part, "_" | "*" | "**" | "***") {
        return Ok(SelectorSlot::Positional);
    }
    Ok(SelectorSlot::Label(decode_label_component_strict(part)?))
}

fn parse_slots_strict(inner: &str) -> Result<Vec<SelectorSlot>, SelectorError> {
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    inner.split(',').map(parse_slot_strict).collect::<Result<Vec<_>, _>>().and_then(|slots| {
        validate_slots(&slots)?;
        Ok(slots)
    })
}

fn parse_pattern_slots_strict(inner: &str) -> Result<(Vec<SelectorSlot>, Vec<SelectorSlot>), SelectorError> {
    let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
    if parts.is_empty() || (parts.len() == 1 && parts[0].is_empty()) {
        return Err(SelectorError::MissingGap);
    }
    let gap_indices: Vec<usize> = parts
        .iter()
        .enumerate()
        .filter_map(|(idx, &part)| if part == "..." { Some(idx) } else { None })
        .collect();

    if gap_indices.is_empty() {
        return Err(SelectorError::MissingGap);
    }
    if gap_indices.len() > 1 {
        return Err(SelectorError::InvalidPatternSlots);
    }

    let gap_idx = gap_indices[0];
    let prefix_parts = &parts[..gap_idx];
    let suffix_parts = &parts[gap_idx + 1..];

    let mut prefix = Vec::with_capacity(prefix_parts.len());
    for &part in prefix_parts {
        if part.is_empty() {
            return Err(SelectorError::InvalidSyntax(inner.to_string()));
        }
        prefix.push(parse_slot_strict(part)?);
    }

    let mut suffix = Vec::with_capacity(suffix_parts.len());
    for &part in suffix_parts {
        if part.is_empty() {
            return Err(SelectorError::InvalidSyntax(inner.to_string()));
        }
        suffix.push(parse_slot_strict(part)?);
    }

    validate_slots(&prefix)?;
    validate_slots(&suffix)?;

    Ok((prefix, suffix))
}

/// Decodes the VM's total selector transport, including legacy rest-family
/// markers such as `name(fixed,**)`. These are not exact source selectors and
/// therefore intentionally bypass strict positional-before-label validation.
fn decode_runtime_form(text: &str) -> Option<Selector> {
    if let Some(rest) = text.strip_prefix('[') {
        if let Some(inner) = rest.strip_suffix("]=(_)") {
            return Some(Selector {
                base: SelectorBase::Subscript,
                kind: SelectorKind::SubscriptSet,
                slots: parse_slots_runtime(inner),
            });
        }
        if let Some(inner) = rest.strip_suffix(']') {
            return Some(Selector {
                base: SelectorBase::Subscript,
                kind: SelectorKind::SubscriptGet,
                slots: parse_slots_runtime(inner),
            });
        }
        return None;
    }

    let open = text.find('(')?;
    if !text.ends_with(')') || open == 0 {
        return None;
    }
    let head = &text[..open];
    let inner = &text[open + 1..text.len() - 1];
    if inner == "_" && head.ends_with('=') && looks_like_named_base(head) {
        let name = head.strip_suffix('=')?;
        if validate_named_base(name).is_ok() {
            return Some(Selector {
                base: SelectorBase::Named(name.to_string()),
                kind: SelectorKind::Setter,
                slots: Box::new([]),
            });
        }
    }
    if head.is_empty() {
        return None;
    }
    Some(Selector {
        base: SelectorBase::Named(head.to_string()),
        kind: SelectorKind::Method,
        slots: parse_slots_runtime(inner),
    })
}

fn parse_slots_runtime(inner: &str) -> Box<[SelectorSlot]> {
    if inner.is_empty() {
        return Box::new([]);
    }
    inner
        .split(',')
        .map(|part| match part {
            "_" | "*" | "**" | "***" => SelectorSlot::Positional,
            _ => SelectorSlot::Label(decode_label_component(part)),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

pub fn encode_label_component(symbol_text: &str) -> String {
    let reserved = matches!(symbol_text, "_" | "*" | "**" | "***");
    let safe = !symbol_text.is_empty()
        && !symbol_text.starts_with('~')
        && !reserved
        && symbol_text.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'_' | b'?' | b'!' | b'+' | b'-' | b'*' | b'/' | b'<' | b'>' | b'=' | b'&' | b'|' | b'^' | b'~' | b'%'
                )
        });
    if safe {
        return symbol_text.to_string();
    }
    let mut encoded = String::with_capacity(1 + symbol_text.len() * 2);
    encoded.push('~');
    for byte in symbol_text.bytes() {
        use std::fmt::Write;
        let _ = write!(&mut encoded, "{byte:02x}");
    }
    encoded
}

pub fn decode_label_component(component: &str) -> String {
    decode_label_component_strict(component).unwrap_or_else(|_| component.to_string())
}

fn decode_label_component_strict(component: &str) -> Result<String, SelectorError> {
    let Some(hex) = component.strip_prefix('~') else {
        return Ok(component.to_string());
    };
    if hex.is_empty() || hex.len() % 2 != 0 {
        return Err(SelectorError::InvalidSyntax(component.to_string()));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks_exact(2) {
        let high = (pair[0] as char)
            .to_digit(16)
            .ok_or_else(|| SelectorError::InvalidSyntax(component.to_string()))?;
        let low = (pair[1] as char)
            .to_digit(16)
            .ok_or_else(|| SelectorError::InvalidSyntax(component.to_string()))?;
        bytes.push((high * 16 + low) as u8);
    }
    String::from_utf8(bytes).map_err(|_| SelectorError::InvalidSyntax(component.to_string()))
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.encode())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_label_escape_is_total() {
        for raw in ["~", "~f", "~zz", "~ff"] {
            assert_eq!(decode_label_component(raw), raw);
        }
    }

    #[test]
    fn exact_pattern_matches_only_its_selector() {
        for text in ["double(_)", "double", "x=(_)", "at(_, by)", "[_]", "[_]=(_)"] {
            let selector = Selector::try_decode_exact(text).unwrap();
            let pattern = SelectorPattern::exact(&selector);
            assert!(pattern.matches(&selector), "{text}");
            assert_eq!(pattern.encode().replace(' ', ""), selector.encode(), "{text}");
        }
        let pattern = SelectorPattern::exact(&Selector::try_decode_exact("double(_)").unwrap());
        for other in ["double", "double(_, _)", "double(by)", "triple(_)"] {
            assert!(!pattern.matches(&Selector::try_decode_exact(other).unwrap()), "{other}");
        }
    }

    #[test]
    fn pattern_decode_round_trip() {
        let patterns = [
            "...",
            "_...",
            "_",
            "_=(_)",
            "_=",
            "_()",
            "_(_)",
            "_(_, debug)",
            "_(...)",
            "_(_, ...)",
            "_(_, ..., debug)",
            "foo(...)",
            "foo(_, ..., duration)",
            "foo(..., duration)",
            "foo...",
            "foo=",
            "[...]",
            "[...]=(_)",
            "[...]=",
            "[_, ...]",
            "[_, ...]=(_)",
            "+...",
            "+(...)",
        ];
        for text in patterns {
            let pat = SelectorPattern::try_decode_pattern(text).unwrap_or_else(|e| panic!("failed to decode {text}: {e}"));
            assert!(is_selector_pattern_syntax(text), "{text}");
            assert!(!is_exact_selector_syntax(text), "{text}");
            assert_eq!(pat.encode(), text, "{text}");
        }
        // Retired #name=... and operator-like `==` must be rejected by try_decode_pattern.
        assert!(SelectorPattern::try_decode_pattern("foo=...").is_err());
        assert!(SelectorPattern::try_decode_pattern("==").is_err());
        assert!(SelectorPattern::try_decode_pattern("!=").is_err());
    }

    #[test]
    fn wildcard_base_five_way_partition_and_intersections() {
        let pat = |t| SelectorPattern::try_decode_pattern(t).unwrap();
        let all = [pat("_"), pat("_=(_)"), pat("_(...)"), pat("[...]"), pat("[...]=(_)")];
        assert!(covers_all_selectors(&all));
        assert!(covers_all_selectors(&[pat("...")]));
        assert!(covers_all_selectors(&[pat("_..."), pat("[...]=")]));
        assert!(covers_all_selectors(&[pat("_="), pat("_(...)"), pat("[...]=")]));
        assert!(!covers_all_selectors(&[pat("_"), pat("_=(_)"), pat("_(...)"), pat("[...]")]));
        assert_eq!(witness_for_kind_bit(KIND_SUBSCRIPT_SET_BIT).unwrap().encode(), "[...]=(_)");

        // NamedAccessors intersection bug fix.
        assert_eq!(pat("foo=").intersection(&pat("foo...")), SelectorPatternIntersection::Pattern(pat("foo=")));
        assert_eq!(pat("_=").intersection(&pat("foo...")), SelectorPatternIntersection::Pattern(pat("foo=")));
        assert_eq!(pat("foo=").intersection(&pat("foo=")), SelectorPatternIntersection::Pattern(pat("foo=")));
        assert_eq!(pat("foo=").intersection(&pat("[...]")), SelectorPatternIntersection::Empty);

        // Reserved root selectors helper.
        assert!(is_reserved_any_root_selector(&Selector::getter("class").unwrap()));
        assert!(is_reserved_any_root_selector(
            &Selector::method("matches", vec![SelectorSlot::Positional]).unwrap()
        ));
        assert!(!is_reserved_any_root_selector(&Selector::getter("get").unwrap()));
    }

    #[test]
    fn internal_init_name_is_preserved_across_selector_lanes() {
        let exact = Selector::try_decode_exact("init new(_)").unwrap();
        assert_eq!(exact.base, SelectorBase::Named("init new".to_string()));
        assert_eq!(exact.encode(), "init new(_)");

        // Positional-after-label notation is rejected by the strict exact
        // lane, so total runtime decoding must preserve the same base too.
        assert!(Selector::try_decode_exact("init new(foo,_)").is_err());
        let runtime = Selector::decode("init new(foo,_)");
        assert_eq!(runtime.base, SelectorBase::Named("init new".to_string()));
        assert_eq!(runtime.encode(), "init new(foo,_)");

        let pattern = SelectorPattern::try_decode_pattern("init new(...)").unwrap();
        assert_eq!(pattern.base, SelectorBasePattern::Named("init new".to_string()));
        assert_eq!(pattern.encode(), "init new(...)");
    }

    #[test]
    fn canonical_exact_selector_matches_try_decode_exact() {
        let test_cases = [
            ("foo", true),
            ("foo()", true),
            ("foo(_)", true),
            ("foo(_,bar)", true),
            ("foo(bar)", true),
            ("foo(bar,baz)", true),
            ("foo=(_)", true),
            ("[]", true),
            ("[_]", true),
            ("[_,_]", true),
            ("[_]=(_)", true),
            ("[_,bar]=(_)", true),
            ("+(_)", true),
            ("-(_)", true),
            ("*(_)", true),
            ("/(_)", true),
            ("==(_)", true),
            ("<=(_)", true),
            ("<>(_)", true),
            ("", false),
            (" ", true), // named base without () [] , is accepted as getter
            ("foo ", true),
            (" foo", true),
            ("foo( )", false),
            ("foo( _ )", false),
            ("foo(_ )", false),
            ("foo(bar, _)", false), // positional after label
            ("foo(bar,_)", false),  // positional after label
            ("foo(*)", false),      // * decodes to Positional, but encodes as _
            ("foo(**)", false),
            ("foo(***)", false),
            ("foo...", true),
            ("foo(...)", false),
            ("foo(...,duration)", false),
            ("[...]", false),
            ("[...]=(_)", false),
            ("[", false),
            ("]", false),
            ("foo(", false),
            ("foo)", false),
            ("=(_)", true),
            ("=foo=(_)", true),
        ];

        for (text, expected) in test_cases {
            let direct = is_canonical_exact_selector(text);
            let via_decode = Selector::try_decode_exact(text).is_ok_and(|s| s.encode() == text);
            assert_eq!(direct, via_decode, "mismatch for {text:?}: direct={direct}, via_decode={via_decode}");
            assert_eq!(direct, expected, "unexpected result for {text:?}");
        }
    }

    #[test]
    fn rebase_selector_replaces_named_base_and_preserves_slots() {
        let getter = Selector::getter("old").unwrap();
        let rebased_getter = rebase_selector(&getter, "new").unwrap();
        assert_eq!(rebased_getter.encode(), "new");

        let setter = Selector::setter("old").unwrap();
        let rebased_setter = rebase_selector(&setter, "new").unwrap();
        assert_eq!(rebased_setter.encode(), "new=(_)");

        let method = Selector::method("old", vec![SelectorSlot::Positional, SelectorSlot::Label("b".into())]).unwrap();
        let rebased_method = rebase_selector(&method, "new").unwrap();
        assert_eq!(rebased_method.encode(), "new(_,b)");

        let subscript = Selector::subscript_get(vec![SelectorSlot::Positional]).unwrap();
        assert_eq!(rebase_selector(&subscript, "new"), Err(SelectorError::SubscriptAliasUnsupported));
    }

    #[test]
    fn rebase_selector_pattern_replaces_named_base() {
        let pattern = SelectorPattern::try_decode_pattern("old(...)").unwrap();
        let rebased = rebase_selector_pattern(&pattern, "new").unwrap();
        assert_eq!(rebased.encode(), "new(...)");

        let pattern_accessors = SelectorPattern::try_decode_pattern("old=").unwrap();
        let rebased_accessors = rebase_selector_pattern(&pattern_accessors, "new").unwrap();
        assert_eq!(rebased_accessors.encode(), "new=");

        let subscript_pattern = SelectorPattern::try_decode_pattern("[...]").unwrap();
        assert_eq!(
            rebase_selector_pattern(&subscript_pattern, "new"),
            Err(SelectorError::SubscriptAliasUnsupported)
        );
    }

    #[test]
    fn pattern_intersection_narrows_contained_domains_and_preserves_unknown_crossings() {
        let broad = SelectorPattern::try_decode_pattern("route(...)").unwrap();
        let positional = SelectorPattern::try_decode_pattern("route(_,...)").unwrap();
        assert_eq!(broad.intersection(&positional), SelectorPatternIntersection::Pattern(positional.clone()));
        assert_eq!(positional.intersection(&broad), SelectorPatternIntersection::Pattern(positional));

        let left = SelectorPattern::named_method(
            "route",
            vec![SelectorSlot::Positional, SelectorSlot::Label("mode".into())],
            vec![SelectorSlot::Label("end".into())],
            true,
        )
        .unwrap();
        let right = SelectorPattern::named_method(
            "route",
            vec![SelectorSlot::Positional],
            vec![SelectorSlot::Label("mode".into()), SelectorSlot::Label("end".into())],
            true,
        )
        .unwrap();
        assert_eq!(left.intersection(&right), SelectorPatternIntersection::Unrepresentable);

        let other = SelectorPattern::try_decode_pattern("other(...)").unwrap();
        assert_eq!(broad.intersection(&other), SelectorPatternIntersection::Empty);
    }
}

#[cfg(test)]
mod selector_domain_tests {
    use super::*;

    #[test]
    fn symbolic_rest_domain_preserves_ordered_lanes() {
        let selector = |text| Selector::try_decode_exact(text).unwrap();
        let fixed = selector("route(_,mode,format)");
        let domain = SelectorDomain::with_rest(fixed.clone(), true, true);
        assert!(domain.contains(&fixed));
        assert!(domain.contains(&selector("route(_,_,mode,format,extra)")));
        assert!(!domain.contains(&selector("route(_,format,mode)")));
        assert!(!domain.contains(&selector("route(_,extra,mode,format)")));
        assert!(!domain.contains(&selector("route(mode,format)")));
        assert!(!domain.contains(&selector("other(_,mode,format)")));
        assert!(!SelectorDomain::exact(fixed).contains(&selector("route(_,_,mode,format)")));
        let pattern = |text| SelectorPattern::try_decode_pattern(text).unwrap();
        assert!(domain.intersects(&pattern("route(_,_,...,extra)")));
        assert!(!domain.intersects(&pattern("route(_,format,...)")));
    }

    #[test]
    fn structural_rest_domain_encoding_is_distinct_and_validates_layout() {
        use RestParameterShape as S;
        let fixed = Selector::try_decode_exact("route(_,mode)").unwrap();
        let domain = SelectorDomain::with_rest(fixed.clone(), true, true);
        let declared = SurfaceRestDomain::declared(domain.clone()).unwrap();
        let encoded = declared.encode();
        assert_eq!(SurfaceRestDomain::try_decode(&encoded).unwrap(), declared);
        assert!(SelectorPattern::try_decode_pattern(&encoded).is_err());
        assert!(Selector::try_decode_exact(&encoded).is_err());
        let legacy = SurfaceRestDomain::from(SelectorPattern::try_decode_pattern("route(...)").unwrap());
        assert_eq!(SurfaceRestDomain::try_decode(&legacy.encode()).unwrap(), legacy);
        assert_ne!(legacy, declared);
        assert!(domain.matches_parameter_layout([
            (None, Some(S::Fixed)),
            (None, Some(S::Positional)),
            (Some("mode"), Some(S::Fixed)),
            (None, Some(S::Labeled))
        ]));
        assert!(domain.matches_parameter_layout([(None, Some(S::Fixed)), (Some("mode"), Some(S::Fixed)), (None, Some(S::Complete))]));
        assert!(!domain.matches_parameter_layout([(None, Some(S::Fixed)), (Some("mode"), Some(S::Fixed)), (None, None)]));
        assert!(!domain.matches_parameter_layout([
            (None, Some(S::Positional)),
            (None, Some(S::Fixed)),
            (Some("mode"), Some(S::Fixed)),
            (None, Some(S::Labeled))
        ]));
        assert!(!domain.matches_parameter_layout([(None, Some(S::Fixed)), (Some("other"), Some(S::Fixed)), (None, Some(S::Complete))]));
        for malformed in [
            "[rest-domain]:invalid:route()",
            "[rest-domain]:p:route",
            "[rest-domain]:pl:route(mode,mode)",
            "[rest-domain]:pl:route(_, mode)",
        ] {
            assert!(SurfaceRestDomain::try_decode(malformed).is_err(), "{malformed}");
        }
        assert!(SurfaceRestDomain::declared(SelectorDomain::exact(fixed)).is_err());
    }

    #[test]
    fn declared_domain_intersection_preserves_independent_lane_constraints() {
        let selector = |text| Selector::try_decode_exact(text).unwrap();
        let positional = SelectorDomain::with_rest(selector("route(_,mode,format)"), true, false);
        let labeled = SelectorDomain::with_rest(selector("route(_,_,mode)"), false, true);
        let expected = SelectorDomain::exact(selector("route(_,_,mode,format)"));
        assert_eq!(positional.intersection(&labeled), Some(expected.clone()));
        assert_eq!(labeled.intersection(&positional), Some(expected));
        let incompatible = SelectorDomain::with_rest(selector("route(_,format)"), true, true);
        assert!(!positional.overlaps(&incompatible));
        let other = SelectorDomain::with_rest(selector("other(_,mode)"), true, true);
        assert!(!positional.overlaps(&other));
        let accessor = SelectorDomain::exact(selector("route"));
        assert!(!positional.overlaps(&accessor));
    }

    #[test]
    fn declared_domain_intersection_agrees_with_small_exhaustive_selector_corpus() {
        let labels = [vec![], vec!["a"], vec!["b"], vec!["a", "a"], vec!["a", "b"], vec!["b", "a"], vec!["b", "b"]];
        let selector = |pos, labels: &[&str]| {
            let mut slots = vec![SelectorSlot::Positional; pos];
            slots.extend(labels.iter().map(|label| SelectorSlot::Label((*label).into())));
            Selector::method("route", slots.into_boxed_slice()).unwrap()
        };
        let mut domains = Vec::new();
        let mut probes = Vec::new();
        for pos in 0..=3 {
            for labels in &labels {
                let fixed = selector(pos, labels);
                probes.push(fixed.clone());
                if pos <= 2 && labels.len() <= 1 {
                    for (p, l) in [(false, false), (true, false), (false, true), (true, true)] {
                        domains.push(SelectorDomain::with_rest(fixed.clone(), p, l));
                    }
                }
            }
        }
        for left in &domains {
            for right in &domains {
                let intersection = left.intersection(right);
                assert_eq!(intersection, right.intersection(left));
                assert_eq!(intersection.is_some(), probes.iter().any(|s| left.contains(s) && right.contains(s)));
                if let Some(domain) = &intersection {
                    assert!(left.covers(domain) && right.covers(domain));
                }
                for probe in &probes {
                    assert_eq!(
                        intersection.as_ref().is_some_and(|d| d.contains(probe)),
                        left.contains(probe) && right.contains(probe)
                    );
                }
            }
        }
    }

    #[test]
    fn declared_domain_intersection_respects_selector_arity_limit() {
        let fixed = Selector::method("route", vec![SelectorSlot::Positional; 255].into_boxed_slice()).unwrap();
        let open = SelectorDomain::with_rest(fixed.clone(), true, true);
        let exact = SelectorDomain::exact(fixed.clone());
        assert!(exact.covers(&open));
        assert_eq!(open.intersection(&open), Some(exact.clone()));
        assert_eq!(open.restrict(&SelectorPattern::exact(&fixed)), SelectorDomainRestriction::Domain(exact));
        let labeled = SelectorDomain::with_rest(Selector::try_decode_exact("route(label)").unwrap(), true, true);
        assert!(!open.overlaps(&labeled));
        let mut malformed = fixed;
        malformed.slots = vec![SelectorSlot::Positional; 256].into_boxed_slice();
        assert!(!open.contains(&malformed));
        assert!(SelectorDomain::try_with_rest(malformed, true, true).is_err());
        assert!(SelectorDomain::try_with_rest(Selector::getter("route").unwrap(), true, false).is_err());
    }

    #[test]
    fn declared_domain_restriction_never_replaces_authority_with_pattern() {
        let selector = |text| Selector::try_decode_exact(text).unwrap();
        let domain = SelectorDomain::with_rest(selector("route(_,mode)"), true, true);
        let pattern = |text| SelectorPattern::try_decode_pattern(text).unwrap();
        assert_eq!(domain.restrict(&pattern("route(...)")), SelectorDomainRestriction::Domain(domain.clone()));
        let acquired = selector("route(_,_,mode,extra)");
        assert_eq!(
            domain.restrict(&SelectorPattern::exact(&acquired)),
            SelectorDomainRestriction::Domain(SelectorDomain::exact(acquired))
        );
        assert_eq!(domain.restrict(&pattern("route(_,format,...)")), SelectorDomainRestriction::Empty);
        assert_eq!(
            domain.restrict(&pattern("route(_,_,...)")),
            SelectorDomainRestriction::Domain(SelectorDomain::with_rest(selector("route(_,_,mode)"), true, true))
        );
        assert_eq!(
            domain.restrict(&pattern("route(_,mode,extra,...)")),
            SelectorDomainRestriction::Domain(SelectorDomain::with_rest(selector("route(_,mode,extra)"), false, true))
        );
        assert_eq!(domain.restrict(&pattern("route(...,extra)")), SelectorDomainRestriction::Unrepresentable);
    }

    #[test]
    fn symbolic_rest_domain_never_widens_an_unopened_lane() {
        let selector = |text| Selector::try_decode_exact(text).unwrap();
        let fixed = selector("route(_,mode)");
        let positional = SelectorDomain::with_rest(fixed.clone(), true, false);
        let labeled = SelectorDomain::with_rest(fixed, false, true);
        assert!(positional.contains(&selector("route(_,_,mode)")));
        assert!(!positional.contains(&selector("route(_,mode,extra)")));
        assert!(labeled.contains(&selector("route(_,mode,extra)")));
        assert!(!labeled.contains(&selector("route(_,_,mode)")));
    }
}

#[cfg(test)]
mod selector_scope_tests {
    use super::*;

    fn exact(text: &str) -> Selector {
        Selector::try_decode_exact(text).unwrap()
    }

    #[test]
    fn selector_scope_containment_is_lane_sensitive_and_monotonic() {
        let all = SelectorScope::new(vec![SelectorDomain::with_rest(exact("route(_,mode)"), true, true)]);
        let positional = SelectorScope::new(vec![SelectorDomain::with_rest(exact("route(_,_,mode)"), true, false)]);
        let one = SelectorScope::new(vec![SelectorDomain::exact(exact("route(_,_,mode)"))]);
        let other = SelectorScope::new(vec![SelectorDomain::exact(exact("route(_,mode,extra)"))]);
        assert!(all.covers(&positional));
        assert!(positional.covers(&one));
        assert!(!one.covers(&positional));
        assert!(!positional.covers(&other));
        assert!(one.covers(&SelectorScope::default()));
        assert!(!SelectorScope::default().covers(&one));
        assert!(!all.contains(&exact("route(_,other)")));
        assert_eq!(one.single_exact(), Some(&exact("route(_,_,mode)")));
    }

    #[test]
    fn selector_scope_rest_containment_respects_acquisition_pattern() {
        let domain = SelectorDomain::with_rest(exact("route(_,mode)"), true, false);
        let pattern = |text| SelectorPattern::try_decode_pattern(text).unwrap();
        assert!(domain.is_within_pattern(&pattern("route(_,...,mode)")));
        assert!(!domain.is_within_pattern(&SelectorPattern::exact(&exact("route(_,mode)"))));
        assert!(!domain.is_within_pattern(&pattern("route(_,_,...)")));
        let labeled = SelectorDomain::with_rest(exact("route(_,mode)"), false, true);
        assert!(!labeled.is_within_pattern(&pattern("route(_,...,mode)")));
        assert!(labeled.is_within_pattern(&pattern("route(_,mode,...)")));
    }
}
