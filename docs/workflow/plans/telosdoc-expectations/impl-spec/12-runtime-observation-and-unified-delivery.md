# TE-09-12 continuation: runtime, Archon and migration

**Authority:** spec/04-09 and impl-spec/07-09. Proposed contracts, not implemented encoding.

## D1: runtime observation
core/compiler/lib/mod.rs compile_expr_want(expr, !emit_pop) then Pop can discard values. Observation profile requests already-evaluated result before discard/return, preserving ordinary type context, tail/branch semantics. Candidate Bytecode::ObserveValue(site_index) reads rooted top value, stack effect zero. Inventory enum/codec/dispatch/verifier/control flow/branch relocation/disassembly/optimizer/executable version. Validate site index, owner, source/checked generation and profile; stale/corrupt rejected. No fabricated Unit/no probe on throw. Normal profile emits no probe, no observation-only value retention/branch. Separate instrumented artifact and cache identity.

~~~rust
struct ValueEvent<'vm> {
    site: ObservationSiteId,
    execution: FrameFiberInstantiationIdentity,
    value: RootedValue<'vm>,
}
trait RuntimeObserver {
    fn observe(&mut self, event: ValueEvent<'_>) -> Result<(), ObserverFailure>;
}
~~~

Conceptual types; use actual rooting APIs. Integrate compiler/lib/expr.rs, frame.rs, heap/fiber.rs, vm/gc.rs, typing/reify.rs. Compare/snapshot owned evidence synchronously while rooted. No raw ObjRef retained, no guest equality/getters/rendering/constructors/callbacks. Handle safepoints, recursion, closures, generic specialization, mutable values at instant, frame/fiber generation. Bounded traversal/depth/bytes/count; explicit exhaustion blocked/failure, not truncation pass. Track attempted/executed/matched and first bounded mismatch. All occurrences match and count >=1. Host observer error infrastructure. Test counter exactly once, discarded value, loop mismatch/unreachable zero, exception/order, GC, mutation after observation, ordinary disabled executable.

## D2: patterns and runtime types
Restricted data matcher arbitrary precision Int, Bool/String/Symbol/Unit; exact represented float, signed zero, explicit supported NaN, finite absolute tolerance per spec; no lossy coercion. Tuple ordered lanes, exact labels/cardinality; Option canonical variant identity/payload. Qualify record/list/bytes before advertise. Some(42) pattern not constructor invocation. Unsupported arbitrary/lazy/cyclic mutable/unordered/effectful objects explicit. Missing != None. Runtime type actual reified value/environment and authenticated instantiation; class actual runtime identity, not static/printed name. Expected resolves independently. Test wrong variant owner, large Int, float corner, GC, missing reification. Instrumented virtual Tuple realization not physical no-allocation proof; G7 separate uninstrumented.

## E1: whole-case output and guest failure
core/vm/output.rs RuntimeOutput/BufferedOutput/OutputHandle existing sink. Fresh case streams, defined initialization/run/cleanup for module or callable boundary. Independent stdout/stderr or block unsupported stderr. Default remove at most one terminal LF or CRLF each then exact bytes, exact:true full bytes. No trim/folding/Unicode/interior normalization. Nonrepresentable bytes block migration; statement expectation does not forbid unrelated output.

Guest error structured language identity/message at actual propagation boundary; attached error escapes construct and terminates case, no catch/swallow/continue. One terminating guest failure initially; caught failures ordinary catch/value. Suite teardown preserved. Host panic, setup/bootstrap, resource exhaustion, timeout/cancel, verifier error never guest success. Shared typed outcome adapter, no stdout/text fallback. Test wrong scope/type/message, caught/uncaught, host/setup/timeout/cancel, cleanup.

## E2: statement extents
Entry/exit dynamic scopes keyed by case, fiber, frame generation, site, invocation. Each write contributes enclosing synchronous scopes; global sink records once; nested parent/child allowed. Unwind cleanup on throw/cancel, empty executed scope, zero fails. No global byte-offset snapshots. Detached/unrelated fibers whole-case only. Cross-fiber synchronous causal propagation unresolved: qualify or explicitly reject unsupported scope, no timestamp inference. Test nested calls/recursion/concurrent writes/empty/mismatch/unwind.

## F1: unified Archon
Preserve V2 compiler-issued callable catalog and TestPlanV2 artifact/target verification. Distinct source module logical entry with canonical project/world/module/target and frozen revision, no forged selector. Merge listing/selection only, not authority. Stable logical ID independent mutable revision, plan binds exact revision/policy/product/profile; executable still artifact-bound entry. Source-only listing not semantically verified.

Pipeline: admit header/world -> logical cases -> effective policy -> compatible partitions -> ordinary required product -> bind callable catalog -> attach/resolve independent oracle -> checked evidence -> optional observed lowering -> execute selected cases -> report. Freeze selection before execution; catalogs may need preliminary compile; bind exact partition. Deduplicate same logical case across partition catalogs; deterministic filter then shard, skip never runtime. Preserve filter/id/tag/kind/failed/shard/list/catalog/no-run/changed, example/bench/property seed/replay and legacy lane. Implement staged and reject/report unsupported selectors. Tags union, nearest timeout/isolation, module skip dominates. Fresh state/sinks/default fresh VM, reuse sessions only compatible. Qualify actual InProcess/VirtualMachine/Subprocess, no silent downgrade. Guest deadline separate setup/compile/query budgets, report override. Typed reports logical case counts separate observations, pass/fail/skipped/blocked/timeout/crash/cancelled/not-run/deselected, expected/actual/site/range/phase/counts/msg/issue, exact generation/effective config. Version report schemas. Shared verifier core and Archon.

## F2/F3: migration
Refresh historical 968 .telos, 969 .expected, 967 matched under telos-core/tests/fixtures/language. Inventory unmatched, IDs, mode/flags, graph, phase, output/diagnostics/guest error, normalization and related ranges. Archon tests/source fixture.toml/markers distinct; preserve both until parity.

Reviewed machine-readable ledger: old files/digests, replacement module, phase/policy, obligations, transferred host tests, parity status/blocker. Stage 1 behavior-preserving conversion; stage 2 richer type/static/runtime/Tuple observations; never mix. Pilot positive full output, parse/check/lowering negative where supported, guest negative, release/unchecked/metadata, multi-module/library-only, CRLF/exact newline and related-range precision. Compare coherent old/new outcomes per obligation, not counts. Legacy substring/stdout fallback false-positive risk; strengthen or retain blocker, never copy. Preserve host checks for related ranges, typed static identity, artifact mutation, physical optimization. No anchor syntax. Batch review, full corpus and Archon matrix, retire old readers/files/fixture.toml only after complete audited parity. Joint Stable Tuples qualification functional, portable, incremental and separate uninstrumented physical.


---

## 6. Runtime implementation contracts and integration seams

### 6.1 Instrumentation is an executable capability, not a guest protocol

Observed core/src/bytecode.rs:204 defines Bytecode; opcode identity mapping near :1072 and other exhaustive handling near :1259. These are initial inventory anchors, not the complete codec/verifier. Search all bytecode consumers (encoder/decoder, interpreter dispatch, stack analysis, verifier, disassembler, optimizer, serializer and mutation tests) before assigning opcode. Do not use guest System.hostEmit as a trusted observation channel: vm/output.rs HostEventSink receives opaque guest-originated text; it is distinct from RuntimeOutput but does not authenticate that a checked site actually evaluated. Compiler/VM-issued observer events must originate from validated instrumentation only.

Define a lowering-time plan separate from expected payload:
~~~rust
struct ObservationLoweringPlan {
    checked_generation: CheckedGenerationIdentity,
    source_revision: SourceGraphRevision,
    sites: Vec<LoweringSite>,
}
struct LoweringSite {
    owner: ExecutableOwnerIdentity,
    fact: CheckedSiteIdentity,
    requirements: ObservationRequirements,
}
~~~
The executable site table maps dense index to exact owner and operation kind. Runtime verifier owns oracles separately and binds to executable/profile identity. A change to expected payload alone need not change conceptual instrumentation site requirements, but raw source identity and validated plan still govern actual reuse; no unsupported comment-only incremental reuse claim. Different active sites or observation kind affecting lowering require compatible product identity. Dense indices are not stable case IDs. Ordinary executable must not contain probe sites or require observer capability. Observed executable without matching verifier/profile should fail admission or explicitly supported non-verifying mode; do not silently mark expectations pass.

### 6.2 Lowering paths and stack discipline

Inventory expression statements, local/global initializer, final expression/implicit return, explicit return operand, assignment supported by spec, conditional/match branch, loop body, closures/generic body, short-circuit, exception paths and ordinary unreachable elimination. A single hook in statement lowering is insufficient for initializer/return. Use exact checked root identity to avoid duplicate observation when transparent grouping delegates to same inner expression. Avoid extra probe on compiler-synthesized operations or descendants. On each successful evaluation, execute one value event immediately before normal consumer/discard/return, not after a side effect that changes observed value.

Proposed stack contract for ObserveValue(index): requires one live stack value at the certified site, leaves same value and height on normal continuation; no extra guest calls or arbitrary allocation. Verify value availability on every incoming control-flow edge; stack underflow or out-of-range index rejects artifact. If actual VM architecture uses register/value carrier instead, adapt same semantic contract without mandatory stack opcode. A site on a product ordinarily virtualized may force realization; record that in observation profile, not physical performance evidence. Tail-call handling may require observed return materialization; preserve return/control behavior. Discarded expression result becomes demanded only in active profile; no ordinary value demand changes. An unreachable required site may emit no code but must remain required and fail zero-execution.

### 6.3 Execution and rooted comparison

Per case maintain observer state:
~~~rust
struct SiteCounters {
    attempted: u64,
    executed: u64,
    matched: u64,
    first_mismatch: Option<OwnedMismatch>,
    terminal: Option<ObserverFailure>,
}
~~~
Define attempted at execution entry only if entry hook exists; do not claim attempted count when only post-value hook exists. Executed means actual successful value observation. For value probe increment executed once per result; run matcher against live rooted value; increment matched only on comparison success. Use checked arithmetic. A mismatch may be recorded and execution continue under bounded policy; infrastructure failure aborts verification, not guest exception. Keep first bounded mismatch, counts and terminal disposition. At case completion executed >=1 and matched==executed and no terminal error required. Multiple expectations at same site share one actual evaluation and event, with independent observation result counters or a single execution count plus per-oracle results. Do not duplicate probes because three directives observe same root.

Rooting contract: observer borrows value/heap under actual VM lifetime; either compare synchronously without allocation/safepoint or root all traversed handles across possible collection. If type reification may allocate, keep value and required descriptors rooted. No raw ObjRef, borrowed string or unrooted descriptor retained in report. Use independently owned scalar/structural evidence and bounded rendering. Validate object generation on access. If cyclic/unsupported shape, fail/blocked according to matcher capability; never truncate into match. No guest equality, overloaded operators, user getter or arbitrary toString. Test mutable object changes after probe, nested objects under forced GC, recursive frame reuse, detached fiber, generic runtime binder and resource exhaustion.

### 6.4 Structural matching algorithm and actual-vs-expected representation

Resolve expected pattern separately from actual evaluation; canonical variant/type identities checked in legitimate context. Use explicit host adapter for admitted primitive and carrier representations, not generic reflection that invokes guest code. Traverse expected/actual pair with bounded work, compare kind and exact content, then structure. For Tuple use actual lane access APIs and exact ordered labels/length; do not accept Pack as Tuple merely because values match. Option canonical variant and payload; structurally identical foreign ADT rejected if canonical variant differs. Arbitrary precision integer no float coercion. Float exact representation per spec, signed zeros distinct; tolerance only finite numeric scalar and qualified exact comparison. Unsupported NaN spelling or pattern is verification error, not implicit match. Actual runtime type from authenticated reification and runtime environment, not static knowledge or content inference; runtime class independent. No structural static pattern claim of exact typed static identity.

Work/depth/bytes limits must be independent of guest timeout and explicit in report; large nested patterns cannot bypass allocation bounds. Store deterministic mismatch path (internal path, not user-authored anchor syntax), reason and safe expected/actual summary. Tests: wrong scalar kind, huge integer, tuple lane/label order, missing field, wrong Option variant identity, exact vs tolerance boundary, runtime reification absent, cycle/budget, mutable state at observation instant. Qualify other pattern domains only after primitive/Tuple/Option.

### 6.5 Output sink actual limitations

vm/output.rs RuntimeOutput::write(&mut self, bytes) receives bytes only; BufferedOutput is Arc<Mutex<Vec<u8>>>; OutputHandle returns a copied byte snapshot. The sink cannot determine current case/fiber/frame on its own. Whole-case capture can use a fresh VM sink and independently owned handle, but statement scopes must attribute at VM write origin before entering byte-only sink. Locate all Telos-visible write producers (including native calls) and centralize scoped output event delivery, with one actual write to global sink. Do not infer fiber identity from thread-local host state unless VM scheduler contract proves it; inspect scheduling/native boundaries.

Suggested event fields: case identity, stream, current fiber/frame generation, scope invocation stack and bytes. Nested synchronous scopes may receive same event; only one global write. Scoped sinks need bounded retained bytes or streaming matcher; overflow explicit failure. On error/unwind/cancellation close scope with actual outcome, not normal successful exit. Parent synchronous call inherits current extent; detached fiber does not. Cross-fiber synchronous transfer remains open: require explicit causal propagation or reject unsupported attribution, not global offsets. Whole-case output includes only defined case boundary; initialization and cleanup behavior must be consistent. Current HostEventSink guest protocol remains separate; guest stdout cannot fabricate observer outcomes.

Default normalization examples (escaped strings indicate actual bytes):
| Expected | Actual | Default | exact:true |
|---|---|---|---|
| "x" | "x\n" | Match | Mismatch |
| "x\n" | "x\r\n" | Match | Mismatch |
| "x" | "x\n\n" | Mismatch | Mismatch |
| "x " | "x\n" | Mismatch | Mismatch |
| "a\nb" | "a\r\nb" | Mismatch | Mismatch |
| "" | "\n" | Match | Mismatch |

Only one terminal LF or CRLF removed per operand. No interior conversion, trim or Unicode normalization. Test independent stderr capability; current observed RuntimeOutput is a single output trait, not proof separate stderr exists. Explicitly unsupported stderr until actual channel qualifies.

### 6.6 Supervisor and guest failure boundary

Separate actual execution outcome from matcher verdict. An uncaught guest failure may satisfy an error expectation, but should remain recorded as guest rejection. Timeout, resource exhaustion, cancelled, host panic, artifact/setup failure, observer failure and teardown failure cannot satisfy it. A caught guest error is not terminating case failure. Scope attachment must demonstrate actual propagation through designated construct and selected case boundary; a same-message unrelated failure is not eligible. For suite callable execution preserve harness cleanup/teardown; do not change ordinary guest error semantics or use a fake success return to satisfy case. Use existing typed runtime failure extraction and qualify canonical type/message rendering without arbitrary guest calls. If a phase lacks authenticated guest error identity, block that expectation capability.

Proposed result contract:
~~~rust
enum CaseExecutionOutcome {
    Completed,
    GuestRejected(GuestFailureEvidence),
    InfrastructureFailed(HostFailure),
    TimedOut,
    Cancelled,
    Exhausted,
}
~~~
Case report separately includes observation verdict and cleanup status. Supervisor deadlines apply to selected runtime boundary, not compile/setup. Existing isolation modes require verification of actual enforcement; in-process cancellation cannot be promised if VM/native code cannot cooperate. Unsupported isolation/deadline combinations explicit. For subprocess, version/validate event protocol and distinguish child crash vs guest failure; do not trust arbitrary guest stdout as protocol. No-run returns not-run for required runtime observations.

## 7. Archon plan and migration integration details

Logical module case selection occurs after valid header admission; suite callable discovery relies on compiler-issued catalog. Preserve existing stable TestId vs concrete artifact TestEntryId; module case does not gain executable authority by appearing in merged list. Plan bind exact source revision, graph, configuration and framework/Universe authority. Filter/tag/kind and ID selection deterministic across lanes; shard only after logical deduplication. Catalog may show discovered-not-checked status. Changed/history logic includes relevant source/expectation/authority and effective policy, not artifact path alone. Distinct partition products cannot reuse entry IDs. Skip recorded as skip, deselected/not-run separately; observation count not case count.

Migration pilot ledger should enumerate obligations rather than one boolean parity. For legacy fixture with exact secondary diagnostic range not representable by approved inline syntax, create focused host test and reference it in ledger; keep legacy test until transfer verified. Preserve exact output bytes/normalization, modes, flags, graph and expected phase. Do not improve semantics during mechanical conversion. Batch criteria: every old source and expected record dispositioned, unmatched files investigated, no lost negative case, equivalent structured evidence, review and coherent build provenance. Keep legacy compatibility explicitly selected, not fallback after malformed new directive. No migration based solely on fixture count or passing exit code.

Suggested staged delivery: D1 primitive exactly-once -> E1 whole-case output and guest failure (independent of full runtime type support) -> D2 reification/patterns -> E2 scope/fiber attribution -> F1 full selection and isolation -> F2/F3 pilot and conversion. Keep uninstrumented compiler/VM paths and Stable Tuples physical qualification independent throughout.

