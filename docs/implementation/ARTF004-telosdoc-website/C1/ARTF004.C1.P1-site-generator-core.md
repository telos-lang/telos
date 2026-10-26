---
id: ARTF004.C1.P1
program: ARTF004
checkpoint: ARTF004.C1
kind: plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# ARTF004.C1.P1 — Site generator core

## Objective

`telos doc --format site --output DIR (artifact FILE | source …)` writes a
complete, offline, multi-page, deterministic, inert static documentation site
for one package, from `PRESENTATION` records alone.

Contract: [site-generation.md](../../../implementation-spec/telosdoc/site-generation.md).
Every task below cites the contract section it implements.

## Exit gate

All of:

1. the acceptance matrix (T8) is green;
2. legacy-format goldens are byte-identical to their T0 capture (SITE-I8);
3. the gate commands in [PROGRAM.md](../PROGRAM.md#verification-gates) pass (scoped: the workspace baseline is not clippy- or fmt-clean);
4. a site generated from the `DOCUMENTED_COUNTER` fixture and from a larger real package is viewed in the built-in browser with working relative navigation (served over local HTTP: the pane renders `file://` pages as static snapshots without their stylesheet; recorded in the walkthrough);
5. STATUS.md and CHECKPOINT.md state what is and is not verified.

Non-goals: sidebar tree, search, syntax highlighting, dependency
documentation, incremental or stale-file removal. Those are P2.

## Task order and dependencies

```text
T0 baseline ─→ T1 crate+labels ─→ T2 placement+routing ─┬→ T4 pages ─→ T6 CLI+writer ─→ T8 acceptance
                                                         │
                                  T3 markdown ──────────┤
                                  T5 links ─────────────┘
                                  T7 limits (alongside T4)
```

T3 and T5 are independent of T2 once T1 lands and may proceed in parallel
only if write sets are disjoint (they are: `markdown.rs`, `links.rs`).

---

## T0 — Baseline and legacy goldens

**Why.** SITE-I8 needs a "before" to compare with. T1 moves code the legacy
renderers depend on.

**Files.**

- `telos-cli/tests/doc_goldens.rs` (new)
- `telos-cli/tests/goldens/doc/counter.{txt,md,json,html}` (new)
- `docs/implementation/ARTF004-telosdoc-website/C1/ARTF004.C1.P1-baseline.md` (new)

**Steps.**

1. Build once, record wall time and results of `cargo test -p telos-doc -p telos-cli`. Record any pre-existing failure in the baseline file with its exact line; do not fix unrelated failures.
2. Reuse the `DOCUMENTED_COUNTER` fixture and `write_package` helper from `telos-cli/tests/driver.rs`. Extract them into `telos-cli/tests/common/mod.rs` only if copying is more than ~30 lines; otherwise duplicate with a comment.
3. Generate the four legacy renderings from **source** and from a compiled **artifact** (the source path carries retention `all`, the artifact path `public`; capture both).
4. Write them as goldens. Normalise only the `source` title line (it embeds a temp path for artifacts), via a documented replace in the test, never in the renderer.
5. The golden test fails on any byte difference and prints a unified diff.

**Done when.** Goldens pass on unmodified code. Commit before T1.

---

## T1 — Crate scaffold and label authority

Implements contract §3.

**Files.**

- `Cargo.toml` (workspace member `telos-doc-site`)
- `telos-doc-site/Cargo.toml`, `src/lib.rs`, `src/label.rs`, `src/error.rs`
- `telos-cli/Cargo.toml` (dependency), `telos-cli/src/doc.rs` (import labels)

**Steps.**

1. Create the crate. Edition 2024. Dependencies: `phalcom-compiler-artifact`, `phalcom-type-meta`, `thiserror` (workspace-pinned), `pulldown-cmark = { version = "0.13.4", default-features = false }`. Add `pulldown-cmark` to root `[workspace.dependencies]` per the pinning convention. Confirm it resolves offline from the local registry cache; if it does not, stop and report rather than vendoring.
2. `#![warn(missing_docs)]`, crate `//!` doc stating the layering and invariants.
3. Move `module_label`, `declaration_label`, `side_separator`, `domain_label`, `owner_label`, `reference_label` into `label.rs` as `pub` with `///` docs and unit tests for each owner variant. `owner_label` returns a `OwnerKind` enum (not `&'static str`) with `as_str()`; `telos-cli` keeps its string output through `as_str()`.
4. `telos-cli/src/doc.rs` imports from `telos-doc-site`. No renderer text changes.
5. Define `SiteError` (`thiserror`): `LimitExceeded { limit: &'static str, observed: u64, allowed: u64 }`, `InvalidPath { path: String, reason: &'static str }`, `Render { page: SitePath, reason: String }`.

**Gate.** T0 goldens still pass; `cargo test -p telos-doc-site -p telos-cli`.

**Done when.** No label function remains in `telos-cli` outside imports.

---

## T2 — Placement and routing

Implements contract §5 and §6.

**Files.** `telos-doc-site/src/{placement,route,path}.rs`.

**Types.**

```rust
pub struct SitePath(String);                  // validated, see contract §4
pub enum PageKey { Index, Module(ModuleKey), Declaration(DeclarationKey), Diagnostics }
pub struct Placement { pub page: PageKey, pub section: Section, pub anchor: Option<Anchor> }
pub enum Section { Header, Member(MemberGroup), Binding, Implementation }
pub fn place(owner: &PortableDocumentationOwnerV1) -> Placement;
pub struct Router { /* PageKey -> SitePath, collision-resolved */ }
```

**Steps.**

1. `SitePath::new` enforces: ASCII, `/`-separated, no empty/`.`/`..` segment, no leading `/`, ≤ `max_path_bytes`. Property test: `new(p)` succeeds ⇒ joining under a temp dir stays inside it.
2. `place` is an exhaustive `match` over every `PortableDocumentationOwnerV1` variant with no wildcard arm, so a new variant is a compile error. Table in contract §5 is the spec; each row is a unit test.
3. Escape function `~XX` (contract §6). Round-trip test: `unescape(escape(s)) == s` for arbitrary Unicode `s`.
4. `Router::build(pages: impl Iterator<Item = PageKey>)`: sort keys canonically, assign paths, resolve case-fold collisions with `~~N` in sorted order. Test: shuffled input yields identical routing (SITE-I4); `Foo` vs `foo` and `+`/`~2B` fixtures stay distinct.
5. Anchor uniqueness: duplicate anchors within a page get `-N` in owner order. Test with overloaded selectors that share a base name (`foo`, `foo(_)`, `foo(_,_)` encode arity in the signature symbol, so they should already differ; assert it).

**Done when.** Routing is a pure function of the set of owners.

---

## T3 — Inert Markdown renderer

Implements contract §7. Independent of T2.

**Files.** `telos-doc-site/src/markdown.rs`, `tests/markdown_hostile.rs`.

**Steps.**

1. `render_markdown(text: &str, ctx: &LinkContext) -> Rendered { html: String, links: Vec<LinkUse> }`.
2. Parser options: tables, strikethrough, task lists on; smart punctuation off (round-trip fidelity); a broken-link callback that claims `` [`X`] `` shortcut references and tags them with an internal destination marker for T5 to resolve. Any other broken reference renders as literal text.
3. Event mapping, one `match` with no wildcard on `Event`: `Html`/`InlineHtml` → escaped text; `Image` → `<span class="img-alt">alt</span>`; `Start(Heading)` level shift (contract §7); `CodeBlock` → class allowlist; `Link` → URL classification (`Allowed::{External, Fragment}` / `Denied`).
4. URL classification parses the scheme manually, case-insensitively, after stripping ASCII control characters and whitespace (defeats `java\tscript:`); percent-encoded scheme characters are not decoded before checking. Scheme-relative `//` is denied. Relative paths are denied too: authored docs have no base directory in a source-free site.
5. Escape `& < > " '` in all text and attribute values.
6. Hostile corpus test (table-driven, ≥ 40 cases): `<script>`, `<img onerror>`, `[x](javascript:…)`, `[x](JaVaScRiPt:…)`, tab/newline-split schemes, `data:text/html`, `vbscript:`, `file:`, entity-encoded schemes (`&#106;avascript:`), autolinks, reference-style links, HTML in link titles, backtick/fence info-string injection (`` ```"><script> ``), deeply nested lists and emphasis (depth limit → typed error, not stack overflow), very long single lines.
7. Property test: for arbitrary input, the output, parsed by a tiny tag scanner in the test, contains only tags from the allowlist (`p a code pre em strong ul ol li blockquote h3..h6 hr table thead tbody tr th td del span br input`) and only attributes from `href rel class title checked disabled type align`.

**Done when.** The corpus and property tests pass and the allowlist is the only place tags are named.

---

## T4 — Page model and HTML templates

Implements contract §9, §10.

**Files.** `telos-doc-site/src/{model,page,html,assets,generate}.rs`, `assets/site.css`.

**Steps.**

1. `model.rs`: `SiteModel::build(section, diagnostics, limits)` groups records by `Placement` into `ModulePage`, `DeclarationPage`, member lists. Synthesises module pages for modules that appear only as owners of declarations (contract §5). All collections are `BTreeMap`/sorted `Vec`; there is no `HashMap` or `HashSet` in the crate (a crate-local `telos-doc-site/clippy.toml` enforces SITE-I3 with `disallowed-types`; clippy uses the nearest file and does not merge, so it must repeat the root `msrv` and the root `DefaultHasher` entry).
2. `html.rs`: a small escaping `HtmlWriter` (`open(tag, attrs)`, `text`, `close`) so templates cannot emit unescaped text; `format!` of authored strings into HTML is forbidden by a test that greps the crate sources for `format!("<` patterns outside `html.rs`.
3. `page.rs`: one function per page kind (`index`, `module`, `declaration`, `diagnostics`) returning `String`. Shared `layout()` supplies doctype, `lang="en"`, charset, viewport, CSP meta (§10), title, header, relative-path stylesheet link, and footer showing retention and the generator name only (no version string that could vary run to run, no timestamp).
4. Relative links: every page computes `../` depth from its own `SitePath`. Test: every `href` and `src` in every generated page resolves, relative to that page, to a file in the output set or to an anchor that exists in the target page.
5. Directives render as a definition list grouped by kind, authored order inside a kind. `@param`/`@typeparam` names match signature labels where possible; unmatched names still render.
6. `assets/site.css` embedded with `include_str!`: system font stack, light and dark via `prefers-color-scheme`, readable measure, focus outlines, no `@import`, no `url(` to remote hosts. A test asserts the file contains no `http:`, `https:`, or `@import`.
7. `generate()` ties it together and applies `SiteLimits` (T7).

**Done when.** `generate()` on the counter fixture returns `index.html`, `modules/…`, `types/Counter…`, `diagnostics.html`, `assets/site.css`, and the file map is stable.

---

## T5 — Presentation-level link resolution

Implements contract §8. Independent of T2/T3 once `LinkContext` is agreed (a trait `Resolve` with `resolve(&self, from: &PortableDocumentationOwnerV1, reference: &RefSyntax) -> Resolution`).

**Files.** `telos-doc-site/src/links.rs`, `tests/links.rs`.

**Steps.**

1. Build an index of qualified labels → candidate owners from the section's records (`BTreeMap<String, Vec<OwnerId>>`) once per generation.
2. Parse the backticked text into `RefSyntax::{Lexical(path), Member{owner, side, selector}, RelativeMember{side, selector}}` using the same grammar as `telos-doc/src/reference.rs`. Reuse its parser if it is public and dependency-light; otherwise depend on `telos-doc` and call it. Do not write a second grammar.
3. `Resolution::{Resolved(Placement), Unresolved(Reason), Ambiguous(n)}`. Only `Resolved` produces an `href`; the other two produce `<code class="unresolved" title="…">` and a `SiteDiagnostic` (code `site.link.unresolved` / `site.link.ambiguous`).
4. Tests:
   - module-relative and fully qualified lexical links resolve;
   - `#`/`::` member forms resolve to the member anchor;
   - relative `#at(_)` uses the documented owner's enclosing declaration;
   - two declarations with the same simple name in different modules: bare `` [`Vector`] `` from a third module is Ambiguous, and neither is chosen;
   - a name that exists only as a parameter or private item under `public` retention is Unresolved;
   - overloads with different arity are not conflated.
5. Record in the walkthrough the limitation that resolution is exact-match over the section, and that artifact-resolved targets would remove it (consultation item for the Telosdoc owner).

**Done when.** No code path picks a first-of-many.

---

## T6 — CLI format and safe writer

Implements contract §12.

**Files.** `telos-cli/src/cli.rs`, `telos-cli/src/doc.rs`, `telos-cli/src/site_writer.rs` (new), `telos-cli/tests/doc_site.rs` (new).

**Steps.**

1. Add `DocFormat::Site`. In `--help`: "A multi-page static site; `--output` names the site directory". `--output` is **required** for `site` (usage error, exit class unchanged, message states why). `--check` with `site` still applies diagnostics gating and writes the site only when `--output` is given, matching the existing `--check` contract.
2. Plumb: build `SiteInput` from the `PresentationSectionV1` and `PackageDocDiagnostic`s the CLI already holds (`DocModel` keeps the section; extend `DocModel` rather than re-reading).
3. `site_writer::write(dir: &Path, files: &SiteFiles) -> Result<(), CliError>` per contract §12: ownership check, temp-file-then-rename, manifest last, `CliError::io` / `CliError::documentation` classes. Never follows a symlinked target directory component outside the given directory (use `symlink_metadata`; refuse if the final directory is a symlink).
4. Print `wrote N files to DIR` and nothing else on stdout. Generator diagnostics (unresolved links) print to stderr as `warning: …` lines and do not change exit status in P1.
5. Tests (`doc_site.rs`):
   - source path and artifact path both produce a site; `index.html` mentions the counter summary;
   - the site generated from source-then-compile-then-delete-source equals the site from the artifact for the same retention (compile with `--documentation all` to compare apples to apples);
   - foreign non-empty dir is refused and untouched (byte-compare a sentinel file);
   - owned dir is rewritten idempotently (second run changes no file bytes; mtimes may change);
   - `--output` missing for `site` is a usage error;
   - exit statuses: 0 success, 1 under `--check` with diagnostics, 4 for an artifact with no presentation section (unchanged).

**Done when.** The four legacy formats still match T0 goldens.

---

## T7 — Limits

Implements contract §11. Alongside T4.

**Steps.**

1. `SiteLimits::default()` as in the contract; `SiteOptions` carries them so tests can shrink them.
2. Check page count after routing, per-page bytes after render, running total after each page, path length at `SitePath::new`, anchor length at anchor creation. Typed `SiteError::LimitExceeded` naming the limit.
3. Tests with shrunken limits trip each of the five, and assert the error names the right limit and that no partial `SiteFiles` is returned.

---

## T8 — Acceptance and closure

**Steps.**

1. Acceptance tests listed in contract §13, each mapped to an invariant in a table at the top of `telos-doc-site/tests/acceptance.rs`.
2. Determinism soak: generate 20× with records shuffled by a seeded RNG; assert one distinct file map.
3. Scale probe, recorded not gated: generate a synthetic 5,000-record section; record wall time and peak output size in the walkthrough. If it exceeds 2 s on the machine, record it as a P2 input; do not optimise in P1.
4. Real-corpus smoke: run `telos doc --format site` over `packages/telogue` or another documented package from `packages/` with the standard Universe (use the same flags the driver tests use); record page count and any `site.link.*` diagnostics.
5. Browser verification: open the generated counter site and the real-corpus site from `file://` in the built-in browser; check navigation index → module → declaration → member anchor → back, light and dark (`colorScheme` emulation), and a 375px viewport. Record what was and was not checked. Do not claim visual quality beyond what was viewed.
6. Write `ARTF004.C1.P1-walkthrough.md`: what shipped, commands run with results, limitations (exact-match links, no stale removal, no search), open items for the owner.
7. Update PROGRAM.md, STATUS.md, CHECKPOINT.md, `docs/implementation/INDEX.md`; flip P1 to `COMPLETE / IMPLEMENTED / FOCUSED_TESTED` only if every exit-gate item holds, otherwise record the exact gap.
8. Commit in green checkpoints: T0, T1, T2+T7, T3, T5, T4, T6, T8 docs. Never commit a non-compiling tree. Stage narrow paths only.

---

## Risks

| Risk | Mitigation |
|---|---|
| `pulldown-cmark` not resolvable offline | T1 step 1 checks first; stop and report |
| Moving labels perturbs legacy output | T0 goldens before T1; T1 gate re-runs them |
| Exact-match links resolve little because refs are authored text | Accepted limitation, measured in T8.4; schema-level fix is a Telosdoc consultation |
| File-system case folding differs per host | Collision rule is host-independent (always case-folds) |
| Hostile Markdown surface is large | Allowlist-only emitter, property test, no pass-through path |
| CSS taste | Minimal system styling; no design claims beyond what T8.5 viewed |
| `telos-cli` driver tests are slow (baseline: 5 tests, 148 s, each compiles the Universe; measured on a loaded shared box, load ≈ 15, so timing is indicative only) | Keep nearly all site tests in `telos-doc-site` over synthetic `PresentationSectionV1` values (milliseconds). `telos-cli` gets one end-to-end site test per source and artifact path, sharing one built package through a `OnceLock`. T0 goldens reuse the same build. |
