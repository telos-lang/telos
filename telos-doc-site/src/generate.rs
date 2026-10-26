//! The generator entry point (contract §4).

use crate::compose::{Cross, CrossDep, Dependency};
use crate::error::SiteError;
use crate::limits::{SiteLimits, check};
use crate::links::LinkIndex;
use crate::model::SiteModel;
use crate::nav::Nav;
use crate::page::{PageCtx, render_declaration, render_diagnostics, render_index, render_module};
use crate::path::SitePath;
use crate::placement::PageKey;
use crate::route::Router;
use crate::search;
use phalcom_compiler_artifact::presentation::PresentationSectionV1;
use std::collections::{BTreeMap, BTreeSet};

/// The stylesheet, written verbatim to `assets/site.css`.
const STYLESHEET: &str = include_str!("../assets/site.css");

/// The sidebar loader, written verbatim to `assets/site.js`.
const LOADER: &str = include_str!("../assets/site.js");

/// The search box, written verbatim to `assets/search.js`.
const SEARCH: &str = include_str!("../assets/search.js");

/// Name and version shown in titles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageLabel {
    /// Package name.
    pub name: String,
    /// Package version.
    pub version: String,
}

/// A documentation diagnostic the compiler reported, shown on the diagnostics page.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CompilerDiagnostic {
    /// Dot-separated module path within the package.
    pub module: String,
    /// One-based source line.
    pub line: u32,
    /// One-based source column.
    pub column: u32,
    /// Stable diagnostic code, for example `telosdoc.dangling`.
    pub code: String,
    /// Lower-case severity.
    pub severity: String,
    /// Human-readable message.
    pub message: String,
}

/// A problem the generator found in the site itself, for example an unresolved link.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SiteDiagnostic {
    /// Stable code: `site.link.unresolved`, `site.link.ambiguous`, `site.markdown.too_deep`.
    pub code: &'static str,
    /// Qualified label of the documented owner the problem is in.
    pub owner: String,
    /// What went wrong.
    pub message: String,
}

/// Everything a site is generated from.
#[derive(Debug)]
pub struct SiteInput<'a> {
    /// Title data.
    pub package: PackageLabel,
    /// The decoded `PRESENTATION` section.
    pub section: &'a PresentationSectionV1,
    /// The compiler's documentation diagnostics; empty for artifact input.
    pub diagnostics: &'a [CompilerDiagnostic],
    /// Bounds on the result.
    pub limits: SiteLimits,
}

/// A generated site held in memory.
#[derive(Debug)]
pub struct SiteFiles {
    /// Every file, by relative path, in canonical order.
    pub files: BTreeMap<SitePath, Vec<u8>>,
    /// Problems found while generating, sorted and de-duplicated.
    pub diagnostics: Vec<SiteDiagnostic>,
}

struct Output {
    files: BTreeMap<SitePath, Vec<u8>>,
    total: usize,
    limits: SiteLimits,
}

impl Output {
    fn insert(&mut self, path: SitePath, body: Vec<u8>) -> Result<(), SiteError> {
        check("max_page_bytes", body.len(), self.limits.max_page_bytes)?;
        self.total += body.len();
        check("max_total_bytes", self.total, self.limits.max_total_bytes)?;
        self.files.insert(path, body);
        Ok(())
    }
}

/// Generates the site for `input`.
///
/// Pure and deterministic: the same input yields the same files, byte for byte
/// (`SITE-I3`), and nothing is read from or written to the environment.
pub fn generate(input: &SiteInput<'_>) -> Result<SiteFiles, SiteError> {
    generate_composed(input, &[])
}

/// Generates the site for `input` with each of `dependencies` as a subtree under `deps/<name>-<version>/`.
///
/// A dependency subtree is exactly the site `generate` would produce for it alone, rooted lower
/// (contract §11); its bytes count toward the same `max_total_bytes`. Two dependencies with the same
/// name and version are an error.
pub fn generate_composed(input: &SiteInput<'_>, dependencies: &[Dependency<'_>]) -> Result<SiteFiles, SiteError> {
    let limits = input.limits;
    let mut cross = Cross::default();
    let mut subtrees = Vec::new();
    let mut seen = BTreeSet::new();
    for dependency in dependencies {
        let directory = dependency.directory();
        if !seen.insert(directory.to_ascii_lowercase()) {
            return Err(SiteError::Render {
                page: SitePath::new("index.html", limits.max_path_bytes)?,
                reason: format!("two dependencies named {} {}", dependency.package.name, dependency.package.version),
            });
        }
        let Some(section) = dependency.section else { continue };
        let model = SiteModel::build(&section.records, &limits)?;
        let keys: BTreeSet<PageKey> = model.pages.keys().cloned().collect();
        cross.deps.push(CrossDep {
            namespace: dependency.namespace.clone(),
            directory: directory.clone(),
            index: LinkIndex::build(section.records.iter().map(|record| &record.owner)),
            router: Router::build(&keys, &limits)?,
        });
        let site = generate(&SiteInput {
            package: dependency.package.clone(),
            section,
            diagnostics: &[],
            limits,
        })?;
        subtrees.push((directory, dependency.package.name.clone(), site));
    }
    let cross = &cross;
    let model = SiteModel::build(&input.section.records, &limits)?;
    let keys: BTreeSet<PageKey> = model.pages.keys().cloned().collect();
    let router = Router::build(&keys, &limits)?;
    let index = LinkIndex::build(input.section.records.iter().map(|record| &record.owner));
    let nav = Nav::build(&keys, limits.max_fallback_modules);
    let mut diagnostics = Vec::new();
    let mut output = Output {
        files: BTreeMap::new(),
        total: 0,
        limits,
    };
    let package = &input.package;
    let retention = input.section.retention;

    for (key, path) in router.iter() {
        let mut ctx = PageCtx {
            router: &router,
            index: &index,
            nav: &nav,
            from: path,
            cross,
            diagnostics: &mut diagnostics,
        };
        let html = match key {
            PageKey::Module(module) => render_module(package, retention, module, &model.pages, &mut ctx),
            PageKey::Declaration { .. } => render_declaration(package, retention, key, &model.pages, &mut ctx),
        };
        output.insert(path.clone(), html.into_bytes())?;
    }

    diagnostics.sort();
    diagnostics.dedup();
    let mut compiler = input.diagnostics.to_vec();
    compiler.sort();
    compiler.dedup();

    let index_path = SitePath::new("index.html", limits.max_path_bytes)?;
    let overview = {
        let ctx = PageCtx {
            router: &router,
            index: &index,
            nav: &nav,
            from: &index_path,
            cross,
            diagnostics: &mut Vec::new(),
        };
        render_index(
            package,
            retention,
            &input.section.coverage,
            &model.pages,
            &ctx,
            compiler.len() + diagnostics.len(),
            &dependencies
                .iter()
                .map(|dependency| (dependency.package.clone(), dependency.directory(), dependency.section.is_some()))
                .collect::<Vec<_>>(),
        )
    };
    output.insert(index_path, overview.into_bytes())?;

    let diagnostics_path = SitePath::new("diagnostics.html", limits.max_path_bytes)?;
    let report = {
        let mut ctx = PageCtx {
            router: &router,
            index: &index,
            nav: &nav,
            from: &diagnostics_path,
            cross,
            diagnostics: &mut Vec::new(),
        };
        render_diagnostics(package, retention, &compiler, &diagnostics, &mut ctx)
    };
    output.insert(diagnostics_path, report.into_bytes())?;
    output.insert(SitePath::new("assets/site.css", limits.max_path_bytes)?, STYLESHEET.as_bytes().to_vec())?;
    output.insert(SitePath::new("assets/site.js", limits.max_path_bytes)?, LOADER.as_bytes().to_vec())?;
    output.insert(SitePath::new("assets/search.js", limits.max_path_bytes)?, SEARCH.as_bytes().to_vec())?;
    let root = SitePath::new("index.html", limits.max_path_bytes)?;
    output.insert(SitePath::new("assets/nav.js", limits.max_path_bytes)?, nav.script(&router, &root).into_bytes())?;
    output.insert(
        SitePath::new("assets/search-index.js", limits.max_path_bytes)?,
        search::script(&model.pages, &router, &root, &limits)?.into_bytes(),
    )?;

    for (directory, name, site) in subtrees {
        for (path, body) in site.files {
            output.insert(SitePath::new(format!("{directory}/{path}"), limits.max_path_bytes)?, body)?;
        }
        diagnostics.extend(site.diagnostics.into_iter().map(|mut diagnostic| {
            diagnostic.owner = format!("{name}: {}", diagnostic.owner);
            diagnostic
        }));
    }
    diagnostics.sort();

    Ok(SiteFiles {
        files: output.files,
        diagnostics,
    })
}
