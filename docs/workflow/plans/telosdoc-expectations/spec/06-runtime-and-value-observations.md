# Runtime observation and structural patterns

**Depends on:** 03–05. **Owns:** structural pattern semantics and runtime observation protocol.

## Value grammar

Expected values are restricted data patterns, not executable Telos expressions. An expectation must not invoke constructors, overloaded equality, user getters, rendering, arbitrary callbacks or guest code to generate its oracle.

| Pattern | Comparison |
| --- | --- |
| integer | exact mathematical value, arbitrary precision |
| float | exact represented numeric value by default; explicit NaN and signed-zero handling below |
| Bool, String, Symbol, Unit | actual canonical primitive content/identity |
| tuple | ordered positional lanes and labeled lanes, exact cardinality and labels |
| record | exact canonical field correspondence |
| variant | exact canonical variant identity and recursively matched payload |
| list | exact finite ordered element sequence |
| bytes | exact byte sequence when supported by the literal grammar |

Use actual Telos notation for these forms; constructor-like forms such as Some(42) are pattern syntax resolved to a canonical variant, never executed constructors. Bare None denotes the intended canonical absence variant, not missing evidence. Patterns with arbitrary expressions, operators, unknown references or unsupported adapters fail explicitly. Start with primitive/Tuple/Option patterns; qualify other forms before advertising them. Opaque objects, identity-bearing arbitrary objects, lazy sequences, cyclic mutable graphs, unordered containers and effectful getters are not implicitly structurally comparable. Use ordinary executable assertions for such cases until an independent contract exists.

Float exact comparison distinguishes signed zeros, treats NaN as matchable only through an explicit NaN pattern when that spelling is established, and matches infinities by sign. tolerance is a finite nonnegative absolute tolerance on finite numeric scalar observations; no hidden relative tolerance, NaN equivalence or integer-to-float lossy conversion. Bounded traversal, depth and byte limits produce explicit blocked/failure status rather than truncating comparison into a pass.

## Runtime type and class

@expect.type.runtime reads actual visible canonical runtime type from the observed value and its legitimate runtime type environment. Do not copy the checked type or infer generic arguments from contents. @expect.class compares actual runtime class identity, not merely the static nominal head or a printed name. Missing reification or unsupported representation is not a broad fallback. Expected types/classes resolve independently in the legitimate site context. An expected runtime type with scoped binders is resolved through the actual execution's authenticated instantiation mapping when required; checked-type observations remain generic.

## Runtime protocol

Use a test-only compiler/VM observer consuming the already evaluated result at the exact checked site. Candidate implementation: compiler emits an observation event in the observation profile, VM receives site, frame/fiber/instantiation identity, evaluated value and type environment. A host verifier compares or snapshots safe structured content synchronously while the value is live/rooted. No guest assertion rewrite, extra expression evaluation or guest comparison side effect. Observation of discarded expression results occurs before discard without changing contextual result type or tail-return semantics.

The observer must account for GC, recursion, closures, generic bodies, exceptions, cancellation, fiber identity and mutable values at the observation instant. A later inspection of mutable state cannot substitute for the original observation. Keep counts and first bounded mismatch rather than retaining all values. Internal observer failure is distinct from guest error. Resource exhaustion never passes.

For every active required site, execution count >= 1 and every executed occurrence must match. In a loop, one failure fails the site; zero execution cannot pass. For exceptions, only successfully evaluated value sites produce value observations; an expected error site uses failure events, not a fabricated value. Record attempted/executed/matched counts. No implicit sampling, sequence syntax or skip-on-unreachable.

Instrumentation may force materialization/escape and affect allocation, timing and optimization. Disabled profile must not emit probes, retain observation-only values, or introduce runtime branches. Compare ordinary and instrumented functional effects; separate uninstrumented physical tests remain mandatory.
