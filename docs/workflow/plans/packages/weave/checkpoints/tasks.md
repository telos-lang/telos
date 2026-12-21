# Atomic implementation tasks

Task IDs are local to this workspace, not canonical docs/tasks IDs. W11 is in progress as recorded below; all other tasks remain planned. Each item requires implementation, focused tests and documented status or explicit blocker. For confirmed cross-crate failures, create/link canonical atomic tickets under docs/tasks.

| ID | Deliverable | Dependencies / acceptance |
|---|---|---|
| W00 | Record HEAD/dirty state, verify.sh results, toolchain provenance | C0; no source edit |
| W01 | Inventory all exports, constructors, selectors, consumers, fixtures | C0; migration matrix |
| W02 | Re-read focused normative specs and Universe APIs | C0; reconcile ongoing changes |
| W03 | Cache attachment isolation regression and fix | W00; same typed result cannot leak |
| W04 | Bound memo epochs and define clear/reset/invalidation | W03; retention tests |
| W05 | Encapsulate cache, registry and observation backing state | W03; immutable snapshots/control |
| W06 | Bound multimethod cache including failed/ambiguous routes | W00; resource test |
| W07 | Contract applicability tri-state and strict diagnostics | W00; overload tests |
| W08 | Retry safety, structured cause and shared classification | W00; mutation/error tests |
| W09 | Validate backoff/token arithmetic/scope/state limits | W08; deterministic clock |
| W10 | Direct intercepting wrapper functions | W02,W03; explicit S proof |
| W11 | Direct transforming functions | W02; map result evidence |
| W12 | Direct constructors, default clock, simple MemoRule/Retry | W10; injection retained |
| W13 | Mutating method naming and query purity | W05; compatibility selectors |
| W14 | Generic decorator representation probe and chosen contract | W10,W11; no Any/Dynamic |
| W15 | Binary compose and outer-first weave | W14; order and type laws |
| W16 | Heterogeneous variadic composition | W15; pack/type-map proof or explicit block |
| W17 | Reusable configuration and explicit shared resources | W03,W14; independent targets |
| W18 | Lower snake_case attributes and compat migration | W01,W02; metadata/identity tests |
| W19 | Typed duration/rate configs and static validation | W18,W09; const/artifact probes |
| W20 | Shared declaration/proxy policy adapters and parity | W03,W08,W19; no duplicate semantics |
| W21 | Spy/Stub/Mock/Recorder constructors and reports | W05,W10; runtime/negative tests |
| W22 | Exact Method/family typed stub and contract registration | W07,W02; acquisition proof |
| W23 | Variadic Multimethod.on/call | W06,W02; 4+ args, no fixed-arity API |
| W24 | Registry diagnostics, registration invariants | W05; duplicate/ambiguity tests |
| W25 | CommandBus/EventBus and associated typed Result | W24,W02; checked registration |
| W26 | Mirror viewer consistency, compatibility reports | W02; authority/oracle |
| W27 | Active inspector modes, budget/redaction | W05,W26; effects explicit |
| W28 | Capability/delegation and Send convenience | W02,W10; closed authority |
| W29 | Functional domain layout and export tiers | W01,W10–W28 applicable; imports |
| W30 | Tests root/fixture/benchmark migration, testkit decision | W29; Archon validation |
| W31 | Foundational Pack/Attempt/Lru ownership review | W02; coordinate Universe/collections |
| W32 | Canonical examples, TelosDoc, docs and general style proposal | W12,W18,W29; no builder in docs |
| W33 | Downstream migration and legacy compatibility review | W01,W32; no unapproved removals |
| W34 | Full source/incremental/artifact matrix | W20,W33; ATTR001 release gate |
| W35 | Perf/resource benchmark comparison and release report | W34 or scoped baseline; evidence |

Do not make all dependencies a waterfall: W10–W13, W18 and safe W21/W24/W26 can advance while generic composition/compiler work is blocked. W29 can stage domain moves in separately reviewed batches. Preserve unrelated dirty files; no commit/push without instruction.

## Additional decomposition from gap closure

| ID | Deliverable | Acceptance |
|---|---|---|
| W36 | Reconcile ordinary explicit-S Proxy source/spec | W02; prove external creator surface, no Dynamic or private expansion |
| W37 | Implement exact module function export/re-export migration | W10/W11/W29; root and domain imports, selector overload tests |
| W38 | Resolve Recorder/Spy root collision | W21/W29; old domain path, new instrument, explicit compatibility |
| W39 | In-flight memo invalidation and precise counters | W04; stale reinsert regression |
| W40 | Observation sink failure and capture semantics | W05/W21; original failure preserved, limits and redaction |
| W41 | Typed config defaults and managed attachment interface | W12/W17; one management form, no raw state |
| W42 | Create and execute case-level matrix | All; verification/case-matrix.md evidence |

W36 blocks ordinary wrapper release, not direct transforming prototypes. W37/W38 must precede canonical root export switch. W39/W40 are correctness work, not cosmetic refactors.

## Execution update — 2026-12-05

- **W11 — IN PROGRESS / PARTIAL / UNVERIFIED.** A namespace-adjusted copy now exists at `packages/weave-composable-api`. It adds `catching` and `deferring` direct functions over explicit protocol surfaces, publishes both from the package root, and documents their result and delivery behavior with TelosDoc. The detailed execution plan is [WEAV001.C1.P1](../../../../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1.P1-direct-result-transformations.md).
- **W02 — targeted re-read completed for this slice.** The accepted proxy, transformation, interception and TelosDoc contracts plus the live Universe APIs were read before authoring the wrappers. This does not complete the package-wide C0 inventory.
- **W00 / W-C0 — OPEN.** No verification, test, example or benchmark command was run for the copy. The focused source-level behavior and mapped-surface evidence remain to be acquired before W11 can be accepted.
