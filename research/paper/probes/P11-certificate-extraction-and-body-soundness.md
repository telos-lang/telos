# P11 — Are the certificates complete, and do bodies obey them?

**Status:** NOT RUN. Source/compiler verification plan; production tests not yet written because the publication certificate product does not exist.

## Reasoning

A sound compatibility checker is irrelevant if the compiler omits an assumption or metadata lies about a body's result. The paper's theorem relies on two bridges: typed code emits all required dependencies, and executable code obeys the checked derivation. Neither follows from a declaration that says `returns Description`.

## Procedure

Build a table of every transformation that consumes a behavior-sensitive fact: source send typing, flow narrowing, surface conformance, conditional availability, static generic inference, direct binding, inlining, constant-folded reflective query, negative lookup, and closure/callback creation. For each, record the canonical semantic fact, consumer, emitted dependency, owning code object, artifact field, loader validation, and publication index key. A blank transport cell is a concrete gap.

For a finite program family, independently derive expected call domains from syntax and fixed exact-type denotations. Compare with emitted certificates after lowering and after optimization. Use two unrelated same-named bindings, generic alpha-renaming, eliminated dead branches, live captures, and shared code objects. Deduplication may reduce records but must preserve the union of obligations and enough origins to explain rejection.

Create a body declaring `Description` that actually returns `Socket` through each boundary: source code, malformed typed bytecode, native primitive, reflective invocation, and dNU/forwarding. Source typing or artifact verification must reject it, or a documented dynamic boundary must raise the specified type error before an incompatible value reaches typed code. A source parser rejection does not test bytecode verification.

## Discriminating controls

Remove one certificate from an artifact whose old code later needs it. The loader must detect incomplete correspondence, or the trust model must explicitly state that compiler-authenticated artifacts are assumed honest. Tampering detection alone does not prove compiler completeness. Replace a body while preserving its stable arm ID; P14 checks whether the stronger executable identity is retained.

The finite Python model treats bodies as opaque and cannot discharge this probe. Do not report its metadata tests as executable-body safety. The Coq seed must expose the same limit.

## Acceptance and evidence

Save the obligation provenance matrix, expected/emitted records, executable disassembly, rejected artifacts, verifier diagnostics, and exact trust assumptions. PASS is scoped to the audited transformation set. Missing compiler/verifier support is BLOCKED; an unrecorded consumed assumption is FAIL for the claimed compilation path. Place formal identity tests in `telos-semantic/tests/semantic/`, projection tests in compiler tests, and executable return-boundary tests in core runtime tests. Follow each owning README and confirm actual test selection when these tests are eventually added.
