---
id: LANG011.C1
category: LANG
program: LANG011
checkpoint: LANG011.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: next
starting_revision: c578b21e24ac1d19e81bfd741ac7f99decf219b0
created: 2026-11-07
last_updated: 2026-11-07
---

# LANG011.C1 — B0 language foundations

## Objective and ownership

Complete the B0 contract in
[`telos-buildwork-b0-implementation-plan.md`](../../../../buildwork/impl/telos-buildwork-b0-implementation-plan.md): make the six language features and the mechanical B0 renames work through parsing, canonical semantics, compiler integration, Universe source, tooling metadata, and artifact bootstrap.

This checkpoint does not own the B1 Error migration, B2 class/value tower,
structural surfaces, route sets, typed dispatch, or B3 reflection descriptors.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| `LANG011.C1.P1` | Execute the user-provided B0 implementation plan | IN_PROGRESS | PARTIAL | BASELINE_BLOCKED | Broad B0 source, specification, Universe, and regression-test changes are in progress; acceptance gates remain pending |

The detailed plan remains the user-provided file under `docs/buildwork/impl/`;
this checkpoint and its completion records are the lifecycle authority.

## Starting state

- Branch `next`, local `main`, `origin/next`, and `origin/main` all pointed to
  `c578b21e24ac1d19e81bfd741ac7f99decf219b0`. `main` and `next` had no
  divergence at the start.
- The working tree had no tracked changes. The two untracked files in
  `docs/buildwork/impl/` are the supplied B0 and B1 plans and remain preserved.
- The tracked `artifacts/universe.telosc` was 33,108,147 bytes with SHA-256
  `39ee28764ee0b5033b45ae1504344f64ad65c8dcbfec2090538062e3a81f68e4`.
  The CLI built from the starting revision reported Universe mode `live`.
- Artifact schema versions: type metadata `17`, semantic model `1`, native
  surface `2`.
- The AST represents implementation origin with one `ImplementationKind`;
  `TraitDef` has no supertrait list; `ImplKind::Conformance` stores one trait
  reference; `TypeAnnotationExpr` has no existential form; and
  `StaticDefinitionBody` has no intrinsic/bodyless case.
- Universe proper type forms currently use `intrinsic data` shells. Separate
  kind-domain facades such as `TypePack` and `RecordFields` use the
  `intrinsic type data` parser form and map to compiler-owned kinds.
- Canonical trait contracts and requirements are owned by
  `telos-semantic/src/traits.rs`; conformance evidence is owned by
  `telos-semantic/src/generic_evidence.rs` and `impls.rs`.

## Specification owners and adopted Buildwork decisions

| B0 rule | Current owner to amend or confirm | Relevant Buildwork authority |
|---|---|---|
| Bodyless top-level `intrinsic type` | `docs/specs/source-declarations.md`, `docs/specs/type-level-domains.md`, `docs/specs/typing/type-values.md` | `type-forms.md`: `FORM-INTRINSIC-TYPE`, `FORM-DATA-STAYS` |
| `final`; intrinsic and native composition | `docs/specs/source-declarations.md`, class and callable member specifications | `final-members.md`: `FIN-TARGETS`, `FIN-HAS-BODY`, `FIN-NO-REDEFINE`, `FIN-ORDER` |
| Trait supertraits | `docs/specs/objects/traits.md` | `core-traits.md` trait relationships and examples |
| Dispatchable `any Tr` | `docs/specs/objects/traits.md`, `docs/specs/typing/type-values.md` | `type-forms.md`: `NARROW-EXISTENTIAL`, `NARROW-NOT-AUTHORITY`; `core-traits.md` existential examples |
| Combined `impl A + B for C` | `docs/specs/objects/impl.md`, `docs/specs/objects/traits.md` | `core-traits.md` combined-conformance examples; `core-errors.md` migration forms |
| Core/type vocabulary | `docs/specs/universe.md` and the owning trait/type specifications | `core-traits.md`: `NAME-*`, `ITER-*`; `type-forms.md`: `TESTOF-SELECTOR` and `NARROW-*` |

Buildwork remains proposal authority until each applicable rule is adopted in
its current specification owner. The implementation must not introduce the
out-of-scope class-tower, route-set, proxy, or descriptor rules.

## Verification ledger

| Gate | Scope | Evidence | Result |
|---|---|---|---|
| Parser baseline | `telos-ast` integration tests | `RUSTFLAGS='' cargo test -p telos-ast --test integration` | 364 passed, 1 failed, 1 ignored. Existing `lexer::invalid_imaginary_suffix_is_one_lexical_error` fails on `2iq`; unrelated to B0. |
| Trait semantic baseline | Canonical trait behavior | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::traits::` | 47 passed; 2,415 filtered out. |
| Source Universe baseline | Canonical source build, fresh state and artifact under `/tmp/telos-buildwork-b0-baseline.kfJAo0/` | `target/debug/telos universe build --state .../state --output .../universe.telosc --fresh --explain` | PASS; rebuilt 181 source modules. The repository artifact was not modified. |
| Artifact-only baseline | `fresh_process_source_denied_artifact_compilation` with the freshly generated artifact | `TELOS_UNIVERSE_TELOSC_FOR_TEST=... RUSTFLAGS='' cargo test -p telos-core --test core modules_canonical_artifact::fresh_process_source_denied_artifact_compilation -- --nocapture` | FAIL before B0 edits: the fresh-process target runner attempted `UniverseSourceProvider::source_text` under source denial. This is a pre-existing blocker for the source-free gate. |
| Baseline build | CLI and dependency build | `RUSTFLAGS='' cargo build -p telos-cli --bin telos` | PASS; existing warnings were emitted in semantic/core code. |

The parser CLI probes also confirmed: bodyless `intrinsic type Never`,
`intrinsic native`, `trait A |= B`, `any Error`, and `impl A + B for C` are
rejected by the current parser. `intrinsic type data` remains the current
workaround.

## Deferred and baseline issues

- **Baseline blocker:** source-denied compilation from a loaded fresh artifact
  still attempts a Universe source read. Reassess at B0.7; do not attribute it
  to B0 without evidence.
- **Baseline failure:** the unrelated imaginary-literal lexer test above.
- Compiler and artifact schema impact remains unclassified until the semantic
  products and persisted representations are traced for each feature.

## Active work and next action

The working tree now contains partial B0 changes across the parser and AST,
canonical semantic model, artifact representation, compiler and LSP
integration, Universe source, specifications, and focused regression tests.
These changes have not been verified as part of this checkpoint update. The
baseline blockers above remain distinct from the current implementation's
verification status; no plan acceptance gate is claimed here.

```yaml
active_plan: LANG011.C1.P1
latest_completed_plan: null
next_action: >
  Continue the active B0 implementation from the scoped working-tree changes,
  reconcile them with the plan's task sequence, and run the next required
  focused gate before updating completion or verification status.
```
