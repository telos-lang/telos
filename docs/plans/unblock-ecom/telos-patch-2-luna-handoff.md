---
status: IN_PROGRESS
completion: IMPLEMENTED_IN_PART
verification: FOCUSED_TESTED
branch: feat/const-data
current_head: a317f69407d566a4b3526d07e687e93c4fe5e117
plan: telos-patch-2-luna-implementation-plan.md
---

# Patch 2 handoff

## Current state — 2026-12-03

Work continues in `/Users/altunhasanli/telos-lang/.worktrees/const-data` at
`a317f69407d566a4b3526d07e687e93c4fe5e117`. The tree remains unstaged. The
case proof now runs from both package and formal-image admission after shared
prototype structure, CFG and stack preflight. The live `validate_case_trait_sites`
path has no separate case-admission switch. Source-span matching no longer
authorizes case sites. Capture still rejects case bytecode and metadata at
`telos-core/src/artifact/capture.rs`.

This section supersedes conflicting implementation, verification, guard and
resume statements below.

Focused evidence:

- `RUSTFLAGS='' cargo test -p telos-core --lib case_provenance -- --nocapture`
  selected 8 tests; all passed (588 filtered). This includes package admission
  of the direct positive fixture, semantic-authority rejection, the hostile
  operation/invocation/payload/binding/operand mutations, the unrelated-local
  projection, witness overwrite/release and unsupported-transform cases, the
  different-origin CFG join, and merge/release unit cases.
- `RUSTFLAGS='' cargo test -p telos-core --lib formal_admission_rejects_malformed_prototype_structure -- --nocapture`
  selected 1 test; it passed (595 filtered).
- `git diff --check` passed.

The direct matrix does not complete Patch 2. A positive formal-image case
fixture is still missing: the current semantic fixture has no loaded P7
authority for its callable, and fabricating that authority would invalidate
the test. No source-free direct-case package test was found while the compiler
package builder still enters capture through the retained guard. The old case
witness CFG verifier also remains alongside the new provenance CFG proof.
These are unresolved acceptance and architecture gates; no generic-call,
Ecom, or source-free execution test has run. Keep capture closed and Patch 2
`IMPLEMENTED_IN_PART` + `FOCUSED_TESTED`.

Before continuing past these direct gates, obtain a decision on a legitimate
source-free test construction path or an explicit amendment to the gate order,
and on consolidation of the two CFG interpretations. Then add a formal-route
positive fixture using real loaded P7 metadata. Do not treat the package
positive as evidence for formal admission.

## Continuation update — 2026-12-03

This update supersedes conflicting current-state and resume claims below. The
branch and head remain as recorded above. The partially implemented provenance
module is now declared in `validate.rs` and called from both admission routes;
the former span-based authorization has been removed. The new implementation
is deliberately disabled for every case-bearing image by
`CASE_PROVENANCE_ADMISSION_ENABLED` pending resolution of the incident in
`telos-patch-2-admission-incident.md`. Capture's original rejection remains.
Do not remove either guard on the strength of the focused tests below.

The semantic-pool invocation index is stored separately from the requirement's
witness slot. Known module compilation issues and nine prototype fixtures
were repaired. The test `case_provenance_admission_remains_closed_until_prerequisites_are_verified`
passed (1 selected). The four `case_` executable codec tests passed, as did
`match_scrutinee_expression_is_gated_at_v49` (1 selected). The semantic
`source_free_import_restores_case_trait_dispatch` test also passed (1 selected),
including the V49 scrutinee-identity assertion. These establish neither direct
provenance admission nor source-free executable execution. Patch 2 remains
`IMPLEMENTED_IN_PART` and `UNVERIFIED`; Patch 1's two acceptance gaps remain.

Both admission routes do not share the prerequisites assumed by the plan:
package admission lacks core prototype-owner, CFG and stack validation before
case proof, and the new proof duplicates the old case-witness CFG interpreter.
The VM's optional checked-return boundary does not establish a hostile callee's
`T` return integrity. An architectural decision is required before editing
those authority contracts. The two Luna Max explorers supplied read-only
findings; no architectural adviser decision was obtained. Resume by reviewing
the incident and recording the decision before removing the admission guard.

The first probe run was interrupted when it began refreshing the shared
Universe state. The shared `artifacts/universe.telosc` retained its earlier
modification time, but the attempt touched ignored `packages/universe/.telos`
state, including `sources.idx` and staging; those files were left in place. An
isolated retry produced the direct-comparison trace recorded in the incident,
then failed with `ProjectNotExecutable("examples/ecom/Archon.toml")` because
Ecom is a library. A corrected retry targets `examples/ecom/src/query.telos`
and used a generic passthrough fixture. That fixture produced the resolved call
and environment recorded in the incident, but the relative Ecom path failed
because Cargo runs the test from `telos-core`. A further retry used an absolute
module path and isolated Universe state; it was interrupted after more than five
minutes of analysis without emitting Ecom disassembly (exit 130). Temporary
disassembly instrumentation has been removed. Do not treat the fixture traces
as a completed section 12.1 gate: actual Ecom call target, argument layout,
specialization, and return integrity remain to be established.


Continue this task from the handoff below. The attached
`telos-patch-2-luna-implementation-plan.md` remains authoritative. Do not
enable executable capture until the exact semantic-site and operand-provenance
proof, both admission paths, the generic-call decision, and required tests are
complete.

## Mission and scope

- Deliver: portable V31 case-trait invocation sites and producer anchors, exact
  callable/match/operation recertification, source-free live-case and ordered
  operand provenance validation, and capture admission only for the profile
  that is fully proved.
- In scope: Patch 2 on `feat/const-data`; the V49 semantic scrutinee-expression
  link added as a narrow input to the validator; its transport, validation,
  tests, and implementation records.
- Out of scope: Patch 3 runtime-environment completion, VM provenance tags,
  changing case dispatch semantics, unrelated CLI/state/Universe edits, commit
  or push.
- Authority: plan sections 4–13 define invariants and gates. Sections 12.1 and
  12.2 are mandatory before generic call transfer or capture enablement. The
  Patch 1 handoff remains open on its two acceptance checks; see below.

## Current state

- Status: substantial implementation is present, but Patch 2 has not passed a
  compile or any Patch 2 test. The core validator is incomplete and its new
  source file is not wired into `validate.rs`.
- Branch and head: `feat/const-data`, currently
  `39ca40ee14ec04ee667f58692b56f1d3bfaa2326`, also equal to
  `origin/feat/const-data` at inspection. This head is newer than the plan's
  audited SHA `7633aed0...`; the intervening commit
  `docs(plan): finalize semantic optimization verification` changes two
  unrelated docs. Recheck current base before applying line-specific changes.
- Working tree: Patch 2 source changes are unstaged. Patch 1/2/3 plans and
  Patch 1 records are untracked under `docs/plans/unblock-ecom/`. Preserve
  every existing edit.
- Concurrent unrelated dirty files include `packages/cli/src/*`,
  `packages/state/src/*`, `packages/state/tests/model_resources.telos`, and
  `packages/universe/src/callable/dispatch.telos`. Do not format, reset, stage,
  or otherwise alter them.
- The three requested GPT-6 Luna Max implementers (`patch2_producer`,
  `patch2_wire`, `patch2_validator`) all hit their usage limit. Their edits are
  shared in this tree, but their reports are not verification. No commit was
  made.
- Capture remains fail-closed at `telos-core/src/artifact/capture.rs` in
  `capture_callable`: it rejects the case opcode and any native or retained
  portable case metadata. Keep this guard until every gate is supported by
  evidence.

## Evidence and decisions

- Executable wire work: schema V31 and bytecode ABI18 are present, including
  portable case-site/anchor families, bounds, ordering, opcode checks,
  downgrade checks, and aggregate limits. `requires_executable_schema_v31()`
  covers both the case opcode and case metadata. Capture chooses V31 when that
  helper is true; this agrees with plan §9. The existing `current()` helper is
  intentionally still the minimal legacy constructor. V31 remains required
  for either case opcodes or case metadata, and V30 remains closed to case
  opcodes.
- Semantic input: `MatchResolution.scrutinee_expression: Option<ExpressionId>`
  now records the exact match scrutinee expression. It is exported/imported by
  callable-local ordinal, fingerprinted, and added as a trailing V49-gated
  semantic-world field. V48 decodes `None`; that absence must never authorize
  case provenance. The small V49 codec test and a source-free round-trip
  assertion are present but unrun.
- Canonical ordinals: `telos-semantic::artifact::export::callable_analysis_identity_ordinals`
  supplies forward/inverse expression and binding ordinals using the semantic
  export ordering. `telos-core/src/artifact/semantic.rs` and the partial
  validator module now use it. Keep those ordinals tied to this shared helper;
  a local `enumerate()` map could diverge from the export ordering.
- Producer/wire: `Chunk` now has owner-bearing native case site and anchor
  maps plus retained portable rows and a `StableCallableRef` owner for
  materialize/recapture. Compiler lowering carries exact callable, operation,
  match, operand, parameter, and trait identities. Pattern emission anchors
  the exact `IsVariant`, direct `GetVariantPayload`, binding `GetLocal`, and
  checked-call instruction. The superinstruction pass relocates a checked-call
  anchor when `Invoke` is fused. These changes have not passed Cargo.
- The old `validate_case_trait_sites` in `telos-core/src/artifact/validate.rs`
  still authorizes by module projection plus source-span matching. It remains
  called from both package admission and formal-image admission (currently
  around lines 661 and 817; definition around 2043). It has not been replaced.
- A new, untracked
  `telos-core/src/artifact/validate/case_provenance.rs` contains a bounded CFG
  proof for the direct profile. It currently accepts only a direct
  parameter scrutinee and direct payload-binding operands. Computed/local
  scrutinees, generic checked-call results, and `OrderExpr<T>` transfer are not
  implemented. The module is not declared or invoked from `validate.rs`.
- Slot distinction is mandatory: the opcode `InvokeCaseTraitRequirement.slot`
  is the semantic-pool invocation index; the row's
  `trait_requirement_invocations[slot].requirement_slot` is the witness slot.
  Keep both coordinates separately. A partial rename to `invocation_index`
  exists in `CaseOperation`, but its initializer and
  `validate_case_invocation` still use the removed `operation`/
  `witness_slot` fields. Repair this before compiling.
- The partial validator still contains the placeholder condition
  `opening.witness_local != opening.scrutinee_local && false`; remove it or
  replace it with a real, justified invariant. The exact parameter read and
  subsequent copy into the match witness local are already represented
  separately.
- The validator now obtains the canonical signature from
  `snapshot.callable_signatures()` and maps fixed parameters to physical locals
  (receiver at slot 0, then fixed positionals, then fixed labels). Rest
  parameters are explicitly outside this initial profile. Recheck this mapping
  against the compiler's live frame setup and prototype `ParameterShape`.
- Trust boundary remains open: VM `prepare_checked_return_boundary` creates a
  runtime return check only for `ExecutableSendSite::Checked`; `Proven` sends
  do not receive this boundary, and `finalize_frame_return` only applies an
  optional stored check. Before authorizing `evaluate<T>` result transfer,
  establish the actual emitted call route and the existing trusted typed-call
  contract, or add a narrow sound check, or fail closed and record the blocker.
  Do not infer safety from the declared return type alone.
- The first CLI `telos dev disasm --source` probe was insufficient: it showed
  only the module entry invocation and no checked generic bodies. It is not
  evidence for the call opcode. A temporary checked-compiler probe is now in
  `telos-core/src/disasm.rs`; it compiles a direct comparison fixture and the
  actual Ecom project, then calls `disassemble_chunk`. It has not successfully
  run. Remove the temporary probe after recording the required output.

## Code and artifact map

- `/Users/altunhasanli/telos-lang/.worktrees/const-data/docs/plans/unblock-ecom/telos-patch-2-luna-implementation-plan.md`
  is the original implementation contract. Focus on §§5–13 and mandatory §12.
- `telos-compiler-artifact/src/executable/{mod.rs,compatibility.rs,prototype.rs,image.rs}`
  defines V31/ABI18, provides constructors and codecs, and enforces structural
  checks and schema requirements.
- `telos-compiler-artifact/tests/executable_image_codec_test.rs` — V31 codec,
  anchor-kind, downgrade, cap, and malformed-row tests. Not run.
- `telos-compiler-artifact/src/semantic/world.rs` and
  `telos-compiler-artifact/src/semantic/world/proof.rs`: V49 optional
  scrutinee coordinate plus existing V48 case certificate validation.
- `telos-semantic/src/match_semantics.rs`, `checker/expression.rs`,
  `types/proof.rs`, `artifact/{export.rs,export/proof.rs,import/proof.rs,roots.rs}`,
  and `db/fingerprint.rs`: native scrutinee identity and V49 round trip.
- `telos-core/src/chunk.rs`, `compiler/lib/{expr.rs,match_expr.rs,patterns.rs,scope.rs,mod.rs}`,
  and `modules/semantic_lowering.rs`: producer metadata and instruction
  anchors. `fuse_superinstructions` now returns `Result`; the three call sites
  in `compiler/lib/mod.rs` propagate errors.
- `telos-core/src/artifact/{semantic.rs,project.rs,materialize.rs,capture.rs}`
  handles side-row projection, prototype relocation, recapture retention, V31 schema
  selection, and the still-closed guard.
- `telos-core/src/artifact/validate.rs`: old span-based authorization remains
  active at both admission paths. Integrate and call the new proof here; remove
  the old source-span lookup as authorization.
- `telos-core/src/artifact/validate/case_provenance.rs`: untracked,
  approximately 1420 lines at handoff time; partial direct-profile proof. Check
  its field consistency and compile errors before extending it.
- `telos-core/src/disasm.rs`: contains the temporary checked disassembly
  probe. Do not leave print-only instrumentation in the final change.
- `docs/plans/unblock-ecom/telos-patch-1-luna-handoff.md`: Patch 1 evidence
  and unresolved acceptance gaps to inherit.

## Validation

- Passed: `git diff --check`; current tracked diff has no whitespace errors at
  handoff time. The untracked validator source is not included by Git's diff
  check, so run formatting/checks after it is integrated or staged in a
  reviewable patch.
- Reported by the wire implementer, not independently rerun after the latest
  edits: targeted rustfmt and `git diff --check` on its owned files.
- Failed: `cargo test -p telos-core patch2_checked_case_disassembly_probe::dump_checked_case_comparison_and_ecom_query_calls -- --nocapture`
  did not run because the library/test target failed compilation. First pass
  stopped at `telos-semantic/src/artifact/roots.rs:588` because `Roots` has no
  `expression` method; that call was removed. Second pass reported 12 compile
  errors: `scope.rs` let-else syntax and one extra dereference (producer later
  fixed both), the `ModuleId` path in the temporary `disasm.rs` probe (fixed),
  and nine `PortablePrototypeV1` literals in `telos-core/src/artifact/validate.rs`
  missing `case_trait_sites` and `case_provenance_anchors` (not fixed at the
  last inspection). Later partial validator edits introduced the inconsistent
  `invocation_index` field described above. No Cargo command was rerun after
  those edits.
- Not run: every Patch 2 Cargo check/test, direct disassembly, source-free
  execution, adversarial mutation, Ecom discriminator/query test, broad
  formatting, and full Ecom suite. No Patch 2 behavior is verified.
- Patch 1 remains `IMPLEMENTED` + `BASELINE_BLOCKED` in its current records, not
  accepted: (1) its slot parity evidence does not compare every portable
  `(key, slot)` pair against `GenericEvidenceLayout::build`; (2) its V47 test
  covers the schema-gated row wrapper, not a complete legacy callable-analysis
  record with the appended V48 field absent. Patch 2 plan §2 says not to remove
  capture rejection until Patch 1's authority gates are accepted.

## Resume plan

1. Start at `/Users/altunhasanli/telos-lang/.worktrees/const-data`, confirm
   branch/head/status, and preserve all pre-existing CLI/state/Universe changes.
   Read the attached Patch 2 plan and the Patch 1 handoff only; do not rescan
   the repository broadly.
2. Restore a compilable tree. Add the two empty side-row vectors to the nine
   validator test literals listed by the prior compiler output, reconcile
   `CaseOperation` around `invocation_index` so its initializer and consumer
   use the opcode pool index, preserve the semantic witness slot separately,
   and remove the dead `&& false`. Add the module declaration and avoid the
   old/new `validate_case_trait_sites` name collision.
3. Integrate the new validator into both admission routes in
   `telos-core/src/artifact/validate.rs`. Its authority must be callable-local
   V48/V49 semantic proof plus exact instruction rows and CFG facts; the old
   source-span match must not authorize. Ensure missing V48
   `scrutinee_expression` is fail-closed.
4. Complete the mandatory disassembly gate before writing generic transfer
   rules. Run the narrow probe command above after compilation succeeds; record
   instruction indexes, local/stack layout, actual opcode/target, call
   environment, and specialization for direct passthrough and the Ecom
   `evaluate<T>` calls. Inspect only the relevant method sections if the dump
   is large. Resolve the proven-vs-checked return contract explicitly. If the
   trust boundary cannot be established soundly, keep capture closed and
   escalate with the plan's §12 evidence packet.
5. Extend provenance from direct parameter/payload reads to only the call
   transfer profile the disassembly and semantic artifacts prove. Require
   exact target, argument/formal mapping, type binder, and result contract.
   Add direct and generic hostile mutations; do not make anchors self-authenticating.
6. Close Patch 1's two acceptance gaps or keep its dependency explicitly open.
   Then run focused checks serially: the checked disassembly probe; semantic
   V49 round trip and V48 fallback; executable-image codec tests; validator
   direct-profile tests; both admission paths; source-free positive and
   hostile-artifact tests. Run the Ecom discriminators only after the generic
   transfer proof passes. Confirm every filter selects at least one test.
7. Remove the temporary `disasm.rs` probe, review the scoped diff, run
   formatting on changed Rust files without touching unrelated files, run
   `git diff --check`, and update Patch 2 status/walkthrough/handoff records.
   Keep capture rejection in place unless all named gates pass.

## Do not re-explore

- V31/ABI18 and V49 are the selected schema steps; the available evidence
  supports them and the plan requires them. Do not change V31 to rows-only or
  let V48 semantic absence supply scrutinee authority.
- The native/portable row transport path and shared ordinal projection already
  exist. Verify their exact current code and tests, but do not design a second
  side table or reimplement callable-local ordinal order.
- The VM's existing defensive case-object/variant/evidence checks stay intact.
  No VM changes are needed for this task.
- Do not enable capture, claim Ecom parity, or label Patch 2 complete based on
  codec work or the partial direct-profile validator.
