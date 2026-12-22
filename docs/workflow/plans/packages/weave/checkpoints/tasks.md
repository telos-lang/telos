# Atomic implementation tasks

W00–W42 are local execution steps under [T0220](../../../../tasks/open/weave.composable-api-migration.md). The [WEAV001 program](../../../../../implementation/WEAV001-composable-behavior-api/WEAV001-PROGRAM.md) owns the implementation lifecycle. The source now extends beyond the initial W11 slice, as recorded in the [package handoff](../../../../../../packages/weave-composable-api/docs/HANDOFF.md). Source presence does not certify the current package. Record focused evidence or an explicit blocker for each step. Cross-crate failures belong to their owning subsystem.

| ID | Deliverable | Dependencies / acceptance | Owner |
|---|---|---|---|
| W00 | Record HEAD/dirty state, verify.sh results, toolchain provenance | C0; no source edit  | [T0220] |
| W01 | Inventory all exports, constructors, selectors, consumers, fixtures | C0; migration matrix  | [T0220] |
| W02 | Re-read focused normative specs and Universe APIs | C0; reconcile ongoing changes  | [T0220] |
| W03 | Cache attachment isolation regression and fix | W00; same typed result cannot leak  | [T0220] |
| W04 | Bound memo epochs and define clear/reset/invalidation | W03; retention tests  | [T0220] |
| W05 | Encapsulate cache, registry and observation backing state | W03; immutable snapshots/control  | [T0220] |
| W06 | Bound multimethod cache including failed/ambiguous routes | W00; resource test  | [T0220] |
| W07 | Contract applicability tri-state and strict diagnostics | W00; overload tests  | [T0220] |
| W08 | Retry safety, structured cause and shared classification | W00; mutation/error tests  | [T0220] |
| W09 | Validate backoff/token arithmetic/scope/state limits | W08; deterministic clock  | [T0220] |
| W10 | Direct intercepting wrapper functions | W02,W03; explicit S proof  | [T0220] |
| W11 | Direct transforming functions | W02; map result evidence  | [T0220] |
| W12 | Direct constructors, default clock, simple MemoRule/Retry | W10; injection retained  | [T0220] |
| W13 | Mutating method naming and query purity | W05; compatibility selectors  | [T0220] |
| W14 | Generic decorator representation probe and chosen contract | W10,W11; no Any/Dynamic  | [T0220] |
| W15 | Binary compose and outer-first weave | W14; order and type laws  | [T0220] |
| W16 | Heterogeneous variadic composition | W15; pack/type-map proof or explicit block  | [T0220] |
| W17 | Reusable configuration and explicit shared resources | W03,W14; independent targets  | [T0220] |
| W18 | Lower snake_case attributes and compat migration | W01,W02; metadata/identity tests  | [T0220] |
| W19 | Typed duration/rate configs and static validation | W18,W09; const/artifact probes  | [T0220] |
| W20 | Shared declaration/proxy policy adapters and parity | W03,W08,W19; no duplicate semantics  | [T0220] |
| W21 | Spy/Stub/Mock/Recorder constructors and reports | W05,W10; runtime/negative tests  | [T0220] |
| W22 | Exact Method/family typed stub and contract registration | W07,W02; acquisition proof  | [T0220] |
| W23 | Variadic Multimethod.on/call | W06,W02; 4+ args, no fixed-arity API  | [T0220] |
| W24 | Registry diagnostics, registration invariants | W05; duplicate/ambiguity tests  | [T0220] |
| W25 | CommandBus/EventBus and associated typed Result | W24,W02; checked registration  | [T0220] |
| W26 | Mirror viewer consistency, compatibility reports | W02; authority/oracle  | [T0220] |
| W27 | Active inspector modes, budget/redaction | W05,W26; effects explicit  | [T0220] |
| W28 | Capability/delegation and Send convenience | W02,W10; closed authority  | [T0220] |
| W29 | Functional domain layout and export tiers | W01,W10–W28 applicable; imports  | [T0220] |
| W30 | Tests root/fixture/benchmark migration, testkit decision | W29; Archon validation  | [T0220] |
| W31 | Foundational Pack/Attempt/Lru ownership review | W02; coordinate Universe/collections  | [T0220] |
| W32 | Canonical examples, TelosDoc, docs and general style proposal | W12,W18,W29; no builder in docs  | [T0220] |
| W33 | Downstream migration and legacy compatibility review | W01,W32; no unapproved removals  | [T0220] |
| W34 | Full source/incremental/artifact matrix | W20,W33; ATTR001 release gate  | [T0220] |
| W35 | Perf/resource benchmark comparison and release report | W34 or scoped baseline; evidence  | [T0220] |

Do not make all dependencies a waterfall: W10–W13, W18 and safe W21/W24/W26 can advance while generic composition/compiler work is blocked. W29 can stage domain moves in separately reviewed batches. Preserve unrelated dirty files; no commit/push without instruction.

## Additional decomposition from gap closure

| ID | Deliverable | Acceptance |
|---|---|---|
| W36 | Reconcile ordinary explicit-S Proxy source/spec | W02; prove external creator surface, no Dynamic or private expansion  | [T0220] |
| W37 | Implement exact module function export/re-export migration | W10/W11/W29; root and domain imports, selector overload tests  | [T0220] |
| W38 | Resolve Recorder/Spy root collision | W21/W29; old domain path, new instrument, explicit compatibility  | [T0220] |
| W39 | In-flight memo invalidation and precise counters | W04; stale reinsert regression  | [T0220] |
| W40 | Observation sink failure and capture semantics | W05/W21; original failure preserved, limits and redaction  | [T0220] |
| W41 | Typed config defaults and managed attachment interface | W12/W17; one management form, no raw state  | [T0220] |
| W42 | Create and execute case-level matrix | All; verification/case-matrix.md evidence  | [T0220] |

The original dependency order placed W36 before ordinary wrapper release and W37/W38 before the root export switch. W39/W40 carry correctness requirements. The current source and recorded verification limits are described in T0220.

[T0220]: ../../../../tasks/open/weave.composable-api-migration.md

## Execution update — 2026-12-05

- **Historical W11 — IN PROGRESS / PARTIAL / UNVERIFIED.** A namespace-adjusted copy now exists at `packages/weave-composable-api`. It adds `catching` and `deferring` direct functions over explicit protocol surfaces, publishes both from the package root, and documents their result and delivery behavior with TelosDoc. The initial execution plan is [WEAV001.C1.P1](../../../../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1.P1-direct-result-transformations.md).
- **W02 — targeted re-read completed for this slice.** The accepted proxy, transformation, interception and TelosDoc contracts plus the live Universe APIs were read before authoring the wrappers. This does not complete the package-wide C0 inventory.
- **Historical W00 / W-C0 — OPEN.** No verification, test, example or benchmark command was run for the copy. The focused source-level behavior and mapped-surface evidence remain to be acquired before W11 can be accepted.

The later source and verification limits are recorded in the [candidate handoff](../../../../../../packages/weave-composable-api/docs/HANDOFF.md) and [planning status](../STATUS.md). The initial execution record above describes the first slice.

## Related authority

W11 starts in [WEAV001.C1.P1](../../../../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1.P1-direct-result-transformations.md). W18–W20 use the [ATTR001](../../../../../implementation/ATTR001-attributes/PROGRAM.md) declaration contracts. W21 and W30 coordinate with [TEST004](../../../../../implementation/test/TEST004-testing-foundation/PROGRAM.md) for testkit ownership. W31 coordinates foundational collection ownership with [COLL007](../../../../../implementation/COLL007-universe-collections/PROGRAM.md). Package-specific acceptance remains in [T0220].
