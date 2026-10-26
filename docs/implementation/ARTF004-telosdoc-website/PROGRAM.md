---
id: ARTF004
category: ARTF
kind: implementation
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF004 — Telosdoc website

Owns the multi-page static documentation website generated from Telosdoc
`PRESENTATION` data: `telos doc --format site`, the `telos-doc-site` crate,
and the output-directory contract.

Specifications:

- contract: [docs/implementation-spec/telosdoc/site-generation.md](../../implementation-spec/telosdoc/site-generation.md)
- upstream: [Telosdoc implementation spec](../../implementation-spec/telosdoc/README.md), [cli-and-tooling.md](../../implementation-spec/telosdoc/cli-and-tooling.md) §5–§7
- normative documentation language: [docs/specs/telosdoc/](../../specs/telosdoc/README.md)

## Scope assumption

"Website" is interpreted as the **generated static documentation site for a
package** (the docs.rs / rustdoc analogue), not a hosted service or the
language's marketing site. The program author fixed this reading without a
written brief; the owner confirmed it on 2026-10-26 (see
[C1/CHECKPOINT.md](C1/CHECKPOINT.md)).

## Baseline (main `d28420746`)

Already present and not rebuilt here:

```text
telos-doc            documentation syntax parser
phalcom-compiler-artifact::presentation   PRESENTATION V1 types and codec
telos-cli doc        human | markdown | json | html (single page), --check
telos compile --documentation none|public|all
```

The existing `--format html` is one page, renders the body as `<pre>`, and
resolves no links. It stays unchanged (SITE-I8); the site is a new format.

## Program invariants

`SITE-I1`…`SITE-I11` in the contract. Together with `TLD-I1`, `TLD-I3`,
`TLD-I8`: presentation authority only, no semantic query kind, source-free.

## Checkpoints

| Checkpoint | Title | Status |
|---|---|---|
| [ARTF004.C1](C1/CHECKPOINT.md) | Static site generator: core, then navigation/search/composition | IN_PROGRESS |
| [ARTF004.C2](C2-archon-documentation-workflow/CHECKPOINT.md) | Archon-owned modern documentation build and local serving workflow | IN_PROGRESS |

### ARTF004.C1 plans

| Plan | Title | Depends on | Status |
|---|---|---|---|
| [ARTF004.C1.P1](C1/ARTF004.C1.P1-site-generator-core.md) | Site generator core: model, routing, inert Markdown, pages, CLI, safe writer | — | COMPLETE (focused-tested; see walkthrough) |
| [ARTF004.C1.P2](C1/ARTF004.C1.P2-navigation-search-composition.md) | Navigation, search, cross-package composition, incremental regeneration | P1 | IN_PROGRESS (T1 of T1–T8 done) |

Sequencing rule: P2 does not start until P1's exit gate passes. This program
run stops at the end of P1.

### ARTF004.C2 plans

| Plan | Title | Depends on | Status |
|---|---|---|---|
| [ARTF004.C2.P1](C2-archon-documentation-workflow/ARTF004.C2.P1-archon-doc-command.md) | Archon documentation commands | Existing `ApiDocBundle` projection and React renderer | IN_PROGRESS |

## Ownership boundaries

- Does not change the `PRESENTATION` wire schema. If link resolution needs
  resolved targets in the artifact, that is a Telosdoc schema change owned by
  the Telosdoc program, raised as a consultation, not done here.
- Does not change semantic, query, or fingerprint behaviour (`TLD-I1`,
  `TLD-I3`).
- Does not change `human`, `markdown`, `json`, `html` outputs.
- Does not add hosted publication.

## Verification gates

Per plan, always:

```sh
cargo fmt -p telos-doc-site --check
cargo clippy -p telos-doc-site -p telos-doc -p telos-cli --all-targets    # no warning may point into these crates
cargo test -p telos-doc-site -p telos-doc
PHALCOM_TEST_FULL_TELOSC_PATH=<prebuilt universe.telosc> cargo test -p telos-cli
RUSTDOCFLAGS="-D warnings" cargo doc -p telos-doc-site --no-deps
```

Two gates are scoped rather than workspace-wide because the baseline is not
clean: `cargo clippy -- -D warnings` fails inside `phalcom-ast`,
`phalcom-type-meta`, and `phalcom-compiler-artifact` before reaching these
crates, and `telos-cli` files this program did not touch (`error.rs`,
`input.rs`) are not rustfmt-clean at `d28420746`. New files and the new crate
are formatted; existing `telos-cli` files were not reformatted, to keep the diff
reviewable.

Rustdoc is mandatory on every public item of the new crate
([guidelines](../../rust-documentation-guidelines.md)).

State lives in [STATUS.md](STATUS.md).
