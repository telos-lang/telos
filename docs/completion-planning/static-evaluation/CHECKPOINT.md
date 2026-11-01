# Static callable execution through measure and semver

status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED

The active contract is [C00](C00-static-callable-execution-integration-contract.md),
`~/.claude/plans/replicated-sprouting-fern.md` (M0–M8), and the
[inherited handoff](HANDOFF-static-callable-execution-2026-11-01-2.md).
The 2026-11-01 continuation started on `main` at
`244977a51b95cba2e2a67d8a4d317ca6f6ab172c` with existing uncommitted work.
The user authorized an architect with parallel GPT-6 Luna Extra High workers,
superseding the earlier inline-only restriction. Cargo validation is serialized.

## Acceptance state

| Work | State | Evidence or remaining gate |
| --- | --- | --- |
| M5: generic static quantity algebra | Focused compiler proof passed | Reduced `Quantity<Force, Rational>`, magnitude `Rational(15000, 1)`, exact callable, specialization and conformance evidence |
| M6: runtime materialization | Exact probe passed; refreshed package runtime pending | Exact generic types and Closed recipes retained; direct execution prints `15000`; source-free slot regression now passes |
| M7: source-denied callable execution | Helper gate passed; measure blocked | Helper boundary retained; imported constants now resolve, but formal queries require source-free dependency leaves |
| M8: catalog migration | Prepared, unapplied | 88 bindings in 11 modules; seven unsupported bindings excluded; prerequisite runtime and source-denied gates remain open |
| Semver | Implemented, focused tested | Refreshed check/run, 7/7 runtime cases, static consumer, 22 static/runtime agreement outputs, and source-denied Rust regression pass |
| Public String byte operations | Focused static/runtime tests passed | UTF-8 byte access, bounds, valid slicing and invalid slicing |

## Established contracts

- Ordinary checking owns callable identity, specialization, dispatch and proofs.
  The evaluator consumes those products without resolving candidates again.
- Source and artifact execution use checked callable programs and explicit
  evaluator frames. Logical operations remain lazy; derived evidence is retained.
- Public artifact entries require a declared static contract. Reachable helpers
  remain implementation dependencies, and cannot authorize direct consumer calls.
  Namespace visibility does not change that boundary.
- Imported callable programs retain immutable parent authority. Workspace bodies
  cannot replace it. Match rows retain the exact checked match/arm identity.
- Registered native leaves use exact `ConstNativeRegistry` authority. The native
  catalog's ordinary runtime contract cannot deny an authorized registry leaf.
- Artifact export requires Reduced constants and remains fail-closed.
- Covering declaration/impl parameter aliases remain distinct target coordinates.
  Both may forward the same checker-selected source assumption; method-local
  conformance requirements remain distinct from owner requirements.

## Architectural decisions in this continuation

1. Runtime body lowering, caller forwarding and callee recipes share one
   compiler evidence-layout builder. This removed independent constructors but
   did not alone fix the package crash.
2. A source-free generic regression proves the remaining slot defect: sorting
   keys containing store-local `TypeId`s changes producer `Kind, Kind, Like`
   into consumer `Kind, Like, Kind`. The approved semantic correction assigns
   slots from the transported constraint sequence, retaining exact-key lookup
   and first-occurrence deduplication. Composition preserves lexical order.
   The semantic relocation regression and source-free generic runtime regression
   now pass with this correction.
3. Direct `VM::run_compiled` compiles providers before consumers, matching
   production package capture. Detached conditional methods are then available
   when consumer compilation needs them. The exact M6 probe passes using one
   canonical-image analyzer/VM authority.
4. Dependency data/enum contracts remain owned by authenticated upstream
   generations. Static graph import and runtime descriptor projection use a
   borrowed, local-first lookup by exact identity. They retain the receiving
   type/static stores, package metadata roots and allocation transactions.
   Missing dependency authority remains an error. Foreign contracts are not
   duplicated into package wire payloads.
5. Source-denied `gravity` and `mass` have unresolved callee names before a static
   frame is entered. Imported alias resolution consulted only source-derived
   binding catalogs. Catalogs now seed from the immutable external
   `ModuleStaticBindingIndex` before source catalogs, preserving imported runtime
   binding state and limiting alias mutation/publication to owned source modules.
6. Imported constant binding types use relocated `authority.result_type` when
   source-only `checked.result_type` is absent.
7. The next measure blocker is an exact `StaticConstant(gravity)` dependency on
   imported `StaticConstant(mps2)`. Artifact manifests intentionally omit
   per-constant query roots. The approved correction lets formal queries borrow
   the immutable generation's aggregate static-constant authority and fingerprint
   its exact Reduced product. It must not synthesize query roots or accept a
   mutable source table as imported authority.
8. Public `String.byteCount`, `byte(at:)` and `byteSlice(_,_)` remain `const native`
   declarations backed by the existing runtime kernels and exact native registry.
   Source-bodied instance wrappers would violate `const.no-static-receiver`.

## Verification acquired

- The inherited exact M5 compiler proof passed, selecting one test. It asserts
  the `Quantity.*(_)` target; `K=Mass`, `N=Rational`, `R=Acceleration`; and
  `Mass |= ProductKind<Acceleration>` with associated `Output=Force`.
- The canonical-image exact M6 materialization test passed in 25.64 seconds,
  including VM execution and the final `15000` output.
- The focused semantic `static_callable_execution` suite passed 18 tests.
- The runtime public String byte regression passed one selected test.
- The private-helper source-denied package-chain test passed one selected test.
  Direct calls to private helpers remain inaccessible; ordinary public helpers
  still produce only `static.callee-not-const` across the static boundary.
- Semver refreshed-tool package check/run, runtime testing (7/7), static consumer
  check/run and static-semantics check/run pass. The latter prints 22 `true`
  lines: 11 static results and agreement with 11 independent runtime computations.
- An explicit measure runtime artifact rebuild succeeded. Its runtime target
  still crashed before reporting cases (`expected data object, found object`).
  The new source-free generic test reproduces the same failure in 3.85 seconds.
- Semver's source-denied consumer passes exact Reduced value/type assertions,
  load and execution with the full expected provider/consumer output.
- The semantic constraint-order relocation regression and borrowed-contract
  exact-identity regression each pass one selected test.

Temporary diagnostic tracing was removed after locating the owning defects.
`git diff --check` passed at the latest coherent edit boundary. No commits or
pushes were made. Current focused logs are in `/tmp/telos-*-current.log` and
`/tmp/telos-*-trace*.log`; final evidence will be retained in this directory.

## Deferred work and verification

The source-backed Universe support closure still has unresolved-name diagnostics.
The active package gates use canonical artifact authority; compiler error checks
were not weakened. No clean-predecessor baseline classification was attempted.

Workspace suites, clippy, documentation builds, formatting, package sweeps,
release certification, C00 cold/warm equivalence and incremental invalidation are
deferred. No `cargo fmt` is permitted in this task.

## Next action

Complete the two owning measure corrections, then run the exact source-denied
measure/semver and generic runtime regressions. Rebuild only `telos-cli` and
`archon`, refresh the canonical Universe, and run the measure and semver package
gates. Apply the prepared M8 patch only after runtime/materialization and
source-denied prerequisites pass. Record each unsupported binding in
`packages/measure/SKELETON-STATUS.md`, then finish the walkthrough and handoff.
