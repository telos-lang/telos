# Checked semantic and static observations

**Depends on:** 03, 04. **Owns:** canonical comparison of checked products.

## Type observations

~~~telos
/// @expect.type Int
/// @expect.type.binding Any
/// @expect.type.runtime Int
let x: Any = 42
~~~

The checked expression type is the ordinary completed checker result at the initializer root, under its existing contextual constraints, before optimization. The binding type is the actual semantic binding product, not a guessed declared spelling. The runtime type is independently obtained from the executed value (06). Compare exact canonical type identity after legitimate normalization and relocation. Do not use printed type names, subtyping, assignability or mutual admission as identity.

Parse expected type independently in its real lexical/generic context after the actual product is established. Resolve to canonical declaration/binder identities via an isolated read-only or child semantic context, without mutating original inference or dependency authority. An unresolved expected type is invalid/blocked, not Any. No name-only comparisons across packages.

~~~telos
fn inspect<T>(_ x: T) -> T {
  /// @expect.type T
  x
}
~~~

T denotes the scoped generic binder, not a concrete type from an arbitrary invocation. A call site may independently assert the ground substituted type.

## Static values

~~~telos
/// @expect.value.static 42
const result = 6 * 7
~~~

Observe the actual admitted static evaluator product, not folded runtime code or a separately re-executed subject expression. If a namespace requires a static query, it may acquire the ordinary query through the authorized provider under the same source/lexical identity and budget, in a verification context that cannot feed back into ordinary checked semantics. Distinguish legitimately nonstatic, failed, exhausted, and missing evidence. Initial grammar only asserts concrete static products; a special absence sentinel is not ratified. Missing evidence cannot match None.

A structural static pattern does not prove exact typed static identity. Some/None and other representations can be structurally identical at different types. When typed static identity is required, retain independent host comparison of authenticated typed products (Stable Tuples specs 19, 28). Neither a checked initializer type nor runtime type supplies the missing static identity. Future typed-static observation requires explicit namespace design.

## Tuple evidence

~~~telos
let t = (42, "Telos", ready: true)

/// @expect "Telos"
/// @expect.type String
/// @expect.tuple.lookup.presence Guaranteed
/// @expect.tuple.lookup.slot Positional(1)
t[1]
~~~

Stable Tuples spec 25 owns lookup/slice geometry; 27 owns portable checked evidence; 40 owns required gate observations. Presence observes the admitted canonical fact for the exact root operation, including Guaranteed, Conditional, Impossible and Uninhabited where represented by the domain. Slot observes optional fixed lane coordinate: Positional(n), Labeled(n), or None (proved lack of fixed coordinate). None is not absent evidence. Symbolic, unresolved, unsupported or missing authority must not be replaced by Conditional or None. For a chained expression, the root operation is the outermost operation after transparent grouping.

Extract actual semantic facts through existing checked products and provider APIs; no reverse inference from output, no reconstructed facts from display types. Imported products require validation and identity relocation as in their existing artifact specifications.

## Comparison results

Use Pass, Fail, Blocked and NotRun at observation level. A mismatch in actual evidence is Fail; prerequisite failure preventing observation is Blocked; not attempted is NotRun. Expected product resolution errors are configuration/verification failures. A test passes only if all required obligations pass, not simply because checking succeeded. Do not inflate case totals with observation counts.
