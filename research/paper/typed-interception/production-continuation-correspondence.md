# Production nested Proceed continuation correspondence

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** source audit and oracle contract authored; production instrumentation not implemented.  
**Claims:** TI-P6 / TI-P6T runtime correspondence.  
**Current production basis:** generation-stamped VM `FrameToken`, synchronous target driving, and existing typed-interception call state.

## 1. Why structural parentage is not enough

The manifest relation:

```text
parent_invocation_id
parent_proceed_id
```

states what the experiment expects.

It does not prove that the child's real VM execution was caused by that exact
Proceed, nor that the value returned by the child is the value that resumed the
parent handler.

Likewise, the existing implementation pattern:

```rust
let frames = self.frames.len();
...
self.run_until(frames)
```

delimits one synchronous drive window, but frame depth is not an identity:

- frame slots are reused;
- the same handler activation may issue Proceed more than once;
- nested calls can revisit the same depth;
- a trace producer could accidentally correlate events by depth and still
  satisfy a purely structural oracle.

TI-P6/TI-P6T therefore need a runtime edge identity.

## 2. Reuse the existing FrameToken

Telos already has:

```rust
pub struct FrameToken {
    pub frame_index: usize,
    pub generation: u64,
}
```

Every pushed activation receives a monotonically assigned generation.
`FrameToken` therefore distinguishes a reused frame slot from an earlier
activation at the same index.

This is suitable as the activation component of interception continuation
identity.

It is not sufficient by itself because one activation may execute:

```text
Proceed #1
Proceed #2
Proceed #3
```

and those are three distinct suspension/resume edges.

## 3. Required runtime token

The minimal trace/correspondence identity is:

```text
ProceedTraceToken {
    fiber_seq
    handler_frame: FrameToken {
        frame_index
        generation
    }
    ordinal
}
```

Serialized by the research trace as:

```json
{
  "fiber_seq": 1,
  "frame_index": 7,
  "generation": 42,
  "ordinal": 1
}
```

The exact Rust type name is not theorem-significant.

The required properties are:

```text
same token => same concrete Proceed execution edge

different Proceed executions in one handler activation
    => different ordinal

same frame index reused by later activation
    => different generation

same frame token on a different fiber
    => different fiber_seq
```

A globally monotonic Proceed sequence could replace `(frame, ordinal)` if it is
equally tied to the actual handler activation. The important property is
non-reuse while evidence can be compared.

## 4. Propagation window

`resume_interception` synchronously selects and drives its target.

Immediately before that drive, production instrumentation should push:

```text
ActiveInterceptionProceed {
    token
    source_invocation_identity
    source_arm_runtime_key
    selected_target_arm_identity
}
```

onto a VM-local active-Proceed stack.

It must remain active through:

```text
target selection
target invocation
any nested proxy/interception entry
target completion
```

and be popped only after the target result has been obtained or the drive exits
abnormally.

When a nested `capture_intercepted_call` occurs while such an entry is active,
it records:

```text
parent_continuation_token = active_proceed.token
```

for instrumentation/correspondence purposes.

This stack is not language-visible capability state.

## 5. Trace event contract

For one Proceed:

```text
proceed_select {
    proceed_id,
    continuation_token,
    target_arm
}

... possible nested child lifecycle ...

target_return {
    proceed_id,
    continuation_token,
    return_to = handler,
    result_type
}
```

A nested child starts with:

```text
interception_enter {
    invocation_id,
    parent_continuation_token,
    ...
}
```

or, for a final child:

```text
final_bypass {
    invocation_id,
    parent_continuation_token,
    ...
}
```

The runtime oracle now requires:

```text
parent proceed token
    == child parent token
    == parent resume token
```

in addition to:

```text
child completion result type
    == parent resume result type
```

and the existing ordering relation:

```text
parent proceed_select
    <
child lifecycle
    <
child completion
    <
parent target_return(return_to=handler)
```

## 6. Logical identity versus runtime identity

Both identifiers remain necessary.

### Manifest parent_proceed_id

This is independently reviewed expected structure:

```text
child invocation C is expected beneath parent Proceed P
```

It can be stable across test runs and does not depend on runtime frame numbers.

### Runtime continuation_token

This is observed VM execution identity:

```text
the actual suspension edge that surrounded child C
```

The oracle checks that the expected logical relation and the runtime dynamic
relation agree.

Do not put expected frame generations in the manifest. That would turn the
independent manifest into a copy of runtime implementation details.

## 7. Result correspondence

The runtime token does not replace typed result checks.

For ordinary stacks:

```text
child result
    <: parent retained source Arm.Result
```

For transformed stacks:

```text
child caller-visible result
    <: parent retained source Arm.Result
```

then the parent handler may later return a different value satisfying:

```text
parent handler result
    <: Rekey<parent Arm,T>.Result
```

The continuation token proves **which dynamic edge carried the child value**.
The typed key/result evidence proves **that the value is allowed through that
edge**.

## 8. Abnormal exit requirement

The production instrumentation must pop/close the active token on:

- normal target return;
- raised error/exception;
- non-local control transfer;
- fiber failure/unwind;
- VM drive error.

Otherwise a later unrelated interception could inherit a stale parent token.

This is an instrumentation invariant even before P3 extends its theorem to
effects/exceptions.

A practical implementation should use a scope/guard or explicit structured
cleanup rather than relying on one happy-path pop.

## 9. Existing VM infrastructure that can be reused

The audit found:

- `CallFrame::token(frame_index)`;
- monotonically assigned `next_frame_generation`;
- `VM::current_frame_token()`;
- fiber sequence identities;
- synchronous `drive_interception_arm` / `run_until(frames)` target driving.

Therefore no new activation identity mechanism is required.

What is missing is:

```text
per-Proceed disambiguator
+ active target-drive correlation stack
+ emitted trace fields
```

## 10. Static audit

`probes/analysis/interception_continuation_audit.py` checks that:

- `FrameToken` includes frame index + generation;
- VM generation assignment/current-frame token support exists;
- current interception uses only a frame-depth drive window;
- a per-Proceed identity exists;
- it is propagated to nested capture;
- multiple Proceeds from one activation are disambiguated.

Current production is expected to fail the last three conditions.

Synthetic mutation controls are in:

```text
probes/analysis/test_interception_continuation_audit.py
```

## 11. Minimal implementation sequence

1. Add a monotonic Proceed sequence/ordinal source.
2. At `resume_interception`, obtain the current handler `FrameToken`.
3. Form `ProceedTraceToken` with current fiber identity.
4. Push an active interception-Proceed instrumentation record.
5. Emit `proceed_select` with the token after target selection.
6. If nested interception begins, copy the active token into its entry event.
7. Emit the matching `target_return` with the same token.
8. Pop through structured cleanup on every exit path.
9. Run nested ordinary and transformed-stack probes.
10. Mutate token generation/ordinal/parent propagation and verify oracle kills
   each mutant.

## 12. Promotion boundary

The current source supports:

```text
generation-stamped activation identity
+ synchronous target drive
```

but does not yet expose:

```text
exact runtime Proceed edge identity
+ nested child propagation
```

Therefore the runtime part of TI-P6/TI-P6T remains:

```text
AUTHORED_NOT_RUN
BLOCKED on production continuation-token instrumentation/correspondence
```

The model/formal results remain independent of this instrumentation choice.
