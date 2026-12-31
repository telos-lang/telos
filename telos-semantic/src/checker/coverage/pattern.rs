//! Query-local coverage pattern arena for finite symbolic elimination.

use crate::identity::VariantId;
use crate::types::id::TypeId;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct CoveragePatternId(pub(crate) u32);

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CoveragePattern {
    Wildcard,
    Impossible,
    Blocked(crate::types::outcome::BlockReason),
    Bool(bool),
    Char(char),
    CharRange(super::intervals::CharInterval),
    Int(num_bigint::BigInt),
    IntRange(super::intervals::IntInterval),
    String(Box<str>),
    Symbol(Box<str>),
    Selector(telos_common::selector::Selector),
    SelectorPattern(telos_common::selector::SelectorPattern),
    TypePredicate {
        target: TypeId,
        inner: CoveragePatternId,
    },
    /// Runtime-selected membership predicate (`P is target` where `target: TestOf<B>`).
    /// Upper-bounded by `bound` for impossibility (`Subject & B == Never`) and prior-coverage
    /// redundancy, but never treated as covering `bound` or making a match exhaustive.
    BoundedTypePredicate {
        bound: TypeId,
        inner: CoveragePatternId,
    },

    Variant {
        candidates: Box<[VariantId]>,
        exact_cases: Box<[TypeId]>,
        fields: Box<[CoveragePatternId]>,
    },

    Or(Box<[CoveragePatternId]>),

    Tuple(Box<[(usize, CoveragePatternId)]>),
    /// Tuple pattern with a positional (`*`), labeled (`**`), or complete (`***`) rest.
    TupleOpen(Box<[(usize, CoveragePatternId)]>),
    /// Tuple pattern preserving ordered positional/labeled lanes when matching union-of-tuples subjects.
    TupleLabeled {
        positional: Box<[CoveragePatternId]>,
        labeled: Box<[(Box<str>, CoveragePatternId)]>,
        open: bool,
    },
    Product {
        ty: TypeId,
        fields: Box<[(usize, CoveragePatternId)]>,
    },

    List {
        prefix: Box<[CoveragePatternId]>,
        rest: Option<CoveragePatternId>,
    },

    Record {
        fields: Box<[(crate::field_key::FieldKey, CoveragePatternId)]>,
        rest: Option<Option<CoveragePatternId>>,
    },

    MapEmpty,
    MapAny,
    MapSubset {
        entries: Box<[CoveragePatternId]>,
    },

    #[allow(dead_code)]
    RecordPredicate,
    #[allow(dead_code)]
    MapPredicate,
}

#[derive(Clone, Debug)]
pub(crate) struct CoveragePatternArena {
    nodes: Vec<CoveragePattern>,
    wildcard: CoveragePatternId,
}

impl Default for CoveragePatternArena {
    fn default() -> Self {
        let mut nodes = Vec::with_capacity(16);
        nodes.push(CoveragePattern::Wildcard);
        Self {
            nodes,
            wildcard: CoveragePatternId(0),
        }
    }
}

impl CoveragePatternArena {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn wildcard(&self) -> CoveragePatternId {
        self.wildcard
    }

    pub(crate) fn alloc(&mut self, pat: CoveragePattern) -> CoveragePatternId {
        let id = CoveragePatternId(self.nodes.len() as u32);
        self.nodes.push(pat);
        id
    }

    pub(crate) fn get(&self, id: CoveragePatternId) -> &CoveragePattern {
        &self.nodes[id.0 as usize]
    }
}
