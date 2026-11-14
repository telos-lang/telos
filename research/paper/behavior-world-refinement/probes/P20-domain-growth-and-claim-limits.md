# P20 — Type-universe growth and guarantees the paper does not make

**Status:** NOT RUN. Fixed-universe Python scope diagnostics and boundary controls are authored in `model/scope.py`; full open-world extension remains intentionally unimplemented.

## Why test exclusions?

A bounded theorem can be correct while its prose implies a stronger false result. The fixed exact-type universe, stable subtype relation, and absence of layout evolution are hypotheses. Tests at their boundary show whether the loader enforces those hypotheses or silently admits unsupported updates.

## Current model artifact

The structural candidate checker already refuses any change to the finite
`TypeGraph` or generic-descriptor universe. `model/scope.py` now exposes that
boundary as machine-readable diagnostics: added/removed types, parent rewiring,
runtime exact-type-set changes, and generic-descriptor changes are reported
separately while the actual fixed-core gate remains conservatively rejecting.

The authored controls in `model/test_scope_model.py` cover a new
`Fox <: Animal`, hierarchy rewiring without a new type, runtime exact-type
growth, and generic-descriptor growth. They also encode a non-guarantee:
Call-only validation may admit a replacement body with a different behavior
marker when its declared result type remains compatible. None of these controls
was executed in this continuation.

The model does not attempt the alternative allowed by this packet—expanding
universal obligations and revalidating them for an enlarged universe. Such an
algorithm would require its own theorem and is deliberately outside the current
bounded artifact.

## Type-growth cases

Certify `Animal -> Description` over existing `Dog` and `Cat`. Propose a new `Fox <: Animal` together with a missing or incompatible `Fox` behavior. The finite-core loader must reject the universe change or invoke a separately proved procedure that expands and revalidates every affected universal obligation before any `Fox` value is inhabitable. Enumerating existing heap instances misses this case.

Also propose hierarchy rewiring, a new sealed-sum variant, changed variance, changed structural membership, an associated-type equation, and a new exact generic specialization. Test exhaustiveness and sealed-closure assumptions as well as calls. “No fields changed” does not imply that the subtype universe stayed fixed.

Use an unrelated fresh type as a permissiveness control only in an explicitly extended system; the fixed core is entitled to reject it. Do not treat a safe conservative scope refusal as a type-safety defect.

## Observational non-guarantees

Construct two worlds that return different `Description` values but satisfy the same certificate. Acceptance is intended. Construct a changed body that diverges, and one that preserves the result type but violates an application invariant such as debiting twice. Explain whether the language's effect/termination contracts make those updates illegal; absent such contracts, the core theorem does not prevent them.

These are review fixtures, not approval to perform harmful real application effects. Use pure toy state. They distinguish contract preservation from contextual equivalence, business correctness, termination preservation, and transaction-level version consistency.

## Acceptance and evidence

PASS requires the implementation and paper to agree on their scope: unsupported type changes rejected before visibility; supported extensions accompanied by their own obligations; behavior changes within the stated contract accepted. Preserve scope diagnostics, exact universe before/after, and the theorem hypotheses used. If an apparent “counterexample” changes a hypothesis, classify it as outside-model rather than weakening the theorem or hiding it.

The empirical corpus must count these exclusions explicitly. P21 prevents unsupported changes from quietly disappearing from the denominator.
