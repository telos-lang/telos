# Capability gates

These standalone Telos programs are isolated from the production package and its
normal Testkit target. They intentionally exercise advanced language contracts
that the parser can eventually adopt without making the baseline frontend depend
on unverified compiler support.

| Probe | Gate | Expected |
| --- | --- | --- |
| 01 | Exact case typed routes | Least applicable route with root-typed input |
| 02 | Associated result production | Generic production dispatch and concrete result |
| 03 | Const grammar data | Compile-time rule computation and projection |
| 04 | Bound Family | Exact selector acquisition and activation |
| 05 | GADT | Result-indexed variants inhabit distinct applied roots |

Run each independently with the current coherent compiler using its loose-source
developer commands or a temporary Archon consumer package. Do not combine them
into one source: names are intentionally local and failures must remain atomic.
The Family probe uses `call` activation as a candidate contract; if the callable
migration changes the activation surface, align this probe with the authoritative
spec before judging compiler conformance.

These are capability probes, not verified production integration. Syntax results
and semantic/runtime results must be reported separately. Until Universe
bootstrap succeeds, all semantic/runtime gates remain unverified.
