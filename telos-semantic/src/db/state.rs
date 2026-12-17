//! Query evaluation states, stored values, and outcomes.
//!
//! Ready is a stored representation, not necessarily current, typed, complete
//! or persistable. The database controls currentness and publication;
//! QueryOutcome is the provider's return/control-flow representation.
//!
//! Architecture: `docs/spec/arch/semantic/queries/query-publication.md`.

use crate::db::budget::BudgetReport;
use crate::db::key::{InputFingerprint, ProductFingerprint, QueryKey};
use crate::identity::SemanticRevision;
use crate::types::outcome::BlockReason;
use std::sync::Arc;

/// Byte-addressable or type-erased value stored for a computed query.
///
/// Typed publication uses a product-family tag here; the actual payload is
/// separately stored. These bytes do not serialize or authenticate it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueryValue {
    pub bytes: Arc<[u8]>,
}

impl QueryValue {
    pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Self {
        Self {
            bytes: Arc::from(bytes.as_ref()),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Recorded state of a local query. Immutable roots need not have a local row.
/// Ready alone does not establish currentness or typed-payload availability.
#[derive(Clone, Debug, PartialEq)]
pub enum QueryState {
    Vacant,
    /// Optional in-progress marker, not a universal provider stack protocol.
    Computing {
        revision: SemanticRevision,
        stack_index: u32,
    },
    /// Retained publication; current authority is established separately.
    Ready {
        /// Revision that computed and published the value.
        revision: SemanticRevision,
        /// Last successful validation; dirty revocation can supersede it.
        validated_revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        value: QueryValue,
    },
    BudgetExceeded {
        revision: SemanticRevision,
        report: BudgetReport,
    },
    Blocked {
        revision: SemanticRevision,
        reason: BlockReason,
    },
    Cancelled {
        revision: SemanticRevision,
    },
    Failed {
        revision: SemanticRevision,
        failure: String,
    },
}

impl QueryState {
    pub fn revision(&self) -> Option<SemanticRevision> {
        match self {
            Self::Vacant => None,
            Self::Computing { revision, .. }
            | Self::Ready { revision, .. }
            | Self::BudgetExceeded { revision, .. }
            | Self::Blocked { revision, .. }
            | Self::Cancelled { revision }
            | Self::Failed { revision, .. } => Some(*revision),
        }
    }

    /// Tests only the stored variant, not currentness or typed authority.
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready { .. })
    }

    /// Returns the newest semantic revision in which a ready query was validated.
    ///
    /// This is distinct from [`Self::revision`], which reports the revision that
    /// actually computed and published the stored product. Reusing an unchanged
    /// product advances validation without pretending that the product recomputed.
    pub fn validated_revision(&self) -> Option<SemanticRevision> {
        match self {
            Self::Ready { validated_revision, .. } => Some(*validated_revision),
            _ => None,
        }
    }

    /// Returns the direct input fingerprint recorded for a ready query.
    pub fn input_fingerprint(&self) -> Option<InputFingerprint> {
        match self {
            Self::Ready { input_fingerprint, .. } => Some(*input_fingerprint),
            _ => None,
        }
    }

    /// Returns the semantic product fingerprint recorded for a ready query.
    pub fn product_fingerprint(&self) -> Option<ProductFingerprint> {
        match self {
            Self::Ready { product_fingerprint, .. } => Some(*product_fingerprint),
            _ => None,
        }
    }

    pub fn as_ready_value(&self) -> Option<&QueryValue> {
        match self {
            Self::Ready { value, .. } => Some(value),
            _ => None,
        }
    }
}

/// Outcome of evaluating a query.
///
/// A propagated upstream outcome need not install a corresponding local state.
/// Ready(T) does not certify every nested semantic fact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueryOutcome<T> {
    Ready(T),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    Failed(String),
}

impl<T> QueryOutcome<T> {
    pub fn ready(val: T) -> Self {
        Self::Ready(val)
    }

    pub fn cancelled() -> Self {
        Self::Cancelled
    }

    pub fn budget_exceeded(report: BudgetReport) -> Self {
        Self::BudgetExceeded(report)
    }

    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready(_))
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }

    pub fn is_budget_exceeded(&self) -> bool {
        matches!(self, Self::BudgetExceeded(_))
    }
}

/// Error returned when a mutable semantic provider cannot certify the exact
/// observations it consumed or cannot publish to the requested target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LivePublicationError {
    StaleRevision {
        expected: SemanticRevision,
        actual: SemanticRevision,
    },
    StaleObservation {
        dependency: QueryKey,
        observed: ProductFingerprint,
        current: Option<ProductFingerprint>,
    },
    InvalidObservation {
        dependent: QueryKey,
        message: String,
    },
    ImmutableCanonical {
        key: QueryKey,
    },
}

impl std::fmt::Display for LivePublicationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StaleRevision { expected, actual } => {
                write!(formatter, "stale semantic publication revision: expected {expected:?}, attempted {actual:?}")
            }
            Self::StaleObservation { dependency, observed, current } => write!(
                formatter,
                "stale semantic observation for {dependency:?}: observed {observed:?}, current {current:?}"
            ),
            Self::InvalidObservation { dependent, message } => {
                write!(formatter, "invalid semantic observations for {dependent:?}: {message}")
            }
            Self::ImmutableCanonical { key } => {
                write!(formatter, "immutable canonical query {key:?} rejected mutable publication")
            }
        }
    }
}

impl std::error::Error for LivePublicationError {}

/// Error returned for a stale revision or an immutable canonical query identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublishError {
    stale: bool,
    immutable: bool,
    expected_revision: SemanticRevision,
    actual_revision: SemanticRevision,
}

impl PublishError {
    pub const fn stale(expected_revision: SemanticRevision, actual_revision: SemanticRevision) -> Self {
        Self {
            stale: true,
            immutable: false,
            expected_revision,
            actual_revision,
        }
    }

    pub const fn immutable(revision: SemanticRevision) -> Self {
        Self {
            stale: false,
            immutable: true,
            expected_revision: revision,
            actual_revision: revision,
        }
    }

    pub const fn is_immutable(self) -> bool {
        self.immutable
    }

    pub const fn is_stale(self) -> bool {
        self.stale
    }

    pub const fn expected_revision(self) -> SemanticRevision {
        self.expected_revision
    }

    pub const fn actual_revision(self) -> SemanticRevision {
        self.actual_revision
    }
}
