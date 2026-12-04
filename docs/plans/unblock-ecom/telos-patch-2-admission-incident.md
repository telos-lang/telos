# IMPLEMENTATION INCIDENT

## Current ruling and next action — 2026-12-04

This entry supersedes the earlier December 4 status and the open plan/live-tree
conflict below. The trace remains evidence; the user's ruling resolves its
checker-scope question.

Patch 2 is authorized to add exact case-local Eq semantic authority for `==`
and carry it through portable admission. `!=` remains a normal `Any.!=` send
with dynamic-boundary status. Do not use Eq to synthesize `!=` authority.

The narrow parent approval for a `DynamicBoundary` enclosing match result
applies only when the case operation and both operands are Ready, causal flags
are clean, the operands are distinct, and persisted proof validates the exact
arm and candidate. It does not cover
`Blocked(UnknownType(DynamicMessageSend))` or `Invalid`, `Blocked`, or
`Cancelled` match states.

The checker now issues case-local authority for the canonical Eq `==` member;
`!=` remains an ordinary dynamic `Any.!=` send. The focused semantic, artifact,
and compiler regressions each passed. The direct comparison disassembly emits
`GetLocal(4)`, `GetLocal(6)`, then `InvokeCaseTraitRequirement` at IP 28 with
slot 0, case local 2, and variant 0. A separate `forward<T>` probe emits
`GetLocal(1)` then `InvokeResolvedAssociated` at IP 1 with arity 1, targeting
the exact `identity(_)` module behavior and carrying a recipe for parameter 0
as `Template(Base { pool: 10, node: 2092 })`.

A hostile source-free mutation that retargets the Eq certificate to a different
Ready Bool expression still passes `SemanticWorldV4::validate` (`Ok(())`). The
V50 expression row has no operator kind, so portable operator-to-expression
binding remains unresolved. The user has been asked whether Patch 2 should add
V51 expression-keyed operator evidence and reject older Eq certificates
without it.

The actual Ecom `matchesOrder` probe passed 1/1 in 372.76 seconds. Its Equal
arm emits two `InvokeResolvedAssociated` calls to the exact
`query.<module-behavior>.evaluate(_,on)` target, each with arity 2, then
`InvokeCaseTraitRequirement { slot: 0, case_local: 3, variant: 2 }`. Both
semantic specializations bind the same `evaluate` type parameter to
`TypeId(10025)`; the runtime recipes carry `Template(Base { pool: 10, node:
3045 })` for the Equal arm. Runtime has a narrow callee-result boundary for
resolved calls with nonempty generic recipes. It checks a declared direct
type-parameter result against the callee frame environment, but no hostile
wrong-result regression was found. The recipe's `T = S` binding is not yet
tied to the semantic specialization and exact case rigid in portable
validation. Those checks remain open under §12.2. No package build has run
since this continuation; the latest recorded build stopped before test
discovery. The Ecom runtime suite remains unrun, and capture remains `Reject`.

Next, resolve the V51 operator-evidence ruling, complete §12.2 target,
argument, specialization, and return-integrity checks, then run the package
build and named Ecom gates. Keep capture closed until every plan gate passes.

## Current continuation — 2026-12-04

This update supersedes the 2026-12-03 status below; older incident details are
retained as history. The worktree is on `feat/const-data` at base
`b9b14d43d9b208d68adf775fd06b6d9619987e95`.

The direct `case_provenance` suite selected 10 tests and passed all 10. The
hostile generic return-integrity test passed 1/1. Prior recorded evidence also
shows the formal source-denied fixture and its 11-case rejection matrix passed.
Production capture remains `Reject`.

A fresh debug Archon discriminator reached Ecom canonical publication, then
stopped because `match_ready=false`. The case operation and its left and right
operands were Ready, their causal flags were clean, the operands were distinct,
and the artifact retained the exact match-arm and candidate proof. The user
ruled that a `DynamicBoundary` enclosing match result is admissible when those
conditions hold and the persisted proof validates that exact arm and
candidate. `Invalid`, `Blocked`, and `Cancelled` match states remain outside
this allowance. Apply that narrow rule before running the Ecom tests; those
tests have not run yet.

The fresh debug Archon and `telos-cli` build passed in 90 seconds. The release
LTO rebuild was canceled after about 10 minutes and remains unverified.

## Ecom trace and plan conflict — 2026-12-04

This continuation supersedes the earlier December 4 Ecom status above. The
package build stops before test discovery; the Ecom test suite is unselected.
No capture or Ecom test artifact was admitted. Temporary diagnostics were
removed after collecting this trace.

In `matchesOrder`, match arm 2 (`Equal`) and arm 3 (`NotEqual`) each have Ready
operands of the same generic type. Direct `==` and `!=` dispatch returns
`Missing { visited_owners: [] }` even though `ActiveCaseWitness` records
`Predicate::Equal` and `Predicate::NotEqual`, respectively. Recursive `And`
and `Or` calls return their declared `Bool` result.

The persisted `CaseTraitDispatch` product and checker helper cover ordering
operators only. Plan §12.1 treats Eq/NotEq issuance by Patch 1 as a prerequisite,
then directs Patch 2 not to broaden checker coverage. The live trace conflicts
with that premise; a principal ruling is required before implementation
proceeds. This record does not authorize an Eq/NotEq checker change. The
approved narrow `DynamicBoundary` allowance applies to the enclosing match
result only when the operation and operands are Ready, causal flags are clean,
the operands are distinct, and persisted proof validates the exact arm and
candidate. It does not cover
`Blocked(UnknownType(DynamicMessageSend))`; production capture remains `Reject`.

## Current continuation state — 2026-12-03

The implementation now runs from `/Users/altunhasanli/telos-lang/.worktrees/const-data`
at working-tree HEAD `a317f69407d566a4b3526d07e687e93c4fe5e117`. This update
supersedes conflicting observations below. Both package and formal-image
admission now run core prototype structure, CFG and stack preflight before
`validate_case_trait_sites`; the same callable-local case proof runs in both
routes. The former source-span authorization is gone. The production capture
guard remains in `telos-core/src/artifact/capture.rs`.

The focused suite
`RUSTFLAGS='' cargo test -p telos-core --lib case_provenance -- --nocapture`
selected 8 tests and passed. The separate formal malformed-structure test
`RUSTFLAGS='' cargo test -p telos-core --lib formal_admission_rejects_malformed_prototype_structure -- --nocapture`
selected 1 test and passed. `git diff --check` passed. These tests establish a
package-route direct positive and hostile rejection coverage, plus structural
preflight. They do not establish a formal-route positive or source-free
execution.

The current blockers are narrower than the original incident. The positive
package fixture uses `analyze_single_module` and does not provide loaded P7
metadata for formal-image admission; a valid formal positive still needs a
real P7-backed fixture. The compiler-aware package builder reaches the retained
capture guard, and no source-free direct-case construction route was found
without capture. The old `validate_case_witness_control_flow` and the new case
provenance CFG analysis also remain separate. Generic `evaluate<T>` transfer,
the Ecom call trace, and return-integrity evidence remain unverified.

Request an architectural decision on either a legitimate test-only source-free
artifact construction path or a written gate-order amendment, and on how to
consolidate the two CFG analyses. Keep production capture closed until the
amended acceptance sequence is fully supported by evidence. No generic-call or
Ecom runtime test has run.

## 1. Identity

- Program/checkpoint: Unblock Ecom, Patch 2 (no numbered checkpoint exists in this checkout).
- Plan: `telos-patch-2-luna-implementation-plan.md`, sections 10–12.
- Repository: `/Users/altunhasanli/telos-lang/.worktrees/const-data`.
- Branch and starting revision: `feat/const-data`, `39ca40ee14ec04ee667f58692b56f1d3bfaa2326`.
- Current working-tree HEAD: `a317f69407d566a4b3526d07e687e93c4fe5e117`.

## 2. Escalation trigger

The plan's assumed admission prerequisites differ between the two admission paths. The current partial implementation also has two case-control-flow interpreters despite the plan requiring one generalized interpretation. Package owner authority and executable return-type integrity are cross-layer contracts; changing them requires an architectural decision.

## 3. Required invariant

Plan sections 10–11 require validated structural control flow, stack/local bounds and exact callable ownership before case provenance authorizes an executable. Section 12 requires an independently established executable callee return-integrity contract before generic result transfer. Capture must remain closed until the required proofs and tests pass.

## 4. Expected architecture

Both admission routes run the same source-free semantic-site and live operand-provenance proof after their prerequisites. The proof generalizes the existing case-witness control-flow logic; source spans are not authority. A call result obtains correlated type authority only from the exact target, argument mapping, specialization and a sound result contract.

## 5. Observed behavior

`validate_executable_image` runs `validate_prototype_owners` and `validate_prototypes` before case validation. `validate_package_executable_image` runs wire `validate_structure` but no corresponding core prototype-owner, CFG or stack validation before case validation. The partial new module implements its own case dataflow while `validate_prototypes` still invokes `validate_case_witness_control_flow`.

`prepare_checked_return_boundary` installs a return check for `ExecutableSendSite::Checked`; `Proven` returns no caller boundary. `finalize_frame_return` checks only a stored boundary. Actual `evaluate<T>` bytecode and call route remain unobserved; the declared result alone is insufficient to prove hostile executable return integrity.

## 6. Minimal reproduction

Read-only inspection: compare `validate_package_executable_image` and `validate_executable_image` in `telos-core/src/artifact/validate.rs`, then trace `validate_prototypes`, `validate_case_witness_control_flow`, `case_provenance::validate_case_trait_sites`, and VM `prepare_checked_return_boundary`/`finalize_frame_return`.

The first disassembly run was interrupted after it began refreshing shared Universe state. With `TELOS_UNIVERSE_ARTIFACT=''` and `TELOS_UNIVERSE_STATE=/tmp/telos-patch2-probe-state`, the direct comparison emitted `GetLocal(1)` at 0, copied the scrutinee to local 2 at 1–3, tested local 2 at 9–11, projected payload slots 0 and 1 at 12–19, committed them to locals 4 and 6 at 20–25, and loaded those operands before `InvokeCaseTraitRequirement { slot: 0, case_local: 2, variant: 0 }` at 26–28. The same run failed before Ecom disassembly with `ProjectNotExecutable("examples/ecom/Archon.toml")` because that manifest is a library. Consult the current handoff for the corrected retry. A generic fixture `forward<T>(value: T) -> T { identity(value) }` emitted `GetLocal(1)` at 0 and `InvokeResolvedAssociated` at 1, with positional arity 1 and a call-environment recipe attached at that IP. Its recipe names the synthetic module-behavior `identity(_)` callable and binds that callable's parameter 0 to `Template(Base { pool: MetadataPoolId(10), node: TypeNodeId(2095) })`; the displayed send-site map was empty. These pool/node values are local to that probe, and the dump does not establish their semantic type identity. The corrected Ecom retry initially failed because Cargo ran the test with `telos-core` as its working directory; an absolute-path retry with isolated state was interrupted after more than five minutes without Ecom disassembly (exit 130). The temporary probe has been removed. No hostile artifact reproducer or result-integrity discriminator has been completed.

## 7. Relevant code path

```text
package admission -> artifact wire validation -> case provenance
formal admission  -> artifact wire validation -> owner + core prototype/CFG/stack validation -> case provenance
case provenance   -> callable-local semantic authority -> separate CFG fact interpreter
Proven send       -> no checked-return boundary -> finalize_frame_return optional check
```

## 8. Scoped implementation diff

The existing validator module is declared and called by both admission paths; the previous span-based authorization was removed. Pool invocation index and semantic witness slot remain separate, and known compile errors and nine test fixture initializers were corrected. An explicit admission guard rejects every case-bearing image before proof execution. The original capture guard remains in place. All pre-existing Patch 2 edits and unrelated working-tree changes remain shared.

## 9. Evidence

- `validate.rs`: `validate_package_executable_image`, `validate_executable_image`, `validate_prototypes`, `validate_case_witness_control_flow`.
- `validate/case_provenance.rs`: admission guard, `validate_case_trait_sites`, `prove_case_provenance`.
- `telos-compiler-artifact/src/executable/prototype.rs`: `validate_structure` delegates to wire shape validation.
- `telos-core/src/vm/send.rs`: `prepare_checked_return_boundary`, `finalize_frame_return`.
- `telos-core/src/chunk.rs`: `ExecutableSendSite` contract.
- `telos-patch-2-luna-implementation-plan.md`: sections 10, 11, 12.1 and 12.2.

## 10. Implementer's causal hypothesis

Package validation uses a narrower authority context than the formal Universe path. The plan assumed that both routes already supplied core structural preconditions. The duplicated witness and provenance interpreters arose while implementing the partial proof independently. Return integrity cannot be inferred from a checked signature where runtime checks are optional.

## 11. Alternative hypotheses

A package-specific admission phase outside the inspected function could establish some prerequisites before this call; verify its actual coverage. A particular checked direct-call route may impose stronger target/result authority than the general Proven-send path; disassembly and an adversarial return discriminator are needed.

## 12. Serious attempts already made

None. The fail-closed guard is containment, not a proposed architectural fix. Mechanical compile repairs do not change the authority model.

## 13. Why local authority is insufficient

Using the formal-image owner validator with an empty package context can reject valid package owners. Adding a separate package owner/CFG authority, changing case CFG ownership, or trusting a call result affects cross-layer admission and security. The implementer cannot choose among those architecture changes silently.

## 14. Decision requested

Specify the package-compatible owner and structural preflight and how to consolidate the existing witness check with the new provenance analysis. Separately, after the required disassembly, decide what independently trusted executable or narrow return-integrity proof can justify generic result transfer; otherwise keep it rejected. Identify the minimal both-route and hostile-callee tests before removing either guard.
