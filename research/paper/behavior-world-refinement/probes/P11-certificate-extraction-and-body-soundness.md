# P11 — Are the certificates complete, and do bodies obey them?

**Status:** NOT RUN. The bounded Python toy compiler emits source-send certificates/provenance, and production executable schema V7 now retains typed dNU caller contracts. Full production behavior-assumption extraction and body-soundness tests remain pending.

## Reasoning

A sound compatibility checker is irrelevant if the compiler omits an assumption or metadata lies about a body's result. The paper's theorem relies on two bridges: typed code emits all required dependencies, and executable code obeys the checked derivation. Neither follows from a declaration that says `returns Description`.

## Current bounded-model artifact

The structural Python model no longer treats all bodies as opaque. Its tiny raw
language elaborates `Send` into checked ANF with a generated
`StructuralCallCert`, and `provenance.py` records the exact body/expression
path that produced each live source-send obligation. `artifact.py` serializes
those bodies/dependencies and independently requires every embedded Send
certificate to remain in the body dependency set and every body dependency to
remain in its owning code registration before reconstructing a published root.

The authored negative controls strip one body certificate or one registration
dependency, recompute the artifact integrity hashes, and require semantic
verification to reject the artifact. This is stronger than a checksum-only
control. The toy body checker also rechecks the result type of serialized
bodies before visibility.

This only closes P11 for the **toy source-send transformation**. The model does
not derive producer provenance for flow narrowing, conformance/witness facts,
generic inference, reflective folding, Direct/Inline/Absent/Final optimizer
assumptions, native bodies, callbacks, or the actual Telos lowering pipeline.
No model control was executed in this continuation.

## Procedure

Build a table of every transformation that consumes a behavior-sensitive fact: source send typing, flow narrowing, surface conformance, conditional availability, static generic inference, direct binding, inlining, constant-folded reflective query, negative lookup, and closure/callback creation. For each, record the canonical semantic fact, consumer, emitted dependency, owning code object, artifact field, loader validation, and publication index key. A blank transport cell is a concrete gap.

For a finite program family, independently derive expected call domains from syntax and fixed exact-type denotations. Compare with emitted certificates after lowering and after optimization. Use two unrelated same-named bindings, generic alpha-renaming, eliminated dead branches, live captures, and shared code objects. Deduplication may reduce records but must preserve the union of obligations and enough origins to explain rejection.

Create a body declaring `Description` that actually returns `Socket` through each boundary: source code, malformed typed bytecode, native primitive, reflective invocation, and dNU/forwarding. Source typing or artifact verification must reject it, or a documented dynamic boundary must raise the specified type error before an incompatible value reaches typed code. A source parser rejection does not test bytecode verification.

## Discriminating controls

Remove one certificate from an artifact whose old code later needs it. The loader must detect incomplete correspondence, or the trust model must explicitly state that compiler-authenticated artifacts are assumed honest. Tampering detection alone does not prove compiler completeness. Replace a body while preserving its stable arm ID; P14 checks whether the stronger executable identity is retained.

The legacy metadata-only Python layer still treats bodies as opaque. The newer structural toy calculus has checked ANF bodies and can exercise source-send dependency/body correspondence inside that bounded model. It must not be reported as proof that the production Telos compiler emits every consumed assumption or that native/optimized bodies obey their contracts.

## Acceptance and evidence

Save the obligation provenance matrix, expected/emitted records, executable disassembly, rejected artifacts, verifier diagnostics, and exact trust assumptions. PASS is scoped to the audited transformation set. Missing compiler/verifier support is BLOCKED; an unrecorded consumed assumption is FAIL for the claimed compilation path. Place formal identity tests in `telos-semantic/tests/semantic/`, projection tests in compiler tests, and executable return-boundary tests in core runtime tests. Follow each owning README and confirm actual test selection when these tests are eventually added.


## Production transport increment

The compiler/runtime already produced IP-indexed typed send-site caller
contracts for `Message<A,R>`, but executable projection discarded them. The
V7 artifact increment now preserves this one concrete consumed semantic fact
through capture, portable semantic construction, prototype relocation, and
source-free materialization. This fills one row of the future obligation
provenance matrix.

It does not show that every behavior-sensitive transformation emits a retained
publication dependency. In particular, the production artifact still lacks the
paper's general Call/Direct/Inline/Absent/Final certificate product. Therefore
P11 remains unpassed.
