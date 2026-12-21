# C1 — Static kinded execution

## Objective

Make kinded terms, first-class TypeForm values, and residual computations compositional in canonical static evaluation.

## Current architecture

`OperationalNode` has:

```text
TypeForm(T)            -> kinded result
TypeValue(T)           -> first-class value
ReifyKindedResult(op)  -> kinded -> value
```

Binary TypeForm operands are explicitly lowered through the value lane.

The evaluator currently handles `TypeIntersection` specially: after producing `StaticValueData::Type(T)`, it writes `T` to the kinded-result register if the surrounding `source_eval_lane` is kinded.

## Requirement

Remove operator-specific dependence on the surrounding source result lane.

The final operational model must explicitly represent or type-check:

```text
Kinded<K> -> Value<TypeForm<K>>
Value<TypeForm<K>> -> Kinded<K>  // only certified closed/admissible denotation
Kinded<K> -> Residual<K>
```

## Design work

Evaluate these options against the existing IR:

### Option A — explicit inverse adapter

Add a node conceptually equivalent to:

```text
DenoteTypeValue {
  inner,
  expected_kind
}
```

Advantages: symmetry with `ReifyKindedResult`, explicit artifact encoding, easy validation.

### Option B — typed operational results

Every operational node carries/derives a result domain, and evaluator continuations consume either Value/Kinded/Residual according to that domain.

Advantages: more general; potentially larger refactor.

Choose based on existing static IR architecture, not convenience for one test.

## Required supported compositions

- `type Meet<A: Type, B: Type>: Type { A & B }`
- union result in a kinded definition;
- `List<A & B>` and other applications;
- nested `(A & B) | C`;
- local binding of a Type value followed by a kinded return;
- branch/match returning Type values to a kinded result;
- imported portable static definitions;
- runtime-independent TypeForm equality/hash as value results;
- computed kinded arguments to static applications;
- residual symbolic result propagation.

## Artifact work

If operational wire format changes:

- update `telos-compiler-artifact/src/semantic/operational.rs`;
- validate expected kind/result domain;
- export/import/relocate the new node;
- account for allocation and recursion limits;
- add old-schema rejection/compatibility tests as appropriate.

## Verification

- static intersection focused test;
- equivalent static union test;
- nested algebra tests;
- portable operational round trip;
- source-denied/imported static definition execution;
- cancellation/budget tests.

## Exit criteria

No static TypeForm binary operation has a bespoke "if surrounding lane is kinded" result conversion. Result adaptation is a general checked mechanism.
