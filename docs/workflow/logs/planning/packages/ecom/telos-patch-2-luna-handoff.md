---
status: IN_PROGRESS
completion: IMPLEMENTED_IN_PART
verification: STATIC_CONTINUATION_UNVERIFIED
branch: feat/const-data
implementation_head: e324d7fe86229d1f06c17cf98b96f2d224882fad
plan: telos-patch-2-luna-implementation-plan.md
---

# Patch 2 handoff

## Current continuation — post-V51 source changes, 2026-12-04

This continuation starts from `6075003d5986f7a4a6f0f584f4fb4bc6cd71604b`.
The working tree adds checked-call case-local and variant anchors to
executable artifacts, composes runtime conformance environments during
activation, and changes production capture to preserve case-bearing callables
for shared validation. `git diff --check` passed. No compiler, formatter,
artifact build, focused test, or Ecom query ran for this delivery.

The capture change is ahead of the gate order recorded below: package and
formal admission parity, the hostile-artifact matrix, and source-denied
execution remain unverified. Patch 3 runtime composition also remains
unverified. Treat this commit as an implementation handoff, not gate
acceptance. Run the listed focused gates before relying on case-bearing
production artifacts; if a required gate fails, keep capture fail-closed and
resolve the failure before accepting the change.

## Current continuation — static GitHub implementation, 2026-12-04

**This section supersedes conflicting status, schema and next-action statements
in the historical handoff below.** Starting implementation head was
`1efdeacc38fc8c6171f107fbcc0ad1579f77346c`. The user directed the recommended
implementation sequence to proceed, including the V51 independent operator
and checked-call carrier design. All changes in this continuation are
source edits reviewed statically only. No cargo command, compiler check,
rustfmt, artifact generation, focused test or Ecom execution was performed
by this continuation. The current production capture policy is still
`CaseCapturePolicy::Reject`.

### Committed source changes

| Commit | Scope |
| --- | --- |
| `b6b705730` | V51 independently published expression-keyed operator identity, semantic wire export/import and validation, Eq hostile-retarget rejection assertion |
| `aa68cdf1a` | V51 sparse checked-call transfer relation, exact argument/formal coordinates, binder and case-parameter identities, import relocation, dependency-closure validation |
| `dd3fa32b9` | Anchor actual binding reads of checked-call operands; limit payload anchors to required case bindings; keep executable V31 anchor kinds |
| `61841a631` | Separate direct payload and correlated-call result facts; authenticate exact resolved target, fixed argument stack, invariant carrier, specialization and exact runtime recipe |
| `d95c6edf7` | Positive generic proof fixture and five hostile mutations; selector/formal checks and repeated scrutinee-read handling |
| `8204e0289` | Subsequent remote runtime continuation: same-layout conformance merge, evidence completion, final checked activation |
| `e324d7fe8` | Subsequent remote runtime continuation: value substitution, separate checked/legacy forwarding lanes, selection-authority merge regression |

The last two runtime commits were observed on the remote branch during this
continuation and reconciled rather than overwritten. The baseline through
`e324d7fe86229d1f06c17cf98b96f2d224882fad` contains these changes. Fetch the
current branch, inspect its new HEAD, and do not reset concurrent work.

### Architectural scope and remaining limits

The generic proof admits only the deliberately narrow initial exact module
function profile: a fixed, non-rest Telos callable, exactly one proper-type
binder, declared return equal to that binder, a unique direct or invariant
unary nominal carrier of the live case parameter, actual/formal identity
mapping in selector order, and exact binding reads for every admitted actual
(noncarrier reads must be caller parameters with their exact formal type).
The runtime recipe must bind the precise callee parameter to the case
parameter template and have no unrelated evidence slots. The validated
transfer produces a distinct correlated-call result; it is not a proof of
value equality or direct payload identity. Unsupported profiles stay closed.

The new checked-call fixture tests the shared proof kernel after core
structural preflight; it is **not yet** a package/formal-image parity or
source-denied runtime acceptance fixture. Extend it with an invariant
nominal carrier and a labeled noncarrier argument matching Ecom's
`evaluate(left, on: order)`. Extend hostile coverage to both admission routes,
semantic transfer/mapping mutations, exact recipe-binder and template
retargets, mismatched case origins, and wrong callee return. Verify that
callee return integrity is applied before any correlated result can reach
`InvokeCaseTraitRequirement`. Do not treat the portable anchor alone as
authority.

V51 decodes V48–V50 without the new rows. Legacy Eq authority and checked-call
operands without the durable transfer must fail closed; the old admitted
direct ordering profile may remain readable. Verify complete V47 record
alignment, V50 record alignment, current V51 round trips including both
side tables, and actual source-free semantic import/relocation. Verify
cache/fingerprint changes, record initializers and every changed API call
with compiler evidence. The existing checked-in Universe artifact predates
the V51 source schema; regenerate it using the same isolated toolchain
after the compiler and artifact tests pass. Do not relabel an old artifact
or bypass schema selection.

Patch 3's runtime code is now present but is uncompiled and unverified.
Complete the planned runtime composition regressions after the Patch 2
admission gates. Inspect checked completion against the actual canonical
callee evidence layout, including no-snapshot handling, projected slot
inventory, forwarded nested evidence, receiver-carried evidence, and
exact full-slot conflicts. Raw anonymous caller or receiver indices must
not substitute for checked callee coordinates; supplement only with a
proven semantic mapping. The checked lane now imports value-classified
bindings into its semantic proof substitution without adding a static
value recipe lane. Keep the optional call-site static-value wire extension
deferred unless the focused discriminator proves it necessary.

### Local continuation order

1. Fetch and record exact branch/commit. Run scoped rustfmt/checks and
   compile `telos-compiler-artifact`, `telos-semantic`, and `telos-core`;
   fix any cross-file API/borrow/field discrepancies from these static edits.
   Preserve the capture guard. Confirm the existing semantic certificate,
   complete V47, V50, V51, native producer and Eq-vs-NotEq tests.
2. Run the direct and generic proof kernel regressions and all hostile
   mutations; complete the labeled invariant-carrier fixture and semantic
   transfer round trip. Run package and formal admission parity, including
   source-denied execution and wrong-result defense. Do not open capture
   until all these tests are green.
3. Enable capture only through the shared proof after a completed image's
   structural preflight, and rerun the source-denied captured executable
   fixture. Keep VM defensive checks.
4. Rebuild Archon and Universe from one exact revision in isolation.
   Record schema and hashes. Re-run `commercialSuffixCallsRetainValueClassifiers`
   with nonzero test discovery; run Eq/ordering discriminators and re-enumerated
   query inventory (previously 15).
5. Validate runtime merge/completion separately: nine merge tests, conditional
   inherent impl, static-value classifier, forwarded and receiver evidence,
   source-free Patch 2 regression, then the first actual Ecom runtime
   discriminator. Expand checked caller/receiver projection only where
   canonical semantic coordinates establish authority.
6. Recount and run the full Ecom runtime suite, recording selected/pass/fail
   counts. Historical baseline was 81 selected, 81 passed; it is not a
   current acceptance result. Record the new gates and run final regression
   and formatting checks before marking either patch complete.


## Consolidated continuation handoff — 2026-12-04

### Checkout and current disposition

- Continue in `/Users/altunhasanli/telos-lang/.worktrees/const-data` on branch
  `feat/const-data`. The implementation snapshot described here is committed
  and pushed through `9e3635541c09081936438f0ebb9419f87d25262b`; this handoff
  refresh follows that commit.
  Fetch the branch and start from its latest tip.
- The delivered worktree is clean. The implementation commit contains the
  Patch 2 source, tests, artifact, plan and spec changes; the separate
  homepage source-link refresh is also committed. Do not reset or clean the
  checkout when resuming.
- Patch 2 remains `IN_PROGRESS` / `IMPLEMENTED_IN_PART` / `FOCUSED_TESTED`.
  No Ecom package or query test has passed in this continuation, and production
  executable capture remains fail-closed at `Reject`.
- The V51 operator-evidence decision is still open. The prior user rulings
  authorize case-local Eq authority for `==`, keep `!=` as dynamic `Any.!=`,
  and allow only the narrow `DynamicBoundary` enclosing-match case. They do not
  answer whether to add expression-keyed V51 operator evidence. Until that
  decision is recorded, do not change schema, wire format, validator, or
  capture admission to address the Eq retargeting gap.

### Gate ledger

| Gate | State | Evidence and limit |
|---|---|---|
| Patch 1 semantic certificate and portable import | Passed in prior focused runs; handoff needs reconciliation | `source_free_import_restores_case_trait_dispatch` now compares every native and portable evidence key/slot. `complete_v47_callable_records_preserve_alignment_and_absent_case_authority` covers a complete legacy callable record. The Patch 1 handoff still says these two checks are open, so refresh its recorded status before relying on it as a release record. |
| Direct case-provenance admission | Passed for the recorded direct profile | `case_provenance` selected 10 and passed 10; formal source-denied positive execution and the 11-case rejection matrix passed; V30/V31 container compatibility passed. This is direct-profile evidence, not Ecom evidence. |
| Patch 2 native checked-call transfer | Focused-tested | Producer: 2 passed. Union receiver bypass: 1 passed. Callable operand rejection: 1 passed. Exact invocation-IP anchoring: 1 passed. Eq `==` authority with dynamic `!=`: 1 passed. Generic callee return-boundary check: 1 passed. Commands and selected counts are recorded in the next section. |
| Earlier Ecom bytecode trace | Passed as a probe only | `matchesOrder` disassembly/probe selected 1 and passed. It showed both `evaluate(left, on: order)` and `evaluate(right, on: order)` as resolved calls with recipes. It does not prove package capture, query execution, or Ecom runtime success. |
| Portable Eq certificate hostile retarget | Open / blocked on ruling | Retargeting an Eq certificate to a different Ready Bool expression passes `SemanticWorldV4::validate`; V50 expression records do not retain operator identity. The pending choice is whether to add V51 expression-keyed operator evidence and reject older Eq certificates without that evidence. |
| Generic call proof integrity | Open | Tie portable recipe bindings to the exact checked call specialization and local case rigid; finish actual/formal argument and return-boundary hostile coverage. A narrow runtime boundary exists, but there is no hostile wrong-result regression establishing the full contract. |
| Ecom package/query gates | Not reached | The latest Archon run exits before test discovery because `artifacts/universe.telosc` has `SEMANTIC_WORLD` schema 50 while the selected toolchain requires 51. No Ecom tests were selected. |
| Capture admission | Not passed; keep `Reject` | Do not remove the production capture guard until portable evidence, direct and generic transfer, both admission routes, and the hostile matrix pass. |
| Patch 3 runtime completion | Not started | Its implementation plan is the next patch after Patch 2 has authenticated executable case-trait use. |

Focused commands recorded as passing:

```text
RUSTFLAGS='' cargo test -p telos-semantic --test semantic native_checked_call_transfer -- --nocapture --test-threads=1                 2 passed
RUSTFLAGS='' cargo test -p telos-semantic --test semantic union_receiver_generic_calls_do_not_publish_case_local_trait_authority -- --nocapture --test-threads=1  1 passed
RUSTFLAGS='' cargo test -p telos-semantic --test semantic closure_values_do_not_receive_case_local_ordering_authority -- --nocapture --test-threads=1  1 passed
TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-patch2-case-call-anchor-state-final RUSTFLAGS='' cargo test -p telos-core --test core case_checked_call_operands_anchor_their_exact_resolved_invocations -- --nocapture --test-threads=1  1 passed
TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-patch2-case-eq-authority-state RUSTFLAGS='' cargo test -p telos-core --test core equal_case_certificate_uses_case_invoke_while_not_equal_stays_an_any_send -- --nocapture --test-threads=1  1 passed
TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-patch2-generic-return-boundary-state-rerun RUSTFLAGS='' cargo test -p telos-core --lib resolved_generic_identity_checks_the_callee_return_boundary -- --nocapture --test-threads=1  1 passed
```

`git diff --check` and targeted rustfmt on new tests and changed source ranges
were recorded as passing. Workspace formatting and broad crate/workspace tests
were not run.

### Remaining Patch 2 work, in order

1. Resolve and record the V51 Eq operator-evidence decision. If authorized,
   encode expression-keyed operator identity, make validation reject
   retargeted certificates, define fail-closed behavior for older Eq rows,
   update the schema/container fixtures and Universe artifact, and add positive
   round-trip plus hostile mutation tests. If not authorized, preserve the
   current blocker and do not enable capture.
2. Close generic checked-call integrity: prove the exact resolved target,
   actual-to-formal mapping, recipe binding, case-rigid relationship, and
   return type at the source-free boundary. Add hostile cases for wrong target,
   operand/argument substitution, recipe retargeting, and a callee returning a
   value outside its checked result type. Keep unsupported rest/capture paths
   fail-closed.
3. Re-run both package and formal-image admission for direct and generic
   source-free fixtures, including the existing hostile provenance matrix.
   Verify the two routes reject the same malformed products. Keep production
   capture at `Reject` until this is complete.
4. Once the semantic and hostile admission gates pass, enable capture as the
   final Patch 2 implementation gate. Validate capture-time publication with
   the same proof used by package and formal-image admission; retain VM
   defensive checks and legacy fail-closed behavior. Then rerun the source-
   denied executable fixture against the captured artifact.
5. Rebuild an isolated toolchain and Universe artifact compatible with the
   resolved schema; run `commercialSuffixCallsRetainValueClassifiers` and
   confirm nonzero test selection. The current failure is a schema-selection
   failure before test discovery, not an Ecom test failure.
6. Run the Patch 2 query inventory from plan §15 (currently 15 named tests,
   re-enumerate first). Require nonzero selection, all selected tests passing,
   and the case-specific Eq and ordering evidence tests passing. Record the
   artifact gate and query execution gate separately if a later runtime issue
   blocks the query tests.

### Patch 3 continuation — Runtime Environment Completion

Start Patch 3 only after Patch 2 has authenticated portable executable
case-trait use. First refresh `feat/const-data` and reconcile landed changes
with `telos-patch-3-luna-implementation-plan.md`; its audited remote SHA is
older than this handoff. Preserve the plan's fixed ownership and authority
boundaries: do not re-run generic inference, weaken conditional impl checks, or
reconstruct evidence from selector/class resemblance.

1. In `telos-core/src/typing/conformance_environment.rs`, add a same-coordinate
   `RuntimeConformanceEnvironment::merge_checked`: union disjoint sparse
   slots, accept identical full-slot overlap, reject any difference in method,
   route arms, selection, or nested environment IDs, and preserve indices.
   Add the nine merge tests named in Patch 3 plan §7.
2. In `telos-core/src/typing/runtime_conformance.rs`, add an explicit
   completion API receiving the **final type environment**, projected callee
   evidence, lexical caller evidence, and receiver-carried evidence as
   separate inputs. Complete proofs only after final specialization; preserve
   projected evidence in the no-snapshot fallback and fail on conflicts.
   Do not pass projected callee evidence through the caller-evidence parameter.
3. In `telos-core/src/vm/send.rs`, fix the non-empty checked activation lane:
   specialize from the receiver; conflict-check merge type, value, and `Self`
   bindings; intern the final type environment; complete and merge conformance
   evidence against that final type environment; validate entry arguments
   against the final environment; activate only with the consistent pair.
   Preserve the current inference path for empty/dynamic calls and the ordinary
   method fast path.
4. After the correctness path works, normalize both activation lanes around
   the postcondition “final type and conformance environments agree.” Keep
   this refactor small; a shared result type is optional, not a reason to
   combine distinct inference paths.
5. Add runtime composition tests for projected type bindings plus receiver
   bindings, supplemental evidence, identical overlap, conflicting method /
   selection / nested environments, forwarded caller evidence, receiver-carried
   evidence, and receiver-derived value-classified coordinates. Include a
   source-free case-trait regression after Patch 2 lands.
6. Progress through focused discriminators in order: merge units, conditional
   inherent-impl runtime case, value-classifier case, caller-evidence
   forwarding, Patch 2 source-free fixture, first Ecom runtime discriminator,
   then full Ecom. Record selected/pass/fail counts and the first failure at
   each step. Do not run the full suite before focused causal failures move.
7. Treat the call-site static-value recipe as Gate A only. Add it only if a
   focused failure proves the exact `StaticArgument::Value(V)` exists in
   checked call specialization, is absent from receiver and caller evidence,
   and is required at activation. If receiver-derived value specialization
   fixes the Ecom classifier cases, explicitly stop without extending the
   recipe or artifact schema.
8. Final Patch 3 acceptance requires checked environment composition,
   explicit evidence provenance, finalization before activation, preserved
   caller and receiver evidence, no runtime reinference, fast-path preservation,
   source-free Patch 2 regression, focused Ecom success, full Ecom success
   (historically 81 selected / 81 passed / 0 failed; recount the live catalog),
   focused core/artifact regressions, formatting, and `git diff --check`.

Patch 3 has no implementation or runtime acceptance evidence yet. A clean tree
or a pushed branch would be delivery evidence only; it would not substitute
for these gates.

## Native checked-call continuation — 2026-12-04

The prior anchor discriminator failed because source call operands had no
native producer. The in-progress source product now records exact fixed
actual-to-formal rows and the selected carrier. Its producer checks direct or
invariant-carrier preservation of κ and the result binder; imported products
default to `None`. Rest forms fail closed. Lowering consumes the product only
at the exact resolved invocation IP and target.

Focused evidence now covers the native producer, semantic operator, lowering,
and runtime return boundary. The producer joins the canonical direct or
applied actual parameter to the exact case constructor parameter and rigid.
Non-Ready or unclean outcomes clear both published and staged transfer state;
core lowering independently rejects such operands. Resolved associated calls
carry their exact emitted IP into anchoring, and semantic projection checks
the outer expression index against its identity.

Two adversarial cases are now closed. Union receiver and unresolved calls do
not reconstruct a case rigid from arbitrary arguments. Case-trait issuance
also requires each operand's canonical type to be the exact case parameter,
so a callable value cannot inherit authority from its body's local return
type. The union regression records the two expected existential-escape
diagnostics and checks that no downstream case-trait certificate is published.
These source-local gates are `FOCUSED_TESTED`.

The next Ecom package discriminator did not reach package construction: the
current `.` toolchain rejected the existing Universe artifact because its
`SEMANTIC_WORLD` section is schema 50. Do not treat that as an Ecom test result.
The V51 operator-evidence decision remains pending, so schema/wire/validator
and capture changes remain untouched here. The user's ruling allows case-local
Eq authority for `==`; `!=` remains dynamic `Any.!=`. Production capture stays
`Reject`.

Completed focused commands:

- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic native_checked_call_transfer -- --nocapture --test-threads=1` — 2 passed, 2817 filtered.
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic union_receiver_generic_calls_do_not_publish_case_local_trait_authority -- --nocapture --test-threads=1` — 1 passed, 2820 filtered.
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic closure_values_do_not_receive_case_local_ordering_authority -- --nocapture --test-threads=1` — 1 passed, 2820 filtered.
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-patch2-case-call-anchor-state-final RUSTFLAGS='' cargo test -p telos-core --test core case_checked_call_operands_anchor_their_exact_resolved_invocations -- --nocapture --test-threads=1` — 1 passed, 1397 filtered.
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-patch2-case-eq-authority-state RUSTFLAGS='' cargo test -p telos-core --test core equal_case_certificate_uses_case_invoke_while_not_equal_stays_an_any_send -- --nocapture --test-threads=1` — 1 passed, 1397 filtered.
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-patch2-generic-return-boundary-state-rerun RUSTFLAGS='' cargo test -p telos-core --lib resolved_generic_identity_checks_the_callee_return_boundary -- --nocapture --test-threads=1` — 1 passed, 603 filtered.

The new semantic test files and the changed producer, publication, operator,
projection, and invocation-IP ranges pass targeted rustfmt checks. No broad
crate or workspace formatting gate has run.

Ecom command attempted:
`RUST_MIN_STACK=33554432 target/debug/archon test --toolchain . --manifest-path examples/ecom/Archon.toml --target-dir /tmp/telos-patch2-ecom-target --lib --lane runtime --offline --filter commercialSuffixCallsRetainValueClassifiers`.
It exited before test selection with `toolchain.selection.failed`:
`universe artifact ./artifacts/universe.telosc: container error: unsupported section schema for SEMANTIC_WORLD: 50`.
Rebuild an isolated compatible toolchain only after the V51 ruling is resolved.

## Current ruling and next action — 2026-12-04

This entry supersedes the earlier December 4 continuation and Ecom trace for
the plan decision. The user's ruling resolves the Eq/NotEq checker-scope
conflict; earlier observations and test results remain historical evidence.

Patch 2 is authorized to add exact case-local Eq semantic authority for `==`
and carry it through portable admission. `!=` remains a normal `Any.!=` send
with dynamic-boundary status. Do not use Eq to synthesize `!=` authority.

The narrow parent approval for a `DynamicBoundary` enclosing match result
applies only when the case operation and both operands are Ready, causal flags
are clean, the operands are distinct, and persisted proof validates the exact
arm and candidate. It does not cover
`Blocked(UnknownType(DynamicMessageSend))` or `Invalid`, `Blocked`, or
`Cancelled` match states.

The checker now issues case-local authority for canonical Eq `==`; `!=` stays
an ordinary dynamic `Any.!=` send. Focused semantic, artifact, and compiler
regressions passed. The portable hostile retarget probe found a remaining gap:
retargeting the Eq certificate to another Ready Bool expression passes
`SemanticWorldV4::validate`. V50 expression rows do not retain operator kind.
The user is deciding whether to add V51 expression-keyed operator evidence and
fail closed on older Eq certificates.

The direct fixture emits two operand reads followed by
`InvokeCaseTraitRequirement` at IP 28 (slot 0, case local 2, variant 0). The
generic `forward<T>` fixture emits `GetLocal(1)` then
`InvokeResolvedAssociated { target: 0, arity: 1 }` at IP 1; the target is the
exact `identity(_)` module behavior, with a recipe binding its parameter 0 to
`Template(Base { pool: 10, node: 2092 })`. The combined direct/generic probe
selected two tests and passed in 90.95 seconds.

The actual Ecom `matchesOrder` probe passed 1/1 in 372.76 seconds. In the Equal
arm, `evaluate(left, on: order)` loads locals 5 and 2, then emits
`InvokeResolvedAssociated { target: 0, arity: 2 }`; the right call loads locals
7 and 2, then emits target 1 with arity 2. Both targets resolve to the exact
`query.<module-behavior>.evaluate(_,on)` callable, and each instruction carries
a runtime call-environment recipe. The semantic specializations bind callee
type parameter 0 to `TypeId(10025)`; the Equal-arm recipes represent it as
`Template(Base { pool: 10, node: 3045 })`. The case invocation follows at IP
46 with slot 0, case local 3, and variant 2. The call's return-type integrity
and exact local-rigid mapping remain open under §12.2. Runtime has a narrow
callee-result boundary for resolved calls with a nonempty recipe, but no
hostile wrong-result regression was found. The portable validator also does
not yet tie the recipe binding to the call specialization and case rigid. No
package build has run since this continuation; the latest recorded build
stopped before test discovery. The Ecom runtime suite has not run, and
production capture remains `Reject`.

Next: resolve operator evidence, establish exact target/argument/specialization
and return integrity, then run the package build and named Ecom gates. Do not
enable capture before those gates pass.

## Current continuation — 2026-12-04

This update supersedes conflicting status below; earlier entries retain the
history of the implementation. The worktree is on `feat/const-data` at base
`b9b14d43d9b208d68adf775fd06b6d9619987e95`.

The direct `case_provenance` suite selected 10 tests and passed all 10. The
hostile generic return-integrity test passed 1/1. Prior recorded evidence shows
the formal source-denied fixture and its 11-case rejection matrix passed.
Production capture remains `Reject`.

A fresh debug Archon discriminator reached Ecom canonical publication, then
stopped because `match_ready=false`. The case operation and both operands were
Ready, causal flags were clean, the operands were distinct, and the artifact
retained the exact match-arm and candidate proof. The accepted narrow ruling
allows a `DynamicBoundary` enclosing match result when these conditions hold
and the persisted proof validates that exact arm and candidate. It does not
allow `Invalid`, `Blocked`, or `Cancelled` match states.

The debug Archon and `telos-cli` build passed in 90 seconds. The release LTO
rebuild was canceled after about 10 minutes. The Ecom tests have not run; apply
the accepted boundary rule, then run the Patch 2 Ecom discriminator and query
gates. No claim of Ecom runtime success is supported yet.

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

## Live direct-gate continuation — 2026-12-03 (base `b9b14d43d`)

The live workspace already had a provider-built, source-denied fixture in
progress. A real run emitted V14, while checks at both source analysis and
reconstructed semantic authority still found the exact case operation. The
loaded snapshot has no source-only module-function table, so re-lowering
omitted the detached bodies. Re-lowering now requires an exact callable
signature and retained body analysis before projecting such a source arm.

The next run got as far as executable capture but encountered the detached
body through a constant and tried to assign a nested prototype owner. Capture
now looks up the uniquely registered detached closure to preserve its exact
callable owner. Production capture remains closed. This live record supersedes the earlier
status below.

The formal validator then rejected the class-side structural constructor
`SourceFreeCaseComparison::Greater(_,_)` in a call-environment row because it
is not an installed method. The new validation path accepts only the exact
constructor identity tied to a `ConstructVariant` site and confirmed by the
formal variant catalog. It does not change P7 callable lookup for other sites.

The original provider fixture matched a local alias, which is outside the
specified direct profile. It now matches the declared parameter; formal
validation then succeeded and the container reader exposed an independent
missing V30/V31 directory entry. Both revisions are now recognized at the
container layer, and its focused compatibility test passes.

The focused direct-provenance run is 10/10. The edited CFG fixtures now use
next-instruction-relative offsets and put the interior-entry branch after
both returns, so the intended validation—not a stack-height mismatch—rejects
the fixture. The provider fixture also checks both true and false ordering.
Do not treat the focused direct tests as certification of the end-to-end
source-denied formal artifact or of generic transfer.

After the container fix, the provider built and formally admitted a V31
image. A fresh child with source bootstrap denied loaded it and asserted both
ordering results before the parent entered the negative matrix. The first
negative stopped on an assertion about which layer rejected the malformed
index: the formal pool-reference preflight correctly rejected it before the
provenance proof. The formal matrix now reports all rejection-layer
discrepancies in one run. Its final rerun passed, including all 11 rejection
cases and both source-denied ordering results. The focused synthetic matrix
continues to exercise structurally valid proof negatives (10/10).

The inherited working-tree diff removes `validate_case_witness_control_flow`.
This is not differential evidence that the new proof subsumes the legacy
verifier. Preserve the user's edits and resolve that gate before claiming
the direct profile complete or proceeding to generic transfer and Ecom.



## Earlier direct-gate evidence — 2026-12-03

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
  Patch 1 records are untracked under `docs/workflow/plans/packages/ecom/`. Preserve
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

- `/Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/packages/ecom/telos-patch-2-luna-implementation-plan.md`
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
- `docs/workflow/logs/planning/packages/ecom/telos-patch-1-luna-handoff.md`: Patch 1 evidence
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
