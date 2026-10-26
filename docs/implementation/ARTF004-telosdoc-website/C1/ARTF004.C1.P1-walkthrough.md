# ARTF004.C1.P1 — Walkthrough

Recorded 2026-10-26. Branch `feat/artf004-telosdoc-site`, from `main` at `d28420746`.

## What shipped

`telos doc --format site --output DIR (artifact FILE | source …)` writes a
multi-page, deterministic, inert, offline static documentation site for one
package, from `PRESENTATION` records only.

| Piece | Where |
|---|---|
| Contract | [site-generation.md](../../../implementation-spec/telosdoc/site-generation.md) (amended to match the implementation) |
| Pure generator crate | `telos-doc-site/` (new workspace member) |
| One label authority | `telos-doc-site/src/label.rs`; `telos-cli` imports it |
| Reference grammar exposed | `telos-doc/src/reference.rs` (`parse_reference_target`); the parser now calls it, no second grammar |
| CLI format | `telos-cli/src/cli.rs` (`DocFormat::Site`), `telos-cli/src/doc.rs` (`deliver`) |
| Safe directory writer | `telos-cli/src/site_writer.rs` |
| Legacy goldens | `telos-cli/tests/doc_goldens.rs`, `telos-cli/tests/goldens/doc/` |

Task commits, in order: T0 goldens, T1 crate and labels, T2+T7 placement,
routing, limits, T3 Markdown, T4+T5 links, pages, generator, T6 CLI and writer.

## Verification

Run in the worktree with `PHALCOM_TEST_FULL_TELOSC_PATH` pointing at the main
checkout's `artifacts/universe.telosc`.

```text
cargo test -p telos-cli -p telos-doc -p telos-doc-site
  telos-cli lib (site_writer)     6 passed
  telos-cli doc_goldens           1 passed   legacy formats byte-identical to T0 capture
  telos-cli doc_site              1 passed   source and source-free artifact give the identical site
  telos-cli driver                5 passed   (baseline: 5 passed)
  telos-doc parse                 6 passed
  telos-doc-site lib             33 passed
  telos-doc-site acceptance      16 passed   1 ignored (scale probe)
  telos-doc-site markdown_hostile 7 passed
cargo clippy -p telos-doc-site -p telos-doc -p telos-cli --all-targets   no warning points into these crates
RUSTDOCFLAGS="-D warnings" cargo doc -p telos-doc-site --no-deps         clean
cargo fmt -p telos-doc-site --check                                      clean
```

Invariants and where they are pinned:

| Invariant | Evidence |
|---|---|
| SITE-I1 no source, no local paths | `site_i1_no_machine_local_paths`; CLI test asserts the scratch path never appears in any site file |
| SITE-I2 inert | 47-case hostile corpus, 4,000-case seeded fuzz scanned by an independent tag reader (which has its own self-test), hostile record test, authored-link-cannot-forge-semantic-link test |
| SITE-I3 deterministic | 20 shuffled orders give one file map; `clippy.toml` forbids `HashMap`/`HashSet` in the crate |
| SITE-I4 stable URLs | routing and acceptance tests independent of order and of unrelated records |
| SITE-I5 pure core | `generate` returns `SiteFiles`; only `site_writer` touches the file system |
| SITE-I6 safe writes | foreign dir, foreign marker, file target, symlinked target and symlinked subdirectory all refused with nothing written |
| SITE-I7 links | ambiguous and unresolved degrade to inert code plus `site.link.*` diagnostics; every internal `href`/anchor resolves in every acceptance site |
| SITE-I8 legacy formats | goldens unchanged across the label move and the model changes |
| SITE-I9 offline | no script, no external URL in any page or the stylesheet; checked per page |
| SITE-I10 bounded | each of the five limits trips with its typed error |

### Real-corpus smoke

`telos doc --format site` over `packages/parse` (namespace `parse`, entry `main`):
31 files plus marker, 148 KB, 30 pages, 101 of 123 symbols documented. An
independent script (`check-links.py`, scratchpad) checked 279 internal links
and anchors: 0 broken. Wall time 7.8–12.6 s including source compilation on a
loaded machine.

Other packages could not be used: `telogue` and `measure` fail to compile at
this commit; `toml` needs `parse`.

### Browser verification

Served the generated site over local HTTP (`python3 -m http.server`) and viewed
it in the built-in browser:

- index, declaration page with 33 entries, anchored deep link highlighted by `:target`;
- dark scheme (pane default) and emulated light scheme;
- 375 px viewport: no horizontal overflow (`scrollWidth == innerWidth`);
- the CSP meta is honoured and the stylesheet loads under `style-src 'self'`;
- one `h1`, zero scripts.

Not verified: `file://` viewing (the pane renders those as static snapshots
without the stylesheet, so it cannot test relative navigation); real mobile
devices; keyboard-only navigation; screen readers; contrast ratios were not
computed. A bug found and fixed here: a member's summary was shown twice
because the body repeated it with different line breaks; matching is now
word-wise, with unit tests.

### Scale probe (not a gate)

Synthetic 5,500 records: 528 files, 3.5 MB, 52 ms release / 157 ms debug on a
loaded shared machine (indicative only).

## Limitations

- **Link resolution is exact-match within one section.** `PRESENTATION` V1 stores authored references, not resolved targets. A bare name resolves against the documented owner's module first, then fully qualified; imports are invisible to it, so a bare name that depends on an import stays unresolved. The `parse` corpus has no semantic links, so this is exercised by fixtures only.
- No sidebar, search, highlighting, dependency documentation, or stale-file removal (P2).
- Compiler documentation diagnostics appear only for source input; artifacts carry none.
- Non-root module pages exist only for modules that own documented records or declarations; a parent module with no records has no page.
- Under `--check`, a site is written only when `--output` is given, matching the other formats.
- `telos-cli` existing files are not rustfmt-clean at baseline and were left unformatted outside the new files.

## Open items for the owner

See [CHECKPOINT.md](CHECKPOINT.md#open-items-for-the-owner) and its P1-findings section.
