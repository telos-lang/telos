# ARTF004.C1.P3 — Handoff

Recorded 2026-10-26. Branch `main`, uncommitted working tree.

## Inherited state (verified)

- Built-in Universe manifest authority is centralized in `manifest_authority_for` (`phalcom-modules/src/manifest.rs`). Archon and the project loader both use it.
- The semantic API surface enumerates declarations from the semantic snapshot, independent of doc comments (`phalcom-semantic/src/api_surface.rs`).
- Inheritance and conformance edges are exported. The bundle derives `subclasses` and `implementedBy` inverse lists (`telos-doc-site/src/bundle.rs`).
- `archon doc` includes the toolchain Universe by default. `--no-universe` opts out.
- The React schema and both symbol routes render superclass, conformances, subclasses, and implementers.

## Known gaps

1. **Semantic lowering bug blocks `archon check packages/universe`.** Repro: a local variadic data type plus an alias over it, `data Pack2<***Es>(***Es)` and `type CompletePackProbe<T: Type> = Pack2<***: T>`, fails with `ReferentialIntegrity("unresolved type form expression")`. Lowering lives in `phalcom-semantic/src/artifact/operational.rs` (`Expr::TypeForm`). Start by finding why no expression analysis is recorded for the alias body range. Fix this before the Slice 1 gate can pass.
2. **Universe artifact has no documentation section.** `artifacts/universe.telosc` carries no `PRESENTATION`, so `archon doc` warns and omits Universe. Fix: project API documentation in the canonical Universe build (`phalcom-core/src/modules/canonical_artifact.rs`, `build_full_universe_telosc`), then regenerate with `telos universe ensure`.
3. **Relationship targets are display names** (`module.Name` strings), not stable symbol identities. Proposal §8.4 forbids this for cross-package links. Needs a stable-ref design.
4. **Not started:** Slice 6 (search, coverage from inventory, diagnostics, determinism, incremental invalidation, perf baselines), bundle schema v2, `PRESENTATION` v2, Shiki highlighting.
5. **Repository is not rustfmt-clean on `main`** (`cargo fmt --all -- --check` reports 151 drift sites in untouched files). The new code was hand-formatted to match the surrounding style.

## Next steps, in order

1. Fix gap 1, then regenerate the Universe artifact (gap 2). Re-run `archon check packages/universe` and `archon doc` from the Universe root.
2. Add a source-free parity test for relationships and inverse indexes (proposal §16.3).
3. Introduce stable symbol references (gap 3) before any cross-package link work.
4. Slice 6.

## Commands

```text
cargo test -p phalcom-modules --test manifest_authority
cargo test -p phalcom-semantic --test semantic api_surface
cargo test -p phalcom-compiler-artifact --test presentation_test
cargo test -p telos-doc-site
cargo test -p archon --test vertical doc_        # ~2 min
npm --prefix apps/telos-docs test
npm --prefix apps/telos-docs run typecheck
```
