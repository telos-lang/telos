---
id: LANG014.C1.P3
kind: implementation-handoff
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG014.C1.P3 continuation handoff

## Worktree and authority

- Worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`
- Branch: `next`
- Base revision at takeover: `1187cc442af727637f00dcf5dbb26f5f9ee129ec`
- Checkpoint: [`CHECKPOINT.md`](CHECKPOINT.md)
- Detailed plan: [`LANG014-C1-P3-bottom-intrinsics-completion-plan.md`](LANG014-C1-P3-bottom-intrinsics-completion-plan.md)
- Ratified P3 architecture: D1–D10 in the checkpoint and the detailed plan. Those rules remain controlling.
- The user granted full inline architectural authority and most recently asked for a detailed handoff for the next agent.

Do not reset, clean, stash, or overwrite unrelated changes. The untracked `docs/work/history/buildwork/source/`, `LANG014-C1-revised-integrated-closure-plan.md`, detailed P3 plan, and semantic intrinsic test file were already present as intentional work. All existing modifications remain unstaged.

## Current implementation state

### Semantic bottom intrinsics: implementation present, tests blocked

The working tree contains the WP1 semantic implementation:

- `telos-semantic/src/bottom_intrinsic.rs`: closed registry for `unimplemented`, `unsupported`, `unreachable`, including member-context and arity properties.
- `checker/expression.rs`: bare first-class value rejection, call recognition, arity/context validation, `Never` typing, flow termination, and `bottom_intrinsic` publication.
- `checker/context.rs` and `checker/statement.rs`: member-context determination, throw-exit behavior for catchable `unsupported`/`unimplemented`, fatal-like non-throw behavior for semantic `unreachable`, and reservation at binding declaration.
- `module_functions.rs`: reserved names rejected as module functions/import bindings; no ordinary callable routes for the three spellings.
- static evaluation and operational lowering stop when a bottom intrinsic is reached.
- focused tests in `telos-semantic/tests/semantic/capabilities/bottom_intrinsics.rs` are registered, and malformed snippets were corrected (`|| { ... }`, `Bool::True/False`, ordinary parenthesized closure argument).
- existing manual `ExpressionAnalysis` struct literals were updated for the intrinsic field.

### Canonical `Message` identity decision and partial migration

The ratified typed-dispatch specification at `docs/work/history/buildwork/ratified/typed-dispatch.md` defines `Message<A, R>` as generic intrinsic data representing the caller-typed send contract. The pre-existing native runtime miss/capture object is a distinct concept.

Decision: keep generic source-level `Message<A, R>` as the typed-send identity; rename the pre-existing runtime-only invocation object to `RuntimeMessage`.

Changes made:

- `packages/universe/src/message.telos`: runtime class renamed; exports include both `RuntimeMessage` and generic `Message`.
- `packages/universe/src/.telos`: exports both names from `.message`.
- `packages/universe/src/module.telos`: imports and uses `RuntimeMessage` for `doesNotUnderstand`.
- `telos-native-meta/src/universe.rs`: added `UniverseKey::RuntimeMessage`; package path remains `universe.message`; class metadata and display-name/reverse mappings adjusted.
- `telos-core/src/universe/core_classes.rs`: runtime class is named `RuntimeMessage`, and `UniverseKey::Message` is retired; `RuntimeMessage` is the only class key.
- `telos-core/src/primitive/object.rs`: primitive macro owners/documentation/error expectation now say `RuntimeMessage`.

`UniverseKey::Message` is retired (decision: `Message<A, R>` is the source-level `intrinsic data` declaration in `message.telos`; it never maps to a class slot). Invariant census rows and the `universe.message` interface test now name `RuntimeMessage`.

### Universe bootstrap/source corrections

- `telos-semantic/src/types/annotation.rs`: narrow bootstrap recognition for closed `PositionalPack<Type>`, `LabeledPack<Type>`, and `CompletePack<Type>` classifier spellings. This addresses aliases unavailable during early Universe kind resolution. It is compiled, but should receive focused unit coverage if the baseline issue is later unblocked.
- `packages/universe/src/type/descriptor.telos`: parameter `_ trait` renamed `_ traitType`, because `trait` is reserved and rejected by the current parser.
- An attempted edit to the `Module` impl syntax and `TypeDescriptor <:()` was reverted after it was clear the semantic impact had not been established. Those source lines remain as before.
- `packages/universe/src/unsupported.telos`: removed the `export intrinsic unsupported() -> Never` declaration. This is only the source half of the removal. Core numeric native primitives still return `SemanticRoots.unsupported` and the legacy sentinel path remains. Do not claim unsupported migration complete until value-free decline is wired end-to-end.

## Verification history and current limits

Verified before latest semantic bilateral draft:

```text
RUSTFLAGS='' cargo check -j 2 -p telos-native-meta -p telos-semantic -p telos-core --tests
PASS (warnings present, no errors)
```

Also `git diff --check` passed at the same checkpoint.

Focused test attempted repeatedly:

```text
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic capabilities::bottom_intrinsics
FAIL before any bottom-intrinsic assertion
```

Latest observed failure after the bounded parser/kind fixes:

```text
failed to symbolically link canonical Universe semantic baseline:
module universe:concurrency.fiber has no binding 'System'
```

This was a historical canonical-Universe linking failure, not a passing gate. The linker issue was later corrected at its owning layer; see `CHECKPOINT.md`. A subsequent focused gate passed G1 (`bottom_intrinsics`) with nine tests. The latest Universe artifact refresh blocker is the unresolved `exponentialDelay` reference documented in the checkpoint.

The recorded compile and test gates predate the latest five bilateral-plan regressions, core semantic-lowering projection, and WP8 selector migration. Those additions have not been verified.

## Current bilateral-plan state

The most recent continuation began WP3 and is unfinished:

- New file `telos-semantic/src/bilateral.rs` defines `CandidatePreference`, `BilateralResultTransform`, `OrientationPlan`, and `BilateralDispatchPlan`.
- `telos-semantic/src/lib.rs` exports `bilateral`.
- `ExpressionAnalysis` and `TypedExpression` carry the optional bilateral plan, and their constructors initialize it.
- `CheckingContext::publish_expression_analysis` copies `typed.bilateral_dispatch` into the analysis.
- The checker captures semantic dependencies around binary selection, records them in `PlanValidity`, and publishes proof-bearing `Refuted`, `Admitted`, or `Residual` orientations. Closed nominal misses include their declaration dependency; admitted bindings are `Exact` for closed receivers and `Virtual` for open receivers.
- `db/fingerprint.rs` hashes the plan and its dependencies. Artifact import currently sets `bilateral_dispatch: None`, so artifact export/import of the product remains incomplete.
- `telos-core/src/modules/semantic_lowering.rs` projects plans into `ModuleLoweringSemantics::bilateral_plans`, keyed by source range. This latest projection has not been checked. The compiler now reads selector names and labels from the semantic operator registry, but it does not yet consume the projected site plan for candidate viability, preference, or refutation.

The semantic registry defines `BinaryOp::Compare` as direct `<=>` and reflected `<=> (from:)`, preserving the candidate result under BW-175. The compiler now takes selector names and labels from the registry and emits `ValidateOrdering { reverse: false }`; the duplicate compiler selector table is removed. `Number` and `StringIndex` declarations, native primitive registrations, const-native mapping, generated native surface, telogue comparison sends, and the spaceship fixture were migrated. This WP8 slice remains unverified, and the bytecode reverse flag remains until the V4 ABI work. Most reflected operators use label `from`; some binary operations have no reflected form. Unknown routes must remain residual rather than being treated as refuted.

## Immediate next actions

1. Continue in `/Users/altunhasanli/telos-lang/.worktrees/next` only.
2. Run the focused semantic check and `bilateral_plans` suite to verify the latest dependency/refutation cases and core projection. The file now contains 13 tests; the five newest cases were not part of the recorded 17-test pass.
3. Complete artifact export/import for bilateral plans, then make the compiler consume the projected plan for candidate viability, preference, and refutation rather than reconstructing those facts.
4. Continue the remaining P3 tasks in the detailed completion plan: candidate-owned probes and value-free decline, structured runtime errors, fatal `unreachable()` propagation, plan-driven bytecode lowering, executable schema and ABI V4, and the named adversarial gates.
5. Keep `CHECKPOINT.md` authoritative for durable progress and actual gate results. Create completion walkthrough/handoff records only after the plan is complete.

## Remaining P3 work

- G1 passed at the prior focused gate; rerun after verifying the latest shared checker and projection changes.
- WP2 source work is implemented: `Unimplemented` is structured and the obsolete diagnostic singleton/export is removed. Runtime construction and raising remain open.
- WP3 has checker planning, dependency capture/fingerprinting, proof-bearing closed-receiver refutation, and semantic-lowering projection. Artifact export/import and compiler consumption remain open.
- WP4/WP6: candidate-frame-owned `BilateralProbe`, `OperatorDecline`, lexical closure `FrameToken`, structured error constructors with GC-safe rooting.
- WP5: remove `SemanticRoots.unsupported` and sentinel; native operators return value-free decline normalized at invocation boundary.
- WP7: `VmDriveError::{Guest,Fatal}`, terminal VM lifecycle and propagation through nested/re-entrant/root `run` and `run_until`, scheduler/reactor stop semantics, non-catchable `unreachable`.
- WP8 is partial: selector registry consumption and the initial `<=>` migration are present but unverified. Plan-driven candidate selection and lowering of all three intrinsics remain open.
- WP9: executable schema/portable ABI V4; reject V2/V3 execution as required.
- WP10: adversarial A–J regressions, G1–G6, checkpoint updates, walkthrough, completion handoff.

Status remains **IN_PROGRESS / PARTIAL / UNVERIFIED**. The latest five bilateral tests, semantic-lowering projection, and WP8 selector migration remain unverified.
