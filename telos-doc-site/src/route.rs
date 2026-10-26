//! URL assignment for pages (contract §6).

use crate::error::SiteError;
use crate::limits::{SiteLimits, check};
use crate::path::{SitePath, escape_dotted};
use crate::placement::PageKey;
use std::collections::{BTreeMap, BTreeSet};

/// Slug of a module path. The root module is `~root`, which no escaped name can equal.
fn module_slug(module: &[String]) -> String {
    if module.is_empty() { "~root".to_owned() } else { escape_dotted(module) }
}

fn base_name(key: &PageKey) -> (&'static str, String) {
    match key {
        PageKey::Module(module) => ("modules", module_slug(module)),
        PageKey::Declaration { module, path } => ("types", format!("{}.{}", module_slug(module), escape_dotted(path))),
    }
}

/// The assignment of a [`SitePath`] to every page.
///
/// Assignment depends only on the set of keys, never on the order they were
/// supplied in (`SITE-I4`). Paths that would collide on a case-insensitive file
/// system receive a `~~N` suffix in canonical key order.
#[derive(Debug)]
pub struct Router {
    paths: BTreeMap<PageKey, SitePath>,
}

impl Router {
    /// Routes every key.
    pub fn build(keys: &BTreeSet<PageKey>, limits: &SiteLimits) -> Result<Self, SiteError> {
        check("max_pages", keys.len() + 2, limits.max_pages)?;
        let mut taken: BTreeSet<String> = [
            "index.html",
            "diagnostics.html",
            "assets/site.css",
            "assets/site.js",
            "assets/nav.js",
            "assets/search-index.js",
            "assets/search.js",
        ]
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
        let mut paths = BTreeMap::new();
        for key in keys {
            let (directory, name) = base_name(key);
            let mut suffix = 0u32;
            let path = loop {
                let candidate = if suffix == 0 {
                    format!("{directory}/{name}.html")
                } else {
                    format!("{directory}/{name}~~{suffix}.html")
                };
                if taken.insert(candidate.to_ascii_lowercase()) {
                    break candidate;
                }
                suffix += 1;
            };
            paths.insert(key.clone(), SitePath::new(path, limits.max_path_bytes)?);
        }
        Ok(Self { paths })
    }

    /// The path of a routed key.
    ///
    /// # Panics
    /// Panics when `key` was not in the set given to [`Router::build`]; the
    /// generator builds that set from every key it will later look up.
    pub fn path(&self, key: &PageKey) -> &SitePath {
        self.paths.get(key).unwrap_or_else(|| panic!("page {key:?} was not routed"))
    }

    /// Every routed key with its path, in canonical key order.
    pub fn iter(&self) -> impl Iterator<Item = (&PageKey, &SitePath)> {
        self.paths.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decl(module: &[&str], path: &[&str]) -> PageKey {
        PageKey::Declaration {
            module: module.iter().map(|part| (*part).to_owned()).collect(),
            path: path.iter().map(|part| (*part).to_owned()).collect(),
        }
    }

    fn keys(items: Vec<PageKey>) -> BTreeSet<PageKey> {
        items.into_iter().collect()
    }

    #[test]
    fn routing_is_independent_of_insertion_order() {
        let items = vec![
            PageKey::Module(vec![]),
            PageKey::Module(vec!["a".into(), "b".into()]),
            decl(&["a"], &["T"]),
            decl(&["a"], &["t"]),
            decl(&[], &["+"]),
        ];
        let forward = Router::build(&keys(items.clone()), &SiteLimits::default()).unwrap();
        let mut reversed = items;
        reversed.reverse();
        let backward = Router::build(&keys(reversed), &SiteLimits::default()).unwrap();
        assert_eq!(forward.iter().collect::<Vec<_>>(), backward.iter().collect::<Vec<_>>());
    }

    #[test]
    fn case_fold_collisions_and_operator_names_stay_distinct() {
        let router = Router::build(
            &keys(vec![
                decl(&["a"], &["Foo"]),
                decl(&["a"], &["foo"]),
                decl(&["a"], &["+"]),
                decl(&["a"], &["~2B"]),
            ]),
            &SiteLimits::default(),
        )
        .unwrap();
        let all = router.iter().map(|(_, path)| path.as_str().to_ascii_lowercase()).collect::<BTreeSet<_>>();
        assert_eq!(all.len(), 4, "{all:?}");
        // The first key in canonical order keeps the plain name.
        assert_eq!(router.path(&decl(&["a"], &["Foo"])).as_str(), "types/a.Foo.html");
        assert_eq!(router.path(&decl(&["a"], &["foo"])).as_str(), "types/a.foo~~1.html");
        assert_eq!(router.path(&decl(&["a"], &["+"])).as_str(), "types/a.~2B.html");
    }

    #[test]
    fn root_module_slug_cannot_collide_with_a_real_module() {
        let router = Router::build(
            &keys(vec![PageKey::Module(vec![]), PageKey::Module(vec!["root".into()])]),
            &SiteLimits::default(),
        )
        .unwrap();
        assert_eq!(router.path(&PageKey::Module(vec![])).as_str(), "modules/~root.html");
        assert_eq!(router.path(&PageKey::Module(vec!["root".into()])).as_str(), "modules/root.html");
    }

    #[test]
    fn page_and_path_limits_trip() {
        let limits = SiteLimits {
            max_pages: 3,
            ..SiteLimits::default()
        };
        let error = Router::build(&keys(vec![PageKey::Module(vec!["a".into()]), PageKey::Module(vec!["b".into()])]), &limits).unwrap_err();
        assert_eq!(
            error,
            SiteError::LimitExceeded {
                limit: "max_pages",
                observed: 4,
                allowed: 3
            }
        );
        let limits = SiteLimits {
            max_path_bytes: 12,
            ..SiteLimits::default()
        };
        assert!(matches!(
            Router::build(&keys(vec![PageKey::Module(vec!["longname".into()])]), &limits),
            Err(SiteError::InvalidPath { .. })
        ));
    }
}
