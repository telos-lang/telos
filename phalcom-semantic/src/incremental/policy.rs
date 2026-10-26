//! Which query families persist incremental evidence, values, or neither.
//!
//! This classification is independent of canonical `.telosc` freeze
//! ([`crate::canonical_image::canonical_query_persistence`]): a query can
//! persist evidence for the next process without its typed value ever
//! becoming a canonical artifact root. That separation keeps one
//! artifact-ineligible query from poisoning the evidence of everything that
//! depends on it.

use crate::canonical_image::{CanonicalQueryPersistence, canonical_query_persistence};
use crate::db::QueryKind;

/// Cross-process persistence policy for one query family.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum IncrementalQueryPersistence {
    /// Evidence persists, and the typed value may be cached for reuse.
    ValueAndEvidence,
    /// Evidence persists so dependents can validate against it; the value is
    /// always recomputed or re-read from its source.
    EvidenceOnly,
    /// Nothing persists. Any query depending on it is also excluded, since
    /// another process could not validate that dependency.
    SessionOnly,
}

impl IncrementalQueryPersistence {
    /// Whether evidence of this family is written to the evidence graph.
    pub const fn persists_evidence(self) -> bool {
        matches!(self, Self::ValueAndEvidence | Self::EvidenceOnly)
    }
}

/// Initial ARTF003 S4 policy.
///
/// Every canonically eligible structural family keeps value and evidence.
/// Parsed modules and source structure/attachment persist evidence only.
/// Open-world bodies, proofs, and conformance dispatch stay session-only
/// until their evidence slices (S8, S9) define sound revalidation.
pub const fn incremental_query_persistence(kind: QueryKind) -> IncrementalQueryPersistence {
    match kind {
        QueryKind::ParsedModule | QueryKind::SourceStructure | QueryKind::SourceFormalAttachment => IncrementalQueryPersistence::EvidenceOnly,
        _ => match canonical_query_persistence(kind) {
            CanonicalQueryPersistence::EligibleStructural => IncrementalQueryPersistence::ValueAndEvidence,
            CanonicalQueryPersistence::OpenWorld | CanonicalQueryPersistence::Unsupported => IncrementalQueryPersistence::SessionOnly,
        },
    }
}
