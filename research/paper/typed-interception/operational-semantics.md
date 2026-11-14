# Fixed-surface operational semantics

## 1. Scope

This document specifies the first executable/metatheoretic core of P3. It is deliberately narrower than production Telos.

The machine fixes, for one derivation:

- one source/proxy dispatch surface;
- one target dispatch surface;
- one finite nominal type universe;
- one ground generic-descriptor universe;
- one statically checked Site certificate;
- one exact runtime call;
- one finite handler control program.

The source and target surfaces may differ structurally, which is needed to model a proxy surface forwarding to a target surface with a more-specific route. They must share the same type and generic universes in this fixed-surface core.

Live publication, escaped capabilities, GC promotion, reflection authority, and argument-changing mappings are outside this machine.

## 2. The contract is not one type

The machine carries two related contracts plus one entry-time target selection used only to classify target finality. The entry target may be strictly more specific than the retained source Arm.

The **source invocation contract** is:

```text
Site_source
Arm_source
Arm_source.Result <: Site_source.Result
```

This contract governs the source invocation and `Proceed`.

The **caller/handler contract** depends on interception mode.

For an ordinary interceptor:

```text
CallerSite = Site_source
HandlerBound = Arm_source.Result
HandlerBound <: CallerSite.Result
```

For a result-mapped transformer:

```text
CallerSite = transformed static caller metadata
HandlerBound = Rekey<Arm_source,T>.Result
caller_accepts(HandlerBound)
```

A concrete production caller Result type may be a safe supertype of the semantic armwise caller contract. Exact equality is a precision property, not a preservation premise.

The mapped case must **not** define `HandlerBound` as `F(Site_source.Result)`. That would reintroduce the negative theorem.

The Python model represents a finite transformed caller contract as a set of reachable mapped result bounds. The formal machine mirrors that structure with a downward-closed `caller_accepts` predicate while retaining `caller_site` as call-key metadata. Production Telos needs only to prove **safe containment** for soundness: every semantically accepted mapped result must inhabit the concrete transformed static Result. If the paper claims the concrete Result is maximally precise, it must additionally prove exact representation.

## 3. Control states

The reference machine has five semantic classes of state:

| State | Meaning |
|---|---|
| `Stub` | generated proxy stub has received an exact typed call |
| `Handler` | interceptor code is active under one machine contract |
| `Target` | an ordinary target send produced by final bypass or `Proceed` is in flight |
| `Done` | a result has been returned to the transformed/original caller contract |
| `Rejected` | the finite Python model encountered an explicit contract violation |

The Coq/Rocq calculus excludes `Rejected` from the well-typed relation. Rejection in the Python model is therefore a probe aid for malformed generated programs or mutated invariants, not a normal well-typed language transition.

## 4. Handler instruction fragment

The bounded handler language contains:

- `ReturnType R`: return a value whose dynamic type is represented by `R`;
- `Proceed A?`: perform an ordinary target send with unchanged or replacement argument types;
- `ReturnLast`: return the most recent target result.

This is intentionally not a general Telos expression language. It isolates the typing obligations relevant to interception control flow.

A well-typed ordinary identity handler has the shape:

```text
Proceed
ReturnLast
```

A result-transforming handler normally cannot use `ReturnLast` directly because the target returns a source result while the handler must return the mapped Arm result.

## 5. Small-step rules

### STUB-ENTER

Machine construction first performs ordinary target selection for the exact target receiver and records `EntryTargetArm`, with `EntryTargetArm.Result <: Arm_source.Result`. If that selected target arm is not final:

```text
Stub(contract, program)
  -->
Handler(contract, program, no-last-result)
```

### STUB-FINAL

If `EntryTargetArm` is final, interception is skipped:

```text
Stub(contract, program)
  -->
Target(contract, direct-target, return-to-caller)
```

For a mapped surface, the direct target result must already fit the transformed caller-result contract because no handler executes to apply a result transformation. This is the operational reason a nonidentity mapping cannot silently transform a target-final path.

### HANDLER-RETURN

A handler may return `R` only when:

```text
R <: HandlerBound
```

and the machine contract guarantees that `HandlerBound` is accepted by a downward-closed caller contract. Ordinary interception specializes this to `HandlerBound <: Site.Result`; mapped interception may use the finite armwise acceptance relation directly.

### HANDLER-PROCEED

`Proceed` performs a **fresh** ordinary target selection. It does not jump to the entry-time target binding used for finality classification.

The target-selected arm must satisfy:

```text
TargetArm.Result <: Arm_source.Result
```

and replacement arguments must inhabit `Arm_source.Arguments`.

### TARGET-RETURN-TO-HANDLER

If a target returns a dynamic result type `R` below its selected target arm result:

```text
R <: TargetArm.Result <: Arm_source.Result
```

the handler resumes with `R` as its last target result.

### TARGET-RETURN-TO-CALLER

Final bypass returns the entry target result directly to the caller contract. This requires `R <: EntryTargetArm.Result <: CallerSite.Result` (or the corresponding finite caller-result alternative relation) rather than a handler-bound premise because no handler is entered.

## 6. Program typing

The formal program judgment is contextual in the last target result.

A program ending in `ReturnType R` requires `R <: HandlerBound`.

A program ending in `ReturnLast` requires a known last-result bound below `HandlerBound`.

A `Proceed TargetArm` instruction typechecks its tail under:

```text
last-result = TargetArm.Result
```

The proof includes a last-result refinement lemma: if the actual target result is narrower than its declared target-arm result, a continuation that was valid for the declared bound remains valid.

This is the exact local property needed for `Proceed` preservation.

## 7. Local preservation theorem

The authored formal target is:

```text
WellTypedControl C
Step C C'
----------------
WellTypedControl C'
```

The proof decomposes into four result chains.

Ordinary handler return:

```text
R <: Arm.Result <: Site.Result
```

Mapped handler return:

```text
R <: Rekey(Arm).Result
Rekey(Arm).Result ∈/is-accepted-by TransformedCallerContract
caller acceptance is downward closed
```

Proceed return to handler:

```text
R <: TargetArm.Result <: Arm.Result
```

Final direct return:

```text
R <: EntryTarget.Result
EntryTarget.Result is accepted by CallerContract
caller acceptance is downward closed
```

The theorem is local to the fixed-surface calculus. It does not prove that production Telos constructs the premises correctly.

## 8. Local progress theorem

For a well-typed machine control:

- `Done` is terminal;
- a non-final `Stub` enters its handler;
- a final `Stub` takes the direct-target path, assuming ordinary dispatch can produce the direct selection;
- a `Handler` takes the transition prescribed by its typed finite program;
- a `Target` can return at least a value at its declared target result bound in the type-level semantics.

The explicit progress premise for final direct dispatch prevents the proof from manufacturing target selection.

## 9. Rekey construction

The positive result-only mapped-surface construction is armwise:

```text
map_arm(a) = {
  identity  = a.identity,
  selector  = a.selector,
  generic   = a.generic,
  arguments = a.arguments,
  result    = F(a.result)
}
```

The formal `TypedInterceptionRekey.v` source proves structural correspondence and uniqueness of that functional mapping.

It does **not** prove that arbitrary `F` preserves route-result monotonicity. That remains a mapped-surface formation condition.

## 10. Relation to the finite Python machine

`probes/model/interception_machine.py` instantiates the same control structure over the existing finite dispatch model.

The Python machine additionally:

- constructs Site/Arm evidence using the shared selector;
- computes finite mapped caller-result alternatives;
- resolves concrete mapped routes;
- rejects malformed handler programs explicitly;
- checks final mapping identity;
- exposes deterministic event names suitable for later differential probes;
- models a same-surface `StackHandoffState` from an outer selected Arm into the inner proxy Site, rejecting reuse of the original broad Site and generic reconstruction;
- provides an arbitrary-depth `StackMachineState`: nested Proceed pushes a suspended outer-handler continuation, inner completion is checked against the retained outer Arm, and unwind resumes the parent handler with that result.

Its tests are authored controls, not evidence until executed and recorded.

## 11. Relation to production Telos

The production bridge must establish at least:

1. the emitted Site came from the real caller typing derivation;
2. the emitted Arm came from the real selected declared route arm;
3. the mapped Arm was generated by the supported armwise surface construction;
4. Proceed performed normal target selection;
5. target-final routes bypassed the handler;
6. observed handler results respected the handler and caller contracts;
7. no typed path substituted an untyped universal message/result cast for these relations.

Those checks are represented in the v2 typed-interception manifest/trace contract.


## 12. Same-surface stack unwind

For ordinary same-surface stacks, entry alignment alone is insufficient. The return path is:

```text
inner Done(R)
R <: Arm_inner.Result
Arm_inner.Result <: Site_inner.Result
Site_inner = Arm_outer
--------------------------------
R <: Arm_outer.Result
```

The same argument repeats inductively through arbitrary depth. `TypedInterceptionFiniteStack.v` represents one frame with concrete `FiniteInvocationEvidence`, one link with `FiniteStackLink`, and an unwind relation whose authored theorems place the innermost result below every enclosing Arm and Site.

The Python stack driver mirrors that relation operationally by storing one continuation per suspended handler and checking `inner_result <: outer Arm.Result` before restoring it. Effects/exceptions, exactly-once continuation semantics under abnormal exits, and transformed stacks remain outside this result-only unwind theorem.
