---
kind: implementation-state
scope: TDR-0095 – TDR-0101 (type-system and callable design, ratified 2026-10-30)
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
updated: 2026-10-30
---

# Implementation state: TDR-0095 – TDR-0101

This file is the single source of truth for implementation progress of the
2026-10-30 type-system and callable decisions. Plans describe intended work; this file
records what is true. Update it whenever a plan, task, or gate changes state. Vocabulary
follows the [implementation record convention](../../workflow/implementation-record-lifecycle-convention.md) §4:

```text
status:        PROPOSED | IN_PROGRESS | BLOCKED | DEFERRED | COMPLETE | SUPERSEDED | ABANDONED
completion:    NOT_STARTED | PARTIAL | IMPLEMENTED
verification:  UNVERIFIED | FOCUSED_TESTED | BASELINE_BLOCKED | RELEASE_COMPLETE
```

## 1. Objective and boundary

Implement the ratified decisions in the compiler, VM, metadata, and Universe sources so
that the normative specifications hold. The specifications in [`docs/specs/`](../../specs/README.md)
win over every plan and draft here.

Owns: Rust changes in `telos-ast`, `telos-semantic`, `telos-type-meta`, `telos-core`;
Universe source migration under `packages/`; corpus and test additions.
Does not own: specification changes (amend the spec first, then the plan), LSP surface,
REPL-specific behavior beyond REPL module openness.

| Decision | Rule in one line |
|---|---|
| [TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md) | Kinds are intrinsic data; packs of types are values; rows stay a kind; `Dynamic` is a boundary term |
| [TDR-0096](../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md) | Types are lazily reified runtime values; immediates plus class objects plus hash-consed overlays |
| [TDR-0097](../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md) | One membership kernel behind every `is`-like surface; runtime right side must be `Testable<B>` |
| [TDR-0098](../../decisions/accepted/0098-static-data-is-decided-per-value.md) | Static `data` is decided per value; `type data` folds into `data` |
| [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md) | Top-level `fn` declares receiverless methods of a closed per-module class |
| [TDR-0100](../../decisions/accepted/0100-const-is-the-static-call-contract.md) | `const` is the static-call contract: inferred within a package, declared across packages |
| [TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md) | Classifiers are proper types; class objects denote their instances; protocol is sealed `const native` |

## 2. Plans ledger

Plan files go in `docs/implementation-spec/plans/`, one per row; replace `—` with the
link when a plan is written. Each plan is built from the matching draft.

| Plan | Scope | Phases | Draft | Plan file | Status | Completion | Verification |
|---|---|---|---|---|---|---|---|
| `P1` | Classifiers, kinds, packs, telescopes, canonical builtins | 1, 2a, 3 | [domains-kinds-and-packs](domains-kinds-and-packs.md) | [P1](plans/P1-classifiers-kinds-and-packs.md) | IN_PROGRESS | PARTIAL | UNVERIFIED |
| `P2` | Per-value static `data` and the `const` contract | 2b, 7 | [static-data-and-const-contract](static-data-and-const-contract.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P3` | Module functions | 2c | [module-functions](module-functions.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P4` | `universe.typing` facades and runtime type values | 4, 5 | [type-values-runtime](type-values-runtime.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P5` | Membership kernel | 6 | [membership-kernel](membership-kernel.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |

## 3. Phase ledger

Order and gates come from the [phase plan](README.md#phase-plan).

| Phase | Plan | Depends on | State | Evidence |
|---|---|---|---|---|
| 1 Kind core over classifier types; elaboration; canonical builtins | P1 | — | IN_PROGRESS | — |
| 2a Pack binders as values; facade rewrite | P1 | 1 | NOT_STARTED | — |
| 2b Per-value static `data`; static terms leave the type store | P2 | 1 | NOT_STARTED | — |
| 2c Module functions | P3 | — | NOT_STARTED | — |
| 3 Telescopes and bound references | P1 | 1, 2b | NOT_STARTED | — |
| 4 `universe.typing` facades | P4 | 1, 2a, 2b | NOT_STARTED | — |
| 5 Runtime type values | P4 | 4 | NOT_STARTED | — |
| 6 Membership kernel | P5 | 5 | NOT_STARTED | — |
| 7 `const` contract | P2 | 2b, 2c, 6 | NOT_STARTED | — |

## 4. Established invariants

Only ratified rules or implemented facts belong here.

- The specification wins over drafts and plans; a plan that needs a semantic change
  stops and amends the spec first.
- Classifiers are proper types; the internal `StaticValueDomain` split is derived from
  the classifier, never constructed from syntax (TDR-0101).
- Builtin classifiers resolve by canonical declaration identity, never by spelling
  (TDR-0095 §11).
- Runtime type `==` is semantic identity; `hash` comes from `Fingerprint128` (TDR-0096 §5).
- Every membership surface uses one kernel (TDR-0097, TT-KERNEL).
- `const native` results agree bit-exactly between compile time and runtime
  (TDR-0100 CONST-AGREEMENT).

## 5. Pre-planning checks

Verify before the affected plan is written. Record the answer here.

| Check | Affects | Result |
|---|---|---|
| `from … import` / `export (…)` grammar can import function families | P3 | open |
| `Option` is class-based (TDR-0006/0077), so it is not assumed static data | P2 | open |
| `Object.is(_)` overrides exist in Universe or the corpus (catch migration audit) | P5 | open |
| Generic-argument positions already accept call expressions (`Vector<Float, cells(…)>`) | P2 | open |
| Universe facades using `CompleteTypePack`/`TypePack`/`RecordFields` (migration list) | P1 | open |

## 6. Specification gaps blocking plans

| Gap | Owner spec | Blocks |
|---|---|---|
| SG-P1-1 … SG-P1-4 | [P1 plan](plans/P1-classifiers-kinds-and-packs.md) §11 | resolved 2026-10-30 in `universe.md`, `type-level-domains.md`, `generic-constraints.md` |
| Conformance rows for type-tests §4.4, §28.1, §28.2; §35 diagnostic entries; §40 deferred list | [Type Tests](../../specs/typing/type-tests.md) | P5 |
| `&clamp(…)` lexical function references bound to the module value | `callables/references.md`, `callables/families.md` | P3 |
| Module-function holder in callable reflection | `callables/reflection.md` | P3 |
| Bytecodes `LoadTypeConst`, `TypeTestPlan`, `TypeTestValue`, `CallFunction` | `vm/bytecodes.md` | P3, P4, P5 |
| `ValueTag::TypeForm` and intern tables | `vm/values-and-objects.md` | P4 |
| Top-level `fn` and expression-position `module` in the grammar | lexical/grammar spec (owner to find) | P3 |
| Catalog entries: `domain.*` (incl. `invalid-classifier`, `unbound-reference`), `static.*`, `const.*`, `call.*`, `declaration.fn-not-top-level`, `declaration.sealed-type-protocol`, `type-test.invalid-target` runtime cases | diagnostics catalog | all |

## 7. Open questions (deferred by the decisions)

Variance-aware arrow kinds; implicit kind generalization; `reified` binders; surface
syntax for `exact(v)`; type identity across reload; Tier-0 bootstrap order of the
`Kind`/`TypeForm`/`Type` knot; `const` trait requirements; a shared deterministic
transcendental kernel; static-raise rendering; rows as `Values(UnorderedShape)`;
importing class-side selectors as bare names.

## 8. Working environment

- Nothing from the 2026-10 design work is committed yet; commit only on request, with
  explicit paths (`git add <paths>`), never `git add -A`.
- The working tree carries unrelated changes (deleted `scripts/*.sh` and
  `tools/check-universe-source-authority.sh`, modified `artifacts/universe.telosc`,
  untracked `phalcom-fuzz/`, `tools/scripts/`). Do not stage them.
- Test gates moved: `scripts/test.sh` is deleted in the tree and `tools/scripts/test.sh`
  is untracked. Confirm the gate entry point before citing it in a plan.
- `python3 docs/specs/typing/tools/validate_registry.py` must keep passing.
- `graphify query` fails in this environment (`timeout` missing); use grep.

## 9. Update log

| Date | Change |
|---|---|
| 2026-10-30 | Tracker created; P1–P5 proposed; no implementation started. |
