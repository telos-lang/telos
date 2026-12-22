---
ticket_code: T0042
---

# opt.semantic.package-correctness-blockers — Restore semantic and portable package correctness before performance qualification

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/modules/semantic_lowering.rs and telos-core/src/typing/runtime_conformance.rs remain relevant to source-denied execution. The recorded focused gates distinguish nominal receiver and static getter fixes.

**Remaining** Recheck the source-denied open-proof resolver and static descriptor value cases individually. Record current first failures and distinguish historical focused passes from fresh package qualification.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P0 | Classification: observed correctness failures; not an optimization claim | Workstreams: T40/T50/T60 | Depends on: none for compiler fixes; opt.runtime.typing-authority owns inherited reflection authority; coordinate stabilization and artifact implementation owners.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

Full package execution cannot be qualified while canonical publication and test fixtures fail. Treat these as one broader correctness ticket with separate reproducible incidents. Do not fix by weakening the type system, source migration that removes intended functionality, or skipping assertions.

- **Latest observed Ecom run:** [post-family result](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-result.txt), [exit](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/ecom-post-family.exit): exit 1 after 117.67 s; phase resolve; `variant-constructor target has no exact variant constructor authority`. The exact validator is `telos-compiler-artifact/src/semantic/world.rs:4169`. Identify the specific target and producer; this log does not identify which source site or why authority is missing.
- Earlier Ecom publication failed with internal callable incident `RelationInvariantViolation: receiver specialization is missing a required owner binding`. [Incident](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/ecom-current-incident.txt), [owner diagnostic](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/ecom-owner-binding.txt) identify `historical_pricing::associatedVariantConstructionPreservesType`, `none.value` at historical_pricing.telos:58, Universe Family.value getter, required owner parameter TypeParameterId(71). [Focused semantic reproducer](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/family-owner-candidate-test.txt) and [runtime candidate](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/family-owner-runtime-candidate.txt) passed after a correction; generic ADT suite 2/2. The latest Ecom failure is different, so do not assert full owner-evidence correctness.
- Historical const operand failures: fiscal::staticQuote and commercial_units::referenceCharge. Previous fresh failure (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-typing-followup/opt-followup-ecom.log`) and status history. Static callable and reflected operator focused tests now pass; verify the exact constants again. Diagnostic ordering is not proof of resolution.
- [Generic conformance suite](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/conformance-borrow.txt): 7/12, five guest compile failures (four static-body errors, one parse error). Determine whether these are stale test syntax, missing language capability or regression; none reached runtime. Restore intended semantic coverage, not just green counts.
- Inherited source-denied reflective invocation is a reproduced authority conflict owned by opt.runtime.typing-authority; link that ticket instead of duplicating its implementation. Ordinary source-denied inheritance passes.

## Implementation scope

- Reproduce latest Ecom publication with isolated source copy and fresh compatible toolchain; identify exact variant-constructor selected target, call producer, lowering/export representation, portable callable/variant identity and validator expectation. Trace checker expression/call, artifact export/roots and compiler-artifact validation; make a small semantic + portable repro before modifying the canonical producer.
- Correct exact variant owner/constructor identity/evidence, preserving generic ADT constructors, associated Family value, exact/nullary cases, value-indexed forms, and source-denied semantics. Do not weaken validator or publish incomplete products. Revalidate prior Family getter candidate across source and portable forms.
- Recheck both static constants with minimal typed fixtures and Ecom package tests. Preserve currency-indexed const data and direct/reflected operator evidence. If independent defect remains, document it as a sub-incident here and fix in its owning stabilization program.
- Repair five conformance fixture compile blockers with precise rationale and equivalent assertions; test exact, conditional, default, owner + method generic and repeated environment reuse. No artificial test count reduction.
- Keep actual parser and HTTP registered suites intact. Use same isolated Universe and artifact provenance for full reruns. Preserve source-denied SlotMap/parse-kernel controls and hostile validation.

## Acceptance

- Ecom compiles, publishes and executes meaningful registered guest tests with all original intended assertions; exact variant-constructor authority regression passes through source-denied artifact. No incomplete canonical incident.
- Revalidate Family value, previous const failures and 12-case generic conformance suite (recount if legitimate additions); distinguish any remaining upstream blocker with exact command and failing outcome.
- Parser and HTTP full suites pass on the same current compatible toolchain. opt.runtime.typing-authority inherited reflection gate also passes. Until then no full qualification.
- Correctness fixes belong in stabilization evidence; only independently verified reduced work receives an optimization log.

## Solution direction update — authenticated structural invocation admission is already under implementation

At the solution audit, world.rs::validate_invocation_target (~4157) and artifact/import.rs::validate_and_import_semantic_world_inner_scoped (~8009) have uncommitted candidate changes. The new upstream_structural_invocation_authority callback classifies VariantConstructor, DataConstructor and DataComponent owners, defers foreign references only in standalone wire validation, and authenticates scoped admission against the allowlisted module owner catalogue and upstream StaticValueContractLookup. Do not schedule the earlier validator fix from scratch.

Current retained evidence:
- [32/32 structural wire tests](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/t60.3-structural-wire-tests.txt), including upstream_structural_invocations_require_exact_authenticated_prefix.
- [Source-denied associated variant family test](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/t60.3-source-denied-variant.txt) compiled and ran but failed output assertion: actual bytes [48,10] (0 newline) vs [52,50,10] (42 newline). This is now evidence of an execution result mismatch on that fixture, not proof of Ecom failure resolution. A later split diagnostic run was still incomplete at inspection; do not claim it passed.
- The latest completed Ecom attempt recorded before these candidate changes still failed exact variant-constructor authority at publication. Re-run after portable fixture passes. Earlier Family/const issues require exact revalidation.

### Required admission contract

| Target | Local producer validation | Authenticated dependency admission |
|---|---|---|
| Behavioral | Exact callable owner/signature and route | Allowlisted stable owner + exact admitted callable |
| Variant constructor | Exact enum owner, selector, constructor contract | Relocate exact VariantId; verify upstream variant info and constructibility |
| Data constructor | Exact data owner and canonical constructor | Verify exact admitted data contract and constructor requirements |
| Data component | Exact owner/index and component contract | Verify exact admitted component identity/index, not same-name field |

A wire decoder may defer a foreign reference only if later admission necessarily authenticates it. Wire deferral does not confer execution authority. Scoped admission must classify dependency owners before inspecting candidate-supplied local rows, and must fail closed on missing callback, wrong project/owner, selector, index, constructor authority, spoofed duplicated local row or unallowlisted dependency. Review whether data_info owner/length checks fully encode the constructor/component contract; strengthen only if required by normative structural identity. Reuse AllocationBudget and exact catalogue relocation for every lookup. Validate both positive and adversarial paths; no broad exception for all foreign owners.

### Debug execution mismatch before declaring publication fixed

The new source-denied regression is at telos-core/tests/core/modules/static_callable_artifact.rs:3376 (line may drift), associated_variant_family_executes_from_source_denied_provider. Read exact current fixture and expected behavior; do not change expected 42 to 0. Trace the selected associated family member and constructor target through:
1. Source checker accepted invocation (exact owner, selector, payload types, generic specialization).
2. Canonical callable/associated member and structural invocation target export.
3. Scoped import/relocation and dependency owner catalogue.
4. Executable lowering/materialization and runtime value representation.
5. Final observation/field extraction and output.

Separate a missing payload, wrong case, wrong dispatch, wrong comparison/branch, wrong static result, or output plumbing by asserting each intermediate semantic product and guest observation. A final incorrect result does not identify which layer failed. Run equivalent source-only, provider artifact + consumer source, then fully source-denied execution with the same fixture. Record expected case identity and payload at each boundary; a pass in source-only mode cannot certify portable execution. Add exact nullary/positional payload/data component and generic owner/associated family tests as indicated by actual failure.

### Qualification order

- Finish current wire/admission candidate, preserve strict local/external validation and allocation budgets.
- Resolve the observed source-denied execution mismatch with a minimal targeted regression, then verify both raw wire and real execution.
- Rerun Ecom with pinned isolated source, compatible producer/Universe and full dependency graph. Capture first failure with exact target, source and authority; fix canonical producer, not app semantics. Rerun earlier const values and Family getter even if publication advances.
- Diagnose five generic-conformance fixture failures (four const-body, one missing annotation) with exact semantic intent. If stale syntax, correct syntax retaining assertion/coverage; if language capability failure, fix owning semantic path. Confirm 12/12 on current toolchain before conformance performance gate.
- Full parser/HTTP/Ecom and source-denied controls after each meaningful boundary fix, not speculative repeated full builds before focused repro. opt.runtime.typing-authority owns separate inherited reflective failure, although both share authority principles. Track exact test versions and worktree source fingerprints.


## 2026-12-03 architecture verification

**Verdict: PARTIALLY CONFIRMED; historical first failures are substantially superseded, two portability blockers remain freshly reproduced.**

Do not treat the ticket's historical incident list as the current failure order. Concurrent T60.3/T10.2 work has moved the correctness frontier:

- associated/singleton Family owner-binding regression: focused semantic/runtime candidate passes;
- external variant-constructor authority: corrected through structural target authority/schema work;
- value-classified product specialization and selected-Family validation: focused suites pass;
- Rational nominal fingerprint collision: corrected with full stable declaration identity and focused source-denied measure pass;
- inherited generic reflection across source-denied packages: `ArtifactReceiverAuthority` now resolves the nominal prefix path; fresh regression passes 1/1;
- specialized value-indexed static data getter: semantic qualification passes and a fresh source-denied runtime regression now passes 1/1.

Two independent portability gates remain current and were freshly reproduced in this audit:

1. `open_proof_resolver_specializes_from_source_denied_provider_artifact` fails during consumer semantic compilation because `Product<Int, String>` evaluates to `StaticRaise { callable: None }` instead of resolving the provider's exported open proof goal/associated projection.
2. `portable_static_definition_descriptor_values_execute_without_source` fails the provider artifact descriptor assertion for `Generic`: the canonical program does not contain the expected `Value` operational node.

These failures survived the current nominal receiver/getter changes and should be diagnosed as their own semantic/artifact contracts. Do not reopen superseded constructor, Rational, nominal receiver or getter incidents as candidate root causes without new evidence.

The last qualified Ecom run failed on the fiscal static getter before the latest focused getter runtime pass. Full Ecom has not been rerun after that correction, so its current first failure is unknown. Record the next Ecom run only after the two focused source-denied blockers are understood or when it is needed to discover an independent package blocker; do not use failed debug timings for optimization ranking.

No new focused optimization ticket is created for the open-proof or descriptor failures yet because this audit has reproduced symptoms but has not established independent architectural root causes. Keep them under opt.semantic.package-correctness-blockers until diagnosis identifies the owning semantic/import/export invariant.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/ide/inference/README.md](../../plans/optimization/ide/inference/README.md)
- [optimization/ide/inference/universe-publication.md](../../plans/optimization/ide/inference/universe-publication.md)
- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
