# Telosdoc Static Site Generation

**Status:** Proposed implementation contract  
**Program:** [ARTF004](../../implementation/ARTF004-telosdoc-website/PROGRAM.md)  
**Baseline:** `main` at `d28420746`

This document defines the multi-page static documentation website that
`telos doc --format site` produces from a Telosdoc `DocumentationIndex`
projection (`PRESENTATION` V1). It refines [cli-and-tooling.md](cli-and-tooling.md)
§7 (HTML generation), which today is satisfied only by a single-page
`--format html` rendering.

The site is a **presentation consumer**. It has no semantic authority
(`TLD-I1`), adds no `QueryKind` (`TLD-I3`), and works source-free from a
compiled artifact (`TLD-I8`).

---

## 1. Scope

In scope:

```text
one self-contained static site per documented package
module pages, declaration pages, member sections
index page, coverage summary, diagnostics page
inert Markdown rendering
presentation-level link resolution
deterministic file set and URL scheme
safe output-directory writing
```

Out of scope for ARTF004.C1:

```text
hosted publication, registries, or a docs service
executable doctests or "run" buttons
runtime reflection documentation
inherited/effective documentation
versioned multi-release hubs
```

---

## 2. Site invariants

```text
SITE-I1   renders only from decoded PRESENTATION records; never reparses source,
          never reads source files, never emits machine-local paths
SITE-I2   inert output: authored raw HTML is escaped; only allowlisted URL
          schemes become hrefs; no authored content becomes script, style,
          event handler, or form
SITE-I3   deterministic: identical records produce byte-identical files, in a
          canonical order, with no timestamps, hash-map ordering, or host data
SITE-I4   stable URLs derive from portable owner identity, never from record
          ordinal or traversal order
SITE-I5   pure core: the generator returns an in-memory file set and performs
          no I/O; only the CLI writes
SITE-I6   safe writes: every output path is validated relative, the target
          directory is created or recognised before any file is written, and
          files the generator did not create are never overwritten or deleted
SITE-I7   unresolved or ambiguous links degrade to inert code plus a site
          diagnostic; the generator never emits a dangling href and never
          resolves by global first-match
SITE-I8   existing `human`, `markdown`, `json`, and `html` outputs are
          unchanged byte for byte
SITE-I9   offline: no network fetch at generation or view time; no external
          fonts, scripts, or images
SITE-I10  bounded: page count, page size, and total size obey explicit limits
          and fail with a typed error, not truncation
```

---

## 3. Crate and layering

New workspace crate:

```text
telos-doc-site
```

```text
phalcom-compiler-artifact  (PresentationSectionV1, portable owners)
phalcom-type-meta          (Stable*Ref identities)
        ↓
telos-doc-site             (pure: records -> SiteFiles)
        ↓
telos-cli                  (telos doc --format site: read, call, write)
```

`telos-doc-site` must not depend on `phalcom-core`, `phalcom-semantic`, or
`telos-cli`. The labelling helpers that `telos-cli/src/doc.rs` owns today
(`module_label`, `declaration_label`, `owner_label`, `reference_label`) move to
`telos-doc-site` and `telos-cli` imports them, so there is one label
authority.

External dependency: `pulldown-cmark` (default features off) for Markdown
events. The crate converts events to HTML itself; it does not use
pulldown-cmark's HTML writer, so escaping and link rewriting stay local.

---

## 4. Core interface

```rust
pub struct SiteInput<'a> {
    pub package: PackageLabel,                   // name + version for titles
    pub section: &'a PresentationSectionV1,
    pub diagnostics: &'a [CompilerDiagnostic],   // the compiler's doc diagnostics
    pub limits: SiteLimits,
}

pub struct SiteFiles {
    pub files: BTreeMap<SitePath, Vec<u8>>,      // never includes the marker
    pub diagnostics: Vec<SiteDiagnostic>,        // sorted, de-duplicated
}

pub fn generate(input: &SiteInput<'_>) -> Result<SiteFiles, SiteError>;
```

`SitePath` is a validated relative path newtype (forward slashes, no `.`/`..`
segments, no empty segment, no leading `/`, ASCII only, bounded length).
Constructing an invalid one is impossible outside the crate.

`SiteDiagnostic` is generator output about the site (unresolved link,
placement fallback, size limit near miss). It is distinct from the compiler's
documentation diagnostics, which the site displays but does not own.

---

## 5. Placement

Every portable owner maps to exactly one `Placement`:

| Owner | Page | Section |
|---|---|---|
| `Module` | module page | page header |
| `Declaration` | declaration page of that declaration | page header |
| `StaticDomainDeclaration`, `StaticCase` | declaration page of the nominal owner, or of the associated owner | member (static) |
| `VariantFamily` | declaration page of its owner | member (variants) |
| `Callable` on `Declaration` owner | that declaration's page | member (class or instance side) |
| `Callable` on `Variant` owner | the variant's declaration page | member (variants), after its variant |
| `Callable` on `Conformance` owner | module page of the implementing module | implementations |
| `Field`, `DataComponent`, `AssociatedType`, `TypeMember` | owning declaration page | member |
| `Variant`, `VariantField` | owning declaration page | member (variants) |
| `Binding`, `ModuleBinding` | module page | bindings |

Only `Module` and `Declaration` records are page headers: a declaration page
has exactly one header, so owners that merely belong to a declaration are
members.

A record whose owner module has no `Module` record still gets a module page
(synthesised, empty header) so navigation is total. Placement is a pure
function of the owner; it never consults other records.

### 5.1 Member anchors

```text
anchor = <escaped part>(.<escaped part>)*      e.g. callable.instance.value
                                                    callable.class.call~28_~29
                                                    variant.Some.callable.instance.map~28_~29
```

Parts are the owner's kind tag, side, and name/selector; indexes are
zero-padded to ten digits so that anchors sort numerically. Because `.` is
escaped inside a part, `.` is an unambiguous separator and anchors are
injective in the owner. Anchor order is also display order inside a group.

Anchors are derived from the owner, are unique within a page, and use the
same escape function as file names (§6).

---

## 6. URLs and file names

Layout:

```text
index.html
modules/<module-slug>.html
types/<declaration-slug>.html
diagnostics.html
assets/site.css
.telosdoc-site
```

Slugs:

- module slug: dot-joined escaped module path; the root module is `~root`, which no escaped name can equal (an escape is always `~` plus two hex digits);
- declaration slug: `<module-slug>.<dot-joined declaration path>`.

Escape: bytes outside `[A-Za-z0-9_-]` become `~XX` (uppercase hex of each
UTF-8 byte), **including `.`**, so the `.` that joins components never collides
with a dot inside one. Operator selectors such as `+` and `[]` therefore have a
reversible, filesystem-safe form (`~2B`).

Collision rule: file paths are compared case-folded. When two distinct
identities fold to the same path (macOS and Windows file systems), the
identity that sorts first in canonical owner order keeps the path and each
later one receives `~~N` (N starting at 1). The rule is deterministic and
independent of insertion order.

The `.telosdoc-site` file is a small JSON marker the **writer** produces and
writes last (it is not part of `SiteFiles`):

```json
{ "generator": "telos-doc-site", "schema": 1, "files": ["assets/site.css", ...] }
```

It lists generated paths (no digests in P1; ARTF004.C1.P2 adds them) and is the
writer's proof of ownership (SITE-I6).

---

## 7. Markdown rendering

Rendering consumes `body_markdown` and `summary` as inert Markdown.

Rules:

- event stream from `pulldown-cmark`; `Html` and `InlineHtml` events are
  emitted as escaped text;
- images are not fetched; an image renders as its alt text in a `<span>`;
- heading levels in authored bodies are shifted down by two (`#` becomes `h3`;
  levels 4–6 become `h6`), so no authored heading is above `h3`;
- summaries render in inline mode (paragraph tags dropped);
- container nesting beyond 48 levels degrades the whole text to a preformatted
  block and records `site.markdown.too_deep`;
- fenced code: the info string's first word is used as a class only when it
  matches `[a-z0-9_+-]{1,32}`, otherwise omitted;
- link destinations: `http`, `https`, `mailto`, and fragment-only (`#...`)
  are allowed; anything else (including `javascript:`, `data:`, `vbscript:`,
  `file:`, and scheme-relative `//host`) renders the label as text;
  allowed external links carry `rel="noopener noreferrer nofollow"`;
- Telosdoc semantic links `` [`X`] `` are recognised through the parser's
  broken-link callback and resolved per §8.

All text is escaped for `& < > " '`.

---

## 8. Presentation-level link resolution

`PRESENTATION` V1 stores authored references (`PortableDocReferenceV1`), not
resolved targets. The site therefore performs a conservative,
**exact-match** resolution over the owners present in the same section. It is
presentation only and does not claim semantic authority.

A reference resolves only when exactly one candidate matches. The module-relative
form shadows the fully qualified one: if the relative form finds any owner the
qualified form is not consulted, so a name in the documented owner's own module
always wins:

1. lexical path: exact equality with a declaration's qualified label, tried
   first relative to the documented owner's module, then as a fully
   qualified path;
2. member: owner label (when given) resolved by rule 1, then the exact
   selector and side on that declaration;
3. relative member (`` [`#at(_)`] ``, `` [`::new(_)`] ``): the documented
   owner's enclosing declaration.

Zero matches and two-or-more matches both produce an unresolved result. The
generator must not choose the first of several matches (semantic-links.md
§3). An unresolved reference renders as `<code>` with a `title` explaining
why, and records a `SiteDiagnostic`.

Cross-package targets are not resolvable in ARTF004.C1.P1; they render as
inert code. ARTF004.C1.P2 adds package-qualified resolution through composed
dependency artifacts.

---

## 9. Page content

**Index.** Package name and version, retention, coverage
(`documented/total`), module list with summaries, diagnostic count.

**Module page.** Module summary and body, declarations with summaries,
bindings, implementations, module-level directives.

**Declaration page.** Kind badge, qualified name, summary, body, directives
(`@param`, `@typeparam`, `@returns`, `@raises`, `@see`), examples, then
members grouped by kind in a fixed order:

```text
type members, associated types, fields, data components,
variants (with variant fields and variant callables),
static cases, callables (class side, then instance side)
```

Each member shows signature label, summary, body, directives, examples, and
has an anchor.

**Diagnostics page.** The compiler's documentation diagnostics (module,
position, code, severity, message). Authored source paths are never shown;
module identity and line/column only.

**Retention.** Under `public` retention only retained records exist; the
index states the retention so a reader knows private items are absent.

---

## 10. Styling and security headers

`assets/site.css` is embedded in the crate and written verbatim. P1 pages
contain no script. Every page includes:

```html
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'">
```

(The generator HTML-escapes every attribute value, so `'` is written `&#39;`;
browsers decode it before applying the policy.)

Pages use relative links only, so a site works from `file://`, any static
host, or any path prefix.

---

## 11. Limits

```text
SiteLimits {
    max_pages: 20_000,
    max_page_bytes: 4 MiB,
    max_total_bytes: 256 MiB,
    max_path_bytes: 200,
    max_anchor_bytes: 120,
}
```

Exceeding a limit returns `SiteError::LimitExceeded { limit, observed }`.
Nothing is truncated or silently dropped (SITE-I10).

---

## 12. Output-directory writer

`telos-cli` owns writing:

1. resolve the target directory; reject an existing non-directory or a symbolic link;
2. if the directory exists and is non-empty and has no `.telosdoc-site`
   manifest, fail with a documentation-class error and write nothing;
3. if a manifest exists, parse it; files it lists may be overwritten;
4. create each parent directory one component at a time, refusing to pass
   through a symbolic link, then write every file to a sibling temporary name
   and rename it into place;
5. write the marker last.

P1 does not delete stale files. ARTF004.C1.P2 adds manifest-driven stale
removal.

---

## 13. Acceptance tests

Fast, invariant-based (details in the ARTF004.C1.P1 plan):

```text
determinism: generate twice -> identical file maps
URL stability: reordering records leaves every path and anchor unchanged
collision: case-fold and operator-selector fixtures keep distinct files
inert: hostile Markdown corpus yields no script/handler/unsafe href
unresolved/ambiguous links: inert code + diagnostic, never an href
missing module record: page synthesised
limits: each limit trips with its typed error
writer: non-empty foreign dir refused; owned dir rewritten
legacy formats: human/markdown/json/html byte-identical to pre-change goldens
source-free: artifact path produces the same site as source path (modulo title)
```
