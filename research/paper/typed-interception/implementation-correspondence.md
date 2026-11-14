# Telos implementation correspondence requirements

The mechanized calculus proves a language rule only if the compiler/runtime actually constructs the evidence assumed by that rule. This document defines the bridge.

## 1. Compiler obligations

For every typed call that can enter an interceptable generated stub, the compiler must preserve enough information to identify:

- requested source surface `S`;
- exact selector;
- fixed ground generic descriptor `G`;
- caller static argument pack `A`;
- caller static result bound;
- the routable exact entry or symbolic rest declaration that generated the stub.

The compiler must not specialize a proxy stub in a way that drops the caller Site key when runtime arm selection remains open.

## 2. Runtime selection obligations

The runtime constructs `Arm` only after ordinary route selection. The recorded Arm must identify the actual selected declared arm, not merely:

- the broad route family;
- the first admitting arm;
- the statically expected arm;
- the target arm selected by a later Proceed call;
- a rest pseudo-selector.

Construction must validate or derive `Arm.Result <: Site.Result` from the same route laws used by ordinary typed dispatch.

## 3. Invocation capability

`Invocation<S,Site,Arm>` is opaque and source-unconstructible. Runtime representation may be virtualized, stack-resident, or promoted on escape, but representation choices may not let source code mutate its type indices or substitute an arbitrary target.

Permitted observations should be specified explicitly. In particular, reflection may expose the generated proxy type while withholding target, interceptor, raw captured state, and any capability that would forge another Arm.

## 4. Proceed

`Proceed<S,Arm>` retains arguments/capability state needed to perform an ordinary target send. It does not promise that the target will choose the identical arm. Target reselection is allowed and required for normal open dispatch.

The implementation adapter must record both:

- retained proxy Arm;
- target-selected arm.

The correspondence check verifies that target-selected result refines the retained Arm result.

If Proceed escapes, all native state reachable across guest reentry must be GC-rooted. A raw pointer into a dead activation is a correctness bug, not merely an optimization defect.

## 5. Rekey and mapped surfaces

For each interceptable source arm, the compiler/surface engine must identify exactly one corresponding arm in the target mapped surface. `Rekey` preserves selector, fixed `G`, and argument pack for result mapping.

Final/sacred entries are outside ordinary interception. A mapped surface must either preserve them semantically or construction fails according to the language rule.

The first paper theorem should not claim `MapArguments` until the implementation exposes the necessary two-surface evidence: transformed caller Site versus source target Arm.

## 6. Generated proxy types and stubs

Synthesis requirements:

- one ordinary stub per routable exact entry;
- one rest stub per symbolic rest clause;
- no infinite exact-selector expansion for rest;
- creation-time exposed shape fixed for that proxy type/surface;
- cache key includes all structural inputs that affect generated shape;
- target allocation identity is not part of proxy type identity;
- final target routes are identified in the same world used for bypass/invocation.

A production correspondence record should list requested surface, authority/viewer, synthesis mode, structural world input, generated descriptor identity, stub set, and each stub's route/rest provenance.

## 7. Generic calls

Inference occurs before the invocation evidence is finalized. The exact same ground `G` must flow into Site, runtime arm selection, Arm, message view, and cache key. Runtime arm selection must not rerun generic inference based on candidate arms or result expectations.

## 8. Rest calls

A rest declaration resolves an incoming selector to a declaration shape, but Site/Arm retain the incoming exact selector. Inline caches must also discriminate the exact selector.

## 9. Finality/world consistency

Target finality decision, handler bypass, and target invocation must refer to one coherent world for a send. A transformed proxy cannot erase finality. Later publication that would invalidate an active finality obligation must be rejected or force whatever explicit invalidation protocol P1 defines.

## 10. Allocation correspondence

The language semantics treats arguments/message/invocation/proceed as typed views/capabilities; it does not require heap allocation. The optimized VM may virtualize them in the active-call window. Escape or identity observation may materialize.

Allocation claims require counters at materialization points plus GC-root evidence, not inference from profiler silence.

## 11. Construction theorem target

The implementation bridge should eventually justify:

> For every production typed interception entry event, the emitted trace decodes to a calculus invocation whose Site and Arm satisfy TI-P1, whose mapped target key satisfies TI-P2 when applicable, and whose Proceed target transition is simulated by the ordinary-send rule.

This is narrower and more defensible than claiming the entire Telos compiler is proved correct.


## 12. Fixed-surface machine correspondence

The first operational bridge is now specified by [operational-semantics.md](operational-semantics.md) and mirrored in `probes/model/interception_machine.py`.

The compiler/runtime adapter must distinguish four bounds/keys rather than emitting one overloaded "call type":

1. source caller `Site`;
2. selected source `Arm`;
3. handler result bound — `Arm.Result` for ordinary interception or `Rekey<Arm,T>.Result` for mapped interception;
4. caller result contract after transformation.

For mapped interception, the handler bound must be obtained from the selected Arm correspondence. Deriving it from `F(Site.Result)` is explicitly non-corresponding.

The fixed-surface operational model admits the following implementation transitions:

- generated stub entry -> typed handler entry;
- handler -> fresh ordinary target send through Proceed;
- target return -> handler continuation;
- handler result -> caller;
- target-final stub -> direct target path without handler entry.

Each production trace used for TI-P4/TI-P5 must expose enough information to discriminate these transitions.

## 13. Trace schema v2

The production-facing contract is [trace-contract.md](trace-contract.md). In addition to Site/Arm/exact-call evidence, mapped handlers record the independently expected rekeyed Arm and a caller-result contract distinct from the handler result bound.

Every invocation also records `entry_target_arm`: the ordinary target selection used to classify finality at stub entry. It may be more specific than the retained source Arm. This prevents finality evidence from being inferred from the proxy/source arm alone.

Proceed events carry a unique `proceed_id` and must be paired with a target-return event. This prevents a trace from demonstrating target selection without demonstrating that the selected target result is what flows back into the handler.

Final-route traces must show bypass without handler entry, handler return, or Proceed activity, followed by exactly one direct target return that fits both the entry target Arm and caller result contract.

The offline oracle remains observational evidence only. It cannot replace the compiler/runtime construction proof.


## 14. Finite dispatch proof bridge

The research formalization now includes a dedicated finite bridge rather than leaving Site/Arm/Proceed evidence as unconstrained abstract machine premises.

`TypedInterceptionFiniteBridge.v` derives invocation construction from the shared `semantic_call_okb_sound` theorem and opens the real `resolve_call` result to recover least/admitting declared-arm provenance. For Proceed, an admitting broad target-route representation of the retained Arm lets unique leastness derive target parameter refinement while checked route covariance derives target result refinement.

`TypedInterceptionFiniteMachineBridge.v` converts those concrete facts into the abstract operational machine. The machine's caller-result semantics is now a downward-closed acceptance predicate. Ordinary interception interprets that predicate as `<: Site.Result`; the finite mapped instantiation uses reachable armwise mapped result alternatives. This avoids inventing a synthetic `F(Site.Result)` or requiring the finite model to manufacture a Telos union identity.

The production bridge must still prove that the real transformed static Result type implements the same acceptance relation.

See [finite-kernel-correspondence.md](finite-kernel-correspondence.md) for the exact dependency map.

## 15. Same-surface stack handoff

The Python fixed-surface machine now contains an explicit bounded stack-handoff transition. It requires the outer target world to be the inner source world and requires the inner Site selector, fixed `G`, arguments, and result to equal the outer selected Arm. Reusing the original broad Site or reconstructing `G` is an explicit rejection.

This is not yet full stack semantics: return/unwind through nested handlers and transformed stack composition remain separate obligations.


## 16. Concrete caller Result representation

The implementation must expose two different objects to correspondence tooling:

- semantic `caller_result_bounds`: the armwise reachable mapped result alternatives used by the finite theorem;
- concrete `caller_result_type`: the actual static Result type emitted/exposed by Telos for the transformed call.

For preservation, every semantic bound must subtype the concrete caller Result. This is the **safe representation** requirement. The handler bound remains `Rekey<Arm,T>.Result` regardless of how broad the caller Result is.

A stronger **exact representation** claim is optional. It requires a frozen finite type universe and equivalence between the concrete Result's downward closure and the semantic armwise caller acceptance relation. Broad-but-safe caller Results are therefore permitted, but they must not be used to type the handler.

The v2 manifest/oracle now has `caller_result_type` and `caller_representation_claim` (`safe` or `exact`).

## 17. Stack unwind correspondence

The reference stack machine now models nested same-surface return/unwind, not only entry handoff. Each outer Proceed suspends:

- the outer machine contract;
- the remaining handler program;
- the prior last-result state.

When an inner layer completes with `R`, the stack driver requires `R <: outer Arm.Result` before resuming the suspended outer handler with `R` as its last target result.

The finite formal stack relation proves this bound through arbitrary depth. Production runtime correspondence still needs an explicit nested child-return-to-parent observation or VM-level construction argument; the current trace schema's structural `parent_invocation_id` check alone is not sufficient to promote the full unwind claim.
