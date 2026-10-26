# ARTF004.C1.P1 — Baseline (T0)

Recorded 2026-10-26 on main `d28420746`, worktree `feat/artf004-telosdoc-site`.

## Test baseline

```text
cargo test -p telos-doc -p telos-cli
  telos-cli tests/driver.rs           5 passed   148 s (loaded shared box, load ~15; indicative only)
  telos-cli tests/universe_edits.rs   1 ignored
  telos-doc tests/parse.rs            6 passed
```

No pre-existing failure.

## Legacy goldens (SITE-I8)

`telos-cli/tests/doc_goldens.rs` pins `human`, `markdown`, `json`, `html` for
the documented counter package, from package source (retention `all`) and from
a compiled artifact (retention `public`). Goldens live in
`telos-cli/tests/goldens/doc/`. The artifact title line embeds the temporary
artifact path; the test replaces exactly that string with `<ARTIFACT>` and
nothing else.

Regenerate only on an intended change to a legacy format:

```sh
UPDATE_GOLDENS=1 cargo test -p telos-cli --test doc_goldens
```

## Test cost

Without a prebuilt Universe, every `telos-cli` test binary builds one (about
two minutes). `PHALCOM_TEST_FULL_TELOSC_PATH` points tests at an existing
`universe.telosc`; using `artifacts/universe.telosc` from the main checkout
made the golden test take 14 s. This worked at `d28420746` because the
artifact was current for this tree; a stale artifact would fail on import, in
which case unset the variable.
