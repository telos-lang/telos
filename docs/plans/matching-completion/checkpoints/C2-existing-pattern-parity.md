# C2 — Existing pattern parity and semantic cleanup

## Objective

Close the gaps in pattern forms that are already accepted by the parser. No new public pattern syntax belongs in this checkpoint.

## Preconditions

- C0 decisions for Sequence, Record, Map, and `for` are resolved.
- C1 may run before or in parallel where file conflicts are manageable, but C2 must not duplicate TypeTest work.

## C2.P1 — Build parity matrix

Create a test matrix with rows:

- Char;
- Variant singleton;
- Variant exact constructor;
- contextual case;
- selector-gap family;
- whole family;
- Or;
- Tuple positional;
- Tuple labeled;
- Tuple pun;
- List exact;
- List rest;
- Record;
- Record rest;
- Map.

Columns:

- semantic resolution;
- coverage;
- match runtime;
- if-let runtime;
- while-let runtime;
- for required-match;
- static evaluation;
- artifact/incremental where applicable.

Record unsupported cells explicitly before patching.

## C2.P2 — Sequence contract alignment

Current semantic resolver recognizes List/Array/Vector, but runtime `ExecutablePattern::List` emits an exact List class test.

After C0.D1, make semantic and runtime domains identical.

Possible implementations depending on ratified contract:

- narrow semantic resolution to List; or
- project a recognized sequence-kind executable spec and lower Array/Vector correctly.

Do not leave checker acceptance broader than runtime acceptance.

## C2.P3 — Static List rest

Current static evaluation only supports wildcard rest.

Implement:

1. verify prefix length;
2. create a canonical static List tail containing remaining elements;
3. recursively match the rest child;
4. merge its bindings;
5. charge allocation/copy/search fuel consistently;
6. honor cancellation.

Test `[head, *tail]`, nested rest patterns, wildcard rest, empty tail, and failure inside tail child.

## C2.P4 — Tuple coordinate parity

Verify semantic physical-index caching is only an optimization.

Runtime must correctly support:

- positional lane independent of labels;
- exact labeled lookup;
- mixed patterns;
- `_: name` pun.

Add negative tests for wrong/missing label and representation order changes.

## C2.P5 — Record semantics

Implement the C0 record contract consistently across:

- resolver child types;
- rest binding type/value;
- static evaluator;
- runtime emitter;
- coverage precision;
- declaration destructuring.

If rest binding is semantically supported by AST/checker but runtime `ExecutablePattern::Record` currently drops it, extend the resolved/executable representation rather than pretending the binding was handled.

This is an important audit item: current `PatternResolution::Record` stores only resolved fields, not the rest child even though AST `Pattern::Record` has one. The plan must either prove the rest binding is handled separately with a durable semantic product or fix the representation.

## C2.P6 — Map static execution

Replace unconditional static `NoMatch`.

Under C0.D3 semantics:

- validate static value category;
- resolve canonical static key;
- look up key;
- recursively match child;
- merge bindings;
- return NoMatch only for a semantic mismatch.

Map key lookup must be budgeted. Preserve Symbol/String/Int key identity exactly as parser/semantic MapPatternKey defines it.

## C2.P7 — Record/Map coverage

Do not overfit.

If a keyed Record/Map pattern does not form a finite partition of the subject domain, keep it opaque for exhaustiveness while still allowing nested impossibility checks that are independently provable.

Any coverage precision increase needs tests showing subtraction/residual correctness.

## C2.P8 — Variant-family parity

Audit selector-family patterns across:

- exact candidate resolution;
- blocked candidates;
- GADT specialization;
- runtime candidate loop;
- static candidate lookup;
- tooling.

Ensure non-applicable exact cases do not become runtime probes.

## C2.P9 — Or staging

Stress nested alternatives where an early alternative stages bindings then fails in a child. Verify no stale staging leaks into the next alternative or arm.

This is especially important once List rest/Record rest allocate temporary values.

## C2.P10 — Pattern-site parity

Verify the shared executable pattern semantics in:

- match;
- if let;
- while let;
- for.

Current `for` failure is a mismatch raise. Preserve it.

Declaration destructuring remains on its separate compiler path; ensure fixes to refutable patterns do not alter legacy irrefutable behavior.

## C2.P11 — Tooling syntax corrections

Audit current witness formatting. In particular, do not emit `[...]` as if it were Telos List rest syntax.

Generated snippets must parse and resolve back to intended semantics.

## Stop conditions

Stop rather than patch around semantics if:

- C0 contract is unresolved;
- runtime representation lacks an authoritative structural projection needed by a currently accepted pattern;
- semantic and runtime accepted domains cannot be reconciled without a language change.

## Exit gate

Every live parser pattern form has one documented semantic contract and phase/site support matrix. Static/runtime behavior agrees for all cells marked supported, and unsupported combinations fail explicitly rather than silently returning NoMatch or guessing.
