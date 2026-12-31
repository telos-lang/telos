# Matching open questions and gates

Only unresolved language-contract questions belong here. Implementation details live in checkpoint files.

## Gate summary

| ID | Question | Blocks | Current recommendation |
|---|---|---|---|
| Q1 | sequence pattern admitted domains | C2 | explicitly recognize a finite standard family; no duck typing |
| Q2 | Record pattern exact/subset/rest semantics | C2 | align with row semantics; preserve Record/Map distinction |
| Q3 | Map pattern exact/subset semantics | C2 | required-key subset is plausible, but must be ratified |
| Q5 | existing `for` mismatch policy authority | C2 sign-off | preserve current raise behavior in this program |
| Q6 | direct exact-value pattern domains beyond Char | deferred | keep gated |
| Q7 | guards | deferred | keep gated |
| Q8 | range patterns | deferred | keep gated |
| Q9 | extractors/active patterns | deferred | keep gated |
| Q10 | alias/whole-value binding | deferred | keep gated |

## Q1 — Sequence pattern admitted domains

Observed mismatch:

- semantic resolver accepts canonical List, Array, Vector;
- runtime ExecutablePattern::List currently exact-tests List;
- static evaluator represents sequence values through StaticValueData::Sequence.

Need one language contract:

A. List only; or  
B. a recognized sequence-pattern family (at minimum List/Array/Vector) with one specified element/rest projection contract.

Questions:

- what is the type/value of `*rest` for Array/Vector?
- is matching structural recognition by owner identity?
- are fixed-length arrays semantically special for exhaustiveness?
- can PersistentVector participate, and under what recognition rule?

Recommendation: choose explicit recognized owners and one rest-result contract. Never use “responds to size/at(_)” as semantic admission.

## Q2 — Record pattern semantics

For:

```telos
match value {
  {name} => ...
  {name, **rest} => ...
}
```

decide:

- does rest-free `{name}` allow extra visible fields?
- how does it apply to a closed Record versus an open Record row?
- how do optional fields affect success?
- what is the exact type/value of `rest`?
- are Symbol and String keys distinct in pattern spelling/semantics?
- can declaration destructuring use the same open semantics?

Important implementation fact: AST Record has rest, but resolved/executable Record currently does not retain a rest child. C2 cannot paper over this.

## Q3 — Map pattern semantics

Current source has:

```telos
Map {#name: value}
```

No Map rest pattern exists.

Decide whether the pattern requires:

- the listed keys only (subset);
- exactly the listed key set.

Also specify key identity for Symbol/String/Int forms and whether missing key is simply non-match.

Coverage should remain open/opaque unless finite Map shape is semantically known.

## Resolved Q4 — Nominal Product source spelling (2026-12-01)

C0.D4 is ratified by [product decomposition](../../../../spec/lang/product/decomposition-and-reflection.md).
Both contextual and qualified product forms are admitted, with explicitly
applied generic targets and separate Product/Variant semantic IR. Coordinates,
authority, rest-free exactness and all-hidden empty shapes are specified there.
Other Record/Map/sequence rest questions remain open.

## Q5 — Existing `for` mismatch policy

Observed compiler behavior raises “for pattern did not match iterable value”.

This program should preserve that as the current contract unless an authoritative spec says otherwise.

If filtering is desired, design a distinct source form later.

## Deferred Q6 — Exact-value domains beyond Char

Bool already has canonical sum-case patterns. Int/String/measure literal patterns are not assumed.

Any future exact-value domain must define:

- canonical identity;
- pattern syntax;
- type checking;
- coverage algebra;
- static/runtime representation;
- no user-equality bypass.

## Deferred Q7 — Guards

Need syntax, evaluation order, effects, proof scope, coverage contribution, static execution, and tooling before implementation.

TDR-0106 explicitly does not add guard syntax.

## Deferred Q8 — Range patterns

Need scalar-domain and ordering law, bound syntax, overlap/subtraction coverage algebra, witnesses, and user-defined order policy.

Do not infer from Range library values.

## Deferred Q9 — Extractors / active patterns

Need effect/failure order, binding types, exhaustiveness authority, static execution, and callable integration.

Arbitrary user code cannot automatically become coverage proof authority.

## Deferred Q10 — Alias pattern

If whole-value + child binding is desired, ratify Telos-native syntax instead of borrowing another language's `@` form by analogy.
