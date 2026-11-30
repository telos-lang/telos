# P09 — Capture timing and one-send coherence

**Status:** NOT RUN. Production immutable dispatch snapshots and send-local capture are now authored across ordinary method/rest/DNU, typed-route, `super`, live behavioral `Family`, `AssociatedFamily`, resolved associated calls, conditional override dispatch, trait/existential witness dispatch, interception target resolution, reflection/message queries, and bilateral operator candidate paths; runtime trace hooks and `Proxy`/`Proceed` retention remain pending. Offline trace checker is authored and unrun.

## Why this matters

An immutable table is insufficient if a helper reads a newer global pointer halfway through resolution. Conversely, capturing before operand evaluation misses an update performed by an argument expression. Both defects can preserve result types and evade ordinary output assertions.

The design authority is `TD-WORLD-CAPTURE-AFTER-ARGS` and `TD-WORLD-NO-RECAPTURE` in `docs/work/history/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`. This is the target design, not an assertion of current implementation.

## Current production seam

The VM now has an explicit `DispatchWorldCapture` taken only after an invocation
stack window has already been shaped. For shared dynamic selector dispatch,
ordinary lookup, rest fallback, and dNU forwarding consume the same captured
world. The bytecode `Invoke` path likewise captures once before the inline
cache probe; cache-hit validation, cache refill after exact lookup, rest refill,
and terminal-miss forwarding are tied to that same immutable authority.

The production VM now also owns an immutable `DispatchWorld` snapshot. Each
published behavior mutation advances `world_version` and replaces exactly one
class-local snapshot row; unchanged rows are shared. A send capture retains the
snapshot by `Arc`. Local exact/rest bindings come from the captured world, and
typed route bindings freeze the route-head arm array rather than retaining only
the mutable heap route head.

Native bootstrap/error-constructor, module-function, module-behavior, generated Data/ADT getter, and variant-method installation paths now use the same publication helper rather than mutating behavior authority independently. This closes concrete paths where `world_version` could advance without a matching immutable row, or where a new method could exist only in the legacy heap dictionary and remain invisible to captured-world dispatch.

Module behavior installation also now delegates to the same route-aware
method-binding transaction as class behavior. A malformed or conflicting typed
module-function arm therefore fails at installation; it is not silently retried
as an ordinary selector row, and rest-family indexing cannot diverge from the
published exact entry.

The bytecode inline cache remains a one-entry cache, but its version is compared
to the captured world's generation. A matching cached direct method is safe to
reuse because method identity is immutable. A cached route head is not enough:
selection is repeated against the captured world's frozen arm table. If an old
capture is resolved after a newer world becomes current, it does not overwrite
the newer call-site cache entry. DNU lookup likewise remains inside the
originating send's captured world.

Fixed-selector `SuperSend` and dynamic-pack `SuperSendPack` now follow the
same rule. Their receiver and arguments are already evaluated before capture;
lookup then starts at the lexical super anchor's parent while exact lookup,
typed-route arm selection, rest fallback, and terminal dNU all consume that
single retained world. A publication after capture can therefore neither swap
the selected super target nor make terminal forwarding recapture a newer world.

Superclass links are not snapshotted in this first production cut: P20's
fixed-type-universe scope already forbids hierarchy mutation as a compatible
behavior update. Historical-world rooting is now production-visible for the current
single-threaded VM. The current snapshot is a GC root; synchronous sends retain
their captured `Arc` through lookup/select/bind; publication records a weak
retirement row when such an external lease exists; and GC upgrades live retired
rows to trace their method/route handles. Bilateral operator dispatch additionally
roots its fiber-owned historical-world lease across candidate frames and
suspension. This is not yet a concurrent hazard-pointer/memory-order proof.

Authored source controls retain an old exact binding across replacement and
freeze an old route arm array across in-place route-head mutation. None has
been executed in this continuation.

Live behavioral `Family` activation now consumes the invocation-time capture
already owned by its outer send. Exact and rest lookup, typed-route arm
selection, conditional strict-subclass override lookup, specialized-call
selection, and terminal dNU all stay in that world; Family helpers entered
directly from native protocol gateways capture once after their argument window
is already staged.

Ordinary `InvokeConditional` now follows the same temporal rule. Its
strict-subclass override is resolved from one captured world; the statically
selected fallback remains an exact compiled target. When the conditional invoke
is a bilateral candidate, it reuses the bilateral operation's retained world
instead of recapturing.

Bilateral operator dispatch now has a fiber-owned world lease keyed by the
owning frame token and source range. Reflected-preference probing,
`TryInvokeExact` target/route-arm selection, evidence-backed ordinary
`Invoke` candidates, and fallback therefore observe one world across the
compiler-emitted multi-bytecode protocol. Candidate child frames do not inherit
that lease as send authority, so nested sends still capture the then-current
world. The lease parks with a yielding fiber, roots its historical world for GC,
and ends at the owning bilateral scratch cleanup. A new bilateral scratch
reservation clears a stale same-site lease before operand evaluation, while
frame return/truncation and nonlocal unwind prune leases whose owning activation
has disappeared. The running VM holds the lease inline; a fiber boxes it only
when suspension actually parks that operation, avoiding a large per-FiberObject
shell increase and avoiding allocation on ordinary bilateral execution. No
lease check is added to the ordinary per-opcode hot loop.

`AssociatedFamily` activation, resolved associated calls, trait/existential witness
dispatch, interception target resolution, and live reflection/message queries
now resolve through the same immutable world model:

- Behavioral `AssociatedFamily` activation, `InvokeResolvedAssociated`,
  `InvokeAssociatedFamilyStatic`, and `MakeResolvedBoundMethod` resolve module
  rows and class-side metaclass exact/rest bindings from a single
  `DispatchWorldCapture` rather than reading `ClassObject.methods` or
  `rest_methods`.
- Trait and existential dispatch (`InvokeTraitSelected`,
  `InvokeTraitRequirement`, `PackExistential`, `InvokeExistentialRequirement`,
  `MakeTraitBoundMethod`, `MakeConditionalFamily`, conformance-environment
  materialization, and `RuntimeConformanceSlot`) resolve inside one captured
  `DispatchWorld`, preserve frozen typed-route arm arrays alongside the route
  head, root those retained arm handles for GC, and check dynamic subclass
  witness overrides against strict-subclass definers in that invocation world.
- Interception target selection (`resolve_interception_target`),
  `Any#understands`, `Any#respondsTo`, `Any#methodFor`, `MessageNotUnderstood`
  candidate suggestions, `Module#understands`, `Behavior#>>`,
  `Behavior.methods`/`effectiveMethods`, structural surface conformance checks,
  star-expansion iterable checks, and `Value::lookup_method` now read immutable
  `DispatchWorld` state instead of walking legacy class dictionaries directly.
  `BoundMethodObject` likewise retains capture-time frozen route arms and traces
  them through GC. Proxy/`Proceed` retention and runtime trace hooks remain
  outside this slice.

## Deterministic schedules

Use barriers rather than sleeps. Publish after each of: receiver evaluation, first argument evaluation, final argument evaluation, capture, lookup, conditional filtering, generic fixing, arm selection, binding, and body entry. Log receiver/argument evaluation counts and side-effect order. Every operand must be evaluated once; arguments remain left to right. Updates before capture affect the outer send; updates after capture do not affect its resolution. A nested language send captures afresh.

Repeat for ordinary exact selector calls, module functions, `super`, rest fallback, conditional overrides, bilateral direct/reflected candidates (including route-arm decline), trait/existential witnesses, dynamic inference, and dNU lookup. Preserve the distinction between selector absence and an existing route with no admitting arm. A route miss must not be reclassified as dNU merely to find a successful target. Separate nested forwarding/proceed sends from helpers participating in the original send.

## Controls and oracle

Give old/new tables different arm ordinals and different bodies while keeping both internally valid. This catches accidental reuse of an ordinal under another world's table. Mutate a test implementation to recapture once; the probe must detect it. Mutate capture timing to before arguments; an argument that publishes must detect it. A no-publication run controls ordinary dispatch behavior.

[runtime/trace_oracle.py](../../probes/runtime/trace_oracle.py) checks explicit phase identities for serialized traces, using the command in P08. It does not check operand side effects; attach the ordered operand event log and compare it independently with the source evaluation order. Do not let instrumentation re-run dispatch to discover a selected target.

## Acceptance and interpretation

PASS requires every phase of a send to use one retained world, capture to observe the world current immediately after operand evaluation, and nested sends to have their own boundaries. Save one complete trace for every schedule/path plus the negative-control failure trace. Missing event coverage is UNAVAILABLE. A run with publication but no executed target send is not evidence.

This is per-send resolution coherence, not transaction isolation and not a claim that the entire method body executes in one world. P10 covers concurrent linearization; P17 covers reference lifetime.
