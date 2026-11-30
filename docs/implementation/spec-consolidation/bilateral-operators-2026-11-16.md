# Bilateral operator consolidation — migration audit

Status: **non-normative evidence**, 2026-11-16. Applies to the `next` branch.

## Purpose and authority

This audit reconciles the complete former proposal pair
`docs/work/history/buildwork/ratified/operators.md` (415 lines) and
`docs/work/history/buildwork/ratified/reflected-operators.md` (1,184 lines).
They are migration inputs, not competing authorities.
Accepted semantics are owned by
[`bilateral-operators.md`](../../spec/lang/dispatch/bilateral-operators.md),
[`operators.md`](../../spec/lang/traits/operators.md),
[`ordering.md`](../../spec/lang/traits/ordering.md),
[`unsupported.md`](../../spec/lang/intrinsics/unsupported.md),
[`route-sets.md`](../../spec/lang/dispatch/route-sets.md),
[`selectors.md`](../../spec/lang/dispatch/selectors.md),
[`typed-dispatch.md`](../../spec/lang/dispatch/typed-dispatch.md), and
[`interception.md`](../../spec/lang/dispatch/interception.md).
The assignment is preservation, not design amendment.

## Rule-by-owner matrix

`C` means current accepted, `S` superseded, `F` preserved future,
`H` historical/examples only. The matrix groups related IDs but accounts for
all rule IDs listed by the two old normative summaries.

| Source rule IDs or subject | Status | Single canonical owner / disposition |
|---|---|---|
| OPERATOR-EXACT-SELECTORS; OP-REFLECTED-SELECTOR | C | dispatch/selectors.md (exact identity); bilateral-operators.md (orientation pairing) |
| OPERATOR-REGISTRY | C, S partly | bilateral-operators.md owns compiler registry; same-selector `<=>` strategy is superseded |
| OP-TRAIT-DIRECT; OP-TRAIT-REFLECTED; OP-REFLECTED-TRAIT; OP-HETEROGENEOUS | C | traits/operators.md, heterogeneous direct/reflected capabilities |
| OP-TRAIT-OUTPUT; OP-TRAIT-LAW; OP-CONFORMANCE-TOTAL | C | traits/operators.md, output coverage and semantic refusal law |
| OP-REFLECTED-ORDER | C | bilateral-operators.md, original operand roles preserved |
| OP-REFLECTED-SUBCLASS-FIRST | C | bilateral-operators.md, candidate orientation priority |
| OP-PROBE-NO-ENTRY; OP-PROBE-NO-ARM | C | bilateral-operators.md, absent/inadmissible candidate declines |
| OP-PROBE-SELECTED-ARM; OP-ROUTE-DECLINE; OP-ROUTE-NO-FALLTHROUGH | C | bilateral-operators.md owns orientation orchestration; intrinsics/unsupported.md owns actual control transfer |
| OP-DECLINE-CONTEXT; OP-DECLINE-NONLOCAL; OP-DECLINE-INTERNAL | C | intrinsics/unsupported.md exclusively |
| OP-ERROR-SEPARATION; exhausted candidates | C | intrinsics/unsupported.md and diagnostic/bottom-errors.md |
| OP-STATIC-PROOF; OP-STATIC-REJECT; OP-PROOF-NOT-ROUTE | C | bilateral-operators.md, static proof and dynamic orientation independence |
| OP-DIRECT-BOUND-RESULT; OP-RESULT-DIRECT; OP-RESULT-REFLECTED | C | bilateral-operators.md, single site result from proof |
| OP-RESULT-BILATERAL; OP-REFLECTED-STATIC-SUB | C | bilateral-operators.md, `OR <: OD` when both statically established |
| OP-REFLECTED-CHECKED; OP-RUNTIME-RESULT | C | bilateral-operators.md result invariant; typed-dispatch.md owns checked boundary |
| OP-EXPLICIT-SEND | C | bilateral-operators.md distinction; intrinsic explicit-send refusal in unsupported.md |
| OP-ORDERING-SAME-SELECTOR | S | contradicts accepted ORD-REFLECTED-FROM in traits/ordering.md |
| Comparison, equality, unary/logical exclusions | C | ordering.md, equality.md, and bilateral-operators.md registry boundary |
| Ordinary route specificity, generics, argument checks | C | dispatch/route-sets.md; do not duplicate in operator specification |
| Reflection, proxies, interception, DispatchWorld | C | bilateral-operators.md boundary; authoritative dispatch owners supply general law |
| Runtime optimization and diagnostics | C | bilateral-operators.md, ordinary typed-dispatch and diagnostic rules |
| Unary operator associated `Output` generalization | F | traits/migration-status.md; not accepted by this consolidation |
| Source line numbers, stale implementation checklist, overlapping examples | H | Git history; not normative and no independent semantic rule |

## Source-state cross-check (not normative authority)

Inspected at `next` on 2026-11-16:

- `telos-semantic/src/bilateral.rs`: central registry uses distinct `from`
  reflected slots, including `<=>`, with identity result transformation.
  Planner distinguishes admitted, refuted and residual orientations and
  records invalidation dependencies.
- `telos-core/src/compiler/lib/expr.rs`, `compile_bilateral_binary`:
  lowers from `binary_operator_spec`, evaluates operands into scratch slots,
  uses published orientation plans, and emits `ValidateOrdering { reverse: false }`.
- `telos-core/src/vm/dispatch.rs`: `BilateralPreferReflected`,
  `TryInvokeExact`, private probe ownership, and `RaiseUnsupported`
  remain active. `JumpIfUnsupported` is a decodable but retired no-op.
- `telos-semantic/tests/semantic/capabilities/bilateral_plans.rs`:
  source tests cover RHS subtype priority, direct/reflected candidate plans,
  dynamic residual orientations, result expectations, and proof invalidation.

**Implementation distinctions requiring further certification:**

1. The VM's reflected-first test also considers the reflected method's
   defining class, while the abstract specification describes an applicable
   reflected candidate. Verify the exact equivalence/intent rather than
   silently changing the accepted ABI.
2. The semantic plan test for two statically found routes with incompatible
   concrete outputs records a runtime-checked reflected result. The accepted
   rule `OR <: OD` requires checker rejection when both outputs are
   statically established. Determine whether that fixture is intentionally
   residual, or is outstanding implementation lag.
3. The active private decline path is implemented, but no full Rust/Universe
   gate was run as part of this documentation audit.
4. Verify no artifact compiled under an old same-selector comparison rule
   silently acquires new semantics; artifact compatibility is a separate
   compiler/ABI concern.

## Deletion and closure gate

**Specification consolidation: closed; implementation certification: open.**

- G1/G2: every surviving rule ID from both proposals has the single owner
  listed above; the optional future unary-output idea is explicitly
  non-normative in trait migration status.
- G3: the current semantic registry, compiler lowering, VM probe path and
  focused semantic fixtures were inspected on `next`. No tests were executed
  for this documentation-only change; the two implementation discrepancies
  above remain tracked.
- G4/G8: no unique active rule remains in the old operator proposals;
  both old files were deleted rather than retained as competing authorities.
- G5/G6: the original `docs/spec/` scan, all 119 `docs/work/history/buildwork/` pages,
  and all 63 `docs/specs/` pages were searched for direct Markdown links
  to the old pair. The one live dispatch-reflection handoff link was updated.
  Historical implementation references may retain old filenames as evidence.
- G7: future unary `Output` generalization has a dedicated non-normative
  owner. The old comparison reversal is superseded, not silently copied.
- G9/G10: the deletion and reference rewrites were committed to `next`,
  with no Telos runtime/compiler source edits and no semantic redesign.

Open compiler certification tasks are recorded above and **are not** a
reason to restore either removed proposal file.
