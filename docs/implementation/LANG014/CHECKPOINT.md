---
id: LANG014.C1
category: LANG
program: LANG014
checkpoint: LANG014.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG014.C1 — Module function language closure

## Objective and ownership boundary

Complete module functions as part of the canonical module behavior system: exact
selector identity, semantic signatures and bodies, authorized imports/exports,
linking, runtime holder behavior, reflection, and artifact persistence. The
semantic layer owns formal identities and body facts; module interfaces own
public route authority; the compiler and VM consume those published products.

## Plans ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [Module functions implementation plan v3](module-functions-implementation-plan-v3-patch-grade.md) (`LANG014.C1.P1`) | End-to-end module function closure | IN_PROGRESS | PARTIAL | UNVERIFIED | Executable function body products and parts of detached compilation exist. Selector-aware linked routing remains unfinished. A bodyless intrinsic in the current Universe source keeps canonical publication partial. |

## Established invariants

- Module functions use `CallableId` owned by the synthetic
  `<module-behavior>` declaration, with exact selectors and instance dispatch
  side.
- `ModuleBehaviorSurface` is the module's selector-keyed internal route
  authority; accepted routes preserve canonical declaration or callable
  identity.
- The runtime receiver is the canonical module object. Source `module` carries
  exact `ModuleId` denotation; `self`, `Self`, and `super` are unavailable.
- Missing body products remain incomplete. Bodyless module functions stay
  incomplete until their required native or intrinsic runtime products are
  represented.
- Existing user changes in this worktree are preserved; do not clean, reset,
  stage, or commit them as part of this work.

## Stable interface and takeover map

- Semantic identities and receiver mode: `telos-semantic/src/identity.rs`,
  `telos-semantic/src/checker/context.rs`.
- Selector-keyed surface: `telos-semantic/src/module_functions.rs`.
- Signature publication and body queries: `telos-semantic/src/db/query.rs`,
  `telos-semantic/src/session.rs`, `telos-semantic/src/checker/body.rs`.
- Detached compiler lane: `telos-core/src/modules/semantic_lowering.rs`,
  `telos-core/src/compiler/lib/impl_decl.rs`, `telos-core/src/vm/mod.rs`.
- Active implementation contract: [plan v3](module-functions-implementation-plan-v3-patch-grade.md).

## Verification ledger

- `RUSTFLAGS='' cargo check -p telos-modules`: PASS.
- `RUSTFLAGS='' cargo test -p telos-core --lib canonical_universe_program_is_process_singleton -- --nocapture`: FAIL after 40.05 s with `FormalImage("canonical publication is incomplete: unblocked final snapshot")`.
- `RUSTFLAGS='' cargo test -p telos-core --test core module_function_lowers_and_compiles_to_detached_method -- --nocapture`: FAIL during Universe artifact refresh with the same incomplete-publication error. The test did not reach detached-method compilation.
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic module_function -- --nocapture`: PASS, 8 tests, as recorded in the incoming handoff; not rerun in this turn.

The two core failures do not isolate a detached-method defect. The canonical
test advances past the earlier missing `Iterate` header and fails at the final
snapshot completeness check. The source currently declares
`export intrinsic unsupported() -> Never` without a body or a registered
compiler/runtime implementation. The semantic completeness check leaves
bodyless module functions pending until their required runtime products exist.

The user explicitly chose to keep this intrinsic unsupported. Do not implement
it, map it to the VM sentinel, or mark its bodyless product complete. Universe
bootstrap certification remains deferred while that source declaration lacks
an executable product.

- `cargo test -p telos-ast --test integration module_functions:: -- --nocapture`:
  PASS, 15 tests, including exact and patterned import/export selectors and
  physical line-break boundaries.
- `cargo test -p telos-modules --test interface_extraction`: PASS, 15 tests,
  before the latest parser boundary change.

## Deferred and baseline issues

- Canonical Universe publication remains blocked by the bodyless intrinsic
  `unsupported` declaration. The normative module-functions specification
  admits intrinsic functions only when an owning specification defines their
  executable semantics. Do not mark this declaration complete without a
  canonical runtime product.
- The existing VM bootstrap reads `unsupported` as a module global, while the
  edited Universe source declares it as a function. Keep the source edits
  intact; this legacy runtime lookup remains unresolved and blocks Universe
  bootstrap certification.
- `telos-modules` now passes `cargo check`; selector-aware routes and versioned
  persistence remain unfinished P5 work.
- The checkout at `5e168e6ee` has extensive pre-existing staged, unstaged, and
  untracked changes, including Universe source edits and parser snapshots.
  Preserve them and review only scoped changes made for this plan.

## Consultation and amendment ledger

No architectural consultation or plan amendment has been recorded. The user's
decision to leave `unsupported()` without runtime semantics is recorded above.

## Active plan and next action

- Active: `LANG014.C1.P1`.
- Latest completed work: executable module functions use canonical body
  queries; import/export syntax carries selector specs; line breaks terminating
  selector patterns are recognized at item boundaries. Focused AST and module
  interface extraction tests pass.
- Next: continue P5 by replacing name-keyed export/function-export authority
  with selector-keyed routes, then migrate linking and artifact persistence.
  Keep Universe bootstrap certification deferred because `unsupported()` has
  no executable product by user decision.
