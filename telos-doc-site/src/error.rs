//! Errors of site generation.

use crate::path::SitePath;

/// Why a site could not be generated.
#[derive(Debug, thiserror::Error, Eq, PartialEq)]
pub enum SiteError {
    /// A configured bound was exceeded; nothing was truncated.
    #[error("site limit `{limit}` exceeded: {observed} > {allowed}")]
    LimitExceeded {
        /// Name of the limit, as spelled in [`SiteLimits`](crate::SiteLimits).
        limit: &'static str,
        /// The observed quantity.
        observed: u64,
        /// The allowed quantity.
        allowed: u64,
    },
    /// A path was not a valid relative site path.
    #[error("invalid site path `{path}`: {reason}")]
    InvalidPath {
        /// The rejected path.
        path: String,
        /// Why it was rejected.
        reason: &'static str,
    },
    /// A page could not be rendered.
    #[error("cannot render `{page}`: {reason}")]
    Render {
        /// The page being rendered.
        page: SitePath,
        /// Why rendering failed.
        reason: String,
    },
}
