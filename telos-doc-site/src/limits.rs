//! Bounds on generated sites (`SITE-I10`).

use crate::error::SiteError;

/// Hard bounds on a generated site. Exceeding one is a typed error; nothing is truncated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SiteLimits {
    /// Maximum number of HTML pages.
    pub max_pages: usize,
    /// Maximum size of one rendered page, in bytes.
    pub max_page_bytes: usize,
    /// Maximum size of all generated files together, in bytes.
    pub max_total_bytes: usize,
    /// Maximum length of one site path, in bytes.
    pub max_path_bytes: usize,
    /// Maximum length of one in-page anchor, in bytes.
    pub max_anchor_bytes: usize,
    /// Maximum number of modules listed in each page's no-script sidebar.
    ///
    /// The full tree lives in `assets/nav.js`; this bounds the per-page copy so
    /// page weight does not grow with the module count. It truncates a
    /// navigation aid, never documentation, so it is a cap and not an error.
    pub max_fallback_modules: usize,
    /// Maximum number of entries in the search index: one per page and per anchored member.
    pub max_search_entries: usize,
    /// Maximum length of one search-result summary, in bytes, ellipsis included.
    ///
    /// Longer summaries are shortened rather than rejected: a summary is a hint, not documentation.
    pub max_search_summary_bytes: usize,
}

impl Default for SiteLimits {
    fn default() -> Self {
        Self {
            max_pages: 20_000,
            max_page_bytes: 4 << 20,
            max_total_bytes: 256 << 20,
            max_path_bytes: 200,
            max_anchor_bytes: 120,
            max_fallback_modules: 10,
            max_search_entries: 50_000,
            max_search_summary_bytes: 240,
        }
    }
}

/// Fails with [`SiteError::LimitExceeded`] when `observed > allowed`.
pub(crate) fn check(limit: &'static str, observed: usize, allowed: usize) -> Result<(), SiteError> {
    if observed > allowed {
        Err(SiteError::LimitExceeded {
            limit,
            observed: observed as u64,
            allowed: allowed as u64,
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_names_the_limit() {
        assert_eq!(check("max_pages", 3, 3), Ok(()));
        assert_eq!(
            check("max_pages", 4, 3),
            Err(SiteError::LimitExceeded {
                limit: "max_pages",
                observed: 4,
                allowed: 3
            })
        );
    }
}
