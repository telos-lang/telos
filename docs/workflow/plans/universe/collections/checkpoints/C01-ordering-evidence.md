# C01 — Stable ordering evidence

## Acceptance objective

Ratify and prove a mechanism by which one BTreeMap and all of its persistent descendants use one coherent total-order relation for their entire topology lifetime.

## Investigation

Trace current `K |= Ord` evidence end to end:

1. semantic conformance product;
2. trait requirement/callable identity;
3. generic substitution/fixing;
4. bilateral `<=>` route selection;
5. frozen-family/exact capability representation;
6. artifact serialization/materialization;
7. runtime activation;
8. DispatchWorld publication compatibility.

Do not infer this from API syntax alone.

## Preferred design to evaluate

An opaque retained **frozen ordered-key evidence** capability that represents the complete effective bilateral comparison recipe for `K`.

Requirements:

- produces only lawful `Ordering` for admitted values;
- Equal is stable;
- persistent map updates share evidence;
- later behavior publication does not alter old map topology interpretation;
- new maps may acquire newer evidence;
- compiler specialization consumes the same evidence.

## Alternative

A world-compatibility lease may be selected only after explicitly accepting its publication/liveness costs.

## Required semantic probes/tests

- construct map under W1;
- publish replacement comparison behavior W2;
- old map still resolves keys coherently;
- new map follows the specified post-publication behavior;
- persistent child shares parent's relation;
- Equal representative preservation;
- left and reflected bilateral candidates;
- generic K;
- subclass values if admitted;
- artifact round trip.

## Source/architecture starting point

Use `../source/universe/collection/btree_order.telos` as the source-facing contract and `../architecture/implementation/ordered-evidence.md` as the runtime/semantic payload specification.

The draft intentionally exposes only two operations: capture canonical admitted order evidence, and compare through that retained evidence. If C01 discovers that existing `UnboundFrozenFamily`/`FrozenFamily` can express the requirement directly, collapse the facade onto that canonical capability rather than adding a parallel frozen-order mechanism.

The accepted implementation must update the draft before promotion; do not preserve a placeholder native class merely because the rest of the source refers to it.

## Deliverables

- normative spec amendment or accepted decision record;
- implementation architecture note mapping evidence through semantic/compiler/runtime layers;
- focused tests proving world behavior;
- update to `../DECISIONS.md` marking R001 resolved.

## Exit criteria

No production BTreeMap algorithm begins until the collection can retain/consume stable order evidence without an ad-hoc runtime bypass.
