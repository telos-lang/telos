//! Navigation data (contract §9.1): the sidebar tree, its no-script fallback, and neighbour links.
//!
//! Every URL is produced by [`href`] from the [`Router`]; nothing here builds a
//! path (`SITE-I4`). The tree is shipped once as `assets/nav.js` and drawn by the
//! fixed loader `assets/site.js`, so adding a record changes one data file and the
//! affected pages instead of every page's markup.

use crate::label::OwnerKind;
use crate::links::{Target, href};
use crate::path::SitePath;
use crate::placement::PageKey;
use crate::route::Router;
use std::collections::BTreeMap;

/// Schema version of the data in `assets/nav.js`.
pub(crate) const NAV_SCHEMA: u32 = 1;

/// The declarations next to a declaration page, in canonical order within its module.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Neighbors {
    pub previous: Option<PageKey>,
    pub next: Option<PageKey>,
}

#[derive(Debug)]
struct NavModule {
    path: Vec<String>,
    declarations: Vec<Vec<String>>,
}

/// The navigation structure of one site.
#[derive(Debug)]
pub(crate) struct Nav {
    modules: Vec<NavModule>,
    neighbors: BTreeMap<PageKey, Neighbors>,
    fallback_limit: usize,
}

/// The modules a page's no-script sidebar lists.
#[derive(Debug)]
pub(crate) struct Fallback<'a> {
    /// Module paths in canonical order.
    pub shown: Vec<&'a [String]>,
    /// Number of modules in the whole site.
    pub total: usize,
}

impl Nav {
    /// Builds the structure from the routed page keys.
    ///
    /// Every declaration's module must also be a key: [`SiteModel`](crate::model::SiteModel)
    /// synthesises module pages, so navigation is total. The result depends only on
    /// the set of keys, never on their order (`SITE-I4`).
    pub fn build<'k>(keys: impl IntoIterator<Item = &'k PageKey>, fallback_limit: usize) -> Self {
        let mut by_module: BTreeMap<Vec<String>, Vec<Vec<String>>> = BTreeMap::new();
        for key in keys {
            match key {
                PageKey::Module(module) => {
                    by_module.entry(module.clone()).or_default();
                }
                PageKey::Declaration { module, path } => by_module.entry(module.clone()).or_default().push(path.clone()),
            }
        }
        let mut neighbors = BTreeMap::new();
        let mut modules = Vec::with_capacity(by_module.len());
        for (module, mut declarations) in by_module {
            declarations.sort();
            let key = |path: &Vec<String>| PageKey::Declaration {
                module: module.clone(),
                path: path.clone(),
            };
            for (position, path) in declarations.iter().enumerate() {
                neighbors.insert(
                    key(path),
                    Neighbors {
                        previous: position.checked_sub(1).map(|before| key(&declarations[before])),
                        next: declarations.get(position + 1).map(key),
                    },
                );
            }
            modules.push(NavModule { path: module, declarations });
        }
        Self {
            modules,
            neighbors,
            fallback_limit,
        }
    }

    /// The previous and next declaration of `key` within its module; empty for non-declarations.
    pub fn neighbors(&self, key: &PageKey) -> Neighbors {
        self.neighbors.get(key).cloned().unwrap_or_default()
    }

    /// The modules listed without script: the first `max_fallback_modules` in canonical
    /// order, plus the page's own module when it falls outside that prefix.
    pub fn fallback(&self, current: Option<&[String]>) -> Fallback<'_> {
        let mut shown: Vec<&[String]> = self.modules.iter().take(self.fallback_limit).map(|module| module.path.as_slice()).collect();
        if let Some(current) = current
            && !shown.contains(&current)
            && let Ok(position) = self.modules.binary_search_by(|module| module.path.as_slice().cmp(current))
        {
            shown.push(self.modules[position].path.as_slice());
        }
        Fallback {
            shown,
            total: self.modules.len(),
        }
    }

    /// The contents of `assets/nav.js`: the tree as JSON assigned to `window.TELOSDOC_NAV`.
    ///
    /// JSON-in-script rather than a fetched file so the tree also loads from `file://`.
    /// Hrefs are relative to the site root; the loader prefixes each page's root prefix.
    /// The output is pure ASCII, so the file decodes identically under any page encoding.
    pub fn script(&self, router: &Router, root: &SitePath) -> String {
        let url = |page: PageKey, kind: OwnerKind| href(router, root, &Target { page, anchor: None, kind });
        let mut out = format!("window.TELOSDOC_NAV={{\"schema\":{NAV_SCHEMA},\"modules\":[");
        for (position, module) in self.modules.iter().enumerate() {
            if position > 0 {
                out.push(',');
            }
            out.push_str("{\"path\":");
            push_json_path(&mut out, &module.path);
            out.push_str(",\"href\":");
            push_json_string(&mut out, &url(PageKey::Module(module.path.clone()), OwnerKind::Module));
            out.push_str(",\"declarations\":[");
            for (index, path) in module.declarations.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str("{\"path\":");
                push_json_path(&mut out, path);
                out.push_str(",\"href\":");
                let page = PageKey::Declaration {
                    module: module.path.clone(),
                    path: path.clone(),
                };
                push_json_string(&mut out, &url(page, OwnerKind::Declaration));
                out.push('}');
            }
            out.push_str("]}");
        }
        out.push_str("]};\n");
        out
    }
}

fn push_json_path(out: &mut String, path: &[String]) {
    out.push('[');
    for (position, part) in path.iter().enumerate() {
        if position > 0 {
            out.push(',');
        }
        push_json_string(out, part);
    }
    out.push(']');
}

/// Appends `text` as a JSON string literal that is pure ASCII and safe inside a script.
///
/// Everything outside printable ASCII, and `< > & '`, becomes a `\uXXXX` escape, so
/// no authored name can end a script element or change how the file decodes.
fn push_json_string(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ' '..='~' if !matches!(character, '<' | '>' | '&' | '\'') => out.push(character),
            other => {
                let mut units = [0u16; 2];
                for unit in other.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::SiteLimits;
    use std::collections::BTreeSet;

    fn module(parts: &[&str]) -> PageKey {
        PageKey::Module(parts.iter().map(|part| (*part).to_owned()).collect())
    }

    fn decl(module: &[&str], path: &[&str]) -> PageKey {
        PageKey::Declaration {
            module: module.iter().map(|part| (*part).to_owned()).collect(),
            path: path.iter().map(|part| (*part).to_owned()).collect(),
        }
    }

    fn keys() -> Vec<PageKey> {
        vec![
            module(&[]),
            module(&["a"]),
            module(&["b", "c"]),
            decl(&["a"], &["Zed"]),
            decl(&["a"], &["Alpha"]),
            decl(&["a"], &["Mid"]),
            decl(&["b", "c"], &["Only"]),
        ]
    }

    #[test]
    fn json_strings_are_ascii_and_script_safe() {
        let mut out = String::new();
        push_json_string(&mut out, "a\"b\\c</script>&'é日\u{1F600}\n");
        assert!(out.is_ascii());
        assert!(!out.contains('<') && !out.contains('>') && !out.contains('&') && !out.contains('\''));
        assert_eq!(out, "\"a\\\"b\\\\c\\u003c/script\\u003e\\u0026\\u0027\\u00e9\\u65e5\\ud83d\\ude00\\u000a\"");
    }

    #[test]
    fn neighbours_follow_canonical_order_within_a_module() {
        let nav = Nav::build(&keys(), 25);
        assert_eq!(
            nav.neighbors(&decl(&["a"], &["Alpha"])),
            Neighbors {
                previous: None,
                next: Some(decl(&["a"], &["Mid"]))
            }
        );
        assert_eq!(
            nav.neighbors(&decl(&["a"], &["Mid"])),
            Neighbors {
                previous: Some(decl(&["a"], &["Alpha"])),
                next: Some(decl(&["a"], &["Zed"]))
            }
        );
        assert_eq!(nav.neighbors(&decl(&["a"], &["Zed"])).next, None);
        assert_eq!(nav.neighbors(&decl(&["b", "c"], &["Only"])), Neighbors::default());
        assert_eq!(nav.neighbors(&module(&["a"])), Neighbors::default());
    }

    #[test]
    fn structure_is_independent_of_key_order() {
        let forward = keys();
        let mut backward = forward.clone();
        backward.reverse();
        let router = |items: &[PageKey]| Router::build(&items.iter().cloned().collect::<BTreeSet<_>>(), &SiteLimits::default()).unwrap();
        let root = SitePath::new("index.html", 200).unwrap();
        assert_eq!(
            Nav::build(&forward, 25).script(&router(&forward), &root),
            Nav::build(&backward, 25).script(&router(&backward), &root)
        );
    }

    #[test]
    fn fallback_is_capped_but_always_includes_the_current_module() {
        let nav = Nav::build(&keys(), 2);
        let plain = nav.fallback(None);
        assert_eq!((plain.shown.len(), plain.total), (2, 3));
        let current = ["b".to_owned(), "c".to_owned()];
        let with_current = nav.fallback(Some(&current));
        assert_eq!(with_current.shown.len(), 3);
        assert!(with_current.shown.contains(&current.as_slice()));
        let inside = ["a".to_owned()];
        assert_eq!(nav.fallback(Some(&inside)).shown.len(), 2, "a module already shown is not repeated");
    }

    #[test]
    fn script_hrefs_are_the_routers_paths() {
        let items = keys();
        let router = Router::build(&items.iter().cloned().collect::<BTreeSet<_>>(), &SiteLimits::default()).unwrap();
        let script = Nav::build(&items, 25).script(&router, &SitePath::new("index.html", 200).unwrap());
        assert!(script.starts_with("window.TELOSDOC_NAV={\"schema\":1,\"modules\":["));
        for (_, path) in router.iter() {
            assert!(script.contains(&format!("\"href\":\"{path}\"")), "{path} missing from {script}");
        }
    }
}
