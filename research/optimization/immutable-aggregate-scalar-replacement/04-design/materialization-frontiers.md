# Materialization frontiers — provisional

Status: DERIVED/HYPOTHESIS. T0025 is the implementation owner.

## Four independent facts

For an immutable product value:

1. the semantic value exists;
2. logical constituents are available;
3. a canonical physical aggregate exists;
4. a cached physical aggregate is known valid on this path.

Do not collapse these into one representation state.

## Frontier rule

Materialize at the first executed consumer that genuinely requires canonical whole-value representation and cannot be satisfied from semantic facts plus leaves.

Current candidate boundaries include:
- unknown/dynamic call receiver or argument;
- current ordinary out-of-line Value ABI;
- collection/field/index storage expecting Value;
- opaque closure capture;
- canonical return boundary;
- unsupported structural/reflection operation;
- explicit fallback after analysis budget exhaustion.

These are implementation boundaries, not necessarily language-semantic requirements. Exact inline propagation and future specialized ABI can move the frontier.

## Non-boundaries

Do not materialize solely for:
- immutable aliasing;
- direct canonical component projection;
- a statically answerable exact type observation;
- an unexecuted branch;
- source binding names;
- shape-compatible join when every demanded leaf can transfer.

## Cache strategies

Use the cheapest path-valid strategy:
- one-shot branch-local materialization when no later reuse;
- dominance-proven cache when repeated whole uses execute on the same value/version;
- no reserved cache slot when no boundary exists;
- defer guarded/path-dependent cache infrastructure until dynamic attribution proves repeated materialization matters.

## Represented components

Virtual leaves are logical values. Canonical materialization must run StorageRepresentation.initialize where required by the runtime descriptor. A materialized represented slot projected back into a virtual region must use canonical read behavior.

The live contract is effect-sensitive: StorageRepresentation methods are ordinary Telos callables, existing tests observe side effects and throws, and runtime errors remain ordinary semantics. Therefore a transformation must not silently remove or reorder initialize/read merely because physical backing disappears. The safe default is to preserve equivalent adapter execution or stop virtualization at that boundary; a future stricter purity/elision contract would require an explicit normative change and validation rules.

## Invalidating events

A cache/value association becomes invalid for:
- mutable binding publication of a new value version into reused storage;
- storage reuse for a different semantic value;
- any path where cache initialization is not proven.

Immutable aliases do not invalidate the cache because they denote the same value.

## Profitability

Benefit must be computed from dynamic boundary frequency, not source use count. Repeated-loop whole use is a prime cache candidate only if that loop actually executes and canonical construction cost exceeds the cache/root/frame overhead.

## Exact type recipe timing

Current canonical product type instantiation is stable across allocation sinking within one activation.

Data descriptor binding, static anonymous product type materialization and sum specialization all instantiate against the frame's base `type_environment`. Opening generic/existential cases updates a separate `case_type_environment`, which is merged only for later generic call-environment materialization.

Therefore a VirtualProductValue must retain the canonical exact type recipe/semantic identity, but it does not need to snapshot a construction-time RuntimeTypeEnvironmentId merely because materialization moves later in the same frame.

This conclusion is specific to the current VM contract. If product type recipes later consume opened case bindings, the materialization frontier design must be revisited.
