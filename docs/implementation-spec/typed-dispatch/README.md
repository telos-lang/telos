# Typed dispatch: implementation requirements

Status: **implementation requirements for Telos NEXT**, written 2026-11-16 against
`next` at `9ab7ef2c4`.

This folder turns the ratified dispatch semantics and the typed-dispatch
architecture into concrete code work: what exists, what is wrong, what must be
built, in which order, and which gate proves each piece done.

## Authority

| Order | Source | Role |
|---|---|---|
| 1 | `docs/spec/lang/dispatch/` | semantic owner of every `SEL-/SURF-/ROOT-/ROUTE-/DSP-/CALL-/MSG-/DNU-/BOUNDARY-/AUTH-/WORLD-/TMAP-/SOUND-*` rule |
| 2 | `docs/spec/arch/typed-dispatch/` | owner of every `ARCH-*` rule and certification gate |
| 3 | this folder | owner of `IMPL-TD-*` requirements only: code placement, migration order, deletions, acceptance evidence |

This folder never changes a language or architecture rule. If an `IMPL-TD-*`
requirement appears to conflict with an owner, the owner wins and the conflict
is a defect in this folder (ARCH-CONTRADICTION-FAIL-CLOSED).

Buildwork, breadcrumbs, `docs/implementation/` and older handoffs carry no
authority for this work.

## Documents

| Document | Contents |
|---|---|
| [01-gap-ledger.md](01-gap-ledger.md) | current implementation versus spec, with code evidence and severity |
| [02-universe-surface.md](02-universe-surface.md) | exact target declarations for Universe dispatch sources |
| [03-semantic-checker.md](03-semantic-checker.md) | `telos-semantic` requirements: evidence traits, surfaces, maps, inference, root set, boundaries |
| [04-runtime-mediation.md](04-runtime-mediation.md) | `telos-core` VM requirements: sends, worlds, Message, interception, proxies, transformers, attenuation |
| [05-reflection-artifacts.md](05-reflection-artifacts.md) | reflection projections, callable capabilities, portable artifact forms |
| [06-sequencing-and-gates.md](06-sequencing-and-gates.md) | milestones, dependencies, acceptance gates, commands |

## Requirement form

Each requirement is written as:

- **IMPL-TD-<AREA>-<NAME>.** what the code must do or stop doing.
  *Owners:* the semantic/architecture rules it realizes.
  *Where:* the files or modules that change.
  *Done when:* the observable evidence (test, gate, absence of a symbol).

`<AREA>` is one of `U` (Universe), `SEM` (semantic/checker), `VM` (runtime),
`GEN` (generated mediation), `REFL` (reflection/callables), `ART` (artifacts),
`DEL` (deletions), `GATE` (verification).

## Completion definition

Typed dispatch is complete when:

1. every gap in [01-gap-ledger.md](01-gap-ledger.md) is closed or reclassified
   by an owner amendment;
2. Universe declares exactly the API of [02-universe-surface.md](02-universe-surface.md)
   and no dispatch-core signature mentions `Dynamic` (BOUNDARY catalogue only);
3. every certification section of `arch/typed-dispatch/verification.md` that
   [06-sequencing-and-gates.md](06-sequencing-and-gates.md) maps to a milestone
   has a passing, non-skipped test (ARCH-VERIFY-SKIPS-EXPLICIT);
4. the withdrawn concepts listed in `lang/dispatch/README.md` have no code
   path, Universe declaration or test asserting them.

## Ground rules for implementers

- Cargo runs use `-j 2` and `RUST_TEST_THREADS=2` (max 4).
- Never run `cargo fmt` on the workspace.
- Rustdoc is mandatory for every new public item.
- Do not validate dispatch work through `telos dev run` on Universe until
  milestone M0 confirms it works; use the focused `scripts/test.sh` targets.
